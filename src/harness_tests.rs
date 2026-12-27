//! The whole game driven through the engine's harness: the real frame, the real spawn
//! paths and the synced art, with no window. Each test places what it needs on an
//! emptied field.

use engine_core::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::art::*;
use crate::spawning::{wave_machine, Tumble};
use crate::test_support::*;
use crate::types::*;

const HEADING_STEP: f32 = TAU / HEADINGS as f32;

/// The ship's drawn clip after the last frame.
fn ship_clip(harness: &engine_core::test_support::GameHarness<AsteroidsGame>, index: usize) -> String {
    let entity = harness.game().ships[index].entity.expect("the ship is alive");
    harness.world().get::<SpriteAnimation>(entity)
        .and_then(|animation| animation.current_clip.clone())
        .expect("the ship has a pose")
}

/// A meatieroid's roll is drawn, never turned: over one somersault every drawn frame shows
/// once, in order from where he started and the way round he rolls, and the sprite stays
/// upright on the entity.
#[test]
fn a_meatieroid_rolls_through_the_drawn_somersault() {
    let drawn: Vec<u32> = sidecar(&MEATIEROID_LARGE).sheet.clips.iter()
        .find(|(name, _)| name == TUMBLE).expect("the sheet draws it").1.frame_indices.clone();
    let count = drawn.len();
    for (backwards, start) in [(false, 0.0), (true, 0.0), (false, 0.5), (true, 0.75), (true, 1.0)] {
        let mut harness = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
        let tumble = Tumble { seconds: 1.8, backwards, start };
        let rock = harness.context(|game, ctx| {
            game.spawn_asteroid(ctx.world, AsteroidSize::Large, Vec2::new(200.0, 120.0), Vec2::ZERO, tumble, wave_machine())
        });
        let mut shown: Vec<u32> = Vec::new();
        for _ in 0..(1.78 / FRAME) as usize {
            harness.step(FRAME, &[]);
            let animation = harness.world().get::<SpriteAnimation>(rock).expect("animated");
            let cell = animation.active_clip().expect("rolling").frame_indices[animation.current_frame];
            let sprite = harness.world().get::<Sprite>(rock).expect("drawn");
            assert_eq!(Some(sprite.tex_region), animation.current_uv(), "the sprite shows another cell");
            if shown.last() != Some(&cell) {
                shown.push(cell);
            }
            assert_eq!(harness.world().get::<Transform2D>(rock).map(|t| t.rotation), Some(0.0), "the body turned");
            assert_eq!(sprite.offset, MEATIEROID_LARGE.sprite_offset());
        }
        assert!(!harness.world().get::<RigidBody>(rock).expect("a body").can_rotate, "a knock could turn him");
        let first = (start * count as f32) as usize;
        let expected: Vec<u32> = (0..count)
            .map(|step| drawn[if backwards { count + first % count - step } else { first + step } % count])
            .collect();
        assert_eq!(shown, expected, "{tumble:?}");
    }
}

/// A shot leaves along the drawn heading: fired on each diagonal, it hits a small
/// meatieroid placed on that line.
#[test]
fn a_shot_on_each_diagonal_hits_what_lies_on_it() {
    for heading_index in [2usize, 6, 10, 14] {
        let mut harness = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
        let angle = heading_index as f32 * HEADING_STEP;
        let direction = Vec2::new(angle.cos(), angle.sin());
        harness.context(|game, _| game.ships[0].heading = angle + 0.05);
        let target = place_meatieroid(&mut harness, AsteroidSize::Small, direction * 150.0);

        harness.step(FRAME, &[press(KeyCode::Space)]);
        harness.step(FRAME, &[release(KeyCode::Space)]);
        for _ in 0..40 {
            harness.step(FRAME, &[]);
        }
        assert!(!alive(&harness, target), "heading {heading_index:02}: the shot missed");
        assert_eq!(harness.game().ships[0].score, AsteroidSize::Small.score(), "heading {heading_index:02}");
        assert_eq!(ship_clip(&harness, 0), IDLE_HEADINGS[heading_index], "the ship is drawn on the heading it fired along");
    }
}

/// A split's children are born flexing, roll away facing us, and are still there a second
/// later — the flex never despawns them. The shattered parent's `die` plays out and ends.
#[test]
fn split_children_flex_then_tumble_and_live_on() {
    let mut harness = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
    let parent = place_meatieroid(&mut harness, AsteroidSize::Large, Vec2::new(-250.0, 150.0));
    harness.context(|game, ctx| game.shatter_asteroid(ctx, 0, parent));
    let children: Vec<EntityId> = harness.game().asteroids.iter().map(|rock| rock.entity).collect();
    assert_eq!(children.len(), 2);
    let die = *harness.game().transient_visuals.last().expect("the parent's die plays");
    assert_eq!(machine_state(&harness, die), DIE);
    assert!(harness.world().get::<Collider>(die).is_none(), "a die never collides");

    harness.step(FRAME, &[]);
    for &child in &children {
        assert_eq!(machine_state(&harness, child), ATTACK, "a child is born flexing");
    }
    let facing = sidecar(&MEATIEROID_MEDIUM).sheet.clips.iter()
        .find(|(name, _)| name == TUMBLE).expect("the sheet draws it").1.frame_indices[0];
    let mut entered = vec![None; children.len()];
    for _ in 0..30 {
        harness.step(FRAME, &[]);
        for (&child, entered) in children.iter().zip(&mut entered) {
            let animation = harness.world().get::<SpriteAnimation>(child).expect("animated");
            if animation.current_clip.as_deref() == Some(TUMBLE) && entered.is_none() {
                *entered = Some(animation.active_clip().expect("rolling").frame_indices[animation.current_frame]);
            }
        }
    }
    assert_eq!(entered, vec![Some(facing); children.len()], "a child rolls on from the way he faced");
    for &child in &children {
        assert_eq!(machine_state(&harness, child), TUMBLE, "the flex rolls into the somersault");
    }
    for _ in 0..60 {
        harness.step(FRAME, &[]);
    }
    for &child in &children {
        assert!(alive(&harness, child), "a child outlives its flex");
    }
    assert!(!alive(&harness, die), "the die ended itself");
    assert!(harness.game().transient_visuals.is_empty(), "an ended one-shot is forgotten without a restart");
}

