use engine_core::prelude::*;
use engine_core::test_support::{DrawCommand, GameHarness};

use crate::achievements::*;
use crate::constants::*;
use crate::test_support::*;
use crate::types::*;

type Harness = GameHarness<AsteroidsGame>;

fn put_ship(harness: &mut Harness, index: usize, position: Vec2, velocity: Vec2) {
    let entity = ship(harness, index);
    harness.context(|game, ctx| {
        ctx.world.get_mut::<Transform2D>(entity).expect("live ship").position = position;
        game.physics.set_velocity(entity, velocity, 0.0);
    });
}

fn place_saucer(harness: &mut Harness, position: Vec2, velocity: Vec2) -> EntityId {
    harness.context(|game, ctx| {
        let entity = game.spawn_cake_saucer(ctx.world, position, velocity);
        game.saucer.active = Some(CakeSaucer {
            entity,
            direction: if velocity.x < 0.0 { -1.0 } else { 1.0 },
            next_attempt_at: None,
            shots_fired: 0,
        });
        entity
    })
}

fn place_crumb(harness: &mut Harness, position: Vec2, velocity: Vec2) -> EntityId {
    harness.context(|game, ctx| game.spawn_crumb(ctx.world, position, velocity))
}

fn arrange_attempt(harness: &mut Harness) {
    harness.context(|game, _| {
        game.saucer.active.as_mut().expect("active saucer").next_attempt_at = Some(game.play_time);
    });
}

#[test]
fn first_flyby_observes_each_modes_schedule_and_restarts_in_the_same_lane() {
    for (mode, wait, flight_speed) in [
        (ChaosMode::Normal, 18.0, 145.0),
        (ChaosMode::Insane, 15.0, 180.0),
        (ChaosMode::Ridiculous, 13.0, 145.0),
        (ChaosMode::Insiculous, 10.0, 180.0),
    ] {
        let (mut harness, _) = anchored(GameMode::SinglePlayer, mode);
        let seed = harness.game().spawn_counter;
        assert_eq!(harness.game().saucer.next_flyby_at, wait);
        harness.context(|game, _| game.play_time = wait - FRAME * 1.5);
        harness.step(FRAME, &[]);
        assert!(harness.game().saucer.active.is_none());
        harness.step(FRAME, &[]);
        let saucer = harness.game().saucer.active.as_ref().expect("first flyby").entity;
        assert_eq!(position_of(&harness, saucer), Vec2::new(-448.0, 144.0));
        harness.step(FRAME, &[]);
        assert!((position_of(&harness, saucer).x - (-448.0 + flight_speed * FRAME)).abs() < 0.01);
        assert_eq!(harness.game().spawn_counter, seed);
        let crumb = place_crumb(&mut harness, Vec2::new(300.0, 200.0), Vec2::ZERO);
        harness.context(|game, ctx| game.start_game(ctx));
        assert!(!alive(&harness, saucer) && !alive(&harness, crumb));
        assert_eq!(harness.game().saucer.next_flyby_at, wait);
        assert_eq!(harness.game().saucer.ordinal, 0);
    }
}

#[test]
fn a_flyby_crosses_once_and_the_next_uses_the_other_side_and_lane() {
    let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
    harness.context(|game, _| game.play_time = game.saucer.next_flyby_at);
    harness.step(FRAME, &[]);
    let saucer = harness.game().saucer.active.as_ref().expect("active").entity;
    let mut prior = position_of(&harness, saucer).x;
    for _ in 0..400 {
        harness.step(FRAME, &[]);
        if !alive(&harness, saucer) {
            break;
        }
        let x = position_of(&harness, saucer).x;
        assert!(x > prior, "the saucer crosses without a wrap");
        prior = x;
    }
    assert!(prior > 440.0);
    assert!(!alive(&harness, saucer));
    let next = harness.game().saucer.next_flyby_at;
    assert!((next - harness.game().play_time - 18.0).abs() < 0.001);
    harness.context(|game, _| game.play_time = next);
    harness.step(FRAME, &[]);
    let next_saucer = harness.game().saucer.active.as_ref().expect("second flyby").entity;
    assert_eq!(position_of(&harness, next_saucer), Vec2::new(448.0, -144.0));
}

