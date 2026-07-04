import {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useReducer,
  type Dispatch,
  type ReactNode,
} from "react";
import { api, canDownload, freshDb, type Db, type Session } from "../mock/api";
import type {
  DeployMode,
  FileNode,
  Folder,
  NormalizedType,
  PreviewStatus,
  PublicMode,
  Role,
} from "../mock/types";
import { LIVE, boot, liveDispatch } from "../api/live";

export type Screen = "login" | "app" | "public";
export type Viewport = "desktop" | "mobile";
// 邮箱 + 密码 + magic-link 邮件验证(SDD v1.3,已移除微信)
// login  回访:邮箱+密码 · register 邀请落地:输入邮箱 · sent 邮件已发
// setpw  magic 链接:设置两次密码 · open 敞开只读 · invalid 邀请/链接失效 · unauth 不在名单
export type LoginVariant =
  | "login"
  | "register"
  | "sent"
  | "setpw"
  | "open"
  | "invalid"
  | "unauth";
export type ListState = "normal" | "loading" | "empty" | "error" | "forbidden";
export type ConfirmKind = "delete" | "deleteFolder" | "replace" | "adminInvite" | "purge";

export interface PublishDlg {
  open: boolean;
  nodeId: string | null;
  stage: "cfg" | "done" | "revoke";
  mode: Exclude<PublicMode, "none">;
  confirmWord: string;
}
export interface UploadDlg {
  open: boolean;
  stage: "idle" | "loading" | "converting" | "done";
}
export interface ConfirmDlg {
  open: boolean;
  kind: ConfirmKind;
  nodeId: string | null;
  word: string;
}
export interface MoveDlg {
  open: boolean;
  nodeId: string | null;
}
export interface Toast {
  on: boolean;
  text: string;
  action?: string;
}
// live 预览网关结果(GET /api/nodes/{id}/preview)
export interface LivePreview {
  nodeId: string;
  status: "loading" | PreviewStatus;
  sbxUrl?: string;
}
// live 公开直链壳(GET /p/{slug})
export interface PublicView {
  state: "loading" | "ready" | "gone";
  name?: string;
  type?: NormalizedType;
  previewStatus?: string;
  sbxUrl?: string;
  mode?: string;
}

export interface State {
  db: Db;
  screen: Screen;
  role: Role;
  mode: DeployMode;
  openReadonly: boolean;
  viewport: Viewport;
  loginVariant: LoginVariant;
  authEmail: string;
  authPw1: string;
  authPw2: string;
  listState: ListState;

  currentFolderId: string;
  selectedFileId: string | null;
  treeCollapsed: boolean;
  previewWide: boolean;
  watermark: boolean;
  treeExpanded: Record<string, boolean>;

  searchQ: string;
  renameId: string | null;
  renameVal: string;
  newFolderOpen: boolean;
  newFolderVal: string;
  rowMenuId: string | null;

  publish: PublishDlg;
  upload: UploadDlg;
  confirm: ConfirmDlg;
  move: MoveDlg;
  toast: Toast;

  // 移动端浮层
  mobTreeDrawer: boolean;
  mobFileMenuId: string | null;
  mobActions: boolean;
  // public 直链态
  publicSlug: string | null;
  publicState: "exists" | "gone";

  // ── live(真实后端)──
  live: boolean;
  boot: "loading" | "ready";
  me: { email: string; role: "admin" | "reviewer" } | null;
  authBusy: boolean;
  authError: string;
  inviteToken: string;
  magicToken: string;
  preview: LivePreview | null;
  publicView: PublicView | null;
  uploadReplaceId: string | null;
  uploadError: string;
  publishUrl: string;
}

