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
> **Early prototype.** For now this is a console program, and there is no
> installer yet. Speech recognition through it has not been confirmed with a
> live voice. See [what is ready](docs/STATUS.md).
>
> Claude Code does not officially support `/voice` over SSH, so an update of
> Claude Code may break it.

Micferry is an independent project. It is not made or endorsed by Anthropic.

## What you need

- A Mac, or a PC with Windows 10 or 11, with a microphone.
- Ubuntu or Debian on the side where Claude Code runs. Other systems have not
  been tested.
- A working `ssh <name>` command that leads there without asking for a
  password.
- A Claude.ai account in Claude Code. `/voice` does not work with an API key.

## First start

1. Download the program.

   **Mac**, in Terminal:

   ```sh
   curl -fL https://github.com/tr1gl1de/micferry/releases/download/v0.1.0-beta.1/micferry-macos.tar.gz | tar xz
   ```

   **Windows**, in PowerShell:

   ```powershell
   curl.exe -fLO https://github.com/tr1gl1de/micferry/releases/download/v0.1.0-beta.1/micferry-windows.zip
   Expand-Archive micferry-windows.zip .
   ```

   All versions are on the [releases page](https://github.com/tr1gl1de/micferry/releases).
2. Run it with the same name that you use for `ssh`
   (on Windows type `.\micferry.exe` instead of `./micferry`):

   ```sh
   ./micferry --host my-server
   ```

   The first time it installs its small helper on the server. If the server
   lacks some packages, you will see a command to install them.
3. On the server, start Claude Code with this command instead of `claude`:

   ```sh
   claude-voice
   ```

   If you already have your own `claude-voice`, Micferry leaves it alone and
   shows another name to use.

4. Type `/voice tap`. Now press Space briefly, speak, and press it again.

The microphone turns on only while Claude Code is listening.

## Common problems

| Problem | What to do |
| :-- | :-- |
| `claude-voice: command not found` | Run `~/.local/bin/claude-voice`, or open a new terminal |
| Only silence comes from the microphone | macOS: System Settings → Privacy & Security → Microphone → allow your terminal, then restart it |
| The server refused the login | `ssh my-server` must work without a password. If your key has a passphrase, run `ssh-add` |
| The beginning of a phrase is lost | Start with `--always-on`: the microphone will stay on |
| The wrong microphone is used | `micferry --list-mics`, then `--mic "Name"` |
| Speech is recognized in the wrong language | Set the language in Claude Code: `/config`. Kazakh is not supported by `/voice` |

## Removing

```sh
./micferry --host my-server --remove
```

This deletes from the server everything Micferry added, and nothing else.
Then delete the `micferry` file. Packages that you installed with `apt` stay;
`sudo apt-get remove pulseaudio` removes the main one.

## Privacy

- Sound goes only to your server, inside your SSH connection. From there
  Claude Code sends it to Anthropic for recognition, as it always does.
- Micferry never saves or logs sound, and it has no telemetry.
- It opens no network ports and never asks for passwords.

How it works inside: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
License: [MIT](LICENSE).
