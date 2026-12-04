//! Maxwell's timed flybys and the crumbs' swept ship contacts.

use engine_core::prelude::*;

use super::{entity_position, ripple_grid};
use crate::achievements;
use crate::art::{BURNT_CRUMB, CAKE_SAUCER};
use crate::constants::*;
use crate::effects;
use crate::types::*;

const FIELD_HALF: Vec2 = Vec2::new(WIN_W / 2.0, WIN_H / 2.0);

#[derive(Default)]
pub(super) struct CrumbMotion {
    started_at: f32,
    ships: Vec<Option<Vec2>>,
    crumbs: Vec<Option<Vec2>>,
}

pub(super) fn inside_field(position: Vec2) -> bool {
    position.abs().cmple(FIELD_HALF).all()
}

fn overlaps_field(position: Vec2, sheet: &SheetSpec) -> bool {
    let opaque_half = (sheet.bounds.1 - sheet.bounds.0) / 2.0;
    position.abs().cmplt(FIELD_HALF + opaque_half).all()
}

fn full_saucer_cell_visible(position: Vec2) -> bool {
    let cell_center = position + CAKE_SAUCER.sprite_offset();
    (cell_center.abs() + CAKE_SAUCER.cell / 2.0).cmple(FIELD_HALF).all()
}

/// Sweeping the relative position accounts for both bodies moving in the step.
fn crumb_crosses_ship(start: Vec2, end: Vec2, expiry_fraction: Option<f32>) -> bool {
    let travel = end - start;
    let length_squared = travel.length_squared();
    let closest_time = if length_squared > 0.0 {
        (-start.dot(travel) / length_squared).clamp(0.0, expiry_fraction.unwrap_or(1.0))
    } else {
        0.0
    };
    let distance_squared = (start + travel * closest_time).length_squared();
    let radius_squared = (CRUMB_RADIUS + SHIP_COLLIDER_RADIUS).powi(2);
    distance_squared < radius_squared
        || (distance_squared == radius_squared && expiry_fraction.is_none_or(|expiry| closest_time < expiry))
}

impl AsteroidsGame {
    pub(super) fn crumb_motion_start(&self, world: &World) -> CrumbMotion {
        if self.saucer.crumbs.is_empty() {
            return CrumbMotion::default();
        }
        CrumbMotion {
            started_at: self.play_time,
            ships: self.ships.iter().map(|ship| ship.entity.and_then(|id| entity_position(world, id))).collect(),
            crumbs: self.saucer.crumbs.iter().map(|crumb| entity_position(world, crumb.entity)).collect(),
        }
    }

    /// Uses positions only from either side of this physics call. A wrap or
    /// respawn after it never becomes a segment through the playing field.
    pub(super) fn resolve_crumb_motion(&mut self, world: &mut World, motion: CrumbMotion) -> Vec<usize> {
        if self.saucer.crumbs.is_empty() {
            return Vec::new();
        }
        let ship_paths: Vec<_> = self.ships.iter().zip(motion.ships).map(|(ship, start)| {
            start.zip(ship.entity.and_then(|id| entity_position(world, id)))
        }).collect();
        let mut starts = motion.crumbs.into_iter();
        let mut struck = Vec::new();
        self.saucer.crumbs.retain(|crumb| {
            let start = starts.next().flatten();
            if crumb.expires_at <= motion.started_at {
                self.physics.destroy_entity(world, crumb.entity);
                return false;
            }
            let Some(end) = entity_position(world, crumb.entity) else {
                self.physics.destroy_entity(world, crumb.entity);
                return false;
            };
            let expiry_fraction = (crumb.expires_at <= self.play_time).then(|| {
                (crumb.expires_at - motion.started_at) / (self.play_time - motion.started_at)
            });
            let ship_index = start.and_then(|start| {
                ship_paths.iter().position(|path| path.is_some_and(|(ship_start, ship_end)| {
                    crumb_crosses_ship(start - ship_start, end - ship_end, expiry_fraction)
                }))
            });
            if let Some(index) = ship_index {
                if self.ships[index].invincibility <= 0.0 {
                    struck.push(index);
                }
            }
            let survives = ship_index.is_none()
                && self.play_time < crumb.expires_at
                && overlaps_field(end, &BURNT_CRUMB);
            if !survives {
                self.physics.destroy_entity(world, crumb.entity);
            }
            survives
        });
        struck
    }

