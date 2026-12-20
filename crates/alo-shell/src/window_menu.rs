//! The window panel: where it opens and what it holds.
//!
//! **Window actions opens it** — the middle of a window's three controls — and
//! so do `Alt+F3` and a right-click on the band. The owner's specification of
//! 2026-11-09 (`docs/design/the-window-controls.md`) draws it at `11:24`:
//! heading *Window*, three placement pictures, *Full screen*, *Move to…*, *Help
//! with this window* and *Capture & export*.
//!
//! # Only what works is here
//!
//! **A choice that does not work yet is not drawn** — not greyed, not *coming
//! soon* — which is the specification's rule and law 3's. So this panel holds
//! what this machine can do today: **Left**, **Maximise** (or **Restore**) and
//! **Right**, **Full screen** (or **Exit full screen**), and **Help with this
//! window** — drawn only while alo may be asked, and never while the person
//! has set AI to *Not at all* (`crate::alo_in_a_window`). Move to… and Capture
//! & export each join it in the change that makes them work, and the layout
//! below leaves their places measured rather than invented.
//!
//! It replaced a window menu with five rows — Minimise, Maximise, Move, Resize,
//! Close — and a title block. Minimise and Close are on the band and are not
//! repeated here (*no duplicates*); Move and Resize did nothing when pressed
//! (`carry_out_the_row` matched them to an empty arm) and are gone rather than
//! carried over.
//!
//! # Measured, from `11:51`
//!
//! | | |
//! |---|---|
//! | panel | 348 wide, corner 16 |
//! | where | 8 below the band, aligned to the last visible control |
//! | heading | at (22, 20) |
//! | placement pictures | 94 × 94, 10 apart, from (22, 50) |
//! | divider | 304 × 1 at y 160 |
//! | Full screen | a 304 × 40 row at y 172 |
//! | the divider before alo | 11 below the row above it — `11:75` at 267, under *Move to…* ending at 256 |
//! | Help with this window | a 304 × 52 row, 17 below that divider — `11:76` at 284 |
//! | below the last thing drawn | 20 — `397 − 377`, under `11:80`'s `›` |
//!
//! **Without *Move to…* the divider and Help keep their distances, not their
//! places**: they follow Full screen as `11:75` and `11:76` follow *Move to…*,
//! so nothing floats where a row that is not built would be.

use alo_strings::Word;
use smithay::utils::{Logical, Point, Rectangle, Size};

use crate::window_edge::{OnTheEdge, WindowEdge};

/// How wide the panel is. `11:51`.
pub const THE_PANEL_IS_WIDE: i32 = 348;

/// How far below the band the panel opens: `11:51` at `y = 132` in the canvas
/// under a window at `y = 70` with a 54-tall band — `132 − 70 − 54`.
pub const BELOW_THE_BAND: i32 = 8;

/// The panel's inset on every side its contents are measured from: the
/// heading, the pictures, the divider and the rows all start at `x = 22`.
pub const THE_INSET: i32 = 22;

/// Where the heading *Window* sits down the panel. `11:52`.
pub const THE_HEADING_SITS_AT: i32 = 20;

/// Where the row of placement pictures starts down the panel. `11:54`.
pub const THE_PICTURES_START_AT: i32 = 50;

/// How big one placement picture is. `11:55`.
pub const A_PICTURE_IS: i32 = 94;

/// The gap between placement pictures: `11:55` at 22, `11:59` at 126.
pub const BETWEEN_PICTURES: i32 = 10;

/// Where the divider under the pictures is. `11:67`.
pub const THE_DIVIDER_IS_AT: i32 = 160;

/// How wide the divider and every row are: `11:67` and `11:68`.
pub const A_ROW_IS_WIDE: i32 = 304;

/// Where the first row under the divider starts. `11:68`.
pub const THE_ROWS_START_AT: i32 = 172;

/// How tall a row is. `11:68`.
pub const A_ROW_IS_TALL: i32 = 40;

/// What is left below the last thing drawn: `11:80` ends at 377 in a 397-tall
/// panel.
pub const BELOW_THE_LAST: i32 = 20;

/// How far below the row above it the divider before alo is: `11:75` at 267
/// under *Move to…*, which ends at `216 + 40`.
pub const BEFORE_THE_DIVIDER_TO_ALO: i32 = 11;

/// How far below that divider *Help with this window* starts: `11:76` at 284.
pub const AFTER_THE_DIVIDER_TO_ALO: i32 = 17;

/// How tall *Help with this window* is. `11:76`.
pub const THE_ALO_ROW_IS_TALL: i32 = 52;

