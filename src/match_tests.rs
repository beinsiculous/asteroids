//! Match scoring, co-op endings, mode descriptions, and hit pairing.

use engine_core::prelude::*;

use crate::constants::{BULLET_SPEED, EXTRA_LIFE_EVERY, STARTING_LIVES};
use crate::gameplay::{circles_overlap, coop_over, resolve_hit_pairs};
use crate::menu::mode_hint;
use crate::spawning::{wave_machine, Tumble};
use crate::test_support::{ship_at, FRAME as DT};
use crate::types::{AsteroidSize, AsteroidsGame, ShipState};

/// A fabricated started contact between two entities, for pairing tests.
fn started_contact(a: EntityId, b: EntityId) -> CollisionData {
    CollisionData {
        event: CollisionEvent { entity_a: a, entity_b: b, started: true, stopped: false },
        contacts: Vec::new(),
    }
}

#[test]
fn extra_life_grants_exactly_once_per_threshold() {
    let mut game = AsteroidsGame::default();
    game.ships.push(ShipState::default());
    let mut mgr = AchievementManager::in_memory();
    crate::achievements::register_all(&mut mgr);
    let lives = game.ships[0].lives;

    game.award_points(&mut mgr, 0, EXTRA_LIFE_EVERY - 20);
    assert_eq!(game.ships[0].lives, lives, "below the threshold: no bonus ship");
    game.award_points(&mut mgr, 0, 20);
    assert_eq!(game.ships[0].lives, lives + 1, "crossing the threshold grants one ship");
    game.award_points(&mut mgr, 0, 100);
    assert_eq!(game.ships[0].lives, lives + 1, "the same threshold never pays twice");
    game.award_points(&mut mgr, 0, EXTRA_LIFE_EVERY * 2);
    assert_eq!(game.ships[0].lives, lives + 3, "a big jump pays every threshold it crosses");
    assert!(mgr.is_unlocked(crate::achievements::SCORE_10K));
}

/// Each ship banks its own points and crosses its own extra-life thresholds;
/// one player earning a bonus ship never touches the other's lives.
#[test]
fn extra_life_thresholds_pay_per_player() {
    let mut game = AsteroidsGame::default();
    game.ships.push(ShipState::default());
    game.ships.push(ShipState::default());
    let mut mgr = AchievementManager::in_memory();
    crate::achievements::register_all(&mut mgr);
    let base = STARTING_LIVES;

    // P1 crosses a threshold; P2 does not.
    game.award_points(&mut mgr, 0, EXTRA_LIFE_EVERY);
    assert_eq!(game.ships[0].lives, base + 1, "P1 earns a bonus ship");
    assert_eq!(game.ships[1].lives, base, "P2's lives are untouched by P1's score");

    // P2 earns its own, independently.
    game.award_points(&mut mgr, 1, EXTRA_LIFE_EVERY);
    assert_eq!(game.ships[1].lives, base + 1, "P2 earns its own bonus ship");
    assert_eq!(game.ships[0].lives, base + 1, "P1 unchanged by P2's score");
}

/// The match ends only when every ship is out of lives; a single survivor
/// keeps it going. In solo the slice has one element.
#[test]
fn coop_game_over_requires_both_ships_out() {
    assert!(!coop_over(&[1, 0]), "P1 still has a life");
    assert!(!coop_over(&[0, 2]), "P2 still has lives");
    assert!(coop_over(&[0, 0]), "both out = game over");
    assert!(coop_over(&[0]), "solo: out of lives = game over");
    assert!(!coop_over(&[3]), "solo: lives remain");
}

/// A registered contact against a ship is ignored even when the same
/// bullet would resolve against a target in the candidate set.
#[test]
fn bullets_never_test_against_ships() {
    let mut world = World::new();
    let other_ship = ship_at(&mut world, Vec2::new(80.0, 0.0));
    let bullet = world.spawn().id();
    let rock = world.spawn().id();

    let bullets = [(0usize, bullet)];
    let rocks = [rock];

    let vs_ship = started_contact(bullet, other_ship);
    assert!(
        resolve_hit_pairs(&bullets, &rocks, &[vs_ship], None, |_, _| true).is_empty(),
        "a bullet touching a ship must never resolve as a hit"
    );

    let vs_rock = started_contact(bullet, rock);
    assert_eq!(
        resolve_hit_pairs(&bullets, &rocks, &[vs_rock], None, |_, _| true),
        vec![(0, bullet, rock)],
        "a bullet touching a rock resolves and is attributed to its owner"
    );
}

