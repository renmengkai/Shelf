#!/usr/bin/env bash
# 一键启动:后端 (app :8080 + sbx :8081) + 前端 Vite dev (:5173)
# 用法: ./start.sh            前台运行,Ctrl+C 一次性停掉前后端
#       ./start.sh --release  后端用 release 构建(转换性能更好)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LOG_DIR="$ROOT/.start-logs"
mkdir -p "$LOG_DIR"

CARGO_FLAGS=()
if [[ "${1:-}" == "--release" ]]; then
  CARGO_FLAGS+=(--release)
fi

# ---- 端口占用检查 ------------------------------------------------------------
for port in 8080 8081 5173; do
  if curl -s -o /dev/null --max-time 1 "http://localhost:$port/" 2>/dev/null \
     || (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null; then
    echo "✗ 端口 $port 已被占用,请先停掉旧进程(注意: 杀 soffice 用 pkill -f '[s]office.bin')" >&2
    exit 1
  fi
done

PIDS=()
cleanup() {
  trap - EXIT INT TERM
  echo
  echo "正在停止…"
  for pid in "${PIDS[@]}"; do
    kill "$pid" 2>/dev/null || true
  done
  wait 2>/dev/null || true
  echo "已全部停止。"
}
trap cleanup EXIT INT TERM

# ---- 后端 --------------------------------------------------------------------
echo "▶ 启动后端 (server: app :8080 + sbx :8081) … 日志: $LOG_DIR/server.log"
(cd "$ROOT/server" && exec cargo run "${CARGO_FLAGS[@]}" -- serve) \
  >"$LOG_DIR/server.log" 2>&1 &
PIDS+=($!)

# 等后端就绪(首次 cargo build 可能较久,最长等 5 分钟)
printf "  等待后端就绪"
for i in $(seq 1 300); do
  if curl -s -o /dev/null --max-time 1 "http://localhost:8080/"; then
    echo " ✓"
    break
  fi
  if ! kill -0 "${PIDS[0]}" 2>/dev/null; then
    echo
    echo "✗ 后端启动失败,最近日志:" >&2
    tail -n 30 "$LOG_DIR/server.log" >&2
    exit 1
  fi
  printf "."
  sleep 1
  if [[ $i -eq 300 ]]; then
    echo
    echo "✗ 等待后端超时(300s),日志见 $LOG_DIR/server.log" >&2
    exit 1
  fi
done

# ---- 前端 --------------------------------------------------------------------
if [[ ! -d "$ROOT/web/node_modules" ]]; then
  echo "▶ 首次运行,安装前端依赖 (npm install) …"
  (cd "$ROOT/web" && npm install)
fi

echo "▶ 启动前端 (Vite dev :5173) … 日志: $LOG_DIR/web.log"
(cd "$ROOT/web" && exec npm run dev) >"$LOG_DIR/web.log" 2>&1 &
PIDS+=($!)

printf "  等待前端就绪"
for i in $(seq 1 60); do
  if curl -s -o /dev/null --max-time 1 "http://localhost:5173/"; then
    echo " ✓"
    break
  fi
  if ! kill -0 "${PIDS[1]}" 2>/dev/null; then
    echo
    echo "✗ 前端启动失败,最近日志:" >&2
    tail -n 30 "$LOG_DIR/web.log" >&2
    exit 1
  fi
  printf "."
  sleep 1
  if [[ $i -eq 60 ]]; then
    echo
    echo "✗ 等待前端超时(60s),日志见 $LOG_DIR/web.log" >&2
    exit 1
  fi
done

echo
echo "════════════════════════════════════════════════"
echo "  ✓ 全部就绪"
echo "  前端:  http://localhost:5173   ← 必须用 localhost,勿用 127.0.0.1"
echo "  后端:  http://localhost:8080  (app) / :8081 (sbx)"
echo "  日志:  tail -f $LOG_DIR/server.log $LOG_DIR/web.log"
echo "  Ctrl+C 停止全部"
echo "════════════════════════════════════════════════"

wait
