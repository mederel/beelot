// Saving a file the page built (US-262): the name the server gave it, and the temporary link that downloads it.

const FALLBACK_NAME = "beelot-game.json";

// The file name of a `Content-Disposition: attachment; filename="…"` header, reduced to what a file name may safely hold.
export function fileNameOf(disposition: string | null): string {
  const name = /filename="?([^";]+)"?/i.exec(disposition ?? "")?.[1]?.trim() ?? "";
  return /^[\w.-]+$/.test(name) && !name.startsWith(".") ? name : FALLBACK_NAME;
}

// Downloads `blob` as `name`, with a link that is clicked and then removed.
export function saveBlob(blob: Blob, name: string): void {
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
