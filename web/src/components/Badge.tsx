import type { CSSProperties, ReactNode } from "react";
import { radius } from "../theme/tokens";

export function Badge({
  children,
  bg,
  fg,
  bd,
  onClick,
  title,
}: {
  children: ReactNode;
  bg: string;
  fg: string;
  bd?: string;
  onClick?: () => void;
  title?: string;
}) {
  const st: CSSProperties = {
    height: 18,
    display: "inline-flex",
    alignItems: "center",
    padding: "0 7px",
    borderRadius: radius.lg,
    background: bg,
    color: fg,
    border: bd ? `1px solid ${bd}` : "1px solid transparent",
    fontSize: 10.5,
    fontWeight: 500,
    whiteSpace: "nowrap",
    cursor: onClick ? "pointer" : "default",
  };
  return (
    <span style={st} onClick={onClick} title={title}>
      {children}
    </span>
  );
}

export function RolePill({ role }: { role: "admin" | "reviewer" | "public" }) {
  const map = {
    admin: { bg: "#EAF2F0", fg: "#0B5A53", t: "管理员" },
    reviewer: { bg: "#EEF0EA", fg: "#5C635B", t: "查阅人" },
    public: { bg: "#F0EEE4", fg: "#7A6F4E", t: "公开访客" },
  }[role];
  return (
    <span
      style={{
        height: 22,
        display: "inline-flex",
        alignItems: "center",
        padding: "0 9px",
        borderRadius: 11,
        background: map.bg,
        color: map.fg,
        fontSize: 11,
        fontWeight: 600,
        letterSpacing: ".03em",
      }}
    >
      {map.t}
    </span>
  );
}
