# How Micferry works

```
 your computer                         Linux: WSL or a server
┌────────────────────────┐   ssh     ┌───────────────────────────────────────┐
│ microphone → 16 kHz    │  stdin    │ micferry-agent → pacat → null sink    │
│ mono s16le → frames    │ ────────► │                            │ monitor  │
│                        │  stdout   │                            ▼          │
│ microphone on / off    │ ◄──────── │ "listening"      claude (ALSA → Pulse)│
└────────────────────────┘           └───────────────────────────────────────┘
```

## Parts

| Directory | What it is |
| :-- | :-- |
| `core` | Everything without an interface: protocol, SSH transport, microphone, resampling, reconnection |
| `cli` | Console client, and the end-to-end tests |
| `agent` | The program that the client installs on Linux |
| `app` | The tray application: `src-tauri` is the program, `src` its window. `mockup.html` is the clickable mock-up of the wizard |

## How Claude Code hears the sound

On Linux, Claude Code 2.1.355 records with a built-in native module that uses
ALSA (`libasound.so.2`, the `default` device). Only if the module cannot load
does it fall back to `arecord` or `rec`. So `claude-voice` starts `claude` with

- `ALSA_CONFIG_PATH`: a private config where `default` means PulseAudio;
- `PULSE_SERVER`: the socket of a private PulseAudio server.

Both paths are always the same, so Claude Code survives any reconnection. The
system sound, WSLg and `~/.asoundrc` are neither used nor changed.

Sounds played inside `claude-voice` go to a second null sink. Otherwise the
microphone would hear them.

## Files on the server

- `~/.local/share/micferry/bin`: the agent and its build id;
- `~/.local/share/micferry/run` (mode 0700): socket, PulseAudio config, its
  error log;
- `~/.local/share/micferry/asound.conf`;
- `~/.local/bin/claude-voice`, or `claude-micferry` if the first name is
  already taken by something else.

## Protocol, version 1

Client to agent, binary frames: `[kind: u8][length: u16 LE][payload]`.

| Kind | Meaning | Payload |
| :-- | :-- | :-- |
| 1 | audio | client clock in ms (u32 LE), then s16le samples, usually 20 ms |
| 2 | ping, every 3 s | none |
| 3 | bye | none |

Agent to client, text lines: `MICFERRY <event>`. Events:
`hello <protocol> <version> <command>`, `listening on|off`, `pong`, `replaced`, `missing-packages …`,
`need-agent <arch>`, `failed <why>`. Other lines are ignored, because login
scripts may print something.

Each side ignores what it does not know. The client carries the agents for
x86_64 and aarch64 and starts the agent only if the installed build id is the
same; otherwise it installs its own first. So the versions always match.

## Life of a session

- The microphone opens on `listening on` and closes on `listening off`.
- **Slow network.** The client keeps at most one second of unsent sound. The
  agent drops sound that is more than one second late.
- **Broken connection.** Found by ssh keepalives and by ping (12 s without an
  answer; 3 s right after the computer wakes up). Pauses before new attempts:
  1, 2, 5, 10, then 30 seconds.
- **The client vanished.** The agent leaves when its input ends or after 20 s
  without a frame. PulseAudio stays for 60 s more, so that a short failure
  does not disturb Claude Code, and then exits by itself.
- **Normal exit.** `bye` stops the agent and PulseAudio at once.
- **Two devices.** The newest wins. The other gets `replaced` and does not
  reconnect by itself.