#[test]
fn it_waits_for_full_visibility_and_the_settle_delay_before_firing() {
    let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
    let saucer = place_saucer(&mut harness, Vec2::new(-420.0, 144.0), Vec2::ZERO);
    harness.step(FRAME, &[]);
    assert!(harness.game().saucer.active.as_ref().expect("active").next_attempt_at.is_none());
    harness.context(|_, ctx| ctx.world.get_mut::<Transform2D>(saucer).expect("saucer").position.x = -260.0);
    harness.step(FRAME, &[]);
    let next = harness.game().saucer.active.as_ref().expect("active").next_attempt_at.expect("armed");
    assert!((next - harness.game().play_time - 0.9).abs() < 0.001);
    harness.context(|game, _| game.play_time = next - 2.0 * FRAME);
    harness.step(FRAME, &[]);
    assert!(harness.game().saucer.crumbs.is_empty());
    harness.context(|game, _| game.play_time = next);
    harness.step(FRAME, &[]);
    assert_eq!(harness.game().saucer.crumbs.len(), 1);
}

#[test]
fn mercy_ship_blocks_the_muzzle_and_the_next_shot_aims_at_the_vulnerable_ship() {
    let (mut harness, _) = anchored(GameMode::TwoPlayerCoop, ChaosMode::Insane);
    place_saucer(&mut harness, Vec2::ZERO, Vec2::ZERO);
    put_ship(&mut harness, 0, Vec2::new(-40.0, 0.0), Vec2::ZERO);
    put_ship(&mut harness, 1, Vec2::new(200.0, 0.0), Vec2::ZERO);
    harness.context(|game, _| game.ships[0].invincibility = 2.0);
    arrange_attempt(&mut harness);
    harness.step(FRAME, &[]);
    assert!(harness.game().saucer.crumbs.is_empty());
    let next = harness.game().saucer.active.as_ref().expect("active").next_attempt_at.expect("armed");
    assert!((next - harness.game().play_time - 1.5).abs() < 0.001);
    put_ship(&mut harness, 0, Vec2::new(-140.0, 0.0), Vec2::ZERO);
    harness.context(|game, _| game.play_time = next);
    harness.step(FRAME, &[]);
    let crumb = harness.game().saucer.crumbs[0].entity;
    assert!((position_of(&harness, crumb).x - 38.0).abs() < 0.001);
    put_ship(&mut harness, 1, Vec2::new(200.0, 150.0), Vec2::ZERO);
    harness.step(FRAME, &[]);
    let position = position_of(&harness, crumb);
    assert!((position.x - (38.0 + 220.0 * FRAME)).abs() < 0.01 && position.y.abs() < 0.01);
}

#[test]
fn the_saucer_does_not_exceed_its_shot_limit() {
    let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Ridiculous);
    place_saucer(&mut harness, Vec2::new(-260.0, 144.0), Vec2::ZERO);
    for expected in 1..=3 {
        arrange_attempt(&mut harness);
        harness.step(FRAME, &[]);
        assert_eq!(harness.game().saucer.active.as_ref().expect("active").shots_fired, expected);
    }
    arrange_attempt(&mut harness);
    harness.step(FRAME, &[]);
    assert_eq!(harness.game().saucer.crumbs.len(), 3);
}

#[test]
fn crumbs_expire_and_leave_the_field_without_wrapping_or_breaking_rocks() {
    let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
    let rock = place_meatieroid(&mut harness, AsteroidSize::Small, Vec2::new(110.0, -120.0));
    let rock_position = position_of(&harness, rock);
    let expires = place_crumb(&mut harness, rock_position, Vec2::ZERO);
    let exits = place_crumb(&mut harness, Vec2::new(403.0, 180.0), Vec2::X * 220.0);
    harness.step(FRAME, &[]);
    assert!(!alive(&harness, exits));
    assert!(alive(&harness, expires) && alive(&harness, rock));
    let expires_at = harness.game().saucer.crumbs[0].expires_at;
    harness.context(|game, _| game.play_time = expires_at);
    harness.step(FRAME, &[]);
    assert!(!alive(&harness, expires));
    assert!(harness.game().saucer.crumbs.is_empty());
}

