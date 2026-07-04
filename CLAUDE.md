# CLAUDE.md — AI 开发指引(Shelf)

## 规格与裁定纪律(最高优先)

- **规格真源** = `docs/Shelf-系统设计文档-SDD-v1.2.md`:文件名 v1.2 但**内容已升级 SDD v1.3**。
  冲突时优先级:头部 v1.3 变更说明 > §25 实现约束冻结 > 正文。正文残留的 `wechat`/`cf_access`
  表述一律无效(v1.3 已彻底移除微信,唯一 provider = `email`)。
- **待裁定项 D1–D5**(见 `docs/任务清单-tasklist-v1.md` 文末)**不得擅自定夺**:
  D1 svg 是否 in-scope / D2 per-node allow_download 缺列 / D3 project_auth_version 无存储 /
  D4 revoke-all 对已签发 preview token 的失效路径。遇到相关改动先问用户。
- 需求落地遵循可追溯矩阵(R-ID),不要凭记忆对齐;文档间矛盾逐条让用户裁定。

## 架构速览

```
server/  Rust,无框架(tiny_http + rusqlite + argon2 + ureq),app :8080 + sbx :8081 物理双 origin
  模块:config db auth mail api catalog content_store ingest convert signed audit doctor
        import multipart tunnel
web/     React + Vite + TS SPA,无路由库,单 reducer 状态机(store/store.tsx)
  双模式:浏览器 = LIVE(真实后端);vitest / ?demo=1 = mock 原型语义
```

### 前端 LIVE/mock 双模式(改前端必读)

- 组件**只派发语义动作**(`authLogin`/`download`/`copy`/`uploadFile`/`doPublish`…)。
- `src/store/store.tsx` 的 reducer 保留这些动作的 **mock 原型语义**(供 34 个 vitest 用例与 ?demo=1 演示)。
- `src/api/live.ts` 在 LIVE 模式用 dispatch 包装层**拦截**语义动作 → 调 `src/api/client.ts`
  真实 API → 以纯回写动作(`srvTree`/`srvNodes`/`meLoaded`…)进 reducer。
- 因此:新增交互 = 新语义动作 + reducer mock 语义 + live.ts handler 三件套;
  **绝不在组件里直接 fetch**,也不要让 reducer 产生副作用。
- 测试跑在 mock 语义上:改动不得破坏 `npm test` 34 绿;LIVE 行为用后端联调冒烟验证。

## 常用命令

```bash
cd server && cargo test                    # 后端 23 用例
cd server && cargo run -- serve            # app:8080 + sbx:8081
cd server && cargo run -- doctor config|routes|storage
cd server && cargo run -- bootstrap-admin --email x   # 空库引导 admin(BOOT-1)
cd server && cargo run -- invite --email x [--admin]
cd web && npm run dev / npm test / npm run typecheck / npm run build
```

## 不变量(实现时不可破坏)

1. 预览铁律:preview_status ≠ ready 不 inline 原件,失败不回退;预览产物只经 sbx origin + 断网 CSP。
2. 下载永远 `attachment + nosniff + no-store`;下载权限服务端计算(§9/DOWNLOAD-*),前端只消费 canDownload。
3. mutation 必须过 Origin 白名单 + X-CSRF 双提交(multipart 免 CSRF 但仍验 Origin);带 expectedRevision → 不匹配 409。
4. 软删联动:删除 public 文件自动 unpublish 并 bump visibility_version(旧 signed token 立即失效)。
5. 审计 hash chain 只追加,不改历史行。
6. cookie SameSite=Lax → 前后端必须同站:页面 `localhost:5173` ↔ API `localhost:8080`;
   client.ts 的 BASE 缺省跟随页面 hostname,**不要写死 127.0.0.1**。
7. 对外形态(0.0.0.0 / tunnel)时 `[app] origin` 是 cookie/CORS/magic 链接的唯一锚点,需联动修改。

## 环境坑(已踩过)

- `pkill -f soffice` 会误杀含该串的当前 shell → 用 `pkill -f '[s]office.bin'`。
- LibreOffice 单实例锁 + 冷启动 ~25s → 已用持久共享 profile,转换超时须 ≥90s。
- 机器上残留 `~/.cloudflared/config.yml`(ingress→tcp:5901)会覆盖 `--url`;
  `tunnel::spawn_quick` 已传空 `--config` 绕开,别删这个参数。
- 本仓库**不是 git 仓库**;移动/重命名文件前先 grep 全部引用(docs/ 样本被多个 Rust 测试以相对路径引用)。

## 文档同步义务

改了行为要同步:根 `README.md`、`server/README.md`、`web/README.md`、
`server/src/lib.rs` 头注释(历史上滞后过)。docs/ 下 SDD 与任务清单只由用户裁定后修改。
