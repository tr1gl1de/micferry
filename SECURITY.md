# Security

Please report vulnerabilities privately:
[open a security advisory](https://github.com/tr1gl1de/micferry/security/advisories/new).
Do not create a public issue. You can write in English or Russian.

Only the latest version receives fixes.

## What Micferry promises

- It never asks for or stores passwords, and never turns off the check of a
  server's key.
- It never saves or logs sound. There is no telemetry.
- It opens no network ports. Sound travels only inside your SSH connection.
- On the server it works without root and keeps its files in
  `~/.local/share/micferry` and one command in `~/.local/bin`.

Anyone who can act as your user on the server, root included, can also listen
to the virtual microphone while it is on. Connect only to servers you trust.
