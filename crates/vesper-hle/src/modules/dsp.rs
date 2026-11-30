//! The console's audio DSP (`chad.dll`): streams that convolve blocks of
//! float samples with an impulse response (reverb, filtered voices), or run
//! other block transforms, on a coprocessor.
//!
//! A title connects once with a memory block for the DSP, activates
//! streams, and submits one command per block (gains, an input and an
//! output buffer). Activation hands back a status block whose second word is
//! the ticket of the last completed command and whose fourth is its result;
//! the title checks it one block later and treats a late command as an
//! overrun. Commands complete when submitted here.
//!
//! Convolution runs on the host ([`Convolver`]). Titles route whole sounds
//! through these streams (phone calls, TVs, radios, voices under water), not
//! only reverb sends, so a silent stream silences those sounds. A
//! convolution stream whose filter cannot be read passes its input through
//! instead, as does every one with `VESPER_DSP_CONVOLUTION=0`.
// shortcut: the FFT and IFFT block transforms are not computed; their
// outputs are zeros.
//
// The host convolution follows the one of the VIctory lineage this project
// descends from (GPL-3.0-or-later), reworked so a block allocates nothing
// and a long filter is built a partition per block instead of at once.
#![allow(non_snake_case)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

use super::xasync::E_INVALIDARG;
use super::xgameruntime::{HRESULT, S_OK};
use crate::{HleModule, hle_export};

const E_POINTER: HRESULT = 0x8000_4003_u32 as i32;
const E_OUTOFMEMORY: HRESULT = 0x8007_000E_u32 as i32;

const CONVOLUTION: u32 = 1;
/// Blocks are one channel after the other, not interleaved frames.
const DEINTERLEAVED: u32 = 2;
/// The impulse response holds one filter per channel.
const STEREO_IR: u32 = 8;
/// Option bits that need a stereo stream, and one convolution refuses.
const STEREO_OPTIONS: u32 = DEINTERLEAVED | STEREO_IR;
const NOT_FOR_CONVOLUTION: u32 = 4;
const SAMPLE_RATE: usize = 48_000;

static HOST_CONVOLUTION: LazyLock<bool> = LazyLock::new(|| {
    std::env::var_os("VESPER_DSP_CONVOLUTION").is_none_or(|value| value != "0")
});

/// Convolution streams built on the host, and passed through, for the log.
static BUILT: AtomicU32 = AtomicU32::new(0);
static PASSED: AtomicU32 = AtomicU32::new(0);

pub struct Dsp {
    max_streams: u32,
    ir_seconds: usize,
    active: Mutex<u32>,
}

/// What activation describes.
#[repr(C, packed)]
pub struct StreamDesc {
    kind: u32,
    options: u32,
    frames: u32,
    channels: u32,
    ir_floats: u32,
    ir: *const f32,
}

/// The status block a stream's owner polls.
#[repr(C)]
pub struct Status {
    submitted: u32,
    completed: u32,
    reserved: u32,
    result: HRESULT,
}

/// What a stream's commands do with their block.
enum Work {
    /// The FFT and IFFT transforms.
    Silence,
    /// A convolution without a usable filter: the input, with the gains.
    Pass,
    Convolve(Box<Convolver>),
}

pub struct Stream {
    dsp: *mut Dsp,
    frames: u32,
    channels: u32,
    status: Box<Status>,
    work: Work,
    deinterleaved: bool,
    /// One block, copied out of title memory first: a command may process
    /// in place, its input and output the same buffer.
    input: Vec<f32>,
    output: Vec<f32>,
}

/// One block of work.
#[repr(C)]
pub struct Command {
    gains: [f32; 2],
    input: *const f32,
    output: *mut f32,
    reserved: u64,
}

pub extern "system" fn XDspConnectWithMaximumStreamLimit(
    base: *mut c_void,
    base_length: u32,
    ir_seconds: u32,
    max_streams: u32,
    max_channels: u32,
    out: *mut *mut Dsp,
) -> HRESULT {
    if base.is_null()
        || !(0x1_0000..=0x1F40_0000).contains(&base_length)
        || ir_seconds > 0x80
        || max_streams > 0x100
        || max_channels > 2
    {
        return E_INVALIDARG;
    }
    if out.is_null() {
        return E_POINTER;
    }
    tracing::info!(
        base_length,
        ir_seconds,
        max_streams,
        max_channels,
        host_convolution = *HOST_CONVOLUTION,
        "audio DSP connected"
    );
    let dsp = Box::new(Dsp {
        max_streams,
        ir_seconds: ir_seconds as usize,
        active: Mutex::new(0),
    });
    // SAFETY: checked non-null.
    unsafe { out.write(Box::into_raw(dsp)) };
    S_OK
}

pub extern "system" fn XDspDisconnect(dsp: *mut Dsp) -> HRESULT {
    if dsp.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: made by `XDspConnectWithMaximumStreamLimit`; disconnected
    // once, after its streams.
    drop(unsafe { Box::from_raw(dsp) });
    S_OK
}

