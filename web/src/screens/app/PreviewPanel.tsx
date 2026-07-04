import { useStore, isAdmin, selectedFile, downloadableBy } from "../../store/store";
import { color, radius } from "../../theme/tokens";
import { FileIcon, WarnTriangle, ErrorCircle } from "../../components/icons";
import { PROJECT } from "../../mock/data";
import type { FileNode } from "../../mock/types";

const SANDBOX_NOTE = "隔离沙箱渲染 · 预览内容无法访问网络 · 失败不回退原件";

export function PreviewPanel() {
  const { s } = useStore();
  const n = selectedFile(s);
  if (!n) return <EmptyPreview />;
  return (
    <>
      <PreviewHeader node={n} />
      <div style={{ flex: 1, overflowY: "auto", background: color.previewBg, position: "relative" }}>
        {s.watermark && <Watermark />}
        <PreviewBody node={n} />
      </div>
    </>
  );
}

// 节点的可分享链接:已发布 → 公开直链;未发布 → 当前应用地址
function shareLink(live: boolean, node: FileNode): string {
  if (node.publish?.slug) {
    return live
      ? `${window.location.origin}/p/${node.publish.slug}`
      : `https://shelf.example.com/p/${node.publish.slug}`;
  }
  return typeof window !== "undefined" ? window.location.href : "";
}

