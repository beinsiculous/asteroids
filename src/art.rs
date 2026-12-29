//! The art Meatieroids draws: one `SheetSpec` per synced sheet, the clip names the
//! game types (the contract with the sidecars), one draw depth per role, and the
//! colours of the bursts and the night.
//!
//! Every box is measured from the synced PNGs; `art_tests.rs` re-measures each one, so a
//! redrawn sheet that moves a body, a pivot or a spout fails there, not on the screen.
//! Re-measure the art, never scale a sprite.

use engine_core::{players_menu::Choice, prelude::*};

use crate::types::AsteroidSize;

const PAN_CELL: Vec2 = Vec2::new(64.0, 64.0);
const SHOT_CELL: Vec2 = Vec2::new(16.0, 16.0);
pub(crate) const SPACE_TILE_PX: f32 = 64.0;

/// The center of the bowl stays on the collider through every drawn turn.
/// Mitts, handles, and flames extend beyond this common 22-pixel core.
const fn pan(path: &'static str) -> SheetSpec {
    SheetSpec {
        path,
        cell: PAN_CELL,
        bounds: (Vec2::new(21.0, 21.0), Vec2::new(43.0, 43.0)),
    }
}

pub(crate) const SPAGHETTI: SheetSpec = pan("sprites/ai_spaghetti_skillet_64x64.png");

/// A meatball dish in the pan it is cooked in.
pub(crate) struct Dish {
    pub(crate) choice: Choice,
    pub(crate) sheet: SheetSpec,
}

/// What a pilot can fly, in menu order. The first is the required fallback. Its id and the
/// second's name the pans, because players had saved them before the pans changed dishes.
pub(crate) const DISHES: [Dish; 4] = [
    Dish { choice: Choice::new("skillet", "players.look.spaghetti", "Spaghetti"), sheet: SPAGHETTI },
    Dish { choice: Choice::new("wok", "players.look.ravioli", "Ravioli"), sheet: pan("sprites/ai_ravioli_wok_64x64.png") },
    Dish { choice: Choice::new("swedish", "players.look.swedish", "Swedish meatballs"), sheet: pan("sprites/ai_swedish_wok_64x64.png") },
    Dish { choice: Choice::new("sub", "players.look.sub", "Meatball sub"), sheet: pan("sprites/ai_sub_skillet_64x64.png") },
];

/// The mitts, each worn over the handle of any pan. A mitt's cells are a pan's, frame for frame.
pub(crate) const MITTS: [(Choice, SheetSpec); 2] = [
    (Choice::new("stripe", "players.gear.stripe", "Striped mitt"), pan("sprites/ai_mitt_stripe_64x64.png")),
    (Choice::new("spot", "players.gear.spot", "Polka-dot mitt"), pan("sprites/ai_mitt_spot_64x64.png")),
];

/// The part of a pan's cell the pan and its mitt stay within, whichever way he idles.
pub(crate) const PAN_IN_CELL: Rect = Rect { x: 7.0, y: 7.0, width: 50.0, height: 50.0 };

/// Every pouring lip reaches between 17 and 18 pixels from the pivot.
pub(crate) const PAN_SPOUT_REACH: f32 = 18.0;
/// The wrap margin includes the entire exhaust plume.
pub(crate) const PAN_REACH: f32 = 30.0;

// --- the meatieroids --------------------------------------------------------------------

/// Each size's box is its round body's, not the frame's: the arms and fists swing wider
/// and are drawn, not collided. The body is a circle centred half a pixel right of and a
/// pixel and a half below its cell's centre in every `attack` and `tumble` frame.
pub(crate) const MEATIEROID_LARGE: SheetSpec = SheetSpec {
    path: "sprites/ai_meatieroid_large_3d.png",
    cell: Vec2::new(128.0, 96.0),
    bounds: (Vec2::new(35.0, 20.0), Vec2::new(94.0, 79.0)),
};
pub(crate) const MEATIEROID_MEDIUM: SheetSpec = SheetSpec {
    path: "sprites/ai_meatieroid_medium_3d.png",
    cell: Vec2::new(80.0, 64.0),
    bounds: (Vec2::new(22.0, 15.0), Vec2::new(59.0, 52.0)),
};
pub(crate) const MEATIEROID_SMALL: SheetSpec = SheetSpec {
    path: "sprites/ai_meatieroid_small_3d.png",
    cell: Vec2::new(48.0, 48.0),
    bounds: (Vec2::new(13.0, 14.0), Vec2::new(36.0, 37.0)),
};

