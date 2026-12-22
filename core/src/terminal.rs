//! Runs `ssh` in a visible terminal, for everything that needs the user's
//! answer: passwords, new servers, `sudo`. Micferry never sees the answers.

use std::io;

/// Host names with other characters are legal for ssh, but not worth the risk
/// of quoting them for two different shells.
fn is_plain(host: &str) -> bool {
    !host.starts_with('-')
        && !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_alphanumeric() || ".-_@:[]".contains(c))
}

/// `script` must not need any quoting: see `deploy::install_command`.
/// `AddKeysToAgent` lets the background connection use a key whose passphrase
/// was typed here.
#[cfg_attr(not(any(target_os = "macos", windows, test)), allow(dead_code))]
fn command_line(host: &str, script: Option<&str>) -> Option<String> {
    let script = script.unwrap_or("echo OK");
    let safe = !script.contains(['"', '\'', '$', '`', '\\', '%', '\n', '!']);
    (is_plain(host) && safe).then(|| {
        format!("ssh -t -o RemoteCommand=none -o AddKeysToAgent=yes \"{host}\" \"{script}\"")
    })
}

/// Opens a terminal and blocks until its work is done. `farewell` is shown at
/// the end. True if we know that it has finished.
#[cfg(target_os = "macos")]
pub fn run(host: &str, script: Option<&str>, farewell: &str) -> io::Result<bool> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    use std::time::{Duration, Instant};

    let line = command_line(host, script).ok_or(io::ErrorKind::InvalidInput)?;
    // Terminal opens such a file without asking for more permissions. The
    // file deletes itself at the end, and that is how we know.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let file = std::env::temp_dir().join(format!("micferry-{nanos}.command"));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true).mode(0o700);
    write!(
        options.open(&file)?,
        "#!/bin/sh\nclear\n{line}\necho\necho '{}'\nrm -f \"$0\"\n",
        farewell.replace('\'', "’")
    )?;
    if !std::process::Command::new("open")
        .arg(&file)
        .status()?
        .success()
    {
        let _ = std::fs::remove_file(&file);
        return Err(io::Error::other("cannot open the terminal"));
    }
    let until = Instant::now() + Duration::from_secs(15 * 60);
    while Instant::now() < until {
        if !file.exists() {
            return Ok(true);
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    let _ = std::fs::remove_file(&file);
    Ok(false)
}

#[cfg(windows)]
pub fn run(host: &str, script: Option<&str>, _farewell: &str) -> io::Result<bool> {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    let line = command_line(host, script).ok_or(io::ErrorKind::InvalidInput)?;
    // `pause` speaks the user's language by itself.
    std::process::Command::new("cmd.exe")
        .raw_arg(format!("/d /s /c \"{line} & echo. & pause\""))
        .creation_flags(CREATE_NEW_CONSOLE)
        .status()?;
    Ok(true)
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn run(_: &str, _: Option<&str>, _: &str) -> io::Result<bool> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_can_escape_into_the_local_shell() {
        let line = command_line("me@box.example", None).unwrap();
        assert!(line.ends_with("\"me@box.example\" \"echo OK\""));
        for bad in ["", "-oX", "a b", "a;b", "a\"b", "$(x)", "a&b", "%PATH%"] {
            assert_eq!(command_line(bad, None), None, "{bad}");
        }
        for bad in ["\"; x", "$(x)", "`x`", "%x%"] {
            assert_eq!(command_line("box", Some(bad)), None, "{bad}");
        }
        let install = crate::deploy::install_command(&["pulseaudio".into()]).unwrap();
        assert!(command_line("box", Some(&install)).is_some());
    }
}
