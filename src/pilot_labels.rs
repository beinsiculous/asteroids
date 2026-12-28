//! Label the seats with their players' codes and colors, whatever their pans and names.
use crate::art::PAN_REACH;
use crate::constants::{WIN_H, WIN_W};
use crate::gameplay::entity_position;
use crate::types::{AsteroidsGame, GameMode, GameState};
use engine_core::players_menu::markers;
use engine_core::prelude::*;

const LETTERS: Color = Color::new(1., 0.97, 0.87, 1.);
const INK: Color = Color::new(0.08, 0.06, 0.12, 0.94);
const HUD_HEIGHT: f32 = 46.;
const PORTRAIT: f32 = 40.;
const WAVE_WIDTH: f32 = 160.;
const COLUMN: f32 = (WIN_W - WAVE_WIDTH) * 0.5;
const TEXT_WIDTH: f32 = COLUMN - PORTRAIT;

fn pilot_tags(
    camera: &Camera,
    view: Rect,
    hud_bottom: f32,
    positions: [Option<Vec2>; 2],
) -> [Option<Rect>; 2] {
    let reach = PAN_REACH * camera.zoom;
    let pilots = positions.map(|position| {
        let center = camera.world_to_screen(position?).round();
        view.expand(reach).contains(center).then_some(center)
    });
    markers::layout(
        Rect::new(view.x, hud_bottom, view.width, view.bottom() - hud_bottom),
        pilots,
        reach,
    )
}

