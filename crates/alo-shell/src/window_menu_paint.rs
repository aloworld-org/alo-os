//! Icon-only window controls. The Ask field and refusals keep their text.
//! The menu reading layer exposes each action by name to assistive technology.

use std::sync::OnceLock;

use alo_appearance::Role;
use alo_vector_shapes::AShape;
use cosmic_text::{Attrs, FontSystem, Metrics, Weight};
use smithay::utils::{Logical, Physical, Rectangle};

use crate::painted::{Inked, Washed};
use crate::window_edge_look::{INK, MUTED};
use crate::window_menu::{WhatARowDoes, WindowMenu};

/// Neutral fill for layout tiles.
pub(crate) const TILE: [u8; 3] = [246; 3];
/// Hover and keyboard selection.
pub(crate) const SELECTED: [u8; 3] = [232; 3];

/// What a person is doing to the panel, which is all that changes its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointingAtTheMenu {
    /// The choice the pointer is over, if it is over one.
    pub hovered: Option<WhatARowDoes>,
    /// The choice the keyboard is on, if it is on one.
    pub focused: Option<WhatARowDoes>,
    /// Where Left or Right in hand would put the window, while it is.
    pub preview: Option<ThePreview>,
}

/// The outline of where a placement would put a window.
///
/// **It never moves or resizes the real window**: it is drawn over the
/// screen, above every window, and is gone as soon as the choice is not in
/// hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThePreview {
    /// The destination, band included, in the band's own units on this
    /// display.
    pub outline: Rectangle<i32, Logical>,
    /// Accessible preview description. Only fit failures are painted.
    pub says: alo_strings::Word,
}

/// The preview's line and corner: `11:90`, 2 wide, corner 15.
const THE_PREVIEWS_LINE: (f32, f32) = (2.0, 15.0);
/// Where the preview's words sit: 20 in from its left, 30 up from its foot.
const THE_PREVIEWS_WORDS: (i32, i32) = (20, 30);
/// The room round the preview's words, so they read over any window.
const ROUND_THE_PREVIEWS_WORDS: i32 = 6;

impl PointingAtTheMenu {
    /// The choice in hand: the keyboard's, or else the pointer's.
    #[must_use]
    pub const fn in_hand(self) -> Option<WhatARowDoes> {
        match self.focused {
            Some(it) => Some(it),
            None => self.hovered,
        }
    }
}

/// The panel's corner. `11:51`.
const THE_PANELS_CORNER: f32 = 16.0;
/// A placement picture's corner. `11:55`.
const A_PICTURES_CORNER: f32 = 10.0;
/// A row's corner. `11:68`.
const A_ROWS_CORNER: f32 = 7.0;
/// *Help with this window*'s corner. `11:76`.
const ALOS_ROWS_CORNER: f32 = 23.0;
/// The shadow: how far down, how soft, how strong. `11:51`'s effect.
const THE_SHADOW: (f32, f32, f32) = (8.0, 24.0, 0.08);
/// The same centered monitor outline for halves, thirds and quarters.
const THE_OUTLINE: (i32, i32) = (36, 24);
/// Three units of clearance on all four sides.
const fn the_placement(does: WhatARowDoes) -> (i32, i32, i32, i32) {
    match does {
        WhatARowDoes::Left => (3, 3, 14, 18),
        WhatARowDoes::Right => (19, 3, 14, 18),
        _ => (3, 3, 30, 18),
    }
}
/// The full-screen icon, read once.
fn the_full_screen_mark() -> Option<&'static AShape> {
    /// Read once, or not at all.
    static MARK: OnceLock<Option<AShape>> = OnceLock::new();
    MARK.get_or_init(|| {
        AShape::read(include_str!("../icons/the-window-controls/full-screen.svg")).ok()
    })
    .as_ref()
}

/// A role as three bytes.
pub(crate) fn rgb(role: Role) -> [u8; 3] {
    let it = role.colour();
    [it.red(), it.green(), it.blue()]
}

