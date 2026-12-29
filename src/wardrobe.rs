//! A pilot keeps the seat's shot and depth when changing pans.
use crate::art::*;
use crate::types::{AsteroidsGame, GameMode, Sheets};
use engine_core::{
    players::Roster,
    players_menu::{
        matching_sheet, wear, Base, Choice, Entry, GearRules, ListedGear, ListedLayer, ListedLook, Preview, Wardrobe, WardrobeListing,
    },
    prelude::*,
};

const POSES: [Choice; 3] = [
    Choice::new(IDLE, "players.pose.idle", "Coast"),
    Choice::new("thrust", "players.pose.thrust", "Thrust"),
    Choice::new(CRASH, "players.pose.crash", "Crash"),
];

/// A dish and the mitt over its handle.
#[derive(Clone)]
pub(crate) struct Pan {
    pub(crate) sheet: SpriteSheet,
    pub(crate) mitt: Option<WornSprite>,
}

impl Pan {
    pub(crate) fn bare(sheet: SpriteSheet) -> Self {
        Self { sheet, mitt: None }
    }

    /// Show this pan on a ship or its crash without touching the pose it is in.
    pub(crate) fn dress(&self, world: &mut World, entity: EntityId) {
        let Some(sprite) = world.get_mut::<Sprite>(entity) else { return };
        wear(sprite, &self.sheet);
        match self.mitt {
            Some(mitt) => world.add_component(&entity, mitt).ok(),
            None => world.remove_component::<WornSprite>(&entity).ok().map(|_| ()),
        };
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn optional_asset(path: &str) -> bool {
    let sheet = path.replace(".sheet.ron", ".png");
    let dishes = DISHES.iter().skip(1).map(|dish| &dish.sheet);
    dishes.chain(MITTS.iter().map(|(_, mitt)| mitt)).any(|optional| optional.path == sheet)
}

/// Every dish and mitt, pictured pointing east.
pub(crate) fn listing() -> WardrobeListing {
    let gear = MITTS.map(|(choice, mitt)| {
        (choice, ListedGear::Layer(ListedLayer { sheet: mitt.path.to_owned(), corner: [0, 0], dyes: Vec::new() }))
    });
    let looks = DISHES.iter().map(|dish| ListedLook {
        choice: dish.choice,
        sheet: dish.sheet.path.to_owned(),
        bare: None,
        usual: Vec::new(),
        gear: gear.to_vec(),
    });
    WardrobeListing { looks: looks.collect(), cells: WardrobeListing::one_cell(IDLE_HEADINGS[0]), rules: GearRules::default() }
}

pub(crate) fn load(ctx: &mut GameContext, sheets: &Sheets) -> Wardrobe<Pan> {
    let roster = if cfg!(any(test, feature = "editor")) || !ctx.settings.has_game_slot() {
        Roster::default()
    } else {
        Roster::for_player_profiles("meatieroids")
    };
    load_pilots(ctx, sheets, roster)
}

/// A sheet that swaps with the spaghetti's frame for frame, or none.
fn load_optional(assets: &mut AssetManager, spaghetti: &SpriteSheet, spec: &SheetSpec) -> Option<SpriteSheet> {
    match assets.load_sprite_sheet(spec.path) {
        Ok(sheet) if matching_sheet(assets, spaghetti, &sheet) => Some(sheet),
        Ok(sheet) => {
            log::warn!("Incompatible pan sheet {}", spec.path);
            assets.unload_texture(sheet.texture);
            None
        }
        Err(error) => {
            log::warn!("Cannot load optional pan sheet {}: {error}", spec.path);
            None
        }
    }
}

pub(crate) fn load_pilots(
    ctx: &mut GameContext,
    sheets: &Sheets,
    roster: Roster,
) -> Wardrobe<Pan> {
    let spaghetti = &sheets.pans[0].sheet;
    let mut pans = vec![(DISHES[0].choice.id, Some(spaghetti.clone()))];
    pans.extend(DISHES.iter().skip(1).map(|dish| (dish.choice.id, load_optional(ctx.assets, spaghetti, &dish.sheet))));
    let mitts = MITTS.map(|(choice, spec)| {
        let sheet = load_optional(ctx.assets, spaghetti, &spec);
        let worn = sheet.map(|sheet| WornSprite::new(sheet.texture.id, sheet.grid, spec.cell, spaghetti.grid, SPAGHETTI.cell, Vec2::ZERO));
        (choice.id, worn)
    });
    let bases = DISHES.iter().map(|dish| Base { choice: dish.choice, gear: MITTS.map(|(choice, _)| choice).to_vec() });
    Wardrobe::load(roster, bases, &POSES, |outfit| {
        let (_, sheet) = pans.iter().find(|(id, _)| *id == outfit.base)?;
        let mitt = match &outfit.accessory {
            None => None,
            Some(worn) => Some(mitts.iter().find(|(id, _)| id == worn)?.1?),
        };
        Some(Pan { sheet: sheet.clone()?, mitt })
    })
    .expect("the required spaghetti and its poses")
    .with_codes()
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
        [true, self.mode == GameMode::TwoPlayerCoop]
    }

    pub(crate) fn open_players(&mut self, ctx: &mut GameContext, entry: Entry) {
        if let Some(pilots) = &mut self.wardrobe {
            pilots.open(ctx, entry);
        }
    }

    /// Start the chosen mode, first asking whoever has no code or color yet.
    pub(crate) fn start_when_players_are_ready(&mut self, ctx: &mut GameContext) {
        let humans = self.human_pilots();
        if self.wardrobe.as_mut().is_none_or(|pilots| pilots.ready_to_play(ctx, humans)) {
            self.start_game(ctx);
        }
    }

    /// Seat the pilots of the match that is starting, in their own pans.
    pub(crate) fn seat_pilots(&mut self, ctx: &mut GameContext) {
        let humans = self.human_pilots();
        if let Some(pilots) = &mut self.wardrobe {
            pilots.begin_match(ctx, humans);
        }
        self.dress_ships(ctx.world);
    }

    fn dress_ships(&mut self, world: &mut World) {
        let Some(pilots) = &self.wardrobe else { return };
        for (index, pan) in self.sheets.pans.iter_mut().enumerate() {
            pan.clone_from(pilots.equipped(index));
            let ship = self.ships.get(index);
            for entity in ship.into_iter().flat_map(|ship| [ship.entity, ship.crash]).flatten() {
                pan.dress(world, entity);
            }
        }
    }

    pub(crate) fn update_players(&mut self, ctx: &mut GameContext) -> bool {
        let humans = self.human_pilots();
        let Some(pilots) = &mut self.wardrobe else {
            return false;
        };
        let update = pilots.update(ctx, humans);
        if update.refresh {
            self.dress_ships(ctx.world);
        }
        if update.begin {
            self.start_game(ctx);
        }
        update.consumed
    }
}
