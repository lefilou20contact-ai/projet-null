//! PROJECT: NULL — Horizon's sandboxed Rust/WASM mod.
//! All effects remain inside the game and explicitly paired companion clients.

use std::{collections::HashMap, sync::Mutex};

use mod_api::{
    self, ClientHost, ClientTickPostEvent, Flow, Hooks, KeyConflictContext,
    KeyRegistration, MouseScrollingEvent, PlayerLoggedInEvent, RegistrationContext,
    Registrar, ServerHost, SettingSpec, Text, ZoomEvent, BlockEdit, BlockRun, BlockState, Identifier, Command, CommandSource, CommandInvocation,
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


fn add_block(host: &dyn ServerHost, palette: &mut Vec<BlockState>, indices: &mut HashMap<String,u32>, runs: &mut Vec<BlockRun>, pos: [i32;3], id: &str) -> Result<(),String> {
    let index = if let Some(i)=indices.get(id) { *i } else {
        let ident=Identifier::parse(id).map_err(|_|format!("Invalid block id: {id}"))?;
        let state=host.block_state_id(&ident).ok_or_else(||format!("Missing block: {id}"))?;
        let i=palette.len() as u32; palette.push(state); indices.insert(id.to_owned(),i); i
    };
    runs.push(BlockRun{x:pos[0],y:pos[1],z:pos[2],height:1,surface:None,block:index,only:None});
    Ok(())
}

fn generate_backrooms(host: &mut dyn ServerHost, dimension: &str, origin: [i32;3]) -> Result<u64,String> {
    let level=host.level(dimension).ok_or_else(||"Dimension unavailable.".to_owned())?;
    let air_id=Identifier::parse("minecraft:air").map_err(|_|"Invalid air id".to_owned())?;
    let air=host.block_state_id(&air_id).ok_or_else(||"Air block unavailable.".to_owned())?;
    let max_z=8+6*8+4;
    for x in -8..=8 { for y in 0..=6 { for z in -6..=max_z {
        if level.block_state(&*host,[origin[0]+x,origin[1]+y,origin[2]+z]).is_some_and(|s|s!=air) {
            return Err("Zone occupied: nothing was changed. Choose a clear area.".into());
        }
    }}}
    let mut palette=Vec::new(); let mut indices=HashMap::new(); let mut runs=Vec::with_capacity(6000);
    for x in -7..=7 { for z in -5..=5 {
        add_block(host,&mut palette,&mut indices,&mut runs,[origin[0]+x,origin[1],origin[2]+z],"minecraft:smooth_stone")?;
        add_block(host,&mut palette,&mut indices,&mut runs,[origin[0]+x,origin[1]+5,origin[2]+z],"minecraft:smooth_stone")?;
        for y in 1..=4 {
            if x.abs()==7 || z.abs()==5 {
                let doorway=x==0 && (z==-5 || z==5) && y<=2;
                if !doorway { add_block(host,&mut palette,&mut indices,&mut runs,[origin[0]+x,origin[1]+y,origin[2]+z],"minecraft:yellow_wool")?; }
            }
        }
    }}
    for x in [-5,0,5] { for z in [-3,3] {
        add_block(host,&mut palette,&mut indices,&mut runs,[origin[0]+x,origin[1]+4,origin[2]+z],"minecraft:sea_lantern")?;
    }}
    for z in [-2,0,2] { for x in [-4,-3,3,4] {
        add_block(host,&mut palette,&mut indices,&mut runs,[origin[0]+x,origin[1]+1,origin[2]+z],"minecraft:dark_oak_planks")?;
    }}
    for x in -2..=2 { add_block(host,&mut palette,&mut indices,&mut runs,[origin[0]+x,origin[1]+1,origin[2]-3],"minecraft:oak_planks")?; }
    for room in 0..6 {
        let shift_x=if room%2==0 {-5} else {1}; let base_z=7+room*8;
        for x in 0..11 { for z in 0..9 {
            let wx=origin[0]+shift_x+x; let wz=origin[2]+base_z+z;
            add_block(host,&mut palette,&mut indices,&mut runs,[wx,origin[1],wz],"minecraft:gray_concrete")?;
            add_block(host,&mut palette,&mut indices,&mut runs,[wx,origin[1]+1,wz],"minecraft:yellow_wool")?;
            for y in 2..=5 {
                let edge=x==0 || x==10 || z==0 || z==8;
                let door=z==8 && (x==5 || x==6) && room<5 && y<=3;
                if edge && !door { add_block(host,&mut palette,&mut indices,&mut runs,[wx,origin[1]+y,wz],"minecraft:yellow_wool")?; }
            }
        }}
        add_block(host,&mut palette,&mut indices,&mut runs,[origin[0]+shift_x+5,origin[1]+5,origin[2]+base_z+4],"minecraft:sea_lantern")?;
    }
    host.edit_blocks(dimension,&BlockEdit{palette,filters:Vec::new(),runs})
}

fn run_player_command(host: &mut dyn ServerHost, player: mod_api::PlayerRef, raw: &str) -> Flow {
    let mut words=raw.split_whitespace();
    if words.next()!=Some("projectnull") { return Flow::Continue; }
    let sub=words.next().unwrap_or("help");
    let line=match sub {
        "help"=>"PROJECT: NULL // /projectnull status | /projectnull ping | /projectnull generate".to_owned(),
        "status"=>"PROJECT: NULL alpha // Horizon 26.3 // génération explicite // compagnon en cours de portage".to_owned(),
        "ping"=>"PROJECT: NULL // signal reçu. Quelque chose semble répondre dans les murs.".to_owned(),
        "generate"=>{
            let Some(dimension)=player.dimension(host).map(|d|d.to_string()) else { let _=player.tell(host,Text::literal("Dimension indisponible.")); return Flow::Cancel; };
            let Some(pos)=player.entity().position(host) else { let _=player.tell(host,Text::literal("Position indisponible.")); return Flow::Cancel; };
            let origin=[pos[0].floor() as i32+8,pos[1].floor() as i32,pos[2].floor() as i32+8];
            match generate_backrooms(host,&dimension,origin) { Ok(n)=>format!("PROJECT: NULL // complexe généré : {n} blocs."),Err(e)=>format!("Génération refusée : {e}") }
        },
        _=>"Sous-commande inconnue. Utilise /projectnull help.".to_owned()
    };
    let _=player.tell(host,Text::literal(line)); Flow::Cancel
}

fn run_console_command(host: &mut dyn ServerHost, source: &CommandSource, invocation: &CommandInvocation) -> bool {
    if invocation.literals.first().map(String::as_str)!=Some("projectnull") { return false; }
    let sub=invocation.literals.get(1).map(String::as_str).unwrap_or("help");
    let line=match sub {
        "help"=>"PROJECT: NULL // /projectnull status | /projectnull ping | /projectnull generate".to_owned(),
        "status"=>"PROJECT: NULL alpha // Horizon 26.3 // génération explicite // compagnon en cours de portage".to_owned(),
        "ping"=>"PROJECT: NULL // signal reçu. Quelque chose semble répondre dans les murs.".to_owned(),
        "generate"=>match source {
            CommandSource::Player{player,..}=>{
                let Some(dimension)=player.dimension(host).map(|d|d.to_string()) else { let _=host.commands().feedback(Text::literal("Dimension indisponible.")); return true; };
                let Some(pos)=player.entity().position(host) else { let _=host.commands().feedback(Text::literal("Position indisponible.")); return true; };
                let origin=[pos[0].floor() as i32+8,pos[1].floor() as i32,pos[2].floor() as i32+8];
                match generate_backrooms(host,&dimension,origin) { Ok(n)=>format!("PROJECT: NULL // complexe généré : {n} blocs."),Err(e)=>format!("Génération refusée : {e}") }
            },
            _=>"Cette commande doit être lancée par un joueur dans un monde.".to_owned()
        },
        _=>"Sous-commande inconnue. Utilise /projectnull help.".to_owned()
    };
    let _=host.commands().feedback(Text::literal(line)); true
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
