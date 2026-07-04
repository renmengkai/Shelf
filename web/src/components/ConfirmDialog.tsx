import { Modal } from "./Modal";
import { useStore, type ConfirmKind } from "../store/store";
import { color, radius } from "../theme/tokens";

const COPY: Record<
  ConfirmKind,
  { title: string; body: string; word: string; hint: string; danger: boolean }
> = {
  delete: {
    title: "删除文件",
    body: "删除后文件将从列表移除;若为公开文件,公开链接会立即失效(自动撤销)。此动作需显式确认。",
    word: "DELETE",
    hint: "键入 DELETE 或文件名以确认",
    danger: true,
  },
  deleteFolder: {
    title: "删除文件夹",
    body: "删除后该文件夹、子文件夹和其中的文件都会从列表移除;公开文件链接会立即失效。此动作需显式确认。",
    word: "DELETE",
    hint: "键入 DELETE 或文件夹名以确认",
    danger: true,
  },
  replace: {
    title: "替换内容",
    body: "替换会生成新版本(旧版本仍可追溯)。已发布的固定版本链接不受影响,直到你重新发布。",
    word: "REPLACE",
    hint: "键入 REPLACE 以确认",
    danger: false,
  },
  adminInvite: {
    title: "创建管理员邀请",
    body: "该邀请可将持有人提升为管理员,拥有全部治理权限。请仅发给可信任的人。",
    word: "ADMIN",
    hint: "键入 ADMIN 以确认",
    danger: true,
  },
  purge: {
    title: "彻底清除(down --purge)",
    body: "将删除隧道/DNS 并清除本地数据。此动作不可恢复。",
    word: "PURGE",
    hint: "键入 PURGE 以确认",
    danger: true,
  },
};

export function ConfirmDialog() {
  const { s, d } = useStore();
  if (!s.confirm.open) return null;
  const c = COPY[s.confirm.kind];
  const node = s.confirm.nodeId
    ? s.db.files.find((f) => f.id === s.confirm.nodeId)
    : null;
  const folder = s.confirm.nodeId
    ? s.db.folders.find((f) => f.id === s.confirm.nodeId)
    : null;
  const targetName = node?.name ?? folder?.name ?? "";
  const okWord = s.confirm.word === c.word || (!!targetName && s.confirm.word === targetName);

  return (
    <Modal onClose={() => d({ t: "closeConfirm" })} labelledBy="confirm-title">
      <div id="confirm-title" style={{ fontSize: 15, fontWeight: 650, color: c.danger ? color.danger : color.ink }}>
        {c.title}
      </div>
      {targetName && (
        <div style={{ marginTop: 4, fontSize: 12, color: color.muted, fontFamily: "inherit" }}>
          {targetName}
        </div>
      )}
      <div style={{ marginTop: 10, fontSize: 12.5, color: color.sub2, lineHeight: 1.7 }}>{c.body}</div>
      <div style={{ marginTop: 14, fontSize: 11.5, color: color.muted2 }}>{c.hint}</div>
      <input
        autoFocus
        value={s.confirm.word}
        onChange={(e) => d({ t: "confirmWord", v: e.target.value })}
        placeholder={c.word}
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
          onClick={() => d({ t: "closeConfirm" })}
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
        <button
          disabled={!okWord}
          onClick={() => d({ t: "doConfirm" })}
          style={{
            height: 32,
            padding: "0 16px",
            borderRadius: radius.md,
            border: "none",
            background: okWord ? (c.danger ? color.danger : color.brand) : "#D8DAD3",
            color: "#fff",
            fontSize: 12.5,
            fontWeight: 500,
            cursor: okWord ? "pointer" : "not-allowed",
          }}
        >
          确认{c.danger ? "删除" : ""}
        </button>
      </div>
    </Modal>
  );
}