/// The panel, drawn: its rasters, back to front, and its words.
#[must_use]
pub(crate) fn the_panel_drawn(
    menu: &WindowMenu,
    pointing: PointingAtTheMenu,
    field: Option<crate::window_field_paint::TheFieldAsTyped<'_>>,
    fonts: &mut FontSystem,
    scale: u32,
    output: (i32, i32),
) -> (Vec<Washed>, Vec<Inked>) {
    let fraction = f64::from(scale.max(1)) / 100.0;
    let px = |it: i32| scaled(it, scale);
    let mut rasters = Vec::new();
    if menu.thread.is_none() {
        rasters.extend(the_body(in_pixels(menu.panel, scale), fraction));
    }
    if let Some(review) = &menu.review {
        let mut words = Vec::new();
        if menu.thread.is_some() {
            (rasters, words) = crate::application_panel_paint::draw(menu, fonts, scale, output.1);
        }
        let panel = review.panel;
        let question = in_a_weight(
            fonts,
            &review.sentence,
            Weight::MEDIUM,
            metrics(13.0, 18.0, fraction),
            px(panel.size.w - 24),
            [255; 3],
            INK,
        )
        .cropped_to_its_ink();
        words.extend(question.placed(px(panel.loc.x + 12), px(panel.loc.y + 16), output.1));
        for (area, allow) in review.choices() {
            let ground = if allow { INK } else { TILE };
            let label = if allow { "Allow once" } else { "Deny" };
            rasters.extend(a_rounded_fill(
                in_pixels(area, scale),
                as_f32(9.0 * fraction),
                ground,
            ));
            let text = in_a_weight(
                fonts,
                label,
                Weight::MEDIUM,
                metrics(13.0, 18.0, fraction),
                px(area.size.w),
                ground,
                if allow { [255; 3] } else { INK },
            )
            .cropped_to_its_ink();
            let x = px(area.loc.x) + (px(area.size.w) - text.width) / 2;
            let y = px(area.loc.y) + (px(area.size.h) - text.height) / 2;
            words.extend(text.placed(x, y, output.1));
        }
        return (rasters, words);
    }
    for divider in std::iter::once(menu.divider).chain(menu.before_alo) {
        rasters.extend(a_rounded_fill(in_pixels(divider, scale), 0.0, [230; 3]));
    }
    let in_hand = pointing.in_hand();
    for row in &menu.rows {
        let area = in_pixels(row.row, scale);
        let held = in_hand == Some(row.does);
        let alos = row.does == WhatARowDoes::HelpWithThisWindow;
        if menu.is_composer() {
            continue;
        }
        let ground = if alos || row.does.is_a_picture() {
            // **Teal never decorates an idle entry** (§7): the row is the
            // panel's own quiet ground, as `11:76` draws it.
            if held { SELECTED } else { TILE }
        } else if held {
            SELECTED
        } else {
            [255; 3]
        };
        let corner = if alos {
            ALOS_ROWS_CORNER
        } else if row.does.is_a_picture() {
            A_PICTURES_CORNER
        } else {
            A_ROWS_CORNER
        };
        rasters.extend(a_rounded_fill(
            area,
            as_f32(f64::from(corner) * fraction),
            ground,
        ));
        if row.does.is_a_picture() {
            rasters.extend(the_placement_picture(
                row.row, row.does, held, scale, fraction,
            ));
        } else if matches!(row.does, WhatARowDoes::Tile(_) | WhatARowDoes::FitAll) {
            let x = row.row.loc.x + (row.row.size.w - THE_OUTLINE.0) / 2;
            let y = row.row.loc.y + (row.row.size.h - THE_OUTLINE.1) / 2;
            let outline = Rectangle::new((x, y).into(), THE_OUTLINE.into());
            rasters.extend(a_ring_of(
                in_pixels(outline, scale),
                as_f32(3.0 * fraction),
                as_f32(fraction).max(1.0),
                MUTED,
            ));
            let mut draw_part = |dx, dy, w, h| {
                let part = Rectangle::new((x + 3 + dx, y + 3 + dy).into(), (w, h).into());
                rasters.extend(a_rounded_fill(
                    in_pixels(part, scale),
                    as_f32(fraction),
                    INK,
                ));
            };
            if let WhatARowDoes::Tile(tile) = row.does {
                let (col, line, cols, lines) = tile.grid();
                draw_part(
                    col * (30 / cols),
                    line * (18 / lines),
                    30 / cols,
                    18 / lines,
                );
            } else {
                draw_part(0, 0, 14, 18);
                draw_part(16, 0, 14, 8);
                draw_part(16, 10, 14, 8);
            }
        } else if matches!(row.does,WhatARowDoes::FullScreen|WhatARowDoes::ExitFullScreen)
            // The word *alo* stands where the other rows have a mark.
            && let Some(mark) = the_full_screen_mark()
        {
            let at = Rectangle::new(
                (
                    row.row.loc.x + (row.row.size.w - 22) / 2,
                    row.row.loc.y + (row.row.size.h - 22) / 2,
                )
                    .into(),
                (22, 22).into(),
            );
            rasters.extend(a_mark(in_pixels(at, scale), mark, INK));
        }
        if pointing.focused == Some(row.does) {
            rasters.extend(a_ring(area, as_f32(f64::from(corner) * fraction), fraction));
        }
    }
    // **The preview goes under the panel**, which stays readable over it.
    let mut words = Vec::new();
    let mut under = Vec::new();
    if let Some(preview) = pointing.preview {
        under.extend(a_ring_of(
            in_pixels(preview.outline, scale),
            as_f32(f64::from(THE_PREVIEWS_LINE.1) * fraction),
            as_f32(f64::from(THE_PREVIEWS_LINE.0) * fraction).max(1.0),
            INK,
        ));
        if preview.says == alo_access::words::NO_ROOM_IN_HALF
            || preview.says == alo_access::words::TILE_TOO_SMALL
        {
            let shaped = in_a_weight(
                fonts,
                preview.says.says(),
                Weight(400),
                metrics(12.0, 16.0, fraction),
                px((preview.outline.size.w - 2 * THE_PREVIEWS_WORDS.0).max(1)),
                [255; 3],
                MUTED,
            )
            .cropped_to_its_ink();
            let across = px(preview.outline.loc.x + THE_PREVIEWS_WORDS.0);
            let down = px(preview.outline.loc.y + preview.outline.size.h - THE_PREVIEWS_WORDS.1);
            let room = px(ROUND_THE_PREVIEWS_WORDS);
            under.extend(a_rounded_fill(
                Rectangle::new(
                    (across - room, down - room).into(),
                    (shaped.width + 2 * room, shaped.height + 2 * room).into(),
                ),
                as_f32(4.0 * fraction),
                [255; 3],
            ));
            words.extend(shaped.placed(across, down, output.1));
        }
    }
    rasters.splice(0..0, under);

    if menu.thread.is_some() {
        let (base, ink) = crate::application_panel_paint::draw(menu, fonts, scale, output.1);
        rasters.splice(0..0, base);
        words.extend(ink);
    }
    if let Some(context) = &menu.context {
        let room = menu.panel.size.w - 28;
        let fitted =
            crate::window_edge_title::fitted(fonts, context, room, metrics(12.0, 16.0, 1.0));
        let shaped = in_a_weight(
            fonts,
            &fitted.shown,
            Weight::MEDIUM,
            metrics(12.0, 16.0, fraction),
            px(room),
            [255; 3],
            INK,
        )
        .cropped_to_its_ink();
        words.extend(shaped.placed(
            px(menu.panel.loc.x + 14),
            px(menu.panel.loc.y + 11),
            output.1,
        ));
    }
    if let Some(row) = menu
        .rows
        .iter()
        .find(|row| row.does == WhatARowDoes::HelpWithThisWindow)
    {
        // Keep the full contextual name in the accessibility tree.
        let label = match row.does.its_own_word().says() {
            "Ask about this window…" => "Ask alo…",
            translated => translated,
        };
        let held = in_hand == Some(row.does);
        let (caret, typed_words) = crate::window_field_paint::the_field_drawn(
            fonts,
            crate::window_field_paint::TheFieldNow {
                row: row.row,
                compact: menu.is_composer(),
                prompt: label,
                typed: field,
                has_the_keyboard: pointing.focused == Some(row.does),
                held,
            },
            scale,
            fraction,
            output,
        );
        rasters.extend(caret);
        words.extend(typed_words);
    }
    (rasters, words)
}

