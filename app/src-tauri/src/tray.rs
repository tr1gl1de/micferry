//! The icon near the clock and its menu.

use crate::desktop::{self, App};
use micferry_core::engine::{Phase, View};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

/// Picks the text for the language of the interface.
pub fn say(language: &str, [ru, en, kk]: [&'static str; 3]) -> &'static str {
    match language {
        "ru" => ru,
        "kk" => kk,
        _ => en,
    }
}

pub struct Tray {
    icon: TrayIcon,
    status: MenuItem<Wry>,
    open: MenuItem<Wry>,
    toggle: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

macro_rules! icon {
    ($name:literal) => {
        if cfg!(target_os = "macos") {
            include_bytes!(concat!("../tray/mac-", $name, ".png")).as_slice()
        } else {
            include_bytes!(concat!("../tray/windows-", $name, ".png")).as_slice()
        }
    };
}

fn picture(view: &View) -> &'static [u8] {
    if view.mic_problem.is_some() || view.mic_silent {
        return icon!("error");
    }
    match view.phase {
        Phase::Off => icon!("off"),
        Phase::Connecting | Phase::Installing | Phase::Retrying => icon!("connecting"),
        Phase::Ready => icon!("ready"),
        Phase::Recording => icon!("recording"),
        Phase::Problem => icon!("error"),
    }
}

fn status(view: &View, language: &str) -> &'static str {
    let text = if view.mic_problem.is_some() || view.mic_silent {
        [
            "Микрофон не слышно",
            "The microphone is silent",
            "Микрофон естілмейді",
        ]
    } else {
        match view.phase {
            Phase::Off => ["Выключено", "Off", "Өшірулі"],
            Phase::Connecting => ["Подключаемся", "Connecting", "Қосылуда"],
            Phase::Installing => ["Готовим компьютер", "Setting up", "Дайындалуда"],
            Phase::Ready => ["Готово к работе", "Ready", "Дайын"],
            Phase::Recording => ["Claude слушает", "Claude is listening", "Claude тыңдап тұр"],
            Phase::Retrying => [
                "Восстанавливаем связь",
                "Reconnecting",
                "Байланыс қалпына келтірілуде",
            ],
            Phase::Problem => [
                "Нужна ваша помощь",
                "Your help is needed",
                "Көмегіңіз керек",
            ],
        }
    };
    say(language, text)
}

impl Tray {
    pub fn new(app: &AppHandle) -> tauri::Result<Self> {
        let item = |id: &str| MenuItem::with_id(app, id, "", true, None::<&str>);
        let status = MenuItem::with_id(app, "status", "", false, None::<&str>)?;
        let (open, toggle, quit) = (item("open")?, item("toggle")?, item("quit")?);
        let line = || PredefinedMenuItem::separator(app);
        let menu = Menu::with_items(app, &[&status, &line()?, &open, &toggle, &line()?, &quit])?;
        let off = Image::from_bytes(icon!("off"))?;
        let builder = TrayIconBuilder::with_id("main");
        let icon = if cfg!(target_os = "macos") {
            builder.icon_templated(off)
        } else {
            builder.icon(off)
        };
        let icon = icon
            .menu(&menu)
            .show_menu_on_left_click(cfg!(target_os = "macos"))
            .on_menu_event(|app, event| match event.id().as_ref() {
                "open" => desktop::show(app),
                "toggle" => app.state::<App>().toggle(),
                "quit" => app.exit(0),
                _ => {}
            })
            .on_tray_icon_event(|tray, event| {
                if cfg!(windows)
                    && let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                {
                    desktop::show(tray.app_handle());
                }
            })
            .build(app)?;
        Ok(Self {
            icon,
            status,
            open,
            toggle,
            quit,
        })
    }

    pub fn show(&self, view: &View, language: &str, has_host: bool) -> tauri::Result<()> {
        let status = status(view, language);
        let icon = Some(Image::from_bytes(picture(view))?);
        if cfg!(target_os = "macos") {
            self.icon.set_icon_templated(icon)?;
        } else {
            self.icon.set_icon(icon)?;
        }
        self.icon.set_tooltip(Some(format!("Micferry: {status}")))?;
        self.status.set_text(status)?;
        self.open.set_text(say(
            language,
            ["Открыть Micferry", "Open Micferry", "Micferry ашу"],
        ))?;
        self.toggle.set_text(say(
            language,
            if view.phase == Phase::Off {
                ["Включить", "Turn on", "Қосу"]
            } else {
                ["Выключить", "Turn off", "Өшіру"]
            },
        ))?;
        self.toggle.set_enabled(has_host)?;
        self.quit.set_text(say(language, ["Выйти", "Quit", "Шығу"]))
    }
}
