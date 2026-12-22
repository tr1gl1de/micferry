# Contributing

Issues and pull requests are welcome in English or Russian.

## The interface

```sh
cd app
npm ci
npm run dev          # clickable mock-up of the wizard
npm run lint && npm test && npm run test:layout
```

`test:layout` needs Chrome, or `BROWSER_PATH` with the path to a Chromium.
Every text goes into all three languages at once.

## Before a pull request

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p micferry-agent
cargo test --workspace
```

The end-to-end tests need Linux with `pulseaudio`, `pulseaudio-utils`,
`libasound2-plugins`, `alsa-utils` and `openssh-server`; without them they are
skipped. They use a temporary home directory and open no ports.

`cargo test` finds the agent by itself. To run a client you built yourself,
set `MICFERRY_AGENT_DIR` to a directory with `micferry-agent-x86_64` and
`micferry-agent-aarch64`; [build.yml](.github/workflows/build.yml) shows how
to make them.

- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org).
- Add a test for every bug you fix.
- Never commit real host names, addresses, user names or keys.
- Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and
  [docs/DECISIONS.md](docs/DECISIONS.md) first.
