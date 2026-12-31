//! **The window alo is working in wears its presence**: a thin deep teal edge
//! round the window, and in its title bar a band with alo's mark, what it is
//! doing in plain words, and **Stop**.
//!
//! Two promises, drawn as one surface:
//!
//! - *The agent's presence* (`docs/features.md`; Demo 2's stage 8): **a thin
//!   deep teal edge on the window the agent is working in**, for the turn, on
//!   no other window, gone when the turn ends — and deep teal never alone, so
//!   it comes with alo's mark and its word (ADR 0067).
//! - *alo working in this window* (`docs/design/the-window-controls.md`,
//!   `11:146`): the band in the title bar, with **Stop** always there.
//!
//! # Measured, from `11:173` and `11:175`
//!
//! | | figure |
//! |---|---|
//! | band | in the available title area, 48 tall; corner 10; `accent/soft` |
//! | words | Medium 13, deep teal, 14 down — after alo's mark, which `11:174` does not draw |
//! | Stop | 64 × 30, 12 in from the band's end and 9 down; white, corner 7; SemiBold 12, deep teal |
//!
//! **The mark and the edge are the promise's, not the frame's.** `11:146` draws
//! the band and its words and neither of these; `docs/features.md` promises a
//! teal edge, and teal never arrives without the mark. So the mark stands 16
//! in, where `11:174`'s words began, and the words move along by its 16 and a
//! gap of 8. Recorded in the design note's *Readings taken while building*.
//!
//! # A window alo operates wears the border alone
//!
//! For a window alo chose and operates, for a request typed in the Bar
//! (`crate::the_window_alo_acts_in`), the owner ruled on 2026-11-15: *if the
//! window is being operated by alo it should just have a border with one of
//! our brand colors*. So it wears the same edge and, instead of the band,
//! alo's mark on a small tab of the edge's own ink outside the card
//! (`where_the_tab_is`): nothing over the application's own controls, and
//! Stop in the task window.
//!
//! # Teal only while alo is acting
//!
//! While alo waits for the person — a change waiting for their OK — it is not
//! acting, and the task window draws that in navy. The band does the same: no
//! teal edge, the mark and words in navy on the panel's quiet ground, and Stop
//! still there. **Stopping** is teal, because alo has not gone yet, with Stop
//! greyed so it cannot be pressed twice. **Colour is never the only signal**:
//! the words say which of the three it is.

use alo_appearance::Role;
use cosmic_text::{FontSystem, Weight};
use smithay::utils::{Logical, Rectangle};

use crate::alo_in_a_window::{AloHere, HowAloIsHere};
use crate::painted::{Inked, Washed};
use crate::window_menu_paint::{
    a_mark, a_ring_of, a_rounded_fill, as_f32, in_a_weight, in_pixels, metrics, rgb, scaled,
};

/// How tall the band is. `11:173`.
pub const THE_BAND_IS_TALL: i32 = 48;

/// The band's corner. `11:173`.
const THE_BANDS_CORNER: f32 = 10.0;

/// Where the words start across the band: after the mark and a gap of 8.
const THE_WORDS_START: i32 = 40;

/// Where the words sit down the band. `11:174`.
const THE_WORDS_SIT: i32 = 14;

/// Stop: how wide, how tall, how far in from the band's end, how far down.
/// `11:175` at (940, 9), 64 × 30, in a 1016-wide band.
const STOP: (i32, i32, i32, i32) = (64, 30, 12, 9);

/// Stop's corner. `11:175`.
const STOPS_CORNER: f32 = 7.0;

/// How wide the teal edge round the window is: thin, the focus ring's weight.
const THE_EDGE_IS: f32 = 2.0;

/// **How wide the border round a window alo operates is at rest**: 3, heavier
/// than the band's 2, because over a dark window like VSCodium's 2 was too
/// faint to read (the coordinator's call, 2026-11-15). Logical, so it goes
/// through the display's scale like every other measure here.
const THE_BORDER_AT_REST: f32 = 3.0;

/// **How wide it is while that window's application sends**: twice its rest,
/// the whole sending sign — no words, no colour change (the owner,
/// 2026-11-15: *we remove this and the sending, the border is enough*).
const THE_BORDER_WHILE_SENDING: f32 = 6.0;

/// The window card's corner, which the edge follows. `11:30`.
const THE_CARDS_CORNER: f32 = 16.0;

/// The tab alo's mark stands on, on a window alo operates: how wide, how tall.
const THE_TAB: (i32, i32) = (28, 20);

/// The tab's corner.
const THE_TABS_CORNER: f32 = 6.0;

/// How far in from the card's right-hand corner the tab stands.
const THE_TAB_IN: i32 = 16;

