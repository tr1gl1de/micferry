//! The window, its commands and the life of the program.

use crate::settings::{Settings, Store};
use crate::tray::{Tray, say};
use micferry_core::audio::{Microphone, list_microphones};
use micferry_core::deploy::{Agents, REMOVE_SCRIPT};
use micferry_core::engine::{Change, Engine, Phase, Problem, ProblemKind, View};
use micferry_core::transport::{SshTransport, Transport};
use micferry_core::{hosts, terminal};
use serde::Serialize;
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
}

impl App {
    fn new(store: Store, news: Sender<News>) -> Self {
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
        }
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            view: self.engine.view(),
            settings: self.store.get(),
            system: if cfg!(windows) { "windows" } else { "mac" },
            version: env!("CARGO_PKG_VERSION"),
        }
    }

    fn edit(&self, change: impl FnOnce(&mut Settings)) {
        self.store.edit(change);
        let _ = self.news.lock().unwrap().send(None);
    }

    /// Connects to the remembered computer.
    fn start(&self) -> Result<(), String> {
        let settings = self.store.get();
        let host = settings.host.ok_or("no computer has been chosen")?;
        let transport = Arc::new(SshTransport::new(&host)?);
        let agents = self.agents.clone()?;
        self.engine.connect(transport, agents, settings.always_on);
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

/// Opens a terminal for what only the user can do, then tries again.
#[tauri::command(async)]
fn open_terminal(handle: AppHandle, app: State<App>) -> Result<(), String> {
    let settings = app.store.get();
    let host = settings.host.ok_or("no computer has been chosen")?;
    let script = match app.engine.view().problem {
        Some(Problem {
            kind: ProblemKind::MissingPackages,
            detail,
        }) => Some(detail),
        _ => None,
    };
    let language = settings.language.unwrap_or_default();
    std::thread::spawn(move || {
        let farewell = say(
            &language,
            [
                "Можно закрыть это окно и вернуться в Micferry.",
                "You can close this window and return to Micferry.",
                "Бұл терезені жауып, Micferry-ге оралыңыз.",
            ],
        );
        let finished = terminal::run(&host, script.as_deref(), farewell);
        let app = handle.state::<App>();
        match finished {
            Ok(true) if app.engine.view().phase == Phase::Problem => {
                let _ = app.start();
            }
            Ok(_) => {}
            Err(why) => {
                let _ = handle.emit("terminal-failed", why.to_string());
            }
        }
    });
    Ok(())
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
    let host = app.store.get().host.ok_or("no computer has been chosen")?;
    app.stop();
    app.engine.shutdown();
    let mut command = SshTransport::new(&host)?.command(REMOVE_SCRIPT);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command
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
            open_terminal,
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
            app.manage(App::new(Store::open(file), news.clone()));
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
