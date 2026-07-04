# Shelf · v1 开发任务清单(可追溯矩阵)

> 源:`Shelf-系统设计文档-SDD-v1.2.md`。规则:每条任务标注来源(§节 / §25 标号 / §9 路由),验收尽量落到 doctor 或可观测行为。
> 规模:S ≈ 半天内 / M ≈ 1–3 天 / L ≈ 3 天以上或需拆。**「以 §25 为准」——正文与 §25 冲突处按 §25 实现。**
> 状态图例:`[ ]` 未开始 · `[~]` 进行中 · `[x]` 完成 · `[?]` 待裁定(见文末「待裁定项」,阻塞相关任务)。

---

## 实现状态快照(2026-07,以代码为准)

- **前端 `web/`**:设计原型 SPA 全量(桌面+移动、六态预览、三视角、发布/确认/模式登录),mock 数据层,**tsc 0 + 29 vitest 绿**。
- **后端 `server/`(Rust,app:8080 + sbx:8081 双 origin)已落地并测过**:
  - `[x]` M2 鉴权全流(register/set-password/login/logout/me、argon2id、会话、即时撤权、CSRF/Origin)
  - `[x]` M3 文件管理(上传 JSON+multipart/替换/改名移动/软删+删除联动/下载 attachment+DOWNLOAD-*/并发 expected_revision 409)
  - `[x]` M4 安全预览(摄入 magic-bytes、净化预览产物、**pdf 直渲/office→LibreOffice PDF(E2E 验证 ready)/video→ffmpeg 封面**、signed token §14/SR-*、sbx 断网 CSP、即时撤权 REVOKE-2)
  - `[x]` M5 public(publish/unpublish/visibility_version、`/p/{slug}`、撤销/删除 404)
  - `[x]` M6 doctor(config/routes 17 格/storage+审计链)
  - `[x]` §21 审计(audit_events + hash chain + jsonl)· `[x]` sync/import(IMPORT-*)· `[x]` cloudflared 隧道(install-deps/serve --mode tunnel/down)
  - `[x]` 发信四 transport 全部真实实现(console/resend/smtp[lettre]/aliyun_directmail[POP 签名])
  - `[x]` 前端真实后端客户端 `web/src/api/client.ts`(fetch+credentials+CSRF)
  - **验证**:后端 `cargo test` **23 绿** + `doctor routes` 17 格 + 双 origin 运行时冒烟(含 **docx→PDF 真实转换** / multipart / import)通过;前端 tsc 0 + **34 vitest 绿**(29 mock + 5 client)。
- **三项外部执行也已真实跑通验证**:①邮件真发(smtp+TLS 发进本地捕获,MAIL FROM/RCPT TO 已获);②cloudflared 隧道回环(公网 `*.trycloudflare.com` → 真实 CF 边缘 → 后端,/api/tree 401、登录 401);③前端客户端契约↔后端真实 fetch 全流程(含 sbx+CSP、CSRF 403)。仅「发往外部真实邮箱 / 生产命名隧道自有域名 / 浏览器像素渲染」需真实凭据或 GUI,属外部依赖而非缺代码。

---

## 里程碑 M0 · 设计冻结(无 M0 不编码,§22)

| T-ID | 任务 | 来源 | 验收 | 依赖 | 规模 |
|---|---|---|---|---|---|
| T-M0-01 | 冻结 SQLite DDL:`foreign_keys=ON` / CHECK / UNIQUE / INDEX / `revision` 列 | §6, §25 SCHEMA | DDL 文件查阅通过,可建库 | — | S |
| T-M0-02 | 把 §9 路由矩阵转为「可执行期望表」(每格 principal×route→status) | §9, §20 | 表覆盖 14 路由 × 5 主体 + expired/revoked | — | S |
| T-M0-03 | 冻结 signed URL payload + SR-1..7 校验语义 | §14, §25 TOKEN | 校验清单逐条可测 | — | S |
| T-M0-04 | 冻结 preview / download / sbx 三接口契约边界 | §10 | 三接口输入/输出/头部定稿 | — | S |
| T-M0-05 | 冻结 public 语义与 visibility_version 状态机 | §11, §25 DELETE | 状态迁移图定稿 | — | S |
| T-M0-06 | 冻结 doctor 六类验收项与断言集 | §20 | 每类列出「发什么请求、断言什么」 | T-M0-02 | S |
| T-M0-07 | §24 最终阻断项逐项 sign-off + 补 §25 缺列裁定 | §24, 待裁定项 | 13 项全绿;待裁定项闭环 | 待裁定项 | S |

