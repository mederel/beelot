// The help sheet (US-123, US-275) opens from the table's menu and from the setup sheet, on the variant being played: it
// offers the hint when the table has one and says which cards may be played now. The setup sheet is opened by its routes
// (US-118).
import type { Variant } from "$lib/api/types";

export const help = $state({
  open: false,
  variant: null as Variant | null,
  /** The rule that binds the player's turn, already in words; null off their turn. */
  rule: null as string | null,
  hint: null as null | (() => void),
  // Where the links out of the sheet go (US-251): "here" leaves the page, "tab" opens a new tab so that the table the sheet
  // was opened from stays open and its game goes on, "none" shows no tutorial link (a tutorial table is already one).
  tutorial: "here" as "here" | "tab" | "none",
  onClose: null as null | ((reason: string) => void)
});

export function openHelp({
  variant = null,
  rule = null,
  hint = null,
  onClose = null,
  tutorial = "here"
}: {
  variant?: Variant | null;
  rule?: string | null;
  hint?: (() => void) | null;
  onClose?: ((reason: string) => void) | null;
  tutorial?: "here" | "tab" | "none";
} = {}): void {
  help.variant = variant;
  help.rule = rule;
  help.hint = hint;
  help.tutorial = tutorial;
  help.onClose = onClose;
  help.open = true;
}
