//! Keeps one server supplied with sound and reconnects when needed.

use crate::audio::{AudioSource, Captured, Sink};
use crate::backoff::Backoff;
use crate::deploy::Agents;
use crate::protocol::{Event, FRAME_SAMPLES, Frame, PROTOCOL_VERSION};
use crate::queue::FrameQueue;
use crate::resample::rms;
use crate::transport::{ConnectError, Transport};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

const TICK: Duration = Duration::from_millis(100);
const PING_EVERY: Duration = Duration::from_secs(3);
/// No answer for this long means that the connection is dead.
const PONG_TIMEOUT: Duration = Duration::from_secs(12);
/// After the computer slept, a dead connection should be noticed at once.
const PONG_TIMEOUT_AFTER_SLEEP: Duration = Duration::from_secs(3);
/// Covers slow proxies, and logins that hang without a word.
const HELLO_TIMEOUT: Duration = Duration::from_secs(40);
/// A working microphone is never perfectly silent for this long.
const SILENCE_LIMIT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Connecting,
    /// The Linux part is being installed or updated.
    Installing,
    /// Everything is ready; the microphone is off until somebody listens.
    /// `command` starts Claude Code on the server.
    Ready {
        command: String,
    },
    /// The microphone is on.
    Recording,
    /// Loudness of the sound being sent, about ten times a second.
    Level(f32),
    MicProblem(String),
    /// Only zeros come from the microphone: usually a missing permission.
    MicSilent,
    Reconnecting {
        why: ConnectError,
        delay: Duration,
    },
}

/// Why `run` returned. Every reason needs the user's attention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stopped {
    ByUser,
    /// Another device connected to the same server.
    Replaced,
    MissingPackages(Vec<String>),
    Connect(ConnectError),
    Agent(String),
}

pub struct Options {
    /// Keep the microphone on even if nobody listens.
    pub always_on: bool,
}

pub struct Session<'a> {
    pub transport: &'a dyn Transport,
    pub agents: &'a Agents,
    pub source: &'a mut dyn AudioSource,
    pub options: Options,
    pub stop: &'a AtomicBool,
    pub on_status: &'a mut dyn FnMut(Status),
}

/// How a single connection ended.
enum End {
    Final(Stopped),
    Failed(ConnectError),
    NeedAgent(String),
}

/// Kills the process if it is still running.
struct Guard(Child);

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Runs ssh so that Ctrl+C in our terminal does not reach it: we say goodbye
/// to the server first.
fn spawn(mut cmd: Command) -> Result<Guard, ConnectError> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match cmd.spawn() {
        Ok(child) => Ok(Guard(child)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(ConnectError::NoSsh),
        Err(e) => Err(ConnectError::Lost(e.to_string())),
    }
}

/// Collects text in the background. Waits a little for the rest of it when
/// asked, but not forever: a helper of ssh may keep the pipe open.
struct Collected(Arc<Mutex<Vec<u8>>>, Receiver<()>);

impl Collected {
    fn new(mut from: impl Read + Send + 'static) -> Self {
        const LIMIT: usize = 64 * 1024;
        let text = Arc::new(Mutex::new(Vec::new()));
        let (done, finished) = mpsc::channel();
        let copy = text.clone();
        std::thread::spawn(move || {
            let _done = done;
            let mut buf = [0u8; 1024];
            while let Ok(n @ 1..) = from.read(&mut buf) {
                let mut text = copy.lock().unwrap();
                if text.len() < LIMIT {
                    text.extend_from_slice(&buf[..n]);
                }
            }
        });
        Self(text, finished)
    }

