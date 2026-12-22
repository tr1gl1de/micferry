# Decisions

Short notes on choices that are not obvious from the code. Newest last.

1. **The agent is a static Rust binary** built with musl and embedded in the
   client. A shell script would not depend on the processor, but it cannot
   drop late sound or supervise processes reliably.
2. **Frames from the client, lines from the agent.** Sound needs framing for
   timestamps; events have to survive login scripts that print to stdout.
3. **No probe before connecting.** One ssh command either starts the agent or
   reports `need-agent`, so the usual connection takes a single login.
4. **`ControlMaster=no`, but the user's `ControlPath` stays.** We may use a
   shared connection, and the user's sessions never depend on ours.
5. **PulseAudio lives 60 s after its last client.** That bridges short
   failures without a permanent process on the server.
6. **`norewinds=1` for the null sink, and `pacat` always running.** Otherwise
   PulseAudio renders up to 2 s of silence ahead, and the first recording of a
   session starts with a delay of the same length. Found by the end-to-end
   test. Versions before 16 lack the option, so there is a fallback.
7. **Own ALSA config without the system one.** Including
   `/usr/share/alsa/alsa.conf` would let `~/.asoundrc` win.
8. **Own resampler** (windowed sinc, about 100 lines). Libraries work in fixed
   blocks and need more glue than this.
9. **cpal is not compiled on Linux.** The agent does not need it, and there is
   no Linux client yet. A Linux client needs only another `AudioSource`.
10. **`apt-get install --no-remove`.** On a Linux desktop the `pulseaudio`
    package conflicts with `pipewire-alsa`. The command must fail rather than
    remove the user's sound system.
11. **End-to-end tests use the real OpenSSH** with `sshd -i` as a
    `ProxyCommand`: a real login, no open port, a temporary home directory.
12. **Rust is pinned** in `rust-toolchain.toml`, so that a new linter does not
    break CI by itself.
13. **A foreign `claude-voice` is never replaced.** Ours then becomes
    `claude-micferry`, and the client shows the right name. Refusing to install
    would leave the person without a next step.
14. **The speech language is not a separate step.** It is taken from the system
    and can be changed on the "Prepare" screen, which keeps the wizard within
    three steps on every path.
15. **The wizard asks whether the words appeared.** Micferry can see that
    Claude Code listened, but not what it recognized.
16. **Wizard screens are data, not components.** The same descriptions serve
    the mock-up, the tests and later the real wizard.
17. **Releases contain only the application.** The console client stays for
    development; its files are attached to every run of the Build workflow.
18. **The README offers `curl` for the DMG.** macOS quarantines browser
    downloads and blocks unsigned applications from them.
19. **Apple Silicon has its own workflow.** Its runners can take hours or never
    come, so releases are built on Intel. The files are universal.
20. **What needs an answer runs in a visible terminal.** On macOS it is a
    `.command` file that deletes itself at the end: no permission to control
    other programs is needed, and its disappearance tells us to go on.
21. **The application tells macOS that it is busy.** Otherwise a program
    without a window is slowed down, and the sound breaks.
22. **No terminals; replaces 20.** The user's decision of 2026-12-22: a terminal
    scares people off. ssh asks through `SSH_ASKPASS`, which is Micferry itself
    and a local socket or named pipe with a random token. The sudo password
    goes through the standard input of ssh.
23. **Micferry's own key only after a password or a passphrase was needed.**
    The background connection cannot ask, and storing passwords is out of the
    question. Where the user's keys already work, nothing is added.