/// The choice the keyboard lands on when a key opens the panel: the first, as
/// the pictures and rows are laid out in [`the_menu_of`].
pub const THE_FIRST_CHOICE: WhatARowDoes = WhatARowDoes::Left;

/// A finer placement within the display work area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    /// Left third of the work area.
    LeftThird,
    /// Middle third of the work area.
    MiddleThird,
    /// Right third of the work area.
    RightThird,
    /// Top left of the work area.
    TopLeft,
    /// Top right of the work area.
    TopRight,
    /// Bottom left of the work area.
    BottomLeft,
    /// Bottom right of the work area.
    BottomRight,
}

impl Tile {
    /// Column, row and grid dimensions. Odd pixels stay with the trailing tile.
    pub(crate) const fn grid(self) -> (i32, i32, i32, i32) {
        match self {
            Self::LeftThird => (0, 0, 3, 1),
            Self::MiddleThird => (1, 0, 3, 1),
            Self::RightThird => (2, 0, 3, 1),
            Self::TopLeft => (0, 0, 2, 2),
            Self::TopRight => (1, 0, 2, 2),
            Self::BottomLeft => (0, 1, 2, 2),
            Self::BottomRight => (1, 1, 2, 2),
        }
    }
    /// Visible and spoken name before and during preview.
    pub(crate) const fn label(self, preview: bool) -> Word {
        match self {
            Self::LeftThird => {
                if preview {
                    alo_access::words::TILE_LEFT_THIRD_PREVIEW
                } else {
                    alo_access::words::TILE_LEFT_THIRD
                }
            }
            Self::MiddleThird => {
                if preview {
                    alo_access::words::TILE_MIDDLE_THIRD_PREVIEW
                } else {
                    alo_access::words::TILE_MIDDLE_THIRD
                }
            }
            Self::RightThird => {
                if preview {
                    alo_access::words::TILE_RIGHT_THIRD_PREVIEW
                } else {
                    alo_access::words::TILE_RIGHT_THIRD
                }
            }
            Self::TopLeft => {
                if preview {
                    alo_access::words::TILE_TOP_LEFT_PREVIEW
                } else {
                    alo_access::words::TILE_TOP_LEFT
                }
            }
            Self::TopRight => {
                if preview {
                    alo_access::words::TILE_TOP_RIGHT_PREVIEW
                } else {
                    alo_access::words::TILE_TOP_RIGHT
                }
            }
            Self::BottomLeft => {
                if preview {
                    alo_access::words::TILE_BOTTOM_LEFT_PREVIEW
                } else {
                    alo_access::words::TILE_BOTTOM_LEFT
                }
            }
            Self::BottomRight => {
                if preview {
                    alo_access::words::TILE_BOTTOM_RIGHT_PREVIEW
                } else {
                    alo_access::words::TILE_BOTTOM_RIGHT
                }
            }
        }
    }
}

/// One thing the panel can do to the window.
///
/// In the order a keyboard walks them and a reader meets them — the pictures
/// left to right, then the rows top to bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhatARowDoes {
    /// Put the window on the left half of its display's work area, moving no
    /// other (`crate::a_window_on_one_side`).
    Left,
    /// Make the window fill the work area, keeping its band and the shell's
    /// areas. The same picture as [`Self::Restore`]; only one is present.
    Maximise,
    /// Put it back to the size and place it had. While it is maximised, or
    /// on a half.
    Restore,
    /// Put the window on the right half, moving no other.
    Right,
    /// Put this window in a column or corner.
    Tile(Tile),
    /// Bring the current workspace into view without moving windows.
    FitAll,
    /// Make it cover the whole display, hiding its band and the shell's areas.
    FullScreen,
    /// Put it back the way it was before full screen. While it is full screen.
    ExitFullScreen,
    /// **Open an alo request with this window as its context**, asking
    /// nothing until the person sends it (`crate::alo_in_a_window`). Only
    /// while alo may be asked.
    HelpWithThisWindow,
}

impl WhatARowDoes {
    /// What a person reads on it, and what a reader speaks.
    #[must_use]
    pub const fn its_own_word(self) -> Word {
        match self {
            Self::Tile(tile) => tile.label(false),
            Self::FitAll => alo_access::words::TILE_FIT_ALL,
            Self::Left => alo_access::words::LEFT,
            Self::Right => alo_access::words::RIGHT,
            Self::Maximise => alo_access::words::MAXIMISE,
            Self::Restore => alo_access::words::RESTORE,
            Self::FullScreen => alo_access::words::FULL_SCREEN,
            Self::ExitFullScreen => alo_access::words::EXIT_FULL_SCREEN,
            Self::HelpWithThisWindow => alo_access::words::ASK_ABOUT_THIS_WINDOW,
        }
    }

