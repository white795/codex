//! CxLine's idle effects paint the existing rules and the free space after the prompt.
//! The composer owns visibility and frame scheduling. A status refresh with the same
//! model family and cadence leaves the animation clock alone.

use std::f64::consts::TAU;
use std::time::Duration;

use codex_protocol::openai_models::ReasoningEffort;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use crate::color::blend;
use crate::color::is_light;
use crate::terminal_palette::rgb_color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Official,
    Off,
    Adaptive(Animation),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Animation {
    family: Family,
    strength: u8,
    seconds: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Astra,
    Sol,
    Terra,
    Luna,
}

impl Effect {
    pub(super) fn for_model(model: &str, effort: Option<&ReasoningEffort>) -> Self {
        let family = model
            .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
            .find_map(|part| {
                if part.eq_ignore_ascii_case("astra") {
                    Some(Family::Astra)
                } else if part.eq_ignore_ascii_case("sol") {
                    Some(Family::Sol)
                } else if part.eq_ignore_ascii_case("terra") {
                    Some(Family::Terra)
                } else if part.eq_ignore_ascii_case("luna") {
                    Some(Family::Luna)
                } else {
                    None
                }
            });
        let Some(family) = family else {
            return Self::Off;
        };
        let (strength, seconds) = match effort {
            Some(ReasoningEffort::None) => return Self::Off,
            Some(ReasoningEffort::Minimal) => (1, 20),
            Some(ReasoningEffort::Low) => (2, 16),
            Some(ReasoningEffort::Medium | ReasoningEffort::Custom(_)) | None => (3, 13),
            Some(ReasoningEffort::High) => (4, 10),
            Some(ReasoningEffort::XHigh) => (5, 8),
            Some(ReasoningEffort::Max) => (6, 7),
            Some(ReasoningEffort::Ultra) => (7, 6),
            Some(ReasoningEffort::Persistent) => (4, 14),
        };
        Self::Adaptive(Animation {
            family,
            strength,
            seconds,
        })
    }
}

type Rgb = (u8, u8, u8);

struct Field<'a> {
    buf: &'a mut Buffer,
    area: Rect,
    prompt_end: u16,
    cursor: Option<(u16, u16)>,
    background: Rgb,
    rule: Rgb,
    shine: Rgb,
    phase: f64,
    strength: u8,
}

impl Animation {
    pub(super) fn render(
        self,
        area: Rect,
        prompt_end: u16,
        cursor: Option<(u16, u16)>,
        elapsed: Duration,
        background: Rgb,
        buf: &mut Buffer,
    ) {
        let mut field = Field {
            buf,
            area,
            prompt_end,
            cursor,
            background,
            rule: if is_light(background) {
                (150, 158, 185)
            } else {
                (128, 137, 167)
            },
            shine: if is_light(background) {
                (36, 45, 93)
            } else {
                (243, 247, 255)
            },
            phase: (0.16 + elapsed.as_secs_f64() / f64::from(self.seconds)).fract(),
            strength: self.strength,
        };
        match self.family {
            Family::Astra => field.astra(),
            Family::Sol => field.sol(),
            Family::Terra => field.terra(),
            Family::Luna => field.luna(),
        }
    }
}

