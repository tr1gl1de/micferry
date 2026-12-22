//! The window, its commands and the life of the program.

use crate::settings::{Settings, Store};
use crate::tray::Tray;
use micferry_core::audio::{Microphone, list_microphones};
use micferry_core::deploy::{Agents, REMOVE_SCRIPT};
use micferry_core::engine::{Change, Engine, Phase, View};
use micferry_core::hosts;
use micferry_core::login::{self, InstallError, LoginError, Question};
use micferry_core::transport::{ConnectError, SshTransport, Transport};
use serde::Serialize;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, State, WebviewWindow,
    WindowEvent,
};

/// Everything the window shows.
#[derive(Clone, Serialize)]
pub struct Snapshot {
    view: View,
    settings: Settings,
    system: &'static str,
    version: &'static str,
    /// A question from ssh that waits for the user.
    ask: Option<Ask>,
    /// `login` or `install` while it is going on.
    busy: Option<&'static str>,
}

#[derive(Clone, Serialize)]
struct Ask {
    kind: &'static str,
    /// The fingerprint, or the question itself if we do not know it.
    detail: String,
    /// The previous answer was wrong.
    again: bool,
}

#[derive(Serialize)]
struct Mic {
    name: String,
    default: bool,
}

/// `None` means that the snapshot has changed, a number is the loudness.
type News = Option<f32>;

pub struct App {
    engine: Engine,
    store: Arc<Store>,
    agents: Result<Arc<Agents>, String>,
    news: Mutex<Sender<News>>,
    /// Micferry's own SSH key, made when a login needs a password.
    key: PathBuf,
    asking: Mutex<Option<(Ask, Sender<Option<String>>)>>,
    busy: Mutex<Option<&'static str>>,
}

/// Ends the work shown as `Snapshot::busy`.
struct Busy<'a>(&'a App);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        *self.0.busy.lock().unwrap() = None;
        self.0.asking.lock().unwrap().take();
        self.0.changed();
    }
}

impl App {
    fn new(store: Store, key: PathBuf, news: Sender<News>) -> Self {
        let store = Arc::new(store);
        let settings = store.clone();
        let changes = Mutex::new(news.clone());
        let engine = Engine::new(
            // Asked at every start, so another microphone needs no reconnection.
            move || Box::new(Microphone::new(settings.get().mic)),
            move |change| {
                let _ = changes.lock().unwrap().send(match change {
                    Change::View(_) => None,
                    Change::Level(level) => Some(level),
                });
            },
        );
        Self {
            engine,
            store,
            agents: Agents::load().map(Arc::new),
            news: Mutex::new(news),
            key,
            asking: Mutex::default(),
            busy: Mutex::default(),
        }
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            view: self.engine.view(),
            settings: self.store.get(),
            system: if cfg!(windows) { "windows" } else { "mac" },
            version: env!("CARGO_PKG_VERSION"),
            ask: self.asking.lock().unwrap().as_ref().map(|a| a.0.clone()),
            busy: *self.busy.lock().unwrap(),
        }
    }

    fn changed(&self) {
        let _ = self.news.lock().unwrap().send(None);
    }

    fn busy(&self, work: &'static str) -> Option<Busy<'_>> {
        let mut busy = self.busy.lock().unwrap();
        if busy.is_some() {
            return None;
        }
        *busy = Some(work);
        drop(busy);
        self.changed();
        Some(Busy(self))
    }

    /// Shows a question in the window and waits for the answer.
    fn ask(&self, question: Question, again: bool) -> Option<String> {
        let (kind, detail) = match question {
            Question::NewServer { fingerprint } => ("newServer", fingerprint),
            Question::Passphrase => ("passphrase", String::new()),
            Question::Password => ("password", String::new()),
            Question::Other(text) => ("other", text),
        };
        let ask = Ask {
            kind,
            detail,
            again,
        };
        let (reply, answer) = channel();
        *self.asking.lock().unwrap() = Some((ask, reply));
        self.changed();
        answer.recv().ok().flatten()
    }

    fn transport(&self) -> Result<SshTransport, String> {
        let host = self.store.get().host.ok_or("no computer has been chosen")?;
        Ok(SshTransport::new(&host)?.with_key(self.key.clone()))
    }

    fn edit(&self, change: impl FnOnce(&mut Settings)) {
        self.store.edit(change);
        self.changed();
    }

    /// Connects to the remembered computer.
    fn start(&self) -> Result<(), String> {
        let transport = Arc::new(self.transport()?);
        let agents = self.agents.clone()?;
        self.engine
            .connect(transport, agents, self.store.get().always_on);
        self.edit(|s| s.enabled = true);
        Ok(())
    }

    fn stop(&self) {
        self.engine.disconnect();
        self.edit(|s| s.enabled = false);
    }

    pub fn toggle(&self) {
        if self.engine.view().phase != Phase::Off {
            self.stop();
        } else if let Err(why) = self.start() {
            eprintln!("{why}");
        }
    }
}

