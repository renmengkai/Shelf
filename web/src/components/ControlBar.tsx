import type { ReactNode } from "react";
import { useStore, type Action } from "../store/store";
import { color, radius } from "../theme/tokens";

// 原型控制条 —— 演示用:切换视角 / 模式 / 屏幕 / 各类状态。生产构建可移除(仅 dev 演示)。
function Group({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div style={{ display: "flex", alignItems: "center", gap: 7 }}>
      <span style={{ fontSize: 11, color: color.chromeMuted, letterSpacing: ".04em" }}>{label}</span>
      <div style={{ display: "flex", background: "rgba(255,255,255,.07)", borderRadius: 8, padding: 2, gap: 2 }}>
        {children}
      </div>
    </div>
  );
}

function Btn({ on, onClick, children }: { on: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <button
      onClick={onClick}
      style={{
        border: "none",
        padding: "4px 10px",
        borderRadius: radius.sm,
        fontSize: 11.5,
        background: on ? color.brand : "transparent",
        color: on ? "#fff" : color.chromeText,
      }}
    >
      {children}
    </button>
  );
}

export function ControlBar() {
  const { s, d } = useStore();
  const B = (a: Action, on: boolean, label: string) => (
    <Btn on={on} onClick={() => d(a)}>
      {label}
    </Btn>
  );

  return (
    <div
      style={{
        position: "sticky",
        top: 0,
        zIndex: 400,
        background: color.chrome,
        color: color.chromeText,
        display: "flex",
        alignItems: "center",
        gap: 16,
        padding: "8px 16px",
        flexWrap: "wrap",
        boxShadow: "0 1px 0 rgba(0,0,0,.3)",
      }}
    >
      <Group label="视角">
        {B({ t: "role", v: "admin" }, s.role === "admin" && s.screen !== "public", "管理员")}
        {B({ t: "role", v: "reviewer" }, s.role === "reviewer" && s.screen !== "public", "查阅人")}
        {B({ t: "role", v: "public" }, s.screen === "public", "公开访客")}
      </Group>

      <Group label="屏幕">
        {B({ t: "screen", v: "app" }, s.screen === "app", "主界面")}
        {B({ t: "loginVariant", v: "login" }, s.screen === "login", "登录")}
        {B({ t: "screen", v: "public" }, s.screen === "public", "公开直链")}
      </Group>

      <Group label="模式">
        {B({ t: "mode", v: "tunnel" }, s.mode === "tunnel", "tunnel")}
        {B({ t: "mode", v: "lan" }, s.mode === "lan", "lan")}
        {B({ t: "openReadonly", v: !s.openReadonly }, s.openReadonly, "open只读")}
      </Group>

      <Group label="视口">
        {B({ t: "viewport", v: "desktop" }, s.viewport === "desktop", "桌面")}
        {B({ t: "viewport", v: "mobile" }, s.viewport === "mobile", "移动")}
      </Group>

      {s.screen === "app" && (
        <Group label="列表">
          {B({ t: "listState", v: "normal" }, s.listState === "normal", "正常")}
          {B({ t: "listState", v: "loading" }, s.listState === "loading", "加载")}
          {B({ t: "listState", v: "empty" }, s.listState === "empty", "空")}
          {B({ t: "listState", v: "error" }, s.listState === "error", "加载失败")}
          {B({ t: "listState", v: "forbidden" }, s.listState === "forbidden", "无权限")}
        </Group>
      )}

      {s.screen === "app" && (
        <Group label="预览">
          {B({ t: "selectFile", id: "n_readme" }, s.selectedFileId === "n_readme", "MD")}
          {B({ t: "selectFile", id: "n_arch" }, s.selectedFileId === "n_arch", "PDF")}
          {B({ t: "selectFile", id: "n_matrix" }, s.selectedFileId === "n_matrix", "CSV")}
          {B({ t: "selectFile", id: "n_ui" }, s.selectedFileId === "n_ui", "图片")}
          {B({ t: "selectFile", id: "n_flow" }, s.selectedFileId === "n_flow", "生成中")}
          {B({ t: "selectFile", id: "n_broken" }, s.selectedFileId === "n_broken", "失败")}
          {B({ t: "selectFile", id: "n_susp" }, s.selectedFileId === "n_susp", "不安全")}
          {B({ t: "selectFile", id: "n_report" }, s.selectedFileId === "n_report", "仅下载")}
          {B({ t: "selectFile", id: "n_demo" }, s.selectedFileId === "n_demo", "不支持")}
          {B({ t: "closePreview" }, s.selectedFileId === null, "无选中")}
        </Group>
      )}

      {s.screen === "login" && (
        <Group label="登录态">
          {B({ t: "loginVariant", v: "login" }, s.loginVariant === "login", "邮箱登录")}
          {B({ t: "loginVariant", v: "register" }, s.loginVariant === "register", "邀请注册")}
          {B({ t: "loginVariant", v: "sent" }, s.loginVariant === "sent", "邮件已发")}
          {B({ t: "loginVariant", v: "setpw" }, s.loginVariant === "setpw", "设密码")}
          {B({ t: "loginVariant", v: "open" }, s.loginVariant === "open", "敞开")}
          {B({ t: "loginVariant", v: "invalid" }, s.loginVariant === "invalid", "邀请失效")}
          {B({ t: "loginVariant", v: "unauth" }, s.loginVariant === "unauth", "未授权")}
        </Group>
      )}

      {s.screen === "public" && (
        <Group label="直链态">
          {B({ t: "publicState", v: "exists" }, s.publicState === "exists", "有效")}
          {B({ t: "publicState", v: "gone" }, s.publicState === "gone", "已撤销")}
        </Group>
      )}

      <Group label="水印">{B({ t: "toggleWatermark" }, s.watermark, s.watermark ? "开" : "关")}</Group>

      <span style={{ marginLeft: "auto", fontSize: 11, color: color.chromeFaint }}>
        Esc 关闭浮层
      </span>
    </div>
  );
}
