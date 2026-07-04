import { Modal } from "./Modal";
import { useStore } from "../store/store";
import { color, radius } from "../theme/tokens";
import type { PublicMode } from "../mock/types";

function ModeCard({
  active,
  title,
  desc,
  onClick,
}: {
  active: boolean;
  title: string;
  desc: string;
  onClick: () => void;
}) {
  return (
    <button
      onClick={onClick}
      style={{
        flex: 1,
        textAlign: "left",
        padding: "10px 12px",
        borderRadius: radius.lg,
        border: `1px solid ${active ? color.brand : color.border2}`,
        background: active ? color.brandTint : "#fff",
        cursor: "pointer",
      }}
    >
      <div style={{ fontSize: 13, fontWeight: 600, color: active ? color.brandText : color.ink2 }}>
        {title}
      </div>
      <div style={{ marginTop: 3, fontSize: 11, color: color.muted, lineHeight: 1.6 }}>{desc}</div>
    </button>
  );
}

export function PublishPanel() {
  const { s, d } = useStore();
  if (!s.publish.open || !s.publish.nodeId) return null;
  const n = s.db.files.find((f) => f.id === s.publish.nodeId);
  if (!n) return null;
  const link = s.live
    ? s.publishUrl || (n.publish?.slug ? `${window.location.origin}/p/${n.publish.slug}` : "")
    : `https://shelf.example.com/p/${n.publish?.slug ?? "sh-" + n.id.slice(2)}`;

  return (
    <Modal onClose={() => d({ t: "closePublish" })} width={460} labelledBy="pub-title">
      <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
        <div id="pub-title" style={{ fontSize: 15, fontWeight: 650, color: color.ink }}>
          发布 · {n.name}
        </div>
        <span style={{ flex: 1 }} />
        <button
          onClick={() => d({ t: "closePublish" })}
          style={{ border: "none", background: "transparent", color: color.sub2, fontSize: 15 }}
        >
          ✕
        </button>
      </div>

      <div
        style={{
          marginTop: 10,
          fontSize: 11,
          color: color.muted,
          fontFamily: "ui-monospace,Menlo,monospace",
        }}
      >
        当前版本 {n.versionId}
      </div>

      {s.publish.stage === "cfg" && (
        <>
          <div style={{ marginTop: 14, display: "flex", gap: 8 }}>
            <ModeCard
              active={s.publish.mode === "pinned"}
              title="固定版本 pinned"
              desc="查阅人始终看到此版本,可追溯(默认)"
              onClick={() => d({ t: "publishMode", v: "pinned" as Exclude<PublicMode, "none"> })}
            />
            <ModeCard
              active={s.publish.mode === "latest"}
              title="最新版本 latest"
              desc="链接始终指向最新版本"
              onClick={() => d({ t: "publishMode", v: "latest" as Exclude<PublicMode, "none"> })}
            />
          </div>
          <div style={{ marginTop: 14, fontSize: 11.5, color: color.muted2 }}>
            键入 <b style={{ color: color.ink3 }}>PUBLIC</b> 以确认公开(此文件将可通过公开链接读取)
          </div>
          <input
            autoFocus
            value={s.publish.confirmWord}
            onChange={(e) => d({ t: "publishConfirm", v: e.target.value })}
            placeholder="PUBLIC"
            style={{
              marginTop: 6,
              width: "100%",
              height: 34,
              border: `1px solid ${color.border2}`,
              borderRadius: radius.md,
              padding: "0 10px",
              fontSize: 13,
              outline: "none",
              background: "#F7F7F4",
            }}
          />
          <div style={{ marginTop: 16, display: "flex", justifyContent: "flex-end", gap: 8 }}>
            <button
              onClick={() => d({ t: "closePublish" })}
              className="ghost-btn hoverable"
              style={ghost}
            >
              取消
            </button>
            <button
              disabled={s.publish.confirmWord !== "PUBLIC"}
              onClick={() => d({ t: "doPublish" })}
              style={{
                ...primary,
                background: s.publish.confirmWord === "PUBLIC" ? color.brand : "#D8DAD3",
                cursor: s.publish.confirmWord === "PUBLIC" ? "pointer" : "not-allowed",
              }}
            >
              发布
            </button>
          </div>
        </>
      )}

      {s.publish.stage === "done" && n.publish && (
        <>
          <div
            style={{
              marginTop: 14,
              padding: "12px 14px",
              borderRadius: radius.lg,
              background: color.brandTint,
              border: `1px solid ${color.brandBorder}`,
            }}
          >
            <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
              <span
                style={{
                  height: 18,
                  display: "inline-flex",
                  alignItems: "center",
                  padding: "0 8px",
                  borderRadius: 9,
                  background: color.brand,
                  color: "#fff",
                  fontSize: 10.5,
                  fontWeight: 600,
                }}
              >
                公开
              </span>
              <span style={{ fontSize: 11.5, color: color.brandMeta }}>
                {n.publish.mode === "pinned" ? "固定版本" : "最新版本"} · {n.publish.versionId}
              </span>
            </div>
            <div
              style={{
                marginTop: 8,
                display: "flex",
                alignItems: "center",
                gap: 8,
              }}
            >
              <span
                style={{
                  flex: 1,
                  minWidth: 0,
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                  whiteSpace: "nowrap",
                  fontFamily: "ui-monospace,Menlo,monospace",
                  fontSize: 11,
                  color: color.brandText,
                }}
              >
                {link}
              </span>
              <button
                onClick={() => d({ t: "copy", text: link, note: "已复制公开链接" })}
                style={{
                  height: 24,
                  padding: "0 10px",
                  borderRadius: radius.sm,
                  border: "none",
                  background: color.brand,
                  color: "#fff",
                  fontSize: 11,
                }}
              >
                复制
              </button>
            </div>
            <div style={{ marginTop: 8, fontSize: 10.5, color: color.brandMeta, lineHeight: 1.7 }}>
              发布人 {n.publish.publishedBy} · {n.publish.publishedAt}
            </div>
          </div>
          <div style={{ marginTop: 16, display: "flex", justifyContent: "space-between", gap: 8 }}>
            <button onClick={() => d({ t: "openRevoke" })} style={{ ...ghost, color: color.danger, borderColor: "#E7C9C2" }}>
              撤销公开
            </button>
            <button onClick={() => d({ t: "closePublish" })} style={primary}>
              完成
            </button>
          </div>
        </>
      )}

      {s.publish.stage === "revoke" && (
        <>
          <div style={{ marginTop: 14, fontSize: 12.5, color: color.sub2, lineHeight: 1.7 }}>
            撤销后<b>旧公开链接立即失效</b>,已打开的预览也会同时失效。确定撤销?
          </div>
          <div style={{ marginTop: 16, display: "flex", justifyContent: "flex-end", gap: 8 }}>
            <button onClick={() => d({ t: "openPublish", id: n.id })} style={ghost}>
              返回
            </button>
            <button
              onClick={() => d({ t: "doUnpublish" })}
              style={{ ...primary, background: color.danger }}
            >
              确认撤销
            </button>
          </div>
        </>
      )}
    </Modal>
  );
}

const ghost = {
  height: 32,
  padding: "0 14px",
  borderRadius: radius.md,
  border: `1px solid ${color.borderInput}`,
  background: "#fff",
  fontSize: 12.5,
  color: color.ink3,
} as const;

const primary = {
  height: 32,
  padding: "0 16px",
  borderRadius: radius.md,
  border: "none",
  background: color.brand,
  color: "#fff",
  fontSize: 12.5,
  fontWeight: 500,
} as const;
