#!/bin/bash
set -euo pipefail
umask 077
if (( $# )); then
    echo "Usage: bash install-headless-launchagent.sh (installs the daemon for all signed-in Photos accounts)"
    [[ $# == 1 && ( $1 == --help || $1 == -h ) ]] && exit 0
    exit 2
fi

cli=$(type -P ente) || { echo "Install ente in PATH first." >&2; exit 1; }
cli="$(cd "$(dirname "$cli")" && pwd -P)/$(basename "$cli")"
help=$("$cli" photos ml daemon --help)
grep -Eq -- "(^|[[:space:],])--all-account([[:space:],=]|$)" <<< "$help" || { echo "This ente CLI does not support --all-account." >&2; exit 1; }
case $(uname -s) in
Linux)
    unit=ente-headless-ml.service
    dir="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
    systemctl --user show-environment >/dev/null || { echo "Cannot reach your systemd user manager." >&2; exit 1; }
    mkdir -p "$dir"
    file="$dir/$unit"
    tmp=$(mktemp "$dir/.ente-unit.XXXXXX")
    backup="$tmp.previous"
    trap 'rm -f "$tmp" "$backup"' EXIT
    # A colon prefix disables systemd's environment expansion in ExecStart.
    [[ $cli != *[[:cntrl:]]* ]] || { echo "Control character in executable path." >&2; exit 2; }
    cli=${cli//\\/\\\\}
    cli=${cli//\"/\\\"}
    cli=${cli//%/%%}
    cat > "$tmp" <<EOF
[Unit]
Description=Ente Photos ML indexer

[Service]
ExecStart=":$cli" photos ml daemon --all-account
Restart=on-failure
RestartSec=30

[Install]
WantedBy=default.target
EOF
    [[ ! -f $file ]] || cp -p "$file" "$backup"
    enabled=false
    active=false
    if systemctl --user is-enabled --quiet "$unit"; then enabled=true; fi
    if systemctl --user is-active --quiet "$unit"; then active=true; fi
    mv "$tmp" "$file"
    if systemctl --user daemon-reload && systemctl --user enable "$unit" && systemctl --user restart "$unit"; then
        echo "Installed $unit. Follow progress with: journalctl --user -u $unit -f"
        exit 0
    fi
    if ! "$enabled"; then systemctl --user disable "$unit"; fi
    if [[ -f $backup ]]; then mv "$backup" "$file"; else rm -f "$file"; fi
    systemctl --user daemon-reload
    if "$active"; then systemctl --user restart "$unit"; fi
    exit 1 ;;
Darwin) ;;
*) echo "This installer supports macOS and Linux with systemd." >&2; exit 1 ;;
esac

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
cat > "$tmp" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
    <key>Label</key><string>net.appsvc.ente-headless-ml</string>
    <key>KeepAlive</key><true/>
    <key>RunAtLoad</key><true/>
    <key>ThrottleInterval</key><integer>30</integer>
    <key>ProgramArguments</key>
    <array><string>photos</string><string>ml</string><string>daemon</string><string>--all-account</string></array>
</dict>
</plist>
PLIST
plutil -insert ProgramArguments.0 -string "$cli" "$tmp"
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