    pub(super) fn visible_saucer(&self, world: &World) -> Option<EntityId> {
        let active = self.saucer.active.as_ref()?;
        let position = entity_position(world, active.entity)?;
        overlaps_field(position, &CAKE_SAUCER).then_some(active.entity)
    }

    pub(super) fn update_flyby(&mut self, world: &mut World) {
        let tuning = FlybyTuning::for_mode(self.chaos_mode);
        let edge = WIN_W / 2.0 + CAKE_SAUCER.cell.x / 2.0;
        let Some(active) = &mut self.saucer.active else {
            if self.play_time >= self.saucer.next_flyby_at {
                let ordinal = self.saucer.ordinal;
                let direction = if ordinal.is_multiple_of(2) { 1.0 } else { -1.0 };
                let position = Vec2::new(-direction * edge, SAUCER_LANES[ordinal % SAUCER_LANES.len()]);
                let entity = self.spawn_cake_saucer(world, position, Vec2::X * direction * tuning.speed);
                self.saucer.active = Some(CakeSaucer { entity, direction, next_attempt_at: None, shots_fired: 0 });
                self.saucer.ordinal = ordinal.wrapping_add(1);
            }
            return;
        };
        let Some(position) = entity_position(world, active.entity) else {
            self.retire_flyby(world);
            return;
        };
        if position.x * active.direction >= edge {
            self.retire_flyby(world);
            return;
        }
        if !full_saucer_cell_visible(position) || active.shots_fired >= tuning.shot_limit {
            return;
        }
        let next_attempt_at = active.next_attempt_at.get_or_insert(self.play_time + SAUCER_SETTLE_SECONDS);
        if self.play_time < *next_attempt_at {
            return;
        }
        *next_attempt_at = self.play_time + tuning.shot_interval;
        if let Some(direction) = aim_direction(&self.ships, world, position) {
            active.shots_fired += 1;
            self.spawn_crumb(world, position + direction * CRUMB_MUZZLE_OFFSET, direction * CRUMB_SPEED);
        }
    }

    pub(super) fn retire_flyby(&mut self, world: &mut World) {
        if let Some(active) = self.saucer.active.take() {
            self.physics.destroy_entity(world, active.entity);
        }
        self.saucer.next_flyby_at = self.play_time + FlybyTuning::for_mode(self.chaos_mode).wait;
    }

    pub(super) fn clear_saucer_encounter(&mut self, world: &mut World) {
        self.retire_flyby(world);
        self.saucer.ordinal = 0;
        for crumb in self.saucer.crumbs.drain(..) {
            self.physics.destroy_entity(world, crumb.entity);
        }
    }

    pub(super) fn shatter_saucer(&mut self, ctx: &mut GameContext, ship_index: usize, entity: EntityId) {
        let Some(position) = entity_position(ctx.world, entity) else { return };
        self.retire_flyby(ctx.world);
        self.award_projectile_hit(ctx, ship_index, SAUCER_SCORE);
        ctx.achievements.unlock(achievements::UFO_HUNTER);

        let theme = ChaosTheme::for_mode(self.chaos_mode);
        ctx.particles.spawn_burst(position, &effects::saucer_break_burst(&theme, self.tex_id));
        ripple_grid(ctx.world, position, SAUCER_RIPPLE.0, SAUCER_RIPPLE.1);
    }
}

fn aim_direction(ships: &[ShipState], world: &World, position: Vec2) -> Option<Vec2> {
    let mut closest = None;
    let mut closest_squared = f32::INFINITY;
    for ship in ships {
        let Some(ship_position) = ship.entity.and_then(|id| entity_position(world, id)) else { continue };
        let offset = ship_position - position;
        let distance_squared = offset.length_squared();
        if distance_squared < SAUCER_FIRE_CLEARANCE.powi(2) {
            return None;
        }
        if ship.invincibility <= 0.0 && inside_field(ship_position) && distance_squared < closest_squared {
            closest = Some(offset);
            closest_squared = distance_squared;
        }
    }
    closest.map(Vec2::normalize)
}