/// How big alo's mark is on the tab.
const THE_TABS_MARK: i32 = 14;

/// The narrowest band worth drawing: the mark, a few words and Stop.
const THE_NARROWEST_BAND: i32 = THE_WORDS_START + 62 + STOP.0 + STOP.2;

/// Where the band and its Stop are, for a window, in the band's own units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TheBand {
    /// The whole band. A press anywhere in it is the band's.
    pub band: Rectangle<i32, Logical>,
    /// Stop.
    pub stop: Rectangle<i32, Logical>,
}

/// Use only shell chrome, leaving the application's entire surface untouched.
/// The title reserves space for controls even while they fade. Without room
/// the task window still offers Stop.
#[must_use]
pub fn the_band_of(edge: &crate::window_edge::WindowEdge) -> Option<TheBand> {
    let strip = edge.strip;
    let wide = if edge.title.is_some() {
        edge.title_room + crate::window_edge::THE_TITLE_STARTS_AT - 6
    } else {
        edge.drag.size.w - 12
    };
    if wide < THE_NARROWEST_BAND || strip.size.h < THE_BAND_IS_TALL {
        return None;
    }
    let band = Rectangle::new(
        (
            strip.loc.x + 6,
            strip.loc.y + (strip.size.h - THE_BAND_IS_TALL) / 2,
        )
            .into(),
        (wide, THE_BAND_IS_TALL).into(),
    );
    let stop = Rectangle::new(
        (
            band.loc.x + band.size.w - STOP.2 - STOP.0,
            band.loc.y + STOP.3,
        )
            .into(),
        (STOP.0, STOP.1).into(),
    );
    Some(TheBand { band, stop })
}

/// **Where the tab alo's mark stands on is**, on a window alo operates: 28 ×
/// 20, 16 in from the card's right-hand corner, standing on the outside of its
/// top edge — under its foot where the screen has no room above, and inside the
/// foot's right-hand corner where it has none there either. In the card's
/// logical units; `output` is the display in pixels at `scale`, so the room is
/// the same at any density.
#[must_use]
pub fn where_the_tab_is(
    card: Rectangle<i32, Logical>,
    output: (i32, i32),
    scale: u32,
) -> Rectangle<i32, Logical> {
    let tall =
        i32::try_from(i64::from(output.1) * 100 / i64::from(scale.max(1))).unwrap_or(i32::MAX);
    let x = card.loc.x + card.size.w - THE_TAB_IN - THE_TAB.0;
    let above = card.loc.y - THE_TAB.1;
    let below = card.loc.y + card.size.h;
    let y = if above >= 0 {
        above
    } else if below + THE_TAB.1 <= tall {
        below
    } else {
        below - THE_TAB_IN - THE_TAB.1
    };
    Rectangle::new((x, y).into(), THE_TAB.into())
}

/// The border alone, for a window alo operates: the tab and alo's mark on it,
/// in `ink`. The edge is drawn by the caller, as for every window alo is in.
fn the_tab_drawn(
    card: Rectangle<i32, Logical>,
    ink: [u8; 3],
    scale: u32,
    output: (i32, i32),
) -> Vec<Washed> {
    let fraction = f64::from(scale.max(1)) / 100.0;
    let tab = where_the_tab_is(card, output, scale);
    let mut rasters = Vec::new();
    rasters.extend(a_rounded_fill(
        in_pixels(tab, scale),
        as_f32(f64::from(THE_TABS_CORNER) * fraction),
        ink,
    ));
    let inset = (THE_TAB.1 - THE_TABS_MARK) / 2;
    let mark = Rectangle::<i32, Logical>::new(
        (
            tab.loc.x + (THE_TAB.0 - THE_TABS_MARK) / 2,
            tab.loc.y + inset,
        )
            .into(),
        (THE_TABS_MARK, THE_TABS_MARK).into(),
    );
    if let Some(shape) = crate::the_approval_cards_icons::ACardsIcon::TheMark.shape() {
        rasters.extend(a_mark(in_pixels(mark, scale), shape, rgb(Role::BgSurface)));
    }
    rasters
}

/// Keep the action and its pointer target together on the leading side of Ask alo.
pub(crate) fn ask_target(
    edge: &crate::window_edge::WindowEdge,
    task: bool,
) -> Option<Rectangle<i32, Logical>> {
    let mut at = mascot(edge)?;
    if task {
        at.loc.x = edge.strip.loc.x + 8;
    }
    Some(at)
}

/// The inspection button sits one control before the transfer indicator.
pub(crate) fn details_target(
    edge: &crate::window_edge::WindowEdge,
) -> Option<Rectangle<i32, Logical>> {
    let mut at = mascot(edge).filter(|_| edge.title_room >= 160)?;
    at.loc.x -= 48;
    Some(at)
}

