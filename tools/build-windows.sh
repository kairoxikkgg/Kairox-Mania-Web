#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p dist target/windows-package
options=(-C target-feature=+crt-static -C link-arg=/DEBUG:NONE)
if [[ -n "${KAIROX_WINDOWS_SDK:-}" ]]; then
    host="$(rustc -vV | sed -n 's/^host: //p')"
    linker="$(rustc --print sysroot)/lib/rustlib/$host/bin/rust-lld"
    options+=(-C "linker=$linker"
        -L "native=$KAIROX_WINDOWS_SDK/crt/lib/x86_64"
        -L "native=$KAIROX_WINDOWS_SDK/sdk/lib/um/x86_64"
        -L "native=$KAIROX_WINDOWS_SDK/sdk/lib/ucrt/x86_64"
        -C link-arg=/ignore:4099)
fi
target=x86_64-pc-windows-msvc
printf -v windows_flags '%s\x1f' "${options[@]}"
export CARGO_ENCODED_RUSTFLAGS="${windows_flags%$'\x1f'}"
cargo build --offline --release --target "$target" --bin kairox_server
if command -v "${KAIROX_RC:-llvm-rc}" >/dev/null; then
    rc="$(command -v "${KAIROX_RC:-llvm-rc}")"
    (cd packaging && "$rc" /no-preprocess /fo ../target/windows-package/kairox.res windows.rc)
    cargo rustc --offline --release --target "$target" --bin kairox_mania -- \
        -C "link-arg=$PWD/target/windows-package/kairox.res"
else
    cargo build --offline --release --target "$target" --bin kairox_mania
fi
install -m755 "target/$target/release/kairox_mania.exe" dist/KAIROX_MANIA.exe
install -m755 "target/$target/release/kairox_server.exe" dist/KAIROX_WebSocket.exe
python3 tools/msi.py dist/KAIROX_MANIA.exe dist/KAIROX_MANIA.msi
"${KAIROX_NSIS:-makensis}" packaging/setup.nsi
