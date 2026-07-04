import { Modal } from "./Modal";
import { useStore } from "../store/store";
import { color, radius } from "../theme/tokens";
import { FolderIcon } from "./icons";

export function MoveModal() {
  const { s, d } = useStore();
  if (!s.move.open || !s.move.nodeId) return null;
  const n = s.db.files.find((f) => f.id === s.move.nodeId);

  return (
    <Modal onClose={() => d({ t: "closeMove" })} width={400} labelledBy="mv-title">
      <div id="mv-title" style={{ fontSize: 15, fontWeight: 650 }}>
        移动到…
      </div>
      {n && (
        <div style={{ marginTop: 4, fontSize: 12, color: color.muted }}>{n.name}</div>
      )}
      <div
        style={{
          marginTop: 12,
          maxHeight: 260,
          overflowY: "auto",
          border: `1px solid ${color.line2}`,
          borderRadius: radius.lg,
          padding: 4,
        }}
      >
        {s.db.folders
          .filter((f) => f.parentId !== null)
          .map((f) => {
            const active = n?.folderId === f.id;
            return (
              <button
                key={f.id}
                onClick={() => d({ t: "doMove", folderId: f.id })}
                className="tint-hover"
                style={{
                  width: "100%",
                  display: "flex",
                  alignItems: "center",
                  gap: 8,
                  padding: "8px 10px",
                  borderRadius: radius.sm,
                  border: "none",
                  background: active ? color.brandTint : "transparent",
                  textAlign: "left",
                  fontSize: 12.5,
                  color: color.ink2,
                }}
              >
                <FolderIcon />
                <span style={{ flex: 1 }}>{f.name}</span>
                {active && <span style={{ fontSize: 11, color: color.brandText }}>当前</span>}
              </button>
            );
          })}
      </div>
      <div style={{ marginTop: 14, display: "flex", justifyContent: "flex-end" }}>
        <button
          onClick={() => d({ t: "closeMove" })}
          className="ghost-btn hoverable"
          style={{
            height: 32,
            padding: "0 14px",
            borderRadius: radius.md,
            border: `1px solid ${color.borderInput}`,
            background: "#fff",
            fontSize: 12.5,
            color: color.ink3,
          }}
        >
          取消
        </button>
      </div>
    </Modal>
  );
}
