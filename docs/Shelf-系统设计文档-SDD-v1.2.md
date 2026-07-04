# Shelf · 落地版系统设计文档(SDD v1.3)

> 单项目安全文件查阅门户 · **lan / tunnel 优先** · Rust 本地内核 · 可审计 · 可验证
> 版本:v1.3(鉴权模型冻结版,取代 v1.2)
>
> **⚠️ v1.3 相对 v1.2(权威变更 · 优先于正文任何旧表述)**:**彻底移除个人微信 / 企业微信 / cf_access 登录**(微信「网站应用」需 ICP 备案 + 已备案回调域,裸 IP 无域名场景根本做不了)。v1 主鉴权改为 **邮箱 + 密码 + 邀请绑定 + magic-link 邮件验证**:
> 1. admin 生成一次性邀请链接 → 受邀人打开;已有有效 session 则**自动登录**。
> 2. 未登录 → 输入**邮箱** → 服务端校验邀请有效后,基于「邀请 + 邮箱」签发一次性 **magic 认证 token**(短 TTL),经邮件发出(transport 四选一,**推荐默认 `resend`**=REST API 集成最简、免费 3000 封/月;国内收件人更稳用 `aliyun_directmail`;零依赖免费用通用 `smtp`=163/QQ/Gmail 授权码;lan/dev 用 `console` 回显链接)。
> 3. 邮件内 magic 链接 → **设置密码页(两次输入)** → 创建 principal(provider=`email`, subject=邮箱)、存 argon2id 密码哈希、消费邀请、签发 session。
> 4. **回访**:邮箱 + 密码登录。忘记密码:admin 重发邀请走同一 magic 流。
>
> **凡正文、§8、§9、§16、§17、§18、§22、§23、§25 中出现的 `wechat`/个人微信/企业微信/cf_access 表述,一律以本节 + 新鉴权规格(§8、§25.1 AUTH / §25.3 MAGIC / §25.18 PWD / §25.19 EMAIL)为准。** `magic_link` 不再是「lan fallback」,而是**邮箱验证的统一投递机制**,lan/tunnel 通用。
>
> **v1.2 相对 v1.1**:新增 **§25 实现约束冻结(M0)**——汇总 AUTH / COOKIE / MAGIC / BOOT / TREE / DOWNLOAD / PDF / TOKEN / REVOKE / AUDIT / DELETE / CONCURRENCY / IMPORT / SAN / SANDBOX / SCHEMA / PWD / EMAIL 全部标号规则。**正文与 §25 冲突时,以 §25 为准。**

**升级后的口号:**
> 不信内容,不信网络,不信路径。
> 内容、目录、权限各有唯一真相源。
> 预览只进沙箱,下载只走附件。
> 所有权限靠路由矩阵证明,所有安全靠 doctor 验收。

---

## 0. 如何使用本文档 · v1.1 相对 v1.0 的变化

本文是可直接实现的落地规格。实现者(人或 AI)应:先读 §1–§2 建立心智模型 → 按 §22 里程碑逐步落地 → 每步用 §20 doctor 可执行验收确认不破坏安全地基。**没有 M0(§22)冻结的数据模型 + 路由矩阵 + 预览/下载边界,不进入编码。**

v1.1 相对 v1.0 的结构性变化(源于工程评估):
1. **范围冻结**:v1 只保证 lan / tunnel 生产可用;pages / R2 / Office·视频转换 / 公开索引页 → 降级为 v1.2+ 适配项(§3、§23)。(v1.3 起微信/企业微信/cf_access 已彻底移除,不再是"暂缓项"。)
2. **三类真相源**取代"manifest 即投影"的旧表述(§5)。
3. **稳定 node_id 为唯一身份**,路径不再是身份;引入 **SQLite** 作 Catalog/Control 状态库(§6、§12)。
4. **API 重新分层**:preview / download / sbx 语义彻底拆开(§10、§16)。
5. **signed URL 绑版本**、**public 默认 pinned**、**auth_version 即时撤权**、**CSRF+Origin**、**preview_status 状态机**、**doctor 可执行验收 + 路由权限矩阵**(§14、§11、§8、§15、§7、§20、§9)。
6. **v1 主鉴权 = 邮箱 + 密码 + invite 绑定 + magic-link 邮件验证**(lan/tunnel 通用,provider=`email`;详见头部 v1.3 变更与 §8)。magic 邮件经 [mail].transport 投递(**推荐默认 `resend`**;国内收件人更稳 `aliyun_directmail`;零依赖免费 `smtp`;lan/dev `console` 回显)。**已彻底移除微信 / 企业微信 / cf_access**。session/auth_version/CSRF/Origin 机制不变(§8、§23)。

保留 v1.0 的正确内核:不信内容、不信网络、源侧逐请求鉴权、裸源绕过防护、沙箱 iframe、断网 CSP、public 仍走预览网关。

---

## 1. 产品边界与非目标

**做什么**:单项目、只读为主的机密交付物查阅门户。查阅人登录后浏览按文件夹组织的文件,内嵌预览常见类型;管理员管理文件夹/文件与公开设置。

**非目标**:多项目聚合、评论协作、在线编辑内容、通用用户体系。

---

## 2. 安全哲学与不可变规则

**四条不变量(实现不得违背):**
1. **不信内容**:所有字节是敌意输入;一切渲染经预览网关(沙箱 + 断网 CSP)。安全靠隔离,不赌净化器。
2. **不信网络**:需鉴权模式**逐请求在源侧验身份**;边缘鉴权(若有)只是额外层。
3. **不信路径**:身份是稳定 `node_id`,路径只是当前展示位置。
4. **一个门,一个网关**:所有写走同一个 admin 门;所有读过同一个预览网关;public 是 node 的属性,由同一个门读取。

**两条安全轴:**
- **轴一 · 人的未授权访问**:靠鉴权;可按模式豁免(lan 敞开)。
- **轴二 · 内容的未授权访问**:靠沙箱隔离;**三种模式一律保留,永不豁免**。

**三条边界铁律:**
- app origin **永不 inline 返回不可信原始内容**。
- 原件下载**永远 attachment**。
- 预览渲染**永远 iframe + sandbox origin**;预览失败**禁止回退到 inline 打开原件**。

---

## 3. v1 范围冻结

