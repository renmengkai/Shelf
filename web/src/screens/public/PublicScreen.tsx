import { useStore } from "../../store/store";
import { APP_NAME_PLAIN } from "../../brand";
import { color, radius, shadow } from "../../theme/tokens";
import { api } from "../../mock/api";
import { FileIcon, DownloadIcon, ErrorCircle } from "../../components/icons";
import { PreviewPanel } from "../app/PreviewPanel";

export function PublicScreen() {
  const { s } = useStore();
  const mobile = s.viewport === "mobile";
  const body = s.live ? (
    <LivePublicDoc />
  ) : s.publicState === "gone" ? (
    <GonePane />
  ) : (
    <PublicDoc />
  );

  return (
    <div
      data-screen={mobile ? "移动-公开直链" : "桌面-公开直链"}
      style={{ flex: 1, minHeight: "calc(100vh - 42px)", display: "flex", alignItems: mobile ? "center" : "stretch", justifyContent: "center", background: color.pageBg, padding: mobile ? 20 : 0 }}
    >
      {mobile ? (
        <div style={{ width: 400, maxWidth: "100%", height: 760, background: color.appBg, borderRadius: 30, border: "9px solid #16201D", overflow: "hidden", display: "flex", flexDirection: "column", boxShadow: shadow.modal }}>
          {body}
        </div>
      ) : (
        <div style={{ width: "100%", maxWidth: 860, background: color.panel, display: "flex", flexDirection: "column", borderLeft: `1px solid ${color.line}`, borderRight: `1px solid ${color.line}` }}>
          {body}
        </div>
      )}
    </div>
  );
}

// live:GET /p/{slug} 壳 → sbx iframe 真实渲染(无 cookie,signed token 即身份)
function LivePublicDoc() {
  const { s } = useStore();
  const v = s.publicView;
  if (!v || v.state === "loading") {
    return (
      <div style={{ flex: 1, display: "flex", alignItems: "center", justifyContent: "center", padding: 60 }}>
        <div style={{ width: 28, height: 28, borderRadius: "50%", border: "2.5px solid #DCDED7", borderTopColor: color.brandText, animation: "spin .9s linear infinite" }} />
      </div>
    );
  }
  if (v.state === "gone") return <GonePane />;
  return (
    <>
      <div style={{ height: 52, flex: "none", display: "flex", alignItems: "center", gap: 10, padding: "0 16px", background: color.panel, borderBottom: `1px solid ${color.line}` }}>
        <FileIcon type={v.type ?? "txt"} size={18} />
        <span style={{ flex: 1, minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", fontSize: 13.5, fontWeight: 600 }}>{v.name}</span>
        <span style={{ height: 20, display: "inline-flex", alignItems: "center", padding: "0 8px", borderRadius: 10, background: color.brandTint, color: color.brandText, fontSize: 11, fontWeight: 600 }}>公开</span>
      </div>
      <div style={{ flex: 1, minHeight: 0, display: "flex", flexDirection: "column", background: color.previewBg }}>
        {v.previewStatus === "ready" && v.sbxUrl ? (
          <iframe title={v.name} src={v.sbxUrl} style={{ flex: 1, width: "100%", border: "none", background: "#fff", display: "block" }} />
        ) : (
          <div style={{ flex: 1, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 8, color: color.muted }}>
            <div style={{ fontSize: 13.5, fontWeight: 600, color: color.ink3 }}>预览暂不可用</div>
            <div style={{ fontSize: 11, color: color.faint }}>内容正在生成或暂不支持预览,请稍后刷新重试</div>
          </div>
        )}
      </div>
      <div style={{ flex: "none", padding: "10px 16px", borderTop: `1px solid ${color.line}`, background: color.panel, display: "flex", alignItems: "center", gap: 10, fontSize: 11.5, color: color.muted }}>
        <span style={{ flex: 1 }}>由 {APP_NAME_PLAIN} 分享 · {v.mode === "pinned" ? "固定版本" : "最新版本"}</span>
        <span style={{ fontSize: 11, color: color.faint }}>下载未开启</span>
      </div>
    </>
  );
}

function PublicDoc() {
  const { s } = useStore();
  const r = api.publicNode(s.db, s.publicSlug ?? "");
  if (!r.ok) return <GonePane />;
  const n = r.data;
  return (
    <>
      <div style={{ height: 52, flex: "none", display: "flex", alignItems: "center", gap: 10, padding: "0 16px", background: color.panel, borderBottom: `1px solid ${color.line}` }}>
        <FileIcon type={n.type} size={18} />
        <span style={{ flex: 1, minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", fontSize: 13.5, fontWeight: 600 }}>{n.name}</span>
        <span style={{ height: 20, display: "inline-flex", alignItems: "center", padding: "0 8px", borderRadius: 10, background: color.brandTint, color: color.brandText, fontSize: 11, fontWeight: 600 }}>公开</span>
      </div>
      <div style={{ flex: 1, minHeight: 0, display: "flex", flexDirection: "column", background: color.previewBg }}>
        {/* public 仍走预览网关(沙箱),复用同一预览体 */}
        <PreviewPanel />
      </div>
      <div style={{ flex: "none", padding: "10px 16px", borderTop: `1px solid ${color.line}`, background: color.panel, display: "flex", alignItems: "center", gap: 10, fontSize: 11.5, color: color.muted }}>
        <span style={{ flex: 1 }}>由 {APP_NAME_PLAIN} 分享 · {n.publish?.mode === "pinned" ? "固定版本 " + n.publish.versionId : "最新版本"}</span>
        <PublicDownload allow={false} />
      </div>
    </>
  );
}

function PublicDownload({ allow }: { allow: boolean }) {
  const { d } = useStore();
  if (!allow)
    return <span style={{ fontSize: 11, color: color.faint }}>下载未开启</span>;
  return (
    <button onClick={() => d({ t: "toast", text: "开始下载" })} className="ghost-btn hoverable" style={{ height: 28, padding: "0 12px", borderRadius: radius.sm, border: `1px solid ${color.borderInput}`, background: "#fff", fontSize: 11.5, color: color.ink3, display: "inline-flex", alignItems: "center", gap: 6 }}>
      <DownloadIcon /> 下载原件
    </button>
  );
}

function GonePane() {
  return (
    <div style={{ flex: 1, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 12, padding: 40 }}>
      <ErrorCircle size={40} c="#9AA096" />
      <div style={{ fontSize: 15, fontWeight: 650, color: color.ink3 }}>链接不存在或已撤销</div>
      <div style={{ fontSize: 12.5, color: color.muted2, textAlign: "center", lineHeight: 1.7, maxWidth: 300 }}>
        该公开链接已被撤销,或对应文件已删除。
        <br />
        如需访问请联系分享者。
      </div>
    </div>
  );
}
