import { useStore, isAdmin } from "../../store/store";
import { color, radius } from "../../theme/tokens";
import { buildTree } from "./derive";
import { ChevronIcon, FolderIcon } from "../../components/icons";

export function FolderTree() {
  const { s, d } = useStore();
  const rows = buildTree(s);
  const admin = isAdmin(s);

  return (
    <div style={{ width: 230, height: "100%", display: "flex", flexDirection: "column", padding: "12px 0 8px" }}>
      <div style={{ padding: "0 18px 8px", fontSize: 11, color: color.muted2, letterSpacing: ".08em" }}>文件夹</div>
      <div style={{ flex: 1, overflowY: "auto", padding: "0 8px" }}>
        {rows.map((r) => {
          const active = s.currentFolderId === r.folder.id;
          return (
            <div
              key={r.folder.id}
              onClick={() => d({ t: "selectFolder", id: r.folder.id })}
              className="tint-hover hoverable"
              style={{
                display: "flex",
                alignItems: "center",
                gap: 5,
                padding: `5px 8px 5px ${8 + r.depth * 14}px`,
                borderRadius: radius.md,
                background: active ? color.brandTint : "transparent",
                color: active ? color.brandText : color.ink2,
                fontWeight: active ? 600 : 400,
                cursor: "pointer",
                marginBottom: 1,
              }}
            >
              <span
                onClick={(e) => {
                  e.stopPropagation();
                  d({ t: "toggleExpand", id: r.folder.id });
                }}
                style={{
                  width: 14,
                  height: 14,
                  flex: "none",
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "center",
                  visibility: r.hasChildren ? "visible" : "hidden",
                  transform: r.expanded ? "rotate(90deg)" : "none",
                  transition: "transform .15s",
                }}
              >
                <ChevronIcon />
              </span>
              <FolderIcon
                c={active ? color.brand : "#8A9088"}
                fill={active ? color.brandTint : "#F1F2ED"}
              />
              <span
                style={{
                  flex: 1,
                  minWidth: 0,
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                  whiteSpace: "nowrap",
                  fontSize: 12.5,
                }}
              >
                {r.folder.name}
              </span>
              <span style={{ fontSize: 11, color: "#A9AEA5" }}>{r.fileCount || ""}</span>
              {admin && r.folder.parentId !== null && (
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    d({ t: "openConfirm", kind: "deleteFolder", id: r.folder.id });
                  }}
                  title="删除文件夹"
                  className="danger-hover"
                  style={{
                    width: 18,
                    height: 18,
                    border: "none",
                    borderRadius: radius.xs,
                    background: "transparent",
                    color: color.faint2,
                    lineHeight: "18px",
                    padding: 0,
                  }}
                >
                  ×
                </button>
              )}
            </div>
          );
        })}

        {s.newFolderOpen && (
          <div style={{ display: "flex", alignItems: "center", gap: 6, padding: "5px 8px 5px 27px" }}>
            <FolderIcon c={color.brand} fill={color.brandTint} />
            <input
              autoFocus
              value={s.newFolderVal}
              onChange={(e) => d({ t: "newFolderInput", v: e.target.value })}
              onKeyDown={(e) => {
                if (e.key === "Enter") d({ t: "commitNewFolder" });
                if (e.key === "Escape") d({ t: "commitNewFolder" });
              }}
              onBlur={() => d({ t: "commitNewFolder" })}
              placeholder="文件夹名称"
              style={{
                flex: 1,
                minWidth: 0,
                height: 24,
                border: `1px solid ${color.brand}`,
                borderRadius: radius.xs,
                padding: "0 6px",
                fontSize: 12,
                outline: "none",
                background: "#fff",
              }}
            />
          </div>
        )}
      </div>

      {admin && (
        <div style={{ padding: "8px 12px 2px", borderTop: `1px solid ${color.line4}` }}>
          <button
            onClick={() => d({ t: "startNewFolder" })}
            className="tint-hover hoverable"
            style={{
              width: "100%",
              height: 28,
              border: "none",
              borderRadius: radius.sm,
              background: "transparent",
              color: color.sub2,
              fontSize: 12,
              textAlign: "left",
              padding: "0 8px",
            }}
          >
            ＋ 新建文件夹
          </button>
        </div>
      )}
    </div>
  );
}