#[test]
fn only_the_saucer_can_score_through_an_ongoing_contact() {
    let bullet = EntityId::new();
    let saucer = EntityId::new();
    let rock = EntityId::new();
    let bullets = [(0, bullet)];
    let targets = [saucer, rock];

    let mut continuing_rock = started_contact(bullet, rock);
    continuing_rock.event.started = false;
    let mut stopping_saucer = started_contact(bullet, saucer);
    stopping_saucer.event.started = false;
    stopping_saucer.event.stopped = true;
    let misses = [continuing_rock, stopping_saucer];
    assert!(resolve_hit_pairs(&bullets, &targets, &misses, Some(saucer), |_, _| true).is_empty());
}

#[test]
fn a_stopped_saucer_contact_cannot_spend_the_shot() {
    let bullet = EntityId::new();
    let saucer = EntityId::new();
    let rock = EntityId::new();
    let mut continuing = started_contact(bullet, saucer);
    continuing.event.started = false;
    let mut stopped = started_contact(bullet, saucer);
    stopped.event.started = false;
    stopped.event.stopped = true;
    let bullets = [(0, bullet)];
    let targets = [saucer, rock];

    assert!(resolve_hit_pairs(&bullets, &targets, &[continuing.clone(), stopped.clone()], Some(saucer), |_, _| true).is_empty());
    let collisions = [continuing, stopped, started_contact(bullet, rock)];
    let hits = resolve_hit_pairs(&bullets, &targets, &collisions, Some(saucer), |_, _| true);
    assert_eq!(hits, [(0, bullet, rock)]);
}

#[test]
fn a_live_saucer_contact_keeps_event_order_when_shots_and_targets_compete() {
    let first_player_bullet = EntityId::new();
    let second_player_bullet = EntityId::new();
    let saucer = EntityId::new();
    let rock = EntityId::new();
    let mut second_player_contact = started_contact(second_player_bullet, saucer);
    second_player_contact.event.started = false;
    let mut first_player_contact = started_contact(first_player_bullet, saucer);
    first_player_contact.event.started = false;
    let bullets = [(0, first_player_bullet), (1, second_player_bullet)];
    let targets = [saucer, rock];
    let contacts = [second_player_contact, first_player_contact, started_contact(second_player_bullet, rock)];

    let hits = resolve_hit_pairs(&bullets, &targets, &contacts, Some(saucer), |_, _| true);
    assert_eq!(hits, [(1, second_player_bullet, saucer)]);
}

#[test]
fn circles_overlap_matches_radius_sum() {
    assert!(circles_overlap(Vec2::ZERO, 10.0, Vec2::new(15.0, 0.0), 6.0));
    assert!(!circles_overlap(Vec2::ZERO, 10.0, Vec2::new(17.0, 0.0), 6.0));
}

#[test]
fn every_mode_has_a_hint() {
    for mode in ChaosMode::ALL {
        assert!(!mode_hint(mode).is_empty(), "{mode:?} needs a mode-select hint");
    }
}

/// A bullet (dynamic sensor) must report a started contact against a solid
/// dynamic rock — the pair every hit in the game hangs off.
#[test]
fn bullet_registers_hit_on_dynamic_asteroid() {
    let mut game = AsteroidsGame::default();
    let mut world = World::new();

    game.ships.push(ShipState::default());
    let rock = game.spawn_asteroid(
        &mut world, AsteroidSize::Large, Vec2::new(0.0, 150.0), Vec2::ZERO, Tumble::from_seed(AsteroidSize::Large, 0), wave_machine());
    game.spawn_bullet(&mut world, 0, Vec2::ZERO, Vec2::new(0.0, BULLET_SPEED));
    let bullet = game.ships[0].bullets[0];

    let mut hit = false;
    for _ in 0..120 {
        game.physics.update(&mut world, DT);
        let events = game.physics.take_collision_events();
        if events.iter().any(|c| c.event.started && c.event.involves(bullet, rock)) {
            hit = true;
            break;
        }
    }
    assert!(hit, "bullet never registered a contact with the asteroid");
}

