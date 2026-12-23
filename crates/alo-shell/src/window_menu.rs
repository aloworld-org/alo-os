//! Window actions opens an icon-only menu from the top band, Alt+F3 or
//! a secondary click. The same row rectangles drive drawing and hit testing.
//! On the canvas, a three-column grid shows the available placements.
//! Short displays and full-screen windows keep the compact layout.
//! The Ask field appears only when assistance is allowed. Action names
//! remain available to screen readers through the menu reading layer.

use alo_strings::Word;
use smithay::utils::{Logical, Point, Rectangle, Size};

use crate::window_edge::{OnTheEdge, WindowEdge};

/// How wide the panel is. `11:51`.
pub const THE_PANEL_IS_WIDE: i32 = 252;

/// How far below the band the panel opens: `11:51` at `y = 132` in the canvas
/// under a window at `y = 70` with a 54-tall band — `132 − 70 − 54`.
pub const BELOW_THE_BAND: i32 = 8;

/// The panel's inset on every side its contents are measured from: the
/// heading, the pictures, the divider and the rows all start at the same inset.
pub const THE_INSET: i32 = 12;

/// Where the heading *Window* sits down the panel. `11:52`.
pub const THE_HEADING_SITS_AT: i32 = 20;

/// Where the row of placement pictures starts down the panel. `11:54`.
pub const THE_PICTURES_START_AT: i32 = 12;

/// How big one placement picture is. `11:55`.
pub const A_PICTURE_IS: i32 = 72;

/// Height of one icon target in the four-row layout.
const GRID_HEIGHT: i32 = 50;

/// The gap between placement targets.
pub const BETWEEN_PICTURES: i32 = 6;

/// Where the divider under the pictures is. `11:67`.
pub const THE_DIVIDER_IS_AT: i32 = 96;

/// How wide the divider and every row are: `11:67` and `11:68`.
pub const A_ROW_IS_WIDE: i32 = THE_PANEL_IS_WIDE - 2 * THE_INSET;

/// Where the first row under the divider starts. `11:68`.
pub const THE_ROWS_START_AT: i32 = 104;

/// How tall a row is. `11:68`.
pub const A_ROW_IS_TALL: i32 = 44;

/// What is left below the last thing drawn: `11:80` ends at 377 in a 397-tall
/// panel.
pub const BELOW_THE_LAST: i32 = 12;

/// How far below the row above it the divider before alo is: `11:75` at 267
/// under *Move to…*, which ends at `216 + 40`.
pub const BEFORE_THE_DIVIDER_TO_ALO: i32 = 8;

/// How far below that divider *Help with this window* starts: `11:76` at 284.
pub const AFTER_THE_DIVIDER_TO_ALO: i32 = 16;

/// How tall *Help with this window* is. `11:76`.
pub const THE_ALO_ROW_IS_TALL: i32 = 46;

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
    /// The accessible name or the prompt for the Ask field.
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
    /// Attached conversation, separate from the temporary layout grid.
    pub(crate) thread: Option<crate::application_panel::Thread>,
    /// Optional complete, shell-owned permission question.
    pub(crate) review: Option<crate::application_review::Review>,
    /// Last answer from this surface only. Click to inspect the full task.
    pub(crate) context: Option<String>,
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
    /// A standalone field is separate from the layout controls.
    pub(crate) fn is_composer(&self) -> bool {
        matches!(self.rows.as_slice(), [row] if row.does == WhatARowDoes::HelpWithThisWindow)
    }

    /// A single contextual field clipped to the visible client.
    pub(crate) fn composer(
        edge: &crate::window_edge::WindowEdge,
        output: Size<i32, Logical>,
    ) -> Option<Self> {
        let target = crate::alos_band_in_a_window::mascot(edge)?;
        let visible = edge.client.intersection(Rectangle::from_size(output))?;
        let width = (visible.size.w - 16).min(324);
        if width < 140 || visible.size.h < 62 {
            return None;
        }
        let left = visible.loc.x + 8;
        let x =
            (target.loc.x + 22 - width / 2).clamp(left, visible.loc.x + visible.size.w - width - 8);
        let y = visible.loc.y + if visible.size.h >= 128 { 34 } else { 8 };
        let panel = Rectangle::new((x, y).into(), (width, 46).into());
        Some(Self {
            panel,
            thread: None,
            context: None,
            review: None,
            heading: panel.loc,
            divider: Rectangle::default(),
            before_alo: None,
            rows: vec![MenuRow {
                does: WhatARowDoes::HelpWithThisWindow,
                row: panel,
            }],
        })
    }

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

