//! The art contract: every number `art.rs` and `constants.rs` measured from the synced
//! sheets is re-measured here from the PNGs themselves, and every clip the game types is
//! held against its sidecar. A redrawn sheet that moves a body, a pivot, a spout or a
//! fist fails here, not on the screen.

use engine_core::prelude::*;
use image::RgbaImage;

use crate::art::*;
use crate::constants::*;
use crate::test_support::{asset_base, sidecar};
use crate::types::AsteroidSize;

/// The synced PNG behind `spec`, decoded.
fn pixels(spec: &SheetSpec) -> RgbaImage {
    let path = asset_base().join(spec.path);
    image::open(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display())).to_rgba8()
}

/// The frames `clip` plays on `spec`'s sheet, from its sidecar.
fn frames(spec: &SheetSpec, clip: &str) -> Vec<u32> {
    let sheet = sidecar(spec).sheet;
    let (_, found) = sheet.clips.iter().find(|(name, _)| name == clip)
        .unwrap_or_else(|| panic!("{} has no clip {clip}", spec.path));
    found.frame_indices.clone()
}

/// Every opaque pixel of `frame`, as its centre in cell pixels, Y down.
fn opaque_pixels(image: &RgbaImage, spec: &SheetSpec, frame: u32) -> Vec<Vec2> {
    let columns = image.width() / spec.cell.x as u32;
    let origin = (frame % columns * spec.cell.x as u32, frame / columns * spec.cell.y as u32);
    let mut found = Vec::new();
    for y in 0..spec.cell.y as u32 {
        for x in 0..spec.cell.x as u32 {
            if image.get_pixel(origin.0 + x, origin.1 + y)[3] != 0 {
                found.push(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
            }
        }
    }
    found
}

/// The opaque box of `frame`, in cell pixels, bottom-right one past the last pixel.
fn frame_box(image: &RgbaImage, spec: &SheetSpec, frame: u32) -> Option<(Vec2, Vec2)> {
    opaque_pixels(image, spec, frame).into_iter()
        .map(|centre| (centre - 0.5, centre + 0.5))
        .reduce(|(min, max), (low, high)| (min.min(low), max.max(high)))
}

/// How far the farthest corner of any opaque pixel in `frames` lies from `centre`.
fn farthest_reach(image: &RgbaImage, spec: &SheetSpec, frames: &[u32], centre: Vec2) -> f32 {
    let corners = [Vec2::new(-0.5, -0.5), Vec2::new(0.5, -0.5), Vec2::new(-0.5, 0.5), Vec2::new(0.5, 0.5)];
    frames.iter()
        .flat_map(|&frame| opaque_pixels(image, spec, frame))
        .flat_map(|pixel| corners.map(|corner| (pixel + corner).distance(centre)))
        .fold(0.0, f32::max)
}

fn pans() -> impl Iterator<Item = &'static SheetSpec> {
    DISHES.iter().map(|dish| &dish.sheet)
}

fn mitts() -> impl Iterator<Item = &'static SheetSpec> {
    MITTS.iter().map(|(_, sheet)| sheet)
}

const SIZES: [AsteroidSize; 3] = [AsteroidSize::Large, AsteroidSize::Medium, AsteroidSize::Small];