export function initialState(live = LIVE): State {
  return {
    db: live ? { ...freshDb("tunnel"), folders: [], files: [] } : freshDb("tunnel"),
    screen: "app",
    role: "admin",
    mode: "tunnel",
    openReadonly: false,
    viewport: "desktop",
    loginVariant: "login",
    authEmail: "",
    authPw1: "",
    authPw2: "",
    listState: "normal",
    currentFolderId: live ? "" : "f_arch",
    selectedFileId: live ? null : "n_readme",
    treeCollapsed: false,
    previewWide: false,
    watermark: false,
    treeExpanded: live ? {} : { f_root: true, f_deliver: true },
    searchQ: "",
    renameId: null,
    renameVal: "",
    newFolderOpen: false,
    newFolderVal: "",
    rowMenuId: null,
    publish: { open: false, nodeId: null, stage: "cfg", mode: "pinned", confirmWord: "" },
    upload: { open: false, stage: "idle" },
    confirm: { open: false, kind: "delete", nodeId: null, word: "" },
    move: { open: false, nodeId: null },
    toast: { on: false, text: "" },
    mobTreeDrawer: false,
    mobFileMenuId: null,
    mobActions: false,
    publicSlug: live ? null : "sh-deliver-notes",
    publicState: "exists",

    live,
    boot: live ? "loading" : "ready",
    me: null,
    authBusy: false,
    authError: "",
    inviteToken: "",
    magicToken: "",
    preview: null,
    publicView: null,
    uploadReplaceId: null,
    uploadError: "",
    publishUrl: "",
  };
}

export type Action =
  | { t: "role"; v: Role }
  | { t: "mode"; v: DeployMode }
  | { t: "viewport"; v: Viewport }
  | { t: "screen"; v: Screen }
  | { t: "loginVariant"; v: LoginVariant }
  | { t: "authInput"; field: "email" | "pw1" | "pw2"; v: string }
  | { t: "listState"; v: ListState }
  | { t: "openReadonly"; v: boolean }
  | { t: "toggleTree" }
  | { t: "toggleWide" }
  | { t: "toggleWatermark" }
  | { t: "toggleExpand"; id: string }
  | { t: "selectFolder"; id: string }
  | { t: "selectFile"; id: string | null }
  | { t: "closePreview" }
  | { t: "search"; v: string }
  | { t: "startNewFolder" }
  | { t: "newFolderInput"; v: string }
  | { t: "commitNewFolder" }
  | { t: "startRename"; id: string }
  | { t: "renameInput"; v: string }
  | { t: "commitRename" }
  | { t: "rowMenu"; id: string | null }
  | { t: "openUpload" }
  | { t: "uploadStage"; v: UploadDlg["stage"] }
  | { t: "closeUpload" }
  | { t: "openPublish"; id: string }
  | { t: "publishMode"; v: Exclude<PublicMode, "none"> }
  | { t: "publishConfirm"; v: string }
  | { t: "doPublish" }
  | { t: "openRevoke" }
  | { t: "doUnpublish" }
  | { t: "closePublish" }
  | { t: "openConfirm"; kind: ConfirmKind; id?: string }
  | { t: "confirmWord"; v: string }
  | { t: "doConfirm" }
  | { t: "closeConfirm" }
  | { t: "openMove"; id: string }
  | { t: "doMove"; folderId: string }
  | { t: "closeMove" }
  | { t: "toast"; text: string; action?: string }
  | { t: "clearToast" }
  | { t: "mobTree"; v: boolean }
  | { t: "mobFileMenu"; id: string | null }
  | { t: "mobActions"; v: boolean }
  | { t: "closeMenus" }
  | { t: "publicState"; v: "exists" | "gone" }
  | { t: "toggleAllowDl"; id: string }
  // ── 语义动作(mock:reducer 原型语义;live:效果层拦截走真实后端)──
  | { t: "authLogin" }
  | { t: "authRegister" }
  | { t: "authSetPw" }
  | { t: "authLogout" }
  | { t: "download"; id: string }
  | { t: "copy"; text: string; note?: string }
  | { t: "createInvite"; admin: boolean }
  | { t: "uploadFile"; file: File }
  // ── live 纯回写动作 ──
  | { t: "bootReady" }
  | { t: "meLoaded"; me: State["me"] }
  | { t: "srvTree"; folders: Folder[] }
  | { t: "srvNodes"; folderId: string; files: FileNode[] }
  | { t: "srvNode"; node: FileNode }
  | { t: "srvRemoveNode"; id: string }
  | { t: "srvRemoveFolder"; id: string }
  | { t: "authBusy"; v: boolean }
  | { t: "authError"; v: string }
  | { t: "setTokens"; invite?: string; magic?: string }
  | { t: "previewLoaded"; p: LivePreview | null }
  | { t: "publicLoaded"; v: PublicView }
  | { t: "publishDone"; nodeId: string; publicUrl: string }
  | { t: "uploadReplace"; id: string | null }
  | { t: "uploadError"; v: string }
  | { t: "closeNewFolderInput" }
  | { t: "renameClosed" };

