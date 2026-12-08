# Ente Headless ML CLI

**English** · [简体中文](README.zh-CN.md)

Run face detection and semantic search indexing for a self-hosted Ente Photos library on a machine you already keep online. A home server, a compatible Linux NAS or a Mac mini can do the work while your laptop is closed.

The worker ships as a single executable and runs without a desktop session. It downloads one photo at a time, decrypts it locally and sends the encrypted index back to Ente. If your family uses separate accounts, one daemon can work through them in turn. Each account keeps its own progress across restarts.

This independently maintained fork uses Ente’s Rust ML implementation, models, encryption, and data protocols. CLI releases use the `headless-cli-v*` tag prefix. [Upstream project](https://github.com/ente-io/ente) · [License](LICENSE)

[Changelog](CHANGELOG.md)

## Install

Builds target x64 and ARM64 on macOS, Linux and Windows. Choose the matching `ente-headless-cli-<platform>-<arch>` archive. macOS and Linux use `.tar.gz`, Windows uses `.zip`. Verify the archive against the release’s `SHA256SUMS`, extract it and put the single `ente` or `ente.exe` executable on PATH. The macOS builds are unsigned and unnotarized. [CLI downloads](https://github.com/tiancheng91/ente/releases)

### Try a local photo

```sh
ente photos ml analyze-local "/path/to/photo.jpg"
```

You can analyze a local photo without an account. On the first run, the CLI downloads and verifies the Face and CLIP models from `models.ente.com` and stores them in the system cache directory (`~/Library/Caches/ente/headless-ml/` on macOS). Once cached, you can add `--offline` to analyze local photos offline.

The JSON output reports the number of faces detected (`face_count`), the number of dimensions in the image embedding (`clip_dimensions`), and whether the run used CoreML (`used_coreml`).

### Index a self-hosted Ente library

Enable machine learning in Ente Photos settings for the account you want to index. Use your Museum API URL for `--host` and your Ente login email for `--email`. Here, `personal` is a local alias you choose. The CLI prompts for your password.

```sh
ente account login --app photos --host https://api.example.org --account personal --email alice@example.org
ente photos ml index --account personal --limit 10 --dry-run
ente photos ml index --account personal --limit 10
```

To add a second account on the same server, give it an unused alias such as `family`.

```sh
ente account login --app photos --host https://api.example.org --account family --email bob@example.org
ente account list
```

If you omit `--account` when an account is already selected, the CLI tries to sign in again as that account. Using a different email can produce `authenticated identity does not match the saved account`.

- Index and daemon remember verified images per account across restarts. Server-reported ML changes invalidate the corresponding entries. Use `index --rescan` for a full remote check, or add `--dry-run` to count missing work. Complete indexes are preserved. The JSON field `cached` counts local skips included in `skipped`.
- Run `ente photos ml status --account personal` to see eligible images in the local library, verified images and the remaining unverified images without accessing object storage or the server.
- `--dry-run` checks the server and counts images that need indexing. It skips original downloads and index uploads.
- `--limit` caps the number of images that need work in this run. Omit `--album` to scan images owned by the account.
- The CLI skips images with complete indexes. If only the Face or CLIP index is missing, it computes that part and merges it with the existing index before uploading.
- The CLI processes one image at a time and removes the temporary decrypted original after processing. If interrupted, rerun the same command to continue.

## Run automatically on macOS

Start with `ente photos ml daemon --account personal`, select several with `--accounts personal family`, or explicitly choose `--all-account` for every locally signed-in Photos account. Accounts run sequentially. The first round starts immediately. Later rounds start every hour and skip ticks while a round is active. Use `--poll-seconds` to change the interval.

By default the LaunchAgent runs all locally signed-in Photos accounts. The installer also accepts the same selection as positional names or `--all-account`. Both the terminal CLI and the agent read `~/.config/ente-cli/vault-key` when `ENTE_CLI_VAULT_KEY` is unset, falling back to system secret storage when the file is absent. Keep the existing key file private (`chmod 600`). Existing account data stays in the same directory.

```sh
bash install-headless-launchagent.sh
launchctl print "gui/$(id -u)/net.appsvc.ente-headless-ml"
tail -F "$HOME/Library/Logs/ente-headless-ml/progress.log"
tail -n 5 "$HOME/Library/Logs/ente-headless-ml/results.log"
```

To uninstall:

```sh
launchctl bootout "gui/$(id -u)/net.appsvc.ente-headless-ml"
rm "$HOME/Library/LaunchAgents/net.appsvc.ente-headless-ml.plist"
```

## Build and release

From the `rust/` directory, run `cargo build --locked --release -p ente-cli --features headless-ml`. When running from source, set `ENTE_ONNXRUNTIME_LIBRARY` to the path of a compatible dynamic library. The release binary embeds ONNX Runtime and loads it through a private temporary file when inference starts. [Source build instructions](docs/docs/cli/photos.md#analyze-a-local-image-on-apple-silicon)

GitHub Actions builds the CLI on macOS ARM64, extracts the release archive, and verifies offline CoreML inference with the packaged CLI. Pushing a new `headless-cli-vX.Y.Z` tag publishes the verified archive and its SHA-256 checksum file to this repository’s Releases. [Release workflow](.github/workflows/headless-ml-poc.yml)
