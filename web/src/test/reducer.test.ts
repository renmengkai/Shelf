import { describe, it, expect } from "vitest";
import { reducer, initialState, selectedFile, downloadableBy, type State } from "../store/store";

function apply(actions: Parameters<typeof reducer>[1][], s0: State = initialState()): State {
  return actions.reduce((s, a) => reducer(s, a), s0);
}

describe("store reducer 行为", () => {
  it("切到 public 视角 → 落公开直链屏", () => {
    const s = reducer(initialState(), { t: "role", v: "public" });
    expect(s.role).toBe("public");
    expect(s.screen).toBe("public");
  });

  it("发布确认门禁:非 PUBLIC 不生效,PUBLIC 才发布", () => {
    let s = apply([
      { t: "openPublish", id: "n_arch" },
      { t: "publishConfirm", v: "nope" },
      { t: "doPublish" },
    ]);
    expect(s.db.files.find((f) => f.id === "n_arch")!.publicMode).toBe("none");

    s = apply([{ t: "publishConfirm", v: "PUBLIC" }, { t: "doPublish" }], s);
    expect(s.db.files.find((f) => f.id === "n_arch")!.publicMode).toBe("pinned");
    expect(s.publish.stage).toBe("done");
  });

  it("删除确认门禁:错词不删,DELETE 才删", () => {
    let s = apply([{ t: "openConfirm", kind: "delete", id: "n_matrix" }, { t: "confirmWord", v: "x" }, { t: "doConfirm" }]);
    expect(s.db.files.some((f) => f.id === "n_matrix")).toBe(true);
    s = apply([{ t: "confirmWord", v: "DELETE" }, { t: "doConfirm" }], s);
    expect(s.db.files.some((f) => f.id === "n_matrix")).toBe(false);
  });

  it("删除文件名亦可作确认词", () => {
    const s = apply([
      { t: "openConfirm", kind: "delete", id: "n_matrix" },
      { t: "confirmWord", v: "路由权限矩阵.csv" },
      { t: "doConfirm" },
    ]);
    expect(s.db.files.some((f) => f.id === "n_matrix")).toBe(false);
  });

  it("toggleAllowDl:reviewer 视角下切换 per-node 下载许可即时生效", () => {
    let s = reducer(initialState(), { t: "role", v: "reviewer" });
    const n = () => s.db.files.find((f) => f.id === "n_arch")!;
    expect(downloadableBy(s, n())).toBe(false); // admin 才有该动作,但许可字段生效与角色无关
    // 直接置位(模拟 admin 操作后 reviewer 生效)
    s = reducer(s, { t: "toggleAllowDl", id: "n_arch" });
    expect(downloadableBy(s, n())).toBe(true);
  });

  it("选择文件与关闭预览", () => {
    let s = reducer(initialState(), { t: "selectFile", id: "n_broken" });
    expect(selectedFile(s)!.previewStatus).toBe("failed");
    s = reducer(s, { t: "closePreview" });
    expect(s.selectedFileId).toBeNull();
  });

  it("新建文件夹落库", () => {
    const before = initialState().db.folders.length;
    const s = apply([{ t: "startNewFolder" }, { t: "newFolderInput", v: "验收材料" }, { t: "commitNewFolder" }]);
    expect(s.db.folders.length).toBe(before + 1);
    expect(s.db.folders.some((f) => f.name === "验收材料")).toBe(true);
  });

  it("删除文件夹确认门禁:删除子树和其中的文件", () => {
    let s = apply([
      { t: "selectFolder", id: "f_arch" },
      { t: "openConfirm", kind: "deleteFolder", id: "f_deliver" },
      { t: "confirmWord", v: "x" },
      { t: "doConfirm" },
    ]);
    expect(s.db.folders.some((f) => f.id === "f_deliver")).toBe(true);

    s = apply([{ t: "confirmWord", v: "DELETE" }, { t: "doConfirm" }], s);
    expect(s.db.folders.some((f) => f.id === "f_deliver" || f.id === "f_arch")).toBe(false);
    expect(s.db.files.some((f) => f.folderId === "f_deliver" || f.folderId === "f_arch")).toBe(false);
    expect(s.currentFolderId).toBe("f_root");
  });
});