export function session(s: State): Session {
  return {
    role: s.role,
    authed: s.role === "admin" || s.role === "reviewer",
    openReadonly: s.openReadonly,
  };
}

export function reducer(s: State, a: Action): State {
  switch (a.t) {
    case "role": {
      // public 视角 → 落到公开直链屏
      if (a.v === "public") return { ...s, role: "public", screen: "public" };
      return { ...s, role: a.v, screen: s.screen === "public" ? "app" : s.screen };
    }
    case "mode":
      return { ...s, mode: a.v, db: { ...s.db, mode: a.v } };
    case "viewport":
      return { ...s, viewport: a.v, mobTreeDrawer: false, mobActions: false };
    case "screen":
      return { ...s, screen: a.v };
    case "loginVariant":
      return { ...s, loginVariant: a.v, screen: "login" };
    case "authInput":
      return {
        ...s,
        authEmail: a.field === "email" ? a.v : s.authEmail,
        authPw1: a.field === "pw1" ? a.v : s.authPw1,
        authPw2: a.field === "pw2" ? a.v : s.authPw2,
      };
    case "listState":
      return { ...s, listState: a.v };
    case "openReadonly":
      return { ...s, openReadonly: a.v };
    case "toggleTree":
      return { ...s, treeCollapsed: !s.treeCollapsed };
    case "toggleWide":
      return { ...s, previewWide: !s.previewWide };
    case "toggleWatermark":
      return { ...s, watermark: !s.watermark };
    case "toggleExpand":
      return {
        ...s,
        treeExpanded: { ...s.treeExpanded, [a.id]: !s.treeExpanded[a.id] },
      };
    case "selectFolder":
      return { ...s, currentFolderId: a.id, mobTreeDrawer: false };
    case "selectFile":
      return { ...s, selectedFileId: a.id, rowMenuId: null, mobFileMenuId: null };
    case "closePreview":
      return { ...s, selectedFileId: null, previewWide: false };
    case "search":
      return { ...s, searchQ: a.v };
    case "startNewFolder":
      return { ...s, newFolderOpen: true, newFolderVal: "" };
    case "newFolderInput":
      return { ...s, newFolderVal: a.v };
    case "commitNewFolder": {
      const name = s.newFolderVal.trim();
      if (!name) return { ...s, newFolderOpen: false };
      const r = api.createFolder(s.db, session(s), s.currentFolderId, name);
      if (!r.ok) return { ...s, newFolderOpen: false, toast: notify(r.error) };
      return {
        ...s,
        newFolderOpen: false,
        newFolderVal: "",
        toast: notify("已创建文件夹「" + name + "」"),
      };
    }
    case "startRename": {
      const n = s.db.files.find((f) => f.id === a.id);
      return { ...s, renameId: a.id, renameVal: n?.name ?? "", rowMenuId: null };
    }
    case "renameInput":
      return { ...s, renameVal: a.v };
    case "commitRename": {
      if (!s.renameId) return s;
      const name = s.renameVal.trim();
      if (name) api.rename(s.db, session(s), s.renameId, name);
      return { ...s, renameId: null, toast: name ? notify("已重命名") : s.toast };
    }
    case "rowMenu":
      return { ...s, rowMenuId: a.id };
    case "openUpload":
      return { ...s, upload: { open: true, stage: "idle" }, uploadReplaceId: null, uploadError: "" };
    case "uploadStage":
      return { ...s, upload: { ...s.upload, stage: a.v } };
    case "closeUpload":
      return { ...s, upload: { open: false, stage: "idle" }, uploadReplaceId: null, uploadError: "" };
    case "openPublish": {
      const n = s.db.files.find((f) => f.id === a.id);
      const already = n && n.publicMode !== "none";
      return {
        ...s,
        rowMenuId: null,
        publish: {
          open: true,
          nodeId: a.id,
          stage: already ? "done" : "cfg",
          mode: (n?.publish?.mode as Exclude<PublicMode, "none">) ?? "pinned",
          confirmWord: "",
        },
      };
    }
    case "publishMode":
      return { ...s, publish: { ...s.publish, mode: a.v } };
    case "publishConfirm":
      return { ...s, publish: { ...s.publish, confirmWord: a.v } };
    case "doPublish": {
      if (!s.publish.nodeId || s.publish.confirmWord !== "PUBLIC") return s;
      api.publish(s.db, session(s), s.publish.nodeId, s.publish.mode);
      return {
        ...s,
        publish: { ...s.publish, stage: "done", confirmWord: "" },
        toast: notify("已发布公开链接"),
      };
    }
    case "openRevoke":
      return { ...s, publish: { ...s.publish, stage: "revoke", confirmWord: "" } };
    case "doUnpublish": {
      if (!s.publish.nodeId) return s;
      api.unpublish(s.db, session(s), s.publish.nodeId);
      return {
        ...s,
        publish: { ...s.publish, open: false },
        toast: notify("已撤销公开,旧链接立即失效"),
      };
    }
    case "closePublish":
      return { ...s, publish: { ...s.publish, open: false, confirmWord: "" } };
    case "openConfirm":
      return {
        ...s,
        rowMenuId: null,
        confirm: { open: true, kind: a.kind, nodeId: a.id ?? null, word: "" },
      };
    case "confirmWord":
      return { ...s, confirm: { ...s.confirm, word: a.v } };
    case "doConfirm": {
      const c = s.confirm;
      if (c.kind === "delete" && c.nodeId) {
        const n = s.db.files.find((f) => f.id === c.nodeId);
        const need = "DELETE";
        if (c.word !== need && c.word !== n?.name) return s;
        const r = api.remove(s.db, session(s), c.nodeId);
        const msg = r.ok && r.data.unpublished ? "已删除并自动撤销公开" : "已删除";
        return {
          ...s,
          confirm: { ...c, open: false },
          selectedFileId: s.selectedFileId === c.nodeId ? null : s.selectedFileId,
          toast: notify(msg),
        };
      }
      if (c.kind === "deleteFolder" && c.nodeId) {
        const f = s.db.folders.find((x) => x.id === c.nodeId);
        if (!f || f.parentId === null) return { ...s, confirm: { ...c, open: false } };
        if (c.word !== "DELETE" && c.word !== f.name) return s;
        const next = removeFolderFromState(s, c.nodeId);
        const r = api.deleteFolder(s.db, session(s), c.nodeId, true);
        if (!r.ok) return { ...s, confirm: { ...c, open: false }, toast: notify(r.error) };
        return {
          ...next,
          confirm: { ...c, open: false },
          toast: notify("已删除文件夹"),
        };
      }
      if (c.kind === "replace") {
        return {
          ...s,
          confirm: { ...c, open: false },
          upload: { open: true, stage: "loading" },
        };
      }
      return { ...s, confirm: { ...c, open: false }, toast: notify("已执行") };
    }
    case "closeConfirm":
      return { ...s, confirm: { ...s.confirm, open: false } };
    case "openMove":
      return { ...s, rowMenuId: null, move: { open: true, nodeId: a.id } };
    case "doMove": {
      if (s.move.nodeId) api.move(s.db, session(s), s.move.nodeId, a.folderId);
      return { ...s, move: { open: false, nodeId: null }, toast: notify("已移动") };
    }
    case "closeMove":
      return { ...s, move: { open: false, nodeId: null } };
    case "toast":
      return { ...s, toast: { on: true, text: a.text, action: a.action } };
    case "clearToast":
      return { ...s, toast: { ...s.toast, on: false } };
    case "mobTree":
      return { ...s, mobTreeDrawer: a.v };
    case "mobFileMenu":
      return { ...s, mobFileMenuId: a.id };
    case "mobActions":
      return { ...s, mobActions: a.v };
    case "closeMenus":
      return { ...s, rowMenuId: null, mobFileMenuId: null, mobActions: false };
    case "publicState":
      return { ...s, publicState: a.v };
    case "toggleAllowDl": {
      const n = s.db.files.find((f) => f.id === a.id);
      if (n) n.allowDownload = !(n.allowDownload ?? false);
      return {
        ...s,
        rowMenuId: null,
        toast: notify(n?.allowDownload ? "已允许下载" : "已禁止下载"),
      };
    }

    // ── 语义动作的 mock(原型演示)语义;live 模式由效果层拦截,不会走到这里 ──
    case "authLogin":
    case "authSetPw":
      return { ...s, screen: "app" };
    case "authRegister":
      return { ...s, loginVariant: "sent", screen: "login" };
    case "authLogout":
      return { ...s, screen: "login", loginVariant: "login" };
    case "download":
      return { ...s, toast: notify("开始下载") };
    case "copy":
      return { ...s, toast: notify(a.note ?? "已复制链接") };
    case "createInvite":
      return { ...s, toast: notify(a.admin ? "已创建管理员邀请" : "已创建查阅人邀请") };
    case "uploadFile":
      return s;

    // ── live 纯回写 ──
    case "bootReady":
      return { ...s, boot: "ready" };
    case "meLoaded":
      return {
        ...s,
        me: a.me,
        role: a.me?.role ?? s.role,
        screen: a.me ? "app" : "login",
        loginVariant: a.me ? s.loginVariant : "login",
        authBusy: false,
        authError: "",
        authPw1: "",
        authPw2: "",
      };
    case "srvTree": {
      const folders = a.folders;
      let cur = s.currentFolderId;
      if (!folders.some((f) => f.id === cur)) {
        cur = folders.find((f) => f.parentId === null)?.id ?? "";
      }
      const exp = { ...s.treeExpanded };
      for (const f of folders) if (f.parentId === null && exp[f.id] === undefined) exp[f.id] = true;
      return { ...s, db: { ...s.db, folders }, currentFolderId: cur, treeExpanded: exp };
    }
    case "srvNodes": {
      const files = s.db.files.filter((f) => f.folderId !== a.folderId).concat(a.files);
      return { ...s, db: { ...s.db, files }, listState: "normal" };
    }
    case "srvNode": {
      const files = s.db.files.some((f) => f.id === a.node.id)
        ? s.db.files.map((f) => (f.id === a.node.id ? a.node : f))
        : [...s.db.files, a.node];
      return { ...s, db: { ...s.db, files } };
    }
    case "srvRemoveNode":
      return {
        ...s,
        db: { ...s.db, files: s.db.files.filter((f) => f.id !== a.id) },
        selectedFileId: s.selectedFileId === a.id ? null : s.selectedFileId,
      };
    case "srvRemoveFolder":
      return removeFolderFromState(s, a.id);
    case "authBusy":
      return { ...s, authBusy: a.v, authError: a.v ? "" : s.authError };
    case "authError":
      return { ...s, authError: a.v, authBusy: false };
    case "setTokens":
      return { ...s, inviteToken: a.invite ?? s.inviteToken, magicToken: a.magic ?? s.magicToken };
    case "previewLoaded":
      return { ...s, preview: a.p };
    case "publicLoaded":
      return { ...s, publicView: a.v };
    case "publishDone":
      return {
        ...s,
        publish: { ...s.publish, open: true, nodeId: a.nodeId, stage: "done", confirmWord: "" },
        publishUrl: a.publicUrl,
      };
    case "uploadReplace":
      return { ...s, uploadReplaceId: a.id };
    case "uploadError":
      return { ...s, uploadError: a.v };
    case "closeNewFolderInput":
      return { ...s, newFolderOpen: false, newFolderVal: "" };
    case "renameClosed":
      return { ...s, renameId: null };

    default:
      return s;
  }
}

