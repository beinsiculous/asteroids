//! Ship controls, drawn headings, protection, and projectile behavior.

use engine_core::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::art::{HEADINGS, IDLE_FRAME_SECONDS, IDLE_HEADINGS, THRUST_FRAME_SECONDS, THRUST_HEADINGS};
use crate::constants::{
    BULLET_LIFETIME, BULLET_SPEED, INSANE_INVINCIBILITY_MULT, INVINCIBILITY_BLINK_HZ,
    MAX_LIVE_BULLETS, RESPAWN_INVINCIBILITY, SHIP_MAX_SPEED, SHIP_TURN_SPEED, SPLIT_SPREAD,
};
use crate::gameplay::{
    advance_heading, blink_visible, can_fire, displayed_heading, heading_direction, integrate_ship,
    invincibility_secs, ship_pose,
};
use crate::spawning::{ship_spawn_pose, shot_rotation};
use crate::test_support::{ship_at, FRAME as DT};
use crate::types::{AsteroidsGame, ShipState};

#[test]
fn thrust_accelerates_along_the_drawn_heading() {
    let vel = integrate_ship(Vec2::ZERO, heading_direction(0.0), true, DT);
    assert!(vel.x > 0.0, "heading 0 = +x, thrust must push +x");
    assert!(vel.y.abs() < 1e-4);

    let vel = integrate_ship(Vec2::ZERO, heading_direction(FRAC_PI_2), true, DT);
    assert!(vel.y > 0.0, "heading pi/2 = +y, thrust must push +y");
    assert!(vel.x.abs() < 1e-3);

    // Just short of halfway to the next drawn heading, thrust still goes straight east:
    // the ship goes where it is drawn pointing, not along the raw heading.
    let vel = integrate_ship(Vec2::ZERO, heading_direction(0.19), true, DT);
    assert!(vel.y.abs() < 1e-4, "heading 0.19 rad draws heading 00 and thrusts along it, got {vel:?}");
    // Past halfway it is drawn at 22.5 degrees, and thrusts along that.
    let vel = integrate_ship(Vec2::ZERO, heading_direction(0.21), true, DT);
    let bearing = vel.y.atan2(vel.x);
    assert!((bearing - TAU / 16.0).abs() < 1e-4, "heading 0.21 rad thrusts along 22.5 degrees, got {bearing}");
}

#[test]
fn speed_clamps_at_max() {
    let mut vel = Vec2::ZERO;
    for _ in 0..3000 {
        vel = integrate_ship(vel, heading_direction(0.3), true, DT);
    }
    assert!(vel.length() <= SHIP_MAX_SPEED + 0.001, "speed {} over cap", vel.length());
    assert!(vel.length() > SHIP_MAX_SPEED * 0.95, "thrust should reach the cap");
}

#[test]
fn drag_decays_coasting_velocity_without_reversing() {
    let mut vel = Vec2::new(200.0, 0.0);
    let start = vel.length();
    for _ in 0..120 {
        vel = integrate_ship(vel, heading_direction(0.0), false, DT);
        assert!(vel.x >= 0.0, "drag must never reverse the drift direction");
    }
    assert!(vel.length() < start, "coasting must bleed speed");
    assert!(vel.length() > 0.0, "drag is a decay, not a brake to zero in 2s");
}

#[test]
fn turn_input_advances_the_heading_and_keeps_it_in_range() {
    let start = 1.0;
    assert!((advance_heading(start, 1.0, DT) - (start + SHIP_TURN_SPEED * DT)).abs() < 1e-6, "+1 turns counterclockwise");
    assert!((advance_heading(start, -1.0, DT) - (start - SHIP_TURN_SPEED * DT)).abs() < 1e-6, "-1 turns clockwise");
    assert_eq!(advance_heading(start, 0.0, DT), start);

    // A right turn from east wraps to just under a full turn instead of going negative.
    let wrapped = advance_heading(0.0, -1.0, DT);
    assert!((0.0..TAU).contains(&wrapped), "heading {wrapped} left [0, 2pi)");
    assert!((wrapped - (TAU - SHIP_TURN_SPEED * DT)).abs() < 1e-5);
    // A left turn past a full turn wraps to just past east.
    let wrapped = advance_heading(TAU - 0.01, 1.0, DT);
    assert!((0.0..TAU).contains(&wrapped));
    // A turn that lands a hair below zero never rounds up to exactly 2pi.
    assert!(advance_heading(1e-9, -1e-6, 1.0) < TAU);
}

