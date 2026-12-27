//! Meatieroid spawning, splitting, wrap margins, and physics.

use engine_core::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::art::{ATTACK, PAN_SPOUT_REACH, MEATIEROID_REACH, TUMBLE};
use crate::constants::{
    ASTEROID_RADII, ASTEROID_SCORES, INSANE_SPEED_MULT, MUZZLE_OFFSET, RIDICULOUS_EXTRA_ASTEROIDS,
    SAFE_SPAWN_DIST, SHIP_COLLIDER_RADIUS, SPLIT_SPREAD, WAVE_BASE_ASTEROIDS, WAVE_MAX_ASTEROIDS,
    TUMBLE_SECONDS, WIN_H, WIN_W,
};
use crate::gameplay::{
    asteroid_speed, spawn_position, split_offset, split_spec, split_velocity, wave_asteroid_count,
    wrap_position,
};
use crate::spawning::{child_machine, ship_spawn_pose, wave_machine, Tumble};
use crate::test_support::{empty_field, ship_at, FRAME as DT};
use crate::types::{AsteroidSize, AsteroidsGame, GameMode, ShipState};

const HALF: Vec2 = Vec2::new(WIN_W / 2.0, WIN_H / 2.0);

/// Every child spawned by one split, in fan order.
fn split_once(chaos: ChaosMode, size: AsteroidSize, parent_vel: Vec2, start: u32) -> Vec<(Vec2, Vec2, AsteroidSize)> {
    let mut game = AsteroidsGame { chaos_mode: chaos, spawn_counter: start, ..AsteroidsGame::default() };
    let mut world = World::new();
    game.spawn_children(&mut world, size, Vec2::ZERO, parent_vel);
    let born: Vec<(EntityId, Vec2, AsteroidSize)> = game.asteroids.iter()
        .map(|rock| {
            let position = world.get::<Transform2D>(rock.entity).expect("a child has a transform").position;
            (rock.entity, position, rock.size)
        })
        .collect();
    // The launch velocities are buffered until the bodies first sync.
    game.physics.update(&mut world, 1e-6);
    born.into_iter()
        .map(|(entity, position, size)| {
            let (velocity, _) = game.physics.get_body_velocity(entity).expect("a child has a body");
            (position, velocity, size)
        })
        .collect()
}

/// The split's jitter for a seed, as `split_velocity` draws it.
fn jitter_for(seed: u32) -> f32 {
    (hash_f32(seed) - 0.5) * 0.3
}

/// Starts for the seed stream that swing two neighbouring children toward each other
/// hardest: `spawn_children` draws one seed per child and `spawn_asteroid` one more, so
/// child `i` jitters by `start + 1 + 2i`. Picked from a million starts; the stream's
/// hash never puts two such neighbours at the ±0.15 rad extreme together, and these are
/// the closest it comes (about 0.115 rad each, inward).
fn inward_extreme_starts(count: usize) -> Vec<u32> {
    let mut best: Vec<(f32, u32)> = (0..1_000_000u32)
        .map(|start| {
            let swing = (0..count - 1)
                .map(|left| jitter_for(start + 1 + 2 * left as u32).min(-jitter_for(start + 3 + 2 * left as u32)))
                .fold(f32::MIN, f32::max);
            (swing, start)
        })
        .collect();
    best.sort_by(|a, b| b.0.total_cmp(&a.0));
    best.into_iter().take(20).map(|(_, start)| start).collect()
}

#[test]
fn wrap_position_passes_through_inbounds_points() {
    let p = Vec2::new(120.0, -200.0);
    assert_eq!(wrap_position(p, HALF, Vec2::splat(10.0)), p);
}

