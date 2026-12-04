#!/bin/sh
# 在 Mac 上编译替身（不需要 Windows、不需要 MSVC）：
#   rustup target add x86_64-pc-windows-msvc
#   sh build.sh
set -e
cd "$(dirname "$0")"
mkdir -p dist
rustc --edition 2021 --target x86_64-pc-windows-msvc -A warnings \
  -C panic=abort -C opt-level=s -C debuginfo=0 \
  -C linker=rust-lld -C linker-flavor=lld-link \
  -C link-arg=/ENTRY:mainCRTStartup -C link-arg=/SUBSYSTEM:WINDOWS -C link-arg=/NODEFAULTLIB \
  --remap-path-prefix="$PWD=." \
  -o "dist/Vuplex WebView.vuplex" src/vxwrap.rs
shasum -a 256 "dist/Vuplex WebView.vuplex"
