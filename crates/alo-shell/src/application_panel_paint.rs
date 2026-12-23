//! Draw only the shell-owned column. Client buffers and the task stay separate.
use crate::{
    painted::{Inked, Washed},
    window_menu::WindowMenu,
    window_menu_paint::{a_rounded_fill, as_f32, in_a_weight, in_pixels, metrics, scaled},
};
use cosmic_text::{FontSystem, Weight};
use smithay::utils::Rectangle;

/// Render newest messages first so the last reply always has room.
pub(crate) fn draw(
    menu: &WindowMenu,
    fonts: &mut FontSystem,
    scale: u32,
    limit: i32,
) -> (Vec<Washed>, Vec<Inked>) {
    let mut backgrounds = Vec::new();
    let mut words = Vec::new();
    let Some(thread) = &menu.thread else {
        return (backgrounds, words);
    };
    let px = |n| scaled(n, scale);
    let factor = f64::from(scale.max(1)) / 100.0;
    let panel = in_pixels(menu.panel, scale);
    let (x, y, w, h) = (panel.loc.x, panel.loc.y, panel.size.w, panel.size.h);
    let ink = [27; 3];
    let white = [255; 3];
    backgrounds.extend(a_rounded_fill(panel, 0.0, white));
    if let Some(pixels) = crate::the_docks_own_icons::greeting(px(32), px(24), white, ink) {
        words.push(Inked {
            area: alo_drawing::area::Area::new(
                (x + px(16), y + px(14)).into(),
                (px(32), px(24)).into(),
            ),
            pixels,
        });
    }
    let mut label = |text: &str, left: i32, top: i32, width: i32, bold: bool| {
        let shape = in_a_weight(
            fonts,
            text,
            if bold { Weight::BOLD } else { Weight::MEDIUM },
            metrics(if bold { 17.0 } else { 13.0 }, 20.0, factor),
            width.max(1),
            white,
            ink,
        )
        .cropped_to_its_ink();
        words.extend(shape.placed_between(left, top, top, limit.min(top + px(22))));
    };
    label("alo", x + px(54), y + px(16), px(52), true);
    for (expand, mark) in [(true, "↗"), (false, "›")] {
        if expand && !thread.expandable {
            continue;
        }
        let area = in_pixels(menu.side_icon(expand), scale);
        label(mark, area.loc.x + px(13), area.loc.y + px(10), px(22), true);
    }
    let bottom = y + h - px(if menu.review.is_some() { 106 } else { 96 });
    if menu.review.is_none() {
        label(
            if thread.review {
                "Review"
            } else {
                &thread.status
            },
            x + px(18),
            bottom + px(4),
            w - px(36),
            false,
        );
    }
    if let Some(row) = menu.rows.first() {
        let area = in_pixels(row.row, scale);
        backgrounds.extend(a_rounded_fill(area, as_f32(17.0 * factor), [214; 3]));
        let border = px(1).max(1);
        backgrounds.extend(a_rounded_fill(
            Rectangle::new(
                (area.loc.x + border, area.loc.y + border).into(),
                (area.size.w - 2 * border, area.size.h - 2 * border).into(),
            ),
            as_f32(16.0 * factor),
            white,
        ));
    }
    let top = y + px(58);
    let mut cursor = bottom - px(12);
    for (person, text) in &thread.turns {
        if cursor <= top {
            break;
        }
        let ground = if *person { [243; 3] } else { white };
        let available = if *person {
            w * 3 / 4 - px(26)
        } else {
            w - px(40)
        };
        let line = in_a_weight(
            fonts,
            text,
            Weight::NORMAL,
            metrics(14.0, 21.0, factor),
            available.max(1),
            ground,
            ink,
        )
        .cropped_to_its_ink();
        let left = if *person {
            x + w - px(30) - line.width_of_box
        } else {
            x + px(20)
        };
        let start = cursor - line.height - if *person { px(10) } else { 0 };
        if *person {
            let upper = (start - px(10)).max(top);
            backgrounds.extend(a_rounded_fill(
                Rectangle::new(
                    (left - px(12), upper).into(),
                    (line.width_of_box + px(24), cursor - upper).into(),
                ),
                as_f32(14.0 * factor),
                ground,
            ));
        }
        words.extend(line.placed_between(left, start, top, cursor.min(limit)));
        cursor = start - px(if *person { 30 } else { 20 });
    }
    (backgrounds, words)
}
