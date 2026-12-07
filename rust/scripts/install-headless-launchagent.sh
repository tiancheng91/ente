#!/bin/bash
set -euo pipefail
umask 077
account=${1:?Usage: install-headless-launchagent.sh ACCOUNT}
cli=$(command -v ente)
[[ $cli == /* && -x $cli ]] || { echo "Install ente in PATH first" >&2; exit 1; }
"$cli" photos ml daemon --help >/dev/null || { echo "Install a CLI with daemon support first" >&2; exit 1; }
label=net.appsvc.ente-headless-ml
domain="gui/$(id -u)"
dir="$HOME/Library/LaunchAgents"
logs="$HOME/Library/Logs/ente-headless-ml"
keyfile="$HOME/.config/ente-cli/vault-key"
mkdir -p "$dir" "$logs"
plist="$dir/$label.plist"
tmp=$(mktemp "$dir/.ente-agent.XXXXXX")
trap 'rm -f "$tmp"' EXIT
plutil -create xml1 "$tmp"
plutil -insert Label -string "$label" "$tmp"
plutil -insert RunAtLoad -bool YES "$tmp"
plutil -insert KeepAlive -bool YES "$tmp"
plutil -insert ThrottleInterval -integer 30 "$tmp"
plutil -insert ProgramArguments -xml '<array/>' "$tmp"
args=(/bin/sh -c 'set -eu
if [ -f "$3" ]; then
  ENTE_CLI_VAULT_KEY=$(cat "$3")
  export ENTE_CLI_VAULT_KEY
fi
exec "$1" photos ml daemon --account "$2" --no-input' ente-agent "$cli" "$account" "$keyfile")
for i in "${!args[@]}"; do
    plutil -insert "ProgramArguments.$i" -string "${args[$i]}" "$tmp"
done
plutil -insert StandardOutPath -string "$logs/results.log" "$tmp"
plutil -insert StandardErrorPath -string "$logs/progress.log" "$tmp"
plutil -lint "$tmp"
mv "$tmp" "$plist"
if launchctl print "$domain/$label" >/dev/null 2>&1; then
    launchctl bootout "$domain/$label"
fi
launchctl bootstrap "$domain" "$plist"
echo "Installed $label. Follow progress with: tail -F \"$logs/progress.log\""
