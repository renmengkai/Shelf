import type { ReactNode } from "react";
import { color, radius, shadow } from "../theme/tokens";
import { useStore } from "../store/store";

// 桌面为居中模态,移动为底部 sheet(补丁 4)。
export function Modal({
  onClose,
  children,
  width = 420,
  labelledBy,
}: {
  onClose: () => void;
  children: ReactNode;
  width?: number;
  labelledBy?: string;
}) {
  const { s } = useStore();
  const mobile = s.viewport === "mobile";
  return (
    <div
      onClick={onClose}
      style={{
        position: "fixed",
        inset: 0,
        zIndex: 500,
        background: "rgba(24,28,24,.34)",
        display: "flex",
        alignItems: mobile ? "flex-end" : "center",
        justifyContent: "center",
        animation: "fade .14s ease",
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby={labelledBy}
        onClick={(e) => e.stopPropagation()}
        style={{
          background: color.panel,
          width: mobile ? "100%" : width,
          maxWidth: "100%",
          borderRadius: mobile ? `${radius.xl} ${radius.xl} 0 0` : radius.xl,
          boxShadow: shadow.modal,
          padding: 20,
          animation: mobile ? "sheetUp .2s ease" : "rise .16s ease",
        }}
      >
        {children}
      </div>
    </div>
  );
}