---

## 里程碑 M1 · 本地内核(shelf init / serve --mode lan)

| T-ID | 任务 | 来源 | 验收 | 依赖 | 规模 |
|---|---|---|---|---|---|
| T-M1-00 | Rust workspace 脚手架:gateway/content_store/catalog_store/control_store/ingest/app_server/sandbox_server crate 划分 | §4 | `cargo build` 通过,模块骨架就位 | — | M |
| T-M1-01 | `shelf init`:建 `.shelf/{state.sqlite,audit.jsonl,blobs,previews,tmp}` + 应用 DDL | §6, §17, T-M0-01 | 空库结构 + PRAGMA 生效 | T-M1-00 | S |
| T-M1-02 | ContentStore:`blobs/<sha256>`、`previews/<sha256>` 读写 + sha256 去重 | §4, §12 | 相同内容单副本;sha 可校验 | T-M1-01 | M |
| T-M1-03 | CatalogStore 数据访问层:folders/nodes/versions | §6 | CRUD + revision 列写入 | T-M1-01 | M |
| T-M1-04 | ControlStore 数据访问层:principals/invites/audit_events | §6 | CRUD;UNIQUE(provider,subject) 生效 | T-M1-01 | M |
| T-M1-05 | 双 origin serve:app(端口 A)+ sbx(A+1)物理分离 | §4, §19 | 两端口起服务,origin 隔离 | T-M1-00 | M |
| T-M1-06 | `shelf serve --mode lan`;LAN-bind 默认 127.0.0.1 | §19, LAN-bind | 默认仅本机;0.0.0.0 需显式且 doctor 提醒 | T-M1-05 | S |
| T-M1-07 | `shelf.toml` 解析 + 密钥从环境变量读(绝不入 toml) | §18 | 缺 env 报错;toml 无密钥 | T-M1-00 | M |
| T-M1-08 | 通用中间件:request_id / 统一错误模型 / response-headers | §21, §10 | 每请求带 request_id;头部集中设置 | T-M1-05 | M |
| T-M1-09 | GET /api/tree 投影(可重建,不承载真相);匿名 401 | §5, §9, TREE-1 | 匿名 401;reviewer/admin 200 | T-M1-03 | M |
| T-M1-10 | GET /api/nodes/{id} | §9, §16 | 匿名 401;登录 200 | T-M1-03 | S |

---

## 里程碑 M2 · 权限与邀请(邮箱+密码+magic-link,lan/tunnel 通用)

| T-ID | 任务 | 来源 | 验收 | 依赖 | 规模 |
|---|---|---|---|---|---|
| T-M2-01 | invite 机制:创建(仅存 token_hash)/expires/revoke/consume | §8.1, MAGIC-1/2 | 一次性;consumed 不可复用 | T-M1-04 | M |
| T-M2-02 | session JWT:载 principal_id + auth_version;签名/exp/issuer | §8.2 | 篡改/过期/错 issuer → 401 | T-M1-07 | M |
| T-M2-03 | 每请求认证 6 步流程(active + auth_version 匹配) | §8.2 | auth_version 不匹配 → 401 | T-M2-02 | M |
| T-M2-04 | auth_version 即时撤权:remove reviewer/admin/revoke all | §8.2, REVOKE-1 | bump 后旧 JWT 立即失效 | T-M2-03 | M |
| T-M2-05 | email provider 全流:register(邮箱+invite→发 magic 邮件)→ set-password(两次密码+argon2id)→ login(邮箱+密码) | §8.1, §16, MAGIC-*, PWD-*, EMAIL-* | 注册闭环;回访邮箱+密码;magic 一次性≤15m | T-M2-01 | L |
| T-M2-05b | `MailTransport` trait:`console`(dev 回显)先落地稳定接口;`resend`/`aliyun_directmail`/`smtp` 真实实现在 M7 | §18, EMAIL-1/3/8, AUTH-2 | console 打印链接;trait 四实现同接口可换 | T-M2-05 | S |
| T-M2-06 | `shelf bootstrap-admin --email`:principals 空时创首个 admin,输出一次性 magic 链接 | §17, BOOT-1..4 | 非空即拒;链接只显一次;写 audit | T-M2-05 | S |
| T-M2-07 | mutation 安全:Origin 完全匹配 + CSRF token + Content-Type | §15 M-3/4/5 | 缺 CSRF/错 Origin → 拒 | T-M2-03 | M |
| T-M2-08 | 高危动作 confirm 字段校验 | §15 M-6 | 无 confirm → 拒 | T-M2-07 | S |
| T-M2-09 | role 授权:mutation 查 role==admin | §8.3, §15 M-2 | reviewer 对写路由 403 | T-M2-03 | S |
| T-M2-10 | cookie 属性矩阵:COOKIE-1..4(含 0.0.0.0 禁登录态) | COOKIE-1..4 | lan+0.0.0.0 非 open → 拒发 cookie | T-M2-02, T-M1-06 | S |
| T-M2-11 | GET /api/me(仅前端控件用,不作授权依据) | §8.3, §9 | 匿名 401;返回 role | T-M2-03 | S |
| T-M2-12 | 并发一致性:expected_revision → 不匹配 409 | CONC-1/2 | 陈旧 revision mutation → 409 | T-M1-03 | M |

