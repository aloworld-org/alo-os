//! The teal edge and the band with Stop, as `11:146` measures them.
#![expect(
    clippy::expect_used,
    reason = "in a test, a panic on an unexpected None is the failure being reported"
)]

use super::*;
use crate::the_tasks_a_person_opened::WhichTask;
use smithay::utils::{Point, Size};

/// The Notes window of `11:146`: 1056 wide, 466 under its 54-tall band.
fn notes() -> Rectangle<i32, Logical> {
    Rectangle::new(Point::from((56, 124)), Size::from((1056, 466)))
}

/// alo, as it is in a window.
fn alo(how: HowAloIsHere) -> AloHere {
    AloHere {
        which: WhichTask::numbered(0),
        how,
        status: match how {
            HowAloIsHere::Result | HowAloIsHere::Idle => alo_tasks::words::COMPLETE,
            HowAloIsHere::Working => alo_tasks::words::ALO_IS_WORKING,
            HowAloIsHere::WaitingForThePerson | HowAloIsHere::NeedsReply => {
                alo_tasks::words::WAITING_FOR_YOUR_PERMISSION
            }
            HowAloIsHere::Stopping => alo_tasks::words::STOPPING,
        },
        what: "summarise this document".to_owned(),
        wears: crate::alo_in_a_window::Wears::TheBand,
        sending: None,
    }
}

/// alo, operating a window it chose: the border alone.
fn operating(how: HowAloIsHere) -> AloHere {
    AloHere {
        wears: crate::alo_in_a_window::Wears::TheBorder,
        ..alo(how)
    }
}

/// The fonts every drawing shapes with.
fn fonts() -> FontSystem {
    let mut fonts = FontSystem::new();
    fonts
        .db_mut()
        .load_font_data(alo_drawing::fonts::MANROPE.to_vec());
    fonts
}

fn header() -> crate::window_edge::WindowEdge {
    crate::window_edge::edge_of(
        notes(),
        crate::Decorations::TheShellDraws,
        true,
        (1920, 1080).into(),
    )
}

#[test]
fn status_and_stop_stay_in_the_header_and_clear_of_controls() {
    for width in [351, 600, 1056] {
        let mut client = notes();
        client.size.w = width;
        let edge = crate::window_edge::edge_of(
            client,
            crate::Decorations::TheShellDraws,
            true,
            (1920, 1080).into(),
        );
        let band = the_band_of(&edge).expect("space in header");
        assert!(edge.strip.contains_rect(band.band));
        assert!(band.band.contains_rect(band.stop));
        assert!(client.intersection(band.band).is_none());
        assert!(
            edge.controls
                .iter()
                .all(|c| c.target.intersection(band.band).is_none())
        );
    }
}
#[test]
fn no_space_never_means_overlaying_the_client() {
    let mut edge = header();
    edge.strip.size.h = 0;
    assert!(the_band_of(&edge).is_none());
    let mut edge = header();
    edge.title_room = 40;
    assert!(the_band_of(&edge).is_none());
}
/// **What the band says is the task's status and the person's own words.**
#[test]
fn the_band_says_the_status_and_what_was_asked() {
    assert_eq!(
        what_the_band_says(&alo(HowAloIsHere::Working)),
        "alo is working \u{b7} summarise this document"
    );
    assert_eq!(
        what_the_band_says(&alo(HowAloIsHere::Stopping)),
        "Stopping\u{2026} \u{b7} summarise this document"
    );
}

/// The colours a set of rasters uses where they are fully covered.
fn solid_colours(rasters: &[Washed]) -> Vec<[u8; 3]> {
    rasters
        .iter()
        .flat_map(|it| it.pixels.as_chunks::<4>().0)
        .filter_map(|pixel| match pixel {
            [red, green, blue, 255] => Some([*red, *green, *blue]),
            _ => None,
        })
        .collect()
}

/// **Deep teal only while alo is acting** — the edge and the band's ink —
/// and never while it waits on the person, which is navy.
#[test]
fn teal_only_while_alo_is_acting() {
    let teal = rgb(Role::AccentDefault);
    let card = Rectangle::new(Point::from((56, 70)), Size::from((1056, 520)));
    for (how, teal_expected) in [
        (HowAloIsHere::Working, true),
        (HowAloIsHere::Stopping, true),
        (HowAloIsHere::WaitingForThePerson, false),
    ] {
        let here = alo(how);
        let (rasters, words) = drawn(
            AlosBand {
                here: &here,
                card,
                window: notes(),
                status: the_band_of(&header()),
                stop_pointed_at: false,
            },
            &mut fonts(),
            100,
            (4000, 3000),
        );
        assert_eq!(
            solid_colours(&rasters).contains(&teal),
            teal_expected,
            "{how:?}"
        );
        assert!(
            words.len() >= 2,
            "{how:?}: the words and Stop were not both written"
        );
    }
}