**v1 in-scope(生产可用):**
- 部署:**lan / tunnel**。
- 鉴权:**邮箱 + 密码 + invite 绑定 + magic-link 邮件验证**(provider=`email`,lan/tunnel 通用)。magic 邮件 transport 四选一:**推荐默认 `resend`** / 国内收件人 `aliyun_directmail` / 免费 `smtp` / dev `console` 回显。共用 invite + session + auth_version。**无微信。**
- 预览类型:**txt / md / json / yaml / csv / pdf / png / jpg / webp**。
- 存储:**本地 ContentStore(blobs/previews)+ SQLite(Catalog/Control)**。
- public:**direct link,默认 pinned version**。
- doctor:**可执行验收(六类)+ 路由矩阵**。

**v1 暂缓 → v1.2+(设计保留为适配层,不删):**
- **pages 模式**(Cloudflare Runtime 适配)、**R2Store**(future adapter)。
- **额外 provider(OIDC / SSO 等)**:如未来需要,插入同一 invite/session/auth_version 机制(v1 只有 `email`)。
- **Office / 视频转换**(v1 这些类型 `preview_status=download_only`)。
- **公开索引页 / gallery**(v1 仅 direct link)。

> **已移除(不再是暂缓项)**:个人微信 / 企业微信 / cf_access —— 依赖 ICP 备案与已备案回调域,裸 IP/无域名场景不可用,v1.3 起彻底删除。

**冻结原则:不扩功能,先定内核;不追三模式同时完整,先保一种模式安全闭环。**

---

## 4. 系统总架构

Rust 本地内核(CLI + Serve),app origin 与 sandbox origin 物理分离,三类真相源。

```
Rust 二进制(CLI + Serve)
├─ gateway            authn · authz · csrf · route_policy · signed_url · preview_policy · response_headers
├─ content_store      blobs/<sha256>  ·  previews/<sha256>
├─ catalog_store      SQLite: folders / nodes / versions
├─ control_store      SQLite: principals / invites / audit
├─ ingest             magic-bytes · sha256 · preview 生成 · 资源上限
├─ app_server         app origin(端口 A)
└─ sandbox_server     sandbox origin(端口 A+1)
```

lan:`app 0.0.0.0:8080` / `sbx 0.0.0.0:8081`。
tunnel:`app loopback:8080` / `sbx loopback:8081`,两个 host 经 cloudflared 暴露。

---

## 5. 三类真相源(取代"manifest 即投影")

系统承认多份真相,各有唯一归属,不再用"投影"掩盖:

```
内容真相 ContentStore : blob / preview artifact / sha
目录真相 CatalogStore : node / folder / version / visibility / public_slug
控制真相 ControlStore : principal / invite / auth_version / audit
展示投影(可重建)     : tree / list / breadcrumb / public list
```

**规则**:前端 tree / list / manifest 都是**投影,不得承载不可恢复真相**。任何持久状态必须落在三个 Store 之一。

---

## 6. 数据模型(SQLite)

ContentStore 在文件系统;CatalogStore + ControlStore 在 SQLite(`.shelf/state.sqlite`),审计另出 `.shelf/audit.jsonl`。

```sql
folders(
  id text primary key, parent_id text null, name text not null,
  sort_order integer not null,
  created_at text not null, updated_at text not null, deleted_at text null);

nodes(
  id text primary key, folder_id text not null, name text not null,
  current_version_id text null,
  visibility text not null default 'private',      -- private|public
  visibility_version integer not null default 1,   -- 每次 publish/unpublish bump
  public_slug text null unique,
  public_mode text not null default 'none',        -- none|pinned|latest
  status text not null default 'active',           -- active|deleted
  created_at text not null, updated_at text not null, deleted_at text null);

versions(
  id text primary key, node_id text not null,
  blob_sha text not null, preview_sha text null,
  mime text not null, normalized_type text not null,  -- magic-byte 校验后
  size_bytes integer not null,
  preview_status text not null,                    -- 见 §7
  created_by text null, created_at text not null);

principals(
  id text primary key, provider text not null,      -- v1 恒为 'email'
  subject text not null,                             -- = email(小写归一)
  email text not null,                               -- 展示/登录用
  password_hash text null,                           -- argon2id;设密码前为 null
  password_set_at text null,
  display_name text null, role text not null,        -- reviewer|admin
  auth_version integer not null default 1,
  status text not null default 'active',             -- active|revoked
  created_at text not null);

invites(
  id text primary key, token_hash text not null unique, role text not null,
  email text null,                                   -- 可选:限定邀请只给某邮箱
  expires_at text not null, consumed_at text null, consumed_by text null,
  revoked_at text null, created_by text not null, created_at text not null);

-- magic-link 邮件验证挑战(设密码/找回),一次性、短 TTL,只存 token_hash
auth_challenges(
  id text primary key, invite_id text null, email text not null,
  token_hash text not null unique, purpose text not null,   -- register|reset
  expires_at text not null, consumed_at text null,
  created_at text not null);

audit_events(
  id text primary key, event_type text not null, actor_id text null,
  target_type text null, target_id text null, target_version_id text null,
  result text not null, request_id text null,
  metadata_json text not null, created_at text not null);
```

本地目录结构:
```
project-root/
  shelf.toml
  .shelf/
    state.sqlite        # catalog + control
    audit.jsonl         # append-only 审计
    blobs/<sha256>      # 原件内容
    previews/<sha256>   # 预览产物
    tmp/                # 摄入临时区
  files/                # 可选人类可读镜像(非真相源)
```

---

## 7. 文件生命周期与状态机

**version.preview_status:**
```
pending → converting → ready
                     → failed
                     → unsafe
                     → unsupported
                     → download_only
```

**UI 行为:**

| 状态 | 行为 |
|---|---|
| pending / converting | 显示"预览生成中" |
| ready | 展示预览 iframe |
| failed | 显示失败原因 + 重试(admin);**不回退 inline** |
| unsafe | 禁止预览,仅 admin 可隔离下载 |
| unsupported | 不支持预览(v1 的 Office/视频) |
| download_only | 仅附件下载 |

**node 生命周期:**
```
uploaded → typed → stored → preview_pending → preview_ready → active
active → replaced | deleted | published | unpublished
```

**铁律**:preview 失败或未就绪时,`/preview` 只返回失败态或引导 `/download`,**绝不 inline 原件**。

---

## 8. 鉴权、授权与撤权

### 8.1 v1 主路径:邮箱 + 密码 + invite 绑定 + magic-link 邮件验证(provider=`email`)

invite / session / auth_version 是核心机制。v1 只有一个 provider = **`email`**(邮箱 + 密码,magic-link 邮件验证邮箱归属并绑定邀请),lan / tunnel 通用,**无微信、无 ICP 备案依赖**。

