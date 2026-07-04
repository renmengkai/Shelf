# Shelf · 后端(shelf-server)

按 SDD v1.3 实现的可运行后端(app origin `:8080` + sandbox origin `:8081` 物理双端口)。

**单文件发行**:前端 `web/dist` 在构建期用 rust-embed 嵌入本二进制(`assets` 模块),app origin 上
非 `api/`、`p/`、`sbx/` 的 GET 一律由嵌入资源服务(带 SPA 客户端路由回退)。因此**分发一个 `shelf`
可执行文件即托管前端 SPA + API + sbx**,目标机无需 Node/Vite。打包见根 `bundle.sh`(全静态 musl、
零动态依赖,需 musl C 工具链如 `musl-gcc`)。注:因嵌入,编译后端前须先 `cd web && npm run build` 产出 `dist`。

## 已实现(有 cargo 测试 + 运行时冒烟验证)

- **鉴权**:邮箱+密码+邀请绑定+magic-link;`register → set-password → login → logout → /api/me`;argon2id、HMAC 会话、即时撤权(auth_version)、密码策略(PWD-*)。
- **发信 transport**:`resend`(REST)、`smtp`(lettre + TLS,163/QQ/Gmail)、`aliyun_directmail`(SingleSendMail + POP HMAC-SHA1 签名)。构造/凭据校验有单测;实际投递需真实邮箱服务/凭据。
- **目录/文件**:`GET /api/tree`、`/api/folders/{id}/nodes`、`/api/nodes/{id}`;上传/替换版本(base64)、改名/移动、软删(删除联动 DELETE-*)、文件夹增删(cascade)。
- **摄入 + 转换**:magic-bytes 定 normalized_type;txt/md/json/csv → 净化 HTML;image 直出;**pdf 直渲(沙箱 application/pdf)**;**office → LibreOffice 转 PDF**(soffice,已 E2E 验证 previewStatus=ready);**video → ffmpeg 抽封面帧**;转换失败降级 download_only/unsupported。
- **导入**:`shelf import <dir>`(IMPORT-*:canonicalize 在 root 内、不跟随 symlink、忽略隐藏/.git/.env、清洗文件名、限大小/数量)。
- **并发**:mutation 带 `expectedRevision` → 不匹配 409(CONC-2);每次 mutation bump revision。
- **上传**:JSON base64 与 **multipart/form-data** 两种(multipart 免 CSRF token、仍校验 Origin,M-4/M-5)。
- **隧道**:`--mode tunnel`(cloudflared quick 隧道零账号暴露)/ `down [--purge]`;命名隧道 ingress 配置生成(生产走 CF_API_TOKEN)。
- **预览网关**:`/api/nodes/{id}/preview` 签发 signed token → `/sbx/preview/{token}`(sandbox origin,断网 CSP,验 token + visibility_version + auth_version 即时撤权 + slug)。
- **下载**:`/api/nodes/{id}/download` 永远 attachment + nosniff + no-store,策略 DOWNLOAD-*(reviewer/admin/public 默认 + per-node 覆盖 + unsafe 仅 admin),中文名走 RFC5987。
- **public**:`publish`/`unpublish`(visibility_version bump)、`GET /p/{slug}`(撤销/删除后 404)。
- **授权**:§9 路由矩阵(anon/reviewer/admin);mutation 需 Origin 匹配 + X-CSRF 双提交(§15)。
- **审计**:`audit_events` + SQLite hash chain(AUDIT-6)+ 可选 `.shelf/audit.jsonl`;登录/设密码/发布/撤销/删除/下载写审计。

## 端到端实测验证(均真实执行过,非仅单测)

