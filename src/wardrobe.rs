//! A pilot keeps the seat's shot and depth when changing pans.
use crate::art::*;
use crate::types::{AsteroidsGame, GameMode, GameState, Sheets};
use engine_core::{
    players::Roster,
    players_menu::{wear, Choice, Entry, Preview, Wardrobe},
    prelude::*,
};

const POSES: [Choice; 3] = [
    Choice::new(IDLE, "players.pose.idle", "Coast"),
    Choice::new("thrust", "players.pose.thrust", "Thrust"),
    Choice::new(CRASH, "players.pose.crash", "Crash"),
];

#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn optional_asset(path: &str) -> bool {
    engine_core::players_menu::SheetLook::optional_asset(&PAN_ART, path)
}

pub(crate) fn load(ctx: &mut GameContext, sheets: &Sheets) -> Wardrobe<SpriteSheet> {
    let roster = if cfg!(any(test, feature = "editor")) || !ctx.settings.has_game_slot() {
        Roster::default()
    } else {
        Roster::for_game("meatieroids")
    };
    load_pilots(ctx, sheets, roster)
}

pub(crate) fn load_pilots(
    ctx: &mut GameContext,
    sheets: &Sheets,
    roster: Roster,
) -> Wardrobe<SpriteSheet> {
    Wardrobe::load_sheets(roster, ctx.assets, &sheets.pans[0], &PAN_ART, &POSES)
        .expect("the required skillet and its poses")
}

/// Use the same clock for the heading and its two frames. Sampling the
/// rounded sidecar fps a second time would make them drift apart.
pub(crate) fn preview_pose(preview: Preview<'_>) -> (Preview<'_>, &'static str) {
    let (headings, duration) = match preview.pose.id {
        CRASH => return (preview, CRASH),
        "thrust" => (&THRUST_HEADINGS, THRUST_FRAME_SECONDS),
        _ => (&IDLE_HEADINGS, IDLE_FRAME_SECONDS),
    };
    let frame = (preview.seconds / duration) as i64 + i64::from(preview.frame_offset);
    let turn = frame.div_euclid(HEADING_CLIP_FRAMES as i64);
    let clip = headings[turn.rem_euclid(HEADINGS as i64) as usize];
    let pose = Preview {
        seconds: 0.,
        frame_offset: frame.rem_euclid(HEADING_CLIP_FRAMES as i64) as i32,
        ..preview
    };
    (pose, clip)
}

impl AsteroidsGame {
    pub(crate) fn human_pilots(&self) -> [bool; 2] {
        let in_match = matches!(self.state, GameState::Playing | GameState::GameOver);
        [true, !in_match || self.mode == GameMode::TwoPlayerCoop]
    }

    pub(crate) fn open_players(&mut self, ctx: &mut GameContext, entry: Entry) {
        if let Some(pilots) = &mut self.wardrobe {
            pilots.open(ctx, entry);
        }
    }

    pub(crate) fn update_players(&mut self, ctx: &mut GameContext) -> bool {
        let humans = self.human_pilots();
        let Some(pilots) = &mut self.wardrobe else {
            return false;
        };
        let update = pilots.update(ctx, humans);
        if update.refresh {
            for (index, pan) in self.sheets.pans.iter_mut().enumerate() {
                pan.clone_from(pilots.equipped(index));
                if let Some(ship) = self.ships.get(index) {
                    for entity in [ship.entity, ship.crash].into_iter().flatten() {
                        if let Some(sprite) = ctx.world.get_mut::<Sprite>(entity) {
                            wear(sprite, pan);
                        }
                    }
                }
            }
        }
        update.consumed
    }
}