/// **The edge goes round the whole card**, band included, and nothing is
/// drawn outside it.
#[test]
fn the_edge_goes_round_the_whole_card() {
    let card = Rectangle::new(Point::from((56, 70)), Size::from((1056, 520)));
    let here = alo(HowAloIsHere::Working);
    let (rasters, _) = drawn(
        AlosBand {
            here: &here,
            card,
            window: notes(),
            status: the_band_of(&header()),
            stop_pointed_at: false,
        },
        &mut fonts(),
        100,
        (4000, 3000),
    );
    let edge = rasters.first().expect("the edge").area;
    assert_eq!(edge, crate::painted::drawn_at(in_pixels(card, 100)));
    for raster in &rasters {
        assert!(
            in_pixels(card, 100).contains_rect(crate::painted::on_the_frame(raster.area)),
            "{:?} is drawn outside the window",
            raster.area
        );
    }
}

/// The border drawn round `card` on a screen `output` big, at `scale`.
fn the_border(
    how: HowAloIsHere,
    card: Rectangle<i32, Logical>,
    scale: u32,
    output: (i32, i32),
) -> (Vec<Washed>, Vec<Inked>) {
    let here = operating(how);
    drawn(
        AlosBand {
            here: &here,
            card,
            window: card,
            status: the_band_of(&header()),
            stop_pointed_at: false,
        },
        &mut fonts(),
        scale,
        output,
    )
}

/// **A window alo operates wears the border alone** — the owner, 2026-11-15:
/// *if the window is being operated by alo it should just have a border with
/// one of our brand colors* — the teal edge round the card, and alo's mark on
/// a teal tab standing outside its top edge, 16 in from the right-hand corner;
/// no band, no words, and nothing over the window's own content.
#[test]
fn a_window_alo_operates_wears_the_border_alone() {
    let card = Rectangle::new(Point::from((14, 28)), Size::from((1140, 634)));
    let (rasters, words) = the_border(HowAloIsHere::Working, card, 100, (1280, 800));
    assert!(
        words.is_empty(),
        "words were written on a window alo operates"
    );
    let edge = rasters.first().expect("the edge").area;
    assert_eq!(edge, crate::painted::drawn_at(in_pixels(card, 100)));
    let teal = rgb(Role::AccentDefault);
    assert!(solid_colours(&rasters).contains(&teal), "no teal was drawn");
    // Inside the card, clear of the edge's 2: nothing drawn over the window.
    let inside = Rectangle::<i32, Logical>::new(
        Point::from((card.loc.x + 3, card.loc.y + 3)),
        Size::from((card.size.w - 6, card.size.h - 6)),
    );
    for raster in rasters.iter().skip(1) {
        let area = crate::painted::on_the_frame(raster.area);
        assert!(
            !in_pixels(inside, 100).overlaps(area),
            "{area:?} is drawn over the window's own content"
        );
    }
    // The tab: above the top edge, at the right-hand end, 28 × 20.
    let tab = where_the_tab_is(card, (1280, 800), 100);
    assert_eq!(
        tab,
        Rectangle::new(
            Point::from((14 + 1140 - 16 - 28, 28 - 20)),
            Size::from((28, 20))
        )
    );
    assert!(
        rasters
            .iter()
            .any(|raster| in_pixels(tab, 100)
                .contains_rect(crate::painted::on_the_frame(raster.area))),
        "nothing was drawn on the tab"
    );
}

/// **Waiting for the person, the border is navy with no edge**: alo is not
/// acting, so no teal anywhere — and the tab and mark still say it is alo's.
#[test]
fn waiting_the_border_has_no_teal_and_keeps_the_mark() {
    let card = Rectangle::new(Point::from((14, 28)), Size::from((1140, 634)));
    let (rasters, words) = the_border(HowAloIsHere::WaitingForThePerson, card, 100, (1280, 800));
    assert!(words.is_empty());
    assert!(!solid_colours(&rasters).contains(&rgb(Role::AccentDefault)));
    assert!(solid_colours(&rasters).contains(&rgb(Role::TextPrimary)));
    assert!(!rasters.is_empty(), "the tab and its mark were not drawn");
}

