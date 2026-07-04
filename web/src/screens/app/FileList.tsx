import { useStore, isAdmin, downloadableBy } from "../../store/store";
import { color, radius } from "../../theme/tokens";
import { childFolders, currentFolderName, directFileCount } from "./derive";
import { FileIcon, FolderIcon, DownloadIcon, CopyIcon, GlobeIcon, ErrorCircle, LockIcon } from "../../components/icons";
import { Badge } from "../../components/Badge";
import { TYPE_LABEL } from "../../mock/data";
import type { FileNode, PreviewStatus } from "../../mock/types";

const STATUS_BADGE: Partial<Record<PreviewStatus, { t: string; bg: string; fg: string; bd: string }>> = {
  converting: { t: "生成中", bg: "#F0EEE4", fg: "#8A6420", bd: "#E3E0D2" },
  pending: { t: "生成中", bg: "#F0EEE4", fg: "#8A6420", bd: "#E3E0D2" },
  failed: { t: "失败", bg: "#FBEFEA", fg: "#B3402F", bd: "#F0D6CE" },
  unsafe: { t: "不安全", bg: "#FBEFEA", fg: "#B3402F", bd: "#F0D6CE" },
  unsupported: { t: "仅下载", bg: "#EEF0EA", fg: "#5C635B", bd: "#E3E4DE" },
  download_only: { t: "仅下载", bg: "#EEF0EA", fg: "#5C635B", bd: "#E3E4DE" },
};

export function FileList() {
  const { s } = useStore();
  const name = currentFolderName(s);

  if (s.listState === "loading") return <Loading />;
  if (s.listState === "error") return <ErrorState />;
  if (s.listState === "forbidden") return <Forbidden />;

  const folders = childFolders(s.db, s.currentFolderId);
  const files = s.listState === "empty" ? [] : s.db.files.filter((f) => f.folderId === s.currentFolderId);
  const empty = folders.length === 0 && files.length === 0;

  return (
    <>
      <div style={{ height: 42, flex: "none", display: "flex", alignItems: "baseline", gap: 8, padding: "12px 16px 0" }}>
        <span style={{ fontSize: 13.5, fontWeight: 600 }}>{name}</span>
        <span style={{ fontSize: 11.5, color: color.muted2 }}>
          {folders.length + files.length} 项
        </span>
      </div>

      <div
        style={{
          display: "flex",
          alignItems: "center",
          padding: "0 24px",
          height: 30,
          fontSize: 11,
          color: color.muted2,
          borderBottom: `1px solid ${color.line3}`,
          letterSpacing: ".04em",
        }}
      >
        <span style={{ flex: "1 1 auto", minWidth: 160 }}>名称</span>
        <span style={{ width: 76, flex: "none" }}>类型</span>
        <span style={{ width: 92, flex: "none" }}>更新时间</span>
        <span style={{ width: 96, flex: "none" }}>状态</span>
        <span style={{ width: 110, flex: "none", textAlign: "right" }}>操作</span>
      </div>

      <div style={{ flex: 1, overflowY: "auto", padding: "4px 8px 24px" }}>
        {folders.map((f) => (
          <FolderRow key={f.id} id={f.id} name={f.name} count={f.fileCount ?? directFileCount(s.db, f.id)} />
        ))}
        {files.map((f) => (
          <FileRow key={f.id} node={f} />
        ))}
        {empty && <EmptyState />}
      </div>
    </>
  );
}

function FolderRow({ id, name, count }: { id: string; name: string; count: number }) {
  const { s, d } = useStore();
  const admin = isAdmin(s);
  const menuOpen = s.rowMenuId === id;
  return (
    <div
      onClick={() => d({ t: "selectFolder", id })}
      className="row-hover hoverable"
      style={rowStyle()}
    >
      <FolderIcon size={19} c="#8A9088" fill="#F1F2ED" />
      <span style={nameCell}>{name}</span>
      <span style={{ width: 76, flex: "none", fontSize: 12, color: color.muted }}>文件夹</span>
      <span style={{ width: 92, flex: "none", fontSize: 12, color: color.muted }}>—</span>
      <span style={{ width: 96, flex: "none", fontSize: 12, color: color.faint2 }}>{count} 项</span>
      <span style={{ width: 110, flex: "none", display: "flex", justifyContent: "flex-end", position: "relative" }}>
        {admin ? (
          <>
            <button
              onClick={(e) => { e.stopPropagation(); d({ t: "rowMenu", id: menuOpen ? null : id }); }}
              className="hoverable"
              style={{ ...actBtn, color: color.sub2, fontSize: 14 }}
              title="文件夹操作"
            >
              ⋯
            </button>
            {menuOpen && <FolderMenu id={id} />}
          </>
        ) : (
          <span style={{ color: color.faint3, fontSize: 12 }}>›</span>
        )}
      </span>
    </div>
  );
}

