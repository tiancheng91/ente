#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -sm)" == "Darwin arm64" ]] || { echo "Apple Silicon macOS required" >&2; exit 1; }
if [[ -z "${ENTE_ONNXRUNTIME_LIBRARY:-}" ]]; then
    node ../desktop/scripts/ort.js
    ENTE_ONNXRUNTIME_LIBRARY="$(find ../desktop/node_modules/.cache/ente-onnxruntime/arm64 -name libonnxruntime.1.31.0.dylib -print -quit)"
    export ENTE_ONNXRUNTIME_LIBRARY
fi
export ENTE_BUILD_ONNXRUNTIME_LIBRARY="$(cd "$(dirname "$ENTE_ONNXRUNTIME_LIBRARY")" && pwd)/$(basename "$ENTE_ONNXRUNTIME_LIBRARY")"
unset ENTE_ONNXRUNTIME_LIBRARY
cargo build --locked --release -p ente-cli --features embedded-ort
image="${1:-../infra/ml/playground/data/singapore.jpg}"
for mode in online offline; do
    args=()
    if [[ "$mode" == offline ]]; then args+=(--offline); fi
    result="$(target/release/ente photos ml analyze-local "$image" ${args[@]+"${args[@]}"})"
    echo "$result"
    jq -e '.used_coreml == true and .clip_dimensions > 0 and .face_count >= 0' <<< "$result" >/dev/null
done