#[test]
fn wrap_position_wraps_horizontally_preserving_y() {
    let margin = 12.0;
    let off_right = Vec2::new(HALF.x + margin + 1.0, 42.0);
    let wrapped = wrap_position(off_right, HALF, Vec2::splat(margin));
    assert_eq!(wrapped.y, 42.0);
    assert_eq!(wrapped.x, -(HALF.x + margin));

    let off_left = Vec2::new(-(HALF.x + margin + 1.0), -13.0);
    let wrapped = wrap_position(off_left, HALF, Vec2::splat(margin));
    assert_eq!(wrapped.x, HALF.x + margin);
    assert_eq!(wrapped.y, -13.0);
}

#[test]
fn wrap_position_wraps_vertically_only_beyond_margin() {
    let margin = 20.0;
    // Just past the window edge but inside the margin: still visible-ish,
    // no wrap yet (the entity exits fully before reappearing).
    let barely_out = Vec2::new(0.0, HALF.y + margin - 1.0);
    assert_eq!(wrap_position(barely_out, HALF, Vec2::splat(margin)), barely_out);

    let fully_out = Vec2::new(0.0, HALF.y + margin + 1.0);
    assert_eq!(wrap_position(fully_out, HALF, Vec2::splat(margin)), Vec2::new(0.0, -(HALF.y + margin)));
}

/// A meatieroid that drifts off the top at a shallow angle is back in view from below as soon
/// as his body is off, not once his fists would be if he were standing on one.
#[test]
fn a_meatieroid_is_never_hidden_above_or_below_the_field() {
    for size in [AsteroidSize::Large, AsteroidSize::Medium, AsteroidSize::Small] {
        let mut harness = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
        let rock = harness.context(|game, ctx| {
            let start = Vec2::new(-300.0, HALF.y + size.radius() - 2.0);
            game.spawn_asteroid(ctx.world, size, start, Vec2::new(80.0, 2.0), Tumble::from_seed(size, 0), wave_machine())
        });
        let mut hidden: f32 = 0.0;
        for _ in 0..240 {
            harness.step(DT, &[]);
            let position = harness.world().get::<Transform2D>(rock).expect("alive").position;
            hidden += if position.y.abs() > HALF.y + size.radius() { DT } else { 0.0 };
        }
        let position = harness.world().get::<Transform2D>(rock).expect("alive").position;
        assert!(position.y < 0.0, "{size:?} never came round");
        assert!(hidden < 1.0, "{size:?} was out of sight for {hidden} s");
    }
}

#[test]
fn split_spec_matrix_across_modes() {
    for mode in [ChaosMode::Normal, ChaosMode::Insane] {
        assert_eq!(split_spec(AsteroidSize::Large, mode), Some((AsteroidSize::Medium, 2)));
    }
    for mode in [ChaosMode::Ridiculous, ChaosMode::Insiculous] {
        assert_eq!(
            split_spec(AsteroidSize::Large, mode),
            Some((AsteroidSize::Medium, 3)),
            "{mode:?} must split large rocks three ways"
        );
    }
    for mode in ChaosMode::ALL {
        assert_eq!(split_spec(AsteroidSize::Medium, mode), Some((AsteroidSize::Small, 2)));
        assert_eq!(split_spec(AsteroidSize::Small, mode), None);
    }
}

#[test]
fn split_velocity_is_deterministic_and_children_diverge() {
    let parent = Vec2::new(80.0, 0.0);
    let a = split_velocity(parent, 0, 2, 42);
    let b = split_velocity(parent, 1, 2, 43);
    assert_eq!(a, split_velocity(parent, 0, 2, 42), "same seed, same result");
    let angle_between = a.angle_to(b).abs();
    assert!(angle_between > 0.3, "children must fan out, got {angle_between} rad");
    assert!(a.length() > parent.length(), "children fly faster than the parent");
}

