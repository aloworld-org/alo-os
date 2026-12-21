//! What the window panel draws.
#![expect(
    clippy::expect_used,
    reason = "in a test, a panic on an unexpected None is the failure being reported"
)]

use super::*;
use crate::window_edge::{Decorations, edge_of};
use crate::window_menu::{HowTheWindowIs, the_menu_of};
use smithay::utils::{Point, Size};

/// The Notes window's open panel.
fn a_panel() -> WindowMenu {
    let window = Rectangle::new(Point::from((112, 314)), Size::from((1056, 466)));
    let roomy = Size::from((4000, 3000));
    let edge = edge_of(window, Decorations::TheShellDraws, true, roomy);
    the_menu_of(&edge, HowTheWindowIs::default(), roomy).expect("a panel")
}

/// The fonts every drawing shapes with.
fn fonts() -> FontSystem {
    let mut fonts = FontSystem::new();
    fonts
        .db_mut()
        .load_font_data(alo_drawing::fonts::MANROPE.to_vec());
    fonts
}

/// **The body is drawn first and reaches round the whole panel**, so every
/// choice is drawn on it and its shadow falls outside it.
#[test]
fn the_body_is_drawn_first_and_holds_the_whole_panel() {
    let menu = a_panel();
    let (rasters, _) = the_panel_drawn(
        &menu,
        PointingAtTheMenu::default(),
        None,
        &mut fonts(),
        100,
        (4000, 3000),
    );
    let body = rasters.first().expect("a body").area;
    let panel = in_pixels(menu.panel, 100);
    assert!(
        body.contains_rect(crate::painted::drawn_at(panel)),
        "{body:?} does not hold {panel:?}"
    );
    assert!(
        body.size.h > panel.size.h,
        "the shadow reaches below the panel"
    );
}

/// The panel keeps action names off the screen.
#[test]
fn layout_actions_are_icon_only() {
    let menu = a_panel();
    let (_, words) = the_panel_drawn(
        &menu,
        PointingAtTheMenu::default(),
        None,
        &mut fonts(),
        100,
        (4000, 3000),
    );
    assert!(words.is_empty());
}

/// **The choice in hand is the keyboard's before the pointer's**, so a person
/// moving the pointer while using the keys does not lose their place.
#[test]
fn the_keyboard_s_choice_is_the_one_in_hand() {
    let both = PointingAtTheMenu {
        hovered: Some(WhatARowDoes::FullScreen),
        focused: Some(WhatARowDoes::Maximise),
        preview: None,
    };
    assert_eq!(both.in_hand(), Some(WhatARowDoes::Maximise));
    let pointer_only = PointingAtTheMenu {
        hovered: Some(WhatARowDoes::FullScreen),
        focused: None,
        preview: None,
    };
    assert_eq!(pointer_only.in_hand(), Some(WhatARowDoes::FullScreen));
}

/// **The keyboard's choice gets its navy ring, as well as its colour** — one
/// more raster than the same panel with nothing focused.
#[test]
fn the_keyboard_s_choice_is_ringed_and_not_told_by_colour_alone() {
    let menu = a_panel();
    let (plain, _) = the_panel_drawn(
        &menu,
        PointingAtTheMenu::default(),
        None,
        &mut fonts(),
        100,
        (4000, 3000),
    );
    let focused = PointingAtTheMenu {
        hovered: None,
        focused: Some(WhatARowDoes::FullScreen),
        preview: None,
    };
    let (ringed, _) = the_panel_drawn(&menu, focused, None, &mut fonts(), 100, (4000, 3000));
    assert_eq!(ringed.len(), plain.len() + 1);
}

/// **The expand mark reads**, so Full screen is never drawn without it.
#[test]
fn the_full_screen_mark_reads() {
    assert!(the_full_screen_mark().is_some());
}

/// **A placement preview is an outline, drawn under the panel**
/// — `11:84` — and nothing of it is drawn when no Left or Right is in hand.
#[test]
fn a_preview_is_drawn_without_a_caption() {
    let menu = a_panel();
    let outline = Rectangle::new(Point::from((0, 84)), Size::from((640, 700)));
    let (rasters, words) = the_panel_drawn(
        &menu,
        PointingAtTheMenu {
            hovered: Some(WhatARowDoes::Left),
            focused: None,
            preview: Some(ThePreview {
                outline,
                says: alo_access::words::LEFT_HALF_PREVIEW,
            }),
        },
        None,
        &mut fonts(),
        100,
        (4000, 3000),
    );
    assert_eq!(
        rasters.first().expect("the outline").area,
        crate::painted::drawn_at(in_pixels(outline, 100)),
        "the outline is drawn first, so the panel stays readable over it"
    );
    assert!(words.is_empty());
    let (plain, _) = the_panel_drawn(
        &menu,
        PointingAtTheMenu::default(),
        None,
        &mut fonts(),
        100,
        (4000, 3000),
    );
    assert_eq!(plain.len() + 1, rasters.len(), "only the preview outline");
}

/// Full canvas controls retain accessible names even without painted captions.
#[test]
fn the_grid_is_icon_only_and_keeps_refusals_readable() {
    let edge = edge_of(
        Rectangle::new((112, 314).into(), (1056, 466).into()),
        Decorations::TheShellDraws,
        true,
        (1152, 864).into(),
    );
    let menu = the_menu_of(
        &edge,
        HowTheWindowIs {
            on_canvas: true,
            ..Default::default()
        },
        (1152, 864).into(),
    )
    .expect("grid");
    assert_eq!(menu.rows.len(), 12);
    for row in &menu.rows {
        assert!(!row.does.its_own_word().says().is_empty());
        assert_eq!(row.row.size, (72, 50).into());
    }
    let mut fonts = fonts();
    for says in [
        alo_access::words::LEFT_HALF_PREVIEW,
        alo_access::words::NO_ROOM_IN_HALF,
    ] {
        let pointing = PointingAtTheMenu {
            focused: Some(WhatARowDoes::Left),
            preview: Some(ThePreview {
                outline: Rectangle::new((0, 0).into(), (576, 864).into()),
                says,
            }),
            ..Default::default()
        };
        let (_, words) = the_panel_drawn(&menu, pointing, None, &mut fonts, 100, (1152, 864));
        assert_eq!(
            words.is_empty(),
            says == alo_access::words::LEFT_HALF_PREVIEW
        );
    }
}

#[test]
fn the_two_halves_are_mirrored_inside_the_outline() {
    let (left, y, w, h) = the_placement(WhatARowDoes::Left);
    let right = the_placement(WhatARowDoes::Right);
    assert_eq!(right, (THE_OUTLINE.0 - left - w, y, w, h));
    assert_eq!(THE_OUTLINE.1 - y - h, y);
}
