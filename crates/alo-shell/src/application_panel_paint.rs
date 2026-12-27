//! Draw only the shell-owned column. Client buffers and the task stay separate.
use crate::{
    painted::{Inked, Washed},
    window_menu::WindowMenu,
    window_menu_paint::{a_rounded_fill, as_f32, in_a_weight, in_pixels, metrics, scaled},
};
use cosmic_text::{FontSystem, Weight};
use smithay::utils::Rectangle;

/// Anchor a short exchange below the heading. A full thread keeps its
/// newest reply above the composer, with older turns clipped at the top.
fn lift_for_thread(first: i32, top: i32) -> i32 {
    (first - top).max(0)
}

/// Measure from the newest message back so the last reply always has room.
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
    let ink = crate::window_edge_look::INK;
    let muted = crate::window_edge_look::MUTED;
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
            metrics(if bold { 18.0 } else { 13.0 }, 22.0, factor),
            width.max(1),
            white,
            if bold { ink } else { muted },
        )
        .cropped_to_its_ink();
        words.extend(shape.placed_between(left, top, top, limit.min(top + px(22))));
    };
    label("Ask alo", x + px(54), y + px(16), px(108), true);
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
        let outline = [212, 218, 222];
        backgrounds.extend(a_rounded_fill(area, as_f32(15.0 * factor), outline));
        let border = px(1).max(1);
        backgrounds.extend(a_rounded_fill(
            Rectangle::new(
                (area.loc.x + border, area.loc.y + border).into(),
                (area.size.w - 2 * border, area.size.h - 2 * border).into(),
            ),
            as_f32(14.0 * factor),
            white,
        ));
    }
    let top = y + px(64);
    let mut messages = Vec::new();
    let mut cursor = bottom - px(12);
    for (person, text) in &thread.turns {
        if cursor <= top {
            break;
        }
        let ground = if *person { [243, 245, 246] } else { white };
        let available = if *person {
            w * 3 / 4 - px(26)
        } else {
            w - px(40)
        };
        let line = in_a_weight(
            fonts,
            text,
            Weight::NORMAL,
            metrics(15.0, 23.0, factor),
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
        let upper = if *person { start - px(10) } else { start };
        messages.push((*person, line, left, start, upper, cursor, ground));
        cursor = upper - px(20);
    }
    let lift = lift_for_thread(cursor + px(20), top);
    for (person, line, left, start, upper, end, ground) in messages {
        let start = start - lift;
        let cursor = end - lift;
        if person {
            let upper = (upper - lift).max(top);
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
    }
    (backgrounds, words)
}

#[cfg(test)]
mod tests {
    use super::{WindowMenu, draw, lift_for_thread};
    use crate::application_panel::Thread;
    use smithay::utils::Rectangle;

    #[test]
    fn short_threads_start_near_the_heading_and_long_ones_keep_the_latest_reply() {
        assert_eq!(lift_for_thread(412, 64), 348);
        assert_eq!(lift_for_thread(64, 64), 0);
        assert_eq!(lift_for_thread(-90, 64), 0);
        assert_eq!(lift_for_thread(824, 128), 696);
    }

    #[test]
    fn short_exchange_starts_below_the_heading_at_each_scale() -> Result<(), &'static str> {
        let mut fonts = cosmic_text::FontSystem::new();
        fonts
            .db_mut()
            .load_font_data(alo_drawing::fonts::MANROPE.to_vec());
        let menu = WindowMenu {
            thread: Some(Thread {
                turns: vec![(false, "Done".into()), (true, "Check".into())],
                expandable: true,
                status: "Complete".into(),
                review: false,
            }),
            review: None,
            context: None,
            panel: Rectangle::from_size((352, 620).into()),
            heading: (0, 0).into(),
            divider: Rectangle::from_size((1, 620).into()),
            before_alo: None,
            rows: vec![crate::window_menu::MenuRow {
                does: crate::window_menu::WhatARowDoes::HelpWithThisWindow,
                row: Rectangle::new((14, 558).into(), (324, 46).into()),
            }],
        };
        for scale in [100, 125, 200] {
            let px = |n| crate::window_menu_paint::scaled(n, scale);
            let (layers, text) = draw(&menu, &mut fonts, scale, px(620));
            let title = alo_drawing::area::Point::from((px(54), px(16)));
            assert!(text.iter().any(|ink| ink.area.loc == title));
            if scale == 200 {
                // Both curves must follow the display scale. The inner edge
                // is inset by two physical pixels on each side.
                let outer = Rectangle::new((28, 1116).into(), (648, 92).into());
                let inner = Rectangle::new((30, 1118).into(), (644, 88).into());
                let outline = super::a_rounded_fill(outer, 30.0, [212, 218, 222]);
                let fill = super::a_rounded_fill(inner, 28.0, [255; 3]);
                assert!(layers.contains(&outline.ok_or("missing reference outline")?));
                assert!(layers.contains(&fill.ok_or("missing reference fill")?));
            }
            let bubble = layers.last().ok_or("missing question")?.area;
            let mut turns = text.iter().rev();
            let question = turns.next().ok_or("missing question text")?.area;
            let answer = turns.next().ok_or("missing answer")?.area;
            assert_eq!(bubble.loc.y, px(64));
            assert_eq!(question.loc.y, bubble.loc.y + px(10));
            assert_eq!(bubble.size.h, question.size.h + 2 * px(10));
            assert_eq!(answer.loc.y, bubble.loc.y + bubble.size.h + px(20));
            assert_eq!(answer.loc.x, px(20));
            assert!(answer.loc.y + answer.size.h < px(524));
        }
        Ok(())
    }
}