#[test]
fn wave_count_grows_caps_and_splits_chaos_axes() {
    // Growth and cap.
    assert_eq!(wave_asteroid_count(1, ChaosMode::Normal), WAVE_BASE_ASTEROIDS);
    assert_eq!(wave_asteroid_count(2, ChaosMode::Normal), WAVE_BASE_ASTEROIDS + 1);
    assert_eq!(wave_asteroid_count(99, ChaosMode::Normal), WAVE_MAX_ASTEROIDS);
    // Insane buffs speed, not count; Ridiculous buffs count, not speed.
    assert_eq!(wave_asteroid_count(1, ChaosMode::Insane), WAVE_BASE_ASTEROIDS);
    assert_eq!(
        wave_asteroid_count(1, ChaosMode::Ridiculous),
        WAVE_BASE_ASTEROIDS + RIDICULOUS_EXTRA_ASTEROIDS
    );
    assert_eq!(
        wave_asteroid_count(1, ChaosMode::Insiculous),
        WAVE_BASE_ASTEROIDS + RIDICULOUS_EXTRA_ASTEROIDS
    );
}

#[test]
fn asteroid_speed_stays_in_range_and_insane_multiplies() {
    for size in [AsteroidSize::Large, AsteroidSize::Medium, AsteroidSize::Small] {
        let (min, max) = size.speed_range();
        for seed in 0..50 {
            let normal = asteroid_speed(size, seed, ChaosMode::Normal);
            assert!(normal >= min && normal <= max, "{size:?} speed {normal} outside [{min},{max}]");
            let insane = asteroid_speed(size, seed, ChaosMode::Insane);
            assert!((insane - normal * INSANE_SPEED_MULT).abs() < 0.001);
            assert_eq!(asteroid_speed(size, seed, ChaosMode::Ridiculous), normal);
        }
    }
}

#[test]
fn spawn_position_respects_safe_distance_for_adversarial_ships() {
    // Center, near every border midpoint, and near a corner.
    let ships = [
        Vec2::ZERO,
        Vec2::new(0.0, HALF.y - 10.0),
        Vec2::new(0.0, -(HALF.y - 10.0)),
        Vec2::new(HALF.x - 10.0, 0.0),
        Vec2::new(-(HALF.x - 10.0), 0.0),
        Vec2::new(HALF.x - 5.0, HALF.y - 5.0),
    ];
    for ship in ships {
        for seed in 0..200 {
            let pos = spawn_position(seed, &[ship]);
            assert!(
                pos.distance(ship) >= SAFE_SPAWN_DIST,
                "seed {seed}: spawn {pos:?} within safe distance of ship {ship:?}"
            );
            assert!(
                pos.x.abs() <= HALF.x + 0.001 && pos.y.abs() <= HALF.y + 0.001,
                "spawn {pos:?} must sit on the window border"
            );
        }
    }
    // Deterministic.
    assert_eq!(spawn_position(9, &[Vec2::ZERO]), spawn_position(9, &[Vec2::ZERO]));
}

/// Co-op waves must keep clear of BOTH ships at once, not just one.
#[test]
fn wave_rocks_spawn_clear_of_both_ships() {
    let mut game = AsteroidsGame::default();
    let mut world = World::new();
    game.mode = GameMode::TwoPlayerCoop;

    let (p0, f0) = ship_spawn_pose(2, 0);
    let (p1, f1) = ship_spawn_pose(2, 1);
    game.ships.push(ShipState { heading: f0, ..ShipState::new(ship_at(&mut world, p0)) });
    game.ships.push(ShipState { heading: f1, ..ShipState::new(ship_at(&mut world, p1)) });

    game.wave = 4;
    game.spawn_wave(&mut world);

    assert_eq!(game.asteroids.len(), wave_asteroid_count(4, ChaosMode::Normal));
    for rock in &game.asteroids {
        let pos = world.get::<Transform2D>(rock.entity).expect("rock has a transform").position;
        assert!(pos.distance(p0) >= SAFE_SPAWN_DIST, "rock {pos:?} too close to P1 at {p0:?}");
        assert!(pos.distance(p1) >= SAFE_SPAWN_DIST, "rock {pos:?} too close to P2 at {p1:?}");
    }
}

