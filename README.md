# Shelf · 文档共享查阅门户

![Shelf 文档共享查阅门户](social-preview.png)

单项目**机密交付物查阅门户**:把交付文档(md/pdf/office/图片/csv…)集中托管,指定查阅人凭邀请注册后在**隔离沙箱**里安全预览与查阅;支持按文件生成可撤销的公开直链。lan / tunnel 两种部署形态,Rust 本地内核,零外部数据库。

- 规格真源:`docs/Shelf-系统设计文档-SDD-v1.2.md`(文件名 v1.2,**内容已升级至 SDD v1.3**;§25 实现约束冻结优先于正文)
- 任务追溯:`docs/任务清单-tasklist-v1.md`(M0–M7 可追溯矩阵 + 待裁定 D1–D5)
- 视觉真源:`docs/prototype/`(交互原型 + 设计提示词)

## 目录结构

```
server/   Rust 后端(tiny_http + rusqlite):鉴权 · 目录/版本 · 摄入转换 · 签名预览网关 ·
          公开直链 · 审计链;详见 server/README.md
web/      React + Vite + TS 前端 SPA:桌面三栏 / 移动层叠 / 六态预览;
          生产构建后由 Rust 后端同源托管;vitest 使用 mock 语义;详见 web/README.md
docs/     SDD · 任务清单 · 原型与设计提示词
```

## 快速启动(本机)

```bash
./start.sh             # 构建前端并启动生产形态服务(Ctrl+C 停止);--release 用后端 release 构建
                       # 前台输出日志;首次运行会交互式补全配置
```

或手动启动:

```bash
cd web
npm install
npm run build
cd ../server
cargo run --           # 前台运行:http://localhost:8080
cargo run -- up        # 后台运行:日志 .shelf/shelf.log,pid .shelf/shelf.pid
cargo run -- down      # 停止后台服务
```

**用 `http://localhost:8080` 访问。** 前端由后端同源托管,API 和页面同站,避免 cookie/CORS 配置分叉。

### 单文件发行(一个可执行文件即完整启动)

前端在构建期用 rust-embed 整体嵌入后端二进制,**分发一个 `shelf` 文件即可托管前端 SPA + API + sbx**,
目标机无需 Node/Vite/单独静态服务器:

```bash
./bundle.sh            # 构建前端 → 嵌入 → 全静态 musl 编译;零动态依赖、跨发行版拷贝即跑
                       # 产物 server/target/x86_64-unknown-linux-musl/release/shelf
                       # (需 musl C 工具链:Fedora `sudo dnf install musl-gcc`,脚本会自动接驳)

# 目标机(只需这一个文件):
./shelf                                           # 前台运行:http://localhost:8080(app)+ :8081(sbx)
./shelf up                                        # 后台运行:日志 .shelf/shelf.log
./shelf down                                      # 停止后台服务
```

单文件形态下前端由 app 端口(:8080)**同源**托管,`[app] origin` 缺省即 `http://localhost:8080`,
零配置直接用浏览器访问 `http://localhost:8080`。运行时仍会在当前目录建 `.shelf/`(SQLite + 内容库、后台 pid 与日志)。
文档转换预览需目标机装 LibreOffice、对外隧道需 cloudflared——二者可选,缺失时相应功能降级,主流程不受影响。

### 管理员初次注册(空库引导)

首次启动时如果账号表为空,启动日志会自动打印首个管理员邀请链接。打开该链接 → 输入邮箱 → 收 magic 认证邮件 → 设置密码(≥10 位)→ 以 admin 进入。
之后新增查阅人或管理员,在页面右上角使用“邀请查阅人 / 邀请管理员”。

## 部署模式怎么选

| 模式 | 启动 | 访问范围 | 场景 |
|------|------|---------|------|
| **lan**(默认) | `cargo run --` 或 `cargo run -- up` | bind 默认 `127.0.0.1` 仅本机;`[lan] bind="0.0.0.0"` 后局域网可达 | 自用 / 内网查阅 |
| **lan + open 只读** | 同上 + `shelf.toml` 里 `[lan] open = true` | 免登录**只读**浏览与预览(沙箱照旧),管理操作仍需 admin | 可信内网,省邀请 |
| **tunnel** | `cargo run -- --mode tunnel` 或 `cargo run -- up --mode tunnel` | cloudflared quick 隧道,`*.trycloudflare.com` 公网地址,零域名零备案 | 查阅人在外网 |

三种模式鉴权一致(邮箱+密码+邀请);首次启动会交互式选择并配置真实邮件 transport。
切 `0.0.0.0`/tunnel 对外时需联动改 `[app] origin`(cookie/CORS/magic 链接域名都锚在它上面)。

## 邮件发信(magic 认证链接投递)

默认不需要预先填写邮件配置。首次启动会询问 `resend` / `aliyun_directmail` / `smtp`,
自动生成 `SHELF_SIGNING_KEY`,并把发信地址、API key 或 SMTP 授权码保存到 `.env`。

## 验证

```bash
cd server && cargo test              # 后端 23 用例
cd web && npm test                   # 前端 34 用例(vitest,mock 语义)
cd web && npm run typecheck && npm run build
```

## 安全要点(实现即规格)

- **预览铁律**:preview_status 未 ready 绝不 inline 原件;六态(生成中/失败/不安全/不支持/仅下载/就绪)如实呈现。
- **沙箱预览**:签发短 TTL signed token → `:8081/sbx/preview/{token}`(独立 origin + 断网 CSP);
  撤销发布 / 撤权即刻使已签发 token 失效(visibility_version / auth_version)。
- **下载**:原件永远 `attachment + nosniff`;下载权限由服务端按 §9/DOWNLOAD-* 计算下发。
- **mutation 防护**:Origin 校验 + X-CSRF 双提交;并发用 expectedRevision(不匹配 409)。
- **审计**:audit_events SQLite hash chain(+ 可选 jsonl),登录/发布/删除/下载留痕。
