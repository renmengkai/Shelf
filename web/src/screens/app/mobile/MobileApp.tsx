import { useStore, isAdmin, selectedFile } from "../../../store/store";
import { color, radius, shadow } from "../../../theme/tokens";
import { childFolders, currentFolderName, crumbs, directFileCount } from "../derive";
import { FileList } from "../FileList";
import { PreviewPanel } from "../PreviewPanel";
import { FileIcon, FolderIcon, SearchIcon, ChevronIcon } from "../../../components/icons";
import { Badge, RolePill } from "../../../components/Badge";
import { TYPE_LABEL } from "../../../mock/data";
import type { FileNode } from "../../../mock/types";

const FRAME_W = 400;

export function MobileApp() {
  const { s } = useStore();
  return (
    <div style={{ display: "flex", justifyContent: "center", padding: "18px 0 40px", background: color.pageBg, minHeight: "calc(100vh - 42px)" }}>
      <div
        data-screen="移动-主界面"
        style={{
          width: FRAME_W,
          maxWidth: "100%",
          height: 780,
          background: color.appBg,
          borderRadius: 30,
          border: "9px solid #16201D",
          overflow: "hidden",
          position: "relative",
          display: "flex",
          flexDirection: "column",
          boxShadow: shadow.modal,
        }}
      >
        {s.openReadonly && <MobBanner />}
        <MobTopBar />
        <div style={{ flex: 1, minHeight: 0, position: "relative", display: "flex", flexDirection: "column" }}>
          {s.listState === "normal" || s.listState === "empty" ? <MobList /> : <div style={{ flex: 1, display: "flex" }}><FileList /></div>}
        </div>
        {isAdmin(s) && <Fab />}
        {s.mobTreeDrawer && <TreeDrawer />}
        {selectedFile(s) && <PreviewSheet />}
        {s.mobActions && <ActionSheet />}
      </div>
    </div>
  );
}

function MobBanner() {
  return (
    <div style={{ flex: "none", display: "flex", alignItems: "center", justifyContent: "center", gap: 6, height: 26, background: color.warnBg, color: color.warnText, fontSize: 10.5 }}>
      只读 · 未鉴权
    </div>
  );
}

