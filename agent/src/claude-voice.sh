#!/bin/sh
# Created by Micferry. Runs Claude Code with the Micferry microphone.
# Remove it with: micferry --host <server> --remove
base="$HOME/.local/share/micferry"
if ! [ -S "$base/run/native" ]; then
    echo "Micferry is not connected. Turn it on, and /voice will start working." >&2
fi
export PULSE_SERVER="unix:$base/run/native"
export PULSE_COOKIE="$base/run/cookie"
export PULSE_SOURCE=micferry.monitor
export PULSE_SINK=micferry_out
export ALSA_CONFIG_PATH="$base/asound.conf"
for claude in "$(command -v claude)" "$HOME/.local/bin/claude" "$HOME/.claude/local/claude"; do
    [ -x "$claude" ] && exec "$claude" "$@"
done
echo "Claude Code is not installed: https://code.claude.com/docs/en/setup" >&2
exit 127
