//! Meatieroids' music: the original *Meteor Sizzle*, which the engine's conductor
//! plays as a song.
//!
//! The background — a five-beat space-rock riff over driving bass, drums and lead answers
//! — plays by itself from `init` on, through the menus and under the pause menu. Seven moments
//! trigger the song's bindings, each on the source [`Music::play`] names for it; a move in the
//! pause menu jams the `jam` counter-line. The rules every game's song shares are the engine's `GameMusic` (its `start`
//! is called on `game`); what is here is the game's moments and counts. A frame sends
//! each ship's thrust then its shot, then the breaks (and a life inside one), then the crashes,
//! then the wave.

use engine_core::prelude::*;

use crate::types::AsteroidSize;

/// The song under the asset base: an agent's first cut, under `ai/music` until a person's
/// pass promotes it.
pub(crate) const SONG_PATH: &str = "ai/music/ai_meatieroids.mid";
/// The song's nine bindings: one per meatieroid size on the one `theme` part, the five other
/// moments, and the pause menu's jam.
pub(crate) const SHOT_BINDING: &str = "shot";
pub(crate) const LARGE_BINDING: &str = "large";
pub(crate) const MEDIUM_BINDING: &str = "medium";
pub(crate) const SMALL_BINDING: &str = "small";
pub(crate) const THRUST_BINDING: &str = "thrust";
pub(crate) const CRASH_BINDING: &str = "crash";
pub(crate) const WAVE_BINDING: &str = "wave";
pub(crate) const LIFE_BINDING: &str = "life";
pub(crate) const MENU_BINDING: &str = "menu";
/// A moment the game plays, with the entity whose source it plays on where it has one: a
/// ship's shot, a meatieroid of a size broken, a ship's thrust starting, a ship lost, the
/// next wave arriving, an extra ship earned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Moment {
    Shot(EntityId),
    Break(AsteroidSize),
    Thrust(EntityId),
    Crash,
    Wave,
    Life,
}

/// What the game itself sent, beside the conductor's counters: what a listener's ear is
/// checked against. The counts run for the session; a match start never resets them. The
/// jam is counted by `GameMusic`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct MusicCounts {
    pub(crate) shots: u64,
    /// Broken meatieroids by `AsteroidSize::idx`: large, medium, small.
    pub(crate) broken: [u64; 3],
    pub(crate) thrusts: u64,
    pub(crate) crashes: u64,
    pub(crate) waves: u64,
    pub(crate) lives: u64,
}

/// See the module docs.
#[derive(Debug, Clone)]
pub(crate) struct Music {
    pub(crate) game: GameMusic,
    pub(crate) counts: MusicCounts,
    /// The bindings this frame triggered, in the order the game sent them: production's
    /// call order recorded for the same-frame order tests, never reconstructed.
    #[cfg(test)]
    pub(crate) triggered: Vec<&'static str>,
}

impl Default for Music {
    fn default() -> Self {
        Self {
            game: GameMusic::new(SONG_PATH, "meatieroids", "MEATIEROIDS_TELEMETRY"),
            counts: MusicCounts::default(),
            #[cfg(test)]
            triggered: Vec::new(),
        }
    }
}

impl Music {
    /// Trigger `moment`'s binding and count it. A broken meatieroid is gone in that call and a
    /// lost ship's last life takes its body with it, so a break, a crash, a wave and a life
    /// ring on the game's source; a shot's and a thrust's notes end with their ship.
    pub(crate) fn play(&mut self, ctx: &mut GameContext, moment: Moment) {
        let counts = &mut self.counts;
        let (binding, entity, count) = match moment {
            Moment::Shot(ship) => (SHOT_BINDING, Some(ship), &mut counts.shots),
            Moment::Break(size) => (break_binding(size), None, &mut counts.broken[size.idx()]),
            Moment::Thrust(ship) => (THRUST_BINDING, Some(ship), &mut counts.thrusts),
            Moment::Crash => (CRASH_BINDING, None, &mut counts.crashes),
            Moment::Wave => (WAVE_BINDING, None, &mut counts.waves),
            Moment::Life => (LIFE_BINDING, None, &mut counts.lives),
        };
        *count += 1;
        let source = if let Some(entity) = entity { ctx.sources.entity(entity) } else { ctx.sources.game() };
        #[cfg(test)]
        self.triggered.push(binding);
        ctx.sources.trigger(ctx.audio, binding, source);
    }

    /// The pause menu's frame: a move up or down jams one unit of the counter-line.
    pub(crate) fn follow_pause(&mut self, ctx: &mut GameContext, paused: bool) {
        if self.game.follow_pause(ctx, paused, MENU_BINDING) {
            #[cfg(test)]
            self.triggered.push(MENU_BINDING);
        }
    }

    /// Every frame, whatever the state: the engine's frame ring, telemetry and refusal
    /// lines, the telemetry ending in the game's counts.
    pub(crate) fn update(&mut self, ctx: &mut GameContext) {
        #[cfg(test)]
        self.triggered.clear();
        let (counts, jam_units) = (self.counts, self.game.jam_units());
        let [large, medium, small] = counts.broken;
        self.game.update(ctx, || {
            format!(
                "shots={} broken={} large={large} medium={medium} small={small} thrusts={} crashes={} waves={} lives={} jam_units={jam_units}",
                counts.shots, large + medium + small, counts.thrusts, counts.crashes, counts.waves, counts.lives
            )
        });
    }
}

/// The binding a broken meatieroid of `size` plays on the shared theme: the big ones low.
fn break_binding(size: AsteroidSize) -> &'static str {
    match size {
        AsteroidSize::Large => LARGE_BINDING,
        AsteroidSize::Medium => MEDIUM_BINDING,
        AsteroidSize::Small => SMALL_BINDING,
    }
}
