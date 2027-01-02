// Saving a file the page built (US-262): the name the server gave it, and the temporary link that downloads it.

const FALLBACK_NAME = "beelot-game.json";

// The file name of a `Content-Disposition: attachment; filename="…"` header, reduced to what a file name may safely hold.
export function fileNameOf(disposition: string | null): string {
  const name = /filename="?([^";]+)"?/i.exec(disposition ?? "")?.[1]?.trim() ?? "";
  return /^[\w.-]+$/.test(name) && !name.startsWith(".") ? name : FALLBACK_NAME;
}

// The Android app runs this page in its own WebView, which ignores downloads: the file goes to Android's share sheet
// instead (the shell's share_file command). Elsewhere the browser saves the file itself.
function inAndroidApp(): boolean {
  return "__TAURI_INTERNALS__" in window && /Android/i.test(navigator.userAgent);
}

async function shareOnAndroid(blob: Blob, name: string): Promise<void> {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  let binary = "";
  for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  await (window as unknown as { __TAURI_INTERNALS__: { invoke: (cmd: string, args: object) => Promise<unknown> } })
    .__TAURI_INTERNALS__.invoke("share_file", { name, data: btoa(binary) });
}

// Downloads `blob` as `name`, with a link that is clicked and then removed.
export function saveBlob(blob: Blob, name: string): void {
  if (inAndroidApp()) {
    shareOnAndroid(blob, name).catch(() => saveBlobAsLink(blob, name));
    return;
  }
  saveBlobAsLink(blob, name);
}

function saveBlobAsLink(blob: Blob, name: string): void {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.hidden = true;
  document.body.append(link);
  link.click();
  link.remove();
  // The download has started by the next turn of the event loop; the link is not needed any more.
  window.setTimeout(() => URL.revokeObjectURL(url), 0);
}
