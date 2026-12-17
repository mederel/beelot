// A QR code's dark modules as the data of one SVG path (US-252), in units of one module.
export function qrPath(modules: boolean[][]): string {
  return modules.map((row, y) => row.map((dark, x) => (dark ? `M${x} ${y}h1v1h-1z` : "")).join("")).join("");
}
