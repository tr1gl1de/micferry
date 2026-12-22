//! The first login and the installation, with the real OpenSSH. The test
//! accepts connections on the loopback address and gives them to sshd in
//! inetd mode; HOME of the "server" is a temporary directory.
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::net::TcpListener;
use std::os::fd::OwnedFd;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

struct Server {
    root: PathBuf,
}

fn run(program: &str, args: &[&str]) {
    let status = Command::new(program).args(args).status().unwrap();
    assert!(status.success(), "{program} {args:?}");
}

impl Server {
    /// The user's key has the passphrase "right one", and the server is new.
    fn new(name: &str) -> Option<Self> {
        let required = std::env::var_os("MICFERRY_REQUIRE_E2E").is_some();
        if !PathBuf::from("/usr/sbin/sshd").exists() {
            assert!(!required, "sshd is not installed");
            eprintln!("SKIPPED: sshd is not installed");
            return None;
        }
        // On macOS sshd opens an audit session, which needs root and a client
        // with a network address. Only CI may use sudo without asking.
        let sudo = cfg!(target_os = "macos");
        if sudo && !required {
            eprintln!("SKIPPED: sshd needs root on this system");
            return None;
        }
        // A space in the path, as in "Application Support".
        let root = std::env::temp_dir().join(format!("mf {name} {}", std::process::id()));
        for dir in ["bin", "home/.ssh", "tools"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        let s = Self { root };
        // Made here, so that the log of a server with root can be read.
        fs::write(s.at("sshd.log"), "").unwrap();
        run(
            "ssh-keygen",
            &["-q", "-t", "ed25519", "-N", "", "-f", &s.at("host")],
        );
        run(
            "ssh-keygen",
            &[
                "-q",
                "-t",
                "ed25519",
                "-N",
                "right one",
                "-f",
                &s.at("user"),
            ],
        );
        fs::copy(s.at("user.pub"), s.authorized()).unwrap();
        let path = std::env::var("PATH").unwrap();
        fs::write(
            s.at("sshd_config"),
            format!(
                "HostKey \"{}\"\nAuthorizedKeysFile \"{}\"\nStrictModes no\nUsePAM no\n\
                 PidFile none\nLogLevel DEBUG1\nPasswordAuthentication no\nSetEnv \"HOME={}\" \"PATH={}:{path}\"\n",
                s.at("host"),
                s.authorized().display(),
                s.at("home"),
                s.at("tools"),
            ),
        )
        .unwrap();
        let mut args = vec!["/usr/sbin/sshd".to_owned(), "-i".into()];
        args.extend(["-E".into(), s.at("sshd.log")]);
        args.extend(["-f".into(), s.at("sshd_config")]);
        if sudo {
            args.splice(0..0, ["sudo".into(), "-n".into()]);
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                let input = OwnedFd::from(stream.try_clone().unwrap());
                let mut sshd = Command::new(&args[0]);
                sshd.args(&args[1..]).stdin(input);
                sshd.stdout(OwnedFd::from(stream)).stderr(Stdio::null());
                let mut child = sshd.spawn().unwrap();
                std::thread::spawn(move || child.wait());
            }
        });
        fs::write(
            s.at("ssh_config"),
            format!(
                "Host box\n  HostName 127.0.0.1\n  Port {port}\n  HostKeyAlias box\n  IdentityFile \"{}\"\n  \
                 IdentitiesOnly yes\n  IdentityAgent none\n  UserKnownHostsFile \"{}\"\n",
                s.at("user"),
                s.at("known_hosts"),
            ),
        )
        .unwrap();
        let ssh = std::env::split_paths(&path)
            .map(|d| d.join("ssh"))
            .find(|p| p.is_file())?;
        let config = s.at("ssh_config");
        s.script(
            "bin/ssh",
            &format!("exec {} -F \"{config}\" \"$@\"", ssh.display()),
        );
        Some(s)
    }

    fn at(&self, file: &str) -> String {
        self.root.join(file).display().to_string()
    }

    fn authorized(&self) -> PathBuf {
        self.root.join("home/.ssh/authorized_keys")
    }

    fn script(&self, file: &str, body: &str) {
        fs::write(self.at(file), format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(self.at(file), fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn micferry(&self, args: &[&str], answers: &str) -> Output {
        let path = std::env::var("PATH").unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_micferry"))
            .args(["--host", "box", "--key", &self.at("own key")])
            .args(args)
            .env("PATH", format!("{}:{path}", self.at("bin")))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(answers.as_bytes());
        let output = child.wait_with_output().unwrap();
        println!("{}", String::from_utf8_lossy(&output.stdout));
        println!("{}", String::from_utf8_lossy(&output.stderr));
        // Shown only if the test fails.
        let log = fs::read(self.at("sshd.log")).unwrap();
        println!("sshd: {}", String::from_utf8_lossy(&log));
        output
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn asks_once_and_never_again() {
    let Some(server) = Server::new("login") else {
        return;
    };
    // The last line of the user's file has no line end, as often happens.
    let before = fs::read_to_string(server.authorized()).unwrap();
    fs::write(server.authorized(), before.trim_end()).unwrap();

    let login = server.micferry(&["--login"], "yes\nwrong one\nright one\n");
    let said = String::from_utf8_lossy(&login.stdout);
    assert!(login.status.success());
    assert!(said.contains("fingerprint SHA256:"), "{said}");
    assert!(said.contains("Wrong, once more."), "{said}");

    let known = fs::read_to_string(server.at("known_hosts")).unwrap();
    assert!(known.starts_with("box ssh-ed25519") || known.starts_with("|1|"));
    let own = fs::read_to_string(server.at("own key.pub")).unwrap();
    assert_eq!(
        fs::read_to_string(server.authorized()).unwrap(),
        before + &own
    );
    let mode = fs::metadata(server.at("own key")).unwrap().permissions();
    assert_eq!(mode.mode() & 0o077, 0, "the key must be private");

    // Now everything works without a single question.
    server.script("tools/sudo", "exit 0");
    let quiet = server.micferry(&["--install", "pulseaudio"], "");
    assert!(quiet.status.success());
}

#[test]
fn a_refusal_changes_nothing() {
    let Some(server) = Server::new("refusal") else {
        return;
    };
    let before = fs::read(server.authorized()).unwrap();
    let login = server.micferry(&["--login"], "");
    assert!(!login.status.success());
    assert!(String::from_utf8_lossy(&login.stderr).contains("Cancelled"));
    assert_eq!(fs::read(server.authorized()).unwrap(), before);
    assert!(!PathBuf::from(server.at("own key")).exists());
    assert!(!PathBuf::from(server.at("known_hosts")).exists());
}

#[test]
fn installs_with_the_password_typed_once() {
    let Some(server) = Server::new("install") else {
        return;
    };
    assert!(
        server
            .micferry(&["--login"], "yes\nright one\n")
            .status
            .success()
    );
    let log = server.at("apt.log");
    server.script(
        "tools/sudo",
        "[ \"$1\" = -k ] && exit 0\n[ \"$1\" = -S ] && shift\nIFS= read -r p\n\
         [ \"$p\" = \"sesame & co\" ] || { echo Sorry >&2; exit 1; }\nexec \"$@\"",
    );
    server.script("tools/apt-get", &format!("echo \"$@\" >> \"{log}\""));

    let wrong = server.micferry(&["--install", "pulseaudio"], "sesame\n");
    assert!(String::from_utf8_lossy(&wrong.stderr).contains("password is wrong"));
    assert!(!PathBuf::from(&log).exists());

    let right = server.micferry(&["--install", "pulseaudio", "alsa-utils"], "sesame & co\n");
    assert!(right.status.success());
    let log = fs::read_to_string(log).unwrap();
    assert!(
        log.contains("install -y --no-remove pulseaudio alsa-utils"),
        "{log}"
    );

    server.script("tools/apt-get", "echo \"E: no space left\" >&2; exit 100");
    let failed = server.micferry(&["--install", "pulseaudio"], "sesame & co\n");
    assert!(String::from_utf8_lossy(&failed.stderr).contains("no space left"));

    server.script(
        "tools/sudo",
        "echo \"me is not in the sudoers file\" >&2; exit 1",
    );
    let guest = server.micferry(&["--install", "pulseaudio"], "sesame & co\n");
    assert!(String::from_utf8_lossy(&guest.stderr).contains("may not install"));
}
