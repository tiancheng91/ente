# Ente Headless ML CLI

**English** · [简体中文](README.zh-CN.md)

Build face and semantic search indexes for your Ente Photos library on an Apple Silicon Mac. The CLI downloads and decrypts photos from your Ente server, runs inference locally with CoreML, and uploads the encrypted indexes. You can run the entire process from a terminal.

This independently maintained fork uses Ente’s Rust ML implementation, models, encryption, and data protocols. CLI releases use the `headless-cli-v*` tag prefix. [Upstream project](https://github.com/ente-io/ente) · [License](LICENSE)

## Install on an Apple Silicon Mac

Download `ente-headless-cli-macos-arm64.tar.gz`, `LICENSES.txt`, and `SHA256SUMS` from the same release into one directory. The archive contains one executable, `ente`. You can move it anywhere on your PATH. The macOS build is unsigned and has not been notarized by Apple. [Download the CLI](https://github.com/tiancheng91/ente/releases)

```sh
shasum -a 256 -c SHA256SUMS
tar -xzf ente-headless-cli-macos-arm64.tar.gz
./ente --version
```

### Try a local photo

```sh
./ente photos ml analyze-local "/path/to/photo.jpg"
```

You can analyze a local photo without an account. On the first run, the CLI downloads and verifies the Face and CLIP models from `models.ente.com` and caches them in `~/Library/Caches/ente/headless-ml/`. Once cached, you can add `--offline` to analyze local photos offline.

The JSON output reports the number of faces detected (`face_count`), the number of dimensions in the image embedding (`clip_dimensions`), and whether the run used CoreML (`used_coreml`).

### Index a self-hosted Ente library

Enable machine learning for your account in Ente Photos settings. Replace the example API address and album name below with your own. Sign in, preview the batch, then run it.

```sh
./ente account login --app photos --host https://api.example.org
./ente photos ml index --album "Family" --limit 10 --dry-run
./ente photos ml index --album "Family" --limit 10
```

- Index and daemon remember verified images per account across restarts. Server-reported ML changes invalidate the corresponding entries. Use `index --rescan` for a full remote check, or add `--dry-run` to count missing work. Complete indexes are preserved. The JSON field `cached` counts local skips included in `skipped`.
- Run `ente photos ml status --account YOUR_ACCOUNT` to count locally verified images without accessing object storage or the server.
- `--dry-run` checks the server and counts images that need indexing. It skips original downloads and index uploads.
- `--limit` caps the number of images that need work in this run. Omit `--album` to scan images owned by the account.
- The CLI skips images with complete indexes. If only the Face or CLIP index is missing, it computes that part and merges it with the existing index before uploading.
- The CLI processes one image at a time and removes the temporary decrypted original after processing. If interrupted, rerun the same command to continue.

## Run automatically on macOS

With `ente` on your PATH and the account already logged in, download the LaunchAgent installer from the same release and run it with your local account name. The agent starts at login and on installation. It runs `ente photos ml daemon`, which continuously processes the current library until it reaches the end, then waits 15 minutes and syncs again. Run it in the foreground with `ente photos ml daemon --account YOUR_ACCOUNT --poll-seconds 900`. To count outstanding images separately, use `ente photos ml index --account YOUR_ACCOUNT --dry-run` without a limit. launchd runs one instance of the job at a time. The installer uses the absolute CLI path and the existing vault key file at `~/.config/ente-cli/vault-key` if present. Model download and indexing progress goes to stderr. Each completed run writes a JSON summary to stdout.

```sh
bash install-headless-launchagent.sh YOUR_ACCOUNT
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
