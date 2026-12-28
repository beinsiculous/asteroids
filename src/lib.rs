//! Meatieroids — game crate: the Frying Saucer among the
//! roided-out meatballs.
//!
//! The library owns the whole game (`AsteroidsGame` + its `Game` impl) so both
//! entry points stay thin: `main.rs` (native window, filesystem saves,
//! optional editor) and `web_entry.rs` (wasm-bindgen start: fetch assets,
//! then the same `run_game`). This split also keeps `editor_integration`
//! behind the `editor` feature in both entry points — `main.rs` for the native
//! window, `web_entry.rs` for the browser's editor bundle.

mod achievements;
mod art;
#[cfg(test)]
mod art_tests;
mod constants;
mod drawing;
mod effects;
mod gameplay;
#[cfg(test)]
mod harness_tests;
#[cfg(test)]
mod match_tests;
mod menu;
mod music;
#[cfg(test)]
mod music_tests;
#[cfg(test)]
mod rock_tests;
#[cfg(test)]
mod saucer_tests;
#[cfg(test)]
mod ship_tests;
mod spawning;
#[cfg(test)]
mod settings_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod title_screen_tests;
#[cfg(test)]
mod touch_tests;
mod types;
mod wardrobe;
#[cfg(test)]
mod wardrobe_tests;
mod pilot_labels;

#[cfg(target_arch = "wasm32")]
mod web_entry;

use engine_core::prelude::*;
use art::*;
use constants::*;
use spawning::spawn_space;
use types::*;

pub use types::AsteroidsGame;

/// Load a synced sheet; a missing or malformed one is a broken build, not a state
/// the game can play on.
fn load_sheet(assets: &mut AssetManager, spec: &SheetSpec) -> SpriteSheet {
    assets
        .load_sprite_sheet(spec.path)
        .unwrap_or_else(|error| panic!("{} does not load: {error}", spec.path))
}

/// The shared `GameConfig` for every target. Entry points add their own
/// platform extras on top (native: save paths anchored to the game dir;
/// web: nothing — no save paths means in-memory achievements and default
/// input bindings).
///
/// `asset_base` must be an ANCHORED base: native callers pass an absolute
/// path (`main.rs` derives it from `game_root!()` so the cwd never
/// matters); the web entry passes the deploy URL base. Passing a bare
/// relative path like `"assets"` would silently resolve against the
/// current working directory.
pub fn game_config(asset_base: &str) -> GameConfig {
    let [red, green, blue, alpha] = night_clear_color();
    GameConfig::new("Meatieroids")
        .with_size(WIN_W as u32, WIN_H as u32)
        .with_clear_color(red, green, blue, alpha)
        .with_fps(60)
        .with_pixel_snap(true)
        .with_min_playfield_size()
        .with_startup_splashes(STARTUP_CARDS)
        .with_window_icon(WINDOW_ICON)
        .with_asset_base_path(asset_base)
        .with_touch_controls(
            TouchControls::new(TouchLayout::RotateThrustFire)
                .with_button(GameAction::MoveUp, "Thrust")
                .with_button(GameAction::Action1, "Fire"),
        )
}

impl Game for AsteroidsGame {
    fn register_achievements(&self, achievements: &mut AchievementManager, _strings: &Strings) {
        achievements::register_all(achievements);
    }

    fn list_wardrobe(&self) -> engine_core::players_menu::WardrobeListing {
        engine_core::players_menu::WardrobeListing::from_sheets(&art::PAN_ART, art::IDLE_HEADINGS[0])
    }

    fn init(&mut self, ctx: &mut GameContext) {
        // Resolve against the configured asset base so the same relative
        // path works natively (game dir) and on the web (VFS keys).
        let font_path = std::path::Path::new(ctx.assets.base_path()).join("fonts/font.ttf");
        if let Ok(font) = ctx.ui.load_font_file(&font_path.to_string_lossy()) {
            ctx.ui.set_default_font(font);
        }

        // Every particle burst draws with it; without it they would all sample texture 0.
        self.tex_id = ctx.assets
            .create_solid_color(1, 1, [255, 255, 255, 255])
            .unwrap_or_else(|error| panic!("the particles' white texture does not create: {error}"))
            .id;
        self.title_art = TitleArt::load(ctx.assets, TITLE_ART);

        // Every sheet's path and cell is in `art.rs`; each PNG and its `.sheet.ron`
        // sidecar is a synced copy under `assets/sprites/`.
        let sheets = &mut self.sheets;
        let skillet = load_sheet(ctx.assets, &SKILLET);
        sheets.pans = [skillet.clone(), skillet];
        for (field, spec) in [
            (&mut sheets.meatieroid_large, &MEATIEROID_LARGE),
            (&mut sheets.meatieroid_medium, &MEATIEROID_MEDIUM),
            (&mut sheets.meatieroid_small, &MEATIEROID_SMALL),
            (&mut sheets.black_pepper, &BLACK_PEPPER),
            (&mut sheets.white_pepper, &WHITE_PEPPER),
            (&mut sheets.cake_saucer, &CAKE_SAUCER),
            (&mut sheets.burnt_crumb, &BURNT_CRUMB),
            (&mut sheets.space, &SPACE),
        ] {
            *field = load_sheet(ctx.assets, spec);
        }

        // The stars stay up under the menus. Ships, meatieroids and shots
        // spawn fresh in `start_game()` — the ship count depends on the mode the player
        // picks, and dead ships are despawned mid-match.
        self.wardrobe = Some(wardrobe::load(ctx, &self.sheets));
        self.space = Some(spawn_space(ctx.world, &self.sheets.space));
        self.music.game.start(ctx);
        log::info!("meatieroids: init complete");
    }

    fn update(&mut self, ctx: &mut GameContext) {
        self.frame_count = self.frame_count.wrapping_add(1);
        self.music.update(ctx);

        if self.update_players(ctx) {
            if self.pause.is_active() {
                ctx.time_scale = self.pause.time_scale();
                self.emit_collider_overlay(ctx);
            }
            // The last press on the creator starts the match, whose pieces were hidden until now.
            self.update_entity_visibility(ctx);
            self.draw_ui(ctx);
            return;
        }
        match self.state.clone() {
            GameState::TitleScreen { selection } => self.update_title_input(ctx, selection),
            GameState::ModeSelect { selection } => self.update_mode_select_input(ctx, selection),
            GameState::Achievements => self.update_achievements_input(ctx),
            _ => self.update_gameplay(ctx),
        }

        self.update_entity_visibility(ctx);
        self.draw_ui(ctx);
    }

    fn on_play_stopped(&mut self, ctx: &mut GameContext) {
        self.pause.close();
        self.settings_menu.close();
        if let Some(wardrobe) = &mut self.wardrobe {
            wardrobe.close(ctx);
        }
        self.physics.clear();
        self.ships.clear();
        self.asteroids.clear();
        self.saucer = SaucerEncounter::default();
        self.transient_visuals.clear();
        self.wave = 1;
        self.wave_clear_timer = 0.0;
        self.waves_without_death = 0;
        self.last_kill_time = f32::NEG_INFINITY;
        self.play_time = 0.0;
        self.state = GameState::TitleScreen { selection: 0 };
    }
}