**为何这样设计**:个人微信「网站应用」需企业主体 + ICP 备案 + 已备案回调域,裸 IP / 无域名场景根本做不了(v1.2 曾把它列为主路径,实践证明不可行)。邮箱 magic-link 无需备案、lan/tunnel 一致;密码让回访无需每次收邮件。**邮箱无法预枚举 → 仍用一次性邀请授权,magic-link 钉死邮箱归属。**

**注册 / 首次登录流(邀请 → 邮箱 → magic 邮件 → 设密码):**
```
admin 创建 invite(一次性,只存 token_hash;shelf invite [--admin])
受邀人打开邀请链接 → 落地注册页
  · 若已有有效 session(cookie 通过 §8.2 校验)→ 自动登录,直接进查阅页
  · 否则 → 输入邮箱 → POST /api/auth/register{ invite_token, email }
服务端:校验 invite(token_hash / expires_at / revoked_at / consumed_at)有效
  → 基于「invite + email」签发一次性 magic 认证 token(auth_challenges,TTL≤15min,只存 token_hash)
  → 经 [mail].transport 发信(resend 推荐默认 / aliyun_directmail / smtp / console 回显;§25.19 EMAIL-1)
受邀人点邮件内 magic 链接 → 设置密码页(两次输入)→ POST /api/auth/set-password{ magic_token, password, password2 }
服务端:校验 magic token(未过期/未消费/绑定该 invite+email)+ 两次一致 + 密码强度(§25.18 PWD)
  → 创建/复用 principal(provider=email, subject=email)、存 argon2id 密码哈希
  → 消费 invite + 消费 magic token → 签发 session JWT → 进入查阅页
```
**回访(邮箱 + 密码):** `POST /api/auth/login{ email, password }` → 校验 argon2id → 签发 session。**忘记密码**:v1 简化为 admin 重发邀请,受邀人重走上面 magic 流覆盖密码(同一 principal,不新增身份)。

**链接负责授权,magic 邮件钉死邮箱归属,密码方便回访。** 转发邀请链接:要么已被首个完成注册者消费,要么 admin 从邮箱识别并撤销(auth_version bump)。`shelf invite [--admin]` 带 admin 标记;**首个 admin 走带标记邀请或 `shelf bootstrap-admin`**(§17、BOOT-*)。

**发信 transport 选择(§18、§25.19 EMAIL-1)**:magic 邮件由 `[mail].transport` 决定,与身份流解耦,推荐默认 **`resend`**(REST API,Rust 集成最简、免费额度够、有 delivery/bounce webhook 可写 audit;需一次性验证发信域名)。**唯一权衡**:resend 从海外发信,**收件人清一色国内邮箱(@qq/@163/企业邮)或后端部署在国内(出网受限)时,改用 `aliyun_directmail` 送达更稳**;完全离线/免费场景用通用 `smtp`(个人邮箱授权码);dev 用 `console` 回显。

### 8.2 会话与即时撤权(auth_version)

session JWT 载 `principal_id` + `auth_version`;cookie `HttpOnly; Secure; SameSite=Lax`,短 TTL。

**每请求认证流程:**
```
1 读 session cookie
2 验 JWT 签名 / exp / issuer
3 取 principal_id
4 查 principals(必须 status=active)
5 JWT.auth_version 必须 == principal.auth_version   # 否则 401,即时失效
6 mutation 再查 role==admin
```

**撤权动作(bump 使旧 JWT 立即失效):**
```
remove reviewer : status=revoked; auth_version += 1
remove admin    : role=reviewer 或 status=revoked; auth_version += 1
revoke all      : project_auth_version += 1(令所有会话失效)
```

### 8.3 角色

reviewer(读)/ admin(读 + 上传 + CRUD + 发布 + 治理)。**成为 admin 在控制面**(`shelf admin add` / `invite --admin`);**行使 admin 在 web**。`/api/me` 仅供前端决定显不显示控件,**从不作为授权依据**。

---

## 9. 路由权限矩阵(正文,非附录)

**没有路由矩阵,就没有可验证安全。** doctor 必须对每格发真实请求验证(§20)。

| 路由 | anonymous | reviewer | admin | signed | public |
|---|---|---|---|---|---|
| POST /api/auth/register | 200 邀请有效/400 | 200 | 200 | — | — |
| POST /api/auth/set-password | 200 magic 有效/401 | — | — | — | — |
| POST /api/auth/login | 200 凭据正确/401 | 200 | 200 | — | — |
| POST /api/auth/logout | 204 | 204 | 204 | — | — |
| GET /api/me | 401 | 200 | 200 | — | — |
| GET /api/tree | 401(v1 无 gallery,见 TREE-1) | 200 | 200 | — | — |
| GET /api/nodes/{id} | 401 | 200 | 200 | — | — |
| POST /api/nodes | 401 | 403 | 200 | — | — |
| PATCH /api/nodes/{id} | 401 | 403 | 200 | — | — |
| DELETE /api/nodes/{id} | 401 | 403 | 200 | — | — |
| GET /api/nodes/{id}/preview | 401 | 200 | 200 | — | — |
| GET /api/nodes/{id}/download | 401 | 403*(DOWNLOAD-1,可 per-node 开)| 200(DOWNLOAD-2)| — | — |
| POST /api/nodes/{id}/versions | 401 | 403 | 200 | — | — |
| POST /api/nodes/{id}/publish | 401 | 403 | 200 | — | — |
| POST /api/nodes/{id}/unpublish | 401 | 403 | 200 | — | — |
| GET /p/{slug} | 200 if public | 200 | 200 | — | 200 |
| GET /p/{slug}/download | 403*(DOWNLOAD-3,须显式开)| 403* | 403* | — | 403* |
| GET /sbx/preview/{token} | 403 | 403 | 403 | 200 | token-only |

> `403*` = 默认拒绝,可按 node `allow_download` 显式开启(见 §25 DOWNLOAD-*)。download 默认值已冻结,不再是"policy"。

---

## 10. 预览网关与下载边界

三者语义彻底分开,**不共用模糊的 `/file`**:

```
/api/nodes/{id}/preview   → app origin 的预览壳:只含 iframe,指向 sbx。不含原始字节。
/api/nodes/{id}/download  → 原件,永远 Content-Disposition: attachment + nosniff。
/sbx/preview/{token}      → 仅在 sandbox origin 返回 preview artifact,带断网 CSP。
/p/{slug}                 → 公开预览壳(非原始字节)。
/p/{slug}/download        → 公开下载,是否开启由 public policy 决定。
```