#[test]
fn size_tables_are_monotonic() {
    const { assert!(ASTEROID_RADII[0] > ASTEROID_RADII[1] && ASTEROID_RADII[1] > ASTEROID_RADII[2]) };
    // Smaller rocks are harder targets, so they pay more.
    const { assert!(ASTEROID_SCORES[0] < ASTEROID_SCORES[1] && ASTEROID_SCORES[1] < ASTEROID_SCORES[2]) };
}

/// Two solid rocks on a collision course must bounce off each other
/// (elastic restitution) — their approach velocities reverse.
#[test]
fn asteroids_bounce_off_each_other() {
    let mut game = AsteroidsGame::default();
    let mut world = World::new();

    let a = game.spawn_asteroid(
        &mut world, AsteroidSize::Medium, Vec2::new(-120.0, 0.0), Vec2::new(100.0, 0.0), Tumble::from_seed(AsteroidSize::Medium, 0), wave_machine());
    let b = game.spawn_asteroid(
        &mut world, AsteroidSize::Medium, Vec2::new(120.0, 0.0), Vec2::new(-100.0, 0.0), Tumble::from_seed(AsteroidSize::Medium, 0), wave_machine());

    let mut bounced = false;
    for _ in 0..240 {
        game.physics.update(&mut world, DT);
        let va = game.physics.get_body_velocity(a).map(|(v, _)| v).unwrap_or(Vec2::ZERO);
        let vb = game.physics.get_body_velocity(b).map(|(v, _)| v).unwrap_or(Vec2::ZERO);
        if va.x < -1.0 && vb.x > 1.0 {
            bounced = true;
            break;
        }
    }
    assert!(bounced, "solid rocks on a collision course must bounce apart");
}

/// Screen-wrap proof: writing `Transform2D.position` on a live dynamic body
/// teleports it in rapier AND preserves its velocity — the mechanism every
/// screen wrap in the game relies on.
#[test]
fn transform_write_teleports_live_body_preserving_velocity() {
    let mut game = AsteroidsGame::default();
    let mut world = World::new();

    let vel = Vec2::new(120.0, 30.0);
    let rock = game.spawn_asteroid(
        &mut world, AsteroidSize::Medium, Vec2::new(300.0, 0.0), vel, Tumble::from_seed(AsteroidSize::Medium, 0), wave_machine());
    for _ in 0..10 {
        game.physics.update(&mut world, DT);
    }
    let (vel_before, _) =
        game.physics.get_body_velocity(rock).expect("rock body must exist");

    // Teleport to the far side, exactly what wrap_entities does.
    let target = Vec2::new(-380.0, 0.0);
    world.get_mut::<Transform2D>(rock).expect("rock has a transform").position = target;
    game.physics.update(&mut world, DT);

    let pos = world.get::<Transform2D>(rock).expect("rock has a transform").position;
    assert!(
        (pos - target).length() < 10.0,
        "body must teleport to the written position, ended at {pos:?}"
    );
    let (vel_after, _) =
        game.physics.get_body_velocity(rock).expect("rock body must exist");
    assert!((vel_after - vel_before).length() < 1.0, "teleport must preserve linear velocity");
}

/// `spawn_wave` places the right number of large rocks, all outside the
/// safe radius around the ship.
#[test]
fn spawn_wave_respects_count_and_safe_distance() {
    let mut game = AsteroidsGame::default();
    let mut world = World::new();
    let ship = ship_at(&mut world, Vec2::ZERO);
    game.ships.push(ShipState::new(ship));

    game.wave = 3;
    game.chaos_mode = ChaosMode::Ridiculous;
    game.spawn_wave(&mut world);

    assert_eq!(game.asteroids.len(), wave_asteroid_count(3, ChaosMode::Ridiculous));
    for rock in &game.asteroids {
        let pos = world.get::<Transform2D>(rock.entity).expect("rock has a transform").position;
        assert!(
            pos.distance(Vec2::ZERO) >= SAFE_SPAWN_DIST,
            "rock at {pos:?} spawned inside the safe radius"
        );
        assert_eq!(rock.size, AsteroidSize::Large);
    }
}