impl AsteroidsGame {
    pub(crate) fn draw_flight_hud(&self, ctx: &mut GameContext) {
        let view = ctx.game_ui_bounds();
        let board = Vec2::new(WIN_W, WIN_H);
        let scale = (view.width / WIN_W).min(view.height / WIN_H).clamp(0., 1.);
        if scale == 0. {
            return;
        }
        let origin = view.center() - board * (scale * 0.5);
        let place = |bounds: Rect| {
            Rect::from_pos_size(origin + bounds.position() * scale, bounds.size() * scale)
        };
        if self.mode == GameMode::TwoPlayerCoop {
            let positions = [0, 1].map(|index| {
                let pilot = self.ships.get(index)?;
                entity_position(ctx.world, pilot.entity.or(pilot.crash)?)
            });
            let bottom = origin.y + HUD_HEIGHT * scale;
            let tags = pilot_tags(&ctx.game_ui_camera(), view, bottom, positions);
            markers::draw_seats(ctx.ui, tags, ctx.identities);
        }
        let scaled = ctx.touch.menu_scale() > 1.0;
        let base_size = ctx.touch.hud_font_size(16., 12.);
        // A drop shadow keeps the letters distinct when a bright star
        // sits behind them without obscuring flight near the top of the board.
        let label = |ui: &mut UIContext, text: &str, rect: Rect, align: TextAlign, color: Color| {
            let bounds = place(rect);
            let size = base_size * scale;
            let width = ui.measure_text_styled(text, size).x;
            let fitted = size * ((bounds.width - 4. * scale) / width.max(1.)).min(1.);
            let shadow = bounds.translate(Vec2::splat(scale));
            ui.label_in_bounds_styled(text, shadow, align, INK, fitted, 0.);
            ui.label_in_bounds_styled(text, bounds, align, color, fitted, 0.);
        };
        if scaled {
            let wave = Rect::new(290., 2., 220., 40.);
            label(ctx.ui, &format!("WAVE {}", self.wave), wave, TextAlign::Center, LETTERS);
            let theme = ChaosTheme::for_mode(self.chaos_mode);
            if let Some(banner) = theme.banner_text {
                let [red, green, blue, alpha] = theme.banner_color.to_array();
                label(
                    ctx.ui,
                    banner,
                    Rect::new(220., WIN_H - 36., 360., 34.),
                    TextAlign::Center,
                    Color::new(red, green, blue, alpha),
                );
            }
            for index in 0..self.mode.player_count() {
                let (score, lives) = self.ship_hud(index);
                match self.mode {
                    GameMode::SinglePlayer => {
                        let pan = &self.sheets.pans[0];
                        ctx.ui.image_region(
                            place(Rect::new(0., 3., PORTRAIT, PORTRAIT)),
                            pan.texture.id,
                            Color::WHITE,
                            pan.grid.uv_rect(0),
                        );
                        label(
                            ctx.ui,
                            &format!("SCORE {score}"),
                            Rect::new(PORTRAIT, 2., 250., 40.),
                            TextAlign::Left,
                            LETTERS,
                        );
                        label(
                            ctx.ui,
                            &format!("SHIPS {lives}"),
                            Rect::new(WIN_W - 260., 2., 244., 40.),
                            TextAlign::Right,
                            LETTERS,
                        );
                    }
                    GameMode::TwoPlayerCoop => {
                        let (left, align) = if index == 0 {
                            (4., TextAlign::Left)
                        } else {
                            (WIN_W - 290., TextAlign::Right)
                        };
                        label(
                            ctx.ui,
                            &format!("{} {score}  SHIPS {lives}", ctx.identities.label(PlayerId(index as u8))),
                            Rect::new(left, 2., 286., 40.),
                            align,
                            ctx.identities.color(PlayerId(index as u8)).color(),
                        );
                    }
                }
                if let Some(name) = self
                    .wardrobe
                    .as_ref()
                    .and_then(|pilots| pilots.label(index))
                {
                    let (left, align) = if index == 0 {
                        (8., TextAlign::Left)
                    } else {
                        (WIN_W - 216., TextAlign::Right)
                    };
                    engine_core::players_menu::names::draw_name(
                        ctx.ui,
                        &name,
                        place(Rect::new(left, WIN_H - 34., 208., 30.)),
                        align,
                        LETTERS,
                    );
                }
            }
            return;
        }
        // Both the lip and its seat marker pass through the bottom edge on
        // wrap. Keep captions in the same reserved band as the scores.
        let wave = Rect::new(COLUMN, 2., WAVE_WIDTH, 20.);
        let lower = wave.translate(Vec2::new(0., 23.));
        let theme = ChaosTheme::for_mode(self.chaos_mode);
        let pause = if self.state == GameState::Playing {
            ctx.touch.wording("ESC to pause", "")
        } else {
            ""
        };
        let mut line = format!("WAVE {}", self.wave);
        if let Some(banner) = theme.banner_text {
            if !pause.is_empty() {
                line.push_str("   ");
                line.push_str(pause);
            }
            let [red, green, blue, alpha] = theme.banner_color.to_array();
            label(
                ctx.ui,
                banner,
                lower,
                TextAlign::Center,
                Color::new(red, green, blue, alpha),
            );
        } else if !pause.is_empty() {
            label(ctx.ui, pause, lower, TextAlign::Center, LETTERS);
        }
        label(ctx.ui, &line, wave, TextAlign::Center, LETTERS);
        for index in 0..self.mode.player_count() {
            let pan = &self.sheets.pans[index];
            let (left, icon, align) = if index == 0 {
                (PORTRAIT, 0., TextAlign::Left)
            } else {
                (WIN_W - COLUMN, WIN_W - PORTRAIT, TextAlign::Right)
            };
            // Every compatible sheet starts with the east-facing coast.
            ctx.ui.image_region(
                place(Rect::new(icon, 3., PORTRAIT, PORTRAIT)),
                pan.texture.id,
                Color::WHITE,
                pan.grid.uv_rect(0),
            );
            let (score, lives) = self.ship_hud(index);
            let mut color = LETTERS;
            let line = match self.mode {
                GameMode::SinglePlayer => {
                    label(
                        ctx.ui,
                        &format!("SHIPS {lives}"),
                        Rect::new(WIN_W - 160., 2., 144., 20.),
                        TextAlign::Right,
                        LETTERS,
                    );
                    format!("SCORE {score}")
                }
                GameMode::TwoPlayerCoop => {
                    let seat = PlayerId(index as u8);
                    color = ctx.identities.color(seat).color();
                    format!("{} {score}  SHIPS {lives}", ctx.identities.label(seat))
                }
            };
            label(
                ctx.ui,
                &line,
                Rect::new(left, 2., TEXT_WIDTH, 20.),
                align,
                color,
            );
            if let Some(name) = self
                .wardrobe
                .as_ref()
                .and_then(|pilots| pilots.label(index))
            {
                label(
                    ctx.ui,
                    &name,
                    Rect::new(left, 25., TEXT_WIDTH, 20.),
                    align,
                    LETTERS,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wave_mode_and_pause_hint_stay_above_the_marker_area() {
        use crate::test_support::{empty_field, FRAME};
        use engine_core::test_support::DrawCommand;
        for mode in ChaosMode::ALL {
            let mut run = empty_field(GameMode::TwoPlayerCoop, mode);
            run.step(FRAME, &[]);
            let rows: Vec<_> = run
                .ui_commands()
                .iter()
                .filter_map(|command| match command {
                    DrawCommand::Text { data, .. } => Some(data),
                    _ => None,
                })
                .collect();
            for text in ["WAVE 1", "ESC to pause"]
                .into_iter()
                .chain(ChaosTheme::for_mode(mode).banner_text)
            {
                let captions = rows.iter().filter(|data| data.text.contains(text));
                assert_eq!(captions.clone().count(), 2, "caption and shadow for {text}");
                for row in captions {
                    let bounds = row.glyph_bounds().expect("caption draws");
                    assert!(
                        bounds.top() >= 0. && bounds.bottom() <= HUD_HEIGHT,
                        "{text} in {bounds:?}"
                    );
                    assert!(
                        bounds.left() >= COLUMN && bounds.right() <= COLUMN + WAVE_WIDTH,
                        "{text} in {bounds:?}"
                    );
                }
            }
        }
    }

    fn board_tags(positions: [Option<Vec2>; 2]) -> [Option<Rect>; 2] {
        let camera = Camera::new(Vec2::ZERO, Vec2::new(WIN_W, WIN_H));
        pilot_tags(
            &camera,
            Rect::new(0., 0., WIN_W, WIN_H),
            HUD_HEIGHT,
            positions,
        )
    }

    #[test]
    fn a_docked_flight_keeps_visible_labels_near_the_pan_and_drops_offscreen_pilots() {
        let view = Rect::new(240., 140., 480., 340.);
        let camera = Camera::new(Vec2::new(90., -40.), Vec2::new(960., 620.)).with_zoom(1.5);
        let [first, second] = pilot_tags(
            &camera,
            view,
            180.,
            [Some(Vec2::new(150., -60.)), Some(Vec2::new(-200., 40.))],
        );
        assert_eq!(first.unwrap().center(), Vec2::new(570., 284.));
        assert!(second.is_none());
    }

    #[test]
    fn identical_ships_get_two_readable_labels_at_the_seams_and_center() {
        for x in [-430., -400., 0., 400., 430.] {
            for y in [-330., -290., 0., 290., 330.] {
                let point = Vec2::new(x, y);
                let [Some(first), Some(second)] = board_tags([Some(point); 2]) else {
                    panic!("both seats")
                };
                assert!(first.right() < second.left());
                for marker in [first, second] {
                    assert!(marker.left() >= 0. && marker.right() <= WIN_W);
                    assert!(marker.top() >= 46. && marker.bottom() <= WIN_H);
                }
            }
        }
        let [first, second] = board_tags([Some(Vec2::ZERO), None]);
        assert_eq!(first.unwrap().center(), Vec2::new(400., 259.));
        assert!(second.is_none());
    }

    #[test]
    fn labels_clear_both_pilots_during_vertical_passes_and_at_every_seam() {
        let horizontal = [-430., -400., -381., -358., 0., 27., 358., 381., 400., 430.];
        let vertical = [
            -330., -300., -280., -251., 0., 41., 168., 202., 231., 245., 259., 300., 330.,
        ];
        for first in horizontal
            .into_iter()
            .flat_map(|x| vertical.map(|y| Vec2::new(x, y)))
        {
            for second in horizontal
                .into_iter()
                .flat_map(|x| vertical.map(|y| Vec2::new(x, y)))
            {
                let [one, two] = board_tags([Some(first), Some(second)]).map(Option::unwrap);
                assert!(
                    (one.center().x - two.center().x).abs() >= one.width
                        || (one.center().y - two.center().y).abs() >= one.height
                );
                for plate in [one, two] {
                    assert!(plate.left() >= 0. && plate.right() <= WIN_W);
                    assert!(plate.top() >= 46. && plate.bottom() <= WIN_H);
                    for pilot in [first, second] {
                        let point = Vec2::new(WIN_W * 0.5 + pilot.x, WIN_H * 0.5 - pilot.y);
                        assert!(
                            !plate.expand(PAN_REACH).contains(point),
                            "{plate:?} covers {point:?}"
                        );
                    }
                }
            }
        }
    }
}
