<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-dark.svg">
    <img src="docs/brand/logo.svg" alt="Micferry" width="340">
  </picture>
</p>

# Micferry

**Use your local microphone with Claude Code in WSL or on a remote server.**

[По-русски](README.ru.md)

Claude Code can listen to you: type `/voice` and speak. But when it runs on
another machine, it cannot hear the microphone of the computer in front of
you. Micferry carries your voice there.

> [!WARNING]
> **Test version.** Speech recognition through it has not been confirmed with
> a live voice yet. See [what is ready](docs/STATUS.md).
>
> Claude Code does not officially support `/voice` over SSH, so an update of
> Claude Code may break it.

Micferry is an independent project. It is not made or endorsed by Anthropic.

## What you need

- A Mac, or a PC with Windows 10 or 11, with a microphone.
- Ubuntu or Debian on the side where Claude Code runs. Other systems have not
  been tested.
- `ssh` access to that computer, with a key or with a password.
- A Claude.ai account in Claude Code. `/voice` does not work with an API key.

## Install

**Mac** (Apple Silicon and Intel). Paste this into Terminal, then drag
Micferry into Applications:

```sh
curl -fLo ~/Downloads/Micferry-macos.dmg https://github.com/tr1gl1de/micferry/releases/download/v0.1.0-beta.2/Micferry-macos.dmg && open ~/Downloads/Micferry-macos.dmg
```

You can also [download the file](https://github.com/tr1gl1de/micferry/releases/download/v0.1.0-beta.2/Micferry-macos.dmg) with a browser. The
app is not signed by Apple yet, so macOS will then block it: open System
Settings → Privacy & Security and press "Open Anyway".

**Windows 10 and 11.** [Download the installer](https://github.com/tr1gl1de/micferry/releases/download/v0.1.0-beta.2/Micferry-windows-setup.exe)
and run it. If Windows warns about an unknown publisher, press "More info" →
"Run anyway".

All versions are on the
[releases page](https://github.com/tr1gl1de/micferry/releases).

## First start

1. Open Micferry and choose the computer where Claude Code runs. Micferry
   finds the names you use with `ssh`.
2. Micferry prepares that computer. If it needs your password there, it asks
   for it once and does not keep it.
3. When it says "Ready for your voice", start Claude Code on that computer
   with the command from the window, usually:

   ```sh
   claude-voice
   ```

   If you already have your own `claude-voice`, Micferry leaves it alone and
   shows another name to use.
4. Type `/voice tap`. Now press Space briefly, speak, and press it again.

The microphone turns on only while Claude Code is listening. You can close the
window: Micferry stays in the menu bar or near the clock.

## Common problems

| Problem | What to do |
| :-- | :-- |
| `claude-voice: command not found` | Run `~/.local/bin/claude-voice`, or open a new terminal |
| Only silence comes from the microphone | macOS: System Settings → Privacy & Security → Microphone → allow Micferry. Windows: Settings → Privacy → Microphone |
| The server refused the login | Press "Log in" and enter the password once. If that does not help, the server may not allow passwords: ask its owner |
| The beginning of a phrase is lost | In Micferry: Settings → "Keep the microphone on between phrases" |
| The wrong microphone is used | Choose another one in the window |
| The computer does not answer, but `ssh` works (macOS) | System Settings → Privacy & Security → Local Network → allow Micferry |
| Speech is recognized in the wrong language | Set the language in Claude Code: `/config`. Kazakh is not supported by `/voice` |

## Removing

In Micferry open Settings → "Remove Micferry from …". That deletes everything
Micferry added to the other computer, and nothing else. Then delete the
application itself. Packages that were installed with `apt` stay;
`sudo apt-get remove pulseaudio` removes the main one.

## Privacy

- Sound goes only to your server, inside your SSH connection. From there
  Claude Code sends it to Anthropic for recognition, as it always does.
- Micferry never saves or logs sound, and it has no telemetry.
- It opens no network ports. Passwords go straight to your server and are never
  stored.

How it works inside: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
License: [MIT](LICENSE).