fn valid(desc: &StreamDesc) -> bool {
    let (kind, options, frames, channels) = (desc.kind, desc.options, desc.frames, desc.channels);
    let shape = if kind == CONVOLUTION {
        (1..=2).contains(&channels)
            && matches!(frames, 0x200 | 0x400)
            && options & NOT_FOR_CONVOLUTION == 0
    } else {
        channels == 1 && matches!(frames, 0x200 | 0x400 | 0x800)
    };
    shape && (options & STEREO_OPTIONS == 0 || channels == 2)
}

/// Copies title memory, failing instead of faulting on an unreadable range.
#[cfg(windows)]
fn read_samples(source: *const f32, samples: &mut [f32]) -> bool {
    use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    if source.is_null() {
        return false;
    }
    let bytes = size_of_val(samples);
    let mut read = 0;
    // SAFETY: Windows checks the source range in this process; the
    // destination is an owned slice of exactly `bytes` bytes.
    let result = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            source.cast(),
            samples.as_mut_ptr().cast(),
            bytes,
            &mut read,
        )
    };
    result != 0 && read == bytes
}

#[cfg(not(windows))]
fn read_samples(_source: *const f32, _samples: &mut [f32]) -> bool {
    false
}

/// Reads the stream's impulse response and prepares its convolution, or
/// `None` when the filter is unusable (the stream then passes through).
fn make_convolver(dsp: &Dsp, desc: &StreamDesc) -> Option<Convolver> {
    let frames = desc.frames as usize;
    let channels = desc.channels as usize;
    let stereo = desc.options & STEREO_IR != 0;
    let ir_floats = desc.ir_floats as usize;
    let partition = 2 * frames;
    // The connection's declared longest filter, rounded up to a partition,
    // plus the one closing partition the console's IRs end in. The IR lives
    // in title memory, not in the connection's block, and can be larger than
    // that block, so the block's length is no bound here.
    let longest = 2 * (dsp.ir_seconds * SAMPLE_RATE).next_multiple_of(frames) + partition;
    if ir_floats < partition || ir_floats > longest {
        return None;
    }
    let total = ir_floats.checked_mul(if stereo { channels } else { 1 })?;
    let mut ir = Vec::new();
    ir.try_reserve_exact(total).ok()?;
    ir.resize(total, 0.0f32);
    if !read_samples(desc.ir, &mut ir) {
        return None;
    }
    Convolver::new(ir, ir_floats, frames, channels, stereo)
}

pub extern "system" fn XDspActivate(
    dsp: *mut Dsp,
    desc: *const StreamDesc,
    status: *mut *const Status,
    stream: *mut *mut Stream,
) -> HRESULT {
    if status.is_null() || stream.is_null() {
        return E_POINTER;
    }
    if dsp.is_null() || desc.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: checked non-null; the title passes its description.
    let desc = unsafe { &*desc };
    if !valid(desc) {
        return E_INVALIDARG;
    }
    let (kind, options, frames, channels, ir_floats) = (
        desc.kind,
        desc.options,
        desc.frames,
        desc.channels,
        desc.ir_floats,
    );
    tracing::debug!(
        kind,
        options,
        frames,
        channels,
        ir_floats,
        "audio DSP stream activated"
    );
    // SAFETY: a connection from `XDspConnectWithMaximumStreamLimit`.
    let connection = unsafe { &*dsp };
    {
        let mut active = connection.active.lock().unwrap_or_else(|e| e.into_inner());
        if *active >= connection.max_streams {
            return E_OUTOFMEMORY;
        }
        *active += 1;
    }
    let work = if kind != CONVOLUTION {
        Work::Silence
    } else if let Some(convolver) = HOST_CONVOLUTION
        .then(|| make_convolver(connection, desc))
        .flatten()
    {
        if BUILT.fetch_add(1, Ordering::Relaxed) == 0 {
            tracing::info!(
                ir_floats,
                frames,
                channels,
                options,
                partitions = convolver.partitions,
                "audio DSP: first convolution stream on the host"
            );
        }
        Work::Convolve(Box::new(convolver))
    } else {
        if *HOST_CONVOLUTION && PASSED.fetch_add(1, Ordering::Relaxed) < 16 {
            tracing::warn!(
                ir_floats,
                frames,
                channels,
                options,
                "audio DSP: convolution filter not usable, the stream passes its input through"
            );
        }
        Work::Pass
    };
    let samples = match work {
        Work::Silence => 0,
        _ => (frames * channels) as usize,
    };
    let new = Box::new(Stream {
        dsp,
        frames,
        channels,
        status: Box::new(Status {
            submitted: 0,
            completed: 0,
            reserved: 0,
            result: S_OK,
        }),
        work,
        deinterleaved: options & DEINTERLEAVED != 0,
        input: vec![0.0; samples],
        output: vec![0.0; samples],
    });
    // SAFETY: checked non-null.
    unsafe {
        status.write(&*new.status);
        stream.write(Box::into_raw(new));
    }
    S_OK
}