function FolderMenu({ id }: { id: string }) {
  const { d } = useStore();
  return (
    <div
      onClick={(e) => e.stopPropagation()}
      style={{
        position: "absolute",
        top: 28,
        right: 0,
        width: 150,
        background: "#fff",
        border: `1px solid ${color.border}`,
        borderRadius: radius.lg,
        boxShadow: "0 10px 28px rgba(20,24,20,.12)",
        padding: 4,
        zIndex: 80,
      }}
    >
      <button
        onClick={() => d({ t: "openConfirm", kind: "deleteFolder", id })}
        className="danger-hover"
        style={{
          width: "100%",
          textAlign: "left",
          border: "none",
          background: "transparent",
          padding: "7px 10px",
          borderRadius: radius.sm,
          fontSize: 12.5,
          color: color.danger,
        }}
      >
        删除文件夹
      </button>
    </div>
  );
}

function FileRow({ node }: { node: FileNode }) {
  const { s, d } = useStore();
  const admin = isAdmin(s);
  const selected = s.selectedFileId === node.id;
  const renaming = s.renameId === node.id;
  const canDl = downloadableBy(s, node);
  const sb = STATUS_BADGE[node.previewStatus];
  const menuOpen = s.rowMenuId === node.id;

  return (
    <div
      onClick={() => !renaming && d({ t: "selectFile", id: node.id })}
      className="hoverable"
      style={{ ...rowStyle(), background: selected ? "#EDF2F0" : "transparent" }}
    >
      <FileIcon type={node.type} />
      <span style={{ ...nameCell, display: "flex", flexDirection: "column", justifyContent: "center" }}>
        {renaming ? (
          <input
            autoFocus
            value={s.renameVal}
            onClick={(e) => e.stopPropagation()}
            onChange={(e) => d({ t: "renameInput", v: e.target.value })}
            onKeyDown={(e) => {
              if (e.key === "Enter" || e.key === "Escape") d({ t: "commitRename" });
            }}
            onBlur={() => d({ t: "commitRename" })}
            style={{
              height: 26,
              border: `1px solid ${color.brand}`,
              borderRadius: radius.xs,
              padding: "0 6px",
              fontSize: 12.5,
              outline: "none",
              maxWidth: 340,
            }}
          />
        ) : (
          <span style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", fontSize: 13 }}>
            {node.name}
          </span>
        )}
      </span>
      <span style={{ width: 76, flex: "none", fontSize: 12, color: color.muted }}>{TYPE_LABEL[node.type]}</span>
      <span style={{ width: 92, flex: "none", fontSize: 12, color: color.muted }}>{node.updated}</span>
      <span style={{ width: 96, flex: "none", display: "flex", gap: 4, flexWrap: "wrap" }}>
        {node.publicMode !== "none" && (
          <Badge bg={color.brandTint} fg={color.brandText} bd={color.brandBorder} onClick={() => admin && d({ t: "openPublish", id: node.id })}>
            公开
          </Badge>
        )}
        {sb && <Badge bg={sb.bg} fg={sb.fg} bd={sb.bd}>{sb.t}</Badge>}
        {node.updatedBadge && <Badge bg="#EEF0EA" fg="#5C635B" bd="#E3E4DE">已更新</Badge>}
      </span>

      <span
        style={{
          width: 110,
          flex: "none",
          display: "flex",
          alignItems: "center",
          justifyContent: "flex-end",
          gap: 1,
          position: "relative",
        }}
      >
        <button
          onClick={(e) => {
            e.stopPropagation();
            const link = node.publish?.slug && s.live ? `${window.location.origin}/p/${node.publish.slug}` : window.location.href;
            d({ t: "copy", text: link, note: "已复制链接" });
          }}
          title="复制链接"
          className="hoverable"
          style={actBtn}
        >
          <CopyIcon />
        </button>
        {canDl && (
          <button onClick={(e) => { e.stopPropagation(); d({ t: "download", id: node.id }); }} title="下载原件" className="hoverable" style={actBtn}>
            <DownloadIcon />
          </button>
        )}
        {admin && (
          <>
            <button onClick={(e) => { e.stopPropagation(); d({ t: "openPublish", id: node.id }); }} title="发布 / 公开设置" className="hoverable" style={actBtn}>
              <GlobeIcon />
            </button>
            <button
              onClick={(e) => { e.stopPropagation(); d({ t: "rowMenu", id: menuOpen ? null : node.id }); }}
              className="hoverable"
              style={{ ...actBtn, color: color.sub2, fontSize: 14 }}
            >
              ⋯
            </button>
            {menuOpen && <RowMenu node={node} />}
          </>
        )}
      </span>
    </div>
  );
}

