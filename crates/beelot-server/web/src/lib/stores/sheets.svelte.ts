// The help sheet (US-123) opens from a route (/rules), from the table's menu and from the setup sheet; it offers the hint
// when the table has one. The setup sheet is opened by its routes (US-118).
export const help = $state({
  open: false,
  routed: false,
  hint: null as null | (() => void),
  // Where the link to the tutorial goes (US-251): "here" leaves the page, "tab" opens it in a new tab so that the table the
  // sheet was opened from stays open and its game goes on, "none" shows no link (a tutorial table is already one).
  tutorial: "here" as "here" | "tab" | "none",
  onClose: null as null | ((reason: string) => void)
});

export function openHelp({
  hint = null,
  onClose = null,
  tutorial = "here"
}: {
  hint?: (() => void) | null;
  onClose?: ((reason: string) => void) | null;
  tutorial?: "here" | "tab" | "none";
} = {}): void {
  help.hint = hint;
  help.tutorial = tutorial;
  help.onClose = onClose;
  help.routed = false;
  help.open = true;
}