pub extern "system" fn XDspDeactivate(stream: *mut Stream) -> HRESULT {
    if stream.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: made by `XDspActivate`; deactivated once.
    let stream = unsafe { Box::from_raw(stream) };
    // SAFETY: the connection outlives its streams.
    let dsp = unsafe { &*stream.dsp };
    *dsp.active.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
    S_OK
}

/// Renders one block into the stream's own output buffer; `false` when the
/// block is silence (a transform, or an input that cannot be read).
fn render(stream: &mut Stream, command: &Command) -> bool {
    let frames = stream.frames as usize;
    let channels = stream.channels as usize;
    let Stream {
        work,
        input,
        output,
        deinterleaved,
        ..
    } = stream;
    if matches!(work, Work::Silence) || !read_samples(command.input, input) {
        return false;
    }
    match work {
        Work::Silence => return false,
        Work::Pass => {
            let [begin, end] = command.gains;
            let step = (end - begin) / frames as f32;
            for (index, (out, sample)) in output.iter_mut().zip(input.iter()).enumerate() {
                let frame = if *deinterleaved {
                    index % frames
                } else {
                    index / channels
                };
                *out = sample * (begin + step * frame as f32);
            }
        }
        Work::Convolve(convolver) => {
            if !convolver.process(input, output, command.gains, *deinterleaved) {
                return false;
            }
        }
    }
    // A filter in a layout not seen yet must not blast the mix: what is not
    // a number becomes silence, the rest is held to [-1, 1].
    for sample in output.iter_mut() {
        *sample = if sample.is_finite() {
            sample.clamp(-1.0, 1.0)
        } else {
            0.0
        };
    }
    true
}

/// Completes the command at once. Convolution writes its filtered block, a
/// convolution without a usable filter its input, the transforms silence.
pub extern "system" fn XDspSubmitCommand(
    stream: *mut Stream,
    command: *const Command,
    ticket: *mut u32,
) -> HRESULT {
    if stream.is_null() || command.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: a stream from `XDspActivate`, the title's command.
    let (stream, command) = unsafe { (&mut *stream, &*command) };
    if !command.output.is_null() {
        let samples = (stream.frames * stream.channels) as usize;
        if render(stream, command) {
            // SAFETY: the title's output buffer holds one block of the
            // stream; ours is a separate allocation of the same length.
            unsafe { std::ptr::copy_nonoverlapping(stream.output.as_ptr(), command.output, samples) };
        } else {
            // SAFETY: the title's output buffer holds one block of the stream.
            unsafe { std::ptr::write_bytes(command.output, 0, samples) };
        }
    }
    let status = &mut *stream.status;
    let next = status.submitted.wrapping_add(1);
    // SAFETY: the status block is read by title code on other threads.
    unsafe {
        std::ptr::write_volatile(&mut status.submitted, next);
        std::ptr::write_volatile(&mut status.result, S_OK);
        std::ptr::write_volatile(&mut status.completed, next);
    }
    if !ticket.is_null() {
        // SAFETY: optional out parameter.
        unsafe { ticket.write(next) };
    }
    S_OK
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "dsp",
        dlls: &["chad.dll"],
        exports: vec![
            hle_export!(XDspConnectWithMaximumStreamLimit),
            hle_export!(XDspDisconnect),
            hle_export!(XDspActivate),
            hle_export!(XDspDeactivate),
            hle_export!(XDspSubmitCommand),
        ],
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Complex {
    re: f32,
    im: f32,
}

impl Complex {
    fn new(re: f32, im: f32) -> Self {
        Self { re, im }
    }

    fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }

    fn add(self, other: Self) -> Self {
        Self::new(self.re + other.re, self.im + other.im)
    }

    fn sub(self, other: Self) -> Self {
        Self::new(self.re - other.re, self.im - other.im)
    }

    fn mul(self, other: Self) -> Self {
        Self::new(
            self.re * other.re - self.im * other.im,
            self.re * other.im + self.im * other.re,
        )
    }
}

/// The forward twiddles `e^(-2 pi i k / n)` of an `n`-point FFT, `k < n / 2`.
fn twiddles(n: usize) -> Vec<Complex> {
    (0..n / 2)
        .map(|k| {
            let angle = -std::f64::consts::TAU * k as f64 / n as f64;
            Complex::new(angle.cos() as f32, angle.sin() as f32)
        })
        .collect()
}

