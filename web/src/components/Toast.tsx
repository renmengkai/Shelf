import { useEffect } from "react";
import { useStore } from "../store/store";
import { color, radius, shadow } from "../theme/tokens";

export function Toast() {
  const { s, d } = useStore();
  useEffect(() => {
    if (!s.toast.on) return;
    const id = setTimeout(() => d({ t: "clearToast" }), 2600);
    return () => clearTimeout(id);
  }, [s.toast.on, s.toast.text, d]);

  if (!s.toast.on) return null;
  return (
    <div
      role="status"
      style={{
        position: "fixed",
        bottom: 28,
        left: "50%",
        transform: "translateX(-50%)",
        zIndex: 600,
        display: "flex",
        alignItems: "center",
        gap: 12,
        background: color.chrome,
        color: color.chromeText,
        padding: "10px 16px",
        borderRadius: radius.lg,
        boxShadow: shadow.modal,
        fontSize: 12.5,
        animation: "rise .18s ease",
      }}
    >
      <span
        style={{
          width: 6,
          height: 6,
          borderRadius: "50%",
          background: color.brand,
          flex: "none",
        }}
      />
      {s.toast.text}
      {s.toast.action && (
        <button
          onClick={() => d({ t: "clearToast" })}
          style={{
            border: "none",
            background: "transparent",
            color: color.brandBorder,
            fontSize: 12.5,
            fontWeight: 600,
          }}
        >
          {s.toast.action}
        </button>
      )}
    </div>
  );
}