/// A lost life's crash plays detached where the ship was, turned to its drawn heading;
/// the ship itself respawns at its spawn point on heading 04 with its body unturned.
#[test]
fn a_lost_life_crashes_where_the_ship_was_and_respawns_facing_up() {
    let mut harness = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
    let crash_spot = Vec2::new(120.0, -60.0);
    harness.context(|game, ctx| {
        game.ships[0].heading = 3.0 * HEADING_STEP;
        let ship = game.ships[0].entity.expect("the ship is alive");
        ctx.world.get_mut::<Transform2D>(ship).expect("a transform").position = crash_spot;
    });
    harness.step(FRAME, &[]);
    let lives = harness.game().ships[0].lives;
    let ship_spot = position_of(&harness, harness.game().ships[0].entity.expect("alive"));
    place_meatieroid(&mut harness, AsteroidSize::Small, ship_spot);
    harness.step(FRAME, &[]);

    assert_eq!(harness.game().ships[0].lives, lives - 1, "the meatieroid took a life");
    let crash = *harness.game().transient_visuals.last().expect("the crash plays");
    assert_eq!(machine_state(&harness, crash), CRASH);
    let crash_transform = *harness.world().get::<Transform2D>(crash).expect("the crash is placed");
    assert!(crash_transform.position.distance(ship_spot) < 1e-3, "the crash plays where the ship was");
    assert!((crash_transform.rotation - 3.0 * HEADING_STEP).abs() < 1e-5, "the crash turns to the drawn heading");
    assert!(harness.world().get::<Collider>(crash).is_none(), "a crash never collides");
    assert!(harness.world().get::<RigidBody>(crash).is_none(), "a crash is detached from physics");

    let ship = harness.game().ships[0].entity.expect("a life remains");
    assert_eq!(harness.game().ships[0].heading, FRAC_PI_2, "the ship respawns facing up");
    harness.step(FRAME, &[]);
    assert_eq!(ship_clip(&harness, 0), "idle_04");
    assert_eq!(harness.world().get::<Transform2D>(ship).map(|t| t.rotation), Some(0.0), "the body never turns");
    assert!(position_of(&harness, ship).length() < 1.0, "the ship respawns at the centre");
}

/// Each pilot keeps a distinct entity identity when both wear the same pan.
#[test]
fn coop_ships_keep_their_seat_identity() {
    let mut harness = empty_field(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    harness.step(FRAME, &[]);
    for (index, pilot) in [(0, Pilot::One), (1, Pilot::Two)] {
        let ship = harness.game().ships[index].entity.expect("alive");
        let name = harness.world().get::<Name>(ship).map(|name| name.as_str().to_string());
        assert_eq!(name.as_deref(), Some(pilot.art().name));
        assert_eq!(ship_clip(&harness, index), "idle_04");
    }
}

/// A restart or a quit ends every one-shot still playing.
#[test]
fn a_restart_or_a_quit_ends_every_one_shot() {
    for quit in [false, true] {
        let mut harness = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
        let parent = place_meatieroid(&mut harness, AsteroidSize::Medium, Vec2::new(-250.0, 150.0));
        harness.context(|game, ctx| game.shatter_asteroid(ctx, 0, parent));
        let ship_spot = position_of(&harness, harness.game().ships[0].entity.expect("alive"));
        place_meatieroid(&mut harness, AsteroidSize::Small, ship_spot);
        harness.step(FRAME, &[]);
        let one_shots = harness.game().transient_visuals.clone();
        assert_eq!(one_shots.len(), 2, "a die and a crash are playing");

        harness.context(|game, ctx| if quit { game.reset_to_title(ctx.world) } else { game.start_game(ctx) });
        assert!(harness.game().transient_visuals.is_empty());
        for entity in one_shots {
            assert!(!alive(&harness, entity), "a one-shot outlived the {}", if quit { "quit" } else { "restart" });
        }
    }
}

/// A meatieroid drifting slower than physics' sleep threshold (40 px/s) keeps drifting: in space nothing comes to rest, and one that fell asleep would stop dead
/// for the rest of the wave.
#[test]
fn a_slow_meatieroid_never_stops() {
    let mut harness = empty_field(GameMode::SinglePlayer, ChaosMode::Normal);
    let velocity = Vec2::new(35.0, 0.0);
    let rock = harness.context(|game, ctx| {
        game.spawn_asteroid(ctx.world, AsteroidSize::Large, Vec2::new(-200.0, -150.0), velocity, Tumble::from_seed(AsteroidSize::Large, 0), wave_machine())
    });
    for _ in 0..360 {
        harness.step(FRAME, &[]);
    }
    let (drift, _) = harness.game().physics.get_body_velocity(rock).expect("the meatieroid has a body");
    assert!((drift - velocity).length() < 0.01, "after six seconds it moves at {drift:?}");
}