#[test]
fn every_heading_draws_its_own_clips() {
    for index in 0..HEADINGS {
        let heading = index as f32 * TAU / HEADINGS as f32;
        assert_eq!(displayed_heading(heading), index);
        assert_eq!(ship_pose(heading, false, 0.0).clip, IDLE_HEADINGS[index]);
        assert_eq!(ship_pose(heading, true, 0.0).clip, THRUST_HEADINGS[index]);
    }
    assert_eq!(IDLE_HEADINGS[4], "idle_04", "the spawn heading, pi/2, is the fifth drawn");
    assert_eq!(displayed_heading(FRAC_PI_2), 4);
}

#[test]
fn negative_and_full_turn_headings_draw_a_real_heading() {
    // A heading is kept in [0, 2pi), but the display never trusts it: a negative or
    // full-turn angle still names one of the sixteen.
    assert_eq!(displayed_heading(-0.01), 0);
    assert_eq!(displayed_heading(-TAU / 16.0), 15);
    assert_eq!(displayed_heading(TAU - 0.01), 0, "a hair under a full turn rounds to east");
    assert_eq!(displayed_heading(TAU), 0);
    assert_eq!(displayed_heading(TAU + TAU / 16.0), 1);
    assert_eq!(ship_pose(-0.3, false, 0.0).clip, "idle_15");
}

#[test]
fn turning_across_a_heading_boundary_keeps_the_frame() {
    // The frame comes from the match clock, so turning through a heading lands on the
    // frame the blink is on rather than restarting the clip.
    let boundary = TAU / 32.0;
    for play_time in [0.0, 0.1, 0.2, 0.33, 1.7] {
        for thrusting in [false, true] {
            let before = ship_pose(boundary - 1e-4, thrusting, play_time);
            let after = ship_pose(boundary + 1e-4, thrusting, play_time);
            assert_ne!(before.clip, after.clip, "the boundary changes the drawn heading");
            assert_eq!(before.frame, after.frame, "at {play_time}s the frame survives the turn");
        }
    }
    // Both clips step through their two frames at the art's rate.
    assert_eq!(ship_pose(0.0, false, 0.0).frame, 0);
    assert_eq!(ship_pose(0.0, false, IDLE_FRAME_SECONDS + 0.01).frame, 1);
    assert_eq!(ship_pose(0.0, false, 2.0 * IDLE_FRAME_SECONDS + 0.01).frame, 0);
    assert_eq!(ship_pose(0.0, true, THRUST_FRAME_SECONDS + 0.01).frame, 1);
}

#[test]
fn can_fire_respects_cooldown_and_live_cap() {
    assert!(can_fire(0.0, 0));
    assert!(!can_fire(0.1, 0), "cooling down");
    assert!(!can_fire(0.0, MAX_LIVE_BULLETS), "at the live-bullet cap");
    assert!(can_fire(0.0, MAX_LIVE_BULLETS - 1));
}

#[test]
fn invincibility_halved_only_in_insane_family() {
    assert_eq!(invincibility_secs(ChaosMode::Normal), RESPAWN_INVINCIBILITY);
    assert_eq!(invincibility_secs(ChaosMode::Ridiculous), RESPAWN_INVINCIBILITY);
    let halved = RESPAWN_INVINCIBILITY * INSANE_INVINCIBILITY_MULT;
    assert_eq!(invincibility_secs(ChaosMode::Insane), halved);
    assert_eq!(invincibility_secs(ChaosMode::Insiculous), halved);
}

#[test]
fn blink_shows_when_vulnerable_and_toggles_during_iframes() {
    assert!(blink_visible(0.0));
    assert!(blink_visible(-1.0));
    // Adjacent half-periods of the blink square wave disagree.
    let half_period = 1.0 / INVINCIBILITY_BLINK_HZ;
    assert_ne!(blink_visible(0.5 * half_period), blink_visible(1.5 * half_period));
}

/// Solo spawns the lone ship at the center; co-op spawns two disjoint poses.
#[test]
fn ship_spawn_poses_are_disjoint_in_coop_and_centered_solo() {
    let (solo_pos, solo_facing) = ship_spawn_pose(1, 0);
    assert_eq!(solo_pos, Vec2::ZERO, "single player starts at the center");
    assert_eq!(solo_facing, FRAC_PI_2, "facing up");

    let (a, fa) = ship_spawn_pose(2, 0);
    let (b, fb) = ship_spawn_pose(2, 1);
    assert_ne!(a, b, "co-op ships must not share a spawn point");
    assert!(a.distance(b) > 1.0, "co-op ships spawn well apart");
    assert_eq!(fa, FRAC_PI_2);
    assert_eq!(fb, FRAC_PI_2);
}

