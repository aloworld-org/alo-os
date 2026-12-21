//! The window panel, held against `11:51`.
#![expect(
    clippy::expect_used,
    reason = "in a test, a panic on an unexpected None is the failure being reported"
)]

use super::*;
use crate::window_edge::{Decorations, edge_of};

/// A display large enough that nothing is clamped.
fn roomy() -> Size<i32, Logical> {
    Size::from((4000, 3000))
}

/// The Notes window of `11:24`, placed where the canvas puts it: at (112, 314)
/// in the frame, so its band is at y 260 and Window actions at x 1058.
fn notes() -> WindowEdge {
    let window = Rectangle::new(Point::from((112, 314)), Size::from((1056, 466)));
    edge_of(window, Decorations::TheShellDraws, true, roomy())
}

/// The panel ends directly beneath the last control, eight below the band.
#[test]
fn the_panel_opens_where_the_design_draws_it() {
    let menu = the_menu_of(&notes(), HowTheWindowIs::default(), roomy()).expect("a panel");
    assert_eq!(menu.panel.loc, Point::from((898, 322)));
    assert_eq!(menu.panel.size.w, 252);
    assert_eq!(menu.heading, Point::from((898 + 12, 322 + 20)));
    assert_eq!(
        menu.divider,
        Rectangle::new(Point::from((910, 418)), Size::from((228, 1)))
    );
}

/// **Only what works is there**: Left, Maximise, Right and Full screen, in
/// keyboard order — and no Minimise or Close, which are on the band.
#[test]
fn only_what_works_is_in_the_panel_and_nothing_is_on_it_twice() {
    let menu = the_menu_of(&notes(), HowTheWindowIs::default(), roomy()).expect("a panel");
    let does: Vec<WhatARowDoes> = menu.rows.iter().map(|it| it.does).collect();
    assert_eq!(
        does,
        vec![
            WhatARowDoes::Left,
            WhatARowDoes::Maximise,
            WhatARowDoes::Right,
            WhatARowDoes::FullScreen
        ]
    );
}

/// **The three pictures are 72 square from (12, 12), 6 apart** — Left,
/// Maximise, Right — and Full screen a 228 × 44 row at (12, 104).
#[test]
fn the_choices_are_where_the_design_measures_them() {
    let menu = the_menu_of(&notes(), HowTheWindowIs::default(), roomy()).expect("a panel");
    let rows: Vec<Rectangle<i32, Logical>> = menu.rows.iter().map(|it| it.row).collect();
    assert_eq!(
        rows,
        vec![
            Rectangle::new(Point::from((910, 334)), Size::from((72, 72))),
            Rectangle::new(Point::from((988, 334)), Size::from((72, 72))),
            Rectangle::new(Point::from((1066, 334)), Size::from((72, 72))),
            Rectangle::new(Point::from((910, 426)), Size::from((228, 44))),
        ]
    );
    assert_eq!(menu.panel.size.h, 104 + 44 + 12);
}

/// **The words follow the window**: Restore while maximised, Exit full screen
/// while full screen.
#[test]
fn the_choices_read_restore_and_exit_while_the_window_is_so() {
    let how = HowTheWindowIs {
        maximised: true,
        full_screen: true,
        ..HowTheWindowIs::default()
    };
    let menu = the_menu_of(&notes(), how, roomy()).expect("a panel");
    let does: Vec<WhatARowDoes> = menu.rows.iter().map(|it| it.does).collect();
    assert_eq!(
        does,
        vec![
            WhatARowDoes::Left,
            WhatARowDoes::Restore,
            WhatARowDoes::Right,
            WhatARowDoes::ExitFullScreen
        ]
    );
    assert_eq!(WhatARowDoes::Restore.its_own_word().says(), "Restore");
    assert_eq!(
        WhatARowDoes::ExitFullScreen.its_own_word().says(),
        "Exit full screen"
    );
}

/// **No Window actions, no panel** — Settings' or the record's band, which
/// carries Minimise and Close until their pages lay out at any size, opens
/// nothing.
#[test]
fn a_band_without_window_actions_opens_no_panel() {
    let window = Rectangle::new(Point::from((112, 314)), Size::from((1056, 466)));
    let settings = edge_of(window, Decorations::AlosOwnWindow, true, roomy());
    assert!(the_menu_of(&settings, HowTheWindowIs::default(), roomy()).is_none());
    let concealed = edge_of(window, Decorations::TheShellDraws, false, roomy());
    assert!(
        the_menu_of(&concealed, HowTheWindowIs::default(), roomy()).is_none(),
        "a concealed band has no Window actions to anchor to"
    );
}

/// **Kept on the display, never cut**: a window at the right edge and the
/// bottom of a small display still gets its whole panel inside it.
#[test]
fn the_panel_is_moved_onto_the_display_rather_than_cut() {
    let small = Size::from((360, 360));
    let window = Rectangle::new(Point::from((0, 300)), Size::from((360, 60)));
    let edge = edge_of(window, Decorations::TheShellDraws, true, small);
    let menu = the_menu_of(&edge, HowTheWindowIs::default(), small).expect("a panel");
    let display = Rectangle::new(Point::from((0, 0)), small);
    assert!(display.contains_rect(menu.panel), "{:?}", menu.panel);
}

