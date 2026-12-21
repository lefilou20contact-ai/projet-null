//! PROJECT: NULL — Horizon's sandboxed Rust/WASM mod.
//! All effects remain inside the game and explicitly paired companion clients.

use std::sync::Mutex;

use mod_api::{
    self, ClientHost, ClientTickPostEvent, Flow, Hooks, KeyConflictContext,
    KeyRegistration, MouseScrollingEvent, PlayerLoggedInEvent, RegistrationContext,
    Registrar, ServerHost, SettingSpec, Text, ZoomEvent,
};

const MOD_ID: &str = "penguin_backrooms";
const ZOOM_KEY: &str = "zoom";
const ZOOM_DEFAULT_KEY: &str = "key.keyboard.z";
const ZOOM_MIN: f32 = 1.25;
const ZOOM_MAX: f32 = 10.0;
const ZOOM_STEP: f32 = 1.25;
const ZOOM_LEVEL_DEFAULT: f32 = 4.0;

#[derive(Clone, Copy, Debug)]
struct ZoomSettings {
    level: f32,
    smooth: bool,
    sensitivity: bool,
}

impl Default for ZoomSettings {
    fn default() -> Self {
        Self { level: ZOOM_LEVEL_DEFAULT, smooth: true, sensitivity: true }
    }
}

#[derive(Default)]
struct ZoomState {
    held: Option<(f32, ZoomSettings)>,
}

impl ZoomState {
    fn follow_key(&mut self, down: bool, start: Option<ZoomSettings>) {
        if !down {
            self.held = None;
        } else if self.held.is_none() {
            if let Some(settings) = start {
                self.held = Some((settings.level.clamp(ZOOM_MIN, ZOOM_MAX), settings));
            }
        }
    }

    fn wheel(&mut self, steps: f32) -> bool {
        let Some((factor, _)) = &mut self.held else { return false };
        *factor = (*factor * ZOOM_STEP.powf(steps)).clamp(ZOOM_MIN, ZOOM_MAX);
        true
    }

    fn view(&self) -> Option<mod_api::Zoom> {
        let (factor, settings) = self.held?;
        Some(mod_api::Zoom {
            factor,
            smooth: settings.smooth,
            turn: if settings.sensitivity { 1.0 / factor } else { 1.0 },
        })
    }
}

#[derive(Default)]
struct ProjectNull {
    zoom: Mutex<ZoomState>,
}

impl ProjectNull {
    fn zoom_settings(host: &dyn ClientHost) -> ZoomSettings {
        ZoomSettings {
            level: host.setting_f64("zoom_level").unwrap_or(ZOOM_LEVEL_DEFAULT as f64) as f32,
            smooth: host.setting_bool("zoom_smooth").unwrap_or(true),
            sensitivity: host.setting_bool("zoom_sensitivity").unwrap_or(true),
        }
    }

    fn sync_zoom_key(&self, host: &dyn ClientHost) {
        let down = host.is_down(MOD_ID, ZOOM_KEY);
        let idle = self.zoom.lock().unwrap_or_else(|e| e.into_inner()).held.is_none();
        let start = (down && idle && host.playing() && host.on(MOD_ID))
            .then(|| Self::zoom_settings(host));
        self.zoom.lock().unwrap_or_else(|e| e.into_inner()).follow_key(down, start);
    }
}

#[mod_api::horizon_mod]
impl Hooks for ProjectNull {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar.register_key_mapping(
            KeyRegistration::new(ZOOM_KEY, ZOOM_DEFAULT_KEY)
                .label("key.penguin_backrooms.zoom")
                .context(KeyConflictContext::InGame),
        );
        let settings = [
            SettingSpec::range("zoom_level", "project_null.setting.zoom_level", 2.0, 10.0, 1.0, 4.0)
                .tooltip("project_null.setting.zoom_level.tooltip"),
            SettingSpec::toggle("zoom_smooth", "project_null.setting.zoom_smooth", true)
                .tooltip("project_null.setting.zoom_smooth.tooltip"),
            SettingSpec::toggle("zoom_sensitivity", "project_null.setting.zoom_sensitivity", true)
                .tooltip("project_null.setting.zoom_sensitivity.tooltip"),
        ];
        for setting in settings {
            let _ = registrar.register_setting(setting);
        }
    }

    /// The player receives the PROJECT: NULL signal when joining a world.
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

    /// Track key releases even when a screen is opened while zoom is held.
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        self.sync_zoom_key(host);
    }

    /// Apply the zoom while the user holds the configurable key.
    fn zoom(&self, host: &dyn ClientHost, _: &mut ZoomEvent) -> Option<mod_api::Zoom> {
        self.sync_zoom_key(host);
        self.zoom.lock().unwrap_or_else(|e| e.into_inner()).view()
    }

    /// The wheel changes zoom while the key is held, instead of scrolling the hotbar.
    fn mouse_scrolling(
        &self,
        host: &mut dyn ClientHost,
        event: &mut MouseScrollingEvent,
    ) -> Flow {
        self.sync_zoom_key(host);
        if self.zoom.lock().unwrap_or_else(|e| e.into_inner()).wheel(event.scroll[1] as f32) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_starts_changes_and_stops() {
        let mut state = ZoomState::default();
        state.follow_key(true, Some(ZoomSettings::default()));
        assert_eq!(state.view().map(|z| z.factor), Some(4.0));
        assert!(state.wheel(1.0));
        assert_eq!(state.view().map(|z| z.factor), Some(5.0));
        state.follow_key(false, None);
        assert!(state.view().is_none());
        assert!(!state.wheel(1.0));
    }

    #[test]
    fn zoom_is_clamped_and_touchpad_steps_are_supported() {
        let mut state = ZoomState::default();
        state.follow_key(true, Some(ZoomSettings::default()));
        assert!(state.wheel(0.5));
        assert!((state.view().unwrap().factor - 4.0 * ZOOM_STEP.sqrt()).abs() < 0.0001);
        assert!(state.wheel(50.0));
        assert_eq!(state.view().unwrap().factor, ZOOM_MAX);
        assert!(state.wheel(-50.0));
        assert_eq!(state.view().unwrap().factor, ZOOM_MIN);
    }
}