/// Text in alo's own face at another weight than its labels'.
pub(crate) fn in_a_weight(
    fonts: &mut FontSystem,
    text: &str,
    weight: Weight,
    metrics: Metrics,
    width: i32,
    ground: [u8; 3],
    ink: [u8; 3],
) -> crate::painted_text::Shaped {
    let attrs: Attrs<'_> = crate::painted_text::alos_own_text().weight(weight);
    crate::painted_text::sentence_in_runs(
        fonts,
        &[(text, attrs.clone())],
        &attrs,
        width,
        metrics,
        ground,
        ink,
    )
}

/// Type at a size and line height, at the display's scale.
pub(crate) fn metrics(size: f32, line: f32, fraction: f64) -> Metrics {
    let fraction = as_f32(fraction);
    Metrics::new(size * fraction, line * fraction)
}

/// The panel's body: its shadow, its line and its white, as one raster that
/// reaches past the panel by the shadow's softness.
fn the_body(panel: Rectangle<i32, Physical>, fraction: f64) -> Option<Washed> {
    let (down, soft, strength) = THE_SHADOW;
    let (down, soft) = (
        as_f32(f64::from(down) * fraction),
        as_f32(f64::from(soft) * fraction),
    );
    let corner = as_f32(f64::from(THE_PANELS_CORNER) * fraction);
    let line = as_f32(fraction).max(1.0);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a shadow's reach in pixels is well inside an i32"
    )]
    let reach = soft.ceil() as i32;
    let area = Rectangle::<i32, Physical>::new(
        (panel.loc.x - reach, panel.loc.y - reach).into(),
        (
            panel.size.w + 2 * reach,
            panel.size.h + 2 * reach + as_i32(down),
        )
            .into(),
    );
    let (l, t) = (as_f32_i(panel.loc.x), as_f32_i(panel.loc.y));
    let (w, h) = (as_f32_i(panel.size.w), as_f32_i(panel.size.h));
    let edging = [230; 3];
    let white = [255; 3];
    crate::a_window_raised::raster(area, |x, y| {
        let d = away(x - l, y - t, w, h, corner);
        if d < 0.5 {
            let inside = (0.5 - d).clamp(0.0, 1.0);
            let within = (0.5 - (d + line)).clamp(0.0, 1.0);
            let colour = if within > 0.5 { white } else { edging };
            return (colour, inside);
        }
        let shadow = away(x - l, y - t - down, w, h, corner).max(0.0);
        let fall = (1.0 - shadow / soft.max(1.0)).clamp(0.0, 1.0);
        (INK, strength * fall * fall)
    })
}