    /// Whether this is drawn as a placement picture rather than a row.
    #[must_use]
    pub const fn is_a_picture(self) -> bool {
        matches!(
            self,
            Self::Left | Self::Maximise | Self::Restore | Self::Right
        )
    }

    /// The half this choice puts a window on, for Left and Right.
    #[must_use]
    pub(crate) const fn the_side(self) -> Option<crate::a_window_on_one_side::OneSide> {
        match self {
            Self::Tile(tile) => Some(crate::a_window_on_one_side::OneSide::Tile(tile)),
            Self::Left => Some(crate::a_window_on_one_side::OneSide::Left),
            Self::Right => Some(crate::a_window_on_one_side::OneSide::Right),
            _ => None,
        }
    }
}

/// How the window is now, which decides which word each choice reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HowTheWindowIs {
    /// This window is on the navigable canvas.
    pub on_canvas: bool,
    /// Maximised or on a half now: the middle picture reads *Restore*.
    pub maximised: bool,
    /// Full screen now: the row reads *Exit full screen*.
    pub full_screen: bool,
    /// **Whether alo may be asked now**, so *Help with this window* is in the
    /// panel: something is chosen to answer, and AI is not set to *Not at
    /// all*. Not about the window, but carried with it because it decides what
    /// the panel holds; `false`, the default, is the panel without it.
    pub alo_may_help: bool,
    /// **Full screen does not work on this window yet**, so its row is not
    /// drawn — the specification's *a choice that does not work yet is not
    /// drawn*. alo's own windows, until they can fill the display; `false`,
    /// the default, is every application's window.
    pub full_screen_is_not_offered: bool,
}

/// One choice in the panel, and where it answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuRow {
    /// What choosing it does.
    pub does: WhatARowDoes,
    /// Where it is drawn and answers a press.
    pub row: Rectangle<i32, Logical>,
}

/// The panel of one window, laid out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowMenu {
    /// The whole panel. A press anywhere inside it is the panel's.
    pub panel: Rectangle<i32, Logical>,
    /// Where the heading *Window* starts.
    pub heading: Point<i32, Logical>,
    /// The divider under the pictures.
    pub divider: Rectangle<i32, Logical>,
    /// The divider before *Help with this window*, while it is there.
    pub before_alo: Option<Rectangle<i32, Logical>>,
    /// The choices, in keyboard order.
    pub rows: Vec<MenuRow>,
}

impl WindowMenu {
    /// Every choice, in the order the keyboard walks them.
    #[must_use]
    pub fn what_can_be_used(&self) -> Vec<MenuRow> {
        self.rows.clone()
    }

    /// The choice under this point, if any.
    #[must_use]
    pub fn what_is_under(&self, at: Point<i32, Logical>) -> Option<MenuRow> {
        self.rows.iter().copied().find(|it| it.row.contains(at))
    }
}

/// Where the rows under the pictures go, down the panel, for these choices:
/// Full screen's, the divider before alo's and *Help with this window*'s, each
/// [`None`] where it is not drawn — and how tall the panel is, to the last
/// thing drawn and [`BELOW_THE_LAST`] under it.
///
/// With every row this is the frame's own `11:24`: Full screen at 172, the
/// divider at 223, Help at 240 and the panel 312 tall. A row that is not drawn
/// takes its room with it, so what follows moves up; with no row at all the
/// panel ends under its pictures.
const fn where_the_rows_go(how: HowTheWindowIs) -> (Option<i32>, Option<(i32, i32)>, i32) {
    let mut down = THE_ROWS_START_AT;
    let full_screen = if how.full_screen_is_not_offered {
        None
    } else {
        let at = down;
        down += A_ROW_IS_TALL;
        Some(at)
    };
    let alo = if how.alo_may_help {
        let divider = down + BEFORE_THE_DIVIDER_TO_ALO;
        let row = divider + AFTER_THE_DIVIDER_TO_ALO;
        down = row + THE_ALO_ROW_IS_TALL;
        Some((divider, row))
    } else {
        None
    };
    let tall = if full_screen.is_none() && alo.is_none() {
        THE_PICTURES_START_AT + A_PICTURE_IS + BELOW_THE_LAST
    } else {
        down + BELOW_THE_LAST
    };
    (full_screen, alo, tall)
}