#[test]
fn grazing_crumb_hits_are_detected_between_physics_samples() {
    let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
    put_ship(&mut harness, 0, Vec2::ZERO, -Vec2::X * SHIP_MAX_SPEED);
    let crumb = place_crumb(&mut harness, Vec2::new(-25.0, 14.9), Vec2::X * CRUMB_SPEED);
    for _ in 0..4 {
        harness.step(FRAME, &[]);
    }
    assert!(!alive(&harness, crumb));
    assert_eq!(harness.game().ships[0].lives, STARTING_LIVES - 1);
}

#[test]
fn wrap_and_respawn_never_sweep_across_the_teleport_gap() {
    let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
    let middle = place_crumb(&mut harness, Vec2::ZERO, Vec2::ZERO);
    put_ship(&mut harness, 0, Vec2::new(425.0, 0.0), Vec2::X * SHIP_MAX_SPEED);
    for _ in 0..2 {
        harness.step(FRAME, &[]);
    }
    assert!(position_of(&harness, ship(&harness, 0)).x < -400.0);
    assert!(alive(&harness, middle));
    assert_eq!(harness.game().ships[0].lives, STARTING_LIVES);

    put_ship(&mut harness, 0, Vec2::new(260.0, 90.0), Vec2::ZERO);
    place_meatieroid(&mut harness, AsteroidSize::Small, Vec2::new(260.0, 90.0));
    let gap = place_crumb(&mut harness, Vec2::new(130.0, 45.0), Vec2::ZERO);
    harness.step(FRAME, &[]);
    assert_eq!(position_of(&harness, ship(&harness, 0)), Vec2::ZERO);
    harness.step(FRAME, &[]);
    assert!(alive(&harness, gap));
    assert_eq!(harness.game().ships[0].lives, STARTING_LIVES - 1);
}

#[test]
fn p1_gets_shared_crumb_contact_and_rock_contact_never_docks_a_second_life() {
    for mercy in [0.0, 1.0] {
        let (mut harness, _) = anchored(GameMode::TwoPlayerCoop, ChaosMode::Normal);
        put_ship(&mut harness, 0, Vec2::ZERO, Vec2::ZERO);
        put_ship(&mut harness, 1, Vec2::new(0.0, 20.0), Vec2::ZERO);
        harness.context(|game, _| game.ships[0].invincibility = mercy);
        let crumb = place_crumb(&mut harness, Vec2::new(0.0, 10.0), Vec2::ZERO);
        place_meatieroid(&mut harness, AsteroidSize::Small, Vec2::new(0.0, -18.0));
        harness.step(FRAME, &[]);
        assert!(!alive(&harness, crumb));
        assert_eq!(harness.game().ships[0].lives, STARTING_LIVES - u32::from(mercy == 0.0));
        assert_eq!(harness.game().ships[1].lives, STARTING_LIVES);
    }
}

