import { WebSocketServer } from "ws";
import { randomBytes, randomInt, timingSafeEqual } from "node:crypto";
import os from "node:os";
import { createServer } from "node:http";
import { createServer as createHttpsServer } from "node:https";
import { readFile } from "node:fs/promises";

const UI_PORT = Number(process.env.UI_PORT || 8766);
const UI_HOST = "127.0.0.1";
const UI_ASSETS = new Map([
  ["/", ["index.html", "text/html; charset=utf-8"]],
  ["/index.html", ["index.html", "text/html; charset=utf-8"]],
  ["/display.html", ["display.html", "text/html; charset=utf-8"]],
  ["/app.js", ["app.js", "text/javascript; charset=utf-8"]],
  ["/display.js", ["display.js", "text/javascript; charset=utf-8"]],
  ["/style.css", ["style.css", "text/css; charset=utf-8"]]
]);
const uiServer = createServer(async (req, res) => {
  const pathname = new URL(req.url || "/", "http://127.0.0.1").pathname;
  const asset = UI_ASSETS.get(pathname);
  if (!asset || req.method !== "GET") {
    res.writeHead(404, { "content-type": "text/plain; charset=utf-8" });
    res.end("Not found");
    return;
  }
  try {
    const body = await readFile(new URL("./ui/" + asset[0], import.meta.url));
    res.writeHead(200, {
      "content-type": asset[1],
      "cache-control": "no-store",
      "x-content-type-options": "nosniff",
      "referrer-policy": "no-referrer",
      "permissions-policy": "window-management=(self)",
      "content-security-policy": "default-src 'self'; script-src 'self'; style-src 'self'; connect-src 'self' ws: wss:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'"
    });
    res.end(body);
  } catch {
    res.writeHead(500, { "content-type": "text/plain; charset=utf-8" });
    res.end("Companion UI unavailable");
  }
});
uiServer.listen(UI_PORT, UI_HOST, () => {
  console.log(`Desktop control station: http://${UI_HOST}:${UI_PORT}`);
});
const PORT = Number(process.env.PORT || 8765);
const HOST = process.env.HOST || "0.0.0.0";
const ALLOWED_EVENTS = new Set(["ambient_shift", "penguin_sighting", "pursuit_started", "pursuit_ended", "level_transition", "system_status"]);
const pairingCode = String(randomInt(100000, 1000000));
const gameSecret = randomBytes(24).toString("hex");
const paired = new Set();
let game = null;
let pairingExpires = Date.now() + 120_000;
const MAX_COMPANIONS = 8;

const tlsCertPath = process.env.TLS_CERT_FILE;
const tlsKeyPath = process.env.TLS_KEY_FILE;
if (Boolean(tlsCertPath) !== Boolean(tlsKeyPath)) {
  throw new Error("Set both TLS_CERT_FILE and TLS_KEY_FILE, or neither.");
}
const tlsEnabled = Boolean(tlsCertPath && tlsKeyPath);
const relayHandler = (_req, res) => { res.writeHead(404); res.end(); };
const relayServer = tlsEnabled
  ? createHttpsServer({ cert: await readFile(tlsCertPath), key: await readFile(tlsKeyPath) }, relayHandler)
  : createServer(relayHandler);
const wss = new WebSocketServer({ server: relayServer, maxPayload: 16 * 1024 });
relayServer.listen(PORT, HOST);
const envelope = (type, payload = {}) => JSON.stringify({
  protocol: "project-null/1",
  type,
  id: randomBytes(12).toString("hex"),
  timestamp: Math.floor(Date.now() / 1000),
  payload
});
function send(ws, type, payload) {
  if (ws.readyState === ws.OPEN) ws.send(envelope(type, payload));
}
function safeEqual(a, b) {
  const aa = Buffer.from(String(a));
  const bb = Buffer.from(String(b));
  return aa.length === bb.length && timingSafeEqual(aa, bb);
}
function broadcast(type, payload) {
  const message = envelope(type, payload);
  for (const client of paired) if (client.readyState === client.OPEN) client.send(message);
}
wss.on("connection", (ws) => {
  ws.role = "unpaired";
  ws.on("message", (raw) => {
    let msg;
    try { msg = JSON.parse(raw.toString()); } catch { send(ws, "status", { message: "Invalid JSON" }); return; }
    if (msg.protocol !== "project-null/1" || typeof msg.type !== "string") return;
    const payload = msg.payload && typeof msg.payload === "object" ? msg.payload : {};

    if (msg.type === "hello" && ws.role === "unpaired") {
      if (payload.role === "game" && safeEqual(payload.secret || "", gameSecret) && !game) {
        ws.role = "game";
        game = ws;
        send(ws, "paired", { role: "game" });
        console.log("Minecraft mod connected.");
        return;
      }
      if (payload.role !== "game" && Date.now() <= pairingExpires && paired.size < MAX_COMPANIONS && safeEqual(payload.code || "", pairingCode)) {
        ws.role = "mobile";
        paired.add(ws);
        send(ws, "paired", { role: "mobile" });
        console.log("A mobile companion paired.");
        return;
      }
      send(ws, "revoked", { reason: "Pairing rejected or expired." });
      ws.close(1008, "Pairing rejected");
      return;
    }

    if (ws.role === "game" && msg.type === "event") {
      const event = payload.event;
      if (!ALLOWED_EVENTS.has(event)) return;
      const clean = { event };
      if (Number.isFinite(payload.intensity)) clean.intensity = Math.max(0, Math.min(1, payload.intensity));
      if (typeof payload.message === "string") clean.message = payload.message.slice(0, 180);
      broadcast("event", clean);
    } else if (ws.role === "mobile" && msg.type === "ack") {
      console.log("Mobile acknowledgement received.");
    } else if (msg.type === "ping") {
      send(ws, "status", { message: "alive" });
    } else if (msg.type === "disconnect") {
      ws.close(1000, "Client disconnected");
    }
  });
  ws.on("close", () => {
    paired.delete(ws);
    if (game === ws) game = null;
  });
});

function lanAddresses() {
  const addresses = [];
  for (const list of Object.values(os.networkInterfaces())) {
    for (const item of list || []) if (item.family === "IPv4" && !item.internal) addresses.push(item.address);
  }
  return addresses;
}
console.log("\nPROJECT: NULL — Desktop Companion");
console.log(tlsEnabled ? "Secure WSS pairing endpoint:" : "Pairing endpoint (trusted LAN only):");
for (const address of lanAddresses()) console.log(`  ${tlsEnabled ? "wss" : "ws"}://${address}:${PORT}`);
if (tlsEnabled) console.log("TLS is enabled for the relay endpoint.");
console.log(`Pairing code (valid 2 minutes, up to ${MAX_COMPANIONS} companion clients): ${pairingCode}`);
console.log(`Game secret (keep private; configure only in the local mod): ${gameSecret}`);
console.log("LAN traffic is not encrypted in this prototype. Stop with Ctrl+C.\n");

function shutdown() {
  for (const client of wss.clients) {
    send(client, "revoked", { reason: "Desktop session stopped." });
    client.close(1001, "Session stopped");
  }
  wss.close(() => relayServer.close(() => uiServer.close(() => process.exit(0))));
}
process.on("SIGINT", shutdown);
process.on("SIGTERM", shutdown);
