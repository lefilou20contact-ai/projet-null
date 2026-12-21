//! PROJECT: NULL — Horizon's sandboxed Rust/WASM companion hook.
//! This intentionally stays inside Minecraft: it does not access the host computer.

use mod_api::{self, Hooks, PlayerLoggedInEvent, ServerHost, Text};

#[derive(Default)]
struct ProjectNull;

#[mod_api::horizon_mod]
impl Hooks for ProjectNull {
    /// A restrained in-game welcome when a player enters a world/server.
    fn player_logged_in(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerLoggedInEvent<'_>,
    ) {
        let line = format!(
            "PROJECT: NULL // Bienvenue, {}. Signal instable. Les néons sont déjà allumés. Explorez à vos risques et périls.",
            event.name
        );
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(host, Text::literal(line));
        }
    }
}
