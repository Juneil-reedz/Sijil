// Talks to the Rust backend: through Tauri in the desktop app, or the dev bridge in a browser.
export const isDesktop = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export async function call(cmd, args = {}) {
  if (isDesktop()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke("api", { cmd, args });
  }
  const r = await fetch("/api", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ cmd, args }) });
  const j = await r.json();
  if ("err" in j) throw j.err;
  return j.ok;
}

export function errText(e) {
  if (typeof e === "string") return e;
  if (e && e.message) return e.message;
  return "Something went wrong. Please try again.";
}

export async function openPath(path) {
  if (!isDesktop()) return false;
  const { invoke } = await import("@tauri-apps/api/core");
  await invoke("open_path", { path });
  return true;
}

export async function openUrl(url) {
  if (isDesktop()) {
    const { openUrl } = await import("@tauri-apps/plugin-opener");
    return openUrl(url);
  }
  window.open(url, "_blank", "noopener");
}
