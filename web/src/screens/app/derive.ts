import type { Db } from "../../mock/api";
import type { Folder } from "../../mock/types";
import type { State } from "../../store/store";

export interface TreeRow {
  folder: Folder;
  depth: number;
  fileCount: number;
  hasChildren: boolean;
  expanded: boolean;
}

export function directFileCount(db: Db, folderId: string): number {
  return db.files.filter((f) => f.folderId === folderId).length;
}

export function childFolders(db: Db, parentId: string | null): Folder[] {
  return db.folders.filter((f) => f.parentId === parentId);
}

// 扁平化可见树(尊重 expanded 状态),供左栏渲染。
export function buildTree(s: State): TreeRow[] {
  const rows: TreeRow[] = [];
  const walk = (parentId: string | null, depth: number) => {
    for (const f of childFolders(s.db, parentId)) {
      const kids = childFolders(s.db, f.id);
      const expanded = s.treeExpanded[f.id] ?? false;
      rows.push({
        folder: f,
        depth,
        fileCount: f.fileCount ?? directFileCount(s.db, f.id),
        hasChildren: kids.length > 0,
        expanded,
      });
      if (expanded) walk(f.id, depth + 1);
    }
  };
  walk(null, 0);
  return rows;
}

export function crumbs(s: State): Folder[] {
  const chain: Folder[] = [];
  let cur: Folder | undefined = s.db.folders.find((f) => f.id === s.currentFolderId);
  while (cur) {
    chain.unshift(cur);
    const parentId: string | null = cur.parentId;
    cur = parentId ? s.db.folders.find((f) => f.id === parentId) : undefined;
  }
  return chain;
}

export function currentFolderName(s: State): string {
  return s.db.folders.find((f) => f.id === s.currentFolderId)?.name ?? "文件";
}
