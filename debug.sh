#!/usr/bin/env bash
# 用 debug 模式啟動 Tauri app（前端 Vite dev server + Rust debug build，有熱重載）。
#
# 用法：./debug.sh
set -euo pipefail

cd "$(dirname "$0")"

if ! command -v yarn >/dev/null 2>&1; then
  echo "找不到 yarn，請先安裝：npm install -g yarn" >&2
  exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "找不到 cargo，請先安裝 Rust：https://rustup.rs" >&2
  exit 1
fi

# 第一次執行或 package.json 比 node_modules 新時，安裝前端套件。
if [ ! -d node_modules ] || [ package.json -nt node_modules ]; then
  echo "==> 安裝前端套件"
  yarn install
fi

# Rust panic 時印出完整的 backtrace。
export RUST_BACKTRACE=1

echo "==> 啟動 tauri dev"
exec yarn tauri dev
