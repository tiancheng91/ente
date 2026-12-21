# Ente Headless ML CLI

**English** · [简体中文](README.zh-CN.md)

Run face detection and semantic search indexing for a self-hosted Ente Photos library on a machine you already keep online. A home server, a compatible Linux NAS or a Mac mini can do the work while your laptop is closed.

The worker ships as a single executable and runs without a desktop session. It downloads one photo at a time, decrypts it locally and sends the encrypted index back to Ente. If your family uses separate accounts, one daemon can work through them in turn. Each account keeps its own progress across restarts.

This independently maintained fork uses Ente’s Rust ML implementation, models, encryption, and data protocols. CLI releases use the `headless-cli-v*` tag prefix. [Upstream project](https://github.com/ente-io/ente) · [License](LICENSE)

[Changelog](CHANGELOG.md)

## Install

Builds target x64 and ARM64 on macOS, Linux and Windows. Choose the matching `ente-headless-cli-<platform>-<arch>` archive. macOS and Linux use `.tar.gz`, Windows uses `.zip`. Verify the archive against the release’s `SHA256SUMS`, extract it and put the single `ente` or `ente.exe` executable on PATH. The macOS builds are unsigned and unnotarized. [CLI downloads](https://github.com/tiancheng91/ente/releases)

## Quick start

Enable machine learning in Ente Photos settings. Replace the URL with your Museum API address and enter your email and password when prompted. `personal` is the local name for this account.

```sh
ente account login --app photos --account personal --host https://api.example.org
```

Once login succeeds, start the indexer.

```sh
ente photos ml daemon --account personal
```

The daemon downloads the models on first use. Leave the terminal open for hourly scans, or press Ctrl+C to stop.

### Quick reference

| Task | Command |
| --- | --- |
| Check progress offline | `ente photos ml status --account personal` |
| Count pending images (checks the server) | `ente photos ml index --account personal --dry-run` |
| Index up to 10 images | `ente photos ml index --account personal --limit 10` |
| Index one album | `ente photos ml index --account personal --album "Trips"` |
| Recheck remote indexes | `ente photos ml index --account personal --rescan` |
| Supply the login email | `ente account login --app photos --account personal --email alice@example.org --host https://api.example.org` |
| Sign in from a credentials file | `ente account login --app photos --account personal --host https://api.example.org --input credentials.json --no-input` |
| Read local progress as JSON | `ente photos ml status --account personal --offline --json` |
| Add a second account | `ente account login --app photos --account family --host https://api.example.org` |
| List local accounts | `ente account list` |

Choose an unused alias for a second account. Omitting `--account` signs in again as the currently selected account.

### Run continuously (optional)

| Task | Command |
| --- | --- |
| One account | `ente photos ml daemon --account personal` |
| Selected accounts | `ente photos ml daemon --accounts personal family` |
| All signed-in Photos accounts | `ente photos ml daemon --all-account` |
| Scan one album every 30 minutes | `ente photos ml daemon --account personal --album "Trips" --poll-seconds 1800` |

The first scan starts immediately. The daemon scans accounts in turn and skips hourly ticks while a scan is running. Accounts with ML turned off are skipped. Their verified progress is reused when ML is enabled again.

Run `ente photos ml status --account personal` during a scan. Each successful index upload and local save increases `verified` without waiting for the next scan.

Unsupported images count as `failed` in `ml status`. The CLI remembers them locally per account and skips them on future scans. Use `ml index --rescan` after a decoder upgrade to retry them and recheck the entire selection.

### Try a local photo

```sh
ente photos ml analyze-local "/path/to/photo.jpg"
```

You can analyze a local photo without an account. On the first run, the CLI downloads and verifies the Face and CLIP models from `models.ente.com` and stores them in the system cache directory (`~/Library/Caches/ente/headless-ml/` on macOS). Once cached, you can add `--offline` to analyze local photos offline.

The JSON output reports the number of faces detected (`face_count`), the number of dimensions in the image embedding (`clip_dimensions`), and whether the run used CoreML (`used_coreml`).

## Run automatically on macOS

Run the installer without arguments to index all locally signed-in Photos accounts. Both the terminal CLI and the agent read `~/.config/ente-cli/vault-key` when `ENTE_CLI_VAULT_KEY` is unset, falling back to system secret storage when the file is absent. Keep the existing key file private (`chmod 600`). Existing account data stays in the same directory.

After installing the release CLI and signing in, run this as the same user:

```sh
curl -fsSLo install-headless-launchagent.sh https://raw.githubusercontent.com/tiancheng91/ente/2932867edcefc3df3e49264925ba99a32c6185b8/rust/scripts/install-headless-launchagent.sh && bash install-headless-launchagent.sh
```

Check the service status:

```sh
launchctl print "gui/$(id -u)/net.appsvc.ente-headless-ml"
```

Look for `state = running` and a `pid`. If you see `Could not find service`, the job is not loaded in this login session. If the process keeps exiting, a nonzero `last exit code` indicates a previous failure. To see CLI errors directly, run `ente photos ml daemon --all-account` in a terminal.

To uninstall:

```sh
launchctl bootout "gui/$(id -u)/net.appsvc.ente-headless-ml"
rm "$HOME/Library/LaunchAgents/net.appsvc.ente-headless-ml.plist"
```

## Run automatically on Linux

Run the same installer as the Linux user who logged into Ente. It starts a systemd user service immediately and enables it at login. To keep it running after logout, enable lingering for that user with `loginctl enable-linger "$USER"`.

After installing the release CLI and signing in, run this as the same user:

```sh
curl -fsSLo install-headless-launchagent.sh https://raw.githubusercontent.com/tiancheng91/ente/2932867edcefc3df3e49264925ba99a32c6185b8/rust/scripts/install-headless-launchagent.sh && bash install-headless-launchagent.sh
```

Check the service status:

```sh
systemctl --user status ente-headless-ml.service
journalctl --user -u ente-headless-ml.service -f
```

## Build and release

From the `rust/` directory, run `cargo build --locked --release -p ente-cli --features headless-ml`. When running from source, set `ENTE_ONNXRUNTIME_LIBRARY` to the path of a compatible dynamic library. The release binary embeds ONNX Runtime and loads it through a private temporary file when inference starts. [Source build instructions](docs/docs/cli/photos.md#analyze-a-local-image-on-apple-silicon)

GitHub Actions builds the CLI on macOS ARM64, extracts the release archive, and verifies offline CoreML inference with the packaged CLI. Pushing a new `headless-cli-vX.Y.Z` tag publishes the verified archive and its SHA-256 checksum file to this repository’s Releases. [Release workflow](.github/workflows/headless-ml-poc.yml)