function MobTopBar() {
  const { s, d } = useStore();
  const chain = crumbs(s);
  const cur = chain[chain.length - 1];
  return (
    <div style={{ height: 48, flex: "none", display: "flex", alignItems: "center", gap: 10, padding: "0 12px", background: color.panel, borderBottom: `1px solid ${color.line}` }}>
      <button onClick={() => d({ t: "mobTree", v: true })} style={plainBtn} aria-label="打开文件夹">
        <svg width="18" height="18" viewBox="0 0 18 18" fill="none"><path d="M2 4.5H16M2 9H16M2 13.5H16" stroke={color.sub2} strokeWidth="1.5" strokeLinecap="round" /></svg>
      </button>
      <span style={{ fontSize: 14, fontWeight: 600, flex: 1, minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{cur?.name ?? "文件"}</span>
      <button style={plainBtn} aria-label="搜索"><SearchIcon size={16} /></button>
      <RolePill role={s.role} />
    </div>
  );
}

function MobList() {
  const { s, d } = useStore();
  const folders = childFolders(s.db, s.currentFolderId);
  const files = s.listState === "empty" ? [] : s.db.files.filter((f) => f.folderId === s.currentFolderId);
  const empty = folders.length === 0 && files.length === 0;
  return (
    <div style={{ flex: 1, overflowY: "auto", padding: "6px 8px 80px" }}>
      <div style={{ padding: "8px 10px 4px", fontSize: 11.5, color: color.muted2 }}>{currentFolderName(s)} · {folders.length + files.length} 项</div>
      {folders.map((f) => (
        <div key={f.id} onClick={() => d({ t: "selectFolder", id: f.id })} className="row-hover hoverable" style={mobRow}>
          <FolderIcon size={20} />
          <div style={{ flex: 1, minWidth: 0 }}>
            <div style={{ fontSize: 13.5, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{f.name}</div>
            <div style={{ fontSize: 11, color: color.faint }}>{directFileCount(s.db, f.id)} 项</div>
          </div>
          <ChevronIcon c="#C2C6BD" />
        </div>
      ))}
      {files.map((f) => (
        <MobFileRow key={f.id} node={f} />
      ))}
      {empty && <div style={{ padding: "60px 20px", textAlign: "center", color: color.muted2, fontSize: 13 }}>此文件夹为空</div>}
    </div>
  );
}

function MobFileRow({ node }: { node: FileNode }) {
  const { s, d } = useStore();
  const admin = isAdmin(s);
  return (
    <div onClick={() => d({ t: "selectFile", id: node.id })} className="row-hover hoverable" style={mobRow}>
      <FileIcon type={node.type} size={20} />
      <div style={{ flex: 1, minWidth: 0 }}>
        <div style={{ fontSize: 13.5, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", display: "flex", gap: 6, alignItems: "center" }}>
          <span style={{ minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{node.name}</span>
          {node.publicMode !== "none" && <Badge bg={color.brandTint} fg={color.brandText} bd={color.brandBorder}>公开</Badge>}
        </div>
        <div style={{ fontSize: 11, color: color.faint }}>{TYPE_LABEL[node.type]} · {node.updated}</div>
      </div>
      {admin && (
        <button onClick={(e) => { e.stopPropagation(); d({ t: "mobFileMenu", id: node.id }); d({ t: "mobActions", v: true }); }} style={plainBtn} aria-label="更多操作">
          <span style={{ fontSize: 16, color: color.sub2 }}>⋯</span>
        </button>
      )}
    </div>
  );
}

function Fab() {
  const { d } = useStore();
  return (
    <button
      onClick={() => d({ t: "openUpload" })}
      aria-label="上传"
      style={{ position: "absolute", right: 16, bottom: 20, width: 52, height: 52, borderRadius: "50%", border: "none", background: color.brand, color: "#fff", fontSize: 26, boxShadow: shadow.menu, display: "flex", alignItems: "center", justifyContent: "center" }}
    >
      ＋
    </button>
  );
}

function TreeDrawer() {
  const { s, d } = useStore();
  return (
    <div onClick={() => d({ t: "mobTree", v: false })} style={{ position: "absolute", inset: 0, zIndex: 300, background: "rgba(24,28,24,.34)", display: "flex", animation: "fade .14s ease" }}>
      <div onClick={(e) => e.stopPropagation()} style={{ width: 260, height: "100%", background: color.sidebar, boxShadow: shadow.menu, padding: "14px 0", display: "flex", flexDirection: "column" }}>
        <div style={{ padding: "0 18px 10px", fontSize: 11, color: color.muted2, letterSpacing: ".08em" }}>文件夹</div>
        <div style={{ flex: 1, overflowY: "auto", padding: "0 8px" }}>
          {s.db.folders.map((f) => {
            const active = s.currentFolderId === f.id;
            const depth = folderDepth(s, f.id);
            return (
              <div key={f.id} onClick={() => d({ t: "selectFolder", id: f.id })} className="tint-hover hoverable" style={{ display: "flex", alignItems: "center", gap: 8, padding: `9px 8px 9px ${10 + depth * 14}px`, borderRadius: radius.md, background: active ? color.brandTint : "transparent", color: active ? color.brandText : color.ink2, fontWeight: active ? 600 : 400, fontSize: 13.5 }}>
                <FolderIcon c={active ? color.brand : "#8A9088"} fill={active ? color.brandTint : "#F1F2ED"} />
                <span style={{ flex: 1 }}>{f.name}</span>
                <span style={{ fontSize: 11, color: "#A9AEA5" }}>{directFileCount(s.db, f.id) || ""}</span>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}

function folderDepth(s: ReturnType<typeof useStore>["s"], id: string): number {
  let depth = 0;
  let cur = s.db.folders.find((f) => f.id === id);
  while (cur && cur.parentId) {
    depth++;
    cur = s.db.folders.find((f) => f.id === cur!.parentId);
  }
  return depth;
}

function PreviewSheet() {
  const { s, d } = useStore();
  const n = selectedFile(s);
  if (!n) return null;
  return (
    <div style={{ position: "absolute", inset: 0, zIndex: 320, background: color.panel, display: "flex", flexDirection: "column", animation: "sheetUp .22s ease" }}>
      <div style={{ height: 46, flex: "none", display: "flex", alignItems: "center", gap: 8, padding: "0 10px", borderBottom: `1px solid ${color.line}` }}>
        <button onClick={() => d({ t: "closePreview" })} style={plainBtn} aria-label="返回">
          <svg width="18" height="18" viewBox="0 0 18 18" fill="none"><path d="M11 3L5 9L11 15" stroke={color.ink3} strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" /></svg>
        </button>
        <span style={{ flex: 1, minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", fontSize: 13.5, fontWeight: 600 }}>{n.name}</span>
        <button onClick={() => d({ t: "mobActions", v: true })} style={plainBtn} aria-label="更多"><span style={{ fontSize: 16, color: color.sub2 }}>⋯</span></button>
      </div>
      <div style={{ flex: 1, minHeight: 0, display: "flex", flexDirection: "column" }}>
        <PreviewPanel />
      </div>
    </div>
  );
}

function ActionSheet() {
  const { s, d } = useStore();
  const admin = isAdmin(s);
  const nodeId = s.mobFileMenuId ?? s.selectedFileId;
  const node = nodeId ? s.db.files.find((f) => f.id === nodeId) : null;
  const item = (label: string, onClick: () => void, danger?: boolean) => (
    <button onClick={onClick} className={danger ? "danger-hover" : "menu-hover"} style={{ width: "100%", textAlign: "left", border: "none", background: "transparent", padding: "14px 16px", fontSize: 14, color: danger ? color.danger : color.ink2, borderRadius: radius.md }}>{label}</button>
  );
  return (
    <div onClick={() => d({ t: "mobActions", v: false })} style={{ position: "absolute", inset: 0, zIndex: 340, background: "rgba(24,28,24,.34)", display: "flex", alignItems: "flex-end", animation: "fade .14s ease" }}>
      <div onClick={(e) => e.stopPropagation()} style={{ width: "100%", background: color.panel, borderRadius: `${radius.xl} ${radius.xl} 0 0`, padding: "8px 8px 16px", boxShadow: shadow.sheet, animation: "sheetUp .2s ease" }}>
        <div style={{ height: 4, width: 40, borderRadius: 2, background: "#DDDED8", margin: "6px auto 8px" }} />
        {node && <div style={{ padding: "4px 16px 8px", fontSize: 12.5, color: color.muted, borderBottom: `1px solid ${color.line2}`, marginBottom: 4 }}>{node.name}</div>}
        {node && item("下载原件", () => { d({ t: "mobActions", v: false }); d({ t: "download", id: node.id }); })}
        {node && item("复制链接", () => { d({ t: "mobActions", v: false }); d({ t: "copy", text: node.publish?.slug && s.live ? `${window.location.origin}/p/${node.publish.slug}` : window.location.href, note: "已复制链接" }); })}
        {admin && node && item(node.publicMode !== "none" ? "公开设置…" : "发布…", () => { d({ t: "mobActions", v: false }); d({ t: "openPublish", id: node.id }); })}
        {admin && node && item("重命名", () => { d({ t: "mobActions", v: false }); d({ t: "startRename", id: node.id }); })}
        {admin && node && item("移动到…", () => { d({ t: "mobActions", v: false }); d({ t: "openMove", id: node.id }); })}
        {admin && node && item("删除", () => { d({ t: "mobActions", v: false }); d({ t: "openConfirm", kind: "delete", id: node.id }); }, true)}
        <div style={{ height: 1, background: color.line2, margin: "4px 8px" }} />
        {item("取消", () => d({ t: "mobActions", v: false }))}
      </div>
    </div>
  );
}

const mobRow = { display: "flex", alignItems: "center", gap: 12, padding: "10px 10px", borderRadius: radius.md, cursor: "pointer" } as const;
const plainBtn = { width: 34, height: 34, border: "none", borderRadius: radius.sm, background: "transparent", display: "flex", alignItems: "center", justifyContent: "center", flex: "none" } as const;
