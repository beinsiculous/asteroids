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
    test_support::{DrawCommand, GameHarness, InputEvent},
};
use KeyCode::*;

type Flight = GameHarness<AsteroidsGame>;

fn texture(run: &Flight, entity: EntityId) -> u32 {
    run.world().get::<Sprite>(entity).unwrap().texture_handle
}

fn change_mitt(run: &mut Flight, index: usize, key: KeyCode, confirm: bool) {
    run.tap(ArrowDown);
    run.tap(Enter);
    assert!(run.game().wardrobe.as_ref().unwrap().is_open());
    if run.game().mode == GameMode::TwoPlayerCoop {
        if index == 1 {
            run.tap(ArrowRight);
        }
        run.tap(ArrowDown);
    }
    run.tap(ArrowDown);
    run.tap(key);
    if confirm {
        let back_to_seat = if run.game().mode == GameMode::TwoPlayerCoop {
            2
        } else {
            1
        };
        for _ in 0..back_to_seat + 2 {
            run.tap(ArrowUp);
        }
        run.tap(Enter);
        if run.game().wardrobe.as_ref().unwrap().is_open() {
            run.tap(Enter);
        }
    } else {
        run.tap(Escape);
    }
    assert!(!run.game().wardrobe.as_ref().unwrap().is_open());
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
        let bare = texture(&run, actor);
        change_mitt(&mut run, index, ArrowRight, true);
        assert_eq!(state(&run), before);
        assert_ne!(texture(&run, actor), bare);
        let equipped = texture(&run, actor);
        for expected in [equipped, bare] {
            assert!(run.ui_commands().iter().any(|command| {
                matches!(command, DrawCommand::Image { texture_id, .. } if *texture_id == expected)
            }));
        }
        run.tap(Escape);
        run.step(FRAME, &[]);
        assert_ne!(position_of(&run, actor), before.1);
        run.tap(Escape);
        change_mitt(&mut run, index, ArrowLeft, false);
        assert_eq!(texture(&run, actor), equipped);
        run.tap(Escape);
        run.tap(Escape);
        change_mitt(&mut run, index, ArrowLeft, true);
        assert_eq!(texture(&run, actor), bare);
    }
}

#[test]
fn a_mitt_follows_the_crash_and_the_respawn_without_resetting_protection() {
    let mut run = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
    let actor = ship(&run, 0);
    let bare = texture(&run, actor);
    run.context(|game, ctx| {
        game.ships[0].heading = 0.79;
        game.check_ship_hit(ctx, &[0]);
    });
    run.tap(Escape);
    let crash = run.game().ships[0].crash.unwrap();
    let rotation = run.world().get::<Transform2D>(crash).unwrap().rotation;
    let protection = run.game().ships[0].invincibility;
    assert!(protection > 0.);
    assert_eq!(texture(&run, crash), bare);
    change_mitt(&mut run, 0, ArrowRight, true);
    assert_eq!(run.game().ships[0].invincibility, protection);
    assert_eq!(
        run.world().get::<Transform2D>(crash).unwrap().rotation,
        rotation
    );
    let dressed = texture(&run, actor);
    assert_ne!(dressed, bare);
    assert_eq!(texture(&run, crash), dressed);
    run.tap(Escape);
    run.steps(40, FRAME);
    assert!(!alive(&run, crash));
    assert_eq!(texture(&run, actor), dressed);
    run.context(|game, ctx| game.start_game(ctx));
    assert_eq!(texture(&run, ship(&run, 0)), dressed);
}

#[test]
fn remote_handoff_cancels_a_draft_and_preserves_only_the_local_pick() {
    let mut run = empty_field(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    let first = ship(&run, 0);
    let second = ship(&run, 1);
    let bare = texture(&run, first);
    run.tap(Escape);
    change_mitt(&mut run, 1, ArrowRight, true);
    let dressed = texture(&run, second);
    assert_ne!(dressed, bare);
    run.tap(Enter);
    assert!(run.game().wardrobe.as_ref().unwrap().is_open());
    run.tap(ArrowDown);
    run.tap(ArrowRight);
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
    assert_eq!(texture(&run, first), bare);
    assert_eq!(texture(&run, second), bare);
    run.step(FRAME, &[InputEvent::RemotePlayerCleared(PlayerId::P2)]);
    assert_eq!(texture(&run, second), dressed);
}

#[test]
fn a_restored_wok_flies_on_the_first_launch_without_opening_players() {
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
    let actor = texture(&run, ship(&run, 0));
    run.context(|game, ctx| {
        assert_eq!(
            ctx.assets.texture_path(actor),
            Some(PAN_ART[1].gear[1].1.path)
        );
        assert_eq!(
            game.wardrobe.as_ref().unwrap().label(0).as_deref(),
            Some("Pip (1)")
        );
    });
}

#[test]
fn title_players_returns_to_the_same_row_and_launches_the_selected_wok() {
    let mut run = title_harness();
    let selection = title_index(TitleItem::Players);
    run.game_mut().state = GameState::TitleScreen { selection };
    let bare = run.game().sheets.pans[0].texture.id;
    for key in [
        Enter, ArrowDown, ArrowDown, ArrowDown, ArrowRight, ArrowUp, ArrowUp, ArrowUp, ArrowUp,
        ArrowUp, Enter, Enter,
    ] {
        run.tap(key);
    }
    assert_eq!(run.game().state, GameState::TitleScreen { selection });
    assert!(!run.game().wardrobe.as_ref().unwrap().is_open());
    let wok = run.game().sheets.pans[0].texture.id;
    assert_ne!(bare, wok);
    run.context(|game, ctx| game.start_game(ctx));
    assert_eq!(texture(&run, ship(&run, 0)), wok);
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
    for spec in [&SKILLET, &BLACK_PEPPER, &WHITE_PEPPER, &MEATIEROID_SMALL] {
        assert!(!optional_asset(spec.path));
        assert!(!optional_asset(&spec.path.replace(".png", ".sheet.ron")));
    }
    for spec in pans().skip(1) {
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
        change_mitt(&mut run, index, ArrowRight, true);
        let dressed = texture(&run, actor);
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
        assert_eq!(texture(&run, actor), dressed);
        let animation = run.world().get::<SpriteAnimation>(actor).unwrap();
        assert_eq!(animation.current_clip.as_deref(), Some(clip));
        run.context(|game, ctx| game.check_ship_hit(ctx, &[index]));
        let crash = run.game().ships[index].crash.unwrap();
        let transform = run.world().get::<Transform2D>(crash).unwrap();
        assert!((transform.rotation - angle).abs() < 1e-5, "{clip}");
        assert_eq!(transform.position, -edge);
        assert_eq!(texture(&run, crash), dressed);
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