function notify(text: string): Toast {
  return { on: true, text };
}

function folderSubtreeIds(db: Db, id: string): Set<string> {
  const ids = new Set<string>();
  const walk = (folderId: string) => {
    ids.add(folderId);
    for (const f of db.folders) if (f.parentId === folderId) walk(f.id);
  };
  walk(id);
  return ids;
}

function removeFolderFromState(s: State, id: string): State {
  const ids = folderSubtreeIds(s.db, id);
  const deleted = s.db.folders.find((f) => f.id === id);
  const fallback =
    (deleted?.parentId && s.db.folders.some((f) => f.id === deleted.parentId) ? deleted.parentId : null) ??
    s.db.folders.find((f) => f.parentId === null && !ids.has(f.id))?.id ??
    "";
  const currentFolderId = ids.has(s.currentFolderId) ? fallback : s.currentFolderId;
  const treeExpanded = { ...s.treeExpanded };
  for (const fid of ids) delete treeExpanded[fid];
  return {
    ...s,
    db: {
      ...s.db,
      folders: s.db.folders.filter((f) => !ids.has(f.id)),
      files: s.db.files.filter((f) => !ids.has(f.folderId)),
    },
    currentFolderId,
    selectedFileId: s.selectedFileId && s.db.files.some((f) => f.id === s.selectedFileId && ids.has(f.folderId)) ? null : s.selectedFileId,
    treeExpanded,
  };
}