// Commands run outside the main thread: some of them wait for the system.

#[tauri::command(async)]
fn snapshot(app: State<App>) -> Snapshot {
    app.snapshot()
}

/// Names that `ssh` already knows.
#[tauri::command(async)]
fn computers(app: AppHandle) -> Vec<String> {
    app.path()
        .home_dir()
        .map(|home| hosts::known(&home))
        .unwrap_or_default()
}

#[tauri::command(async)]
fn microphones() -> Result<Vec<Mic>, String> {
    let list = list_microphones()?.into_iter().map(|m| Mic {
        name: m.name,
        default: m.is_default,
    });
    Ok(list.collect())
}

#[tauri::command(async)]
fn connect(app: State<App>, host: String) -> Result<(), String> {
    let host = host.trim().trim_start_matches("ssh ").trim();
    SshTransport::new(host)?;
    app.store.edit(|s| s.host = Some(host.into()));
    app.start()
}

#[tauri::command(async)]
fn turn_on(app: State<App>) -> Result<(), String> {
    app.start()
}

#[tauri::command(async)]
fn turn_off(app: State<App>) {
    app.stop();
}

#[tauri::command(async)]
fn choose_microphone(app: State<App>, name: Option<String>) {
    app.edit(|s| s.mic = name);
    // The one being tested changes at once, the others with the next phrase.
    if app.engine.view().testing {
        app.engine.start_test();
    }
}

#[tauri::command(async)]
fn set_always_on(app: State<App>, on: bool) -> Result<(), String> {
    app.edit(|s| s.always_on = on);
    if app.engine.view().phase == Phase::Off {
        return Ok(());
    }
    app.start()
}

#[tauri::command(async)]
fn set_language(app: State<App>, language: String) {
    app.edit(|s| s.language = Some(language));
}

#[tauri::command(async)]
fn test_microphone(app: State<App>, on: bool) {
    if on {
        app.engine.start_test();
    } else {
        app.engine.stop_test();
    }
}

/// Why something the user asked for did not work out.
#[derive(Serialize)]
struct Fault {
    kind: &'static str,
    detail: String,
}

impl Fault {
    fn new(kind: &'static str, detail: impl ToString) -> Self {
        let detail = detail.to_string();
        Self { kind, detail }
    }

    fn connect(why: &ConnectError) -> Self {
        let kind = match why {
            ConnectError::Denied => "denied",
            ConnectError::NotLinux => "notLinux",
            _ => "connect",
        };
        Self::new(kind, format!("{why:?}"))
    }
}

/// Logs in with the answers from the window, then connects.
#[tauri::command(async)]
fn log_in(app: State<App>) -> Result<(), Fault> {
    let local = |why: String| Fault::new("local", why);
    let _busy = app.busy("login").ok_or_else(|| local("busy".into()))?;
    let me = std::env::current_exe().map_err(|e| local(e.to_string()))?;
    let transport = app.transport().map_err(local)?;
    let done = login::log_in(&transport, &me, &app.key, &|question, again| {
        app.ask(question, again)
    });
    match done {
        Ok(()) => app.start().map_err(local),
        Err(LoginError::Cancelled) => Ok(()),
        Err(LoginError::Connect(why)) => Err(Fault::connect(&why)),
        Err(LoginError::Local(why)) => Err(local(why)),
    }
}

/// The user's answer to `Snapshot::ask`; nothing means a refusal.
#[tauri::command(async)]
fn answer(app: State<App>, text: Option<String>) {
    let asking = app.asking.lock().unwrap().take();
    if let Some((_, reply)) = asking {
        let _ = reply.send(text);
    }
    app.changed();
}

/// Installs what the server lacks, then connects.
#[tauri::command(async)]
fn install(app: State<App>, password: String) -> Result<(), Fault> {
    let local = |why: String| Fault::new("local", why);
    let Some(problem) = app.engine.view().problem else {
        return Ok(());
    };
    let _busy = app.busy("install").ok_or_else(|| local("busy".into()))?;
    let transport = app.transport().map_err(local)?;
    login::install(&transport, &problem.packages, &password).map_err(|why| match why {
        InstallError::WrongPassword => Fault::new("wrongPassword", ""),
        InstallError::NotAdmin => Fault::new("notAdmin", ""),
        InstallError::Connect(why) => Fault::connect(&why),
        InstallError::Failed(why) => Fault::new("failed", why),
    })?;
    app.start().map_err(local)
}

#[tauri::command(async)]
fn open_microphone_settings() -> Result<(), String> {
    let (program, page) = if cfg!(windows) {
        ("explorer.exe", "ms-settings:privacy-microphone")
    } else {
        (
            "open",
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone",
        )
    };
    let started = Command::new(program).arg(page).spawn();
    started.map(drop).map_err(|e| e.to_string())
}