---

## 里程碑 M3 · 文件管理(upload / replace / rename / delete / download / audit)

| T-ID | 任务 | 来源 | 验收 | 依赖 | 规模 |
|---|---|---|---|---|---|
| T-M3-01 | ingest:magic-bytes 定 normalized_type(不认扩展名) | §13.2, SAN | 伪装扩展名按真实类型路由 | T-M1-02 | M |
| T-M3-02 | POST /api/nodes 上传(multipart)+ 资源上限 | §16, IMPORT-7 | 超限拒收;写 blob+version | T-M3-01, T-M2-07 | M |
| T-M3-03 | POST /api/nodes/{id}/versions 替换内容(单事务) | §16, CONC-3 | 新版本原子写;current_version 更新 | T-M3-02 | M |
| T-M3-04 | PATCH /api/nodes/{id} 改名/移动(node_id 不变) | §16, FS-1 | rename/move 后 id 稳定 | T-M3-02 | S |
| T-M3-05 | DELETE /api/nodes/{id} 软删 + 删除联动 | §16, DELETE-1..5 | 删 public node 自动 unpublish;bump vv;/p 404 | T-M5-02 | M |
| T-M3-06 | GET /api/nodes/{id}/download:attachment + nosniff | §10, DOWNLOAD-1/2/4 | reviewer 默认 403;admin 200;per-node 覆盖 | T-M3-02 | M |
| T-M3-07 | folders API:POST / PATCH / DELETE?cascade | §16 | cascade 删为高危 confirm | T-M1-03, T-M2-08 | M |
| T-M3-08 | `shelf sync` / `shelf import <path>` 入 catalog | §17, FS-5, IMPORT-1..7 | 越界/symlink/隐藏目录/超长名被拒 | T-M3-01 | L |
| T-M3-09 | 审计写入所有动作 + JSONL/SQLite 双写 + hash chain | §21, AUDIT-1..6 | 先 JSONL fsync 再 SQLite commit;hash 链可验 | T-M1-04 | L |

---

## 里程碑 M4 · 安全预览(preview shell / sbx / signed token / CSP)

| T-ID | 任务 | 来源 | 验收 | 依赖 | 规模 |
|---|---|---|---|---|---|
| T-M4-01 | preview 生成管线 + preview_status 状态机 + 转换超时/尺寸上限 | §7, §13.2 | 状态流转正确;失败置 failed 不 inline | T-M3-01 | L |
| T-M4-02 | GET /api/nodes/{id}/preview 预览壳(iframe→sbx,无原始字节) | §10 | 响应体不含原始字节 | T-M4-01, T-M4-03 | M |
| T-M4-03 | signed token 签发 + SR-1..7 校验(TTL≤60s) | §14, TOKEN-1..4 | 过期/换版本/撤权 token 失效 | T-M2-04 | L |
| T-M4-04 | GET /sbx/preview/{token}:sbx origin 返回 artifact + 断网 CSP | §10, §13.1 | 仅 sbx 返回;基线 CSP 生效 | T-M4-03, T-M1-05 | M |
| T-M4-05 | CSP 矩阵实现(基线 + PDF 例外 + sandbox 属性) | §13.1, PDF-CSP, SBX-1/2 | 无 allow-same-origin;pdf=allow-scripts | T-M4-04 | M |
| T-M4-06 | 文本类预览:txt/log/code(textContent)/ json/yaml/csv(转义) | §13.1 | 脚本注入不执行 | T-M4-04 | M |
| T-M4-07 | md 预览:Sanitizer trait + ammonia 净化;中和危险链接 | §13.2, SAN-1/2/3 | `javascript:`/`data:` 链接被中和 | T-M4-04 | M |
| T-M4-08 | 图片预览 png/jpg/webp(`<img>`);svg 处理【待裁定 D1】 | §13.1, SBX, SAN-2 | 见待裁定 D1 | T-M4-04 | M |
| T-M4-09 | PDF.js 预览 + PDF 字节接口验同一 token、只吐绑定 preview_sha | §13.1, PDF-1..4 | 外链被 CSP 拒;字节接口验 token | T-M4-05 | L |
| T-M4-10 | REVOKE-2:sbx 每次校验 private token 查 ControlStore auth_version | §14 SR-6, REVOKE-2 | 撤权用户已签发 token 即时失效 | T-M4-03, T-M2-04 | M |
| T-M4-11 | 预览失败态 UI 引导 download,绝不 inline 回退 | §7 铁律 | failed/unsafe 不返回原件 | T-M4-02 | S |

