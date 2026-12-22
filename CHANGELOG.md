# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com), and
versions follow [SemVer](https://semver.org).

## [Unreleased]

## [0.1.0-beta.2] - 2026-12-22

### Changed

- Passwords and questions about a new server appear in the window. Micferry no
  longer opens a terminal and installs missing packages itself.

### Added

- Login with a password: it is needed once, then Micferry uses a key of its
  own. Your keys stay untouched, and removing Micferry removes the key.

## [0.1.0-beta.1] - 2026-12-22

The first version for testing.

### Added

- Application for the menu bar (macOS) and the tray (Windows): choice of the
  computer and the microphone, microphone test, status, help with errors.
- Console prototype for macOS and Windows: `micferry --host <ssh alias>`.
- Linux agent with a virtual microphone and the `claude-voice` command. The
  client installs and updates it.
- The microphone is on only while somebody records; `--always-on` changes that.
- Reconnection after network failures and sleep.
- `--list-mics`, `--mic`, `--test-mic`, `--tone` and `--remove`.
- Logo, icons and [brand guide](docs/brand/BRAND.md).
- Clickable mock-up of the setup wizard in Russian, English and Kazakh.

### Fixed

- The sound server could stay on the Linux side after exit.