**强规则:** app origin 永不 inline 不可信内容;原件永远 attachment;预览渲染永远 iframe + sandbox origin。

---

## 11. public 分享模型

**public_mode:**
```
none    : 不公开
pinned  : public_slug 指向 node_id + version_id(默认)
latest  : public_slug 指向 node 当前版本(admin 显式开启)
```

**为何默认 pinned**:查阅交付物需可追溯——查阅人当时看到的必须可证明。latest 会让"今天看 A、明天被换成 B、链接不变"难以取证。

**publish 记录(审计):** `node_id, version_id, blob_sha, public_slug, public_mode, published_by, published_at, visibility_version`。

**UI 必须展示:** 公开模式(固定/最新)、公开版本 `v_xxx`、文件 SHA、发布人、发布时间。

**状态机(每次变化 bump `visibility_version`):**
```
private → public_pinned | public_latest → private
```
unpublish:删/失效 public_slug + bump visibility_version → 旧 signed token 自动失效(§14)。

**枚举面**:`/api/tree` 匿名只返 public;v1 仅 direct link,不做 gallery。**公开内容仍走预览网关**。缓存:public 短 `max-age`;private `no-store`。

---

## 12. FsStore 安全规则

```
FS-1 node_id 创建后不因 rename/move 改变。
FS-2 public_slug 绑 node_id + version,不绑路径。
FS-3 audit 永远记 node_id + blob_sha。
FS-4 路径只能来自 catalog,不直接信任用户输入(根绝穿越)。
FS-5 外部文件夹变动必须经 shelf sync/import 进入 catalog 才生效。
```
内容按 sha 落 `blobs/`(天然去重);catalog 持有 node→version→blob_sha 映射;`files/` 人类可读镜像可选,非真相源。

---

## 13. preview 转换与 CSP 矩阵

### 13.1 v1 CSP 矩阵

| 类型 | 渲染 | script | connect | iframe sandbox | download |
|---|---|---|---|---|---|
| txt/log/code | sbx iframe(textContent) | none | none | `""` | attachment |
| md | sbx iframe(净化) | none | none | `""` | attachment |
| json/yaml | sbx iframe(转义) | none | none | `""` | attachment |
| csv | sbx iframe(转义表) | none | none | `""` | attachment |
| pdf | sbx iframe(PDF.js) | self | **self**(取字节,PDF-1) | `allow-scripts` | attachment |
| image(png/jpg/webp) | sbx `<img>` | none | none | `""` | attachment |
| svg | **`<img>` 渲染(脚本惰性)** 或 sanitizer | none | none | `""` | attachment |
| office(v1) | download_only | none | none | — | attachment |
| video(v1) | download_only | none | none | — | attachment |

沙箱内容基线 CSP:`default-src 'none'; connect-src 'none'; form-action 'none'; base-uri 'none'; frame-ancestors <app-origin>`。**PDF 例外**:需 `script-src 'self'; worker-src 'self' blob:; connect-src 'self'`(PDF.js 取字节),且该字节接口验同一 signed token、只吐 token 绑定的 preview_sha(详见 §25 PDF-CSP)。图片/字体按需 `img-src 'self' data: blob:` / `font-src 'self' data:`。**iframe 永不加 `allow-same-origin`。**

### 13.2 摄入与防 DOM/XSS

- **magic-bytes 校验真实类型**,不认扩展名,存 `normalized_type`,预览按它路由。
- 会产出 HTML 的(md)→ **Sanitizer trait 净化**(Rust v1 用 ammonia,非 DOMPurify——那是 JS 生态)→ sbx。文本走 textContent。中和 `javascript:`/`vbscript:`/`data:` 链接。
- **SVG 优先用 `<img>` 渲染**(img 里的 SVG 脚本天然惰性,免依赖 Rust SVG 净化器);sanitizer 只是纵深防御,**边界仍是 sandbox + CSP**(§25 SAN-*)。
- 尺寸/维度上限 + 转换超时;失败置 `preview_status`,**绝不 inline 回退**。
- v1 不引入 LibreOffice/ffmpeg;Office/视频置 `download_only`/`unsupported`。v1.2 摄入转换进受控隔离容器(禁网/限资源/超时/关宏)。

---

## 14. signed URL 规格(绑版本)

**payload:**
```json
{ "node_id":"n_x", "version_id":"v_x", "blob_sha":"sha256:..", "preview_sha":"sha256:..",
  "visibility_version":7, "purpose":"preview",
  "viewer":"principal_x", "viewer_auth_version":3,     // private token 必带
  "public_slug":null, "public_mode":null,              // public token 必带 slug+mode
  "exp":..., "nonce":".." }
```

**校验(全过才 200):**
```
SR-1 未过期(TTL <= 60s)
SR-2 purpose==preview
SR-3 node 当前 visibility_version == token 内值
SR-4 version_id 仍属该 node
SR-5 preview_sha 存在且匹配
SR-6 private token 必须绑 viewer,且 sbx 查 ControlStore:viewer.status==active 且 viewer.auth_version==token.viewer_auth_version(即时撤权,方案 B)
SR-7 public token 必须绑 public_slug + public_mode + version,且校验 public_slug 当前仍指向该 node/version;public token 不带 viewer
```
效果:替换内容后旧 token 失效;public 撤销后旧 token 失效;**reviewer 撤权后已签发 token 也即时失效(sbx 查 auth_version)**;泄露被 TTL(≤60s)+ version + auth_version 三限。详见 §25 TOKEN-* / REVOKE-*。

---

## 15. mutation 安全

```
M-1 有效 session
M-2 role==admin
M-3 Origin 与 app_origin 完全匹配
M-4 Content-Type 为 application/json 或 multipart/form-data
M-5 非 multipart mutation 必带 CSRF token
M-6 高危动作必带 confirm 字段
```

**高危动作:** delete node · delete folder cascade · publish · unpublish · create admin invite · replace content · `shelf down --purge`。

示例:
```json
{ "mode":"pinned", "version_id":"v_x", "confirm":"PUBLIC" }
```

---

## 16. API 规格

