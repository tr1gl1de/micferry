# Security

Please report vulnerabilities privately:
[open a security advisory](https://github.com/tr1gl1de/micferry/security/advisories/new).
Do not create a public issue. You can write in English or Russian.

Only the latest version receives fixes.

## What Micferry promises

- Passwords are typed in its window and go straight to ssh or sudo inside the
  SSH connection. They are never stored, logged, or put on a command line.
- After a login with a password it leaves its own key on the server, without a
  passphrase and readable only by you on your computer. "Remove Micferry"
  takes the key off the server.
- It never turns off the check of a
  server's key.
- It never saves or logs sound. There is no telemetry.
- It opens no network ports. Sound travels only inside your SSH connection.
- On the server it works without root and keeps its files in
  `~/.local/share/micferry` and one command in `~/.local/bin`.

Anyone who can act as your user on the server, root included, can also listen
to the virtual microphone while it is on. Connect only to servers you trust.
