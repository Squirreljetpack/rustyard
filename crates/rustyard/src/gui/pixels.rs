//! The pixel look of rustyard.store, drawn from plain quads: a dissolve along
//! the top edge of a card, and a strip of shipping containers on dissolving
//! ground under the Discover header. Every cell comes from a small
//! deterministic function, so the art is the same on every frame and every
//! computer, and fits any width.

use iced::advanced::widget::Tree;
use iced::advanced::{Layout, Widget, layout, mouse, renderer};
use iced::{Color, Element, Length, Rectangle, Size, Theme, color};

/// The pixel art palette of the website.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Orange,
    Rust,
    Char,
}

impl Ink {
    /// Base, shade and light.
    fn colors(self) -> [Color; 3] {
        match self {
            Ink::Orange => [color!(0xfd5501), color!(0xc23e02), color!(0xff7f3a)],
            Ink::Rust => [color!(0xb5400f), color!(0x87300b), color!(0xd65a1e)],
            Ink::Char => [color!(0x3b3733), color!(0x26231f), color!(0x5a544d)],
        }
    }

    /// The colour of a category's cards, as in the website's catalog.
    pub fn for_category(category: Option<&str>) -> Ink {
        match category {
            Some("productivity" | "data") => Ink::Rust,
            Some("terminal" | "system") => Ink::Char,
            _ => Ink::Orange,
        }
    }
}

const OUTLINE: Color = color!(0x1c1411);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Paint {
    Base(Ink),
    Shade(Ink),
    Light(Ink),
    Outline,
    /// The base colour a third (1) or two thirds (2) of the way to the page.
    Fade(Ink, u8),
}

impl Paint {
    fn color(self, page: Color) -> Color {
        match self {
            Paint::Base(i) => i.colors()[0],
            Paint::Shade(i) => i.colors()[1],
            Paint::Light(i) => i.colors()[2],
            Paint::Outline => OUTLINE,
            Paint::Fade(i, step) => mix(i.colors()[0], page, f32::from(step) / 3.0),
        }
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: 1.0,
    }
}