```
POST   /api/auth/register              # { invite_token, email } → 校验邀请 → 发 magic 邮件(resend/directmail/smtp/console)
POST   /api/auth/set-password          # { magic_token, password, password2 } → 建 principal + 存哈希 + 签发 session
POST   /api/auth/login                 # { email, password } → 校验 argon2id → 签发 session(回访)
POST   /api/auth/logout                # 清 session cookie
GET    /api/me
GET    /api/tree
GET    /api/nodes/{id}
POST   /api/nodes                      # 上传(multipart)
PATCH  /api/nodes/{id}                 # 改名/移动
DELETE /api/nodes/{id}                 # 软删
POST   /api/nodes/{id}/versions        # 替换内容
POST   /api/nodes/{id}/publish
POST   /api/nodes/{id}/unpublish
GET    /api/nodes/{id}/preview         # 预览壳(iframe)
GET    /api/nodes/{id}/download        # attachment
POST   /api/folders
PATCH  /api/folders/{id}
DELETE /api/folders/{id}?cascade=
POST   /api/invites                    # ?admin=
GET    /p/{slug}                       # 公开预览壳
GET    /p/{slug}/download
GET    /sbx/preview/{token}            # sandbox origin,预览产物 + 断网 CSP
```
权限见 §9;所有 mutation 遵 §15。

---

## 17. CLI 规格

| 命令 | 动作 |
|---|---|
| `shelf init` | 初始化 `.shelf/`(SQLite + 目录) |
| `shelf bootstrap-admin --email <addr>` | 仅当 principals 空时创建首个 admin,输出一次性 magic 设密码链接(§25 BOOT-*) |
| `shelf serve --mode lan\|tunnel` | 起 app + sbx serve |
| `shelf sync` / `shelf import <path>` | 外部文件入 catalog(FS-5) |
| `shelf admin add\|ls` · `shelf invite [--admin] [--email <addr>]` | 授权与邀请(可选限定邮箱) |
| `shelf mail-test <addr>` | 用当前 [mail] 配置(resend / aliyun_directmail / smtp)发一封测试邮件(校验凭据/发信地址) |
| `shelf publish\|unpublish <node> [--mode pinned\|latest]` | 公开治理 |
| `shelf down [--purge]` | tunnel:删隧道/DNS/容器;数据默认留 |
| `shelf doctor <config\|routes\|storage\|security\|preview\|public>` | 可执行验收(§20) |
| `shelf install-deps` | 受管下载 cloudflared(tunnel 用) |

---

## 18. 配置与密钥(shelf.toml,v1 精简)

> **发信 transport 四选一(鉴权流完全一致,只是 magic 邮件怎么送出)**:
> - `resend` —— **推荐默认**。REST API(`POST api.resend.com/emails` + Bearer),Rust 集成最简;免费 3000 封/月;delivery/bounce webhook 可写 audit(EMAIL-9)。需一次性验证发信域名(SPF/DKIM)。**海外发信,收件人清一色国内邮箱或后端在国内时需评估送达/出网**(见 §8 说明)。
> - `aliyun_directmail` —— 收件人清一色国内邮箱、或后端在国内时的更稳选择(需自有发信域名,付费)。
> - `smtp` —— 免费/零依赖:一份 SMTP 配置通吃 163 / QQ / Gmail(授权码/应用专用密码)与 Brevo / SMTP2GO 免费额度;**SMTP 出站不涉及 ICP**。
> - `console` —— 仅 lan/dev,magic 链接打印到终端/日志。

```toml
# ── 推荐默认示例:tunnel + Resend(REST API 发信)──
[mail]
transport    = "resend"
from_address = "no-reply@mail.autoforge.example.com"  # 必须是 Resend 已验证域名下的地址
from_alias   = "AutoForge 查阅"
# API Key 走环境变量:RESEND_API_KEY(re_xxx,绝不进 toml/仓库)
# 可选:webhook_signing_secret 从 env RESEND_WEBHOOK_SECRET,校验回调后写 audit(EMAIL-9)
```

```toml
# ── 免费/零依赖示例:通用 SMTP(163/QQ/Gmail 授权码 · Brevo/SMTP2GO 免费额度)──
[mail]
transport    = "smtp"
host         = "smtp.163.com"     # QQ: smtp.qq.com · Gmail: smtp.gmail.com · Brevo: smtp-relay.brevo.com
port         = 465                 # 465=SSL(implicit TLS)· 587=STARTTLS
tls          = "ssl"               # "ssl" | "starttls"
username     = "shelf@163.com"    # 登录账号(通常=发信邮箱)
from_address = "shelf@163.com"    # 个人邮箱通常要求 from == username
from_alias   = "AutoForge 查阅"
# 密码走环境变量:SHELF_SMTP_PASSWORD(163/QQ=授权码,Gmail=应用专用密码,绝不进 toml)
```

```toml
# ── 国内收件人更稳 / 大量示例:tunnel + 阿里云 DirectMail ──
[project]
name = "AutoForge 交付查阅"
slug = "autoforge-shelf"

[deploy]
mode = "tunnel"         # "tunnel" | "lan";两者鉴权一致(邮箱+密码),无差异

[auth]
provider         = "email"         # v1 唯一 provider:邮箱 + 密码 + magic-link 邮件验证
invite_bind      = true
session_duration = "8h"
magic_ttl        = "15m"           # magic 认证 token TTL(§25.19 EMAIL-*)
# 密钥全部从环境变量读,绝不进 toml:
#   SHELF_SIGNING_KEY(会话 JWT)· SHELF_SBX_KEY(signed URL)
#   ALIYUN_DM_ACCESS_KEY_ID · ALIYUN_DM_ACCESS_KEY_SECRET(DirectMail)

[mail]
transport     = "aliyun_directmail"   # 生产:阿里云邮件推送;lan/dev 可设 "console"(回显链接)
region        = "cn-hangzhou"         # DirectMail 地域(如 dm.aliyuncs.com / 对应 region)
from_address  = "no-reply@mail.autoforge.example.com"  # 已在 DirectMail 验证的发信地址
from_alias    = "AutoForge 查阅"
# ALIYUN_DM_ACCESS_KEY_ID / ALIYUN_DM_ACCESS_KEY_SECRET 从环境变量读

[tunnel]
# zone / hostname / sandbox / account_id;CF_API_TOKEN 从环境变量读
private = true

[download]              # 默认值已冻结(§25 DOWNLOAD-*),不再是 "policy"
reviewer_default = false
admin_default    = true
public_default   = false

[preview]
allow_scripts = false   # 仅 pdf 例外(§25 PDF-CSP)
[public]
enabled   = true
cache_ttl = "300s"      # v1 仅 direct link,无 gallery(§25 TREE-*)
```

