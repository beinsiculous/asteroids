//! The same sheets drive paused previews, in-flight changes and fresh spawns.
use crate::{
    art::*,
    menu::{title_index, TitleItem},
    test_support::*,
    types::*,
    wardrobe::*,
};
use engine_core::{
    players::{Outfit, Roster, Seat},
    players_menu::{Choice, Preview},
    prelude::*,
    test_support::{zap_and_boo, DrawCommand, GameHarness, InputEvent, SavedPlayers},
};
use KeyCode::*;

const MITT: &str = MITTS[0].0.label;
type Flight = GameHarness<AsteroidsGame>;

fn texture(run: &Flight, entity: EntityId) -> u32 {
    run.world().get::<Sprite>(entity).unwrap().texture_handle
}

/// The sheet of the mitt over a pan's handle.
fn mitt(run: &Flight, entity: EntityId) -> Option<u32> {
    run.world().get::<WornSprite>(entity).map(|worn| worn.texture_handle)
}

/// From pause, dress a pilot.
fn change_mitt(run: &mut Flight, index: usize, mitt: &str) {
    run.tap(ArrowDown);
    run.tap(Enter);
    assert!(run.game().wardrobe.as_ref().unwrap().is_open());
    let seat = (run.game().mode == GameMode::TwoPlayerCoop).then_some([Seat::One, Seat::Two][index]);
    run.dress_on_player_screen(seat, &[["Gear", mitt]]);
    assert!(run.game().pause.is_active());
}

#[test]
fn equipping_freezes_the_actual_thrust_pose_and_leaves_flight_and_shots_intact() {
    for index in 0..2 {
        let mut run = empty_field(GameMode::TwoPlayerCoop, ChaosMode::Normal);
        let actor = ship(&run, index);
        let partner = ship(&run, 1 - index);
        let (thrust, fire) = [(KeyW, Space), (ArrowUp, Enter)][index];
        run.step(FRAME, &[press(thrust), press(fire)]);
        run.step(FRAME, &[release(fire)]);
        let shot = run.game().ships[index].bullets[0];
        run.step(FRAME, &[press(Escape), release(thrust)]);
        run.step(FRAME, &[release(Escape)]);
        let state = |run: &Flight| {
            let sprite = run.world().get::<Sprite>(actor).unwrap();
            let pose = run.world().get::<SpriteAnimation>(actor).unwrap();
            (
                run.game().play_time,
                position_of(run, actor),
                sprite.tex_region,
                pose.current_clip.clone(),
                pose.current_frame,
                pose.time_accumulator,
                run.game().physics.get_body_velocity(actor),
                run.game().ships[index].fire_cooldown,
                position_of(run, shot),
                texture(run, shot),
                texture(run, partner),
            )
        };
        let before = state(&run);
        assert_eq!(before.3.as_deref(), Some("thrust_04"));
        let pan = texture(&run, actor);
        assert_eq!(mitt(&run, actor), None);
        change_mitt(&mut run, index, MITT);
        assert_eq!(state(&run), before);
        assert_eq!(texture(&run, actor), pan);
        let equipped = mitt(&run, actor).expect("the mitt is on");
        assert_eq!(mitt(&run, partner), None);
        for expected in [equipped, pan] {
            assert!(run.ui_commands().iter().any(|command| {
                matches!(command, DrawCommand::Image { texture_id, .. } if *texture_id == expected)
            }));
        }
        run.tap(Escape);
        run.step(FRAME, &[]);
        assert_ne!(position_of(&run, actor), before.1);
        run.tap(Escape);
        change_mitt(&mut run, index, "None");
        assert_eq!(mitt(&run, actor), None);
    }
}

#[test]
fn a_mitt_follows_the_crash_and_the_respawn_without_resetting_protection() {
    let mut run = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
    let actor = ship(&run, 0);
    run.context(|game, ctx| {
        game.ships[0].heading = 0.79;
        game.check_ship_hit(ctx, &[0]);
    });
    run.tap(Escape);
    let crash = run.game().ships[0].crash.unwrap();
    let rotation = run.world().get::<Transform2D>(crash).unwrap().rotation;
    let protection = run.game().ships[0].invincibility;
    assert!(protection > 0.);
    assert_eq!(mitt(&run, crash), None);
    change_mitt(&mut run, 0, MITT);
    assert_eq!(run.game().ships[0].invincibility, protection);
    assert_eq!(
        run.world().get::<Transform2D>(crash).unwrap().rotation,
        rotation
    );
    let dressed = mitt(&run, actor);
    assert!(dressed.is_some());
    assert_eq!(mitt(&run, crash), dressed);
    run.tap(Escape);
    run.steps(40, FRAME);
    assert!(!alive(&run, crash));
    assert_eq!(mitt(&run, actor), dressed);
    run.context(|game, ctx| game.start_game(ctx));
    assert_eq!(mitt(&run, ship(&run, 0)), dressed);
}