/// How far each size's farthest opaque pixel reaches from its body centre, across and up,
/// over every `attack` and `tumble` frame, in table order. He never turns, so his fists only
/// ever widen him: one margin for both would hide him above the field for seconds, and a wave
/// cannot end while he is out there.
pub(crate) const MEATIEROID_REACH: [Vec2; 3] =
    [Vec2::new(51.5, 29.5), Vec2::new(33.5, 18.5), Vec2::new(20.5, 12.5)];

// --- the shots, each drawn pointing up ----------------------------------------------------

/// The black peppercorn trails spice downward over an 8 × 12 box.
pub(crate) const BLACK_PEPPER: SheetSpec = SheetSpec {
    path: "sprites/ai_black_pepper_16x16.png",
    cell: SHOT_CELL,
    bounds: (Vec2::new(4.0, 2.0), Vec2::new(12.0, 14.0)),
};
/// The white peppercorn fits the second seat’s 8 × 7 shot.
pub(crate) const WHITE_PEPPER: SheetSpec = SheetSpec {
    path: "sprites/ai_white_pepper_16x16.png",
    cell: SHOT_CELL,
    bounds: (Vec2::new(4.0, 5.0), Vec2::new(12.0, 12.0)),
};
/// Half the peppercorn's longest side and then some: a shot wraps once it is off the field.
pub(crate) const SHOT_REACH: f32 = 8.0;

/// Opaque bounds across all four frames, anchored at the centre of the drawing.
pub(crate) const CAKE_SAUCER: SheetSpec = SheetSpec {
    path: "sprites/ai_maxwell_cake_saucer_96x80.png",
    cell: Vec2::new(96.0, 80.0),
    bounds: (Vec2::new(10.0, 13.0), Vec2::new(85.0, 72.0)),
};
pub(crate) const BURNT_CRUMB: SheetSpec = SheetSpec {
    path: "sprites/ai_burnt_crumb_16x16.png",
    cell: SHOT_CELL,
    bounds: (Vec2::new(3.0, 4.0), Vec2::new(12.0, 12.0)),
};
pub(crate) const CRUMB_EMISSIVE: f32 = 0.6;

// --- the stars ----------------------------------------------------------------------------

/// Salt and pepper on a transparent ground: the night behind them is the clear colour.
pub(crate) const SPACE: SheetSpec = SheetSpec {
    path: "sprites/ai_meatieroids_space_64x64.png",
    cell: Vec2::new(SPACE_TILE_PX, SPACE_TILE_PX),
    bounds: (Vec2::ZERO, Vec2::new(SPACE_TILE_PX, SPACE_TILE_PX)),
};

// --- the clip names the game types --------------------------------------------------------

pub(crate) const IDLE: &str = "idle";
pub(crate) const ATTACK: &str = "attack";
/// A meatieroid head over heels: one whole somersault, drawn, and he drifts in it.
pub(crate) const TUMBLE: &str = "tumble";
pub(crate) const DIE: &str = "die";
pub(crate) const FLY: &str = "fly";
pub(crate) const CRASH: &str = "crash";

/// The pan's sixteen drawn headings: heading k points k × 22.5° counterclockwise from
/// east, world y up.
pub(crate) const HEADINGS: usize = 16;
pub(crate) const IDLE_HEADINGS: [&str; HEADINGS] = [
    "idle_00", "idle_01", "idle_02", "idle_03", "idle_04", "idle_05", "idle_06", "idle_07",
    "idle_08", "idle_09", "idle_10", "idle_11", "idle_12", "idle_13", "idle_14", "idle_15",
];
pub(crate) const THRUST_HEADINGS: [&str; HEADINGS] = [
    "thrust_00", "thrust_01", "thrust_02", "thrust_03", "thrust_04", "thrust_05", "thrust_06", "thrust_07",
    "thrust_08", "thrust_09", "thrust_10", "thrust_11", "thrust_12", "thrust_13", "thrust_14", "thrust_15",
];
/// Each heading's clips hold two frames, at these rates.
pub(crate) const HEADING_CLIP_FRAMES: usize = 2;
pub(crate) const IDLE_FRAME_SECONDS: f32 = 0.18;
pub(crate) const THRUST_FRAME_SECONDS: f32 = 0.09;

// --- draw depths --------------------------------------------------------------------------
// Pilots can share a texture. Keep each crash at its pilot's depth and
// either pilot above the peppers and rocks, below particles at 0.5.