```toml
# ── 开发/内网示例:lan + console 邮件(无 SMTP 凭据)──
[deploy]
mode = "lan"

[auth]
provider = "email"       # 与生产一致;lan 不改鉴权,只改邮件投递

[mail]
transport = "console"    # 无阿里云凭据时:magic 链接直接打印到终端/日志(§25.19 EMAIL-console)

[lan]
bind = "127.0.0.1"       # 默认仅本机;局域网分享再显式改 "0.0.0.0"(§25 LAN-bind)
port = 8080              # sbx 用 port+1
tls  = false
open = false             # 敞开无鉴权须显式 true(§19)

[dev]
insecure_cookie = true   # 仅 127.0.0.1/localhost + http 时允许非 Secure cookie(§25 COOKIE-3)
```
密钥/密码全部走环境变量,**绝不进 toml/仓库**。配置合法性由 `shelf doctor config` 校验(§25 AUTH-* / EMAIL-*):provider=email 必备 [mail];`resend` 必备 from_address(已验证域名)+ `RESEND_API_KEY`;`aliyun_directmail` 必备 region/from_address + `ALIYUN_DM_ACCESS_KEY_ID/_SECRET`;`smtp` 必备 host/port/tls/username/from_address + `SHELF_SMTP_PASSWORD`;`console` 仅 lan/dev。

---

## 19. 部署模式:lan / tunnel

**lan**:app+sbx 绑本地/内网 IP(双端口=双 origin)。默认仍要求 invite 鉴权;若显式 `[lan].open=true` 则敞开无鉴权(web 只读,轴一豁免,**轴二沙箱照旧**),否则 doctor 拒绝以 open 状态启动。

**tunnel**:app+sbx 绑 loopback,`cloudflared` 建命名隧道(API token 驱动,不走 `tunnel login`),建 CNAME(hostname+sandbox → `<uuid>.cfargotunnel.com`),`private=true` 走 WARP 无公网 DNS。`down` 反向清干净。源侧仍逐路由验会话——**不信 cfargotunnel 裸源**。

**pages 不在 v1**(§23)。

---

## 20. doctor 可执行验收

六类,**发真实请求**验证,而非打印配置:
```
shelf doctor config    # toml 完整、密钥就位
shelf doctor routes     # 按 §9 矩阵逐格发请求:anonymous/reviewer/admin/signed/public/expired/revoked
shelf doctor storage    # blobs/previews 完整性、sha 匹配、catalog 一致
shelf doctor security   # 源侧逐路由鉴权、裸源兜底、CSP、no-store、密钥不在仓库
shelf doctor preview    # preview_status 流转、失败不 inline、CSP 矩阵
shelf doctor public     # pinned 语义、unpublish 后旧 token 失效、当前 public 清单
```
`routes` 至少模拟:anonymous / reviewer / admin / signed preview token / public slug / expired token / revoked user。**doctor 必须证明路由行为,而非只打印配置。**

---

## 21. 审计日志

每个动作写 `audit_events`(+ append-only `audit.jsonl`):上传/替换/删除/改名移动/发布/撤销/下载请求/登录/邀请签发消费/撤权。记 `actor_id, target(node/version), result, request_id, metadata`。public 匿名访问记 IP。

---

## 22. 实现里程碑

```
M0 设计冻结:数据模型 + 路由矩阵 + 预览/下载边界 + public 语义 + doctor 验收项。  ← 无 M0 不编码
M1 本地内核:shelf init / serve --mode lan / SQLite 初始化 / ContentStore / 基本 tree API。
M2 权限与邀请:invite / **邮箱+密码(argon2id)+ magic-link 邮件验证**(register→set-password→login)/ session / auth_version / admin·reviewer / CSRF·Origin。邮件先用 `transport=console` 落地(lan 零外部依赖),接口即 §16 /api/auth/*。
M3 文件管理:upload / replace(version)/ rename·move / soft delete / download attachment / audit。
M4 安全预览:preview shell / sandbox origin / signed token(绑版本)/ CSP / txt·md·json·csv·pdf·image。
M5 public direct link:publish pinned / unpublish / public preview shell / visibility_version / doctor public。
M6 doctor 可执行:routes / storage / security / preview / public / config(含 [mail] 合法性)。
M7 tunnel + 真实邮件投递:loopback serve / cloudflared / app+sbx host / **真实发信 transport 接入(`resend` 推荐默认 · 可选 `aliyun_directmail`/`smtp`)+ `shelf mail-test` + resend webhook→audit** / doctor tunnel。(鉴权本身在 M2 已完成,M7 只加隧道与真实发信。)
```

---

## 23. v1 暂缓项与升级路径

| 项 | v1 处理 | 升级到 |
|---|---|---|
| pages 模式 | 不实现 | v1.2:Workers-first 适配层,against 稳定的 Store/gateway 抽象 |
| R2Store | 不实现 | v1.2:CatalogStore 抽象稳定后接入 |
| 鉴权 provider | **v1 = `email`**(邮箱+密码+magic-link;发信 transport 推荐默认 `resend`,可选 `aliyun_directmail`/`smtp`/`console`;lan/tunnel 通用) | 如需 OIDC/SSO,插入同一 invite/session/auth_version 机制 |
| 个人微信 / 企业微信 / cf_access | **已移除**(依赖 ICP 备案,裸 IP 不可用) | 不再规划 |
| Office / 视频转换 | `download_only` / `unsupported` | v1.2:受控隔离容器(LibreOffice/ffmpeg,禁网/限资源/超时/关宏)摄入转换 |
| 公开索引页 gallery | 仅 direct link | 后续按需 |

**升级不改内核**:三真相源 + node_id 身份 + 路由矩阵 + signed-URL(绑版本)+ 预览/下载边界,是所有适配层共同依赖的稳定地基。

---

## 24. 最终阻断项清单(进入实现前逐项确认)

```
[ ] v1 范围明确排除 pages
[ ] 明确 ContentStore / CatalogStore / ControlStore
[ ] fs 禁止路径作为身份(稳定 node_id)
[ ] SQLite 保存 node/version/principal/invite/audit
[ ] 拆分 preview / download / sbx
[ ] signed URL 绑 version / sha / visibility_version
[ ] public 默认 pinned version
[ ] auth_version 即时撤权
[ ] mutation 有 CSRF + Origin
[ ] preview_status 进入版本状态
[ ] 路由权限矩阵进正文
[ ] doctor 真实发请求验证
[ ] 鉴权 = 邮箱+密码+magic-link,已彻底移除微信(§8、头部 v1.3)
[ ] 邮件 transport 四选一:resend(推荐默认)/ aliyun_directmail(国内)/ smtp / console(dev 兜底);抽象为 MailTransport trait
[ ] §25 全部 P0 实现约束已冻结(AUTH/COOKIE/MAGIC/BOOT/TREE/DOWNLOAD/PDF/TOKEN/REVOKE/AUDIT/PWD/EMAIL)
```