/// In-place radix-2 FFT over `twiddles(data.len())`. `inverse` uses the
/// opposite sign and divides by the length.
fn fft(data: &mut [Complex], twiddles: &[Complex], inverse: bool) {
    let n = data.len();
    debug_assert!(n.is_power_of_two() && n > 1 && twiddles.len() == n / 2);
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            data.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let (half, stride) = (len / 2, n / len);
        for start in (0..n).step_by(len) {
            for k in 0..half {
                let twiddle = twiddles[k * stride];
                let twiddle = if inverse { twiddle.conj() } else { twiddle };
                let even = data[start + k];
                let odd = data[start + k + half].mul(twiddle);
                data[start + k] = even.add(odd);
                data[start + k + half] = even.sub(odd);
            }
        }
        len *= 2;
    }
    if inverse {
        let by = 1.0 / n as f32;
        for value in data.iter_mut() {
            *value = Complex::new(value.re * by, value.im * by);
        }
    }
}

/// `sum += x * h` over complex values held as separate real and imaginary
/// runs, which the compiler turns into vector code.
fn multiply_add(sum: (&mut [f32], &mut [f32]), x: (&[f32], &[f32]), h: (&[f32], &[f32])) {
    let n = sum.0.len();
    let (sum_re, sum_im) = (&mut sum.0[..n], &mut sum.1[..n]);
    let (x_re, x_im, h_re, h_im) = (&x.0[..n], &x.1[..n], &h.0[..n], &h.1[..n]);
    for bin in 0..n {
        sum_re[bin] += x_re[bin] * h_re[bin] - x_im[bin] * h_im[bin];
        sum_im[bin] += x_re[bin] * h_im[bin] + x_im[bin] * h_re[bin];
    }
}

/// Uniformly partitioned overlap-add convolution of one stream.
///
/// The console takes the impulse response already in its frequency-domain
/// layout: per channel a run of partitions, each `block` complex (real,
/// imaginary) float pairs, the first `block` bins of a `2 * block` point FFT
/// of a real window (the Nyquist bin is not stored; the upper half is the
/// conjugate mirror). Partition `k` is the window of `2 * block` samples
/// starting `k * block` into the filter, so each window's second half is the
/// next one's first; the overlap-add here wants `block` samples zero-padded,
/// so each partition keeps its window's first half. The IRs seen end in one
/// closing partition that is not a filter and starts with a word that is not
/// a finite float: the filter is the partitions before it.
///
/// Real signals have `block + 1` unique bins of a `2 * block` point FFT, so
/// the filters and the input history keep only those. Everything a block
/// needs is allocated here; partition `k` is first needed `k` blocks after
/// the start, so the filter is built one partition per block and a long one
/// does not stall the activation.
pub(crate) struct Convolver {
    block: usize,
    channels: usize,
    partitions: usize,
    /// Partitions of each channel's filter built so far.
    built: usize,
    /// The title's IR, until every partition is built.
    ir: Vec<f32>,
    ir_floats: usize,
    stereo_ir: bool,
    twiddles: Vec<Complex>,
    /// `[channel][partition][bin]`
    filter_re: Vec<f32>,
    filter_im: Vec<f32>,
    /// Input spectra, a ring of `partitions` slots: `[channel][slot][bin]`.
    history_re: Vec<f32>,
    history_im: Vec<f32>,
    /// The slot of the newest input spectrum.
    newest: usize,
    /// Samples carried from one output block to the next: `[channel][frame]`.
    tail: Vec<f32>,
    scratch: Vec<Complex>,
    sum_re: Vec<f32>,
    sum_im: Vec<f32>,
}