/// **A point is under the choice drawn there, and nowhere else.**
#[test]
fn a_point_finds_the_choice_drawn_under_it() {
    let menu = the_menu_of(&notes(), HowTheWindowIs::default(), roomy()).expect("a panel");
    assert_eq!(
        menu.what_is_under(Point::from((920, 380)))
            .map(|it| it.does),
        Some(WhatARowDoes::Left)
    );
    assert_eq!(
        menu.what_is_under(Point::from((1000, 380)))
            .map(|it| it.does),
        Some(WhatARowDoes::Maximise)
    );
    assert_eq!(
        menu.what_is_under(Point::from((1080, 380)))
            .map(|it| it.does),
        Some(WhatARowDoes::Right)
    );
    assert_eq!(
        menu.what_is_under(Point::from((984, 380))),
        None,
        "the gap between two pictures is neither"
    );
    assert_eq!(
        menu.what_is_under(Point::from((930, 440)))
            .map(|it| it.does),
        Some(WhatARowDoes::FullScreen)
    );
    assert_eq!(menu.what_is_under(Point::from((905, 330))), None);
}

/// **Help with this window is there only while alo may be asked**: never
/// while AI is set to *Not at all* or nothing is chosen to answer — and when
/// it is, it follows Full screen by `11:75`'s and `11:76`'s distances.
#[test]
fn help_with_this_window_is_there_only_while_alo_may_be_asked() {
    let without = the_menu_of(&notes(), HowTheWindowIs::default(), roomy()).expect("a panel");
    assert!(
        without
            .rows
            .iter()
            .all(|it| it.does != WhatARowDoes::HelpWithThisWindow),
        "alo was offered while it may not be asked"
    );
    assert_eq!(without.before_alo, None);
    assert_eq!(without.panel.size.h, 104 + 44 + 12);

    let how = HowTheWindowIs {
        alo_may_help: true,
        ..HowTheWindowIs::default()
    };
    let with = the_menu_of(&notes(), how, roomy()).expect("a panel");
    let help = with.rows.last().expect("a choice");
    assert_eq!(help.does, WhatARowDoes::HelpWithThisWindow);
    assert_eq!(
        with.before_alo,
        Some(Rectangle::new(
            Point::from((910, 322 + 156)),
            Size::from((228, 1))
        ))
    );
    assert_eq!(
        help.row,
        Rectangle::new(Point::from((910, 322 + 172)), Size::from((228, 46)))
    );
    assert_eq!(with.panel.size.h, 172 + 46 + 12);
    assert!(
        with.panel.size.h <= 360,
        "the panel no longer fits the smallest display"
    );
    assert_eq!(
        with.what_is_under(Point::from((930, 322 + 190)))
            .map(|it| it.does),
        Some(WhatARowDoes::HelpWithThisWindow)
    );
}

/// **A panel without Full screen draws no row for it**, and with no row under
/// the pictures it ends under them — the panel alo's own windows open until
/// Full screen reaches them (`crate::alos_windows_panel`). Every application's
/// panel keeps the frame's figures, which the tests above hold.
#[test]
fn a_panel_without_full_screen_ends_under_its_pictures() {
    let how = HowTheWindowIs {
        full_screen_is_not_offered: true,
        ..HowTheWindowIs::default()
    };
    let menu = the_menu_of(&notes(), how, roomy()).expect("a panel");
    let rows: Vec<WhatARowDoes> = menu.rows.iter().map(|it| it.does).collect();
    assert_eq!(
        rows,
        vec![
            WhatARowDoes::Left,
            WhatARowDoes::Maximise,
            WhatARowDoes::Right
        ]
    );
    assert_eq!(menu.panel.size.h, 12 + 72 + 12);
    assert_eq!(
        menu.divider.size,
        Size::from((0, 0)),
        "a divider over nothing"
    );
    assert_eq!(menu.before_alo, None);
}

#[test]
fn the_panel_tracks_the_last_visible_control_even_with_client_buttons() {
    use crate::window_edge::ItsOwnButtons;
    for decorations in [
        Decorations::TheShellDraws,
        Decorations::ATaskWindow,
        Decorations::AlosOwnWindowThatIsPlaced,
        Decorations::TheApplicationDraws(ItsOwnButtons::NOT_KNOWN),
        Decorations::TheApplicationDraws(ItsOwnButtons {
            minimise: false,
            close: true,
        }),
    ] {
        let window = Rectangle::new(Point::from((112, 314)), Size::from((1056, 466)));
        let edge = edge_of(window, decorations, true, roomy());
        let last = edge.controls.last().expect("last").target;
        let menu = the_menu_of(&edge, HowTheWindowIs::default(), roomy()).expect("menu");
        assert_eq!(
            menu.panel.loc.x + menu.panel.size.w,
            last.loc.x + last.size.w
        );
    }
}