---

## 25. 实现约束冻结(M0 必须冻结,权威优先)

以下标号规则为进入 M1 前的实现级冻结项。**与正文任何示例冲突时,以本节为准。**

### 25.1 鉴权配置合法性(AUTH)
```
AUTH-1 v1 provider 只允许 'email';出现 wechat/qywx/cf_access → doctor config 报错(已移除)。
AUTH-2 provider=email 时按 [mail].transport 校验凭据齐备(EMAIL-4),缺任一 → 报错:
       · resend           → from_address(已验证域名)+ env RESEND_API_KEY
       · aliyun_directmail → region / from_address + env ALIYUN_DM_ACCESS_KEY_ID / ALIYUN_DM_ACCESS_KEY_SECRET
       · smtp             → host / port / tls / username / from_address + env SHELF_SMTP_PASSWORD
AUTH-3 lan 与 tunnel 鉴权一致(邮箱+密码);二者唯一差异是隧道与发信 transport,不影响身份流。
AUTH-4 [mail].transport=console 仅允许 lan/dev(bind=127.0.0.1/localhost 或 [dev].insecure_cookie);
       生产 tunnel 用 console → doctor config 报错(magic 链接不得只回显到日志)。
```

### 25.2 Cookie 与传输(COOKIE)
```
COOKIE-1 tunnel / HTTPS:session cookie 必须 Secure; HttpOnly; SameSite=Lax。
COOKIE-2 lan + tls=true:同上,必须 Secure。
COOKIE-3 lan + tls=false + 仅 127.0.0.1/localhost:允许 [dev].insecure_cookie=true(去 Secure)。
COOKIE-4 lan + tls=false + bind=0.0.0.0:禁止签发登录态 cookie,doctor 拒绝启动,除非 open=true(纯只读敞开)。
```

### 25.3 magic-link 邮件验证语义(MAGIC)
```
MAGIC-1 邀请(invite)一次性:consumed 后不可再用。
MAGIC-2 magic 认证 token(auth_challenges)一次性、短 TTL(默认 15m,见 EMAIL-2);
        只存 token_hash,绑定 { invite_id, email, purpose }。
MAGIC-3 set-password 校验:magic token 未过期/未消费 + email 与签发时一致 + 对应 invite 仍有效 → 才建 principal。
MAGIC-4 session 过期后回访不需邮件:直接邮箱 + 密码登录(/api/auth/login)。
MAGIC-5 忘记密码:admin 重发邀请 → 走同一 register→magic→set-password 覆盖密码(同一 principal,不新增身份)。
MAGIC-6 邮件正文只含 magic 链接与用途说明,绝不含密码 / token 明文以外的凭据。
```

### 25.4 首个管理员引导(BOOT)
```
BOOT-1 仅当 principals 表为空时允许 bootstrap-admin。
BOOT-2 bootstrap 事件必须写 audit。
BOOT-3 bootstrap token 只显示一次。
BOOT-4 bootstrap 完成后该能力自动关闭(principals 非空即拒)。
```

### 25.5 匿名树与直链(TREE)
```
TREE-1 v1 默认 anonymous GET /api/tree = 401(无 gallery,禁止枚举 public 树)。
TREE-2 仅 public.index=true(v1.2 gallery)时,anonymous 才返回 public-only 树。
TREE-3 v1 direct link 下匿名只能访问 /p/{slug},不能枚举。
```

### 25.6 下载策略(DOWNLOAD,冻结默认值)
```
DOWNLOAD-1 reviewer 默认允许下载 = false([download].reviewer_default)。
DOWNLOAD-2 admin 默认允许下载 = true。
DOWNLOAD-3 public 默认允许下载 = false,须显式开启并写 audit。
DOWNLOAD-4 每个 node 可单独 allow_download 覆盖默认。
DOWNLOAD-5 任何 public download 开启事件写 audit。
```
> 产品旋钮:若偏"分享"用途,可将 reviewer_default 设 true,但须显式,不留 "policy"。

### 25.7 PDF 预览专用 CSP(PDF)
```
PDF-CSP:
  default-src 'none'; script-src 'self'; worker-src 'self' blob:;
  style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:;
  connect-src 'self'; form-action 'none'; base-uri 'none'; frame-ancestors <app-origin>;
PDF-1 connect-src 只能是 sandbox self。
PDF-2 sandbox self 只提供当前 token 绑定的 preview_sha。
PDF-3 PDF 数据接口必须验证同一 signed token。
PDF-4 禁止任何外链加载。
(更严选项:把 PDF 字节以 blob/typed-array 直接喂给 PDF.js,可保持 connect-src 'none'。)
```

### 25.8 signed token 绑定(TOKEN)
```
TOKEN-1 private token 必带 viewer + viewer_auth_version,不带 public_slug。
TOKEN-2 public token 必带 public_slug + public_mode,可不带 viewer。
TOKEN-3 public token 校验 public_slug 当前仍指向该 node/version。
TOKEN-4 TTL <= 60s。
```

### 25.9 即时撤权(REVOKE,采用方案 B)
```
REVOKE-1 撤权后不能再签发新 preview token。
REVOKE-2 sbx 每次校验 private token 时查 ControlStore:viewer.status==active 且 auth_version 匹配 → 已签发 token 即时失效。
REVOKE-3 TTL<=60s 作为纵深防御。
(代价:sbx 私有预览路径每次多一次 ControlStore 查询,已接受。)
```

### 25.10 审计一致性(AUDIT)
```
AUDIT-1 SQLite audit_events = 查询索引。
AUDIT-2 audit.jsonl = append-only 证据日志。
AUDIT-3 写序:先 JSONL fsync,再 SQLite commit。
AUDIT-4 SQLite 记 audit_jsonl_offset + audit_hash。
AUDIT-5 doctor storage 校验二者一致。
AUDIT-6 hash chain:audit_hash = sha256(prev_hash + canonical_event_json),使 jsonl 防静默改写。
```