fn hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x85eb_ca77) ^ seed.wrapping_mul(0xc2b2_ae3d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

/// A number in 0..1 for a cell.
fn unit(x: u32, y: u32, seed: u32) -> f32 {
    (hash(x, y, seed) >> 8) as f32 / (1u32 << 24) as f32
}

/// How many cells of each row are filled, from the edge inwards.
const DISSOLVE: [f32; 4] = [1.0, 0.5, 0.26, 0.08];

/// A dissolve that is solid at its top row and thins out downwards.
fn dissolve_cell(ink: Ink, col: u32, row: u32, seed: u32) -> Option<Paint> {
    let density = *DISSOLVE.get(row as usize)?;
    if unit(col, row, seed) >= density {
        return None;
    }
    let lighter = unit(col, row, seed ^ 0x5bd1_e995) < if row < 2 { 0.2 } else { 0.8 };
    Some(match (row < 2, lighter) {
        (true, false) => Paint::Base(ink),
        (true, true) | (false, true) => Paint::Fade(ink, 1),
        (false, false) => Paint::Fade(ink, 2),
    })
}

const CRATE_ROWS: u32 = 5;
const LEVELS: u32 = 2;
const STACK_ROWS: u32 = CRATE_ROWS * LEVELS;
const YARD_ROWS: u32 = STACK_ROWS + DISSOLVE.len() as u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Crate {
    x: u32,
    width: u32,
    /// 0 on the ground, 1 stacked on top.
    level: u32,
    ink: Ink,
}

/// Clusters of containers with room between them, some stacked two high.
fn crates(cols: u32, seed: u32) -> Vec<Crate> {
    let mut out = Vec::new();
    let pick = |n: u32| match hash(n, 7, seed) % 20 {
        0..=8 => Ink::Orange,
        9..=14 => Ink::Rust,
        _ => Ink::Char,
    };
    let mut x = 2 + hash(0, 1, seed) % 8;
    let mut n = 0;
    while x + 12 <= cols {
        let start = x;
        let count = 1 + hash(n, 2, seed) % 3;
        for _ in 0..count {
            n += 1;
            let width = 12 + hash(n, 3, seed) % 5;
            if x + width > cols {
                break;
            }
            out.push(Crate {
                x,
                width,
                level: 0,
                ink: pick(n),
            });
            x += width + 1;
        }
        let span = (x - start).saturating_sub(1);
        if span >= 12 && hash(n, 4, seed) % 100 < 55 {
            n += 1;
            let width = (12 + hash(n, 5, seed) % 4).min(span);
            let offset = hash(n, 6, seed) % (span - width + 1);
            out.push(Crate {
                x: start + offset,
                width,
                level: 1,
                ink: pick(n),
            });
        }
        n += 1;
        x += 8 + hash(n, 8, seed) % 24;
    }
    out
}

fn crate_cell(c: &Crate, col: u32, row: u32) -> Paint {
    let (cx, cy) = (col - c.x, row);
    let edge = cx == 0 || cx + 1 == c.width || cy == 0 || cy + 1 == CRATE_ROWS;
    if edge || (c.width > 8 && cx + 4 == c.width) {
        Paint::Outline
    } else if cy == 1 {
        Paint::Light(c.ink)
    } else if cx % 2 == 0 {
        Paint::Shade(c.ink)
    } else {
        Paint::Base(c.ink)
    }
}

fn yard_cell(crates: &[Crate], col: u32, row: u32, seed: u32) -> Option<Paint> {
    if row >= STACK_ROWS {
        let ground = row - STACK_ROWS;
        return dissolve_cell(Ink::Char, col, ground, seed).map(|p| match p {
            Paint::Base(_) if unit(col, ground, seed ^ 0x27d4_eb2f) < 0.2 => Paint::Shade(Ink::Char),
            p => p,
        });
    }
    let level = LEVELS - 1 - row / CRATE_ROWS;
    let c = crates
        .iter()
        .find(|c| c.level == level && (c.x..c.x + c.width).contains(&col))?;
    Some(crate_cell(c, col, row % CRATE_ROWS))
}

#[derive(Debug, Clone, Copy)]
enum Art {
    Dissolve(Ink),
    Yard,
}

/// A strip of pixel art as wide as its place and a fixed number of cells tall.
pub struct Pixels {
    art: Art,
    cell: f32,
    seed: u32,
    /// The radius of the card corners the strip sits in; cells outside them
    /// are left out.
    corner: f32,
    /// Drawn on a card rather than on the page, which the faded cells
    /// blend towards.
    paper: bool,
    /// How much of the ink shows, from 0 to 1; the rest is the ground.
    strength: f32,
}

/// The dissolve along the top edge of a card.
pub fn dissolve(ink: Ink, seed: u32) -> Pixels {
    Pixels {
        art: Art::Dissolve(ink),
        cell: 4.0,
        seed,
        corner: 0.0,
        paper: false,
        strength: 1.0,
    }
}

/// Containers on dissolving ground.
pub fn yard(seed: u32) -> Pixels {
    Pixels {
        art: Art::Yard,
        cell: 4.0,
        seed,
        corner: 0.0,
        paper: false,
        strength: 1.0,
    }
}

impl Pixels {
    pub fn corner(self, radius: f32) -> Self {
        Pixels { corner: radius, ..self }
    }

    pub fn on_paper(self) -> Self {
        Pixels { paper: true, ..self }
    }

    /// Cells of `size` pixels; 4 unless set.
    pub fn cell(self, size: f32) -> Self {
        Pixels { cell: size, ..self }
    }

    /// Shows `strength` of the ink over the ground, as the website's cards
    /// fade their dissolve by how much of the app is Rust.
    pub fn strength(self, strength: f32) -> Self {
        Pixels {
            strength: strength.clamp(0.0, 1.0),
            ..self
        }
    }

    fn rows(&self) -> u32 {
        match self.art {
            Art::Dissolve(_) => DISSOLVE.len() as u32,
            Art::Yard => YARD_ROWS,
        }
    }

    /// Whether the middle of the cell from `x0` to `x1`, `y0` down, lies
    /// outside the rounded corners.
    fn outside_corner(&self, x0: f32, x1: f32, y0: f32, width: f32) -> bool {
        let r = self.corner;
        let (x, y) = ((x0 + x1) / 2.0, y0 + self.cell / 2.0);
        if r <= 0.0 || y >= r {
            return false;
        }
        let out = |cx: f32| (cx - x).powi(2) + (r - y).powi(2) > r * r;
        (x < r && out(r)) || (x > width - r && out(width - r))
    }
}

impl<M, R: iced::advanced::Renderer> Widget<M, Theme, R> for Pixels {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.rows() as f32 * self.cell))
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &R, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, Length::Fill, self.rows() as f32 * self.cell)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if bounds.intersection(viewport).is_none() {
            return;
        }
        let page = if self.paper {
            super::style::forge(theme).card
        } else {
            theme.palette().background
        };
        let cell = self.cell;
        let cols = (bounds.width / cell).ceil() as u32;
        let crates = match self.art {
            Art::Yard => crates(cols, self.seed),
            Art::Dissolve(_) => Vec::new(),
        };
        let paint = |col: u32, row: u32| -> Option<Color> {
            let x0 = col as f32 * cell;
            let x1 = (x0 + cell).min(bounds.width);
            if self.outside_corner(x0, x1, row as f32 * cell, bounds.width) {
                return None;
            }
            let p = match self.art {
                Art::Dissolve(ink) => dissolve_cell(ink, col, row, self.seed),
                Art::Yard => yard_cell(&crates, col, row, self.seed),
            };
            p.map(|p| mix(page, p.color(page), self.strength))
        };
        for row in 0..self.rows() {
            let mut col = 0;
            while col < cols {
                let Some(c) = paint(col, row) else {
                    col += 1;
                    continue;
                };
                let start = col;
                col += 1;
                while col < cols && paint(col, row) == Some(c) {
                    col += 1;
                }
                let x = start as f32 * cell;
                let width = (col as f32 * cell).min(bounds.width) - x;
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: bounds.x + x,
                            y: bounds.y + row as f32 * cell,
                            width,
                            height: cell,
                        },
                        ..renderer::Quad::default()
                    },
                    c,
                );
            }
        }
    }
}