function RowMenu({ node }: { node: FileNode }) {
  const { d } = useStore();
  const item = (label: string, onClick: () => void, danger?: boolean) => (
    <button
      onClick={(e) => { e.stopPropagation(); onClick(); }}
      className={danger ? "danger-hover" : "menu-hover"}
      style={{
        width: "100%",
        textAlign: "left",
        border: "none",
        background: "transparent",
        padding: "7px 10px",
        borderRadius: radius.sm,
        fontSize: 12.5,
        color: danger ? color.danger : color.ink2,
      }}
    >
      {label}
    </button>
  );
  return (
    <div
      onClick={(e) => e.stopPropagation()}
      style={{
        position: "absolute",
        top: 28,
        right: 0,
        width: 178,
        background: "#fff",
        border: `1px solid ${color.border}`,
        borderRadius: radius.lg,
        boxShadow: "0 10px 28px rgba(20,24,20,.12)",
        padding: 4,
        zIndex: 80,
      }}
    >
      {item(node.publicMode !== "none" ? "公开设置…" : "发布…", () => d({ t: "openPublish", id: node.id }))}
      {item(node.allowDownload ? "禁止下载" : "允许下载", () => d({ t: "toggleAllowDl", id: node.id }))}
      <div style={{ height: 1, background: color.line2, margin: "3px 6px" }} />
      {item("重命名", () => d({ t: "startRename", id: node.id }))}
      {item("移动到…", () => d({ t: "openMove", id: node.id }))}
      {item("替换内容…", () => d({ t: "openConfirm", kind: "replace", id: node.id }))}
      <div style={{ height: 1, background: color.line2, margin: "3px 6px" }} />
      {item("删除", () => d({ t: "openConfirm", kind: "delete", id: node.id }), true)}
    </div>
  );
}

function EmptyState() {
  const { s, d } = useStore();
  const admin = isAdmin(s);
  return (
    <div style={{ padding: "80px 20px", display: "flex", flexDirection: "column", alignItems: "center", gap: 10, color: color.muted2 }}>
      <FolderIcon size={44} c="#C6CAC1" fill="#F5F6F1" />
      <div style={{ fontSize: 13, color: color.sub2 }}>此文件夹为空</div>
      <div style={{ fontSize: 12 }}>{admin ? "上传文件或新建子文件夹以开始" : "暂无可查看的文件"}</div>
      {admin && (
        <button onClick={() => d({ t: "openUpload" })} className="brand-btn hoverable" style={{ marginTop: 6, height: 30, padding: "0 14px", borderRadius: radius.md, border: `1px solid ${color.brand}`, background: color.brand, color: "#fff", fontSize: 12.5 }}>
          上传文件
        </button>
      )}
    </div>
  );
}

function Loading() {
  return (
    <div style={{ flex: 1, padding: 16 }}>
      {[0, 0.1, 0.2, 0.3, 0.4].map((delay, i) => (
        <div key={i} style={{ display: "flex", alignItems: "center", gap: 12, padding: "12px 8px" }}>
          <div style={{ width: 19, height: 19, borderRadius: 5, background: "#E9EAE4", animation: `pulse 1.4s ease ${delay}s infinite` }} />
          <div style={{ height: 12, borderRadius: 6, background: "#E9EAE4", animation: `pulse 1.4s ease ${delay}s infinite`, width: `${35 + i * 7}%` }} />
          <div style={{ flex: 1 }} />
          <div style={{ height: 10, width: 70, borderRadius: 5, background: "#EFEFEA", animation: `pulse 1.4s ease ${delay}s infinite` }} />
        </div>
      ))}
      <div style={{ textAlign: "center", paddingTop: 18, fontSize: 12, color: color.faint }}>正在加载文件列表…</div>
    </div>
  );
}

function ErrorState() {
  const { d } = useStore();
  return (
    <div style={centerCol}>
      <ErrorCircle />
      <div style={{ fontSize: 13.5, fontWeight: 600, color: color.ink3 }}>加载失败</div>
      <div style={{ fontSize: 12, color: color.muted2 }}>网络异常或会话已过期,请重试</div>
      <button onClick={() => d({ t: "listState", v: "normal" })} className="ghost-btn hoverable" style={retryBtn}>重试</button>
    </div>
  );
}

function Forbidden() {
  const { d } = useStore();
  return (
    <div style={centerCol}>
      <LockIcon />
      <div style={{ fontSize: 13.5, fontWeight: 600, color: color.ink3 }}>无访问权限</div>
      <div style={{ fontSize: 12, color: color.muted2, textAlign: "center", lineHeight: 1.7 }}>
        你的账号不在本项目查阅名单中
        <br />
        请联系管理员签发邀请
      </div>
      <button onClick={() => d({ t: "loginVariant", v: "login" })} className="ghost-btn hoverable" style={retryBtn}>重新登录</button>
    </div>
  );
}

function rowStyle() {
  return {
    display: "flex",
    alignItems: "center",
    gap: 10,
    padding: "0 16px 0 8px",
    height: 40,
    borderRadius: radius.md,
    cursor: "pointer",
  } as const;
}
const nameCell = { flex: "1 1 auto", minWidth: 160, overflow: "hidden" } as const;
const actBtn = {
  width: 25,
  height: 25,
  border: "none",
  borderRadius: radius.sm,
  background: "transparent",
  display: "flex",
  alignItems: "center",
  justifyContent: "center",
} as const;
const centerCol = {
  flex: 1,
  display: "flex",
  flexDirection: "column",
  alignItems: "center",
  justifyContent: "center",
  gap: 10,
  color: color.sub2,
} as const;
const retryBtn = {
  marginTop: 6,
  height: 30,
  padding: "0 16px",
  borderRadius: radius.md,
  border: `1px solid ${color.borderInput}`,
  background: "#fff",
  fontSize: 12.5,
  color: color.ink3,
} as const;