function PreviewHeader({ node }: { node: FileNode }) {
  const { s, d } = useStore();
  const admin = isAdmin(s);
  const canDl = downloadableBy(s, node);
  const pubUrl = shareLink(s.live, node);
  return (
    <div style={{ flex: "none", padding: "11px 14px 10px", borderBottom: `1px solid ${color.line2}`, display: "flex", flexDirection: "column", gap: 8 }}>
      <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
        <FileIcon type={node.type} size={18} />
        <span style={{ flex: 1, minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", fontSize: 13, fontWeight: 600 }}>
          {node.name}
        </span>
        <button onClick={() => d({ t: "toggleWide" })} title="拉宽预览" className="soft-hover hoverable" style={hdrBtn}>
          <svg width="12" height="12" viewBox="0 0 12 12" fill="none">
            <path d="M7.5 1H11V4.5M11 1L7 5M4.5 11H1V7.5M1 11L5 7" stroke={color.sub2} strokeWidth="1.3" strokeLinecap="round" />
          </svg>
        </button>
        <button onClick={() => d({ t: "closePreview" })} title="关闭预览" className="soft-hover hoverable" style={{ ...hdrBtn, fontSize: 13, color: color.sub2 }}>
          ✕
        </button>
      </div>
      <div style={{ fontSize: 10.5, color: color.faint, fontFamily: "ui-monospace,Menlo,monospace", paddingLeft: 26, marginTop: -5 }}>
        {node.versionId}
      </div>
      <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
        {canDl && (
          <button onClick={() => d({ t: "download", id: node.id })} className="ghost-btn hoverable" style={toolBtn}>
            下载原件
          </button>
        )}
        <button onClick={() => d({ t: "copy", text: pubUrl, note: "已复制链接" })} className="ghost-btn hoverable" style={toolBtn}>
          复制链接
        </button>
        <span style={{ flex: 1 }} />
        {admin && (
          <button onClick={() => d({ t: "openPublish", id: node.id })} className="brand-btn hoverable" style={{ ...toolBtn, border: `1px solid ${color.brand}`, background: color.brand, color: "#fff", fontWeight: 500 }}>
            发布…
          </button>
        )}
      </div>
      {node.publicMode !== "none" && node.publish && (
        <div style={{ display: "flex", flexDirection: "column", gap: 5, padding: "7px 10px", borderRadius: radius.md, background: color.brandTint, border: `1px solid ${color.brandBorder}` }}>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <span style={{ height: 17, display: "inline-flex", alignItems: "center", padding: "0 7px", borderRadius: 9, background: color.brand, color: "#fff", fontSize: 10, fontWeight: 600, flex: "none" }}>公开</span>
            <span style={{ flex: 1, minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", fontFamily: "ui-monospace,Menlo,monospace", fontSize: 11, color: color.brandText }}>
              {pubUrl}
            </span>
            <button onClick={() => d({ t: "copy", text: pubUrl, note: "已复制公开链接" })} style={{ height: 22, padding: "0 9px", borderRadius: radius.sm, border: "none", background: color.brand, color: "#fff", fontSize: 11, flex: "none" }}>复制</button>
          </div>
          <div style={{ fontSize: 10.5, color: color.brandMeta }}>
            {node.publish.mode === "pinned" ? "固定" : "最新"} · {node.publish.versionId} · 发布人 {node.publish.publishedBy} · {node.publish.publishedAt}
          </div>
        </div>
      )}
    </div>
  );
}

function PreviewBody({ node }: { node: FileNode }) {
  const { s } = useStore();
  const admin = isAdmin(s);
  const canDl = downloadableBy(s, node);
  switch (node.previewStatus) {
    case "pending":
    case "converting":
      return (
        <StatePane spin title="预览生成中…" desc="在隔离环境生成预览产物 · 禁网 · 限时" />
      );
    case "failed":
      return (
        <StatePane
          icon={<ErrorCircle />}
          title="预览生成失败"
          desc={node.failReason}
          actions={
            <>
              {admin && <DlBtn primary label="重试生成" />}
              {canDl && <DlBtn label="下载原件" nodeId={node.id} />}
            </>
          }
        />
      );
    case "unsafe":
      return (
        <StatePane
          icon={<div style={{ width: 46, height: 46, borderRadius: "50%", background: color.dangerBg2, display: "flex", alignItems: "center", justifyContent: "center" }}><WarnTriangle /></div>}
          title="此文件被判定为不安全,已禁止预览"
          titleColor={color.danger}
          desc={node.failReason}
          actions={admin ? <DlBtn label="隔离下载(仅管理员)" danger nodeId={node.id} /> : undefined}
        />
      );
    case "unsupported":
      return (
        <StatePane
          icon={<svg width="34" height="34" viewBox="0 0 34 34" fill="none"><rect x="6" y="4" width="22" height="26" rx="3" stroke="#B7BCB3" strokeWidth="1.5" /><path d="M11 12H23M11 17H23M11 22H18" stroke="#B7BCB3" strokeWidth="1.4" strokeLinecap="round" /></svg>}
          title="暂不支持此类型预览"
          desc="可下载原件本地查看"
          actions={canDl ? <DlBtn label="下载原件" nodeId={node.id} /> : undefined}
        />
      );
    case "download_only":
      return (
        <StatePane
          icon={<svg width="34" height="34" viewBox="0 0 34 34" fill="none"><path d="M17 6V20M17 20L11 14M17 20L23 14" stroke="#5C635B" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" /><path d="M7 24V28H27V24" stroke="#5C635B" strokeWidth="1.8" strokeLinecap="round" /></svg>}
          title="此类型仅提供下载"
          desc="该类型不提供在线预览,请下载原件在本地查看"
          actions={<DlBtn primary label="下载原件" big nodeId={node.id} />}
        />
      );
    case "ready":
      return s.live ? <LiveReady node={node} /> : <ReadyPreview node={node} />;
    default:
      return null;
  }
}

// live:签发 signed token 后经 sbx origin 的 iframe 真实渲染(断网 CSP 由服务端下发)
function LiveReady({ node }: { node: FileNode }) {
  const { s } = useStore();
  const p = s.preview;
  if (!p || p.nodeId !== node.id || p.status === "loading") {
    return <StatePane spin title="加载预览…" />;
  }
  if (p.status !== "ready" || !p.sbxUrl) {
    return (
      <StatePane
        icon={<ErrorCircle />}
        title="预览暂不可用"
        desc="预览暂未生成,可稍后重试或下载原件"
      />
    );
  }
  return (
    <div style={{ height: "100%", display: "flex", flexDirection: "column" }}>
      <div style={{ flex: "none", display: "flex", alignItems: "center", gap: 6, padding: "6px 14px", fontSize: 10.5, color: "#8B9188", borderBottom: `1px solid #E9EAE4`, background: "#F7F8F4" }}>
        <span style={{ width: 6, height: 6, borderRadius: "50%", background: color.brand, flex: "none" }} />
        {SANDBOX_NOTE}
      </div>
      <iframe
        title={node.name}
        src={p.sbxUrl}
        style={{ flex: 1, width: "100%", minHeight: 420, border: "none", background: "#fff", display: "block" }}
      />
    </div>
  );
}

function ReadyPreview({ node }: { node: FileNode }) {
  return (
    <>
      <div style={{ display: "flex", alignItems: "center", gap: 6, padding: "6px 14px", fontSize: 10.5, color: "#8B9188", borderBottom: `1px solid #E9EAE4`, background: "#F7F8F4" }}>
        <span style={{ width: 6, height: 6, borderRadius: "50%", background: color.brand, flex: "none" }} />
        {SANDBOX_NOTE}
      </div>
      <div style={{ padding: 16 }}>
        <SandboxFrame>
          <TypeContent node={node} />
        </SandboxFrame>
      </div>
    </>
  );
}

// 模拟 sbx iframe 承载(视觉上表示隔离边界)
function SandboxFrame({ children }: { children: React.ReactNode }) {
  return (
    <div style={{ background: "#fff", border: `1px solid ${color.border}`, borderRadius: radius.lg, overflow: "hidden" }}>
      {children}
    </div>
  );
}

function TypeContent({ node }: { node: FileNode }) {
  const mono = { fontFamily: "ui-monospace,Menlo,monospace", fontSize: 12, lineHeight: 1.75, whiteSpace: "pre-wrap" as const, color: color.ink2, padding: 16, margin: 0 };
  switch (node.type) {
    case "txt":
      return <pre style={mono}>{node.sample}</pre>;
    case "json":
      return <pre style={{ ...mono, color: "#2A4B45" }}>{node.sample}</pre>;
    case "md":
      return <MarkdownView src={node.sample ?? ""} />;
    case "csv":
      return <CsvView src={node.sample ?? ""} />;
    case "image":
      return <ImageView name={node.name} />;
    case "pdf":
      return <PdfView name={node.name} />;
    case "video":
      return <div style={{ padding: 40, textAlign: "center", color: color.muted }}>视频预览(v1 不支持)</div>;
    default:
      return null;
  }
}

// 极简 markdown 渲染(仅标题/引用/粗体/列表,转义为安全文本)
function MarkdownView({ src }: { src: string }) {
  const lines = src.split("\n");
  return (
    <div style={{ padding: "18px 22px", fontSize: 13.5, lineHeight: 1.8, color: color.ink2 }}>
      {lines.map((ln, i) => {
        if (ln.startsWith("# ")) return <h1 key={i} style={{ fontSize: 20, margin: "6px 0 10px" }}>{ln.slice(2)}</h1>;
        if (ln.startsWith("## ")) return <h2 key={i} style={{ fontSize: 16, margin: "16px 0 8px" }}>{ln.slice(3)}</h2>;
        if (ln.startsWith("> ")) return <blockquote key={i} style={{ margin: "8px 0", padding: "6px 12px", borderLeft: `3px solid ${color.brandBorder}`, background: color.brandTint, color: color.brandMeta, fontSize: 12.5 }}>{ln.slice(2)}</blockquote>;
        if (/^\d+\.\s/.test(ln)) return <div key={i} style={{ paddingLeft: 18 }}>{ln}</div>;
        if (ln.trim() === "") return <div key={i} style={{ height: 6 }} />;
        return <p key={i} style={{ margin: "4px 0" }} dangerouslySetInnerHTML={{ __html: inlineBold(ln) }} />;
      })}
    </div>
  );
}
function inlineBold(s: string): string {
  const esc = s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  return esc
    .replace(/\*\*(.+?)\*\*/g, "<b>$1</b>")
    .replace(/`(.+?)`/g, '<code style="background:#EEF0EA;padding:1px 5px;border-radius:4px;font-family:ui-monospace,Menlo,monospace;font-size:12px">$1</code>');
}

function CsvView({ src }: { src: string }) {
  const rows = src.split("\n").map((r) => r.split(","));
  const [head, ...body] = rows;
  return (
    <div style={{ overflowX: "auto" }}>
      <table style={{ borderCollapse: "collapse", width: "100%", fontSize: 12 }}>
        <thead>
          <tr style={{ background: color.listHeaderBg }}>
            {head.map((h, i) => (
              <th key={i} style={{ textAlign: "left", padding: "8px 12px", borderBottom: `1px solid #E7E8E2`, color: color.muted, fontWeight: 600 }}>{h}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {body.map((r, ri) => (
            <tr key={ri} style={{ borderBottom: `1px solid ${color.line3}` }}>
              {r.map((c, ci) => (
                <td key={ci} style={{ padding: "8px 12px", fontFamily: ci === 0 ? "ui-monospace,Menlo,monospace" : "inherit", color: statusColor(c) }}>{c}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      <div style={{ padding: "8px 12px", fontSize: 11, color: color.faint }}>CSV 表格预览</div>
    </div>
  );
}
function statusColor(v: string) {
  if (v === "200") return color.ok;
  if (v === "403" || v === "401") return color.danger;
  if (v === "policy") return color.warn;
  return color.ink2;
}

function ImageView({ name }: { name: string }) {
  return (
    <div style={{ padding: 24, display: "flex", flexDirection: "column", alignItems: "center", gap: 10, background: "#FAFAF8" }}>
      <div style={{ width: "100%", maxWidth: 360, aspectRatio: "4 / 3", borderRadius: radius.lg, background: "linear-gradient(135deg,#E7ECEA,#D6DEDB)", display: "flex", alignItems: "center", justifyContent: "center", border: `1px solid ${color.border}` }}>
        <svg width="46" height="40" viewBox="0 0 46 40" fill="none"><rect x="2" y="2" width="42" height="36" rx="4" stroke="#9AAAA6" strokeWidth="1.5" /><circle cx="15" cy="15" r="4" stroke="#9AAAA6" strokeWidth="1.5" /><path d="M6 32L18 22L26 29L34 20L40 26" stroke="#9AAAA6" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>
      </div>
      <div style={{ fontSize: 11.5, color: color.muted }}>{name}</div>
    </div>
  );
}

function PdfView({ name }: { name: string }) {
  return (
    <div>
      <div style={{ position: "sticky", top: 0, zIndex: 7, display: "flex", alignItems: "center", justifyContent: "center", gap: 12, padding: 7, background: "rgba(243,244,240,.93)", borderBottom: `1px solid #E6E7E1`, fontSize: 12, color: color.sub }}>
        <span style={{ cursor: "pointer", padding: "2px 6px", borderRadius: 5 }}>‹</span>
        <span>第 1 / 8 页</span>
        <span style={{ cursor: "pointer", padding: "2px 6px", borderRadius: 5 }}>›</span>
        <span style={{ width: 1, height: 14, background: "#D9DBD4" }} />
        <span style={{ cursor: "pointer" }}>−</span>
        <span>100%</span>
        <span style={{ cursor: "pointer" }}>＋</span>
      </div>
      <div style={{ padding: 20, display: "flex", flexDirection: "column", alignItems: "center", gap: 14 }}>
        {[0, 1].map((p) => (
          <div key={p} style={{ width: "100%", maxWidth: 420, aspectRatio: "1 / 1.35", background: "#fff", boxShadow: "0 2px 12px rgba(20,24,20,.1)", borderRadius: 3, padding: 28 }}>
            <div style={{ height: 14, width: "70%", background: "#ECEEE8", borderRadius: 3, marginBottom: 14 }} />
            {Array.from({ length: 9 }).map((_, i) => (
              <div key={i} style={{ height: 7, width: `${90 - (i % 3) * 12}%`, background: "#F1F2ED", borderRadius: 3, marginBottom: 9 }} />
            ))}
          </div>
        ))}
        <div style={{ fontSize: 10.5, color: color.faint, fontFamily: "ui-monospace,Menlo,monospace" }}>{name}</div>
      </div>
    </div>
  );
}

// ── 通用状态面板 ──
function StatePane({ icon, spin, title, titleColor, desc, actions }: { icon?: React.ReactNode; spin?: boolean; title: string; titleColor?: string; desc?: string; actions?: React.ReactNode }) {
  return (
    <div style={{ minHeight: 320, height: "100%", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 11, padding: 32 }}>
      {spin ? <div style={{ width: 30, height: 30, borderRadius: "50%", border: "2.5px solid #DCDED7", borderTopColor: color.brand, animation: "spin .9s linear infinite" }} /> : icon}
      <div style={{ fontSize: 13.5, fontWeight: 650, color: titleColor ?? color.ink3, textAlign: "center" }}>{title}</div>
      {desc && <div style={{ fontSize: 12, color: color.muted2, textAlign: "center", lineHeight: 1.7, maxWidth: 300 }}>{desc}</div>}
      {actions && <div style={{ display: "flex", gap: 8, marginTop: 4 }}>{actions}</div>}
    </div>
  );
}

function DlBtn({ label, primary, danger, big, nodeId }: { label: string; primary?: boolean; danger?: boolean; big?: boolean; nodeId?: string }) {
  const { d } = useStore();
  const bg = danger ? "#fff" : primary ? color.brand : "#fff";
  const fg = danger ? color.danger : primary ? "#fff" : color.ink3;
  const bd = danger ? color.danger : primary ? color.brand : color.borderInput;
  return (
    <button
      onClick={() =>
        label.includes("重试") || !nodeId
          ? d({ t: "toast", text: label.includes("重试") ? "已加入重试队列" : "开始下载" })
          : d({ t: "download", id: nodeId })
      }
      className="hoverable"
      style={{ height: big ? 32 : 30, padding: big ? "0 18px" : "0 14px", borderRadius: radius.md, border: `1px solid ${bd}`, background: bg, color: fg, fontSize: 12.5, fontWeight: primary ? 500 : 400, display: "inline-flex", alignItems: "center" }}
    >
      {label}
    </button>
  );
}

function Watermark() {
  const { s } = useStore();
  const text = `机密 · ${s.me?.email ?? "林知远"} · ${new Date().toISOString().slice(0, 10)}`;
  return (
    <div style={{ position: "absolute", inset: 0, zIndex: 6, pointerEvents: "none", overflow: "hidden", display: "flex", flexWrap: "wrap", alignContent: "space-around", justifyContent: "space-around", opacity: 0.55 }}>
      {Array.from({ length: 24 }).map((_, i) => (
        <span key={i} style={{ transform: "rotate(-24deg)", fontSize: 12, color: "rgba(32,37,31,.14)", padding: "34px 26px", whiteSpace: "nowrap" }}>{text}</span>
      ))}
    </div>
  );
}

function EmptyPreview() {
  const { s, d } = useStore();
  const recent = s.db.files.filter((f) => f.previewStatus === "ready").slice(0, 4);
  const readyCount = s.db.files.filter((f) => f.previewStatus === "ready").length;
  return (
    <div style={{ flex: 1, overflowY: "auto", padding: "28px 24px", background: "#fff" }}>
      <div style={{ fontSize: 11, color: color.muted2, letterSpacing: ".08em", marginBottom: 10 }}>项目概览</div>
      <div style={{ fontSize: 17, fontWeight: 650, letterSpacing: ".01em", marginBottom: 6 }}>{PROJECT.name}</div>
      <div style={{ fontSize: 12, color: color.muted, lineHeight: 1.7 }}>
        {PROJECT.subtitle}
        <br />
        共 {s.db.files.length} 个文件 · {readyCount} 个可预览
      </div>
      <div style={{ height: 1, background: color.line2, margin: "20px 0 16px" }} />
      <div style={{ fontSize: 11, color: color.muted2, letterSpacing: ".08em", marginBottom: 8 }}>最近更新</div>
      {recent.map((r) => (
        <div key={r.id} onClick={() => d({ t: "selectFile", id: r.id })} className="row-hover hoverable" style={{ display: "flex", alignItems: "center", gap: 9, padding: 8, borderRadius: radius.md, cursor: "pointer" }}>
          <FileIcon type={r.type} size={17} />
          <span style={{ flex: 1, minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", fontSize: 12.5 }}>{r.name}</span>
          <span style={{ fontSize: 11, color: color.faint, flex: "none" }}>{r.updated}</span>
        </div>
      ))}
      <div style={{ marginTop: 22, padding: "12px 14px", borderRadius: radius.lg, background: "#F7F8F4", border: `1px solid ${color.line4}`, fontSize: 11.5, color: color.muted, lineHeight: 1.8 }}>
        所有预览均在隔离沙箱中渲染,内容无法访问网络。私有文件不进入任何共享缓存。
      </div>
    </div>
  );
}

const hdrBtn = { width: 26, height: 26, border: "none", borderRadius: radius.sm, background: "transparent", color: color.sub2, display: "flex", alignItems: "center", justifyContent: "center" } as const;
const toolBtn = { height: 26, padding: "0 10px", borderRadius: radius.sm, border: `1px solid ${color.border2}`, background: "#fff", color: color.ink3, fontSize: 11.5, display: "inline-flex", alignItems: "center" } as const;
