#!/bin/bash
set -euo pipefail
umask 077
usage() {
    echo "Usage: bash install-headless-launchagent.sh [--account NAME | --accounts NAME ... | --all-account]"
    echo "With no arguments, run all signed-in Photos accounts. You can also pass account names directly."
}

if (( $# == 0 )); then set -- --all-account; fi

case ${1:-} in
    --help|-h) usage; exit 0 ;;
    --all-account|--all-accounts)
        (( $# == 1 )) || { usage >&2; exit 2; }
        selection=(--all-account) ;;
    *)
        single=false
        case ${1:-} in
            --account) single=true; shift ;;
            --accounts) shift ;;
        esac
        if (( $# == 0 )) || { "$single" && (( $# != 1 )); }; then
            usage >&2; exit 2
        fi
        for name in "$@"; do
            [[ -n $name && $name != -* ]] || { usage >&2; exit 2; }
        done
        if (( $# == 1 )); then selection=(--account "$1"); else selection=(--accounts "$@"); fi ;;
esac

[[ $(uname -s) == Darwin ]] || { echo "LaunchAgents require macOS." >&2; exit 1; }
cli=$(type -P ente) || { echo "Install ente in PATH first." >&2; exit 1; }
cli="$(cd "$(dirname "$cli")" && pwd -P)/$(basename "$cli")"
help=$("$cli" photos ml daemon --help)
grep -Eq -- "(^|[[:space:],])${selection[0]}([[:space:],=]|$)" <<< "$help" || { echo "This ente CLI does not support ${selection[0]}." >&2; exit 1; }
label=net.appsvc.ente-headless-ml
domain="gui/$(id -u)"
dir="$HOME/Library/LaunchAgents"
logs="$HOME/Library/Logs/ente-headless-ml"
launchctl print "$domain" >/dev/null || { echo "Log in to a macOS desktop session first." >&2; exit 1; }
mkdir -p "$dir" "$logs"
plist="$dir/$label.plist"
tmp=$(mktemp "$dir/.ente-agent.XXXXXX")
backup="$tmp.previous"
trap 'rm -f "$tmp" "$backup"' EXIT
plutil -create xml1 "$tmp"
plutil -insert Label -string "$label" "$tmp"
plutil -insert RunAtLoad -bool YES "$tmp"
plutil -insert KeepAlive -bool YES "$tmp"
plutil -insert ThrottleInterval -integer 30 "$tmp"
plutil -insert ProgramArguments -xml '<array/>' "$tmp"
args=("$cli" photos ml daemon "${selection[@]}" --no-input)
for i in "${!args[@]}"; do
    plutil -insert "ProgramArguments.$i" -string "${args[$i]}" "$tmp"
done
plutil -insert StandardOutPath -string "$logs/results.log" "$tmp"
plutil -insert StandardErrorPath -string "$logs/progress.log" "$tmp"
plutil -lint "$tmp"
[[ ! -f $plist ]] || cp -p "$plist" "$backup"
loaded=false
if launchctl print "$domain/$label" >/dev/null 2>&1; then
    loaded=true
    launchctl bootout "$domain/$label"
fi
if ! { mv "$tmp" "$plist" && launchctl bootstrap "$domain" "$plist"; }; then
    if [[ -f $backup ]]; then
        mv "$backup" "$plist"
        if "$loaded"; then launchctl bootstrap "$domain" "$plist"; fi
    else
        rm -f "$plist"
    fi
    echo "Could not install $label." >&2
    exit 1
fi
echo "Installed $label. Follow progress with: tail -F \"$logs/progress.log\""
