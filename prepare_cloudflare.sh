#!/usr/bin/env bash

# ----------------------------------------------------------
# Cloudflare公開用ファイル切り出しスクリプト
# target/cloudflare-upload/ に必要な成果物をコピーする
# ----------------------------------------------------------

set -euo pipefail

PROJECT_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
WEB_DIR="$PROJECT_ROOT/poker_web"
OUTPUT_DIR="$PROJECT_ROOT/target/cloudflare-upload"

if [[ ! -f "$WEB_DIR/index.html" || ! -f "$WEB_DIR/pkg/poker_web.js" || ! -f "$WEB_DIR/pkg/poker_web_bg.wasm" ]]; then
  printf '%s\n' "公開用ファイルが見つかりません。先にプロジェクトルートで次を実行してください:" \
    "wasm-pack build poker_web --target web" >&2
  exit 1
fi

rm -rf "$OUTPUT_DIR"
mkdir -p "$OUTPUT_DIR/pkg"
cp "$WEB_DIR/index.html" "$OUTPUT_DIR/index.html"
cp "$WEB_DIR/pkg/poker_web.js" "$OUTPUT_DIR/pkg/poker_web.js"
cp "$WEB_DIR/pkg/poker_web_bg.wasm" "$OUTPUT_DIR/pkg/poker_web_bg.wasm"

printf '%s\n' "Cloudflareアップロード用ファイルを準備しました:" "$OUTPUT_DIR"
