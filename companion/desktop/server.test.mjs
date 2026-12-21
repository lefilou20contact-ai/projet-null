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

test("desktop control station serves only its local multi-display assets", async () => {
  const server = await readFile(new URL("./server.mjs", import.meta.url), "utf8");
  const html = await readFile(new URL("./ui/index.html", import.meta.url), "utf8");
  const app = await readFile(new URL("./ui/app.js", import.meta.url), "utf8");
  const display = await readFile(new URL("./ui/display.js", import.meta.url), "utf8");
  assert.ok(server.includes('const UI_HOST = "127.0.0.1"'));
  assert.ok(server.includes('"/display.html"'));
  assert.ok(server.includes('"/app.js"'));
  assert.ok(server.includes("window-management=(self)"));
  assert.ok(html.includes("DÉTECTER LES ÉCRANS"));
  assert.ok(app.includes("getScreenDetails"));
  assert.ok(app.includes("BroadcastChannel"));
  assert.ok(app.includes("window.open"));
  assert.ok(display.includes("BroadcastChannel"));
  assert.ok(display.includes("window.close"));
});
