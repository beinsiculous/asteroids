//! Menu screens: navigation and selection. Match lifecycle lives in
//! `gameplay`.

use engine_core::prelude::*;
use crate::types::*;

/// Title-screen menu entries. Both halves (input hit-testing here, drawing
/// in `drawing.rs`) derive rows from `TITLE_ITEMS`, so keyboard, mouse, and
/// the drawn panel can never disagree about what row N is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TitleItem {
    OnePlayer,
    TwoPlayerCoop,
    Achievements,
    Players,
    Settings,
    Exit,
}

/// The rows the title screen offers. On the web the achievements page lives
/// on the site (it reads the shared localStorage save), so the in-game
/// Achievements entry is native-only.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TITLE_ITEMS: &[TitleItem] = &[
    TitleItem::OnePlayer,
    TitleItem::TwoPlayerCoop,
    TitleItem::Achievements,
    TitleItem::Players,
    TitleItem::Settings,
    TitleItem::Exit,
];
#[cfg(target_arch = "wasm32")]
pub(crate) const TITLE_ITEMS: &[TitleItem] =
    &[TitleItem::OnePlayer, TitleItem::TwoPlayerCoop, TitleItem::Players, TitleItem::Settings, TitleItem::Exit];

/// Row index of `item` on this build's title menu (0 if absent — only
/// reachable for rows this build offers, so the fallback is theoretical).
pub(crate) fn title_index(item: TitleItem) -> u8 {
    TITLE_ITEMS.iter().position(|i| *i == item).unwrap_or(0) as u8
}

pub(crate) fn title_label(item: TitleItem) -> &'static str {
    match item {
        TitleItem::OnePlayer => "1 Player",
        TitleItem::TwoPlayerCoop => "2 Player Co-op",
        TitleItem::Achievements => "Achievements",
        TitleItem::Players => "Profile",
        TitleItem::Settings => "Settings",
        TitleItem::Exit => "Exit",
    }
}

/// Panel layouts shared by the input half (mouse hit-testing here) and the
/// drawing half (`drawing.rs`) — the geometry must match or clicks land beside
/// the drawn rows. Titles only affect the label, never the layout. The title
/// screen's own layout is the engine's `title_layout`, shared the same way.
pub(crate) fn mode_select_panel(title: &str, window_size: Vec2, menu_scale: f32) -> MenuPanel {
    MenuPanel::new(title, window_size / 2.0, 400.0, ChaosMode::ALL.len()).scaled(menu_scale)
}
pub(crate) fn achievements_panel(title: &str, window_size: Vec2) -> MenuPanel {
    MenuPanel::new(title, window_size / 2.0, window_size.x - 120.0, 10)
}

/// One-line description of what each chaos mode means in this game.
pub(crate) fn mode_hint(mode: ChaosMode) -> &'static str {
    match mode {
        ChaosMode::Normal => "Meatballs split. Your Frying Saucer drifts.",
        ChaosMode::Insane => "Meatballs fly 60% faster and mercy is brief.",
        ChaosMode::Ridiculous => "Big meatballs burst into three - and bring a friend.",
        ChaosMode::Insiculous => "Triple bursts, extra meatballs, everything faster.",
    }
}

/// What the shared Settings menu shows for Meatieroids, from the title and from the pause menu.
pub(crate) fn settings_descriptor() -> SettingsDescriptor {
    SettingsDescriptor::new().with_player_count(2).with_actions([
        ActionLabel::new(GameAction::MoveLeft, "settings.action.turn_left", "Turn Left"),
        ActionLabel::new(GameAction::MoveRight, "settings.action.turn_right", "Turn Right"),
        ActionLabel::new(GameAction::MoveUp, "settings.action.thrust", "Thrust"),
        ActionLabel::new(GameAction::Action1, "settings.action.fire", "Fire"),
    ])
}

impl AsteroidsGame {
    pub(crate) fn update_title_input(&mut self, ctx: &mut GameContext, selection: u8) {
        if self.settings_menu.is_open() {
            self.settings_menu.update(ctx);
            return;
        }
        let input = MenuInput::read(ctx.input);
        let mouse = title_layout("", ctx.window_size, self.title_art.as_ref(), &crate::constants::TITLE_MENU, ctx.touch.menu_scale())
            .panel
            .mouse_select(ctx.input);
        let selection = mouse.hovered.unwrap_or(selection);
        // An out-of-range stored selection (e.g. the shorter wasm menu)
        // clamps instead of panicking at the dispatch index below.
        let selection = selection.min(TITLE_ITEMS.len() as u8 - 1);
        let mut selection = input.navigate(selection, TITLE_ITEMS.len() as u8);
        if let Some(row) = mouse.clicked {
            selection = row;
        }
        self.state = GameState::TitleScreen { selection };

        if input.confirm || mouse.clicked.is_some() {
            // A Party Room guest steers these menus too, but the host's own preferences
            // answer to the devices on this machine only.
            let local_confirm = MenuInput::read_local_title_confirm(ctx.input) || mouse.clicked.is_some();
            match TITLE_ITEMS[selection as usize] {
                TitleItem::OnePlayer => {
                    self.mode = GameMode::SinglePlayer;
                    self.state = GameState::ModeSelect { selection: 0 };
                }
                TitleItem::TwoPlayerCoop => {
                    self.mode = GameMode::TwoPlayerCoop;
                    self.state = GameState::ModeSelect { selection: 0 };
                }
                TitleItem::Achievements => self.state = GameState::Achievements,
                TitleItem::Players if local_confirm => {
                    self.open_players(ctx, engine_core::players_menu::Entry::Title);
                }
                TitleItem::Players => {}
                TitleItem::Settings if local_confirm => {
                    self.settings_menu.open();
                    // From this frame on, so the editor's own shortcuts never act behind it.
                    ctx.request_modal_input_capture();
                }
                TitleItem::Settings => {}
                TitleItem::Exit => ctx.request_exit(),
            }
        }
    }

    pub(crate) fn update_achievements_input(&mut self, ctx: &mut GameContext) {
        let input = MenuInput::read(ctx.input);
        let click_dismiss = ctx.input.is_mouse_button_just_pressed(MouseButton::Left);
        if input.back || input.confirm || click_dismiss {
            self.state = GameState::TitleScreen {
                selection: title_index(TitleItem::Achievements),
            };
        }
    }

    pub(crate) fn update_mode_select_input(&mut self, ctx: &mut GameContext, selection: u8) {
        let input = MenuInput::read(ctx.input);
        let mouse = mode_select_panel("", ctx.window_size, ctx.touch.menu_scale()).mouse_select(ctx.input);
        let count = ChaosMode::ALL.len() as u8;
        let selection = mouse.hovered.unwrap_or(selection);
        let mut selection = input.navigate(selection, count);
        if let Some(row) = mouse.clicked {
            selection = row;
        }
        self.state = GameState::ModeSelect { selection };

        if input.back {
            self.state = GameState::TitleScreen { selection: 0 };
        } else if input.confirm || mouse.clicked.is_some() {
            self.chaos_mode = ChaosMode::ALL[selection as usize];
            // Mirror the runtime selection into the engine context so any
            // code reading ctx.chaos_mode agrees with self.chaos_mode.
            ctx.chaos_mode = self.chaos_mode;
            self.start_when_players_are_ready(ctx);
        }
    }
}