    fn text(&self) -> String {
        let _ = self.1.recv_timeout(Duration::from_secs(1));
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

enum Input {
    Remote(Event),
    Eof,
    Level(f32),
    MicProblem(String),
    MicSilent,
}

impl Session<'_> {
    /// Blocks until the user stops it or cannot be spared from acting.
    pub fn run(mut self) -> Stopped {
        let mut backoff = Backoff::default();
        let mut connected_before = false;
        let mut installed = false;
        loop {
            (self.on_status)(Status::Connecting);
            let mut connected = false;
            let end = self.connect(&mut connected);
            self.source.stop();
            if connected {
                backoff.reset();
                connected_before = true;
                installed = false;
            }
            let why = match end {
                End::Final(stopped) => return stopped,
                End::NeedAgent(_) if installed => {
                    return Stopped::Agent(
                        "the Linux part does not start after installation".into(),
                    );
                }
                End::NeedAgent(arch) => {
                    (self.on_status)(Status::Installing);
                    match self.install(&arch) {
                        Ok(()) => {
                            installed = true;
                            continue;
                        }
                        Err(End::Final(stopped)) => return stopped,
                        Err(End::Failed(why)) => why,
                        Err(End::NeedAgent(_)) => unreachable!("installation never asks for it"),
                    }
                }
                End::Failed(why) => why,
            };
            if self.stopping() {
                return Stopped::ByUser;
            }
            if why.is_fatal(connected_before) {
                return Stopped::Connect(why);
            }
            let delay = backoff.next_delay();
            (self.on_status)(Status::Reconnecting { why, delay });
            let until = Instant::now() + delay;
            while Instant::now() < until {
                if self.stopping() {
                    return Stopped::ByUser;
                }
                std::thread::sleep(TICK.min(until.saturating_duration_since(Instant::now())));
            }
        }
    }

    fn stopping(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn install(&mut self, arch: &str) -> Result<(), End> {
        let Some(binary) = self.agents.get(arch).map(<[u8]>::to_vec) else {
            let why = format!("servers with a {arch} processor are not supported");
            return Err(End::Final(Stopped::Agent(why)));
        };
        let cmd = self.transport.command(&self.agents.install_script());
        let mut ssh = spawn(cmd).map_err(End::Failed)?;
        let mut stdin = ssh.0.stdin.take().expect("piped");
        let stderr = Collected::new(ssh.0.stderr.take().expect("piped"));
        let _stdout = Collected::new(ssh.0.stdout.take().expect("piped"));
        std::thread::spawn(move || {
            let _ = stdin.write_all(&binary);
        });
        loop {
            if self.stopping() {
                return Err(End::Final(Stopped::ByUser));
            }
            match ssh.0.try_wait() {
                Ok(None) => std::thread::sleep(TICK),
                Ok(Some(status)) if status.success() => return Ok(()),
                // 255 is ssh itself, anything else comes from the script.
                Ok(Some(status)) if status.code() != Some(255) => {
                    let text = stderr.text();
                    let why = text.trim().lines().last().unwrap_or("unknown error");
                    let why = format!("installation on the server failed: {why}");
                    return Err(End::Final(Stopped::Agent(why)));
                }
                _ => {
                    let why = ConnectError::from_ssh_stderr(&stderr.text());
                    return Err(End::Failed(why));
                }
            }
        }
    }

    fn connect(&mut self, connected: &mut bool) -> End {
        let cmd = self.transport.command(&self.agents.serve_script());
        let mut ssh = match spawn(cmd) {
            Ok(ssh) => ssh,
            Err(why) => return End::Failed(why),
        };
        let mut stdin = ssh.0.stdin.take().expect("piped");
        let stdout = ssh.0.stdout.take().expect("piped");
        let stderr = Collected::new(ssh.0.stderr.take().expect("piped"));

        let queue = Arc::new(FrameQueue::default());
        let outgoing = queue.clone();
        std::thread::spawn(move || {
            while let Some(frame) = outgoing.pop() {
                if frame.write_to(&mut stdin).is_err() {
                    outgoing.close();
                    break;
                }
            }
        });
        let (tx, rx) = mpsc::channel();
        let events = tx.clone();
        std::thread::spawn(move || {
            let mut lines = BufReader::new(stdout).split(b'\n');
            while let Some(Ok(line)) = lines.next() {
                if let Some(e) = Event::parse(&String::from_utf8_lossy(&line))
                    && events.send(Input::Remote(e)).is_err()
                {
                    return;
                }
            }
            let _ = events.send(Input::Eof);
        });

        let end = self.converse(&queue, &tx, &rx, &stderr, connected);
        self.source.stop();
        if matches!(end, End::Final(Stopped::ByUser)) {
            // Let the server clean up, but do not wait for a dead one.
            queue.push(Frame::Bye);
            queue.close();
            let until = Instant::now() + Duration::from_secs(4);
            while matches!(ssh.0.try_wait(), Ok(None)) && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        queue.close();
        end
    }

    fn converse(
        &mut self,
        queue: &Arc<FrameQueue>,
        tx: &Sender<Input>,
        rx: &Receiver<Input>,
        stderr: &Collected,
        connected: &mut bool,
    ) -> End {
        let mut deadline = Instant::now() + HELLO_TIMEOUT;
        let mut next_ping = Instant::now();
        let mut recording = false;
        let mut command = String::new();
        let mut clock = SystemTime::now();
        loop {
            if self.stopping() {
                return End::Final(Stopped::ByUser);
            }
            let input = rx.recv_timeout(TICK);

            // The wall clock jumps over the time spent asleep.
            let slept = clock.elapsed().unwrap_or_default() > Duration::from_secs(10);
            clock = SystemTime::now();
            if *connected && (slept || Instant::now() >= next_ping) {
                queue.push(Frame::Ping);
                next_ping = Instant::now() + PING_EVERY;
                if slept {
                    deadline = deadline.min(Instant::now() + PONG_TIMEOUT_AFTER_SLEEP);
                }
            }

            let event = match input {
                Ok(Input::Remote(event)) => event,
                Ok(Input::Eof) => {
                    return End::Failed(ConnectError::from_ssh_stderr(&stderr.text()));
                }
                Ok(Input::Level(level)) => {
                    if recording {
                        (self.on_status)(Status::Level(level));
                    }
                    continue;
                }
                Ok(Input::MicProblem(why)) => {
                    (self.on_status)(Status::MicProblem(why));
                    continue;
                }
                Ok(Input::MicSilent) => {
                    (self.on_status)(Status::MicSilent);
                    continue;
                }
                Err(RecvTimeoutError::Timeout) if Instant::now() < deadline => continue,
                Err(_) => {
                    return End::Failed(ConnectError::Lost("the server does not respond".into()));
                }
            };
            if *connected {
                deadline = Instant::now() + PONG_TIMEOUT;
            }
            match event {
                Event::Hello { protocol, .. } if protocol != PROTOCOL_VERSION => {
                    let why = format!("unexpected protocol version {protocol}");
                    return End::Final(Stopped::Agent(why));
                }
                Event::Hello { command: name, .. } => {
                    *connected = true;
                    command = name;
                    deadline = Instant::now() + PONG_TIMEOUT;
                    (self.on_status)(Status::Ready {
                        command: command.clone(),
                    });
                    if self.options.always_on {
                        self.source.start(sink(queue.clone(), tx.clone()));
                    }
                }
                Event::Listening(on) if on != recording => {
                    recording = on;
                    if !self.options.always_on {
                        if on {
                            self.source.start(sink(queue.clone(), tx.clone()));
                        } else {
                            self.source.stop();
                        }
                    }
                    (self.on_status)(if on {
                        Status::Recording
                    } else {
                        Status::Ready {
                            command: command.clone(),
                        }
                    });
                }
                Event::Listening(_) | Event::Pong => {}
                Event::Replaced => return End::Final(Stopped::Replaced),
                Event::MissingPackages(p) => return End::Final(Stopped::MissingPackages(p)),
                Event::NeedAgent { arch } => return End::NeedAgent(arch),
                Event::Failed(why) => return End::Final(Stopped::Agent(why)),
            }
        }
    }
}

/// One clock for all recordings: the agent compares stamps between them.
fn clock_ms() -> u32 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u32
}

/// Cuts sound into frames, stamps them and measures loudness.
fn sink(queue: Arc<FrameQueue>, tx: Sender<Input>) -> Sink {
    struct State {
        pending: Vec<i16>,
        level: Vec<i16>,
        zeros: usize,
    }
    let state = Mutex::new(State {
        pending: Vec::new(),
        level: Vec::new(),
        zeros: 0,
    });
    Arc::new(move |captured| {
        let samples = match captured {
            Captured::Samples(samples) => samples,
            Captured::Problem(why) => {
                let _ = tx.send(Input::MicProblem(why));
                return;
            }
        };
        let mut s = state.lock().unwrap();
        if samples.iter().all(|&x| x == 0) {
            let limit = SILENCE_LIMIT.as_millis() as usize * 16;
            let before = s.zeros;
            s.zeros += samples.len();
            if before < limit && s.zeros >= limit {
                let _ = tx.send(Input::MicSilent);
            }
        } else {
            s.zeros = 0;
        }
        s.level.extend_from_slice(&samples);
        if s.level.len() >= 1_600 {
            let _ = tx.send(Input::Level(rms(&s.level)));
            s.level.clear();
        }
        s.pending.extend(samples);
        while s.pending.len() >= FRAME_SAMPLES {
            queue.push(Frame::Audio {
                at_ms: clock_ms(),
                samples: s.pending.drain(..FRAME_SAMPLES).collect(),
            });
        }
    })
}