/// A float as a filter value: a stray word that is not a number would make
/// every output sample infinite, so it counts as zero.
fn finite(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

/// A zeroed run of `len` floats, or `None` when memory is short.
fn zeros(len: usize) -> Option<Vec<f32>> {
    let mut run = Vec::new();
    run.try_reserve_exact(len).ok()?;
    run.resize(len, 0.0);
    Some(run)
}

impl Convolver {
    /// `ir` holds `ir_floats` floats per channel with `stereo_ir`, else one
    /// filter of `ir_floats` floats feeds every channel.
    pub(crate) fn new(
        ir: Vec<f32>,
        ir_floats: usize,
        block: usize,
        channels: usize,
        stereo_ir: bool,
    ) -> Option<Self> {
        if block < 2 || !block.is_power_of_two() || !(1..=2).contains(&channels) {
            return None;
        }
        let stored = 2 * block;
        let sources = if stereo_ir { channels } else { 1 };
        if ir.len() < ir_floats.checked_mul(sources)? {
            return None;
        }
        let mut partitions = ir_floats / stored;
        if let Some(closing) = (0..partitions).find(|&k| !ir[k * stored].is_finite()) {
            partitions = closing;
        }
        if partitions == 0 {
            return None;
        }
        let bins = block + 1;
        let run = channels.checked_mul(partitions)?.checked_mul(bins)?;
        let mut convolver = Self {
            block,
            channels,
            partitions,
            built: 0,
            ir,
            ir_floats,
            stereo_ir,
            twiddles: twiddles(2 * block),
            filter_re: zeros(run)?,
            filter_im: zeros(run)?,
            history_re: zeros(run)?,
            history_im: zeros(run)?,
            newest: 0,
            tail: zeros(channels * block)?,
            scratch: vec![Complex::default(); 2 * block],
            sum_re: zeros(bins)?,
            sum_im: zeros(bins)?,
        };
        convolver.build_next();
        Some(convolver)
    }

    /// Builds partition `built` of every channel's filter from the title's
    /// window spectrum.
    fn build_next(&mut self) {
        let (block, bins, k) = (self.block, self.block + 1, self.built);
        if k >= self.partitions {
            return;
        }
        let fft_len = 2 * block;
        for channel in 0..self.channels {
            let source = if self.stereo_ir { channel } else { 0 };
            let at = source * self.ir_floats + k * fft_len;
            let spectrum = &mut self.scratch;
            for (bin, pair) in self.ir[at..at + fft_len].chunks_exact(2).enumerate() {
                spectrum[bin] = Complex::new(finite(pair[0]), finite(pair[1]));
            }
            spectrum[block] = Complex::default();
            for bin in 1..block {
                spectrum[fft_len - bin] = spectrum[bin].conj();
            }
            fft(spectrum, &self.twiddles, true);
            for sample in &mut spectrum[..block] {
                sample.im = 0.0;
            }
            spectrum[block..].fill(Complex::default());
            fft(spectrum, &self.twiddles, false);
            let to = (channel * self.partitions + k) * bins;
            for (bin, value) in spectrum[..bins].iter().enumerate() {
                self.filter_re[to + bin] = value.re;
                self.filter_im[to + bin] = value.im;
            }
        }
        self.built += 1;
        if self.built == self.partitions {
            self.ir = Vec::new();
        }
    }

    /// Convolves one block of `block` frames per channel, interleaved unless
    /// `deinterleaved`. `gains` is `[begin, end]`, ramped linearly over the
    /// block as the console command specifies.
    pub(crate) fn process(
        &mut self,
        input: &[f32],
        output: &mut [f32],
        gains: [f32; 2],
        deinterleaved: bool,
    ) -> bool {
        let (block, channels, partitions) = (self.block, self.channels, self.partitions);
        let (bins, fft_len) = (block + 1, 2 * block);
        if input.len() < block * channels || output.len() < block * channels {
            return false;
        }
        self.build_next();
        self.newest = (self.newest + 1) % partitions;
        let step = (gains[1] - gains[0]) / block as f32;
        for channel in 0..channels {
            let at = |frame: usize| {
                if deinterleaved {
                    channel * block + frame
                } else {
                    frame * channels + channel
                }
            };
            self.scratch.fill(Complex::default());
            for frame in 0..block {
                self.scratch[frame] = Complex::new(input[at(frame)], 0.0);
            }
            fft(&mut self.scratch, &self.twiddles, false);
            let ring = channel * partitions * bins;
            let newest = ring + self.newest * bins;
            for (bin, value) in self.scratch[..bins].iter().enumerate() {
                self.history_re[newest + bin] = value.re;
                self.history_im[newest + bin] = value.im;
            }

            self.sum_re.fill(0.0);
            self.sum_im.fill(0.0);
            let filters = channel * partitions * bins;
            for k in 0..self.built {
                let past = ring + (self.newest + partitions - k) % partitions * bins;
                let filter = filters + k * bins;
                multiply_add(
                    (&mut self.sum_re, &mut self.sum_im),
                    (
                        &self.history_re[past..past + bins],
                        &self.history_im[past..past + bins],
                    ),
                    (
                        &self.filter_re[filter..filter + bins],
                        &self.filter_im[filter..filter + bins],
                    ),
                );
            }
            for bin in 0..bins {
                self.scratch[bin] = Complex::new(self.sum_re[bin], self.sum_im[bin]);
            }
            for bin in 1..block {
                self.scratch[fft_len - bin] = self.scratch[bin].conj();
            }
            fft(&mut self.scratch, &self.twiddles, true);

            let tail = &mut self.tail[channel * block..(channel + 1) * block];
            for frame in 0..block {
                let wet = self.scratch[frame].re + tail[frame];
                output[at(frame)] = wet * (gains[0] + step * frame as f32);
                tail[frame] = self.scratch[block + frame].re;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A filter in the console's layout: partition `k` is the spectrum of
    /// the window `time[k * block..k * block + 2 * block]`, and with
    /// `closing` one last partition starts with a word that is not a float.
    fn console_ir(time: &[f32], block: usize, closing: bool) -> Vec<f32> {
        let partitions = time.len().div_ceil(block);
        let table = twiddles(2 * block);
        let mut out = Vec::with_capacity((partitions + 1) * block * 2);
        for k in 0..partitions {
            let mut spectrum = vec![Complex::default(); block * 2];
            for (i, slot) in spectrum.iter_mut().enumerate() {
                let sample = time.get(k * block + i).copied().unwrap_or(0.0);
                *slot = Complex::new(sample, 0.0);
            }
            fft(&mut spectrum, &table, false);
            for value in &spectrum[..block] {
                out.push(value.re);
                out.push(value.im);
            }
        }
        if closing {
            let mut trailer = vec![0.0f32; block * 2];
            trailer[0] = f32::NAN;
            out.extend(trailer);
        }
        out
    }

    /// Direct time-domain convolution, the reference for the FFT path.
    fn direct(input: &[f32], ir: &[f32]) -> Vec<f32> {
        let mut out = vec![0.0; input.len()];
        for (i, &x) in input.iter().enumerate() {
            for (j, &h) in ir.iter().enumerate() {
                if i + j < out.len() {
                    out[i + j] += x * h;
                }
            }
        }
        out
    }

    fn largest_error(a: &[f32], b: &[f32]) -> f32 {
        a.iter()
            .zip(b)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max)
    }

    /// Runs `input` through a mono convolver block by block.
    fn convolve(ir: Vec<f32>, input: &[f32], block: usize) -> Vec<f32> {
        let floats = ir.len();
        let mut convolver = Convolver::new(ir, floats, block, 1, false).unwrap();
        let mut output = vec![0.0f32; input.len()];
        for (chunk, out) in input.chunks(block).zip(output.chunks_mut(block)) {
            assert!(convolver.process(chunk, out, [1.0, 1.0], false));
        }
        output
    }

    fn noise(len: usize, seed: usize) -> Vec<f32> {
        (0..len)
            .map(|i| ((i * seed) % 97) as f32 / 97.0 - 0.5)
            .collect()
    }

    fn connect(base: &mut [u8], ir_seconds: u32) -> *mut Dsp {
        let mut dsp = std::ptr::null_mut();
        assert_eq!(
            XDspConnectWithMaximumStreamLimit(
                base.as_mut_ptr().cast(),
                base.len() as u32,
                ir_seconds,
                0x80,
                1,
                &mut dsp
            ),
            S_OK
        );
        dsp
    }

    fn submit(stream: *mut Stream, gains: [f32; 2], input: *const f32, output: *mut f32) {
        let command = Command {
            gains,
            input,
            output,
            reserved: 0,
        };
        assert_eq!(
            XDspSubmitCommand(stream, &command, std::ptr::null_mut()),
            S_OK
        );
    }

    #[test]
    fn fft_round_trips_a_real_signal() {
        let table = twiddles(16);
        let mut values: Vec<Complex> = (0..16)
            .map(|i| Complex::new((i as f32 * 0.3).sin(), 0.0))
            .collect();
        let original = values.clone();
        fft(&mut values, &table, false);
        fft(&mut values, &table, true);
        for (a, b) in values.iter().zip(&original) {
            assert!((a.re - b.re).abs() < 1e-5 && (a.im - b.im).abs() < 1e-5);
        }
    }

    #[test]
    fn the_console_layout_convolves_like_the_direct_sum() {
        const BLOCK: usize = 512;
        // Three partitions and a closing one, over six blocks: every
        // partition is built while the stream runs.
        let ir = noise(BLOCK * 3, 7919);
        let input = noise(BLOCK * 6, 104_729);
        let output = convolve(console_ir(&ir, BLOCK, true), &input, BLOCK);
        assert!(output.iter().all(|s| s.is_finite()));
        let error = largest_error(&output, &direct(&input, &ir));
        assert!(error < 0.02, "largest error {error}");
    }

    #[test]
    fn a_decaying_filter_over_several_blocks() {
        const BLOCK: usize = 1024;
        let input: Vec<f32> = (0..BLOCK * 4)
            .map(|i| (i as f32 * 0.07).sin() * 0.6)
            .collect();
        let ir: Vec<f32> = (0..BLOCK * 2)
            .map(|i| (-(i as f32) / 300.0).exp() * (i as f32 * 0.11).sin() * 0.2)
            .collect();
        let output = convolve(console_ir(&ir, BLOCK, false), &input, BLOCK);
        let error = largest_error(&output, &direct(&input, &ir));
        assert!(error < 0.02, "largest error {error}");
    }

    #[test]
    fn stereo_filters_keep_their_channels_in_both_layouts() {
        const BLOCK: usize = 512;
        let mut left = vec![0.0f32; BLOCK];
        left[0] = 1.0;
        let mut right = vec![0.0f32; BLOCK];
        right[4] = 0.5;
        let mut ir = console_ir(&left, BLOCK, false);
        let floats = ir.len();
        ir.extend(console_ir(&right, BLOCK, false));
        for deinterleaved in [false, true] {
            let mut convolver = Convolver::new(ir.clone(), floats, BLOCK, 2, true).unwrap();
            let place = |frame: usize, channel: usize| {
                if deinterleaved {
                    channel * BLOCK + frame
                } else {
                    frame * 2 + channel
                }
            };
            let mut input = vec![0.0f32; BLOCK * 2];
            input[place(0, 0)] = 1.0;
            input[place(0, 1)] = 1.0;
            let mut output = vec![0.0f32; BLOCK * 2];
            assert!(convolver.process(&input, &mut output, [1.0, 1.0], deinterleaved));
            assert!((output[place(0, 0)] - 1.0).abs() < 5e-3, "left passes");
            assert!(output[place(0, 1)].abs() < 5e-3, "right is late");
            assert!((output[place(4, 1)] - 0.5).abs() < 5e-3, "right echo");
        }
    }

    #[test]
    fn gains_ramp_over_the_block() {
        const BLOCK: usize = 512;
        let mut ir = vec![0.0f32; BLOCK];
        ir[0] = 1.0;
        let ir = console_ir(&ir, BLOCK, false);
        let floats = ir.len();
        let mut convolver = Convolver::new(ir, floats, BLOCK, 1, false).unwrap();
        let input = vec![1.0f32; BLOCK];
        let mut output = vec![0.0f32; BLOCK];
        assert!(convolver.process(&input, &mut output, [0.0, 1.0], false));
        assert!(output[0].abs() < 1e-3);
        // Without the Nyquist bin, a rebuilt impulse is off by a fraction of
        // a percent.
        assert!((output[BLOCK - 1] - 1.0).abs() < 5e-3, "{}", output[BLOCK - 1]);
        assert!((output[BLOCK / 2] - 0.5).abs() < 5e-3, "{}", output[BLOCK / 2]);
    }

    #[test]
    fn bad_layouts_and_buffers_are_refused() {
        const BLOCK: usize = 512;
        let ir = console_ir(&[0.0f32; BLOCK], BLOCK, false);
        let floats = ir.len();
        assert!(Convolver::new(ir.clone(), floats, 0, 1, false).is_none());
        assert!(Convolver::new(ir.clone(), floats, 384, 1, false).is_none());
        assert!(Convolver::new(ir.clone(), floats, BLOCK, 3, false).is_none());
        assert!(Convolver::new(ir.clone(), 4, BLOCK, 1, false).is_none());
        assert!(Convolver::new(ir.clone(), floats, BLOCK, 2, true).is_none());
        // Only a closing partition: no filter.
        let closing = console_ir(&[], BLOCK, true);
        assert!(Convolver::new(closing, BLOCK * 2, BLOCK, 1, false).is_none());
        let mut convolver = Convolver::new(ir, floats, BLOCK, 1, false).unwrap();
        assert!(!convolver.process(&[], &mut [], [1.0, 1.0], false));
    }

    #[test]
    fn convolution_stream_as_the_title_drives_it() {
        let mut base = vec![0u8; 0x10_0000];
        let dsp = connect(&mut base, 24);
        let ir = vec![0f32; 0x800];
        // Stereo convolution with option 2, as the title asks for.
        let desc = StreamDesc {
            kind: CONVOLUTION,
            options: 2,
            frames: 0x400,
            channels: 2,
            ir_floats: 0x800,
            ir: ir.as_ptr(),
        };
        let (mut status, mut stream) = (std::ptr::null(), std::ptr::null_mut());
        assert_eq!(XDspActivate(dsp, &desc, &mut status, &mut stream), S_OK);
        let mut output = vec![1f32; 0x800];
        let input = vec![0.5f32; 0x800];
        let command = Command {
            gains: [1.0, 1.0],
            input: input.as_ptr(),
            output: output.as_mut_ptr(),
            reserved: 0,
        };
        let mut ticket = 0;
        assert_eq!(XDspSubmitCommand(stream, &command, &mut ticket), S_OK);
        // SAFETY: the stream's status block.
        let (completed, result) = unsafe { ((*status).completed, (*status).result) };
        assert_eq!((completed, result), (ticket, S_OK));
        // An all-zero filter is silent.
        assert!(output.iter().all(|&s| s == 0.0));
        assert_eq!(XDspDeactivate(stream), S_OK);

        // Mono streams refuse stereo options; transforms are mono only.
        let bad = StreamDesc {
            channels: 1,
            ..desc
        };
        assert_eq!(
            XDspActivate(dsp, &bad, &mut status, &mut stream),
            E_INVALIDARG
        );
        let transform = StreamDesc {
            kind: 2,
            options: 0,
            channels: 1,
            ir_floats: 0,
            ir: std::ptr::null(),
            ..desc
        };
        assert_eq!(
            XDspActivate(dsp, &transform, &mut status, &mut stream),
            S_OK
        );
        let mut output = vec![1f32; 0x400];
        submit(stream, [1.0; 2], input.as_ptr(), output.as_mut_ptr());
        assert!(output.iter().all(|&s| s == 0.0), "transforms are silent");
        assert_eq!(XDspDeactivate(stream), S_OK);
        assert_eq!(XDspDisconnect(dsp), S_OK);
    }

    /// A filtered voice, as a title routes a phone call: a mono stream whose
    /// IR is longer than the connection's own memory block still plays,
    /// delayed and scaled as its filter says, also when processed in place.
    #[cfg(windows)]
    #[test]
    fn a_filter_longer_than_the_connection_block_plays_in_place() {
        const FRAMES: usize = 0x400;
        let mut base = vec![0u8; 0x1_0000];
        let dsp = connect(&mut base, 30);
        // Ten partitions (20,480 floats, more than the block holds): one tap
        // of 0.5, three frames into the second partition.
        let mut time = vec![0.0f32; FRAMES * 10];
        time[FRAMES + 3] = 0.5;
        let ir = console_ir(&time, FRAMES, true);
        assert!(size_of_val(ir.as_slice()) > base.len());
        let desc = StreamDesc {
            kind: CONVOLUTION,
            options: 0,
            frames: FRAMES as u32,
            channels: 1,
            ir_floats: ir.len() as u32,
            ir: ir.as_ptr(),
        };
        let (mut status, mut stream) = (std::ptr::null(), std::ptr::null_mut());
        assert_eq!(XDspActivate(dsp, &desc, &mut status, &mut stream), S_OK);
        let mut block = vec![0.0f32; FRAMES];
        block[0] = 1.0;
        submit(stream, [1.0; 2], block.as_ptr(), block.as_mut_ptr());
        assert!(block.iter().all(|s| s.abs() < 5e-3), "nothing before the tap");
        block.fill(0.0);
        submit(stream, [1.0; 2], block.as_ptr(), block.as_mut_ptr());
        assert!((block[3] - 0.5).abs() < 5e-3, "the tap, got {}", block[3]);
        assert_eq!(XDspDeactivate(stream), S_OK);
        assert_eq!(XDspDisconnect(dsp), S_OK);
    }

    /// A filter that cannot be read (here longer than the connection allows)
    /// leaves the voice audible: the input passes with the command's gains.
    #[cfg(windows)]
    #[test]
    fn an_unusable_filter_passes_the_input_through() {
        const FRAMES: usize = 0x200;
        let mut base = vec![0u8; 0x1_0000];
        let dsp = connect(&mut base, 0);
        let ir = console_ir(&vec![0.25f32; FRAMES * 4], FRAMES, false);
        let desc = StreamDesc {
            kind: CONVOLUTION,
            options: 2,
            frames: FRAMES as u32,
            channels: 2,
            ir_floats: ir.len() as u32,
            ir: ir.as_ptr(),
        };
        let (mut status, mut stream) = (std::ptr::null(), std::ptr::null_mut());
        assert_eq!(XDspActivate(dsp, &desc, &mut status, &mut stream), S_OK);
        // SAFETY: the stream made above.
        assert!(matches!(unsafe { &(*stream).work }, Work::Pass));
        let input = vec![0.5f32; FRAMES * 2];
        let mut output = vec![0.0f32; FRAMES * 2];
        submit(stream, [0.0, 1.0], input.as_ptr(), output.as_mut_ptr());
        // Deinterleaved: each channel ramps over its own run of frames.
        for channel in 0..2 {
            let run = &output[channel * FRAMES..(channel + 1) * FRAMES];
            assert_eq!(run[0], 0.0);
            assert!((run[FRAMES / 2] - 0.25).abs() < 1e-6);
        }
        // An input that cannot be read is silence, never stale samples.
        submit(stream, [1.0; 2], std::ptr::null(), output.as_mut_ptr());
        assert!(output.iter().all(|&s| s == 0.0));
        assert_eq!(XDspDeactivate(stream), S_OK);
        assert_eq!(XDspDisconnect(dsp), S_OK);
    }

    /// The cost of one block with the longest filter a connection allows
    /// (30 s, stereo, 1,024 frames): `cargo test --release -p vesper-hle
    /// --lib dsp::tests::block_cost -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn block_cost() {
        const BLOCK: usize = 1024;
        let time = noise(30 * SAMPLE_RATE, 31);
        let ir = console_ir(&time, BLOCK, true);
        let floats = ir.len();
        let started = std::time::Instant::now();
        let mut convolver = Convolver::new(ir, floats, BLOCK, 2, false).unwrap();
        let made = started.elapsed();
        let input = noise(BLOCK * 2, 17);
        let mut output = vec![0.0f32; BLOCK * 2];
        // Past the building, every partition in use.
        let blocks = convolver.partitions + 200;
        let mut slowest = std::time::Duration::ZERO;
        let mut steady = std::time::Duration::ZERO;
        for index in 0..blocks {
            let started = std::time::Instant::now();
            assert!(convolver.process(&input, &mut output, [1.0; 2], false));
            let took = started.elapsed();
            slowest = slowest.max(took);
            if index >= convolver.partitions {
                steady += took;
            }
        }
        println!(
            "partitions {}, activation {made:?}, steady block {:?}, slowest block {slowest:?}, block period {:?}",
            convolver.partitions,
            steady / 200,
            std::time::Duration::from_secs_f64(BLOCK as f64 / SAMPLE_RATE as f64),
        );
    }
}