/// The `Lifetime` safety net must despawn a stray bullet entirely.
#[test]
fn stray_bullet_expires_via_lifetime_system() {
    let mut game = AsteroidsGame::default();
    let mut world = World::new();
    let mut lifetimes = LifetimeSystem::new();

    game.ships.push(ShipState::default());
    game.spawn_bullet(&mut world, 0, Vec2::ZERO, Vec2::new(0.0, BULLET_SPEED));
    let bullet = game.ships[0].bullets[0];
    assert!(world.get::<Lifetime>(bullet).is_some(), "bullets must carry a Lifetime");

    let frames = (BULLET_LIFETIME * 60.0) as usize + 10;
    for _ in 0..frames {
        game.physics.update(&mut world, DT);
        lifetimes.update(&mut world, DT);
    }
    assert!(
        !world.entities().contains(&bullet),
        "expired bullet must be removed from the world"
    );
}

/// The full flight model wired to a real body: thrust along the drawn heading moves
/// the ship in rapier while its locked body never turns, and the split constant sanity
/// holds (spread is under a half-circle so children always keep some forward momentum).
#[test]
fn thrust_moves_the_real_ship_body_along_its_heading() {
    let mut game = AsteroidsGame::default();
    let mut world = World::new();
    let ship = ship_at(&mut world, Vec2::ZERO);
    game.ships.push(ShipState::new(ship));
    let heading = 3.0 * TAU / 16.0;

    for _ in 0..60 {
        let (vel, _) = game.physics.get_body_velocity(ship).unwrap_or((Vec2::ZERO, 0.0));
        let new_vel = integrate_ship(vel, heading_direction(heading), true, DT);
        game.physics.set_velocity(ship, new_vel, 0.0);
        game.physics.update(&mut world, DT);
    }
    let transform = world.get::<Transform2D>(ship).expect("ship has a transform");
    assert!(transform.position.length() > 20.0, "one second of thrust must move the ship, got {:?}", transform.position);
    let bearing = transform.position.y.atan2(transform.position.x);
    assert!((bearing - heading).abs() < 1e-3, "the ship flew along {bearing}, not its heading {heading}");
    assert_eq!(transform.rotation, 0.0, "the body never turns");
    // Split fan must stay under a half-circle so children keep momentum.
    const { assert!(SPLIT_SPREAD * 2.0 < PI) };
}

/// Each shot is turned once, at spawn, to its flight: the drawn peppercorn points up, so its
/// turn is the velocity's bearing less a quarter turn. Its locked body flies straight, so
/// physics never sees the rotation change, and no shot in flight is ever pushed back
/// into rapier as an outside edit — which would teleport it.
#[test]
fn shots_are_turned_to_their_flight_and_never_pushed() {
    let mut game = AsteroidsGame::default();
    let mut world = World::new();
    game.ships.push(ShipState::default());
    game.ships.push(ShipState::default());
    for index in 0..8 {
        let angle = index as f32 * TAU / 8.0 + 0.1;
        let direction = Vec2::new(angle.cos(), angle.sin());
        game.spawn_bullet(&mut world, index % 2, direction * 30.0, direction * BULLET_SPEED);
    }
    let shots: Vec<EntityId> = game.ships.iter().flat_map(|ship| ship.bullets.iter().copied()).collect();
    for frame in 0..20 {
        game.physics.update(&mut world, DT);
        assert_eq!(game.physics.external_edits_pushed_last_update(), 0, "frame {frame}: a shot was pushed as an edit");
        for &shot in &shots {
            let rotation = world.get::<Transform2D>(shot).expect("a shot has a transform").rotation;
            let (velocity, _) = game.physics.get_body_velocity(shot).expect("a shot has a body");
            let off = (rotation - shot_rotation(velocity) + PI).rem_euclid(TAU) - PI;
            assert!(off.abs() < 1e-4, "frame {frame}: a shot drawn {off} rad off its flight");
        }
    }
    assert!((shot_rotation(Vec2::Y) - 0.0).abs() < 1e-6, "a shot flying up is drawn as painted");
    assert!((shot_rotation(Vec2::X) + FRAC_PI_2).abs() < 1e-6, "a shot flying east turns a quarter clockwise");
}
