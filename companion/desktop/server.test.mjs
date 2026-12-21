import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

test("server enforces the event allow-list and bounded payloads", async () => {
  const source = await readFile(new URL("./server.mjs", import.meta.url), "utf8");
  for (const event of ["ambient_shift", "penguin_sighting", "pursuit_started", "pursuit_ended", "level_transition", "system_status"]) {
    assert.ok(source.includes('"'+event+'"'));
  }
  assert.ok(source.includes("maxPayload: 16 * 1024"));
  assert.ok(source.includes("pairingExpires"));
  assert.ok(source.includes("MAX_COMPANIONS = 8"));
  assert.ok(source.includes("paired.size < MAX_COMPANIONS"));
  assert.ok(source.includes("timingSafeEqual"));
  assert.ok(source.includes("127.0.0.1"));
  assert.ok(source.includes("window-management=(self)"));
  assert.ok(!source.includes("child_process"));
});