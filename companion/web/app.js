/* PROJECT: NULL companion mobile client — protocol project-null/1. */
const $ = id => document.getElementById(id);
let socket = null;
let lastEvent = "";
const status = $("status");
const endpointInput = $("endpoint");
endpointInput.value = localStorage.getItem("project-null-endpoint") || "";

function envelope(type, payload = {}) {
  return {
    protocol: "project-null/1",
    type,
    id: crypto.randomUUID ? crypto.randomUUID() : String(Date.now()) + Math.random().toString(16).slice(2),
    timestamp: Math.floor(Date.now() / 1000),
    payload
  };
}
function setConnected(value, label) {
  $("connection").textContent = label;
  $("ack").disabled = !value;
  $("disconnect").disabled = !value;
  $("connect").disabled = value;
}
function send(type, payload = {}) {
  if (socket && socket.readyState === WebSocket.OPEN) socket.send(JSON.stringify(envelope(type, payload)));
}
function closeSocket() {
  if (socket) {
    if (socket.readyState === WebSocket.OPEN) send("disconnect");
    socket.close(1000, "User requested disconnect");
    socket = null;
  }
  setConnected(false, "HORS LIGNE");
}
$("connect").addEventListener("click", () => {
  const endpoint = endpointInput.value.trim();
  const code = $("pairing").value.trim();
  if (!/^wss?:\/\/[a-zA-Z0-9.:[\]-]+(?::\d{1,5})?(?:\/[^\s]*)?$/.test(endpoint)) {
    status.textContent = "Adresse invalide : utilise ws:// ou wss://.";
    return;
  }
  if (!/^[0-9]{6,8}$/.test(code)) {
    status.textContent = "Le code doit contenir 6 à 8 chiffres.";
    return;
  }
  closeSocket();
  localStorage.setItem("project-null-endpoint", endpoint);
  status.textContent = "Connexion au serveur…";
  try {
    socket = new WebSocket(endpoint);
    socket.addEventListener("open", () => {
      socket.send(JSON.stringify(envelope("hello", {code, device_name: "Mobile Web"})));
      setConnected(false, "JUMELAGE EN COURS");
      $("disconnect").disabled = false;
      status.textContent = "Code envoyé. En attente de validation.";
    });
    socket.addEventListener("message", event => {
      try {
        const message = JSON.parse(event.data);
        if (message.protocol !== "project-null/1") return;
        const payload = message.payload || {};
        if (message.type === "paired") {
          setConnected(true, "CONNECTÉ");
          status.textContent = "Téléphone jumelé au compagnon.";
        } else if (message.type === "event") {
          lastEvent = payload.event || "Événement reçu";
          $("event").textContent = lastEvent.replaceAll("_", " ").toUpperCase();
          status.textContent = payload.message || "Événement reçu du jeu.";
        } else if (message.type === "revoked" || message.type === "disconnect") {
          status.textContent = "La session a été terminée par le compagnon.";
          closeSocket();
        } else if (message.type === "status") {
          status.textContent = payload.message || "Statut reçu.";
        }
      } catch {
        status.textContent = "Message reçu mais format JSON invalide.";
      }
    });
    socket.addEventListener("error", () => { status.textContent = "Connexion impossible. Vérifie l'adresse et le réseau local."; });
    socket.addEventListener("close", () => { socket = null; setConnected(false, "HORS LIGNE"); });
  } catch (error) {
    status.textContent = "Erreur : " + error.message;
  }
});
$("ack").addEventListener("click", () => {
  if (!lastEvent) return;
  send("ack", {event: lastEvent});
  status.textContent = "Accusé de réception envoyé.";
});
$("disconnect").addEventListener("click", () => {
  closeSocket();
  status.textContent = "Connexion coupée.";
});
window.addEventListener("pagehide", () => {
  if (socket && socket.readyState === WebSocket.OPEN) socket.close(1000, "Page closed");
});