---

## 里程碑 M5 · public direct link(publish / unpublish / 公开壳)

| T-ID | 任务 | 来源 | 验收 | 依赖 | 规模 |
|---|---|---|---|---|---|
| T-M5-01 | POST /api/nodes/{id}/publish(pinned/latest)+ confirm | §11, §15 | pinned 绑 version;记发布审计 | T-M2-08, T-M3-02 | M |
| T-M5-02 | POST /api/nodes/{id}/unpublish + bump visibility_version | §11, §14 | 旧 signed token 因 vv 失效 | T-M5-01 | S |
| T-M5-03 | public_slug 生成 / 失效(UNIQUE) | §6, §11 | slug 唯一;unpublish 后失效 | T-M5-01 | S |
| T-M5-04 | GET /p/{slug} 公开预览壳(仍走预览网关) | §10, §11 | 非 public → 404;公开走网关 | T-M5-06 | M |
| T-M5-05 | GET /p/{slug}/download(默认 403,须显式开 + 写 audit) | §9, DOWNLOAD-3/5 | 默认 403;开启事件入 audit | T-M3-06 | S |
| T-M5-06 | public signed token(带 slug+mode,校验仍指向 node/version) | §14 SR-7, TOKEN-2/3 | slug 改指向后旧 token 失效 | T-M4-03 | M |
| T-M5-07 | 公开元数据展示:模式/版本 v_xxx/SHA/发布人/时间 | §11 | 五项齐全 | T-M5-01 | S |
| T-M5-08 | 缓存头:public 短 max-age / private no-store | §11 | 头部按可见性区分 | T-M1-08 | S |

---

## 里程碑 M6 · doctor 可执行验收(发真实请求)

| T-ID | 任务 | 来源 | 验收 | 依赖 | 规模 |
|---|---|---|---|---|---|
| T-M6-01 | `doctor config`:toml 完整 + 密钥就位 + AUTH-1..4 / EMAIL-* 合法性 | §20, AUTH-1..4, EMAIL-4 | provider=wechat 报错;email+DirectMail 校验 region/from_address + 两 env 凭据;tunnel+console 报错 | T-M1-07 | S |
| T-M6-02 | `doctor routes`:§9 矩阵逐格 + expired/revoked | §20, §9 | 每格实际 status == 期望 | T-M0-02, M4/M5 | M |
| T-M6-03 | `doctor storage`:sha/catalog 一致 + AUDIT-5 jsonl↔sqlite | §20, AUDIT-5 | 不一致即失败 | T-M3-09 | M |
| T-M6-04 | `doctor security`:源侧鉴权/裸源兜底/CSP/no-store/密钥不入仓 | §20 | 逐路由验证,非打印配置 | M2, M4 | M |
| T-M6-05 | `doctor preview`:状态流转/失败不 inline/CSP 矩阵 | §20 | 各类型 CSP 断言通过 | T-M4-05 | M |
| T-M6-06 | `doctor public`:pinned 语义/unpublish 后旧 token 失效/清单 | §20 | 撤销后 token 失效可证 | T-M5-06 | S |

---

## 里程碑 M7 · tunnel + 真实邮件投递(阿里云 DirectMail)

> 鉴权本身在 M2 已闭环(email provider);M7 只加隧道与真实发信,**不再有微信**。

