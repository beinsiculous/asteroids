//! Visual effect presets — particle configs.
//!
//! Centralizes the look of each event (a meatieroid busted, a pan crashed) so
//! tuning happens in one place. The drawn one-shots (`die`, `crash`) play beside
//! these; the deforming grid is the engine's `GridBackdrop`.

use engine_core::prelude::*;

use crate::art::{CAKE_BURST_COLOR, MEAT_BURST_COLOR};
use crate::types::AsteroidSize;

/// Crumbs of meat when a meatieroid bursts — bigger ones throw more.
pub(crate) fn asteroid_break_burst(size: AsteroidSize, theme: &ChaosTheme, tex: u32) -> ParticleConfig {
    let base = match size {
        AsteroidSize::Large => 32.0,
        AsteroidSize::Medium => 20.0,
        AsteroidSize::Small => 12.0,
    };
    let count = (base * theme.particle_count_mult).round() as usize;
    let color = MEAT_BURST_COLOR;
    ParticleConfig::burst(count)
        .with_lifetime(0.25, 0.7)
        .with_speed(60.0, 260.0)
        .with_direction(Vec2::Y, std::f32::consts::PI) // full circle
        .with_color(color, Vec4::new(color.x, color.y, color.z, 0.0))
        .with_scale(5.0, 0.5)
        .with_drag(2.0)
        .with_emissive(2.0)
        .with_texture(tex)
}

pub(crate) fn saucer_break_burst(theme: &ChaosTheme, tex: u32) -> ParticleConfig {
    let count = (42.0 * theme.particle_count_mult).round() as usize;
    ParticleConfig::burst(count)
        .with_lifetime(0.25, 0.8)
        .with_speed(75.0, 300.0)
        .with_direction(Vec2::Y, std::f32::consts::PI)
        .with_color(CAKE_BURST_COLOR, Vec4::new(CAKE_BURST_COLOR.x, CAKE_BURST_COLOR.y, CAKE_BURST_COLOR.z, 0.0))
        .with_scale(5.0, 0.5)
        .with_drag(2.0)
        .with_emissive(2.0)
        .with_texture(tex)
}

/// Scatter sparks outside the crash pose so the broken pan and its mitt stay visible.
pub(crate) fn ship_death_burst(
    particles: &mut ParticleManager,
    center: Vec2,
    color: Vec4,
    theme: &ChaosTheme,
    texture: u32,
) {
    const ARCS: usize = 14;
    const STEP: f32 = std::f32::consts::TAU / ARCS as f32;
    let count = (70.0 * theme.particle_count_mult).round() as usize;
    let mut burst = ParticleConfig::burst(count / ARCS)
        .with_lifetime(0.35, 1.0)
        .with_speed(120.0, 480.0)
        .with_color(color, color.with_w(0.0))
        .with_scale(5.0, 0.5)
        .with_drag(1.8)
        .with_emissive(1.6)
        .with_texture(texture);
    for arc in 0..ARCS {
        burst.count = count / ARCS + usize::from(arc < count % ARCS);
        let direction = Vec2::from_angle(arc as f32 * STEP);
        burst = burst.with_direction(direction, STEP);
        particles.spawn_burst(center + direction * 28.0, &burst);
    }
}