/// A co-op ship out of lives still scores the shots it left in flight, but a crossing
/// never gives it a life back — one with no body to fly would keep the match from ever
/// ending once the other ship goes down.
#[test]
fn an_eliminated_ship_scores_but_never_earns_a_life_back() {
    let mut game = AsteroidsGame::default();
    game.ships.push(ShipState { lives: 0, ..ShipState::default() });
    game.ships.push(ShipState { lives: 1, ..ShipState::default() });
    let mut mgr = AchievementManager::in_memory();
    crate::achievements::register_all(&mut mgr);

    game.award_points(&mut mgr, 0, EXTRA_LIFE_EVERY);
    assert_eq!(game.ships[0].score, EXTRA_LIFE_EVERY, "the parting shot still scores");
    assert_eq!(game.ships[0].lives, 0, "an eliminated ship stays out");
    game.ships[1].lives = 0;
    let lives: Vec<u32> = game.ships.iter().map(|ship| ship.lives).collect();
    assert!(coop_over(&lives), "the match ends when the last flying ship goes down");
}

#[cfg(feature = "editor")]
#[test]
fn editor_stop_then_play_runs_two_clean_coop_cycles() {
    use crate::types::GameState;
    use editor_integration::EditorGame;
    use engine_core::test_support::{GameHarness, InputEvent};

    const FRAME: f32 = 1.0 / 60.0;
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let config = crate::game_config(assets.to_str().expect("the asset path is UTF-8"));
    let prefs = std::env::temp_dir().join("insiculous_asteroids_editor_stop_play_test.json");
    let editor = EditorGame::new(AsteroidsGame::default()).with_prefs_path(prefs);
    let mut harness = GameHarness::new(editor, config);
    harness.step(FRAME, &[]);

    let tap = |harness: &mut GameHarness<EditorGame<AsteroidsGame>>, key: KeyCode| {
        harness.step(FRAME, &[InputEvent::KeyPressed(key)]);
        harness.step(FRAME, &[InputEvent::KeyReleased(key)]);
    };

    for cycle in 1..=2 {
        tap(&mut harness, KeyCode::F5);
        harness.steps(2, FRAME);
        assert_eq!(harness.game().inner().state, GameState::TitleScreen { selection: 0 }, "cycle {cycle}");
        tap(&mut harness, KeyCode::ArrowDown);
        tap(&mut harness, KeyCode::Enter);
        tap(&mut harness, KeyCode::Enter);
        harness.steps(4, FRAME);
        assert_eq!(harness.game().inner().state, GameState::Playing, "cycle {cycle} entered match");
        assert_eq!(harness.game().inner().ships.len(), 2, "cycle {cycle} spawned two ships");
        for ship in &harness.game().inner().ships {
            let entity = ship.entity.expect("live ship");
            assert!(harness.world().validate_entity(&entity).is_ok());
        }

        harness.step(
            FRAME,
            &[
                InputEvent::KeyPressed(KeyCode::ControlLeft),
                InputEvent::KeyPressed(KeyCode::ShiftLeft),
            ],
        );
        harness.step(FRAME, &[InputEvent::KeyPressed(KeyCode::KeyP)]);
        harness.step(
            FRAME,
            &[
                InputEvent::KeyReleased(KeyCode::KeyP),
                InputEvent::KeyReleased(KeyCode::ShiftLeft),
                InputEvent::KeyReleased(KeyCode::ControlLeft),
            ],
        );
        harness.step(FRAME, &[]);
        assert_eq!(harness.game().inner().state, GameState::TitleScreen { selection: 0 });
        assert!(harness.game().inner().ships.is_empty());
    }
}