/// The body radii, the sprite offsets and the wrap margins are the measured numbers
/// (`art_tests.rs` re-measures them from the pixels).
#[test]
fn the_size_table_is_the_measured_bodies() {
    assert_eq!(ASTEROID_RADII, [29.5, 18.5, 11.5], "the drawn bodies' radii");
    for size in [AsteroidSize::Large, AsteroidSize::Medium, AsteroidSize::Small] {
        let sheet = size.art().sheet;
        let (top_left, bottom_right) = sheet.bounds;
        assert_eq!(bottom_right - top_left, Vec2::splat(2.0 * size.radius()), "{size:?}'s box is its body circle's");
        assert_eq!(sheet.sprite_offset(), Vec2::new(-0.5, 1.5), "{size:?}'s body centre sits on the entity");
        assert!(sheet.is_within_cell(), "{size:?}");
        assert!(MEATIEROID_REACH[size.idx()].x > size.radius(), "{size:?} wraps by its fist, past its body");
    }
    assert_eq!(MEATIEROID_REACH, [Vec2::new(51.5, 29.5), Vec2::new(33.5, 18.5), Vec2::new(20.5, 12.5)]);
    assert_eq!(SHIP_COLLIDER_RADIUS, 11.0);
    assert_eq!(MUZZLE_OFFSET, PAN_SPOUT_REACH + 4.0, "a shot leaves just past the spout");
}

/// A split's children are born clear of each other through the real spawn path, for
/// both the two-way split and the Ridiculous three-way. Placed along the unjittered fan,
/// a child is born at the same spot whatever its velocity's jitter — so starts that
/// swing two neighbours toward each other hardest, which once closed the fan and
/// overlapped the siblings, cannot move them.
#[test]
fn split_children_are_born_clear_of_each_other() {
    let parent_vel = Vec2::new(60.0, 25.0);
    let base = parent_vel.y.atan2(parent_vel.x);
    for (chaos, size) in [
        (ChaosMode::Normal, AsteroidSize::Large),
        (ChaosMode::Ridiculous, AsteroidSize::Large),
        (ChaosMode::Normal, AsteroidSize::Medium),
    ] {
        let count = split_spec(size, chaos).expect("a large or medium splits").1;
        let extremes = inward_extreme_starts(count);
        let birthplaces: Vec<Vec2> = split_once(chaos, size, parent_vel, 0).into_iter().map(|(position, _, _)| position).collect();
        for start in extremes.iter().copied().chain(0..500) {
            let children = split_once(chaos, size, parent_vel, start);
            assert_eq!(children.len(), count);
            for (index, &(position, velocity, _)) in children.iter().enumerate() {
                assert!(position.distance(birthplaces[index]) < 1e-3, "{chaos:?} {size:?} start {start}: child {index} moved with its jitter");
                let fan = base + (index as f32 - (count as f32 - 1.0) / 2.0) * SPLIT_SPREAD;
                let jitter = (velocity.y.atan2(velocity.x) - fan + PI).rem_euclid(TAU) - PI;
                assert!(jitter.abs() <= 0.15 + 1e-4, "the velocity keeps the split's own jitter");
            }
            for index in 0..count - 1 {
                let (left, _, left_size) = children[index];
                let (right, _, right_size) = children[index + 1];
                let gap = left.distance(right) - left_size.radius() - right_size.radius();
                assert!(gap > 1.5, "{chaos:?} {size:?} start {start}: siblings {index} and {} clear by only {gap}", index + 1);
            }
        }
        let swing = extremes.iter()
            .map(|&start| (0..count - 1).map(|left| jitter_for(start + 1 + 2 * left as u32).min(-jitter_for(start + 3 + 2 * left as u32))).fold(f32::MIN, f32::max))
            .fold(f32::MIN, f32::max);
        assert!(swing > 0.11, "{chaos:?} {size:?}: the chosen starts swing a pair inward by {swing} rad at best");
    }
}

