//! The whole game with fingers alone, through the engine's real frame.

use engine_core::prelude::*;
use engine_core::test_support::{row_centre, GameHarness, PhoneScreen, TouchMatch};

use crate::menu::mode_select_panel;
use crate::test_support::{drawn_at, title_harness, FRAME};
use crate::types::*;

#[test]
fn the_enlarged_title_still_opens_players_at_the_drawn_label() {
    for screen in [PhoneScreen::Portrait, PhoneScreen::Landscape] {
        let mut harness = title_harness();
        harness.use_phone(screen);
        harness.steps(3, FRAME);
        harness.context(|game, ctx| {
            let panel = title_layout(
                "",
                ctx.window_size,
                game.title_art.as_ref(),
                &crate::constants::TITLE_MENU,
                ctx.touch.menu_scale(),
            )
            .panel;
            let bounds = panel.panel_rect();
            assert!(bounds.left() >= 0. && bounds.right() <= ctx.window_size.x);
            assert!(bounds.top() >= 0. && bounds.bottom() <= ctx.window_size.y);
        });
        harness.tap_window(drawn_at(&harness, "Players"));
        harness.steps(3, FRAME);
        assert!(harness.game().wardrobe.as_ref().unwrap().is_open());
    }
}

#[test]
fn a_match_starts_steers_pauses_resumes_and_restarts_by_touch_alone() {
    let walk = TouchMatch::<AsteroidsGame> {
        rows: vec![
            |game, ctx| row_centre(&title_layout("", ctx.window_size, game.title_art.as_ref(), &crate::constants::TITLE_MENU, ctx.touch.menu_scale()).panel, 0),
            |_, ctx| row_centre(&mode_select_panel("", ctx.window_size, ctx.touch.menu_scale()), 0),
        ],
        in_a_match: |game| game.state == GameState::Playing,
        pause: |game| &game.pause,
        mark: |game| game.wave = 777,
        is_marked: |game| game.wave == 777,
        steers: (GameAction::MoveLeft, |harness| harness.game().ships[0].heading),
    };
    GameHarness::play_a_match_by_touch(title_harness, &walk);
}