- **邮件真发**:`smtp` transport 经真实 SMTP+TLS 把 magic 邮件发进本地 TLS 捕获服务器,捕获到 `MAIL FROM/RCPT TO`。发往外部真实邮箱只需换成真实 Resend key / 邮箱授权码 / DirectMail 凭据。
- **cloudflared 隧道**:`shelf --mode tunnel` 起 quick 隧道 → 拿到公网 `*.trycloudflare.com` URL → 经真实 Cloudflare 边缘打后端,`/api/tree` 返回 401、错密码登录 401(**回环打通**)。注:需传空 `--config` 绕开机器上残留的 `~/.cloudflared/config.yml`(已在 `spawn_quick` 内处理)。命名隧道 + 自有域名另需 CF 账号/token。
- **前端↔后端跨栈 E2E**:node 真实 `fetch`(与 `web/src/api/client.ts` 同契约)跑通 register→set-password→me(admin+csrf)→建文件夹→上传(ready)→tree→预览壳→**跨 :8081 取 sbx 产物 + 断网 CSP**→发布→`/p`→**无 CSRF mutation 403**。浏览器像素渲染需在浏览器里看,但 HTTP 集成已真实执行。
- **office→PDF**:LibreOffice 真实转换,`previewStatus=ready`(E2E 验证)。

> office/video 转换依赖机器 LibreOffice/ffmpeg(本环境齐备);目标机缺失则自动降级 download_only/unsupported。

## 快速启动

```bash
cd server
cargo run --                                  # 前台启动 http://127.0.0.1:8080
cargo run -- up                               # 后台启动;日志 .shelf/shelf.log,pid .shelf/shelf.pid
cargo run -- down                             # 停止后台服务
```

首次启动会自动生成 `SHELF_SIGNING_KEY` 并写入 `.env`;如果未配置邮件 transport 或缺少凭据,会在终端交互式录入并保存。首个管理员注册后,后续邀请在页面内创建。用 curl 调试注册流程时,可使用启动日志或页面创建出的邀请 token:

```bash
# 1) register → 发送 magic 邮件
curl -s -XPOST localhost:8080/api/auth/register -H 'Content-Type: application/json' \
  -d '{"invite":"<上面的 invite token>","email":"you@example.com"}'
# 2) set-password(两次密码,≥10 位)→ 200 + Set-Cookie
curl -si -XPOST localhost:8080/api/auth/set-password -H 'Content-Type: application/json' \
  -d '{"token":"<magic token>","password":"correct-horse-1","password2":"correct-horse-1"}'
# 3) 回访登录
curl -si -XPOST localhost:8080/api/auth/login -H 'Content-Type: application/json' \
  -d '{"email":"you@example.com","password":"correct-horse-1"}'
# 4) 带 cookie 查身份
curl -s localhost:8080/api/me -H 'Cookie: shelf_session=<cookie>'
```

## 首次配置

默认不需要先编辑 `shelf.toml`。直接启动后按提示选择发信方式并录入对应凭据:

- `resend`:发信地址 + `RESEND_API_KEY`
- `smtp`:host/port/tls/username/from_address + `SHELF_SMTP_PASSWORD`
- `aliyun_directmail`:发信地址 + 阿里云 AccessKey

```bash
cargo run --                # 缺配置会交互式录入并保存到 .env
```

> ⚠️ Resend 从海外发信。收件人清一色国内邮箱(@qq/@163/企业邮)或后端在国内出网受限时,
> 首次配置时可选择 `aliyun_directmail`。

## 配置项一览

| 位置 | 项 | 说明 |
|---|---|---|
| `shelf.toml` `[app]` | `origin` / `db_path` | 前端地址(magic 链接指向它)/ SQLite 路径 |
| `shelf.toml` `[auth]` | `session_duration` / `magic_ttl` | 会话时长 / magic token TTL(默认 8h / 15m) |
| `shelf.toml` `[mail]` | `transport` + 该 transport 的非机密字段 | 可选;不填则首次启动交互录入 |
| **`.env`(机密)** | `SHELF_SIGNING_KEY` | 会话 HMAC 签名密钥(首次启动自动生成) |
| **`.env`(机密)** | `RESEND_API_KEY` | ← **Resend key 放这** |
| **`.env`(机密)** | `SHELF_SMTP_PASSWORD` | transport=smtp 时的授权码/应用专用密码 |
| **`.env`(机密)** | `ALIYUN_DM_ACCESS_KEY_ID/_SECRET` | transport=aliyun_directmail 时 |

## 测试

```bash
cargo test          # 5 个端到端鉴权用例(注册/设密码/登录/即时撤权/一次性邀请/密码策略)
```