### 25.11 删除联动(DELETE)
```
DELETE-1 删除 public node 必须自动 unpublish。
DELETE-2 删除必须 bump visibility_version。
DELETE-3 删除后 /p/{slug} 返回 404。
DELETE-4 旧 signed token 因 visibility_version 不匹配而失效。
DELETE-5 audit 同记 node.deleted + visibility.unpublished。
```

### 25.12 并发一致性(CONCURRENCY)
```
CONC-1 nodes/folders 增列 revision(或 updated_seq)。
CONC-2 所有 mutation 带 expected_revision;不匹配 → 409 Conflict。
CONC-3 versions 创建 / publish / delete 在单个 SQLite transaction 内完成。
```

### 25.13 导入/同步安全(IMPORT)
```
IMPORT-1 canonicalize 后必须仍在 import root 内。
IMPORT-2 默认不跟随 symlink。
IMPORT-3 拒绝 hardlink 或明确 inode 去重策略。
IMPORT-4 忽略 .git / .env / .shelf / 隐藏目录。
IMPORT-5 清洗文件名控制字符;Unicode 归一化。
IMPORT-6 拒绝超长路径。
IMPORT-7 单文件大小 / 总大小 / 文件数量上限。
```

### 25.14 净化实现(SAN)
```
SAN-1 SDD 不绑定具体 sanitizer,定义 Sanitizer trait。
SAN-2 Rust v1 默认 HTML/md 用 ammonia;SVG 优先 <img> 渲染(脚本惰性),不依赖 SVG 净化器。
SAN-3 sanitizer 不是安全边界,边界永远是 sandbox + CSP。
```

### 25.15 沙箱属性与绑定(SANDBOX)
```
SBX-1 iframe sandbox:文本/md/json/csv/image = sandbox="";pdf = sandbox="allow-scripts"。
SBX-2 永不加 allow-same-origin。
SBX-3 office/video v1 不预览(download_only/unsupported)。
```

### 25.16 SQLite 约束与索引(SCHEMA)
```sql
PRAGMA foreign_keys = ON;
UNIQUE(principals.provider, principals.subject);
UNIQUE(principals.email);                         -- 邮箱唯一(subject=email,provider 恒 'email')
CHECK(nodes.visibility IN ('private','public'));
CHECK(nodes.public_mode IN ('none','pinned','latest'));
CHECK(nodes.status IN ('active','deleted'));
CHECK(principals.provider IN ('email'));          -- v1 仅 email
CHECK(principals.role IN ('reviewer','admin'));
CHECK(principals.status IN ('active','revoked'));
CHECK(versions.preview_status IN
  ('pending','converting','ready','failed','unsafe','unsupported','download_only'));
CHECK(auth_challenges.purpose IN ('register','reset'));
UNIQUE(auth_challenges.token_hash);
INDEX nodes(folder_id); INDEX versions(node_id);
INDEX audit_events(created_at); INDEX audit_events(target_id);
INDEX auth_challenges(email); INDEX auth_challenges(expires_at);
-- nodes/folders 增列 revision integer NOT NULL DEFAULT 1;
```

### 25.17 安全默认(LAN-bind)
```
LAN-bind:lan 默认 bind=127.0.0.1;要局域网分享须显式改 0.0.0.0,doctor 提醒"当前会暴露到局域网"。
```

### 25.18 密码规则(PWD)
```
PWD-1 哈希算法 = argon2id(随机 salt,合理 memory/time cost);绝不存明文,绝不 md5/sha 裸哈希。
PWD-2 set-password 必须两次输入一致(password == password2),否则 400。
PWD-3 最小长度 ≥ 10 字符;拒绝纯数字 / 全同字符 / 与邮箱本地部分相同等弱口令。
PWD-4 登录校验 argon2id::verify;失败按 IP+邮箱节流(指数退避),防暴力破解;失败不区分"邮箱不存在/密码错"文案。
PWD-5 密码字段永不进日志 / audit / 前端响应体;set-password / login 请求体不缓存。
PWD-6 改密(重走 magic)后 bump 该 principal.auth_version → 旧 session 立即失效(§8.2)。
```

### 25.19 邮件投递与 magic token(EMAIL)
```
EMAIL-1 provider=email 时,magic 认证链接经 [mail].transport 投递,四选一(鉴权流不变):
        resend(推荐默认:REST API,Rust 集成最简)| aliyun_directmail(国内收件人更稳/大量)
        | smtp(免费/零依赖:163/QQ/Gmail 授权码 · Brevo/SMTP2GO,SMTP 出站不涉 ICP)
        | console(仅 lan/dev,链接打印到终端/日志)。
        邮件发送经 MailTransport trait 抽象,四者实现同一接口,可整体替换。
EMAIL-2 magic token TTL 默认 15m([auth].magic_ttl),一次性;超时/已消费 → set-password 返回 401。
EMAIL-3 发信凭据只从环境变量读,绝不进 toml/仓库/日志:resend=RESEND_API_KEY;
        aliyun_directmail=ALIYUN_DM_ACCESS_KEY_ID / _SECRET;smtp=SHELF_SMTP_PASSWORD。
EMAIL-4 from_address 必须是该 transport 允许的发信地址(resend/DirectMail 需已验证域名;
        SMTP 个人邮箱通常要求 from==username);必填字段缺失 → doctor config 报错(AUTH-2)。
EMAIL-5 register 对"邮箱是否已注册/邀请是否存在"返回统一响应,不泄露枚举信息;有效才实际发信。
EMAIL-6 发信失败(resend/DirectMail/SMTP 报错)必须写 audit(result=fail)且对用户提示"稍后重试",不吞异常。
EMAIL-7 magic 链接指向 app origin 的 set-password 页;链接只带 magic token(短 TTL),不带密码/会话。
EMAIL-8 SMTP 连接必须启用 TLS(tls=ssl 隐式 或 starttls 显式);禁止明文 25 端口投递凭据。
EMAIL-9 resend transport:若配 webhook(delivery/bounce/complaint),必须用 RESEND_WEBHOOK_SECRET
        验签后再落 audit;退信/投诉邮箱可标记,便于 admin 排查送达。收件人清一色国内邮箱或后端在
        国内出网受限时,评估改用 aliyun_directmail(EMAIL-1 排序即按此权衡)。
```

---

*不信内容,不信网络,不信路径。内容、目录、权限各有唯一真相源;预览只进沙箱,下载只走附件;权限靠路由矩阵证明,安全靠 doctor 验收。§25 的每一条,都是把这句话钉到实现级。*