/// Removes from the server everything Micferry added there, and forgets it.
#[tauri::command(async)]
fn remove_from_computer(app: State<App>) -> Result<(), String> {
    let transport = app.transport()?;
    app.stop();
    app.engine.shutdown();
    // The key goes last: without it there may be no way in.
    let script = match login::forget_key_script(&app.key) {
        Some(forget) => format!("{REMOVE_SCRIPT}; {forget}"),
        None => REMOVE_SCRIPT.into(),
    };
    let mut command = transport.command(&script);
    let output = login::quiet(&mut command)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().into());
    }
    app.edit(|s| s.host = None);
    Ok(())
}

pub fn show(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// On a small screen the buttons must not end up behind the taskbar.
fn fit(window: &WebviewWindow) -> tauri::Result<()> {
    let Some(monitor) = window.current_monitor()? else {
        return Ok(());
    };
    let (area, inner, outer) = (
        monitor.work_area(),
        window.inner_size()?,
        window.outer_size()?,
    );
    if outer.height > area.size.height {
        let frame = outer.height.saturating_sub(inner.height);
        let height = area.size.height.saturating_sub(frame);
        window.set_size(PhysicalSize::new(inner.width, height))?;
    }
    let left = area.size.width.saturating_sub(outer.width) / 2;
    let top = area.size.height.saturating_sub(outer.height) / 2;
    window.set_position(PhysicalPosition::new(
        area.position.x + left as i32,
        area.position.y + top as i32,
    ))
}

fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    // Without a window there is no reason to stay in the Dock.
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    // Nobody sees the loudness any more, so the microphone goes off. This
    // waits for the sound system, so not here.
    let app = app.clone();
    std::thread::spawn(move || app.state::<App>().engine.stop_test());
}

/// Passes changes to the window and the tray. A thread of its own, because
/// both may wait for the main thread, and the sound must not.
fn spread(app: &AppHandle, news: &Receiver<News>, tray: &Tray) {
    for item in news {
        let Some(level) = item else {
            let snapshot = app.state::<App>().snapshot();
            let settings = &snapshot.settings;
            let language = settings.language.as_deref().unwrap_or("en");
            if let Err(e) = tray.show(&snapshot.view, language, settings.host.is_some()) {
                eprintln!("tray: {e}");
            }
            let _ = app.emit("snapshot", &snapshot);
            continue;
        };
        let _ = app.emit("level", level);
    }
}

/// A program without a window is slowed down by macOS, and the voice would
/// come in pieces.
#[cfg(target_os = "macos")]
fn stay_awake() {
    use objc2_foundation::{NSActivityOptions, NSProcessInfo, ns_string};
    let activity = NSProcessInfo::processInfo().beginActivityWithOptions_reason(
        NSActivityOptions::UserInitiatedAllowingIdleSystemSleep,
        ns_string!("Passing the voice to Claude Code"),
    );
    // It lasts as long as this object, that is, until the program ends.
    std::mem::forget(activity);
}

/// Programs started from Finder do not see tools from Homebrew, which the
/// SSH configuration may refer to.
#[cfg(target_os = "macos")]
fn extend_path() {
    let path = std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin:/usr/sbin:/sbin".into());
    // SAFETY: called first in `run`, before there are any other threads.
    unsafe { std::env::set_var("PATH", format!("{path}:/opt/homebrew/bin:/usr/local/bin")) };
}

pub fn run() {
    #[cfg(target_os = "macos")]
    extend_path();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .invoke_handler(tauri::generate_handler![
            snapshot,
            computers,
            microphones,
            connect,
            turn_on,
            turn_off,
            choose_microphone,
            set_always_on,
            set_language,
            test_microphone,
            log_in,
            answer,
            install,
            open_microphone_settings,
            remove_from_computer,
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                hide(window.app_handle());
            }
        })
        .setup(|app| {
            let (news, receiver) = channel();
            let file = app.path().app_config_dir()?.join("settings.json");
            let key = file.with_file_name("key");
            app.manage(App::new(Store::open(file), key, news.clone()));
            let tray = Tray::new(app.handle())?;
            let _ = news.send(None);
            let handle = app.handle().clone();
            std::thread::spawn(move || spread(&handle, &receiver, &tray));

            let state = app.state::<App>();
            let settings = state.store.get();
            if settings.enabled && settings.host.is_some() {
                let _ = state.start();
            }
            if let Some(window) = app.get_webview_window("main")
                && let Err(e) = fit(&window)
            {
                eprintln!("cannot place the window: {e}");
            }
            show(app.handle());
            #[cfg(target_os = "macos")]
            stay_awake();
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("cannot start Micferry");

    app.run(|app, event| match event {
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => show(app),
        RunEvent::Exit => app.state::<App>().engine.shutdown(),
        _ => {}
    });
}
