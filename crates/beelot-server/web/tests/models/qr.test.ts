import assert from "node:assert/strict";
import { test } from "vitest";
import { qrPath } from "../../src/lib/models/qr";

test("each dark module is one square of the path, row by row", () => {
  assert.equal(
    qrPath([
      [true, false],
      [false, true]
    ]),
    "M0 0h1v1h-1zM1 1h1v1h-1z"
  );
});

test("no module draws nothing", () => {
  assert.equal(qrPath([]), "");
});
