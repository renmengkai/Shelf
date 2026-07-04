# Shelf · 前端 SPA

按《Shelf原型 v1.1.dc.html》与两份设计提示词(见 `../docs/prototype/`)实现的 **React + Vite + TypeScript** 前端:桌面三栏 / 移动层叠、六态预览机、下载与预览分离、发布面板、确认词弹窗、admin/reviewer/public 三视角。

**已对接真实后端(LIVE/mock 双模式)**:

- **浏览器 = LIVE 模式**:`src/api/live.ts` 效果层拦截语义动作(authLogin/download/uploadFile/doPublish…)→ 经 `src/api/client.ts`(fetch + credentials + CSRF 双提交)调 Rust 后端;启动按 URL 分流(邀请注册 / magic 设密码 / `/p/{slug}` 公开直链 / `/api/me` 会话回访);预览为真实 sbx iframe(`:8081` + 断网 CSP)。**必须用 `http://localhost:5173` 访问**(cookie SameSite=Lax 同站要求)。
- **vitest / `?demo=1` = mock 模式**:reducer 保留原型语义(`src/mock/api.ts`,对齐 §9/§11/§7/DOWNLOAD-*/DELETE-*),原型控制条仅此模式渲染,测试与演示不依赖后端。

## 运行

```bash
npm install
npm run dev        # 本地开发 http://localhost:5173
npm run build      # 生产构建 → dist/(base=./);后端用 rust-embed 把 dist 整体嵌入二进制
                   # → 单文件发行(见根 bundle.sh),一个 shelf 可执行文件即托管前端+API
npm run preview    # 预览构建产物
npm run typecheck  # tsc --noEmit
npm test           # vitest(34 用例:路由矩阵 / 发布闭环 / 六态 / 角色可见性 / client 契约)
```

## 目录

```
src/
  theme/        设计令牌(从原型精确提取的配色/圆角/字体)+ 全局样式
  api/          client.ts(真实后端 fetch 客户端)· live.ts(LIVE 效果层:语义动作→API→纯回写)
  mock/         领域类型 · 真实感数据 · mock API(§9/§11/§7/DOWNLOAD/DELETE 语义;测试/演示用)
  store/        单一 reducer 状态机(导出纯 reducer 供单测)
  components/   ControlBar(演示控制条)· Modal/Sheet · 确认弹窗 · 发布/上传/移动面板 · Toast · 图标
  screens/
    app/        桌面三栏:TopBar / FolderTree / FileList(五态)/ PreviewPanel(六态+类型渲染)
    app/mobile/ 移动层叠:抽屉树 / 紧凑列表 / FAB / 底部 action sheet / 全屏预览 sheet
    login/      邮箱+密码登录 / 邀请注册 / magic 设密码 / 敞开只读 / 邀请失效 / 未授权
    public/     公开直链访客页(有效 / 已撤销)
  test/         vitest:api / reducer / render 集成
```

## 演示

访问 `http://localhost:5173/?demo=1` 进入 mock 演示模式:顶部深色**控制条**可切换视角(admin/reviewer/public)、屏幕(主界面/登录/公开直链)、部署模式(tunnel/lan/open只读)、视口(桌面/移动)、列表态、六态预览、登录态、直链态、水印(LIVE 模式不渲染控制条,状态均来自真实后端)。所有 admin 控件在 reviewer/public 视角**完全不渲染**(非禁用)。

> 安全边界(沙箱 + 断网 CSP + 逐请求源侧鉴权)属后端职责;本前端在预览体中如实呈现这些边界的 UI 语义(沙箱提示、失败不回退 inline、下载永远 attachment)。真实实现见 `../docs/Shelf-系统设计文档-SDD-v1.2.md` §10/§13/§14 与 `../docs/任务清单-tasklist-v1.md`。
