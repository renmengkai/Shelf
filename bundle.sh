#!/usr/bin/env bash
# 打包「单文件」发行物:构建前端 → 嵌入 → 编译后端为**全静态 musl release**。
# 产物是**一个可执行文件**(零动态依赖,可跨发行版拷贝即跑),自带前端 SPA + API + sbx 预览网关,
# 分发它即可完整启动门户。
#
# 用法:
#   ./bundle.sh    → server/target/x86_64-unknown-linux-musl/release/shelf
#
# 运行(在目标机):
#   ./shelf                           → 前台运行 http://localhost:8080(app) + :8081(sbx)
#   ./shelf up                        → 后台运行,日志 .shelf/shelf.log
#   ./shelf down                      → 停止后台服务
#
# 说明:二进制自带前端,无需 Vite / 单独静态服务器;rusqlite=bundled + 全 rustls,无需系统 SQLite/OpenSSL。
#   运行时仍会在当前目录创建 .shelf/(SQLite + 内容库)。文档转换预览需目标机装 LibreOffice;
#   对外隧道需 cloudflared——二者可选,缺失时相应功能降级,门户主流程不受影响。
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TARGET=x86_64-unknown-linux-musl

echo "▶ [1/2] 构建前端 (npm run build) → web/dist"
[[ -d "$ROOT/web/node_modules" ]] || (cd "$ROOT/web" && npm install)
(cd "$ROOT/web" && npm run build)

echo "▶ [2/2] 编译后端 release(静态 musl,嵌入前端)"
rustup target add "$TARGET" >/dev/null 2>&1 || true

# ring(rustls/TLS 底座)含 C/汇编,交叉编到 musl 需要一个 musl 的 C 编译器 + 链接器。
# ring 默认找 x86_64-linux-musl-gcc;Fedora 的 musl-gcc 包只提供 `musl-gcc`,故用 env 指过去。
MUSL_CC=""
for c in x86_64-linux-musl-gcc musl-gcc; do command -v "$c" >/dev/null && { MUSL_CC="$c"; break; }; done
if [[ -z "$MUSL_CC" ]]; then
  cat >&2 <<'EOF'
✗ 缺 musl C 工具链(ring 需要它编 C/汇编)。任选其一后重跑 ./bundle.sh:

  · Fedora:   sudo dnf install musl-gcc          ← 本机推荐,一个小包
  · Debian:   sudo apt install musl-tools
  · 无 sudo:  用 zig 免系统工具链:
               cargo install cargo-zigbuild && <下载 zig 到 PATH>
               然后:  cd server && cargo zigbuild --release --target x86_64-unknown-linux-musl
EOF
  exit 1
fi
echo "  使用 musl 编译器: $MUSL_CC"
export CC_x86_64_unknown_linux_musl="$MUSL_CC"
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER="$MUSL_CC"

(cd "$ROOT/server" && cargo build --release --target "$TARGET")
BIN="$ROOT/server/target/$TARGET/release/shelf"

echo
echo "════════════════════════════════════════════════"
echo "  ✓ 单文件就绪: $BIN"
echo "    大小: $(du -h "$BIN" | cut -f1)"
echo "    分发后运行:  ./shelf 或 ./shelf up   → http://localhost:8080"
echo "    停止后台服务: ./shelf down"
echo "    空库首次启动会在日志里打印首个管理员邀请链接"
echo "════════════════════════════════════════════════"