/// The panel of a band whose Window actions is shown, or [`None`] on a band
/// that has no Window actions to open it from.
///
/// **Kept on the display**: aligned to the trailing control and `BELOW_THE_BAND` under the band, then moved — never cut — to
/// stay inside `output`. At 348 × 312 with *Help with this window* it fits the
/// smallest display this product lays out for (360 × 360,
/// `crate::sign_in_layout`), so nothing in it needs to scroll; the rows that
/// would not fit join with the change that draws them.
#[must_use]
pub fn the_menu_of(
    edge: &WindowEdge,
    how: HowTheWindowIs,
    output: Size<i32, Logical>,
) -> Option<WindowMenu> {
    let anchor = edge.the_control(OnTheEdge::WindowActions)?;
    let (full_screen_at, alo_at, tall) = where_the_rows_go(how);
    // Close may be provided by the application. In that case the layout
    // button itself is the last control on the shell band.
    let last = edge.the_control(OnTheEdge::Close).unwrap_or(anchor).target;
    // Keep every existing action reachable on small displays.
    let extra = if how.on_canvas && !how.full_screen && tall + 184 <= output.h {
        184
    } else {
        0
    };
    let tall = tall + extra;
    let at_x = (last.loc.x + last.size.w - THE_PANEL_IS_WIDE)
        .clamp(0, (output.w - THE_PANEL_IS_WIDE).max(0));
    let at_y = (edge.region.loc.y + edge.region.size.h + BELOW_THE_BAND)
        .clamp(0, (output.h - tall).max(0));
    let panel = Rectangle::new(
        Point::from((at_x, at_y)),
        Size::from((THE_PANEL_IS_WIDE, tall)),
    );
    let maximise = if how.maximised {
        WhatARowDoes::Restore
    } else {
        WhatARowDoes::Maximise
    };
    let full_screen = if how.full_screen {
        WhatARowDoes::ExitFullScreen
    } else {
        WhatARowDoes::FullScreen
    };
    let a_picture = |nth: i32, does: WhatARowDoes| MenuRow {
        does,
        row: Rectangle::new(
            Point::from((
                at_x + THE_INSET + nth * (A_PICTURE_IS + BETWEEN_PICTURES),
                at_y + THE_PICTURES_START_AT,
            )),
            Size::from((A_PICTURE_IS, A_PICTURE_IS)),
        ),
    };
    let mut rows = vec![
        a_picture(0, THE_FIRST_CHOICE),
        a_picture(1, maximise),
        a_picture(2, WhatARowDoes::Right),
    ];
    if extra > 0 {
        use WhatARowDoes::{FitAll, Tile as Place};
        let pairs = [
            [Place(Tile::LeftThird), Place(Tile::MiddleThird)],
            [Place(Tile::RightThird), FitAll],
            [Place(Tile::TopLeft), Place(Tile::TopRight)],
            [Place(Tile::BottomLeft), Place(Tile::BottomRight)],
        ];
        for (pair, y) in pairs.into_iter().zip(0..4) {
            for (does, x) in pair.into_iter().zip(0..2) {
                rows.push(MenuRow {
                    does,
                    row: Rectangle::new(
                        (
                            at_x + THE_INSET + x * 156,
                            at_y + THE_DIVIDER_IS_AT + y * 46,
                        )
                            .into(),
                        (148, 42).into(),
                    ),
                });
            }
        }
    }
    if let Some(down) = full_screen_at {
        rows.push(MenuRow {
            does: full_screen,
            row: Rectangle::new(
                Point::from((at_x + THE_INSET, at_y + down + extra)),
                Size::from((A_ROW_IS_WIDE, A_ROW_IS_TALL)),
            ),
        });
    }
    let before_alo = alo_at.map(|(divider, down)| {
        rows.push(MenuRow {
            does: WhatARowDoes::HelpWithThisWindow,
            row: Rectangle::new(
                Point::from((at_x + THE_INSET, at_y + down + extra)),
                Size::from((A_ROW_IS_WIDE, THE_ALO_ROW_IS_TALL)),
            ),
        });
        Rectangle::new(
            Point::from((at_x + THE_INSET, at_y + divider + extra)),
            Size::from((A_ROW_IS_WIDE, 1)),
        )
    });
    // **The divider under the pictures only where a row is under it**: with
    // none it would be a line with nothing after it.
    let divider_is = if full_screen_at.is_some() || alo_at.is_some() {
        Size::from((A_ROW_IS_WIDE, 1))
    } else {
        Size::from((0, 0))
    };
    Some(WindowMenu {
        panel,
        heading: Point::from((at_x + THE_INSET, at_y + THE_HEADING_SITS_AT)),
        divider: Rectangle::new(
            Point::from((at_x + THE_INSET, at_y + THE_DIVIDER_IS_AT + extra)),
            divider_is,
        ),
        before_alo,
        rows,
    })
}

#[cfg(test)]
#[path = "window_menu_tests.rs"]
mod tests;
