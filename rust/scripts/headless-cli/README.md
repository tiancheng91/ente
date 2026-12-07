# Ente Headless ML CLI for Apple Silicon

Extract the complete archive and run `./ente` from the extracted directory.
The launcher locates the bundled ONNX Runtime. This distribution is unsigned
and has not been notarized by Apple.

```sh
./ente --version
./ente photos ml analyze-local /path/to/photo.jpg
./ente photos ml index --help
```

Local analysis downloads the official Face and CLIP models on first use.
To index an account, sign in with the CLI and enable machine learning for that
account in Ente Photos. Preview an album with
`./ente photos ml index --album Trips --limit 10 --dry-run`.
