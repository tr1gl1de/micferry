//! Micferry in the menu bar (macOS) or in the tray (Windows).
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(any(target_os = "macos", windows))]
mod desktop;
#[cfg(any(target_os = "macos", windows))]
mod settings;
#[cfg(any(target_os = "macos", windows))]
mod tray;

#[cfg(any(target_os = "macos", windows))]
fn main() {
    desktop::run();
}

#[cfg(not(any(target_os = "macos", windows)))]
fn main() {
    eprintln!("Micferry has no window for this system yet. Run it on macOS or Windows.");
    std::process::exit(1);
}
