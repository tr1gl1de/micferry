//! Everything that needs an answer from the user: the first login, a new
//! server, `sudo`. The answers go straight to ssh or sudo. They are never
//! stored, logged, or put on a command line or into the environment.
//!
//! ssh asks its questions by starting the program from `SSH_ASKPASS`. That is
//! Micferry itself: `answer_ssh` passes the question to the running program
//! through a local socket (a named pipe on Windows), not a network port.

use crate::transport::{ConnectError, SshTransport, Transport};
use interprocess::local_socket::{
    GenericFilePath, ListenerNonblockingMode, ListenerOptions, Name, Stream, prelude::*,
};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, Command, ExitCode, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const SOCKET_VAR: &str = "MICFERRY_ASK_SOCKET";
const TOKEN_VAR: &str = "MICFERRY_ASK_TOKEN";
const POLL: Duration = Duration::from_millis(50);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Question {
    /// The first meeting with a server: is this fingerprint right?
    NewServer { fingerprint: String },
    /// The passphrase of one of the user's keys.
    Passphrase,
    /// The password of the user on the server.
    Password,
    /// Anything else a server may want, for example a one-time code.
    Other(String),
}

impl Question {
    fn new(prompt: &str) -> Self {
        let lower = prompt.to_lowercase();
        if lower.contains("(yes/no") {
            let fingerprint = prompt
                .split_whitespace()
                .find(|w| w.starts_with("SHA256:"))
                .unwrap_or_default();
            Self::NewServer {
                fingerprint: fingerprint.trim_end_matches('.').into(),
            }
        } else if lower.contains("passphrase for") {
            Self::Passphrase
        } else if lower.trim_end().ends_with("password:") {
            Self::Password
        } else {
            Self::Other(prompt.trim().into())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoginError {
    Cancelled,
    Connect(ConnectError),
    /// Our own key or the socket could not be made.
    Local(String),
}

/// Must be called first in `main` of the program given to `log_in`. If ssh
/// has started it with a question, it passes the question on and returns the
/// exit code to leave with.
pub fn answer_ssh() -> Option<ExitCode> {
    let socket = std::env::var(SOCKET_VAR).ok()?;
    let token = std::env::var(TOKEN_VAR).ok()?;
    let prompt = std::env::args().nth(1).unwrap_or_default();
    Some(match pass_on(&socket, &token, &prompt) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    })
}

fn pass_on(socket: &str, token: &str, prompt: &str) -> io::Result<()> {
    let mut stream = BufReader::new(Stream::connect(name(socket)?)?);
    // One line each, whatever the prompt contains.
    let prompt = prompt.replace(['\r', '\n'], " ");
    write!(stream.get_mut(), "{token}\n{prompt}\n")?;
    stream.get_mut().flush()?;
    let mut answer = String::new();
    stream.read_line(&mut answer)?;
    // No line at all means that the user has changed their mind.
    if !answer.ends_with('\n') {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    let mut out = io::stdout().lock();
    out.write_all(answer.as_bytes())?;
    out.flush()
}

fn name(socket: &str) -> io::Result<Name<'_>> {
    socket.to_fs_name::<GenericFilePath>()
}

fn random() -> io::Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Hides the console window that Windows would open.
pub fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

struct Guard(Child);

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The server says this once the login has worked, and then waits for a key.
const INSIDE: &str = "MICFERRY-INSIDE";

/// Adds the key from stdin to `authorized_keys`; an empty line adds nothing.
const LOGIN_SCRIPT: &str = "echo MICFERRY-INSIDE; IFS= read -r k; [ -n \"$k\" ] || exit 0; \
     set -e; umask 077; mkdir -p \"$HOME/.ssh\"; f=\"$HOME/.ssh/authorized_keys\"; \
     touch \"$f\"; if ! grep -qxF \"$k\" \"$f\"; then \
     if [ -n \"$(tail -c 1 \"$f\")\" ]; then echo >> \"$f\"; fi; \
     echo \"$k\" >> \"$f\"; fi";

/// Logs in once with the user's answers. If a password or a passphrase was
/// needed, leaves Micferry's own key on the server, so that the background
/// connection never has to ask.
///
/// `helper` is a program that calls `answer_ssh`. `ask` blocks until there is
/// an answer; its second argument is true if the previous one was wrong.
pub fn log_in(
    transport: &SshTransport,
    helper: &Path,
    key: &Path,
    ask: &(dyn Fn(Question, bool) -> Option<String> + Sync),
) -> Result<(), LoginError> {
    let local = |e: io::Error| LoginError::Local(e.to_string());
    let id = random().map_err(local)?;
    let token = random().map_err(local)?;
    let socket = if cfg!(windows) {
        format!(r"\\.\pipe\micferry-{id}")
    } else {
        let file = std::env::temp_dir().join(format!("mf-{id}"));
        file.to_str().unwrap_or_default().to_owned()
    };
    let listener = ListenerOptions::new()
        .name(name(&socket).map_err(local)?)
        .nonblocking(ListenerNonblockingMode::Accept)
        .create_sync()
        .map_err(local)?;

    let mut cmd = transport.asking_command(LOGIN_SCRIPT);
    cmd.env("SSH_ASKPASS", helper)
        .env("SSH_ASKPASS_REQUIRE", "force")
        // Older versions of ssh want it, whatever it contains.
        .env("DISPLAY", std::env::var("DISPLAY").unwrap_or(":0".into()))
        .env(SOCKET_VAR, &socket)
        .env(TOKEN_VAR, &token)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut ssh = match quiet(&mut cmd).spawn() {
        Ok(child) => Guard(child),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(LoginError::Connect(ConnectError::NoSsh));
        }
        Err(e) => return Err(local(e)),
    };
    let mut stdin = ssh.0.stdin.take().expect("piped");
    let stdout = ssh.0.stdout.take().expect("piped");
    let mut stderr = ssh.0.stderr.take().expect("piped");

    let secret_asked = AtomicBool::new(false);
    let cancelled = AtomicBool::new(false);
    let finished = AtomicBool::new(false);
    let failure = Mutex::new(None);
    let (status, errors) = std::thread::scope(|s| {
        s.spawn(|| {
            let mut previous = None;
            while !finished.load(Ordering::Relaxed) {
                let Ok(stream) = listener.accept() else {
                    std::thread::sleep(POLL);
                    continue;
                };
                let mut stream = BufReader::new(stream);
                let Some(question) = read_question(&mut stream, &token) else {
                    continue;
                };
                if matches!(question, Question::Password | Question::Passphrase) {
                    secret_asked.store(true, Ordering::Relaxed);
                }
                let again = previous.as_ref() == Some(&question);
                previous = Some(question.clone());
                let Some(answer) = ask(question, again) else {
                    // Closing the stream refuses to answer; ssh then ends.
                    cancelled.store(true, Ordering::Relaxed);
                    continue;
                };
                let line = answer.replace(['\r', '\n'], "") + "\n";
                let _ = stream.get_mut().write_all(line.as_bytes());
                let _ = stream.get_mut().flush();
            }
        });
        let errors = s.spawn(move || {
            let mut text = Vec::new();
            let _ = stderr.read_to_end(&mut text);
            String::from_utf8_lossy(&text).into_owned()
        });
        s.spawn(|| {
            for line in BufReader::new(stdout).split(b'\n').map_while(Result::ok) {
                if String::from_utf8_lossy(&line).trim() != INSIDE {
                    continue;
                }
                let line = if secret_asked.load(Ordering::Relaxed) {
                    public_key(key).unwrap_or_else(|why| {
                        *failure.lock().unwrap() = Some(why);
                        String::new()
                    })
                } else {
                    String::new()
                };
                let _ = writeln!(stdin, "{line}");
                let _ = stdin.flush();
            }
        });
        let status = loop {
            if cancelled.load(Ordering::Relaxed) {
                let _ = ssh.0.kill();
            }
            match ssh.0.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) => std::thread::sleep(POLL),
                Err(_) => break None,
            }
        };
        finished.store(true, Ordering::Relaxed);
        (status, errors.join().unwrap_or_default())
    });
    if cancelled.into_inner() {
        return Err(LoginError::Cancelled);
    }
    if !status.is_some_and(|s| s.success()) {
        return Err(LoginError::Connect(ConnectError::from_ssh_stderr(&errors)));
    }
    match failure.into_inner().unwrap() {
        Some(why) => Err(LoginError::Local(why)),
        None => Ok(()),
    }
}