/// Choose whole cells so pictures, pointer targets and the Ask field all
/// share the same bounds. Reserve the field before fitting optional rows.
fn canvas_panel(
    client: Rectangle<i32, Logical>,
    output: Size<i32, Logical>,
    ask: bool,
) -> Option<(Rectangle<i32, Logical>, i32, i32, u8)> {
    let visible = client.intersection(Rectangle::new((0, 0).into(), output))?;
    let room = visible.size.h
        - 2 * BELOW_THE_BAND
        - 2 * THE_INSET
        - if ask {
            THE_ALO_ROW_IS_TALL + AFTER_THE_DIVIDER_TO_ALO
        } else {
            0
        };
    let compact = visible.size.w < 480 || visible.size.h < 360;
    let width =
        (visible.size.w - 2 * BELOW_THE_BAND).min(if compact { 192 } else { THE_PANEL_IS_WIDE });
    let cell = (width - 2 * THE_INSET - 2 * BETWEEN_PICTURES) / 3;
    let lines = (1_u8..=4)
        .rev()
        .find(|&n| i32::from(n) * (28 + BETWEEN_PICTURES) <= room + BETWEEN_PICTURES)?;
    if cell < 40 {
        return None;
    }
    let gaps = (i32::from(lines) - 1) * BETWEEN_PICTURES;
    let height = ((room - gaps) / i32::from(lines)).min(if compact { 34 } else { GRID_HEIGHT });
    let tall = visible.size.h - 2 * BELOW_THE_BAND - room + gaps + i32::from(lines) * height;
    let origin = (
        visible.loc.x + visible.size.w - BELOW_THE_BAND - width,
        visible.loc.y + BELOW_THE_BAND,
    );
    Some((
        Rectangle::new(origin.into(), (width, tall).into()),
        cell,
        height,
        lines,
    ))
}

/// The panel of a band whose Window actions is shown, or [`None`] on a band
/// that has no Window actions to open it from.
///
/// Keep canvas controls inside the visible client, just below the header.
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
    let grid = how.on_canvas && !how.full_screen;
    let (panel, columns_width, row_height, lines) = if grid {
        canvas_panel(edge.client, output, how.alo_may_help)?
    } else {
        let x = last.loc.x + last.size.w - THE_PANEL_IS_WIDE;
        let y = edge.region.loc.y + edge.region.size.h + BELOW_THE_BAND;
        let origin = (
            x.clamp(0, (output.w - THE_PANEL_IS_WIDE).max(0)),
            y.clamp(0, (output.h - tall).max(0)),
        );
        (
            Rectangle::new(origin.into(), (THE_PANEL_IS_WIDE, tall).into()),
            A_PICTURE_IS,
            GRID_HEIGHT,
            0,
        )
    };
    let (at_x, at_y) = (panel.loc.x, panel.loc.y);
    let grid_height = panel.size.h
        - if how.alo_may_help {
            THE_ALO_ROW_IS_TALL + AFTER_THE_DIVIDER_TO_ALO
        } else {
            0
        };
    let row_width = panel.size.w - 2 * THE_INSET;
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
    if grid {
        use WhatARowDoes::{FitAll, Tile as Place};
        let mut choices = [
            THE_FIRST_CHOICE,
            maximise,
            WhatARowDoes::Right,
            Place(Tile::LeftThird),
            Place(Tile::MiddleThird),
            Place(Tile::RightThird),
            Place(Tile::TopLeft),
            Place(Tile::TopRight),
            full_screen,
            Place(Tile::BottomLeft),
            Place(Tile::BottomRight),
            FitAll,
        ];
        // Preserve fullscreen in the last slot when vertical space is scarce.
        if lines < 4
            && full_screen_at.is_some()
            && let Some(last) = choices.get_mut(usize::from(lines) * 3 - 1)
        {
            *last = full_screen;
        }
        rows.clear();
        for (index, does) in (0..).zip(choices).take(usize::from(lines) * 3) {
            if does == full_screen && full_screen_at.is_none() {
                continue;
            }
            let x = at_x + THE_INSET + (index % 3) * (columns_width + BETWEEN_PICTURES);
            let y = at_y + THE_INSET + (index / 3) * (row_height + BETWEEN_PICTURES);
            rows.push(MenuRow {
                does,
                row: Rectangle::new((x, y).into(), (columns_width, row_height).into()),
            });
        }
    }
    let full_screen_at = full_screen_at.filter(|_| !grid);
    let alo_at = alo_at.map(|original| {
        if grid {
            let divider = grid_height - THE_INSET + BEFORE_THE_DIVIDER_TO_ALO;
            (divider, divider + AFTER_THE_DIVIDER_TO_ALO)
        } else {
            original
        }
    });
    if let Some(down) = full_screen_at {
        rows.push(MenuRow {
            does: full_screen,
            row: Rectangle::new(
                Point::from((at_x + THE_INSET, at_y + down)),
                Size::from((row_width, A_ROW_IS_TALL)),
            ),
        });
    }
    let before_alo = alo_at.map(|(divider, down)| {
        rows.push(MenuRow {
            does: WhatARowDoes::HelpWithThisWindow,
            row: Rectangle::new(
                Point::from((at_x + THE_INSET, at_y + down)),
                Size::from((row_width, THE_ALO_ROW_IS_TALL)),
            ),
        });
        Rectangle::new(
            Point::from((at_x + THE_INSET, at_y + divider)),
            Size::from((row_width, 1)),
        )
    });
    // **The divider under the pictures only where a row is under it**: with
    // none it would be a line with nothing after it.
    let divider_is = if !grid && (full_screen_at.is_some() || alo_at.is_some()) {
        Size::from((row_width, 1))
    } else {
        Size::from((0, 0))
    };
    Some(WindowMenu {
        thread: None,
        context: None,
        review: None,
        panel,
        heading: Point::from((at_x + THE_INSET, at_y + THE_HEADING_SITS_AT)),
        divider: Rectangle::new(
            Point::from((at_x + THE_INSET, at_y + THE_DIVIDER_IS_AT)),
            divider_is,
        ),
        before_alo,
        rows,
    })
}

#[cfg(test)]
#[path = "window_menu_tests.rs"]
mod tests;
