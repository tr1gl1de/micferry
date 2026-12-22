//! Ways to run a program on the machine where Claude Code lives.

use std::path::PathBuf;
use std::process::Command;

/// Runs a POSIX shell script on the other side, wired to our stdin and stdout.
pub trait Transport: Send + Sync {
    fn command(&self, script: &str) -> Command;

    /// A command the user can paste into a terminal to run `script` there
    /// interactively.
    fn interactive(&self, script: &str) -> String;
}

/// The system `ssh`, so that the user's whole configuration applies.
#[derive(Debug, Clone)]
pub struct SshTransport {
    alias: String,
    /// Micferry's own key. The user's keys stay in use as well.
    key: Option<PathBuf>,
}

impl SshTransport {
    pub fn new(alias: &str) -> Result<Self, String> {
        if alias.is_empty() || alias.starts_with('-') {
            return Err(format!("\"{alias}\" is not a valid host name or alias"));
        }
        if alias.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err("a host name or alias cannot contain spaces".into());
        }
        Ok(Self {
            alias: alias.into(),
            key: None,
        })
    }

    /// Also offers this key, if the file exists.
    pub fn with_key(mut self, key: PathBuf) -> Self {
        self.key = key.is_file().then_some(key);
        self
    }

    /// Like `command`, but ssh may ask questions through `SSH_ASKPASS`.
    pub(crate) fn asking_command(&self, script: &str) -> Command {
        self.build("BatchMode=no", script)
    }

    fn build(&self, mode: &str, script: &str) -> Command {
        let mut cmd = Command::new("ssh");
        for option in std::iter::once(mode).chain(SSH_OPTIONS) {
            cmd.args(["-o", option]);
        }
        if let Some(key) = &self.key {
            cmd.arg("-i").arg(key);
        }
        cmd.arg("--").arg(&self.alias).arg(sh(script));
        cmd
    }
}

/// Only what would break a background audio stream is overridden.
const SSH_OPTIONS: [&str; 7] = [
    "RemoteCommand=none",
    "RequestTTY=no",
    "ClearAllForwardings=yes",
    // Use a shared connection if there is one, but never become its owner:
    // the user's sessions must not depend on us.
    "ControlMaster=no",
    "ConnectTimeout=15",
    "ServerAliveInterval=5",
    "ServerAliveCountMax=3",
];

impl Transport for SshTransport {
    fn command(&self, script: &str) -> Command {
        self.build("BatchMode=yes", script)
    }

    fn interactive(&self, script: &str) -> String {
        format!("ssh -t {} \"{script}\"", self.alias)
    }
}

/// The login shell on the server may be anything, so hand the script to `sh`.
/// Scripts must not contain single quotes or backslashes: shells disagree on
/// how to escape those.
fn sh(script: &str) -> String {
    debug_assert!(!script.contains(['\'', '\\']), "unquotable script");
    format!("sh -c '{script}'")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectError {
    BadAddress,
    Unreachable,
    Denied,
    HostKeyChanged,
    HostKeyUnknown,
    /// Reached a Windows shell instead of Linux.
    NotLinux,
    NoSsh,
    /// The connection worked and then broke, or ssh said something unusual.
    Lost(String),
}

impl ConnectError {
    /// Explains a failed `ssh` by its stderr.
    pub fn from_ssh_stderr(stderr: &str) -> Self {
        let has = |s: &str| stderr.contains(s);
        if has("REMOTE HOST IDENTIFICATION HAS CHANGED") {
            Self::HostKeyChanged
        } else if has("Host key verification failed") {
            Self::HostKeyUnknown
        } else if has("Could not resolve hostname") {
            Self::BadAddress
        } else if has("Permission denied") || has("Too many authentication failures") {
            Self::Denied
        } else if has("Connection refused")
            || has("timed out")
            || has("No route to host")
            || has("Network is unreachable")
            || has("Host is down")
        {
            Self::Unreachable
        } else if has("is not recognized as") || has("CommandNotFoundException") {
            Self::NotLinux
        } else {
            let last = stderr.lines().rev().find(|l| !l.trim().is_empty());
            Self::Lost(last.unwrap_or("the connection was closed").trim().into())
        }
    }

    /// Whether trying again without the user's help is pointless. After a
    /// connection has worked once, only a changed key is a reason to give up:
    /// DNS and authentication agents come and go with sleep and networks.
    pub fn is_fatal(&self, connected_before: bool) -> bool {
        match self {
            Self::HostKeyChanged | Self::NoSsh => true,
            Self::Unreachable | Self::Lost(_) => false,
            Self::BadAddress | Self::Denied | Self::HostKeyUnknown | Self::NotLinux => {
                !connected_before
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alias_is_one_argument_after_the_options() {
        let cmd = SshTransport::new("my-box").unwrap().command("echo hi");
        let args: Vec<_> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
        assert_eq!(cmd.get_program(), "ssh");
        assert_eq!(&args[args.len() - 3..], ["--", "my-box", "sh -c 'echo hi'"]);
        assert!(args.contains(&"BatchMode=yes"));
        assert!(
            !args.iter().any(|a| a.contains("StrictHostKeyChecking")),
            "host key checking must stay as the user configured it"
        );
    }

    #[test]
    fn rejects_values_that_look_like_options() {
        for bad in ["", "-oProxyCommand=evil", "a b", "a\nb"] {
            assert!(SshTransport::new(bad).is_err(), "{bad:?}");
        }
        assert!(SshTransport::new("user@host.example").is_ok());
    }

    #[test]
    fn explains_ssh_errors() {
        use ConnectError::*;
        for (text, want) in [
            (
                "ssh: Could not resolve hostname x: Name or service not known",
                BadAddress,
            ),
            (
                "ssh: connect to host x port 22: Connection refused",
                Unreachable,
            ),
            (
                "ssh: connect to host x port 22: Operation timed out",
                Unreachable,
            ),
            ("u@x: Permission denied (publickey,password).", Denied),
            (
                "@ WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED! @\nHost key verification failed.",
                HostKeyChanged,
            ),
            (
                "No ED25519 host key is known for x\nHost key verification failed.",
                HostKeyUnknown,
            ),
            (
                "'sh' is not recognized as an internal or external command,\r\noperable program",
                NotLinux,
            ),
        ] {
            assert_eq!(ConnectError::from_ssh_stderr(text), want, "{text}");
        }
        assert_eq!(
            ConnectError::from_ssh_stderr("odd thing\n\n"),
            Lost("odd thing".into())
        );
    }

    #[test]
    fn retries_most_errors_only_after_success() {
        assert!(ConnectError::Denied.is_fatal(false));
        assert!(!ConnectError::Denied.is_fatal(true));
        assert!(!ConnectError::Unreachable.is_fatal(false));
        assert!(ConnectError::HostKeyChanged.is_fatal(true));
    }
}
