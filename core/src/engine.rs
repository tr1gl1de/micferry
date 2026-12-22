//! Runs sessions in the background for an interface: start, stop, switch,
//! and one value that describes everything there is to show.

use crate::audio::{AudioSource, Captured, Sink};
use crate::deploy::{Agents, install_command};
use crate::resample::rms;
use crate::session::{Options, Session, Status, Stopped};
use crate::transport::{ConnectError, Transport};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    #[default]
    Off,
    Connecting,
    Installing,
    Ready,
    Recording,
    /// The connection broke; it is being restored.
    Retrying,
    /// The user has to do something: see `View::problem`.
    Problem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProblemKind {
    BadAddress,
    Unreachable,
    Denied,
    HostKeyChanged,
    HostKeyUnknown,
    NotLinux,
    NoSsh,
    Lost,
    Replaced,
    MissingPackages,
    Agent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub kind: ProblemKind,
    /// Technical text, or the command that installs missing packages.
    pub detail: String,
    /// What `login::install` has to install.
    pub packages: Vec<String>,
}

impl From<&ConnectError> for Problem {
    fn from(e: &ConnectError) -> Self {
        let kind = match e {
            ConnectError::BadAddress => ProblemKind::BadAddress,
            ConnectError::Unreachable => ProblemKind::Unreachable,
            ConnectError::Denied => ProblemKind::Denied,
            ConnectError::HostKeyChanged => ProblemKind::HostKeyChanged,
            ConnectError::HostKeyUnknown => ProblemKind::HostKeyUnknown,
            ConnectError::NotLinux => ProblemKind::NotLinux,
            ConnectError::NoSsh => ProblemKind::NoSsh,
            ConnectError::Lost(_) => ProblemKind::Lost,
        };
        let detail = match e {
            ConnectError::Lost(why) => why.clone(),
            _ => String::new(),
        };
        Self {
            kind,
            detail,
            packages: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub phase: Phase,
    /// The command that starts Claude Code on the server, once it is known.
    pub command: String,
    /// Set in `Problem` and `Retrying`.
    pub problem: Option<Problem>,
    /// Why the microphone does not work.
    pub mic_problem: Option<String>,
    /// The microphone gives nothing but zeros: usually a missing permission.
    pub mic_silent: bool,
    /// The microphone is being tried out without any connection.
    pub testing: bool,
}

pub enum Change {
    View(View),
    /// Loudness from 0 to 1, about ten times a second.
    Level(f32),
}

type MakeSource = Box<dyn Fn() -> Box<dyn AudioSource> + Send + Sync>;

struct Run {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

#[derive(Default)]
struct State {
    view: View,
    /// Changes with every start and stop: late news from older sessions must
    /// not be shown.
    generation: u64,
    run: Option<Run>,
}

struct Inner {
    state: Mutex<State>,
    test: Mutex<Option<Box<dyn AudioSource>>>,
    make_source: MakeSource,
    on_change: Box<dyn Fn(Change) + Send + Sync>,
}

/// Clones share the same state.
#[derive(Clone)]
pub struct Engine(Arc<Inner>);

impl Engine {
    /// `on_change` is called from other threads and must return quickly.
    pub fn new(
        make_source: impl Fn() -> Box<dyn AudioSource> + Send + Sync + 'static,
        on_change: impl Fn(Change) + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(Inner {
            state: Mutex::default(),
            test: Mutex::default(),
            make_source: Box::new(make_source),
            on_change: Box::new(on_change),
        }))
    }

    pub fn view(&self) -> View {
        self.0.state.lock().unwrap().view.clone()
    }

    fn edit(&self, state: &mut State, change: impl FnOnce(&mut View)) {
        let before = state.view.clone();
        change(&mut state.view);
        if state.view != before {
            (self.0.on_change)(Change::View(state.view.clone()));
        }
    }

    /// Connects, replacing the current connection if there is one.
    pub fn connect(&self, transport: Arc<dyn Transport>, agents: Arc<Agents>, always_on: bool) {
        self.stop_test();
        let mut state = self.0.state.lock().unwrap();
        state.generation += 1;
        let generation = state.generation;
        let previous = state.run.take();
        if let Some(run) = &previous {
            run.stop.store(true, Ordering::Relaxed);
        }
        let stop = Arc::new(AtomicBool::new(false));
        let engine = self.clone();
        let stopping = stop.clone();
        let thread = std::thread::spawn(move || {
            // Let it say goodbye to the server first.
            if let Some(run) = previous {
                let _ = run.thread.join();
            }
            let mut source = (engine.0.make_source)();
            let stopped = Session {
                transport: transport.as_ref(),
                agents: &agents,
                source: source.as_mut(),
                options: Options { always_on },
                stop: &stopping,
                on_status: &mut |status| engine.on_status(generation, status),
            }
            .run();
            engine.on_stopped(generation, stopped);
        });
        state.run = Some(Run { stop, thread });
        self.edit(&mut state, |v| {
            *v = View {
                phase: Phase::Connecting,
                ..View::default()
            }
        });
    }

    pub fn disconnect(&self) {
        let mut state = self.0.state.lock().unwrap();
        state.generation += 1;
        if let Some(run) = &state.run {
            run.stop.store(true, Ordering::Relaxed);
        }
        self.edit(&mut state, |v| {
            *v = View {
                testing: v.testing,
                ..View::default()
            }
        });
    }

    /// Disconnects and waits until the server has been told, a few seconds
    /// at most.
    pub fn shutdown(&self) {
        self.stop_test();
        self.disconnect();
        let run = self.0.state.lock().unwrap().run.take();
        if let Some(run) = run {
            let _ = run.thread.join();
        }
    }

    fn on_status(&self, generation: u64, status: Status) {
        if status == Status::Recording {
            self.stop_test();
        }
        let mut state = self.0.state.lock().unwrap();
        if state.generation != generation {
            return;
        }
        let level = match status {
            Status::Level(level) => Some(level),
            _ => None,
        };
        self.edit(&mut state, |v| match status {
            Status::Connecting => v.phase = Phase::Connecting,
            Status::Installing => v.phase = Phase::Installing,
            Status::Ready { command } => {
                v.phase = Phase::Ready;
                v.command = command;
                v.problem = None;
            }
            Status::Recording => {
                v.phase = Phase::Recording;
                v.mic_problem = None;
                v.mic_silent = false;
            }
            Status::Level(level) => {
                if level > 0.0 {
                    v.mic_problem = None;
                    v.mic_silent = false;
                }
            }
            Status::MicProblem(why) => v.mic_problem = Some(why),
            Status::MicSilent => v.mic_silent = true,
            Status::Reconnecting { why, .. } => {
                v.phase = Phase::Retrying;
                v.problem = Some(Problem::from(&why));
            }
        });
        if let Some(level) = level {
            (self.0.on_change)(Change::Level(level));
        }
    }

    fn on_stopped(&self, generation: u64, stopped: Stopped) {
        let problem = |kind, detail: String| {
            Some(Problem {
                kind,
                detail,
                packages: Vec::new(),
            })
        };
        let problem = match stopped {
            Stopped::ByUser => None,
            Stopped::Replaced => problem(ProblemKind::Replaced, String::new()),
            Stopped::Connect(why) => Some(Problem::from(&why)),
            Stopped::Agent(why) => problem(ProblemKind::Agent, why),
            Stopped::MissingPackages(packages) => match install_command(&packages) {
                Some(detail) => Some(Problem {
                    kind: ProblemKind::MissingPackages,
                    detail,
                    packages,
                }),
                None => problem(ProblemKind::Agent, "impossible package names".into()),
            },
        };
        let mut state = self.0.state.lock().unwrap();
        if state.generation == generation {
            self.edit(&mut state, |v| {
                *v = View {
                    phase: problem.as_ref().map_or(Phase::Off, |_| Phase::Problem),
                    problem,
                    ..View::default()
                }
            });
        }
    }

    /// Turns the microphone on just to show how loud it is. The sound goes
    /// nowhere.
    pub fn start_test(&self) {
        let mut test = self.0.test.lock().unwrap();
        if self.view().phase == Phase::Recording {
            return;
        }
        let mut source = (self.0.make_source)();
        source.start(self.meter());
        // Dropping the previous one turns it off.
        *test = Some(source);
        let mut state = self.0.state.lock().unwrap();
        self.edit(&mut state, |v| {
            v.testing = true;
            v.mic_problem = None;
            v.mic_silent = false;
        });
    }

    pub fn stop_test(&self) {
        let source = self.0.test.lock().unwrap().take();
        // Waits for its thread, so no lock may be held here.
        drop(source);
        let mut state = self.0.state.lock().unwrap();
        self.edit(&mut state, |v| v.testing = false);
    }

    fn meter(&self) -> Sink {
        /// A tenth of a second at 16 kHz.
        const CHUNK: usize = 1_600;
        let engine = self.clone();
        let heard = Mutex::new((Vec::new(), 0));
        Arc::new(move |captured| {
            let samples = match captured {
                Captured::Samples(samples) => samples,
                Captured::Problem(why) => {
                    return engine.during_test(|v| v.mic_problem = Some(why));
                }
            };
            let mut heard = heard.lock().unwrap();
            let (chunk, silent_chunks) = &mut *heard;
            chunk.extend(samples);
            if chunk.len() < CHUNK {
                return;
            }
            let level = rms(chunk);
            chunk.clear();
            *silent_chunks = if level > 0.0 { 0 } else { *silent_chunks + 1 };
            let silent = *silent_chunks >= 20;
            engine.during_test(|v| {
                v.mic_problem = None;
                v.mic_silent = silent;
            });
            (engine.0.on_change)(Change::Level(level));
        })
    }

    fn during_test(&self, change: impl FnOnce(&mut View)) {
        let mut state = self.0.state.lock().unwrap();
        if state.view.testing {
            self.edit(&mut state, change);
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::audio::Tone;
    use crate::protocol::{Event, PROTOCOL_VERSION};
    use std::process::Command;
    use std::sync::mpsc::{Receiver, channel};
    use std::time::Duration;

    /// Plays the role of the server with a local shell script.
    struct Fake(String);

    impl Transport for Fake {
        fn command(&self, _: &str) -> Command {
            let mut cmd = Command::new("sh");
            cmd.args(["-c", &self.0]);
            cmd
        }

        fn interactive(&self, script: &str) -> String {
            script.into()
        }
    }

    fn hello(command: &str) -> String {
        let event = Event::Hello {
            protocol: PROTOCOL_VERSION,
            version: "1".into(),
            command: command.into(),
        };
        format!("echo {}; ", event.to_line())
    }

    fn engine() -> (Engine, Receiver<Change>) {
        let (tx, rx) = channel();
        let tx = Mutex::new(tx);
        let engine = Engine::new(
            || Box::new(Tone::new(440.0)),
            move |change| drop(tx.lock().unwrap().send(change)),
        );
        (engine, rx)
    }

    fn connect(engine: &Engine, script: String) {
        engine.connect(Arc::new(Fake(script)), Arc::new(Agents::fake()), false);
    }

    fn wait(changes: &Receiver<Change>, what: impl Fn(&View) -> bool) -> View {
        loop {
            match changes.recv_timeout(Duration::from_secs(10)).unwrap() {
                Change::View(view) if what(&view) => return view,
                _ => {}
            }
        }
    }

    #[test]
    fn shows_the_whole_way_and_stops() {
        let (engine, changes) = engine();
        connect(
            &engine,
            hello("claude-voice") + "sleep 0.2; echo MICFERRY listening on; cat >/dev/null",
        );
        wait(&changes, |v| v.phase == Phase::Connecting);
        let ready = wait(&changes, |v| v.phase == Phase::Ready);
        assert_eq!(ready.command, "claude-voice");
        wait(&changes, |v| v.phase == Phase::Recording);
        loop {
            if let Change::Level(l) = changes.recv_timeout(Duration::from_secs(5)).unwrap() {
                assert!(l > 0.1);
                break;
            }
        }
        engine.shutdown();
        assert_eq!(engine.view(), View::default());
    }

    #[test]
    fn a_new_connection_replaces_the_old_one() {
        let (engine, changes) = engine();
        connect(&engine, hello("first") + "cat >/dev/null");
        wait(&changes, |v| v.command == "first");
        connect(&engine, hello("second") + "cat >/dev/null");
        wait(&changes, |v| v.command == "second");
        engine.shutdown();
        while let Ok(change) = changes.try_recv() {
            if let Change::View(view) = change {
                assert_ne!(view.command, "first");
            }
        }
    }

    #[test]
    fn says_what_the_user_has_to_do() {
        for (script, kind) in [
            ("echo Permission denied >&2; exit 255", ProblemKind::Denied),
            (
                "echo MICFERRY missing-packages pulseaudio; sleep 1",
                ProblemKind::MissingPackages,
            ),
            (
                "echo \"MICFERRY missing-packages a;b\"; sleep 1",
                ProblemKind::Agent,
            ),
        ] {
            let (engine, changes) = engine();
            connect(&engine, script.into());
            let view = wait(&changes, |v| v.phase == Phase::Problem);
            let problem = view.problem.unwrap();
            assert_eq!(problem.kind, kind);
            if kind == ProblemKind::MissingPackages {
                assert!(problem.detail.ends_with("pulseaudio"));
            }
        }
    }

    #[test]
    fn tries_the_microphone_without_a_connection() {
        let (engine, changes) = engine();
        engine.start_test();
        wait(&changes, |v| v.testing);
        loop {
            if let Change::Level(l) = changes.recv_timeout(Duration::from_secs(5)).unwrap() {
                assert!(l > 0.1);
                break;
            }
        }
        engine.stop_test();
        assert_eq!(engine.view(), View::default());
    }
}