/// A small icon with a generous target in the shell-owned title area.
pub(crate) fn mascot(edge: &crate::window_edge::WindowEdge) -> Option<Rectangle<i32, Logical>> {
    let right = if edge.title.is_some() {
        edge.title_room + crate::window_edge::THE_TITLE_STARTS_AT
    } else {
        // Only use the shell's attached strip, never the app's tabs or toolbar.
        edge.drag.size.w - 6
    };
    (right >= 80 && edge.strip.size.h >= 44).then(|| {
        Rectangle::new(
            (
                edge.strip.loc.x + right - 44,
                edge.strip.loc.y + (edge.strip.size.h - 44) / 2,
            )
                .into(),
            (44, 44).into(),
        )
    })
}

/// Draw the same monochrome mark before and after the first request.
pub(crate) fn greeting(at: Rectangle<i32, Logical>, scale: u32) -> Option<Inked> {
    let px = |it| scaled(it, scale);
    let size = (px(24), px(18));
    let pixels = crate::the_docks_own_icons::greeting(
        size.0,
        size.1,
        rgb(Role::BgSurface),
        rgb(Role::TextPrimary),
    )?;
    Some(Inked {
        area: alo_drawing::area::Area::new(
            (
                px(at.loc.x + (at.size.w - 24) / 2),
                px(at.loc.y + (at.size.h - 18) / 2),
            )
                .into(),
            size.into(),
        ),
        pixels,
    })
}

/// Use identical bounds for drawing and hit testing the resting mascot.
/// Its small target leaves the rest of the title strip draggable.
pub(crate) fn for_state(
    edge: &crate::window_edge::WindowEdge,
    how: HowAloIsHere,
) -> Option<TheBand> {
    let mut area = the_band_of(edge)?;
    if how == HowAloIsHere::Idle {
        area.band = mascot(edge)?;
        area.stop.size = (0, 0).into();
    }
    Some(area)
}

/// What the band says: the task's status, then what the person asked, in their
/// own words — *alo is working · summarise this document*.
#[must_use]
pub fn what_the_band_says(here: &AloHere) -> String {
    let what = here.what.trim();
    if what.is_empty() {
        return here.status.says().to_owned();
    }
    format!("{} \u{b7} {what}", here.status.says())
}

/// alo in one window, as the frame hands it to the band's picture.
#[derive(Debug, Clone, Copy)]
pub struct AlosBand<'a> {
    /// How alo is in the window, and what it is doing.
    pub here: &'a AloHere,
    /// The whole window card, its title band included, which the edge goes
    /// round.
    pub card: Rectangle<i32, Logical>,
    /// The window's own content, never covered by the status.
    pub window: Rectangle<i32, Logical>,
    /// Reserved space in the visible title strip.
    pub status: Option<TheBand>,
    /// Whether the pointer is on Stop.
    pub stop_pointed_at: bool,
}

