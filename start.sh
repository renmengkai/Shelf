#!/usr/bin/env bash
# 一键启动:生产形态(app :8080 + sbx :8081;后端同源托管前端)
# 用法: ./start.sh            前台运行,Ctrl+C 一次性停掉前后端
#       ./start.sh --release  后端用 release 构建(转换性能更好)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CARGO_FLAGS=()
if [[ "${1:-}" == "--release" ]]; then
  CARGO_FLAGS+=(--release)
fi

# ---- 端口占用检查 ------------------------------------------------------------
for port in 8080 8081; do
  if curl -s -o /dev/null --max-time 1 "http://localhost:$port/" 2>/dev/null \
     || (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null; then
    echo "✗ 端口 $port 已被占用,请先停掉旧进程(注意: 杀 soffice 用 pkill -f '[s]office.bin')" >&2
    exit 1
  fi
done

# ---- 前端构建 ----------------------------------------------------------------
if [[ ! -d "$ROOT/web/node_modules" ]]; then
  echo "▶ 首次运行,安装前端依赖 (npm install) …"
  (cd "$ROOT/web" && npm install)
fi

echo "▶ 构建前端 (npm run build) → web/dist"
(cd "$ROOT/web" && npm run build)

# ---- 后端 --------------------------------------------------------------------
echo
echo "════════════════════════════════════════════════"
echo "  ▶ 启动服务 (app :8080 + sbx :8081)"
echo "  首次运行会在这里交互式补全配置"
echo "  Ctrl+C 停止"
echo "════════════════════════════════════════════════"

(cd "$ROOT/server" && exec cargo run "${CARGO_FLAGS[@]}" --)
