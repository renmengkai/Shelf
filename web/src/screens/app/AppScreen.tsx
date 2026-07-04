import { useStore, isAdmin, selectedFile } from "../../store/store";
import { color, radius } from "../../theme/tokens";
import { TopBar } from "./TopBar";
import { FolderTree } from "./FolderTree";
import { FileList } from "./FileList";
import { PreviewPanel } from "./PreviewPanel";
import { MobileApp } from "./mobile/MobileApp";

export function AppScreen() {
  const { s } = useStore();
  if (s.viewport === "mobile") return <MobileApp />;

  const treeW = s.treeCollapsed ? 0 : 230;
  const previewW = s.selectedFileId ? (s.previewWide ? 620 : 400) : 340;

  return (
    <div
      data-screen="桌面-主界面"
      style={{
        flex: 1,
        display: "flex",
        flexDirection: "column",
        height: "calc(100vh - 42px)",
        minHeight: 620,
        minWidth: 1024,
        background: color.appBg,
      }}
    >
      {s.openReadonly && <OpenBanner />}
      <TopBar />
      <div style={{ flex: 1, display: "flex", minHeight: 0 }}>
        <div style={{ width: treeW, flex: "none", overflow: "hidden", transition: "width .18s ease", background: color.sidebar, borderRight: `1px solid ${color.line}` }}>
          <FolderTree />
        </div>
        <div style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", borderRight: `1px solid ${color.line}`, background: color.panel }}>
          <FileList />
        </div>
        <div style={{ width: previewW, flex: "none", transition: "width .18s ease", display: "flex", flexDirection: "column", background: color.panel, minWidth: 0 }}>
          <PreviewPanel />
        </div>
      </div>
    </div>
  );
}

function OpenBanner() {
  return (
    <div style={{ flex: "none", display: "flex", alignItems: "center", justifyContent: "center", gap: 8, height: 30, background: color.warnBg, borderBottom: `1px solid ${color.warnBorder}`, color: color.warnText, fontSize: 11.5, letterSpacing: ".04em" }}>
      <svg width="11" height="11" viewBox="0 0 12 12" fill="none"><circle cx="6" cy="6" r="5" stroke="#9A8F6C" strokeWidth="1.2" /><path d="M6 3.5V6.5L8 7.8" stroke="#9A8F6C" strokeWidth="1.2" strokeLinecap="round" /></svg>
      只读 · 未鉴权 — 此部署为敞开只读,仅可浏览与预览
    </div>
  );
}

// 供 mobile 复用的类型标记
export function useMobileState() {
  const { s } = useStore();
  return { admin: isAdmin(s), file: selectedFile(s) };
}

export const mobileRadius = radius;
