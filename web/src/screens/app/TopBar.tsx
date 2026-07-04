import { useStore, isAdmin } from "../../store/store";
import { APP_NAME, APP_INITIAL } from "../../brand";
import { color, radius } from "../../theme/tokens";
import { crumbs } from "./derive";
import { RolePill } from "../../components/Badge";
import { SearchIcon, UploadIcon } from "../../components/icons";

export function TopBar() {
  const { s, d } = useStore();
  const chain = crumbs(s);
  const admin = isAdmin(s);

  return (
    <div
      style={{
        height: 52,
        flex: "none",
        display: "flex",
        alignItems: "center",
        gap: 12,
        padding: "0 14px",
        background: color.panel,
        borderBottom: `1px solid ${color.line}`,
      }}
    >
      <button
        onClick={() => d({ t: "toggleTree" })}
        title="折叠文件夹树"
        className="soft-hover hoverable"
        style={iconBtn}
      >
        <svg width="15" height="15" viewBox="0 0 15 15" fill="none">
          <rect x="1" y="1.5" width="13" height="12" rx="2.5" stroke={color.sub2} strokeWidth="1.2" />
          <line x1="5.5" y1="1.5" x2="5.5" y2="13.5" stroke={color.sub2} strokeWidth="1.2" />
        </svg>
      </button>

      <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
        <div
          style={{
            width: 24,
            height: 24,
            borderRadius: 6,
            background: color.brand,
            color: "#fff",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            fontSize: 12,
            fontWeight: 700,
          }}
        >
          {APP_INITIAL}
        </div>
        <span style={{ fontSize: 13.5, fontWeight: 600, letterSpacing: ".01em" }}>{APP_NAME}</span>
      </div>

      <div style={{ width: 1, height: 18, background: "#E5E5E0" }} />

      <div style={{ display: "flex", alignItems: "center", gap: 2, minWidth: 0 }}>
        {chain.map((c, i) => (
          <span key={c.id} style={{ display: "flex", alignItems: "center" }}>
            {i > 0 && <span style={{ color: "#B7BCB3", padding: "0 3px", fontSize: 12 }}>/</span>}
            <span
              onClick={() => d({ t: "selectFolder", id: c.id })}
              className="menu-hover"
              style={{
                fontSize: 12.5,
                color: i === chain.length - 1 ? color.ink2 : color.muted,
                fontWeight: i === chain.length - 1 ? 600 : 400,
                cursor: "pointer",
                padding: "3px 5px",
                borderRadius: radius.xs,
                whiteSpace: "nowrap",
              }}
            >
              {c.name}
            </span>
          </span>
        ))}
      </div>

      <div style={{ flex: 1 }} />

      <div style={{ position: "relative", display: "flex", alignItems: "center" }}>
        <span style={{ position: "absolute", left: 9, display: "flex" }}>
          <SearchIcon />
        </span>
        <input
          value={s.searchQ}
          onChange={(e) => d({ t: "search", v: e.target.value })}
          placeholder="搜索文件…"
          style={{
            height: 30,
            width: 210,
            border: `1px solid ${color.border2}`,
            borderRadius: radius.md,
            background: "#F7F7F4",
            padding: "0 10px 0 28px",
            fontSize: 12.5,
            color: color.ink,
            outline: "none",
          }}
        />
      </div>

      {admin && (
        <>
          <button onClick={() => d({ t: "startNewFolder" })} className="ghost-btn hoverable" style={secBtn}>
            ＋ 新建文件夹
          </button>
          <button
            onClick={() => d({ t: "createInvite", admin: false })}
            className="ghost-btn hoverable"
            style={secBtn}
          >
            邀请查阅人
          </button>
          <button onClick={() => d({ t: "openConfirm", kind: "adminInvite" })} className="ghost-btn hoverable" style={secBtn}>
            邀请管理员
          </button>
          <button onClick={() => d({ t: "openUpload" })} className="brand-btn hoverable" style={priBtn}>
            <UploadIcon />
            上传
          </button>
        </>
      )}

      <RolePill role={s.me?.role ?? s.role} />
      <div
        title={s.live ? `${s.me?.email ?? ""} · 点击退出登录` : "林知远"}
        onClick={() => s.live && d({ t: "authLogout" })}
        className={s.live ? "hoverable" : undefined}
        style={{
          width: 27,
          height: 27,
          borderRadius: "50%",
          background: "#DCE4E1",
          color: "#31564F",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          fontSize: 12,
          fontWeight: 600,
          flex: "none",
          cursor: s.live ? "pointer" : "default",
        }}
      >
        {s.me ? s.me.email.slice(0, 1).toUpperCase() : "林"}
      </div>
    </div>
  );
}

const iconBtn = {
  width: 28,
  height: 28,
  border: "none",
  borderRadius: radius.sm,
  background: "transparent",
  display: "flex",
  alignItems: "center",
  justifyContent: "center",
  color: color.sub2,
} as const;

const secBtn = {
  height: 30,
  padding: "0 12px",
  borderRadius: radius.md,
  border: `1px solid ${color.borderInput}`,
  background: "#fff",
  color: color.ink3,
  fontSize: 12.5,
  display: "inline-flex",
  alignItems: "center",
  gap: 6,
  whiteSpace: "nowrap",
} as const;

const priBtn = {
  height: 30,
  padding: "0 14px",
  borderRadius: radius.md,
  border: `1px solid ${color.brand}`,
  background: color.brand,
  color: "#fff",
  fontSize: 12.5,
  fontWeight: 500,
  display: "inline-flex",
  alignItems: "center",
  gap: 6,
  whiteSpace: "nowrap",
} as const;