/// A placement picture's outline and the placement in it.
fn the_placement_picture(
    picture: Rectangle<i32, Logical>,
    does: WhatARowDoes,
    held: bool,
    scale: u32,
    fraction: f64,
) -> Vec<Washed> {
    let outline = Rectangle::<i32, Logical>::new(
        (
            picture.loc.x + (picture.size.w - THE_OUTLINE.0) / 2,
            picture.loc.y + (picture.size.h - THE_OUTLINE.1) / 2,
        )
            .into(),
        (THE_OUTLINE.0, THE_OUTLINE.1).into(),
    );
    let (x, y, w, h) = the_placement(does);
    let placement = Rectangle::<i32, Logical>::new(
        (outline.loc.x + x, outline.loc.y + y).into(),
        (w, h).into(),
    );
    let fill = if held { INK } else { MUTED };
    let mut drawn = Vec::new();
    drawn.extend(a_ring_of(
        in_pixels(outline, scale),
        as_f32(4.0 * fraction),
        as_f32(fraction).max(1.0),
        MUTED,
    ));
    drawn.extend(a_rounded_fill(
        in_pixels(placement, scale),
        as_f32(2.0 * fraction),
        fill,
    ));
    drawn
}

/// A filled rounded rectangle.
pub(crate) fn a_rounded_fill(
    area: Rectangle<i32, Physical>,
    corner: f32,
    colour: [u8; 3],
) -> Option<Washed> {
    let (l, t) = (as_f32_i(area.loc.x), as_f32_i(area.loc.y));
    let (w, h) = (as_f32_i(area.size.w), as_f32_i(area.size.h));
    crate::a_window_raised::raster(area, |x, y| {
        let d = away(x - l, y - t, w, h, corner);
        (colour, (0.5 - d).clamp(0.0, 1.0))
    })
}

