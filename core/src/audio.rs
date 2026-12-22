//! Sound sources. The microphone is on only between `start` and `stop`.

use crate::protocol::{FRAME_SAMPLES, SAMPLE_RATE};
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub enum Captured {
    /// 16 kHz mono sound of any length.
    Samples(Vec<i16>),
    /// The microphone does not work now. The source keeps trying.
    Problem(String),
}

pub type Sink = Arc<dyn Fn(Captured) + Send + Sync>;

pub trait AudioSource: Send {
    fn start(&mut self, sink: Sink);
    fn stop(&mut self);
}

/// A thread that runs until told to stop.
#[derive(Default)]
struct Worker(Option<(mpsc::Sender<()>, JoinHandle<()>)>);

impl Worker {
    fn start(&mut self, body: impl FnOnce(mpsc::Receiver<()>) + Send + 'static) {
        self.stop();
        let (tx, rx) = mpsc::channel();
        self.0 = Some((tx, std::thread::spawn(move || body(rx))));
    }

    fn stop(&mut self) {
        if let Some((tx, thread)) = self.0.take() {
            drop(tx);
            let _ = thread.join();
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop();
    }
}

/// True when the worker has to finish.
fn wait(stop: &mpsc::Receiver<()>, time: Duration) -> bool {
    !matches!(stop.recv_timeout(time), Err(RecvTimeoutError::Timeout))
}

/// A sine wave instead of a microphone, to check everything else.
pub struct Tone {
    hz: f32,
    worker: Worker,
}

impl Tone {
    pub fn new(hz: f32) -> Self {
        Self {
            hz,
            worker: Worker::default(),
        }
    }
}

impl AudioSource for Tone {
    fn start(&mut self, sink: Sink) {
        let hz = f64::from(self.hz);
        self.worker.start(move |stop| {
            let started = Instant::now();
            let mut sent = 0u64;
            loop {
                let samples = (0..FRAME_SAMPLES as u64)
                    .map(|i| {
                        let t = (sent + i) as f64 / f64::from(SAMPLE_RATE);
                        ((t * hz * std::f64::consts::TAU).sin() * 16_384.0) as i16
                    })
                    .collect();
                sink(Captured::Samples(samples));
                sent += FRAME_SAMPLES as u64;
                let due = Duration::from_millis(sent * 1_000 / u64::from(SAMPLE_RATE));
                if wait(&stop, due.saturating_sub(started.elapsed())) {
                    break;
                }
            }
        });
    }

    fn stop(&mut self) {
        self.worker.stop();
    }
}

/// A microphone as shown to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MicInfo {
    pub name: String,
    pub is_default: bool,
}

#[cfg(any(target_os = "macos", windows))]
pub use device::{Microphone, list_microphones};

#[cfg(any(target_os = "macos", windows))]
mod device {
    use super::*;
    use crate::resample::Resampler;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{Device, ErrorKind, FromSample, SampleFormat, SizedSample, Stream};

    fn name(device: &Device) -> String {
        device
            .description()
            .map_or_else(|_| "?".into(), |d| d.name().to_owned())
    }

    pub fn list_microphones() -> Result<Vec<MicInfo>, String> {
        let host = cpal::default_host();
        let default = host.default_input_device();
        let devices = host.input_devices().map_err(|e| e.to_string())?;
        Ok(devices
            .map(|d| MicInfo {
                is_default: default.as_ref() == Some(&d),
                name: name(&d),
            })
            .collect())
    }

    /// A real microphone: the chosen one, or whatever the system uses.
    pub struct Microphone {
        name: Option<String>,
        worker: Worker,
    }

    impl Microphone {
        pub fn new(name: Option<String>) -> Self {
            Self {
                name,
                worker: Worker::default(),
            }
        }
    }

    impl AudioSource for Microphone {
        fn start(&mut self, sink: Sink) {
            let name = self.name.clone();
            // Audio streams must stay on the thread that created them.
            self.worker.start(move |stop| {
                loop {
                    let (failed, failure) = mpsc::channel();
                    let stream = open(name.as_deref(), sink.clone(), failed);
                    let problem = match &stream {
                        Ok(_) => loop {
                            match failure.try_recv() {
                                Ok(why) => break why,
                                Err(_) if wait(&stop, Duration::from_millis(50)) => return,
                                Err(_) => {}
                            }
                        },
                        Err(why) => why.clone(),
                    };
                    drop(stream);
                    sink(Captured::Problem(problem));
                    if wait(&stop, Duration::from_millis(500)) {
                        return;
                    }
                }
            });
        }

        fn stop(&mut self) {
            self.worker.stop();
        }
    }

    fn open(
        wanted: Option<&str>,
        sink: Sink,
        failed: mpsc::Sender<String>,
    ) -> Result<Stream, String> {
        let host = cpal::default_host();
        let device = match wanted {
            None => host
                .default_input_device()
                .ok_or("no microphone is connected")?,
            Some(wanted) => host
                .input_devices()
                .map_err(|e| e.to_string())?
                .find(|d| name(d) == wanted)
                .ok_or_else(|| format!("microphone \"{wanted}\" is not connected"))?,
        };
        let format = device.default_input_config().map_err(|e| e.to_string())?;
        let stream = match format.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, format.config(), sink, failed),
            SampleFormat::I16 => build::<i16>(&device, format.config(), sink, failed),
            SampleFormat::I32 => build::<i32>(&device, format.config(), sink, failed),
            SampleFormat::U8 => build::<u8>(&device, format.config(), sink, failed),
            SampleFormat::I24 => build::<cpal::I24>(&device, format.config(), sink, failed),
            other => Err(format!("unsupported microphone format {other}")),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(stream)
    }

    fn build<T>(
        device: &Device,
        config: cpal::StreamConfig,
        sink: Sink,
        failed: mpsc::Sender<String>,
    ) -> Result<Stream, String>
    where
        T: SizedSample,
        f32: FromSample<T>,
    {
        let mut resampler = Resampler::new(config.sample_rate, config.channels);
        let mut floats = Vec::new();
        let on_data = move |data: &[T], _: &cpal::InputCallbackInfo| {
            floats.clear();
            floats.extend(data.iter().map(|&s| cpal::Sample::to_sample::<f32>(s)));
            let mut samples = Vec::new();
            resampler.push(&floats, &mut samples);
            if !samples.is_empty() {
                sink(Captured::Samples(samples));
            }
        };
        let on_error = move |e: cpal::Error| match e.kind() {
            ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied | ErrorKind::Xrun => {}
            _ => {
                let _ = failed.send(e.to_string());
            }
        };
        device
            .build_input_stream::<T, _, _>(config, on_data, on_error, None)
            .map_err(|e| e.to_string())
    }
}
