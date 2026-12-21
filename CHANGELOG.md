# Ente Headless ML CLI changelog

## Unreleased

- Keep indexing after an image fails to decode. Unsupported images are remembered per account and skipped until an explicit `--rescan`. The local ML database is upgraded on first use. Older CLI builds cannot open the upgraded database.

## 0.1.5

- The macOS installer uses the default launchd output settings.

- Run the installer without arguments on macOS (launchd) or Linux (systemd user service) to index all signed-in Photos accounts. Installer account selectors have been removed.

- The daemon skips accounts with machine learning turned off and reuses their verified index progress when enabled again.

## 0.1.4

- Build single-executable archives for macOS, Linux and Windows on x64 and ARM64. The workflow tests the extracted executable with a real photo before publishing.
- Indexing remembers verified files per account across restarts. Use `photos ml index --rescan` to recheck remote indexes, or `photos ml status --account NAME` to see local eligible, verified and unverified counts without accessing object storage.
- The daemon requires an explicit account selection. Use `--account NAME`, `--accounts NAME1 NAME2`, or `--all-account`. It processes accounts sequentially, starts immediately, and skips hourly ticks while a round is running.
- The CLI reads an existing `~/.config/ente-cli/vault-key` when the vault key environment variable is unset. The macOS LaunchAgent installer defaults to all signed-in Photos accounts, accepts the CLI’s account flags and restores the previous configuration if launchd rejects a replacement.

## 0.1.3

- Added continuous daemon indexing and polling for new photos after the library scan completes.

## 0.1.2

- Added model-download and indexing progress, plus a macOS LaunchAgent installer.

## 0.1.1

- Bundled ONNX Runtime in the Apple Silicon executable.
- Added English and Simplified Chinese project documentation.

## 0.1.0

- First Headless ML CLI release for Apple Silicon.