| T-ID | 任务 | 来源 | 验收 | 依赖 | 规模 |
|---|---|---|---|---|---|
| T-M7-01 | `shelf serve --mode tunnel`:loopback + app/sbx 双 host | §19 | 两 host 经隧道可达 | T-M1-06 | M |
| T-M7-02 | cloudflared 命名隧道(API token)+ CNAME + WARP private | §19 | private 走 WARP 无公网 DNS | T-M7-01 | L |
| T-M7-03 | `shelf install-deps`:受管下载 cloudflared | §17 | 校验后落地二进制 | — | S |
| T-M7-04 | `shelf down [--purge]`:反向清隧道/DNS/容器,数据默认留 | §17, §19 | 清理干净;--purge 才删数据 | T-M7-02 | M |
| T-M7-05 | 真实发信 transport:**`resend`(推荐默认,REST API + Bearer,from 需已验证域名)** + delivery/bounce webhook 验签写 audit(EMAIL-9);`aliyun_directmail`(SingleSendMail 签名)/ `smtp`(TLS)作可选 | §18, EMAIL-1/3/6/9 | magic 邮件真实送达;失败/退信写 audit | T-M2-05b | L |
| T-M7-06 | `shelf mail-test <addr>`:用当前配置发测试邮件校验凭据/发信地址 | §17, EMAIL-4 | 成功送达或明确报错 | T-M7-05 | S |
| T-M7-07 | COOKIE-1:tunnel/HTTPS 强制 Secure;HttpOnly;SameSite=Lax | COOKIE-1 | 非 Secure 不签发 | T-M2-10 | S |
| T-M7-08 | `doctor` tunnel 扩展:隧道连通 + [mail] DirectMail 配置(AUTH-4:tunnel 禁 console) | §20, AUTH-4 | tunnel 场景可验收 | T-M6-01 | S |

---

## 横切 / 前端(贯穿 M1–M5,SDD 隐含但必须建)

| T-ID | 任务 | 来源 | 验收 | 依赖 | 规模 |
|---|---|---|---|---|---|
| T-FE-01 | 查阅页 SPA 骨架(app origin):tree/list/breadcrumb 投影渲染 | §5, §7 | 登录后可浏览目录 | T-M1-09 | L |
| T-FE-02 | 预览壳前端:iframe 装载 sbx token,状态机各态 UI(§7 表) | §7 | 6 态行为符合表 | T-M4-02 | M |
| T-FE-03 | admin 管理面:上传/替换/改名移动/删除/发布 控件(靠 /api/me 显隐) | §8.3 | 控件仅显隐,不作授权 | T-M3-*, T-M5-* | L |
| T-FE-04 | 公开元数据展示组件 + 公开页(/p/{slug} 壳) | §11 | 五项元数据齐全 | T-M5-07 | M |
| T-FE-05 | 前端 CSRF/Origin 接线 + 短 TTL session 处理 | §15 | 写请求带 CSRF | T-M2-07 | S |

---

## 待裁定项(SDD 内部矛盾 / 缺列,阻塞相关任务;进实现前逐条裁定)

| ID | 冲突/缺口 | 位置 | 影响任务 |
|---|---|---|---|
| D1 | **svg 是否 v1 in-scope**:§3 预览类型列举 txt/md/json/yaml/csv/pdf/png/jpg/webp **不含 svg**,但 §13.1 CSP 矩阵、SAN-2、SBX 均给 svg 明确处理 | §3 vs §13.1/SAN-2 | T-M4-08 |
| D2 | **`allow_download` 列缺失**:§9 与 DOWNLOAD-4 要求「每个 node 可单独 allow_download 覆盖默认」,但 §6 `nodes` 表 / SCHEMA 无该列 | §6 vs DOWNLOAD-4 | T-M3-06, T-M5-05 |
| D3 | **`project_auth_version` 无存储位置**:§8.2「revoke all: project_auth_version += 1」,但 §6 无项目级字段,principals 只有个人 auth_version | §8.2 vs §6 | T-M2-04 |
| D4 | **revoke-all 对已签发 preview token 的失效路径**:signed payload 只带 `viewer_auth_version`(个人级),SR-6 只查个人 auth_version;project_auth_version bump 后,除 TTL≤60s 外似无即时失效通道 | §14 SR-6 vs §8.2 | T-M4-10 |
| D5 | 版本号标注不一致:首行「SDD v1.1」,文件名与正文均 v1.2(仅文档卫生) | 第 1 行 vs 全文 | 无(修订) |