pub(crate) const SPACE_DEPTH: f32 = -2.0;
pub(crate) const MEATIEROID_LARGE_DEPTH: f32 = -0.50;
pub(crate) const MEATIEROID_MEDIUM_DEPTH: f32 = -0.45;
pub(crate) const MEATIEROID_SMALL_DEPTH: f32 = -0.40;
pub(crate) const BLACK_PEPPER_DEPTH: f32 = -0.30;
pub(crate) const WHITE_PEPPER_DEPTH: f32 = -0.25;
pub(crate) const FIRST_PAN_DEPTH: f32 = -0.20;
pub(crate) const SECOND_PAN_DEPTH: f32 = -0.15;
pub(crate) const CAKE_SAUCER_DEPTH: f32 = -0.35;
pub(crate) const BURNT_CRUMB_DEPTH: f32 = -0.23;

// --- colours ------------------------------------------------------------------------------

/// The night: devil's-food darkest, the style guide's hex.
pub(crate) const NIGHT: u32 = 0x241418;
/// A meatieroid bursting: the meatball's crust brown.
pub(crate) const MEAT_BURST_COLOR: Vec4 = rgb(0x9C6B3C);
pub(crate) const CAKE_BURST_COLOR: Vec4 = rgb(0xF7AD55);
/// Independent seat colors for a crash, even when both pilots match.
pub(crate) const ICE_BURST_COLOR: Vec4 = rgb(0x29D1EA);
pub(crate) const BERRY_BURST_COLOR: Vec4 = rgb(0xA66FD4);

/// The night as the renderer's clear colour. The clear lands in the linear HDR target
/// where sprite textures arrive already decoded from sRGB, so the style guide's hex is
/// decoded the same way; passing it raw would draw a brighter night than the guide's.
pub(crate) fn night_clear_color() -> [f32; 4] {
    let decode = |channel: u32| {
        let encoded = channel as f32 / 255.0;
        if encoded <= 0.04045 { encoded / 12.92 } else { ((encoded + 0.055) / 1.055).powf(2.4) }
    };
    [decode((NIGHT >> 16) & 0xFF), decode((NIGHT >> 8) & 0xFF), decode(NIGHT & 0xFF), 1.0]
}

// --- the meatieroid table -----------------------------------------------------------------

/// What one size of meatieroid is drawn with.
pub(crate) struct MeatieroidArt {
    pub(crate) sheet: &'static SheetSpec,
    pub(crate) depth: f32,
}

impl AsteroidSize {
    pub(crate) fn art(self) -> MeatieroidArt {
        match self {
            AsteroidSize::Large => MeatieroidArt { sheet: &MEATIEROID_LARGE, depth: MEATIEROID_LARGE_DEPTH },
            AsteroidSize::Medium => MeatieroidArt { sheet: &MEATIEROID_MEDIUM, depth: MEATIEROID_MEDIUM_DEPTH },
            AsteroidSize::Small => MeatieroidArt { sheet: &MEATIEROID_SMALL, depth: MEATIEROID_SMALL_DEPTH },
        }
    }
}

// --- the pilots ---------------------------------------------------------------------------

/// Shots, depth and bursts belong to the seat, independently of the outfit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pilot {
    One,
    Two,
}

/// One seat’s drawing and firing contract.
pub(crate) struct PilotArt {
    pub(crate) sheet: &'static SheetSpec,
    pub(crate) depth: f32,
    pub(crate) shot: &'static SheetSpec,
    pub(crate) shot_depth: f32,
    pub(crate) burst_color: Vec4,
    pub(crate) name: &'static str,
}

const FIRST_ART: PilotArt = PilotArt {
    sheet: &SPAGHETTI, depth: FIRST_PAN_DEPTH, shot: &BLACK_PEPPER, shot_depth: BLACK_PEPPER_DEPTH,
    burst_color: ICE_BURST_COLOR, name: "Frying Saucer",
};
const SECOND_ART: PilotArt = PilotArt {
    sheet: &SPAGHETTI, depth: SECOND_PAN_DEPTH, shot: &WHITE_PEPPER,
    shot_depth: WHITE_PEPPER_DEPTH, burst_color: BERRY_BURST_COLOR, name: "Frying Saucer P2",
};

impl Pilot {
    /// Who flies ship `index`.
    pub(crate) fn for_ship(index: usize) -> Pilot {
        if index == 0 { Pilot::One } else { Pilot::Two }
    }

    pub(crate) fn art(self) -> &'static PilotArt {
        match self {
            Pilot::One => &FIRST_ART,
            Pilot::Two => &SECOND_ART,
        }
    }
}
