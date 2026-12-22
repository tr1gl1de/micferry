//! Files on the server: everything lives in one directory, except the
//! `claude-voice` command.

use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, String>;

const CLAUDE_VOICE: &str = include_str!("claude-voice.sh");
const ASOUND_CONF: &str = include_str!("asound.conf");
const MARKER: &str = "Created by Micferry";
/// The second name is for people who already have their own `claude-voice`.
const COMMANDS: [&str; 2] = ["claude-voice", "claude-micferry"];

pub struct Paths {
    home: PathBuf,
    pub base: PathBuf,
}

impl Paths {
    pub fn from_env() -> Result<Self> {
        // The location must not depend on XDG variables: they differ between
        // SSH, tmux and WSL sessions of the same user.
        let home = std::env::var_os("HOME").filter(|h| !h.is_empty());
        let home = PathBuf::from(home.ok_or("HOME is not set")?);
        let base = home.join(".local/share/micferry");
        Ok(Self { home, base })
    }

    pub fn run(&self) -> PathBuf {
        self.base.join("run")
    }
    pub fn socket(&self) -> PathBuf {
        self.run().join("native")
    }
    pub fn cookie(&self) -> PathBuf {
        self.run().join("cookie")
    }
    pub fn session(&self) -> PathBuf {
        self.run().join("session")
    }
    fn command(&self, name: &str) -> PathBuf {
        self.home.join(".local/bin").join(name)
    }
}

fn io(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

fn is_ours(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|s| s.contains(MARKER))
}

/// Safe to run again at any time. Returns the command that starts Claude Code.
pub fn setup(paths: &Paths) -> Result<&'static str> {
    let run = paths.run();
    fs::create_dir_all(&run).map_err(io(&run))?;
    for dir in [&paths.base, &run] {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).map_err(io(dir))?;
    }

    // Without our own cookie, sound clients would create one in ~/.config.
    let cookie = paths.cookie();
    if !cookie.exists() {
        let mut bytes = [0u8; 256];
        fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut bytes))
            .and_then(|()| fs::write(&cookie, bytes))
            .and_then(|()| fs::set_permissions(&cookie, fs::Permissions::from_mode(0o600)))
            .map_err(io(&cookie))?;
    }

    let conf = paths.base.join("asound.conf");
    fs::write(&conf, ASOUND_CONF).map_err(io(&conf))?;

    let free = |name: &&str| {
        let path = paths.command(name);
        fs::symlink_metadata(&path).is_err() || is_ours(&path)
    };
    let name = COMMANDS.into_iter().find(free).ok_or_else(|| {
        let dir = paths.command("");
        format!("other programs named {COMMANDS:?} are in {}", dir.display())
    })?;
    let command = paths.command(name);
    let dir = command.parent().expect("has a parent");
    fs::create_dir_all(dir).map_err(io(dir))?;
    // A running shell reads scripts piece by piece, so replace the file
    // instead of writing into it.
    let new = dir.join(".claude-voice.new");
    fs::write(&new, CLAUDE_VOICE)
        .and_then(|()| fs::set_permissions(&new, fs::Permissions::from_mode(0o755)))
        .and_then(|()| fs::rename(&new, &command))
        .map_err(io(&command))?;
    Ok(name)
}

/// Deletes only what `setup` and the client created.
pub fn remove(paths: &Paths) -> Result<()> {
    crate::pulse::stop(paths);
    for name in COMMANDS {
        let command = paths.command(name);
        if is_ours(&command) {
            fs::remove_file(&command).map_err(io(&command))?;
        }
    }
    if paths.base.exists() {
        fs::remove_dir_all(&paths.base).map_err(io(&paths.base))?;
    }
    println!("Micferry has been removed from this server.");
    Ok(())
}

/// Debian and Ubuntu packages that are needed and not installed.
pub fn missing_packages() -> Vec<String> {
    let mut missing = Vec::new();
    if !in_path("pulseaudio") {
        missing.push("pulseaudio".into());
    }
    if !in_path("pactl") || !in_path("pacat") {
        missing.push("pulseaudio-utils".into());
    }
    if !has_alsa_plugin() {
        missing.push("libasound2-plugins".into());
    }
    missing
}

fn in_path(program: &str) -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).any(|dir| dir.join(program).is_file())
}

/// Claude Code records through ALSA; this plugin leads ALSA to PulseAudio.
fn has_alsa_plugin() -> bool {
    let plugin = "alsa-lib/libasound_module_pcm_pulse.so";
    let Ok(dirs) = fs::read_dir("/usr/lib") else {
        return false;
    };
    Path::new("/usr/lib").join(plugin).exists()
        || dirs.flatten().any(|d| d.path().join(plugin).exists())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> Paths {
        let home = std::env::temp_dir().join(format!("micferry-{name}-{}", std::process::id()));
        fs::create_dir_all(&home).unwrap();
        let base = home.join(".local/share/micferry");
        Paths { home, base }
    }

    #[test]
    fn setup_repeats_and_remove_leaves_nothing_of_ours() {
        let p = temp("cycle");
        let other = p.home.join(".local/bin/other");
        setup(&p).unwrap();
        fs::write(&other, "x").unwrap();
        let cookie = fs::read(p.cookie()).unwrap();
        setup(&p).unwrap();
        assert_eq!(fs::read(p.cookie()).unwrap(), cookie);
        remove(&p).unwrap();
        assert!(!p.base.exists() && !p.command("claude-voice").exists());
        assert!(other.exists());
        fs::remove_dir_all(&p.home).unwrap();
    }

    #[test]
    fn someone_elses_claude_voice_is_kept() {
        let p = temp("foreign");
        fs::create_dir_all(p.command("")).unwrap();
        fs::write(p.command("claude-voice"), "mine").unwrap();
        assert_eq!(setup(&p).unwrap(), "claude-micferry");
        assert!(is_ours(&p.command("claude-micferry")));
        remove(&p).unwrap();
        assert!(!p.command("claude-micferry").exists());
        assert_eq!(
            fs::read_to_string(p.command("claude-voice")).unwrap(),
            "mine"
        );
        fs::write(p.command("claude-micferry"), "also mine").unwrap();
        assert!(setup(&p).is_err());
        fs::remove_dir_all(&p.home).unwrap();
    }
}
