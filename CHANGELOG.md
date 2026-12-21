# Ente Headless ML CLI changelog

## Unreleased

## 0.1.7

- `photos ml status` now counts each successful upload immediately. Normal scans skip reading back matching uploads. The local ML database is upgraded on first use. Back up account data before upgrading if you plan to roll back.

## 0.1.6

- Clarified the image path argument in `photos ml analyze-local --help`.

- Both `photos ml index` and `photos ml daemon` continue after a photo fails to decode. The scan summary lists affected files in `failed_ids`.
- The CLI remembers unsupported images locally per account, including HEVC images with IPCM enabled. Later scans skip those files before remote lookup. Check `photos ml status` for the `failed` count. Other decode errors are retried on the next scan.
- Use `photos ml index --rescan` to retry unsupported images after a decoder upgrade. This rechecks all remote indexes in the selected scope.

**Upgrade note:** The CLI upgrades the local ML database on first use. Older versions cannot open the upgraded database. Back up the local account data before upgrading if you may need to roll back.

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