#[test]
fn canvas_choices_have_distinct_targets_and_collapse_on_short_displays() {
    let how = HowTheWindowIs {
        on_canvas: true,
        ..Default::default()
    };
    let menu = the_menu_of(&notes(), how, roomy()).expect("panel");
    let extra = |row: &&MenuRow| matches!(row.does, WhatARowDoes::Tile(_) | WhatARowDoes::FitAll);
    assert_eq!(menu.rows.iter().filter(extra).count(), 8);
    for row in &menu.rows {
        assert!(menu.panel.contains_rect(row.row));
        assert_eq!(
            menu.what_is_under(row.row.loc).expect("target").does,
            row.does
        );
    }
    let output = (360, 240).into();
    let client = Rectangle::new((10, 100).into(), (300, 90).into());
    let edge = edge_of(client, Decorations::TheShellDraws, true, output);
    let short = the_menu_of(&edge, how, output).expect("compact");
    assert_eq!(short.rows.iter().filter(extra).count(), 0);
    assert!(client.contains_rect(short.panel));
    assert!(the_menu_of(&notes(), how, output).is_none());
}

#[test]
fn canvas_panel_stays_inside_the_client_and_keeps_ask_reachable() {
    use crate::window_edge::ItsOwnButtons;
    let output = Size::from((1152, 864));
    let how = HowTheWindowIs {
        on_canvas: true,
        alo_may_help: true,
        ..Default::default()
    };
    for style in [
        Decorations::TheShellDraws,
        Decorations::TheApplicationDraws(ItsOwnButtons::NOT_KNOWN),
    ] {
        for (x, y, w, h, width) in [
            (400, 216, 351, 351, 192),
            (800, 600, 352, 240, 192),
            (50, 600, 1000, 220, 192),
            (72, 152, 600, 400, 252),
            (930, 650, 320, 350, 192),
            (10, 120, 190, 150, 174),
        ] {
            let client = Rectangle::new((x, y).into(), (w, h).into());
            let edge = edge_of(client, style, true, output);
            let menu = the_menu_of(&edge, how, output).expect("panel");
            assert!(client.contains_rect(menu.panel));
            assert!(Rectangle::new((0, 0).into(), output).contains_rect(menu.panel));
            assert_eq!(menu.panel.size.w, width);
            assert_eq!(menu.panel.loc.y, y + BELOW_THE_BAND);
            assert_eq!(
                menu.panel.loc.x + width,
                (x + w).min(output.w) - BELOW_THE_BAND
            );
            if h == 351 || h == 400 {
                assert_eq!(menu.rows.len(), 13);
                assert!(menu.panel.size.w * menu.panel.size.h * 2 < w * h);
            }
            for row in &menu.rows {
                assert!(menu.panel.contains_rect(row.row));
                assert_eq!(menu.what_is_under(row.row.loc), Some(*row));
            }
            assert_eq!(
                menu.rows.last().map(|r| r.does),
                Some(WhatARowDoes::HelpWithThisWindow)
            );
        }
    }
}

#[test]
fn the_header_composer_fits_the_visible_app_and_never_steals_a_control() {
    for width in [340, 480, 1056] {
        let edge = edge_of(
            Rectangle::new((12, 100).into(), (width, 330).into()),
            Decorations::TheShellDraws,
            true,
            roomy(),
        );
        let mark = crate::alos_band_in_a_window::mascot(&edge).expect("header");
        assert!(edge.strip.contains_rect(mark));
        assert!(edge.drag.contains_rect(mark));
        let output = Size::from((width, 410));
        let menu = WindowMenu::composer(&edge, output).expect("composer");
        assert!(edge.client.contains_rect(menu.panel));
        assert!(Rectangle::from_size(output).contains_rect(menu.panel));
        assert_eq!(menu.rows.len(), 1);
        assert_eq!(
            menu.what_is_under(menu.panel.loc).expect("field").does,
            WhatARowDoes::HelpWithThisWindow
        );
        assert!(WindowMenu::composer(&edge, (width, 118).into()).is_none());
    }
}

#[test]
fn the_mascot_uses_only_the_visible_attached_strip_on_client_headers() {
    let client = Rectangle::new((20, 90).into(), (480, 380).into());
    let decorations =
        Decorations::TheApplicationDraws(crate::window_edge::ItsOwnButtons::NOT_KNOWN);
    let shown = edge_of(client, decorations, true, roomy());
    let mark = crate::alos_band_in_a_window::mascot(&shown).expect("attached mascot");
    assert!(shown.drag.contains_rect(mark));
    assert!(client.intersection(mark).is_none());
    let hidden = edge_of(client, decorations, false, roomy());
    assert!(crate::alos_band_in_a_window::mascot(&hidden).is_none());
}