/// `None` if it does not come from our ssh.
fn read_question(stream: &mut BufReader<Stream>, token: &str) -> Option<Question> {
    let mut line = String::new();
    stream.read_line(&mut line).ok()?;
    if line.trim_end() != token {
        return None;
    }
    line.clear();
    stream.read_line(&mut line).ok()?;
    Some(Question::new(line.trim_end_matches('\n')))
}

/// The public half of Micferry's key, which is made at the first need.
fn public_key(key: &Path) -> Result<String, String> {
    if !key.is_file() {
        if let Some(dir) = key.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let mut cmd = Command::new("ssh-keygen");
        cmd.args(["-q", "-t", "ed25519", "-N", "", "-C", "micferry", "-f"])
            .arg(key)
            .stdin(Stdio::null());
        let output = quiet(&mut cmd).output().map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().into());
        }
    }
    read_public_key(key).ok_or_else(|| "the key of Micferry is damaged".into())
}

/// Only what is safe inside a shell script in double quotes.
fn read_public_key(key: &Path) -> Option<String> {
    let text = std::fs::read_to_string(key.with_extension("pub")).ok()?;
    let text = text.trim();
    let plain = |c: char| c.is_ascii_alphanumeric() || " +/=-".contains(c);
    (text.starts_with("ssh-ed25519 ") && text.chars().all(plain)).then(|| text.to_owned())
}

