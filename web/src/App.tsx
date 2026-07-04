import { useEffect } from "react";
import { StoreProvider, useStore } from "./store/store";
import { ControlBar } from "./components/ControlBar";
import { Toast } from "./components/Toast";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { PublishPanel } from "./components/PublishPanel";
import { UploadPanel } from "./components/UploadPanel";
import { MoveModal } from "./components/MoveModal";
import { AppScreen } from "./screens/app/AppScreen";
import { LoginScreen } from "./screens/login/LoginScreen";
import { PublicScreen } from "./screens/public/PublicScreen";
import { font } from "./theme/tokens";

function Shell() {
  const { s, d } = useStore();

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (s.confirm.open) d({ t: "closeConfirm" });
        else if (s.publish.open) d({ t: "closePublish" });
        else if (s.upload.open) d({ t: "closeUpload" });
        else if (s.move.open) d({ t: "closeMove" });
        else if (s.mobActions) d({ t: "mobActions", v: false });
        else if (s.mobTreeDrawer) d({ t: "mobTree", v: false });
        else if (s.rowMenuId) d({ t: "closeMenus" });
        else if (s.selectedFileId && s.screen === "app") d({ t: "closePreview" });
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [s, d]);

  if (s.live && s.boot === "loading") {
    return (
      <div style={{ minHeight: "100vh", display: "flex", alignItems: "center", justifyContent: "center", fontFamily: font.sans }}>
        <div style={{ width: 30, height: 30, borderRadius: "50%", border: "2.5px solid #DCDED7", borderTopColor: "#3E6B5E", animation: "spin .9s linear infinite" }} />
      </div>
    );
  }

  return (
    <div
      style={{ minHeight: "100vh", display: "flex", flexDirection: "column", fontFamily: font.sans, color: "#20251F", fontSize: 13, WebkitFontSmoothing: "antialiased" }}
      onClick={() => {
        if (s.rowMenuId) d({ t: "closeMenus" });
      }}
    >
      {!s.live && <ControlBar />}
      {s.screen === "app" && <AppScreen />}
      {s.screen === "login" && <LoginScreen />}
      {s.screen === "public" && <PublicScreen />}

      <ConfirmDialog />
      <PublishPanel />
      <UploadPanel />
      <MoveModal />
      <Toast />
    </div>
  );
}

export default function App() {
  return (
    <StoreProvider>
      <Shell />
    </StoreProvider>
  );
}
