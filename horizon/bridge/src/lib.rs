//! Native-only bridge from Horizon to the explicitly configured PROJECT: NULL relay.
//! It connects only to a public WSS endpoint and sends allow-listed presentation events.

use std::{
    sync::{atomic::{AtomicBool, Ordering}, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use mod_api::{
    self, ClientHost, ClientTickPreEvent, ConfigPath, Hooks, Identifier, Registrar, RegistrationContext,
    ServerHost, EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar,
    WebSocketEvent, WebSocketMessage, WebsocketEventEvent,
};

const MOD_ID: &str = "project_null_bridge";
const SOCKET_TOKEN: u64 = 0x504E_554C_4C;
const CONFIG_FILE: &str = "project_null_bridge.toml";

#[derive(Clone)]
struct BridgeConfig {
    endpoint: String,
    secret: String,
}

#[derive(Default)]
pub struct ProjectNullBridge {
    config: Mutex<Option<BridgeConfig>>,
    socket: Mutex<Option<mod_api::WebSocketTicket>>,
    connected: AtomicBool,
    config_checked: AtomicBool,
    was_on_backrooms_carpet: AtomicBool,
    last_attempt: Mutex<Option<Instant>>,
}


struct PenguinPart;

#[mod_api::horizon_part]
impl EntityPart for PenguinPart {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(0, StalkPlayer::default());
    }
}

/// A silent, persistent pursuit goal. The zombie template supplies target selection;
/// this goal keeps the penguin moving and watching without a melee attack.
#[derive(Default)]
struct StalkPlayer;

impl Goal for StalkPlayer {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        cx.mob().target(cx.host()).is_some()
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        cx.mob().target(cx.host()).is_some()
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        if let Some(target) = cx.mob().target(cx.host()) {
            if let Some(position) = target.entity().position(cx.host()) {
                let _ = cx.move_to(position, 1.18);
                cx.look_at([position[0], position[1] + 0.9, position[2]]);
            }
        }
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        cx.stop_navigation();
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "ProjectNullStalk"
    }
}

impl ProjectNullBridge {
    fn load_config(host: &dyn ClientHost) -> Option<BridgeConfig> {
        let path = ConfigPath::new(CONFIG_FILE).ok()?;
        let bytes = host.config_files().read(&path).ok()?;
        let text = String::from_utf8(bytes).ok()?;
        let mut endpoint = None;
        let mut secret = None;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let value = value.trim().trim_matches('"');
            match key.trim() {
                "endpoint" => endpoint = Some(value.to_owned()),
                "secret" => secret = Some(value.to_owned()),
                _ => {}
            }
        }
        let endpoint = endpoint?;
        let secret = secret?;
        if !endpoint.starts_with("wss://")
            || endpoint.len() > 240
            || !secret.bytes().all(|b| b.is_ascii_hexdigit())
            || secret.len() < 32
            || secret.len() > 128
        {
            return None;
        }
        Some(BridgeConfig { endpoint, secret })
    }

    fn timestamp() -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
    }

    fn send_json(host: &mut dyn ClientHost, ticket: mod_api::WebSocketTicket, json: String) {
        let _ = host.websocket_send(ticket, &WebSocketMessage::Text(json));
    }

    fn send_event(&self, host: &mut dyn ClientHost, event: &str, message: &str) {
        if !self.connected.load(Ordering::Acquire) { return; }
        let ticket = *self.socket.lock().unwrap_or_else(|e| e.into_inner());
        let Some(ticket) = ticket else { return };
        let now = Self::timestamp();
        let json = format!(
            r#"{{"protocol":"project-null/1","type":"event","id":"pn-{now}-{event}","timestamp":{now},"payload":{{"event":"{event}","message":"{message}"}}}}"#
        );
        Self::send_json(host, ticket, json);
    }

    fn detect_backrooms_entry(&self, host: &mut dyn ClientHost) {
        if !host.playing() || !host.on(MOD_ID) {
            self.was_on_backrooms_carpet.store(false, Ordering::Relaxed);
            return;
        }
        let Some(player) = host.local_player() else { return };
        let Some(position) = player.entity().position(host) else { return };
        let Ok(id) = Identifier::parse("penguin_backrooms:moquette_humide") else { return };
        let Some(carpet) = host.block_state_id(&id) else { return };
        let Some(level) = host.level(host.dimension()) else { return };
        let floor = [
            position[0].floor() as i32,
            position[1].floor() as i32 - 1,
            position[2].floor() as i32,
        ];
        let on_carpet = level.block_state(host, floor) == Some(carpet);
        if !on_carpet {
            self.was_on_backrooms_carpet.store(false, Ordering::Relaxed);
        } else if self.connected.load(Ordering::Acquire)
            && !self.was_on_backrooms_carpet.swap(true, Ordering::Relaxed) {
            self.send_event(host, "level_transition", "Le joueur vient de franchir le seuil du complexe.");
            self.send_event(host, "ambient_shift", "Le signal change à l'intérieur des Backrooms.");
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for ProjectNullBridge {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar.entity_part("penguin_backrooms:penguin", PenguinPart);
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent<'_>) {
        if !self.config_checked.swap(true, Ordering::AcqRel) {
            let loaded = Self::load_config(host);
            *self.config.lock().unwrap_or_else(|e| e.into_inner()) = loaded;
        }

        let config = self.config.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if self.socket.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
            if let Some(config) = config {
                let can_retry = self.last_attempt.lock().unwrap_or_else(|e| e.into_inner())
                    .is_none_or(|last| last.elapsed() >= Duration::from_secs(8));
                if can_retry {
                    *self.last_attempt.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
                    if let Ok(ticket) = host.websocket_open(&config.endpoint, SOCKET_TOKEN) {
                        *self.socket.lock().unwrap_or_else(|e| e.into_inner()) = Some(ticket);
                    }
                }
            }
        }
        self.detect_backrooms_entry(host);
    }

    fn websocket_event(&self, host: &mut dyn ClientHost, event: &mut WebsocketEventEvent<'_>) {
        if event.token != SOCKET_TOKEN { return; }
        match &event.event {
            WebSocketEvent::Open => {
                *self.socket.lock().unwrap_or_else(|e| e.into_inner()) = Some(event.ticket);
                self.connected.store(false, Ordering::Release);
                let Some(config) = self.config.lock().unwrap_or_else(|e| e.into_inner()).clone() else { return };
                let now = Self::timestamp();
                let json = format!(
                    r#"{{"protocol":"project-null/1","type":"hello","id":"pn-bridge-{now}","timestamp":{now},"payload":{{"role":"game","secret":"{}"}}}}"#,
                    config.secret
                );
                Self::send_json(host, event.ticket, json);
            }
            WebSocketEvent::Text { text } => {
                if text.contains("\"paired\"") {
                    self.connected.store(true, Ordering::Release);
                }
            }
            WebSocketEvent::Closed { .. } | WebSocketEvent::Failed => {
                self.connected.store(false, Ordering::Release);
                *self.socket.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
            _ => {}
        }
    }
}
