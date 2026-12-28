//! The whole game with fingers alone, through the engine's real frame.

use engine_core::prelude::*;
use engine_core::test_support::{row_centre, GameHarness, PhoneScreen, TouchMatch};

use crate::menu::mode_select_panel;
use crate::test_support::{drawn_at, title_harness, FRAME};
use crate::types::*;

#[test]
fn the_enlarged_title_still_opens_the_profile_at_the_drawn_label() {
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
        harness.tap_window(drawn_at(&harness, "Profile"));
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

#[test]
fn portrait_phone_score_wave_and_ships_stay_at_least_twelve_css_px_in_the_top_band() {
    use engine_core::players::{Outfit, Roster, Seat};
    use engine_core::test_support::DrawCommand;

    for mode in [GameMode::SinglePlayer, GameMode::TwoPlayerCoop] {
        let mut run = crate::test_support::empty_field(mode, ChaosMode::Insane);
        let mut roster = Roster::default();
        let mut draft = roster.players().clone();
        let pip = draft.create("Pip", Outfit::new("wok", Some("spot"))).unwrap();
        let rue = draft.create("Rue", Outfit::new("skillet", None)).unwrap();
        draft.select(Seat::One, Some(pip)).unwrap();
        draft.select(Seat::Two, Some(rue)).unwrap();
        roster.apply(&draft).unwrap();
        run.context(|game, ctx| {
            game.wardrobe = Some(crate::wardrobe::load_pilots(ctx, &game.sheets, roster));
        });
        run.use_phone(PhoneScreen::Portrait);
        run.steps(2, FRAME);
        let (scale, view) = run.context(|_, ctx| (ctx.touch.menu_scale(), ctx.game_ui_bounds()));
        let expected: &[&str] = match mode {
            GameMode::SinglePlayer => &["SCORE ", "WAVE ", "SHIPS "],
            GameMode::TwoPlayerCoop => &["P1 ", "WAVE ", "P2 "],
        };
        for prefix in expected {
            let label = run
                .ui_commands()
                .iter()
                .find_map(|command| match command {
                    DrawCommand::Text { data, .. } if data.text.starts_with(prefix) => Some(data),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {prefix} in {mode:?}"));
            assert!(
                label.height / scale >= 12.0,
                "{mode:?} {prefix} is {} CSS px",
                label.height / scale
            );
            let bounds = label.glyph_bounds().expect("HUD glyphs");
            assert!(bounds.left() >= view.left() && bounds.right() <= view.right());
            assert!(bounds.bottom() <= view.top() + 46.0, "stays inside top HUD band");
        }
        let banner = ChaosTheme::for_mode(ChaosMode::Insane).banner_text.expect("Insane banner");
        assert!(run.draws_text(banner), "{mode:?} keeps chaos banner on portrait phone");
        let p1_label = run.game().wardrobe.as_ref().unwrap().label(0).expect("P1 label");
        assert!(run.draws_text(&p1_label), "{mode:?} keeps P1 pilot name on portrait phone");
        if mode == GameMode::TwoPlayerCoop {
            let p2_label = run.game().wardrobe.as_ref().unwrap().label(1).expect("P2 label");
            assert!(run.draws_text(&p2_label), "co-op keeps P2 pilot name on portrait phone");
        }
    }
}