impl<'a, M: 'a, R: iced::advanced::Renderer + 'a> From<Pixels> for Element<'a, M, Theme, R> {
    fn from(p: Pixels) -> Self {
        Element::new(p)
    }
}

/// A small pixel icon in the text colour, from rows of `#` and `.`.
pub struct Glyph {
    rows: &'static [&'static str],
    cell: f32,
}

/// A sun, for the header's switch to the light theme.
pub const SUN: &[&str] = &[
    "....#....",
    ".#.....#.",
    "...###...",
    "..#####..",
    "#.#####.#",
    "..#####..",
    "...###...",
    ".#.....#.",
    "....#....",
];

/// A crescent moon, for the switch to the dark theme.
pub const MOON: &[&str] = &[
    "...###...",
    "..##.....",
    ".##......",
    ".##......",
    ".##......",
    ".###....#",
    "..######.",
    "...####..",
    ".........",
];

pub fn glyph(rows: &'static [&'static str], cell: f32) -> Glyph {
    Glyph { rows, cell }
}

impl Glyph {
    fn size(&self) -> Size {
        let cols = self.rows.iter().map(|r| r.len()).max().unwrap_or(0);
        Size::new(cols as f32 * self.cell, self.rows.len() as f32 * self.cell)
    }
}

impl<M, R: iced::advanced::Renderer> Widget<M, Theme, R> for Glyph {
    fn size(&self) -> Size<Length> {
        let s = Glyph::size(self);
        Size::new(Length::Fixed(s.width), Length::Fixed(s.height))
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &R, limits: &layout::Limits) -> layout::Node {
        let s = Glyph::size(self);
        layout::atomic(limits, s.width, s.height)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut R,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let b = layout.bounds();
        for (y, line) in self.rows.iter().enumerate() {
            for (x, c) in line.bytes().enumerate() {
                if c != b'#' {
                    continue;
                }
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: b.x + x as f32 * self.cell,
                            y: b.y + y as f32 * self.cell,
                            width: self.cell,
                            height: self.cell,
                        },
                        ..renderer::Quad::default()
                    },
                    style.text_color,
                );
            }
        }
    }
}

impl<'a, M: 'a, R: iced::advanced::Renderer + 'a> From<Glyph> for Element<'a, M, Theme, R> {
    fn from(g: Glyph) -> Self {
        Element::new(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(row: u32) -> usize {
        (0..400)
            .filter(|c| dissolve_cell(Ink::Orange, *c, row, 3).is_some())
            .count()
    }

    #[test]
    fn a_dissolve_is_solid_at_the_edge_and_thins_out() {
        assert_eq!(filled(0), 400);
        let rows: Vec<usize> = (0..DISSOLVE.len() as u32).map(filled).collect();
        assert!(rows.windows(2).all(|w| w[0] > w[1]), "{rows:?}");
        assert!(rows[3] > 0);
        assert_eq!(filled(DISSOLVE.len() as u32), 0);
    }

    #[test]
    fn the_art_is_the_same_every_time() {
        assert_eq!(crates(240, 9), crates(240, 9));
        assert_ne!(crates(240, 9), crates(240, 10));
    }

    #[test]
    fn containers_fit_and_stack_on_others() {
        for cols in [40, 120, 260, 400] {
            let all = crates(cols, 1);
            assert!(!all.is_empty());
            for c in &all {
                assert!(c.x + c.width <= cols);
                assert!(c.width >= 12);
            }
            for top in all.iter().filter(|c| c.level == 1) {
                let under = |x: u32| {
                    all.iter()
                        .any(|c| c.level == 0 && (c.x..c.x + c.width + 1).contains(&x))
                };
                assert!((top.x..top.x + top.width).all(under), "{top:?} floats");
            }
        }
    }

    #[test]
    fn a_container_has_an_outline() {
        let c = Crate {
            x: 10,
            width: 14,
            level: 0,
            ink: Ink::Rust,
        };
        assert_eq!(crate_cell(&c, 10, 2), Paint::Outline);
        assert_eq!(crate_cell(&c, 15, 0), Paint::Outline);
        assert_eq!(crate_cell(&c, 15, 1), Paint::Light(Ink::Rust));
        assert!(matches!(crate_cell(&c, 15, 2), Paint::Base(_) | Paint::Shade(_)));
    }

    #[test]
    fn cells_outside_rounded_corners_are_left_out() {
        let p = dissolve(Ink::Orange, 1).corner(12.0);
        assert!(p.outside_corner(0.0, 4.0, 0.0, 300.0));
        assert!(p.outside_corner(296.0, 300.0, 0.0, 300.0));
        assert!(!p.outside_corner(100.0, 104.0, 0.0, 300.0));
        assert!(!p.outside_corner(0.0, 4.0, 12.0, 300.0));
    }
}