impl Field<'_> {
    fn paint(&mut self, row: u16, column: i32, glyph: char, color: Rgb, power: f64) {
        if !(0..i32::from(self.area.width)).contains(&column) {
            return;
        }
        let x = self.area.x + column as u16;
        let y = if row == 2 {
            self.area.bottom() - 1
        } else {
            self.area.y + row
        };
        if self.cursor == Some((x, y)) || (row == 1 && x < self.prompt_end) {
            return;
        }
        let (symbol, base) = if row == 1 {
            (" ", self.background)
        } else {
            ("─", self.rule)
        };
        let cell = &mut self.buf[(x, y)];
        if cell.symbol() != symbol {
            return;
        }
        cell.modifier.remove(Modifier::DIM);
        cell.set_char(glyph)
            .set_fg(rgb_color(blend(color, base, power.min(1.0) as f32)));
    }

    fn astra(&mut self) {
        let (violet, silver, pink) = if is_light(self.background) {
            ((127, 64, 202), (61, 90, 189), (165, 58, 144))
        } else {
            ((203, 162, 255), (184, 202, 255), (247, 182, 251))
        };
        let width = f64::from(self.area.width);
        let slots = (width / 20.0).round().max(1.0) as u16;
        let head = if self.strength >= 3 {
            ((self.phase + 0.68).fract() * 2.3 * (width + 6.0)) as i32
        } else {
            -1
        };
        let in_flight = (0..i32::from(self.area.width)).contains(&head);
        // Stagger all three rows. Effort changes timing, never the number of stars.
        let mut stars = Vec::with_capacity(usize::from(slots) * 3);
        for row in 0..3 {
            for slot in 0..slots {
                let n = row * 43 + slot;
                let offset = (f64::from(row) + 0.3 + 0.4 * seed(n)) / 3.0;
                let x = ((f64::from(slot) + offset) * width / f64::from(slots)) as i32;
                if row == 1 && i32::from(self.area.x) + x < i32::from(self.prompt_end) + 4 {
                    continue;
                }
                if row == 0 && head >= 0 && (x - head).abs() < 6 {
                    continue;
                }
                let glint = wave(self.phase * f64::from(1 + n % 2) + seed(n + 23));
                let color = if n.is_multiple_of(3) { silver } else { violet };
                stars.push((glint, row, x, color));
            }
        }
        stars.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        for (rank, (glint, row, x, color)) in stars.into_iter().enumerate() {
            if rank == 0 || (!in_flight && rank == 1 && glint > 0.92) {
                self.paint(row, x, '✦', self.shine, 0.72 + 0.28 * glint);
            } else {
                let glyph = if glint > 0.7 {
                    '✧'
                } else if row == 1 {
                    '·'
                } else {
                    '∘'
                };
                self.paint(row, x, glyph, color, 0.28 + 0.42 * glint);
            }
        }
        if (0..i32::from(self.area.width) + 5).contains(&head) {
            for i in 1..=5 {
                let color = if i < 3 { pink } else { violet };
                self.paint(0, head - i, '─', color, 1.0 - f64::from(i) / 6.0);
            }
            self.paint(0, head, '✧', self.shine, 1.0);
        }
    }

    fn sol(&mut self) {
        let (orange, sun, fire) = if is_light(self.background) {
            ((186, 72, 3), (145, 87, 0), (164, 90, 5))
        } else {
            ((255, 138, 69), (255, 231, 150), (255, 190, 92))
        };
        let width = f64::from(self.area.width);
        let center = i32::from(self.area.width / 2);
        let phase = self.phase * if self.strength > 4 { 2.0 } else { 1.0 };
        let radius = 4.0 + f64::from(self.strength) * 5.0 / 7.0;
        let halo = width * (0.1 + 0.2 * wave(self.phase));
        for x in 0..i32::from(self.area.width) {
            let d = f64::from((x - center).abs());
            let heat = wave(d / (width * 0.52) - phase).powi(3);
            if x == center {
                self.paint(0, x, '☀', sun, 1.0);
            } else if d < 4.0 && self.strength > 2 {
                self.paint(
                    0,
                    x,
                    if d == 1.0 { '━' } else { '┄' },
                    sun,
                    0.72 + wave(self.phase) * 0.27,
                );
            } else {
                let color = if heat > 0.78 { sun } else { orange };
                let glyph = if heat > 0.88 { '━' } else { '─' };
                self.paint(
                    0,
                    x,
                    glyph,
                    color,
                    0.24 + heat * 0.74 + bell(d / radius) * 0.56,
                );
            }
            self.paint(2, x, '─', fire, 0.15 + 0.8 * bell(d / halo));
        }
    }

    fn terra(&mut self) {
        let (green, leaf) = if is_light(self.background) {
            ((23, 112, 85), (68, 133, 16))
        } else {
            ((88, 219, 156), (176, 235, 131))
        };
        let energy = f64::from(self.strength) / 7.0;
        for x in 0..self.area.width {
            let phase = f64::from(x) / (f64::from(self.area.width) * 0.65) - self.phase;
            let breeze = wave(phase);
            self.paint(0, i32::from(x), '─', green, 0.08 + 0.28 * breeze);
            let blade = seed(x);
            if blade > 0.84 - 0.23 * energy && x > 0 && x + 1 < self.area.width && x % 7 < 4 {
                let lean = (TAU * phase + blade).sin();
                let glyph = if lean > 0.35 {
                    '╱'
                } else if lean < -0.35 {
                    '╲'
                } else {
                    '╵'
                };
                let color = if blade > 0.88 { leaf } else { green };
                self.paint(2, i32::from(x), glyph, color, 0.65 + 0.35 * breeze);
            } else {
                self.paint(2, i32::from(x), '─', green, 0.32 + 0.51 * breeze);
            }
        }
        let start = f64::from(self.prompt_end - self.area.x) + 2.0;
        for i in 0..=u16::from(self.strength) * 4 / 7 {
            let fly = self.phase + seed(i);
            let x = start
                + (f64::from(self.area.width) - start - 2.0) * seed(7 + i)
                + 2.0 * (TAU * fly).sin();
            let glyph = if wave(fly) > 0.5 { '⠈' } else { '⡀' };
            self.paint(
                1,
                x.round() as i32,
                glyph,
                leaf,
                0.3 + 0.7 * wave(2.0 * fly),
            );
        }
    }

    fn luna(&mut self) {
        let (silver, water) = if is_light(self.background) {
            ((61, 90, 189), (22, 117, 167))
        } else {
            ((184, 202, 255), (127, 224, 255))
        };
        let moon = (f64::from(self.area.width - 1) * 0.74).round() as i32;
        let energy = f64::from(self.strength) / 7.0;
        let radius = 3.0 + energy * 4.0;
        let light = wave(self.phase - 0.5);
        let phase = self.phase * if self.strength > 4 { 2.0 } else { 1.0 };
        for x in 0..i32::from(self.area.width) {
            let d = f64::from((x - moon).abs());
            if x == moon {
                let phases = ['☽', '☽', '◑', '●', '●', '◐', '☾', '○'];
                self.paint(0, x, phases[(self.phase * 8.0) as usize], self.shine, 1.0);
                self.paint(2, x, '≋', self.shine, 0.72 + 0.28 * light);
            } else {
                self.paint(
                    0,
                    x,
                    '─',
                    silver,
                    0.16 + bell(d / radius) * (0.6 + 0.22 * light),
                );
                let crest = wave(d / (10.0 - 3.0 * energy) - phase).powi(3);
                if d > 2.0 && crest > 0.82 && d < radius * 3.5 {
                    self.paint(2, x, '≈', water, crest);
                } else {
                    let glow =
                        0.6 * crest * bell(d / (radius * 3.8)) + 0.4 * bell(d / (radius * 0.7));
                    self.paint(2, x, '─', water, 0.17 + glow);
                }
            }
            let flicker = wave(self.phase * 2.0 + f64::from(x) * 0.21);
            if d < radius + 1.0 && ((x - moon) % 2 == 0 || flicker > 0.68) {
                let glyph = if flicker > 0.72 {
                    '╌'
                } else if flicker > 0.3 {
                    '⠤'
                } else {
                    '⣀'
                };
                let color = if d < 2.0 { self.shine } else { silver };
                self.paint(
                    1,
                    x,
                    glyph,
                    color,
                    (0.62 + 0.35 * flicker) * bell(d / (radius * 1.12)),
                );
            }
        }
    }
}

fn wave(phase: f64) -> f64 {
    0.5 + 0.5 * (TAU * phase).cos()
}

fn bell(distance: f64) -> f64 {
    (-distance * distance).exp()
}

fn seed(index: u16) -> f64 {
    ((17.21 * f64::from(index) + 9.3).sin() * 997.0).rem_euclid(1.0)
}