/// The keyboard's charcoal ring round a choice, 2 wide.
fn a_ring(area: Rectangle<i32, Physical>, corner: f32, fraction: f64) -> Option<Washed> {
    a_ring_of(area, corner, as_f32(2.0 * fraction).max(1.0), INK)
}

/// A line `width` wide just inside a rounded rectangle.
pub(crate) fn a_ring_of(
    area: Rectangle<i32, Physical>,
    corner: f32,
    width: f32,
    colour: [u8; 3],
) -> Option<Washed> {
    let (l, t) = (as_f32_i(area.loc.x), as_f32_i(area.loc.y));
    let (w, h) = (as_f32_i(area.size.w), as_f32_i(area.size.h));
    crate::a_window_raised::raster(area, |x, y| {
        let d = away(x - l, y - t, w, h, corner);
        let on = (0.5 - d).clamp(0.0, 1.0) * (d + width + 0.5).clamp(0.0, 1.0);
        (colour, on)
    })
}

/// A vector mark inked into its box.
pub(crate) fn a_mark(at: Rectangle<i32, Physical>, shape: &AShape, ink: [u8; 3]) -> Option<Washed> {
    let (Ok(wide), Ok(tall)) = (u32::try_from(at.size.w), u32::try_from(at.size.h)) else {
        return None;
    };
    if wide == 0 || tall == 0 {
        return None;
    }
    let pixels = shape
        .coverage(wide, tall)
        .into_iter()
        .flat_map(|covered| [ink[0], ink[1], ink[2], covered])
        .collect();
    Some(
        Washed {
            area: crate::painted::drawn_at(at),
            pixels,
        }
        .premultiplied(),
    )
}

/// How far a point is outside a `w × h` rectangle at the origin with rounded
/// corners, negative inside.
fn away(px: f32, py: f32, w: f32, h: f32, corner: f32) -> f32 {
    let corner = corner.min(w / 2.0).min(h / 2.0).max(0.0);
    let (cx, cy) = (w / 2.0, h / 2.0);
    let qx = (px - cx).abs() - (cx - corner);
    let qy = (py - cy).abs() - (cy - corner);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - corner
}

/// A length at the display's scale.
pub(crate) fn scaled(length: i32, scale: u32) -> i32 {
    i32::try_from(i64::from(length) * i64::from(scale.max(1)) / 100).unwrap_or(i32::MAX)
}

/// A logical rectangle in the display's pixels.
pub(crate) fn in_pixels(of: Rectangle<i32, Logical>, scale: u32) -> Rectangle<i32, Physical> {
    Rectangle::new(
        (scaled(of.loc.x, scale), scaled(of.loc.y, scale)).into(),
        (scaled(of.size.w, scale), scaled(of.size.h, scale)).into(),
    )
}

/// A scale as an `f32`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a display's scale and a few hundred units at it are well inside an f32"
)]
pub(crate) fn as_f32(it: f64) -> f32 {
    it as f32
}

/// A pixel count as an `f32`.
#[expect(
    clippy::cast_precision_loss,
    reason = "a position on a display is far inside an f32's exact range"
)]
fn as_f32_i(it: i32) -> f32 {
    it as f32
}

/// A length in pixels, rounded up.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a shadow's offset in pixels is well inside an i32"
)]
fn as_i32(it: f32) -> i32 {
    it.ceil() as i32
}

#[cfg(test)]
#[path = "window_menu_paint_tests.rs"]
mod tests;