/// **The tab finds room**: above the window where the screen has it, under its
/// foot where it does not, and inside the foot's corner where neither has — and
/// it is the same size in logical units at any scale.
#[test]
fn the_tab_finds_room_and_scales() {
    let screen = (1280, 800);
    let at_the_top = Rectangle::new(Point::from((0, 0)), Size::from((600, 400)));
    assert_eq!(
        where_the_tab_is(at_the_top, screen, 100),
        Rectangle::new(Point::from((600 - 16 - 28, 400)), Size::from((28, 20)))
    );
    let whole = Rectangle::new(Point::from((0, 0)), Size::from((1280, 800)));
    assert_eq!(
        where_the_tab_is(whole, screen, 100),
        Rectangle::new(
            Point::from((1280 - 16 - 28, 800 - 16 - 20)),
            Size::from((28, 20))
        )
    );
    // At twice the density the screen is 2560 × 1600 pixels and the same
    // 1280 × 800 logical: the tab is where it was, and drawn twice as big.
    let card = Rectangle::new(Point::from((14, 28)), Size::from((1140, 634)));
    assert_eq!(
        where_the_tab_is(card, (2560, 1600), 200),
        where_the_tab_is(card, screen, 100)
    );
    let (rasters, _) = the_border(HowAloIsHere::Working, card, 200, (2560, 1600));
    let edge = rasters.first().expect("the edge").area;
    assert_eq!(edge, crate::painted::drawn_at(in_pixels(card, 200)));
}

/// **The room for the tab is measured in the display's own logical size**: a
/// window filling a 2560 × 1600 display at scale 2 — 1280 × 800 logical — has
/// no room above or below, so the tab stands inside its foot, exactly as at
/// scale 1. A room read in pixels would put it under the foot, off the screen.
#[test]
fn a_window_filling_a_dense_display_keeps_its_tab_on_it() {
    let whole = Rectangle::new(Point::from((0, 0)), Size::from((1280, 800)));
    assert_eq!(
        where_the_tab_is(whole, (2560, 1600), 200),
        Rectangle::new(
            Point::from((1280 - 16 - 28, 800 - 16 - 20)),
            Size::from((28, 20))
        )
    );
}

/// How many fully teal pixels a set of rasters has.
fn teal_pixels(rasters: &[Washed]) -> usize {
    let teal = rgb(Role::AccentDefault);
    solid_colours(rasters)
        .iter()
        .filter(|it| **it == teal)
        .count()
}

/// **While alo's copy sends, the border doubles in weight, and that is the
/// whole sign** — the owner, 2026-11-15: *we remove this and the sending, the
/// border is enough*. Never by colour alone (*who-is-acting.md*): 3 at rest, 6
/// while sending, and no words.
#[test]
fn while_sending_the_border_doubles_and_says_nothing() {
    let card = Rectangle::new(Point::from((14, 28)), Size::from((1140, 634)));
    let quiet = operating(HowAloIsHere::Working);
    let sending = AloHere {
        sending: Some(alo_egress::HowItIsShown::Counted),
        ..operating(HowAloIsHere::Working)
    };
    let draw = |here: &AloHere, scale: u32| {
        drawn(
            AlosBand {
                here,
                card,
                window: card,
                status: the_band_of(&header()),
                stop_pointed_at: false,
            },
            &mut fonts(),
            scale,
            (
                1280 * i32::try_from(scale).unwrap_or(100) / 100,
                800 * i32::try_from(scale).unwrap_or(100) / 100,
            ),
        )
    };
    let edge =
        |rasters: &[Washed]| teal_pixels(std::slice::from_ref(rasters.first().expect("the edge")));
    for scale in [100, 200] {
        let (quiet_rasters, quiet_words) = draw(&quiet, scale);
        let (sending_rasters, sending_words) = draw(&sending, scale);
        assert!(quiet_words.is_empty());
        assert!(sending_words.is_empty(), "words were written on the border");
        assert_eq!(
            sending_rasters.len(),
            quiet_rasters.len(),
            "something besides the edge changed while sending"
        );
        assert!(
            edge(&sending_rasters) * 10 >= edge(&quiet_rasters) * 18,
            "at scale {scale} the edge did not double: {} against {}",
            edge(&sending_rasters),
            edge(&quiet_rasters)
        );
    }
}

/// **At rest the border is 3, heavier than the band's edge of 2**: over a
/// dark window like VSCodium's, 2 was too faint to read (the coordinator,
/// 2026-11-15).
#[test]
fn at_rest_the_border_is_heavier_than_the_bands_edge() {
    let card = Rectangle::new(Point::from((56, 70)), Size::from((1056, 520)));
    let draw = |here: &AloHere| {
        drawn(
            AlosBand {
                here,
                card,
                window: notes(),
                status: the_band_of(&header()),
                stop_pointed_at: false,
            },
            &mut fonts(),
            100,
            (4000, 3000),
        )
        .0
    };
    let border = teal_pixels(std::slice::from_ref(
        draw(&operating(HowAloIsHere::Working))
            .first()
            .expect("the edge"),
    ));
    let band = teal_pixels(std::slice::from_ref(
        draw(&alo(HowAloIsHere::Working)).first().expect("the edge"),
    ));
    assert!(
        border * 10 >= band * 14,
        "the border at rest ({border}) is not half again the band's edge ({band})"
    );
}