#[test]
fn split_offsets_follow_the_unjittered_fan() {
    let parent_vel = Vec2::new(0.0, 80.0);
    let large = split_offset(parent_vel, AsteroidSize::Large, AsteroidSize::Medium, 0, 2);
    assert!((large.length() - 44.53).abs() < 0.01, "a large's children sit 44.5 px out, got {}", large.length());
    let medium = split_offset(parent_vel, AsteroidSize::Medium, AsteroidSize::Small, 1, 2);
    assert!((medium.length() - 28.44).abs() < 0.01, "a medium's children sit 28.4 px out, got {}", medium.length());
    let bearing = large.y.atan2(large.x);
    assert!((bearing - (FRAC_PI_2 - SPLIT_SPREAD / 2.0)).abs() < 1e-5, "child 0 sits half a spread clockwise of the parent's heading");
}

/// A split's children are born flexing: `attack`, then `tumble`.
#[test]
fn split_children_run_the_flex_machine() {
    let machine = child_machine();
    assert_eq!(machine.state(), ATTACK);
    assert_eq!(wave_machine().state(), TUMBLE);
}

/// The rocks of a real wave, whatever its size, start evenly out of step, and waves mix both
/// directions and many paces: the seed stream's stride once made a whole wave roll as one.
#[test]
fn a_wave_rolls_out_of_step_and_both_ways_round() {
    let (mut mixed_waves, mut waves, mut backwards_rocks, mut rocks) = (0, 0, 0, 0);
    for chaos in [ChaosMode::Normal, ChaosMode::Insiculous] {
        let mut harness = empty_field(GameMode::SinglePlayer, chaos);
        for wave in (1..=8).cycle().take(24) {
            harness.context(|game, ctx| {
                game.destroy_all_asteroids(ctx.world);
                game.wave = wave;
                game.spawn_wave(ctx.world);
            });
            let count = harness.game().asteroids.len();
            let mut rolls: Vec<(u32, bool, f32)> = harness.game().asteroids.iter().map(|rock| {
                assert_eq!(harness.world().get::<ClipStateMachine>(rock.entity).expect("a machine").state(), TUMBLE);
                let animation = harness.world().get::<SpriteAnimation>(rock.entity).expect("animated");
                let (_, clip) = animation.clips.iter().find(|(name, _)| name == TUMBLE).expect("the sheet draws it");
                let (cells, drawn) = (&clip.frame_indices, clip.frame_indices.len() as u32);
                let first = clip.frame_indices.iter().min().expect("frames");
                (cells[0] - first, (cells[0] + drawn - cells[1]) % drawn == 1, drawn as f32 / clip.fps)
            }).collect();
            let (quickest, slowest) = TUMBLE_SECONDS[AsteroidSize::Large.idx()];
            assert!(rolls.iter().all(|roll| (quickest - 1e-3..=slowest + 1e-3).contains(&roll.2)), "{rolls:?}");
            let spread = rolls.iter().map(|roll| roll.2).fold(f32::MIN, f32::max) - rolls.iter().map(|roll| roll.2).fold(f32::MAX, f32::min);
            assert!(spread > 0.02, "a wave rolls at one pace: {rolls:?}");
            let backwards = rolls.iter().filter(|roll| roll.1).count();
            backwards_rocks += backwards;
            rocks += count;
            waves += 1;
            mixed_waves += usize::from(backwards > 0 && backwards < count);

            rolls.sort_by_key(|roll| roll.0);
            for (index, roll) in rolls.iter().enumerate() {
                assert_eq!(roll.0, (index * 24 / count) as u32, "{count} rocks start unevenly: {rolls:?}");
            }
        }
    }
    assert!((rocks / 3..=rocks * 2 / 3).contains(&backwards_rocks), "{backwards_rocks} of {rocks} roll backwards");
    assert!(mixed_waves * 4 >= waves * 3, "only {mixed_waves} of {waves} waves roll both ways round");
}
