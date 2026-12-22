# Status

**Now: stage 2, the first beta of the application. Waiting for a check with a live voice.**

| Stage | State |
| :-- | :-- |
| 0. Repository and prototype | built, waits for the live check |
| 1. Prototype on Windows | not started |
| 2. Tray application, first beta | built ahead of its turn, 0.1.0-beta.2 waits for the live check |
| 3. Wizard mock-up | built ahead of its turn, waits for approval of the look |
| 4. Wizard | not started |
| 5. Pairing codes and diagnostics | not started |
| 6. Undo, autostart, translations | not started |
| 7. Stable release | not started |

## Checked automatically

On every push, in CI on Ubuntu 22.04, 24.04, 26.04 and 24.04 on ARM, with real
OpenSSH and PulseAudio and a synthetic tone:

- the tone arrives with the right pitch and loudness, from the beginning and
  without gaps;
- the microphone is requested only while somebody records;
- recording goes on after the connection breaks or hangs and after PulseAudio
  is killed; the address of the sound server does not change;
- the newest device wins, the other one is told about it;
- an existing foreign `claude-voice` stays, and ours gets another name;
- missing packages and an unknown server are explained;
- no processes are left after exit, even if the sound server hangs or dies at
  that moment, `--remove` deletes everything.

On macOS and Windows: the client builds, its unit tests pass and it starts.

The wizard mock-up in `app` (made-up data, no real actions): every button
leads somewhere, every path can be finished, all texts exist in Russian,
English and Kazakh, and nothing is cut off in a real browser.

The first login with the real OpenSSH on Linux: a new server, a wrong and a
right passphrase, a refusal; afterwards Micferry's own key works without
questions. The installation of packages with the real `sudo` and a password.

A login with the password of a user, a wrong one first, on Ubuntu 22.04, 24.04
and 26.04. The same first login with a passphrase from the command line on
macOS (Intel) and on Windows with its own ssh.

The application for macOS (Intel runner) and Windows: installs from the DMG
and the installer, starts, shows its window and talks to it. Its window fits
in all states and languages in a browser with made-up data. Starting, stopping
and switching connections are covered by unit tests with a fake server.

## Checked by hand

- 2026-12-22, Ubuntu 24.04 in WSL2: the recording module of Claude Code
  2.1.355, loaded on its own, records the test tone through this scheme.
- 2026-12-22, a real Windows PC with a USB microphone: the test build starts,
  lists the microphone and explains a wrong address. No sound was sent.

## Known problems

- When the Linux side is overloaded (load average about twice the number of
  processor cores), pieces of 40-100 ms may drop out of the sound.

- 2026-12-22: the application 0.1.0-beta.1 on a Mac connected to Ubuntu 24.04
  in WSL2 over SSH, installed its part and kept the connection.

## Not checked yet

- A real microphone, on macOS and on Windows.
- `/voice` itself: whether speech is recognized and whether the beginning of a
  phrase is kept.
- A real network failure, sleep and wake.
- Sending sound from Windows.
- Starting anything on Apple Silicon (built and signed, but not run).
- Any login from the window of the application on macOS and Windows: so far
  only the command line has been checked there.
- The tray menu and the permission questions of macOS.
- The Kazakh texts have not been read by a native speaker.
- The mock-up with a screen reader.

## Next

1. The live check on a Mac (stage 0).
2. Stage 1: WSLg first, then the `wsl.exe` transport and SSH from Windows.

Left for the wizard: the list of SSH aliases (`Include`, patterns), shell
aliases.
