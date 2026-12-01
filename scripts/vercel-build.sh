#!/usr/bin/env bash
# Build osmos-web for Vercel. Installs the Rust toolchain when it is missing.
set -euo pipefail

WASM_PACK_VERSION=0.15.1

export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"

fetch() {
  local url=$1
  local output=$2
  local attempt
  for attempt in 1 2 3; do
    if curl -fsSL --retry 2 --retry-delay 3 -o "$output" "$url"; then
      return 0
    fi
    echo "download failed (attempt $attempt): $url" >&2
    sleep $((attempt * 5))
  done
  return 1
}

if ! command -v cargo >/dev/null 2>&1; then
  fetch https://sh.rustup.rs /tmp/rustup-init.sh
  sh /tmp/rustup-init.sh -y --profile minimal --default-toolchain stable
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

if ! rustup target list --installed | grep -qx wasm32-unknown-unknown; then
  rustup target add wasm32-unknown-unknown
fi

if ! command -v wasm-pack >/dev/null 2>&1; then
  package="wasm-pack-v${WASM_PACK_VERSION}-x86_64-unknown-linux-musl"
  fetch "https://github.com/rustwasm/wasm-pack/releases/download/v${WASM_PACK_VERSION}/${package}.tar.gz" /tmp/wasm-pack.tar.gz
  tar -xzf /tmp/wasm-pack.tar.gz -C /tmp
  mkdir -p "$HOME/.local/bin"
  install -m 755 "/tmp/${package}/wasm-pack" "$HOME/.local/bin/wasm-pack"
fi

cd "$(dirname "$0")/.."
npm --prefix osmos-web run build:wasm
npm --prefix osmos-web run build