/// Takes Micferry's key off the server again.
pub fn forget_key_script(key: &Path) -> Option<String> {
    let line = read_public_key(key)?;
    Some(format!(
        "f=\"$HOME/.ssh/authorized_keys\"; if grep -qxF \"{line}\" \"$f\" 2>/dev/null; then \
         umask 077; grep -vxF \"{line}\" \"$f\" > \"$f.micferry\"; \
         cat \"$f.micferry\" > \"$f\"; rm -f \"$f.micferry\"; fi"
    ))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallError {
    WrongPassword,
    /// This user may not install programs.
    NotAdmin,
    Connect(ConnectError),
    Failed(String),
}

/// Runs a command from `deploy::install_command` with `password` for sudo.
pub fn install(
    transport: &dyn Transport,
    packages: &[String],
    password: &str,
) -> Result<(), InstallError> {
    // The command as a whole gets the rights, so sudo asks only once. The
    // marker tells a wrong password from a failed installation.
    let packages = crate::deploy::plain_packages(packages)
        .ok_or_else(|| InstallError::Failed("impossible package names".into()))?;
    let script = format!(
        "export LC_ALL=C; command -v sudo >/dev/null || exit 78; \
         sudo -k; sudo -S sh -c \"exec </dev/null; echo MICFERRY-ROOT; \
         export DEBIAN_FRONTEND=noninteractive; \
         apt-get -o DPkg::Lock::Timeout=120 update; \
         apt-get -o DPkg::Lock::Timeout=120 install -y --no-remove {packages}\""
    );
    let mut cmd = transport.command(&script);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut ssh = match quiet(&mut cmd).spawn() {
        Ok(child) => child,
        Err(_) => return Err(InstallError::Connect(ConnectError::NoSsh)),
    };
    let mut stdin = ssh.stdin.take().expect("piped");
    // One attempt: then the input ends and sudo gives up.
    let _ = writeln!(stdin, "{}", password.replace(['\r', '\n'], ""));
    drop(stdin);
    let output = ssh
        .wait_with_output()
        .map_err(|e| InstallError::Failed(e.to_string()))?;
    if output.status.success() {
        return Ok(());
    }
    let errors = String::from_utf8_lossy(&output.stderr);
    if output.status.code() == Some(255) {
        let why = ConnectError::from_ssh_stderr(&errors);
        return Err(InstallError::Connect(why));
    }
    if String::from_utf8_lossy(&output.stdout).contains("MICFERRY-ROOT") {
        let mut lines = errors.lines().rev();
        let why = lines
            .find(|l| l.starts_with("E:"))
            .or(errors.lines().last());
        return Err(InstallError::Failed(why.unwrap_or("apt failed").into()));
    }
    let refused = ["not in the sudoers", "not allowed", "may not run"];
    if output.status.code() == Some(78) || refused.iter().any(|r| errors.contains(r)) {
        return Err(InstallError::NotAdmin);
    }
    Err(InstallError::WrongPassword)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_what_ssh_asks() {
        let new = "The authenticity of host 'box (192.0.2.1)' can't be established. ED25519 key \
                   fingerprint is SHA256:abc/+1. This key is not known by any other names. Are \
                   you sure you want to continue connecting (yes/no/[fingerprint])? ";
        assert_eq!(
            Question::new(new),
            Question::NewServer {
                fingerprint: "SHA256:abc/+1".into()
            }
        );
        for (prompt, question) in [
            ("me@box's password: ", Question::Password),
            ("(me@box) Password: ", Question::Password),
            ("Enter passphrase for key '/k': ", Question::Passphrase),
            (
                "Verification code: ",
                Question::Other("Verification code:".into()),
            ),
        ] {
            assert_eq!(Question::new(prompt), question);
        }
    }

    #[test]
    fn scripts_survive_single_quoting() {
        assert!(!LOGIN_SCRIPT.contains(['\'', '\\']));
        assert!(LOGIN_SCRIPT.contains(INSIDE));
    }
}
