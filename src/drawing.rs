//! UI text: menus, HUD, and the game-over overlay. The world is sprites, drawn by
//! the engine from the entities `spawning.rs` builds.

use engine_core::prelude::*;
use crate::achievements::DISPLAY_SECTIONS;
use crate::menu::{
    achievements_panel, mode_hint, mode_select_panel, title_label, TITLE_ITEMS,
};
use crate::types::*;

impl AsteroidsGame {
    fn menu_style(&self) -> MenuStyle {
        MenuStyle::from_theme(&ChaosTheme::for_mode(self.chaos_mode))
    }

    pub(crate) fn draw_ui(&self, ctx: &mut GameContext) {
        match &self.state {
            GameState::TitleScreen { selection } => self.draw_title(ctx, *selection),
            GameState::ModeSelect { selection } => self.draw_mode_select(ctx, *selection),
            GameState::Achievements => self.draw_achievements(ctx),
            _ => self.draw_gameplay(ctx),
        }
    }

    fn draw_title(&self, ctx: &mut GameContext, selection: u8) {
        let style = self.menu_style();
        let layout = title_layout("MEATIEROIDS", ctx.window_size, self.title_art.as_ref(), &crate::constants::TITLE_MENU, ctx.touch.menu_scale());
        draw_title_art(ctx.ui, ctx.window_size, &layout, self.title_art.as_ref());
        let panel = layout.panel;
        let mut y = panel.begin(ctx.ui, &style);
        for (i, item) in TITLE_ITEMS.iter().enumerate() {
            y = panel.item(ctx.ui, y, title_label(*item), i as u8 == selection, &style);
        }
        panel.hint(ctx.ui, ctx.touch.wording("Navigate to move - SPACE/ENTER, (A), or click to select", ""), &style);

        // Control scheme, printed beneath the window; the on-screen controls name their own.
        let rect = panel.panel_rect();
        let cx = ctx.window_size.x / 2.0;
        let players = [PlayerId::P1, PlayerId::P2].into_iter().filter(|_| !ctx.touch.is_shown());
        for (row, player) in players.enumerate() {
            let key = |action| ctx.players.prompt_label(player, action);
            let line = format!(
                "P{} {}/{} turn - {} thrust - {} fire",
                row + 1,
                key(GameAction::MoveLeft),
                key(GameAction::MoveRight),
                key(GameAction::MoveUp),
                key(GameAction::Action1),
            );
            ctx.ui.label_centered(&line, Vec2::new(cx, rect.y + rect.height + 24.0 * (row + 1) as f32));
        }
        if self.settings_menu.is_open() {
            self.settings_menu.draw_in_context(ctx, &style);
        }
    }

    fn draw_mode_select(&self, ctx: &mut GameContext, selection: u8) {
        let style = self.menu_style();
        let panel = mode_select_panel("SELECT CHAOS MODE", ctx.window_size, ctx.touch.menu_scale());
        let mut y = panel.begin(ctx.ui, &style);
        for (i, &mode) in ChaosMode::ALL.iter().enumerate() {
            // Each entry glows in its chaos mode's banner color.
            let c = ChaosTheme::for_mode(mode).banner_color;
            y = panel.item_colored(ctx.ui, y, mode.label(), c, i as u8 == selection, &style);
        }
        panel.hint(
            ctx.ui,
            mode_hint(ChaosMode::ALL[selection as usize % ChaosMode::ALL.len()]),
            &style,
        );
    }

    fn draw_achievements(&self, ctx: &mut GameContext) {
        let style = self.menu_style();
        let cx = ctx.window_size.x / 2.0;
        let total = ctx.achievements.total();
        let unlocked = ctx.achievements.unlocked_count();

        let panel = achievements_panel("ACHIEVEMENTS", ctx.window_size);
        let first_y = panel.begin(ctx.ui, &style);
        let rect = panel.panel_rect();
        ctx.ui.label_centered(
            &format!("{unlocked} / {total} unlocked"),
            Vec2::new(cx, first_y - 8.0),
        );

        let content_y = first_y + 18.0;
        let (milestones_and_score, skill) = DISPLAY_SECTIONS.split_at(2);
        draw_achievement_column(ctx, rect.x + 28.0, content_y, milestones_and_score);
        draw_achievement_column(ctx, cx + 14.0, content_y, skill);

        panel.hint(ctx.ui, ctx.touch.wording("ESC, SPACE, or click to go back", "Tap to go back"), &style);
    }