#[test]
fn a_saucer_sensor_hit_at_a_slow_frame_pays_its_owner_and_keeps_existing_crumbs() {
    let (mut harness, _) = anchored(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    let center = Vec2::new(0.0, 160.0);
    let saucer = place_saucer(&mut harness, center, Vec2::X * 180.0);
    let crumb = place_crumb(&mut harness, Vec2::new(90.0, 230.0), Vec2::ZERO);
    harness.context(|game, ctx| {
        game.ships[1].score = EXTRA_LIFE_EVERY - 100;
        game.ships[1].shot_streak = SHARPSHOOTER_TARGET - 1;
        game.spawn_bullet(ctx.world, 1, center - Vec2::Y * 36.0, Vec2::Y * BULLET_SPEED);
    });
    for _ in 0..4 {
        harness.step(0.05, &[]);
    }
    assert!(!alive(&harness, saucer) && alive(&harness, crumb));
    assert_eq!(harness.game().ships[0].score, 0);
    assert_eq!(harness.game().ships[1].score, EXTRA_LIFE_EVERY + 250);
    assert_eq!(harness.game().ships[1].lives, STARTING_LIVES + 1);
    harness.context(|_, ctx| {
        assert!(ctx.achievements.is_unlocked(UFO_HUNTER));
        assert!(ctx.achievements.is_unlocked(SHARPSHOOTER));
        assert!(!ctx.achievements.is_unlocked(CLOSE_CALL));
        assert!(!ctx.achievements.is_unlocked(DOUBLE_TAP));
    });
}

#[test]
fn simultaneous_player_shots_pay_for_one_saucer_once() {
    let (mut harness, _) = anchored(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    let center = Vec2::new(0.0, 160.0);
    place_saucer(&mut harness, center, Vec2::ZERO);
    harness.context(|game, ctx| {
        game.spawn_bullet(ctx.world, 0, center - Vec2::X * 24.0, Vec2::ZERO);
        game.spawn_bullet(ctx.world, 1, center + Vec2::X * 24.0, Vec2::ZERO);
    });
    harness.step(FRAME, &[]);
    assert_eq!(harness.game().ships.iter().map(|ship| ship.score).sum::<u32>(), 350);
    assert_eq!(harness.game().ships.iter().map(|ship| ship.bullets.len()).sum::<usize>(), 1);
}

#[test]
fn a_simultaneous_rock_and_saucer_contact_spends_one_player_shot() {
    let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
    let center = Vec2::new(0.0, 160.0);
    let saucer = place_saucer(&mut harness, center, Vec2::ZERO);
    let rock = place_meatieroid(&mut harness, AsteroidSize::Small, center);
    harness.context(|game, ctx| game.spawn_bullet(ctx.world, 0, center, Vec2::ZERO));
    harness.step(FRAME, &[]);
    assert_ne!(alive(&harness, saucer), alive(&harness, rock));
    assert!(matches!(harness.game().ships[0].score, 100 | 350));
    assert_eq!(harness.game().ships[0].shot_streak, 1);
}

#[test]
fn offscreen_contacts_cannot_score_a_saucer() {
    for side in [-1.0, 1.0] {
        let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
        let saucer = place_saucer(&mut harness, Vec2::new(side * 438.0, 170.0), Vec2::ZERO);
        harness.context(|game, ctx| game.spawn_bullet(ctx.world, 0, Vec2::new(side * 407.0, 170.0), Vec2::ZERO));
        harness.step(FRAME, &[]);
        assert!(alive(&harness, saucer));
        assert_eq!(harness.game().ships[0].score, 0);
    }
}

#[test]
fn losing_the_active_entity_in_the_editor_restarts_the_cooldown() {
    let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
    let saucer = place_saucer(&mut harness, Vec2::new(300.0, 160.0), Vec2::ZERO);
    harness.context(|_, ctx| {
        ctx.world.remove_entity(&saucer).expect("the editor removed the active entity");
    });
    harness.step(FRAME, &[]);
    assert!(harness.game().saucer.active.is_none());
    let next = harness.game().saucer.next_flyby_at;
    assert!((next - harness.game().play_time - 18.0).abs() < 0.001);
    harness.context(|game, _| game.play_time = next);
    harness.step(FRAME, &[]);
    assert_ne!(harness.game().saucer.active.as_ref().expect("next encounter").entity, saucer);
}

#[test]
fn pausing_freezes_the_encounter_and_final_death_retires_it() {
    let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
    let saucer = place_saucer(&mut harness, Vec2::new(300.0, 160.0), -Vec2::X * 145.0);
    let crumb = place_crumb(&mut harness, Vec2::new(190.0, 220.0), Vec2::X * 20.0);
    harness.step(FRAME, &[]);
    let before_pause = harness.game().play_time;
    let before_position = position_of(&harness, crumb);
    key(&mut harness, KeyCode::Escape);
    for _ in 0..160 {
        harness.step(FRAME, &[]);
    }
    assert_eq!(harness.game().play_time, before_pause);
    assert_eq!(position_of(&harness, crumb), before_position);
    harness.step(FRAME, &[press(KeyCode::Escape)]);
    assert_eq!(harness.game().play_time, before_pause);
    harness.step(FRAME, &[release(KeyCode::Escape)]);

    harness.context(|game, _| game.ships[0].lives = 1);
    place_crumb(&mut harness, Vec2::ZERO, Vec2::ZERO);
    harness.step(FRAME, &[]);
    assert_eq!(harness.game().state, GameState::GameOver);
    assert!(!alive(&harness, saucer) && !alive(&harness, crumb));
    assert!(harness.game().saucer.crumbs.is_empty());
    key(&mut harness, KeyCode::Escape);
    assert!(matches!(harness.game().state, GameState::TitleScreen { .. }));
}

#[test]
fn active_saucer_does_not_hold_the_wave_clear_countdown() {
    let mut harness = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
    let saucer = place_saucer(&mut harness, Vec2::new(360.0, 160.0), Vec2::ZERO);
    harness.step(FRAME, &[]);
    assert_eq!(harness.game().wave_clear_timer, WAVE_CLEAR_DELAY);
    for _ in 0..125 {
        harness.step(FRAME, &[]);
    }
    assert_eq!(harness.game().wave, 2);
    assert!(alive(&harness, saucer));
}

#[test]
fn a_final_crumb_hit_leaves_the_pending_wave_and_its_awards_unchanged() {
    let mut harness = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
    harness.context(|game, _| {
        game.wave = WAVE_MILESTONE - 1;
        game.wave_clear_timer = FRAME / 2.0;
        game.ships[0].lives = 1;
    });
    let position = position_of(&harness, ship(&harness, 0));
    place_crumb(&mut harness, position, Vec2::ZERO);
    harness.step(FRAME, &[]);
    assert_eq!(harness.game().state, GameState::GameOver);
    assert_eq!(harness.game().wave, WAVE_MILESTONE - 1);
    assert!(harness.game().asteroids.is_empty());
    harness.context(|_, ctx| assert!(!ctx.achievements.is_unlocked(WAVE5_NORMAL)));
}

#[test]
fn a_continued_saucer_contact_scores_once_the_player_shot_enters_the_field() {
    let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
    let saucer = place_saucer(&mut harness, Vec2::new(-433.0, 144.0), Vec2::ZERO);
    harness.context(|game, ctx| {
        game.spawn_bullet(ctx.world, 0, Vec2::new(-405.0, 128.0), Vec2::new(199.0, 480.0));
    });
    harness.step(FRAME, &[]);
    assert!(alive(&harness, saucer));
    assert_eq!(harness.game().ships[0].score, 0);
    harness.step(FRAME, &[]);
    assert!(!alive(&harness, saucer));
    assert_eq!(harness.game().ships[0].score, SAUCER_SCORE);
}

#[test]
fn only_the_preexpiry_crumb_segment_can_hit() {
    for (distance, remaining, should_hit) in [(21.0, 0.01, false), (16.0, 0.01, true), (0.0, 0.0, false)] {
        let (mut harness, _) = anchored(GameMode::SinglePlayer, ChaosMode::Normal);
        put_ship(&mut harness, 0, Vec2::ZERO, Vec2::ZERO);
        let crumb = place_crumb(&mut harness, Vec2::new(-distance, 0.0), Vec2::X * CRUMB_SPEED);
        harness.context(|game, _| game.saucer.crumbs[0].expires_at = game.play_time + remaining);
        harness.step(0.05, &[]);
        assert_eq!(harness.game().ships[0].lives, STARTING_LIVES - u32::from(should_hit));
        assert!(!alive(&harness, crumb));
    }
}

#[test]
fn all_achievement_rows_and_the_return_hint_fit_the_native_panel() {
    for unlocked in [false, true] {
        let mut harness = title_harness();
        harness.context(|game, ctx| {
            game.state = GameState::Achievements;
            if unlocked {
                ctx.achievements.set_toast_duration(0.0);
                ctx.achievements.unlock(UFO_HUNTER);
                ctx.achievements.tick(0.0);
            }
        });
        harness.step(FRAME, &[]);
        let panel = crate::menu::achievements_panel("", Vec2::new(WIN_W, WIN_H)).panel_rect();
        let rows: Vec<_> = harness.ui_commands().iter().filter_map(|command| match command {
            DrawCommand::Text { data, .. } => Some(data),
            _ => None,
        }).collect();
        let hint = rows.iter().find(|data| data.text.contains("click to go back")).expect("return hint");
        let badge = if unlocked { "[X] UFO Hunter" } else { "[ ] UFO Hunter" };
        assert!(rows.iter().any(|data| data.text == badge));
        assert_eq!(rows.iter().filter(|data| data.text.starts_with("[ ]") || data.text.starts_with("[X]")).count(), 12);
        let hint = hint.glyph_bounds().expect("visible hint");
        assert!(hint.bottom() <= panel.bottom());
        for row in rows {
            let bounds = row.glyph_bounds().expect("visible row");
            assert!(bounds.top() >= panel.top() && (bounds == hint || bounds.bottom() <= hint.top()), "{}", row.text);
            assert!(bounds.left() >= panel.left() && bounds.right() <= panel.right(), "{}", row.text);
        }
    }
}
