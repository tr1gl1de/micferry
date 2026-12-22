//! Streaming conversion of any microphone format to 16 kHz mono 16-bit.

use crate::protocol::SAMPLE_RATE;
use std::f64::consts::PI;

/// Zero crossings of the sinc on each side of its centre.
const LOBES: f64 = 16.0;

/// Windowed-sinc resampler. Plain linear interpolation would fold the sound
/// above 8 kHz back into speech.
pub struct Resampler {
    channels: usize,
    /// Input samples per output sample.
    step: f64,
    /// Low-pass cutoff relative to the input rate, in cycles per sample.
    cutoff: f64,
    half: usize,
    history: Vec<f32>,
    /// Position of the next output sample inside `history`.
    pos: f64,
    /// A frame split between two callbacks.
    partial: Vec<f32>,
}

impl Resampler {
    pub fn new(input_rate: u32, channels: u16) -> Self {
        let step = f64::from(input_rate) / f64::from(SAMPLE_RATE);
        let cutoff = 0.5 / step.max(1.0) * if step > 1.0 { 0.94 } else { 1.0 };
        let half = (LOBES / (2.0 * cutoff)).ceil() as usize;
        Self {
            channels: usize::from(channels.max(1)),
            step,
            cutoff,
            half,
            history: vec![0.0; half],
            pos: half as f64,
            partial: Vec::new(),
        }
    }

    /// Feeds interleaved samples and appends the converted ones to `out`.
    pub fn push(&mut self, input: &[f32], out: &mut Vec<i16>) {
        self.partial.extend_from_slice(input);
        let whole = self.partial.len() / self.channels * self.channels;
        for frame in self.partial[..whole].chunks_exact(self.channels) {
            self.history
                .push(frame.iter().sum::<f32>() / self.channels as f32);
        }
        self.partial.drain(..whole);

        while self.pos as usize + self.half < self.history.len() {
            let sample = if self.step == 1.0 {
                f64::from(self.history[self.pos as usize])
            } else {
                self.interpolate()
            };
            out.push((sample * 32_768.0).round().clamp(-32_768.0, 32_767.0) as i16);
            self.pos += self.step;
        }
        let used = (self.pos as usize)
            .saturating_sub(self.half)
            .min(self.history.len());
        self.history.drain(..used);
        self.pos -= used as f64;
    }

    fn interpolate(&self) -> f64 {
        let centre = self.pos as usize;
        let from = (centre + 1).saturating_sub(self.half);
        let to = (centre + self.half).min(self.history.len() - 1);
        let mut sum = 0.0;
        for (i, &s) in self.history[from..=to].iter().enumerate() {
            let d = (from + i) as f64 - self.pos;
            let x = d / self.half as f64;
            if x.abs() >= 1.0 {
                continue;
            }
            let window = 0.42 + 0.5 * (PI * x).cos() + 0.08 * (2.0 * PI * x).cos();
            let arg = 2.0 * self.cutoff * d;
            let sinc = if arg.abs() < 1e-9 {
                1.0
            } else {
                (PI * arg).sin() / (PI * arg)
            };
            sum += f64::from(s) * 2.0 * self.cutoff * sinc * window;
        }
        sum
    }
}

/// Loudness from 0.0 to 1.0.
pub fn rms(samples: &[i16]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f64 = samples.iter().map(|&s| f64::from(s).powi(2)).sum();
    ((sum / samples.len() as f64).sqrt() / 32_768.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(rate: u32, channels: u16, hz: f64, chunk: usize) -> Vec<i16> {
        let mut input = Vec::new();
        for i in 0..rate {
            let s = 0.5 * (2.0 * PI * hz * f64::from(i) / f64::from(rate)).sin();
            input.extend(std::iter::repeat_n(s as f32, channels.into()));
        }
        let mut r = Resampler::new(rate, channels);
        let mut out = Vec::new();
        for c in input.chunks(chunk) {
            r.push(c, &mut out);
        }
        out
    }

    fn frequency(s: &[i16]) -> f64 {
        let ups = s.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
        ups as f64 * 16_000.0 / s.len() as f64
    }

    #[test]
    fn keeps_pitch_length_and_loudness() {
        for rate in [8_000, 16_000, 24_000, 44_100, 48_000, 96_000] {
            for channels in [1, 2] {
                // 333 also splits stereo frames between callbacks.
                let out = convert(rate, channels, 440.0, 333);
                assert!(out.len().abs_diff(16_000) < 60, "{rate}: {}", out.len());
                assert!((frequency(&out) - 440.0).abs() < 5.0, "{rate}");
                assert!((rms(&out) - 0.3535).abs() < 0.01, "{rate}: {}", rms(&out));
            }
        }
    }

    #[test]
    fn removes_sound_that_would_alias() {
        let out = convert(48_000, 1, 12_000.0, 480);
        assert!(rms(&out[200..]) < 0.001, "{}", rms(&out[200..]));
    }

    #[test]
    fn clips_instead_of_wrapping() {
        let mut out = Vec::new();
        Resampler::new(16_000, 1).push(&[2.0; 100], &mut out);
        assert!(out.iter().skip(20).all(|&s| s == i16::MAX));
    }
}