    fn draw_gameplay(&self, ctx: &mut GameContext) {
        let cx = ctx.window_size.x / 2.0;
        let cy = ctx.window_size.y / 2.0;

        self.draw_hud(ctx, cx);

        let theme = ChaosTheme::for_mode(self.chaos_mode);
        if let Some(banner) = theme.banner_text {
            let color = Color::new(
                theme.banner_color.x, theme.banner_color.y, theme.banner_color.z, theme.banner_color.w,
            );
            ctx.ui.label_centered_styled(banner, Vec2::new(cx, ctx.window_size.y - 24.0), color, 16.0);
        }

        if self.state == GameState::Playing && !ctx.touch.is_shown() {
            ctx.ui.label("ESC to pause", Vec2::new(40.0, ctx.window_size.y - 24.0));
        }

        if self.state == GameState::GameOver {
            let style = self.menu_style();
            let panel = MenuPanel::new("OUT OF SHIPS", Vec2::new(cx, cy), 400.0, 2).scaled(ctx.touch.menu_scale());
            let mut y = panel.begin(ctx.ui, &style);
            y = panel.line(ctx.ui, y, &self.final_score_line(), &style);
            let players = ctx.players.for_match(self.mode == GameMode::SinglePlayer);
            let fire = |player| players.prompt_label(player, GameAction::Action1);
            let again = match ctx.touch.label(GameAction::Action1) {
                Some(button) => format!("{button} to play again"),
                None => format!("{} or {} to play again", fire(PlayerId::P1), fire(PlayerId::P2)),
            };
            panel.line(ctx.ui, y, &again, &style);
            panel.hint(ctx.ui, ctx.touch.wording("ESC for title screen", "Menu for title screen"), &style);
        }

        if self.pause.is_active() {
            self.pause.draw_with_settings(ctx, &self.menu_style());
        }
    }

    /// Wave is always centered. Single player shows one score/ships pair;
    /// co-op puts player 1 on the left and player 2 on the right.
    fn draw_hud(&self, ctx: &mut GameContext, cx: f32) {
        ctx.ui.label_centered(&format!("WAVE {}", self.wave), Vec2::new(cx, 16.0));
        match self.mode {
            GameMode::SinglePlayer => {
                let (score, lives) = self.ship_hud(0);
                ctx.ui.label(&format!("SCORE {score}"), Vec2::new(40.0, 16.0));
                ctx.ui.label(&format!("SHIPS {lives}"), Vec2::new(ctx.window_size.x - 120.0, 16.0));
            }
            GameMode::TwoPlayerCoop => {
                let (s1, l1) = self.ship_hud(0);
                let (s2, l2) = self.ship_hud(1);
                ctx.ui.label(&format!("P1 {s1}  SHIPS {l1}"), Vec2::new(40.0, 16.0));
                ctx.ui.label(
                    &format!("P2 {s2}  SHIPS {l2}"),
                    Vec2::new(ctx.window_size.x - 220.0, 16.0),
                );
            }
        }
    }

    /// A ship's `(score, lives)` for the HUD, or zeros if that slot is empty.
    fn ship_hud(&self, index: usize) -> (u32, u32) {
        self.ships.get(index).map(|s| (s.score, s.lives)).unwrap_or((0, 0))
    }

    /// Game-over score summary: the lone score in solo, both players in co-op.
    fn final_score_line(&self) -> String {
        match self.mode {
            GameMode::SinglePlayer => {
                let (score, _) = self.ship_hud(0);
                format!("Final score: {}  -  wave {}", score, self.wave)
            }
            GameMode::TwoPlayerCoop => {
                let (s1, _) = self.ship_hud(0);
                let (s2, _) = self.ship_hud(1);
                format!("P1 {s1}   P2 {s2}   -   wave {}", self.wave)
            }
        }
    }
}

fn draw_achievement_column(ctx: &mut GameContext, left: f32, mut y: f32, sections: &[(&str, &[&str])]) {
    let locked_color = Color::new(0.67, 0.67, 0.72, 1.0);
    let unlocked_color = Color::new(1.0, 0.85, 0.25, 1.0);
    let desc_color = Color::new(0.75, 0.75, 0.8, 1.0);
    let header_color = Color::new(0.6, 0.75, 1.0, 1.0);

    for (section, ids) in sections {
        ctx.ui.label_styled(section, Vec2::new(left, y), header_color, 16.0);
        y += 22.0;
        for id in *ids {
            let Some(achievement) = ctx.achievements.get(id) else { continue };
            let (marker, name_color) = if ctx.achievements.is_unlocked(id) {
                ("[X]", unlocked_color)
            } else {
                ("[ ]", locked_color)
            };
            ctx.ui.label_styled(
                &format!("{marker} {}", achievement.name),
                Vec2::new(left + 8.0, y),
                name_color,
                14.0,
            );
            ctx.ui.label_styled(&achievement.description, Vec2::new(left + 36.0, y + 16.0), desc_color, 12.0);
            y += 36.0;
        }
        y += 6.0;
    }
}