/// Every sheet the game draws, with the clips it types and which of them play once.
fn every_sheet() -> Vec<(&'static SheetSpec, Vec<&'static str>, Vec<&'static str>)> {
    let headings: Vec<&str> = IDLE_HEADINGS.iter().chain(THRUST_HEADINGS.iter()).copied()
        .chain([CRASH]).collect();
    let mut sheets: Vec<(&'static SheetSpec, Vec<&'static str>, Vec<&'static str>)> =
        pans().chain(mitts()).map(|spec| (spec, headings.clone(), vec![CRASH])).collect();
    sheets.extend(SIZES.map(|size| (size.art().sheet, vec![ATTACK, TUMBLE, DIE], vec![ATTACK, DIE])));
    sheets.push((&BLACK_PEPPER, vec![FLY], vec![]));
    sheets.push((&WHITE_PEPPER, vec![FLY], vec![]));
    sheets.push((&CAKE_SAUCER, vec![FLY], vec![]));
    sheets.push((&BURNT_CRUMB, vec![FLY], vec![]));
    sheets.push((&SPACE, vec![IDLE], vec![]));
    sheets
}

#[test]
fn flyby_sheets_hold_four_frames_inside_their_measured_union() {
    for spec in [&CAKE_SAUCER, &BURNT_CRUMB] {
        let image = pixels(spec);
        let fly = frames(spec, FLY);
        assert_eq!(fly, [0, 1, 2, 3]);
        let union = fly.into_iter()
            .map(|frame| frame_box(&image, spec, frame).expect("a flyby frame draws"))
            .reduce(|(low, high), (next_low, next_high)| (low.min(next_low), high.max(next_high)));
        assert_eq!(union, Some(spec.bounds), "{}", spec.path);
    }
}

#[test]
fn every_clip_the_game_types_is_declared_and_plays_as_drawn() {
    for (spec, clips, play_once) in every_sheet() {
        assert!(spec.is_within_cell(), "{}", spec.path);
        let sheet = sidecar(spec).sheet;
        let image = pixels(spec);
        assert_eq!(
            (image.width(), image.height()),
            (sheet.grid.cols * spec.cell.x as u32, sheet.grid.rows * spec.cell.y as u32),
            "{}'s cell", spec.path,
        );
        for clip in clips {
            let (_, found) = sheet.clips.iter().find(|(name, _)| name == clip)
                .unwrap_or_else(|| panic!("{} declares no {clip}", spec.path));
            assert_eq!(found.looping, !play_once.contains(&clip), "{}'s {clip} loops wrong", spec.path);
        }
    }
}

#[test]
fn every_drawn_heading_holds_two_frames_at_the_pose_rates() {
    for spec in pans() {
        let sheet = sidecar(spec).sheet;
        for (clips, seconds) in [(&IDLE_HEADINGS, IDLE_FRAME_SECONDS), (&THRUST_HEADINGS, THRUST_FRAME_SECONDS)] {
            for clip in clips {
                let (_, found) = sheet.clips.iter().find(|(name, _)| name == clip).expect("declared");
                assert_eq!(found.frame_indices.len(), HEADING_CLIP_FRAMES, "{}'s {clip}", spec.path);
                assert!((found.fps - 1.0 / seconds).abs() < 0.01, "{}'s {clip} runs at {} fps", spec.path, found.fps);
            }
        }
    }
}

/// The pan turns about its cell's centre: heading k + 8 is heading k turned half a turn,
/// so its opaque box is k's box turned about the pivot. A pivot off the centre by d
/// would move the turned box by 2d.
#[test]
fn every_pan_and_mitt_turns_about_the_cell_centre() {
    for spec in pans().chain(mitts()) {
        assert_eq!(spec.sprite_offset(), Vec2::ZERO, "{}: the hull's box is centred on the cell", spec.path);
        let image = pixels(spec);
        let centre = spec.cell * 0.5;
        for clips in [&IDLE_HEADINGS, &THRUST_HEADINGS] {
            for index in 0..HEADINGS / 2 {
                for (frame, opposite) in frames(spec, clips[index]).into_iter().zip(frames(spec, clips[index + HEADINGS / 2])) {
                    let (low, high) = frame_box(&image, spec, frame).expect("a heading draws");
                    let (opposite_low, opposite_high) = frame_box(&image, spec, opposite).expect("a heading draws");
                    let (turned_low, turned_high) = (centre * 2.0 - high, centre * 2.0 - low);
                    assert!(
                        (turned_low - opposite_low).abs().max_element() <= 1.0
                            && (turned_high - opposite_high).abs().max_element() <= 1.0,
                        "{} {}: turned box {turned_low}..{turned_high} against {opposite_low}..{opposite_high}",
                        spec.path, clips[index],
                    );
                }
            }
        }
    }
}

/// A shot leaves just past the spout: the spout's tip reaches `PAN_SPOUT_REACH` along
/// every heading, and nothing of the ship reaches past `PAN_REACH`, its wrap margin.
#[test]
fn an_idle_pan_stays_in_the_part_of_his_cell_the_creator_shows() {
    let (min, max) = pans().chain(mitts())
        .flat_map(|spec| {
            let image = pixels(spec);
            let idle: Vec<u32> = IDLE_HEADINGS.iter().flat_map(|clip| frames(spec, clip)).collect();
            idle.into_iter().filter_map(|frame| frame_box(&image, spec, frame)).collect::<Vec<_>>()
        })
        .reduce(|(min, max), (low, high)| (min.min(low), max.max(high)))
        .expect("pans are drawn");
    assert_eq!((min, max - min), (PAN_IN_CELL.position(), PAN_IN_CELL.size()));
}

#[test]
fn the_spout_and_the_plume_reach_what_the_game_measured() {
    for spec in pans() {
        let image = pixels(spec);
        let centre = spec.cell * 0.5;
        for (index, clip) in IDLE_HEADINGS.iter().enumerate() {
            let angle = index as f32 * std::f32::consts::TAU / HEADINGS as f32;
            let direction = Vec2::new(angle.cos(), -angle.sin()); // cell Y grows down
            let tip = frames(spec, clip).into_iter()
                .flat_map(|frame| opaque_pixels(&image, spec, frame))
                .map(|pixel| (pixel - centre).dot(direction))
                .fold(f32::MIN, f32::max);
            assert!((PAN_SPOUT_REACH - 1.0..=PAN_SPOUT_REACH).contains(&tip), "{} {clip}: the spout reaches {tip}", spec.path);
        }
        let flying: Vec<u32> = IDLE_HEADINGS.iter().chain(THRUST_HEADINGS.iter())
            .flat_map(|clip| frames(spec, clip)).collect();
        let reach = farthest_reach(&image, spec, &flying, centre);
        assert!(reach <= PAN_REACH && reach > PAN_REACH - 1.0, "{}: the ship reaches {reach}", spec.path);
        const { assert!(MUZZLE_OFFSET > PAN_SPOUT_REACH, "a shot leaves clear of the spout") };
    }
}

#[test]
fn every_dish_and_mitt_swaps_frame_for_frame() {
    let reference = sidecar(&SPAGHETTI).sheet;
    for spec in pans().chain(mitts()) {
        let sheet = sidecar(spec).sheet;
        assert_eq!(sheet.grid, reference.grid, "{}", spec.path);
        assert_eq!(sheet.clips, reference.clips, "{}", spec.path);
    }
}

/// A mitt is laid over whichever pan is chosen, so it stays on the handle and off the food.
#[test]
fn every_mitt_covers_only_the_handle() {
    for spec in mitts() {
        let image = pixels(spec);
        let centre = spec.cell * 0.5;
        for (heading, clip) in IDLE_HEADINGS.iter().chain(THRUST_HEADINGS.iter()).enumerate() {
            let angle = heading as f32 * std::f32::consts::TAU / HEADINGS as f32;
            let direction = Vec2::new(angle.cos(), -angle.sin());
            for frame in frames(spec, clip) {
                let drawn = opaque_pixels(&image, spec, frame);
                assert!(drawn.len() > 60, "{} {clip} loses its mitt", spec.path);
                for offset in drawn.into_iter().map(|pixel| pixel - centre) {
                    assert!((-26.0..-13.0).contains(&offset.dot(direction)), "{} {clip}", spec.path);
                    assert!(offset.perp_dot(direction).abs() < 9.0, "{} {clip}", spec.path);
                }
            }
        }
    }
}

/// Two pilots tell their pans apart by the food, so no two dishes may be the same picture.
#[test]
fn every_dish_is_drawn_differently() {
    let drawn: std::collections::HashSet<Vec<u8>> = pans().map(|spec| pixels(spec).into_raw()).collect();
    assert_eq!(drawn.len(), DISHES.len());
}

/// The crash is drawn nose east about the same pivot, and ends empty.
#[test]
fn the_crash_ends_empty() {
    for spec in pans().chain(mitts()) {
        let image = pixels(spec);
        let crash = frames(spec, CRASH);
        assert_eq!(crash.len(), 6);
        assert!(frame_box(&image, spec, *crash.last().expect("frames")).is_none(), "{}'s crash ends empty", spec.path);
    }
}

/// Each meatieroid's body is a circle about the stated centre in every `attack` and
/// `tumble` frame — the column through the centre spans it — at exactly the collider's
/// radius, whichever way up he is. The sheet's
/// bounds are that circle's box, and nothing a live meatieroid draws, fists included,
/// reaches past the wrap margin.
#[test]
fn each_meatieroid_body_is_its_collider_circle() {
    for size in SIZES {
        let spec = size.art().sheet;
        let image = pixels(spec);
        let (top_left, bottom_right) = spec.bounds;
        let centre = (top_left + bottom_right) * 0.5;
        assert_eq!((bottom_right - top_left) * 0.5, Vec2::splat(size.radius()), "{size:?}'s bounds are its body circle's box");

        // A `die` plays on a detached one-shot that never wraps, so only the live frames count.
        let live_frames: Vec<u32> = [ATTACK, TUMBLE].iter().flat_map(|clip| frames(spec, clip)).collect();
        for &frame in &live_frames {
            let column: Vec<f32> = opaque_pixels(&image, spec, frame).into_iter()
                .filter(|pixel| (pixel.x - centre.x).abs() < 1.0)
                .map(|pixel| pixel.y)
                .collect();
            let top = column.iter().copied().fold(f32::MAX, f32::min) - 0.5;
            let bottom = column.iter().copied().fold(f32::MIN, f32::max) + 0.5;
            assert_eq!((top + bottom) * 0.5, centre.y, "{size:?} frame {frame}: the body's centre moved");
            assert_eq!((bottom - top) * 0.5, size.radius(), "{size:?} frame {frame}: the body's radius");
        }

        let reach = live_frames.iter().flat_map(|&frame| opaque_pixels(&image, spec, frame))
            .map(|pixel| (pixel - centre).abs() + 0.5)
            .fold(Vec2::ZERO, Vec2::max);
        assert_eq!(reach, MEATIEROID_REACH[size.idx()], "{size:?}'s wrap margin");

        let somersault = frames(spec, TUMBLE);
        let drawn: std::collections::HashSet<Vec<u8>> = somersault.iter()
            .map(|&frame| {
                let (cell, columns) = (spec.cell.as_uvec2(), image.width() / spec.cell.x as u32);
                image::imageops::crop_imm(&image, frame % columns * cell.x, frame / columns * cell.y, cell.x, cell.y).to_image().into_raw()
            })
            .collect();
        assert_eq!((somersault.len(), drawn.len()), (24, 24), "{size:?} draws his whole somersault");
    }
}

#[test]
fn the_shots_boxes_are_their_fly_frames() {
    for spec in [&BLACK_PEPPER, &WHITE_PEPPER] {
        let image = pixels(spec);
        let measured = frames(spec, FLY).into_iter()
            .filter_map(|frame| frame_box(&image, spec, frame))
            .reduce(|(min, max), (low, high)| (min.min(low), max.max(high)))
            .expect("a shot draws");
        assert_eq!(measured, spec.bounds, "{}", spec.path);
        let half_long_side = (spec.bounds.1 - spec.bounds.0).max_element() * 0.5;
        assert!(SHOT_REACH >= half_long_side, "{}: a shot wraps before it is off the field", spec.path);
    }
    // The peppercorn leads its thin trail.
    let image = pixels(&BLACK_PEPPER);
    let pixels_on = |row: f32| opaque_pixels(&image, &BLACK_PEPPER, 0).into_iter().filter(|pixel| pixel.y == row).count();
    assert!(pixels_on(BLACK_PEPPER.bounds.0.y + 0.5) > pixels_on(BLACK_PEPPER.bounds.1.y - 0.5), "the peppercorn leads its trail");
}

/// The stars sit on a transparent ground, so the night shows between them.
#[test]
fn the_space_tile_is_mostly_transparent() {
    let image = pixels(&SPACE);
    assert_eq!(image.dimensions(), (SPACE_TILE_PX as u32, SPACE_TILE_PX as u32));
    let opaque = opaque_pixels(&image, &SPACE, 0).len();
    assert!(opaque > 0 && opaque < (SPACE_TILE_PX * SPACE_TILE_PX) as usize / 10, "{opaque} opaque pixels");
}

#[test]
fn the_night_is_the_style_guides_hex_decoded() {
    let [red, green, blue, alpha] = night_clear_color();
    assert_eq!(alpha, 1.0);
    // #241418 decoded from sRGB: dark, with red over blue over green as the hex reads.
    assert!((red - 0.0176).abs() < 0.001 && (green - 0.0070).abs() < 0.001 && (blue - 0.0091).abs() < 0.001,
        "the night decodes to {red} {green} {blue}");
}
