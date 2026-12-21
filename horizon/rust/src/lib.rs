//! PROJECT: NULL — Horizon's sandboxed Rust/WASM mod.
//! All effects remain inside the game and explicitly paired companion clients.

use std::{collections::HashMap, sync::{Mutex, atomic::{AtomicBool, AtomicU8, Ordering}}};
use mod_api::client::widgets::{Button, Outcome, WidgetId, Widgets};

use mod_api::{
    self, ClientHost, ClientTickPostEvent, ClientTickPreEvent, Flow, Hooks, KeyConflictContext,
    KeyRegistration, MouseScrollingEvent, PlayerLoggedInEvent, RegistrationContext, Registrar,
    ServerHost, SettingSpec, Text, ZoomEvent, BlockEdit, BlockRun, BlockState, Identifier,
    Command, CommandSource, CommandInvocation, ScreenWidget, ScreenWidgetsEvent,
    ScreenWidgetClickEvent, InputKeyEvent, KeyAction, ScreenRenderPostEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenKeyPressedPreEvent, ScreenCharTypedPreEvent,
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


const MENU_SCREEN: &str = "project_null";
const OPEN_MENU_WIDGET: &str = "project_null_open";
const PAGE_MENU: u8 = 0;
const PAGE_ARCHIVES: u8 = 1;
const PAGE_SIGNAL: u8 = 2;

struct NullMenu {
    widgets: Widgets,
    enter: WidgetId,
    archives: WidgetId,
    signal: WidgetId,
    back: WidgetId,
}

impl NullMenu {
    fn new(width: f32, page: u8) -> Self {
        let x=(width/2.0-110.0).floor();
        let mut widgets=Widgets::new();
        let enter=widgets.add_button(Button::new([x,112.0,220.0,22.0],Text::literal("ENTRER DANS LE COMPLEXE")));
        let archives=widgets.add_button(Button::new([x,140.0,220.0,22.0],Text::literal("ARCHIVES")));
        let signal=widgets.add_button(Button::new([x,168.0,220.0,22.0],Text::literal("ÉTAT DU SIGNAL")));
        let back_label=if page==PAGE_MENU {"FERMER"} else {"RETOUR"};
        let back=widgets.add_button(Button::new([x,196.0,220.0,22.0],Text::literal(back_label)));
        Self{widgets,enter,archives,signal,back}
    }
}

#[derive(Default)]
struct ProjectNull {
    zoom: Mutex<ZoomState>,
    menu: Mutex<Option<NullMenu>>,
    page: AtomicU8,
    open_menu: AtomicBool,
    menu_action: AtomicU8,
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

    fn menu_input(&self, host: &dyn ClientHost, input: impl FnOnce(&mut Widgets) -> Outcome) -> Flow {
        if host.mod_screen()!=Some(MENU_SCREEN) { return Flow::Continue; }
        let mut guard=self.menu.lock().unwrap_or_else(|e|e.into_inner());
        let Some(screen)=guard.as_mut() else { return Flow::Continue; };
        let outcome=input(&mut screen.widgets);
        if let Outcome::Pressed(id)=outcome {
            let action=if id==screen.enter {1} else if id==screen.archives {2} else if id==screen.signal {3} else if id==screen.back {4} else {0};
            if action!=0 { self.menu_action.store(action,Ordering::Relaxed); }
        }
        if outcome.handled(){Flow::Cancel}else{Flow::Continue}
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

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut mod_api::RegisterCommandsEvent<'_>) {
        for usage in ["projectnull", "projectnull help", "projectnull status", "projectnull ping", "projectnull generate"] {
            event.commands.push(Command::new(usage));
        }
    }

    fn registered_player_command(&self, host: &mut dyn ServerHost, event: &mut mod_api::RegisteredPlayerCommandEvent<'_>) -> Flow {
        run_player_command(host, event.player, event.raw)
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> Flow {
        if matches!(event.source, CommandSource::Player { .. }) { return Flow::Continue; }
        if run_console_command(host, event.source, event.command) { Flow::Cancel } else { Flow::Continue }
    }

    fn screen_widgets(&self, _: &dyn ClientHost, event: &mut ScreenWidgetsEvent<'_>) {
        if event.screen.id=="title" {
            let [_,_,width,_]=event.screen.rect;
            let x=(width/2.0-75.0).max(8.0);
            event.widgets.push(ScreenWidget::button(OPEN_MENU_WIDGET,Text::literal("PROJECT: NULL"),[x,8.0,150.0,22.0]));
        }
    }

    fn screen_widget_click(&self, _: &dyn ClientHost, event: &mut ScreenWidgetClickEvent<'_>) -> Option<bool> {
        if event.id==OPEN_MENU_WIDGET {
            self.open_menu.store(true,Ordering::Relaxed);
            Some(true)
        } else { None }
    }

    fn input_key(&self, _: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if event.action==KeyAction::Press && event.key=="key.keyboard.f8" {
            self.open_menu.store(true,Ordering::Relaxed);
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        if self.open_menu.swap(false,Ordering::Relaxed) {
            self.page.store(PAGE_MENU,Ordering::Relaxed);
            *self.menu.lock().unwrap_or_else(|e|e.into_inner())=None;
            let _=host.mod_screen_open(MENU_SCREEN);
        }
        match self.menu_action.swap(0,Ordering::Relaxed) {
            1 => {
                let _=host.mod_screen_close(MENU_SCREEN);
                let _=host.request_title(mod_api::TitleRequest::WorldList);
                *self.menu.lock().unwrap_or_else(|e|e.into_inner())=None;
            }
            2 => { self.page.store(PAGE_ARCHIVES,Ordering::Relaxed); *self.menu.lock().unwrap_or_else(|e|e.into_inner())=None; }
            3 => { self.page.store(PAGE_SIGNAL,Ordering::Relaxed); *self.menu.lock().unwrap_or_else(|e|e.into_inner())=None; }
            4 => {
                if self.page.load(Ordering::Relaxed)!=PAGE_MENU {
                    self.page.store(PAGE_MENU,Ordering::Relaxed);
                    *self.menu.lock().unwrap_or_else(|e|e.into_inner())=None;
                } else {
                    let _=host.mod_screen_close(MENU_SCREEN);
                    *self.menu.lock().unwrap_or_else(|e|e.into_inner())=None;
                }
            }
            _=>{}
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen()!=Some(MENU_SCREEN) { return; }
        let [width,height]=event.draw.size();
        event.draw.fill([0.0,0.0,width,height],0xE8080B09);
        event.draw.fill([width/2.0-150.0,30.0,300.0,190.0],0xF0121914);
        event.draw.fill([width/2.0-150.0,30.0,300.0,2.0],0xFF71947A);
        event.draw.text("PROJECT: NULL",[width/2.0-75.0,48.0],0xFFE4EAE2,false);
        event.draw.text("ARCHIVE // SECTEUR 00",[width/2.0-82.0,68.0],0xFF8EAB95,false);
        match self.page.load(Ordering::Relaxed) {
            PAGE_ARCHIVES=>{
                event.draw.text("ARCHIVES // DONNÉES RÉCUPÉRÉES",[width/2.0-112.0,91.0],0xFFCED8CE,false);
                event.draw.text("DOSSIER 0001 : LE MAGASIN",[width/2.0-110.0,105.0],0xFF91A996,false);
                event.draw.text("DOSSIER 0002 : PRÉSENCE NON IDENTIFIÉE",[width/2.0-110.0,119.0],0xFF91A996,false);
            }
            PAGE_SIGNAL=>{
                event.draw.text("SIGNAL : INSTABLE",[width/2.0-64.0,91.0],0xFFFFC078,false);
                event.draw.text("SOURCE : NON IDENTIFIÉE",[width/2.0-82.0,105.0],0xFF91A996,false);
                event.draw.text("CONNEXION COMPAGNON : EN PORTAGE",[width/2.0-116.0,119.0],0xFF91A996,false);
            }
            _=>{
                event.draw.text("SIGNAL INSTABLE — ACCÈS NON CERTIFIÉ",[width/2.0-118.0,91.0],0xFF91A996,false);
            }
        }
        let mut guard=self.menu.lock().unwrap_or_else(|e|e.into_inner());
        let screen=guard.get_or_insert_with(||NullMenu::new(width,self.page.load(Ordering::Relaxed)));
        let _=screen.widgets.draw(&mut *event.draw,host,event.screen.mouse);
    }

    fn screen_mouse_button_pressed_pre(&self, host:&dyn ClientHost, event:&mut ScreenMouseButtonPressedPreEvent<'_>)->Flow {
        let (at,button,modifiers)=(event.screen.mouse,event.button,event.modifiers);
        self.menu_input(host,|w|w.mouse_pressed(host,at,button,modifiers))
    }
    fn screen_mouse_button_released_pre(&self,host:&dyn ClientHost,event:&mut ScreenMouseButtonReleasedPreEvent<'_>)->Flow {
        let button=event.button; self.menu_input(host,|w|w.mouse_released(button))
    }
    fn screen_mouse_dragged_pre(&self,host:&dyn ClientHost,event:&mut ScreenMouseDraggedPreEvent<'_>)->Flow {
        let (at,button)=(event.screen.mouse,event.button); self.menu_input(host,|w|w.mouse_dragged(host,at,button))
    }
    fn screen_key_pressed_pre(&self,host:&dyn ClientHost,event:&mut ScreenKeyPressedPreEvent<'_>)->Flow {
        let (key,modifiers)=(event.key,event.modifiers); self.menu_input(host,|w|w.key_pressed(host,key,modifiers))
    }
    fn screen_char_typed_pre(&self,host:&dyn ClientHost,event:&mut ScreenCharTypedPreEvent<'_>)->Flow {
        let c=event.c; self.menu_input(host,|w|w.char_typed(host,c))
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
