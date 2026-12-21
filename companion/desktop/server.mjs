import { WebSocketServer } from "ws";
import { randomBytes, randomInt, timingSafeEqual } from "node:crypto";
import os from "node:os";

const PORT = Number(process.env.PORT || 8765);
const HOST = process.env.HOST || "0.0.0.0";
const ALLOWED_EVENTS = new Set(["ambient_shift", "penguin_sighting", "pursuit_started", "pursuit_ended", "level_transition", "system_status"]);
const pairingCode = String(randomInt(100000, 1000000));
const gameSecret = randomBytes(24).toString("hex");
const paired = new Set();
let game = null;
let pairingExpires = Date.now() + 120_000;
let pairingUsed = false;

const wss = new WebSocketServer({ host: HOST, port: PORT, maxPayload: 16 * 1024 });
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
      if (payload.role !== "game" && !pairingUsed && Date.now() <= pairingExpires && safeEqual(payload.code || "", pairingCode)) {
        pairingUsed = true;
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
console.log("Pairing endpoint (same trusted LAN):");
for (const address of lanAddresses()) console.log(`  ws://${address}:${PORT}`);
console.log(`Pairing code (valid 2 minutes, one use): ${pairingCode}`);
console.log(`Game secret (keep private; configure only in the local mod): ${gameSecret}`);
console.log("LAN traffic is not encrypted in this prototype. Stop with Ctrl+C.\n");

function shutdown() {
  for (const client of wss.clients) {
    send(client, "revoked", { reason: "Desktop session stopped." });
    client.close(1001, "Session stopped");
  }
  wss.close(() => process.exit(0));
}
process.on("SIGINT", shutdown);
process.on("SIGTERM", shutdown);