/// The edge and the band, drawn: rasters over the window, and the words.
#[must_use]
pub(crate) fn drawn(
    alo: AlosBand<'_>,
    fonts: &mut FontSystem,
    scale: u32,
    output: (i32, i32),
) -> (Vec<Washed>, Vec<Inked>) {
    let fraction = f64::from(scale.max(1)) / 100.0;
    let px = |it: i32| scaled(it, scale);
    let acting = matches!(alo.here.how, HowAloIsHere::Working | HowAloIsHere::Stopping);
    let ink = if acting {
        rgb(Role::AccentDefault)
    } else {
        rgb(Role::TextPrimary)
    };
    let mut rasters = Vec::new();
    let mut words = Vec::new();
    // **The edge, only while alo is acting**: deep teal round the whole card.
    // On a window alo operates it is the border, 3 at rest and 6 while that
    // window's application sends — the whole sending sign (the owner,
    // 2026-11-15: *the border is enough*).
    let weight = match (alo.here.wears, alo.here.sending) {
        (crate::alo_in_a_window::Wears::TheBand, _) => THE_EDGE_IS,
        (crate::alo_in_a_window::Wears::TheBorder, None) => THE_BORDER_AT_REST,
        (crate::alo_in_a_window::Wears::TheBorder, Some(_)) => THE_BORDER_WHILE_SENDING,
    };
    if acting {
        rasters.extend(a_ring_of(
            in_pixels(alo.card, scale),
            as_f32(f64::from(THE_CARDS_CORNER) * fraction),
            as_f32(f64::from(weight) * fraction).max(1.0),
            ink,
        ));
    }
    // **A window alo operates wears the border alone** (the owner,
    // 2026-11-15): the edge above, and alo's mark on a tab of it.
    if alo.here.wears == crate::alo_in_a_window::Wears::TheBorder {
        rasters.extend(the_tab_drawn(alo.card, ink, scale, output));
        return (rasters, words);
    }
    let Some(the_band) = alo.status else {
        return (rasters, words);
    };
    let ground = if acting {
        rgb(Role::AccentSoft)
    } else {
        rgb(Role::BgCanvas)
    };
    let band = the_band.band;
    if alo.here.how == HowAloIsHere::Idle {
        words.extend(greeting(band, scale));
        return (rasters, words);
    }
    rasters.extend(a_rounded_fill(
        in_pixels(band, scale),
        as_f32(f64::from(THE_BANDS_CORNER) * fraction),
        ground,
    ));
    // **alo's mark**, in the band's ink: the mark and the word come with the
    // colour, so who is acting is never told by colour alone.
    // A small vertical wave only while the agent is working.
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let lift = if alo.here.how == HowAloIsHere::Working {
        match (START
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_millis()
            / 130)
            % 10
        {
            1 | 3 => 1,
            2 => 3,
            _ => 0,
        }
    } else {
        0
    };
    let (w, h) = (px(24), px(18));
    if let Some(pixels) = crate::the_docks_own_icons::greeting(w, h, ground, ink) {
        words.push(Inked {
            area: alo_drawing::area::Area::new(
                (px(band.loc.x + 9), px(band.loc.y + 15 - lift)).into(),
                (w, h).into(),
            ),
            pixels,
        });
    }
    // **What alo is doing**, on one line, cut with an ellipsis before Stop.
    let room = the_band.stop.loc.x - 12 - (band.loc.x + THE_WORDS_START);
    let medium = crate::painted_text::alos_own_text().weight(Weight::MEDIUM);
    // Keep the state readable even in a calculator-sized header.
    let label = if alo.here.how == HowAloIsHere::Result {
        if alo.here.status == alo_tasks::words::COMPLETE {
            "Reply ready".to_owned()
        } else {
            alo.here.status.says().to_owned()
        }
    } else if alo.here.how == HowAloIsHere::NeedsReply {
        "Reply".to_owned()
    } else if alo.here.how == HowAloIsHere::WaitingForThePerson {
        "Review".to_owned()
    } else if room < 120 {
        match alo.here.how {
            HowAloIsHere::Working => "Working",
            HowAloIsHere::NeedsReply
            | HowAloIsHere::WaitingForThePerson
            | HowAloIsHere::Result
            | HowAloIsHere::Idle => "Review",
            HowAloIsHere::Stopping => "Stopping",
        }
        .to_owned()
    } else {
        what_the_band_says(alo.here)
    };
    let fitted = crate::window_edge_title::fitted_as(
        fonts,
        &label,
        room.max(0),
        metrics(13.0, 18.0, 1.0),
        &medium,
    );
    if !fitted.shown.is_empty() {
        let shaped = in_a_weight(
            fonts,
            &fitted.shown,
            Weight::MEDIUM,
            metrics(13.0, 18.0, fraction),
            px(room.max(1)),
            ground,
            ink,
        )
        .cropped_to_its_ink();
        words.extend(shaped.placed(
            px(band.loc.x + THE_WORDS_START),
            px(band.loc.y + THE_WORDS_SIT),
            output.1,
        ));
    }
    // **Stop**, greyed while stopping so it cannot be pressed twice.
    let stopping = alo.here.how == HowAloIsHere::Stopping;
    let stop_ground = if alo.stop_pointed_at && !stopping {
        rgb(Role::BgCool)
    } else {
        rgb(Role::BgSurface)
    };
    let stop_ink = if stopping { rgb(Role::TextMuted) } else { ink };
    rasters.extend(a_rounded_fill(
        in_pixels(the_band.stop, scale),
        as_f32(f64::from(STOPS_CORNER) * fraction),
        stop_ground,
    ));
    let shaped = in_a_weight(
        fonts,
        if alo.here.how == HowAloIsHere::Result {
            "View"
        } else {
            alo_access::words::STOP.says()
        },
        Weight::SEMIBOLD,
        metrics(12.0, 16.0, fraction),
        px(STOP.0),
        stop_ground,
        stop_ink,
    )
    .cropped_to_its_ink();
    let stop = in_pixels(the_band.stop, scale);
    let (wide, tall) = (shaped.width, shaped.height);
    words.extend(shaped.placed(
        stop.loc.x + (stop.size.w - wide).max(0) / 2,
        stop.loc.y + (stop.size.h - tall).max(0) / 2,
        output.1,
    ));
    (rasters, words)
}

#[cfg(test)]
#[path = "alos_band_in_a_window_tests.rs"]
mod tests;