// ── selectors ──
export function selectedFile(s: State): FileNode | null {
  return s.selectedFileId
    ? s.db.files.find((f) => f.id === s.selectedFileId) ?? null
    : null;
}
export function downloadableBy(s: State, n: FileNode): boolean {
  return canDownload(s.db, session(s), n);
}
export function isAdmin(s: State): boolean {
  return s.role === "admin";
}
export function effectivePreview(n: FileNode): PreviewStatus {
  return n.previewStatus;
}

// PWD-2/PWD-3:两次一致 + 最小长度 ≥10 才可提交设密码
export function passwordOk(s: State): boolean {
  return s.authPw1.length >= 10 && s.authPw1 === s.authPw2;
}
export function emailOk(s: State): boolean {
  return /.+@.+\..+/.test(s.authEmail.trim());
}

// ── context ──
const Ctx = createContext<{ s: State; d: Dispatch<Action> } | null>(null);

export function StoreProvider({ children }: { children: ReactNode }) {
  const [s, rawD] = useReducer(reducer, undefined, () => initialState());
  const stateRef = useRef(s);
  stateRef.current = s;

  // live:语义动作被效果层拦截 → 真实后端;mock:直接进 reducer
  const d = useMemo<Dispatch<Action>>(() => {
    if (!LIVE) return rawD;
    return liveDispatch(rawD, () => stateRef.current);
  }, [rawD]);

  const booted = useRef(false);
  useEffect(() => {
    if (!LIVE || booted.current) return;
    booted.current = true; // StrictMode 双调用防抖
    void boot(() => stateRef.current, rawD);
  }, [rawD]);

  const value = useMemo(() => ({ s, d }), [s, d]);
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useStore() {
  const c = useContext(Ctx);
  if (!c) throw new Error("useStore must be used within StoreProvider");
  return c;
}