#[test]
fn remote_handoff_cancels_a_draft_and_preserves_only_the_local_pick() {
    let mut run = empty_field(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    let first = ship(&run, 0);
    let second = ship(&run, 1);
    run.tap(Escape);
    change_mitt(&mut run, 1, MITT);
    let dressed = mitt(&run, second);
    assert!(dressed.is_some());
    run.tap(Enter);
    assert!(run.game().wardrobe.as_ref().unwrap().is_open());
    for name in ["Gear", MITT] {
        run.choose_on_player_screen(name);
    }
    run.step(
        FRAME,
        &[InputEvent::RemotePlayerUpdated {
            player: PlayerId::P2,
            action_mask: 0,
            move_x: 0.,
            move_y: 0.,
        }],
    );
    assert!(!run.game().wardrobe.as_ref().unwrap().is_open());
    assert_eq!(mitt(&run, first), None);
    assert_eq!(mitt(&run, second), None);
    run.step(FRAME, &[InputEvent::RemotePlayerCleared(PlayerId::P2)]);
    assert_eq!(mitt(&run, second), dressed);
}

#[test]
fn a_wok_saved_before_the_dishes_flies_as_ravioli_on_the_first_launch_without_opening_players() {
    let mut roster = Roster::default();
    let mut saved = roster.players().clone();
    let pilot = saved
        .create("Pip", Outfit::new("wok", Some("spot")))
        .unwrap();
    saved.select(Seat::One, Some(pilot)).unwrap();
    roster.apply(&saved).unwrap();

    let base = asset_base();
    let config = crate::game_config(base.to_str().unwrap());
    let mut run = Flight::new(AsteroidsGame::default(), config);
    run.context(|game, ctx| {
        // Supply the committed roster between init and the very first update.
        game.wardrobe = Some(load_pilots(ctx, &game.sheets, roster));
    });
    run.tap(Enter);
    run.tap(Enter);
    let actor = ship(&run, 0);
    let (pan, spotted) = (texture(&run, actor), mitt(&run, actor).unwrap());
    run.context(|game, ctx| {
        assert_eq!(ctx.assets.texture_path(pan), Some(DISHES[1].sheet.path));
        assert_eq!(ctx.assets.texture_path(spotted), Some(MITTS[1].1.path));
        assert_eq!(
            game.wardrobe.as_ref().unwrap().label(0).as_deref(),
            Some("Pip")
        );
    });
}

#[test]
fn title_players_returns_to_the_same_row_and_launches_the_selected_dish() {
    let mut run = title_harness();
    let selection = title_index(TitleItem::Players);
    run.game_mut().state = GameState::TitleScreen { selection };
    let bare = run.game().sheets.pans[0].sheet.texture.id;
    run.tap(Enter);
    run.choose_on_player_screen("Continue");
    run.dress_on_player_screen(None, &[["Look", "Swedish meatballs"]]);
    assert_eq!(run.game().state, GameState::TitleScreen { selection });
    assert!(!run.game().wardrobe.as_ref().unwrap().is_open());
    let chosen = run.game().sheets.pans[0].sheet.texture.id;
    assert_ne!(bare, chosen);
    run.context(|game, ctx| game.start_game(ctx));
    assert_eq!(texture(&run, ship(&run, 0)), chosen);
}

#[test]
fn preview_steps_both_frames_of_every_heading_in_both_directions() {
    for (pose, clips) in [(IDLE, IDLE_HEADINGS), ("thrust", THRUST_HEADINGS)] {
        for frame_offset in -32..32 {
            let preview = Preview {
                seat: Seat::One,
                look: &Outfit::new("wok", Some("spot")),
                pose: Choice::new(pose, pose, pose),
                seconds: 0.,
                frame_offset,
                bounds: Rect::new(0., 0., 64., 64.),
            };
            let (step, clip) = preview_pose(preview);
            assert_eq!(clip, clips[frame_offset.rem_euclid(32) as usize / 2]);
            assert_eq!(step.frame_offset, frame_offset.rem_euclid(2));
        }
    }
}

#[test]
fn the_web_bundle_requires_the_default_ship_and_both_shots() {
    for spec in [&SPAGHETTI, &BLACK_PEPPER, &WHITE_PEPPER, &MEATIEROID_SMALL] {
        assert!(!optional_asset(spec.path));
        assert!(!optional_asset(&spec.path.replace(".png", ".sheet.ron")));
    }
    for spec in DISHES[1..].iter().map(|dish| &dish.sheet).chain(MITTS.iter().map(|(_, mitt)| mitt)) {
        assert!(optional_asset(spec.path));
        assert!(optional_asset(&spec.path.replace(".png", ".sheet.ron")));
    }
}

#[test]
fn a_fitted_mitt_follows_the_wrap_and_fires_along_each_drawn_heading() {
    use crate::constants::{BULLET_SPEED, MUZZLE_OFFSET, WIN_H, WIN_W};
    for (heading, &clip) in THRUST_HEADINGS.iter().enumerate() {
        let mut run = empty_field(GameMode::TwoPlayerCoop, ChaosMode::Normal);
        let index = heading % 2;
        let actor = ship(&run, index);
        let angle = heading as f32 * std::f32::consts::TAU / HEADINGS as f32;
        let direction = Vec2::from_angle(angle);
        let (thrust, fire) = [(KeyW, Space), (ArrowUp, Enter)][index];
        run.tap(Escape);
        change_mitt(&mut run, index, MITT);
        let dressed = mitt(&run, actor);
        assert!(dressed.is_some());
        run.tap(Escape);
        run.game_mut().ships[index].heading = angle;
        let origin = position_of(&run, actor);
        run.step(FRAME, &[press(thrust), press(fire)]);
        let shot = run.game().ships[index].bullets[0];
        let delta = position_of(&run, shot) - origin;
        assert!(direction.perp_dot(delta).abs() < 0.01, "{clip}");
        assert!(
            (MUZZLE_OFFSET - 0.01..=MUZZLE_OFFSET + FRAME * BULLET_SPEED + 0.01)
                .contains(&delta.dot(direction)),
            "{clip}"
        );
        let pepper = run.game().sheets.shot(Pilot::for_ship(index));
        assert_eq!(texture(&run, shot), pepper.texture.id);
        let edge = Vec2::new(WIN_W, WIN_H) * 0.5 + Vec2::splat(PAN_REACH);
        run.context(|game, ctx| {
            ctx.world.get_mut::<Transform2D>(actor).unwrap().position = edge + Vec2::ONE;
            game.wrap_entities(ctx);
        });
        assert_eq!(position_of(&run, actor), -edge);
        assert_eq!(mitt(&run, actor), dressed);
        let animation = run.world().get::<SpriteAnimation>(actor).unwrap();
        assert_eq!(animation.current_clip.as_deref(), Some(clip));
        run.context(|game, ctx| game.check_ship_hit(ctx, &[index]));
        let crash = run.game().ships[index].crash.unwrap();
        let transform = run.world().get::<Transform2D>(crash).unwrap();
        assert!((transform.rotation - angle).abs() < 1e-5, "{clip}");
        assert_eq!(transform.position, -edge);
        assert_eq!(mitt(&run, crash), dressed);
    }
}

#[test]
fn crash_sparks_clear_the_pan_and_keep_the_same_particle_budget_in_every_mode() {
    let center = Vec2::new(25., 104.);
    let mut odd = ChaosTheme::for_mode(ChaosMode::Normal);
    odd.particle_count_mult = 1.5;
    for theme in ChaosMode::ALL
        .into_iter()
        .map(ChaosTheme::for_mode)
        .chain([odd])
    {
        let mut sparks = ParticleManager::with_capacity(200);
        crate::effects::ship_death_burst(&mut sparks, center, ICE_BURST_COLOR, &theme, 0);
        assert_eq!(
            sparks.alive_count(),
            (70.0 * theme.particle_count_mult).round() as usize
        );
        for spark in sparks.iter_alive() {
            let offset = spark.position - center;
            assert!(offset.length() - spark.scale_start >= 22.);
            assert!(spark.velocity.dot(offset) > 0.);
        }
    }
}

#[test]
fn a_first_flight_waits_for_the_creator_and_saved_pilots_just_load() {
    let saved = SavedPlayers::new("meatieroids");
    let launch = || {
        let mut run = title_harness();
        run.context(|game, ctx| game.wardrobe = Some(load_pilots(ctx, &game.sheets, saved.roster())));
        for _ in 0..title_index(TitleItem::TwoPlayerCoop) {
            run.tap(ArrowDown);
        }
        run.tap(Enter);
        run.tap(Enter);
        run
    };
    let mut run = launch();
    assert!(run.player_screen_is_open());
    assert!(matches!(run.game().state, GameState::ModeSelect { .. }));
    run.tap(Escape);
    assert_eq!(run.game().state, GameState::ModeSelect { selection: 0 }, "leaving starts nothing");
    run.tap(Enter);
    assert!(run.press_through_the_creator() > 2);
    assert_eq!(run.game().state, GameState::Playing);
    assert_eq!(launch().game().state, GameState::Playing);
}

#[test]
fn pilots_go_by_their_codes_and_colors_on_every_screen() {
    let mut run = title_harness();
    let looks = [Outfit::new("wok", None), Outfit::new("skillet", None)];
    run.context(|game, ctx| game.wardrobe = Some(load_pilots(ctx, &game.sheets, zap_and_boo(looks))));
    run.step(FRAME, &[]);
    assert_eq!(run.texts_naming_a_seat(), [""; 0]);
    run.context(|game, ctx| {
        game.mode = GameMode::TwoPlayerCoop;
        game.start_game(ctx);
    });
    run.step(FRAME, &[]);
    for label in ["ZAP", "BOO", "ZAP 0  SHIPS 3", "BOO 0  SHIPS 3"] {
        assert!(run.draws_text(label), "{label}");
    }
    assert_eq!(run.context(|_, ctx| ctx.identities.color(PlayerId::P2).id()), "mint");
    assert_eq!(run.texts_naming_a_seat(), [""; 0]);
    let wok = texture(&run, ship(&run, 0));
    run.context(|_, ctx| assert_eq!(ctx.assets.texture_path(wok), Some(DISHES[1].sheet.path)));
    run.game_mut().state = GameState::GameOver;
    run.step(FRAME, &[]);
    assert!(run.draws_text("ZAP 0   BOO 0   -   wave 1"));
    assert_eq!(run.texts_naming_a_seat(), [""; 0]);
}

#[test]
fn every_listed_pan_can_be_worn() {
    let listing = AsteroidsGame::default().list_wardrobe();
    assert_eq!(listing.looks.len(), DISHES.len());
    let mut run = title_harness();
    run.context(|game, ctx| game.open_players(ctx, engine_core::players_menu::Entry::Title));
    run.step(FRAME, &[]);
    run.choose_on_player_screen("Continue");
    for look in &listing.looks {
        for name in ["Look", look.choice.label, "Gear"].into_iter().chain(look.gear.iter().map(|(gear, _)| gear.label)) {
            run.choose_on_player_screen(name);
        }
    }
}

#[test]
fn every_dish_flies_in_either_mitt_and_the_score_shows_both() {
    for dish in &DISHES {
        for (gear, sheet) in &MITTS {
            let mut run = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
            run.tap(Escape);
            run.tap(ArrowDown);
            run.tap(Enter);
            run.dress_on_player_screen(None, &[["Look", dish.choice.label], ["Gear", gear.label]]);
            run.tap(Escape);
            run.step(FRAME, &[]);
            let actor = ship(&run, 0);
            let (pan, worn) = (texture(&run, actor), mitt(&run, actor).unwrap());
            run.context(|_, ctx| {
                assert_eq!(ctx.assets.texture_path(pan), Some(dish.sheet.path));
                assert_eq!(ctx.assets.texture_path(worn), Some(sheet.path));
            });
            for expected in [pan, worn] {
                assert!(run.ui_commands().iter().any(|command| {
                    matches!(command, DrawCommand::Image { texture_id, .. } if *texture_id == expected)
                }));
            }
        }
    }
}

#[test]
fn the_wardrobe_the_site_reads_can_be_written() {
    let folder = std::env::temp_dir().join(format!("asteroids-wardrobe-{}", std::process::id()));
    let written = AsteroidsGame::default().list_wardrobe().write(&folder.join("wardrobe.json"), &crate::test_support::asset_base(), &Strings::default());
    std::fs::remove_dir_all(&folder).ok();
    written.expect("every listed sheet and clip");
}
