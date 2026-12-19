//! **The composer's field on the Dock is filled `#F5F6F7`**, the design's
//! value for it (`349:25790` on the edge Dock, `I321:17430;74:53` on the bottom
//! one; `docs/design/the-docks-visual-specification.md`, *The composer*), read
//! back out of the Dock's own picture.
//!
//! **Asked of the Dock and not of the surface.** `dock_surface_tests` handed
//! the surface `#F5F6F7` itself, in a fixture with no wells, so it could only
//! ever show that the surface paints the colour it is given. What the Dock
//! gives it was asked nowhere, and the Dock gave it the badge's `#EEF2F4`.

#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported, and \
              a formatted panic names the case it was on"
)]

use alo_appearance::{Following, Scheme};
use alo_dock::places::WhatIsHere;
use alo_dock::{Dock, Edge};
use alo_strings::Direction;

use crate::desktop_testing::{an_appearance, noon_look};
use crate::display_scale::DisplayScale;

/// The design's fill for the composer's field in the light appearance, opaque.
const THE_DESIGNS_FIELD: [u8; 4] = [0xF5, 0xF6, 0xF7, 0xFF];

/// The same colour as a box of words is filled with, which has no alpha.
const THE_DESIGNS_INK_GROUND: [u8; 3] = [0xF5, 0xF6, 0xF7];

/// **On every Dock that has a composer, its field is the design's colour**:
/// every edge, at one to one and at twice the pixels, in the light appearance
/// the design measures.
#[test]
fn the_composers_field_is_the_designs_colour_on_every_dock() {
    let mut light = an_appearance();
    light.follow(Following::from(Scheme::Light));
    let look = noon_look(&light, Direction::LeftToRight);
    assert_eq!(look.scheme(), Scheme::Light, "the premise: a light look");

    for edge in Edge::EVERY {
        for scale in [DisplayScale::ONE, DisplayScale::of_per_cent(200)] {
            let mut dock = Dock::shipped();
            dock.set_edge(edge);
            let per_cent = i32::from(scale.per_cent());
            let drawn = crate::dock_raster::picture(
                &dock,
                look,
                (1440 * per_cent / 100, 960 * per_cent / 100),
                &[],
                &[],
                (
                    &crate::what_the_dock_has_open::NOTHING,
                    crate::desktop_testing::no_words(),
                ),
                None,
                &alo_dock::artwork::NOTHING,
                &mut crate::WindowControlLabels::new()
                    .expect("the bundled faces")
                    .fonts,
                scale,
            )
            .unwrap_or_else(|why| panic!("{edge:?} at {scale:?} would not draw: {why:?}"));

            let field =
                crate::dock_raster::where_this_slot_is(&drawn.standing, &WhatIsHere::TheComposer)
                    .unwrap_or_else(|| panic!("the premise: the {edge:?} Dock has a composer"));
            let surface = drawn
                .surface
                .as_ref()
                .unwrap_or_else(|| panic!("{edge:?} at {scale:?} drew no surface"));

            // The middle of the field, where no corner reaches. The field's
            // words are ink, painted after the surface, so they are not in
            // this raster at all.
            let (x, y) = (
                field.loc.x + field.size.w / 2 - surface.area.loc.x,
                field.loc.y + field.size.h / 2 - surface.area.loc.y,
            );
            let at = usize::try_from(y * surface.area.size.w + x).expect("inside the raster") * 4;
            let pixel = surface
                .pixels
                .get(at..at + 4)
                .unwrap_or_else(|| panic!("no pixel at ({x}, {y})"));
            assert_eq!(
                pixel,
                if edge.runs_across() {
                    THE_DESIGNS_FIELD
                } else {
                    [255; 4]
                },
                "{edge:?} at {scale:?}: the composer's field is not the design's #F5F6F7"
            );
        }
    }
}

/// **And the field's words are written on that colour**, not on a box of
/// another one: `painted_text` hands back an opaque box filled with the ground
/// it is given, so a prompt shaped on the badge's `#EEF2F4` draws a tile of the
/// old colour round its words on the new field. Asked of the prompt and the
/// key as the Dock draws them, in the machine's own words, on every edge where
/// the field is wide enough to hold them.
#[test]
fn the_composers_words_are_written_on_the_fields_colour() {
    let mut light = an_appearance();
    light.follow(Following::from(Scheme::Light));
    let look = noon_look(&light, Direction::LeftToRight);
    let strings = alo_strings::Strings::of(
        alo_saying::everything_this_machine_can_say().expect("the vocabulary"),
    );
    let open = &crate::what_the_dock_has_open::NOTHING;
    let words = crate::the_docks_words::TheDocksWords::said(&strings, open);
    let field = THE_DESIGNS_INK_GROUND;
    let the_badges = crate::desktop_look::DesktopPalette::of(
        Scheme::Light,
        alo_appearance::Accent::Indigo.on(Scheme::Light),
        crate::Contrast::AsDesigned,
    )
    .expect("indigo is an accent a person may choose")
    .badge;

    let mut asked = 0;
    for edge in Edge::EVERY.into_iter().filter(|edge| edge.runs_across()) {
        for scale in [DisplayScale::ONE, DisplayScale::of_per_cent(200)] {
            let mut dock = Dock::shipped();
            dock.set_edge(edge);
            let per_cent = i32::from(scale.per_cent());
            let drawn = crate::dock_raster::picture(
                &dock,
                look,
                (1440 * per_cent / 100, 960 * per_cent / 100),
                &[],
                &[],
                (open, &words),
                None,
                &alo_dock::artwork::NOTHING,
                &mut crate::WindowControlLabels::new()
                    .expect("the bundled faces")
                    .fonts,
                scale,
            )
            .unwrap_or_else(|why| panic!("{edge:?} at {scale:?} would not draw: {why:?}"));
            let at =
                crate::dock_raster::where_this_slot_is(&drawn.standing, &WhatIsHere::TheComposer)
                    .unwrap_or_else(|| panic!("the premise: the {edge:?} Dock has a composer"));

            let in_the_field: Vec<_> = drawn
                .inked
                .iter()
                .filter(|ink| crate::painted::on_the_frame(ink.area).overlaps(at))
                .collect();
            assert!(
                !in_the_field.is_empty(),
                "the premise: {edge:?} at {scale:?} wrote words in the composer's field"
            );
            for ink in in_the_field {
                assert!(
                    ink.pixels.contains(&field) && !ink.pixels.contains(&the_badges),
                    "{edge:?} at {scale:?}: words in the composer's field at {:?} are written \
                     on another ground than the field's #F5F6F7",
                    ink.area
                );
                asked += 1;
            }
        }
    }
    assert!(asked > 0, "the premise: some words were asked about");
}

#[test]
fn the_hand_stays_and_the_search_icon_yields_to_typing() {
    let strings = alo_strings::Strings::of(
        alo_saying::everything_this_machine_can_say().expect("the vocabulary"),
    );
    let open = &crate::what_the_dock_has_open::NOTHING;
    for scheme in [Scheme::Light, Scheme::Dark] {
        let mut appearance = an_appearance();
        appearance.follow(Following::from(scheme));
        let look = noon_look(&appearance, Direction::LeftToRight);
        for scale in [
            DisplayScale::ONE,
            DisplayScale::of_per_cent(150),
            DisplayScale::of_per_cent(200),
        ] {
            let mut words = crate::the_docks_words::TheDocksWords::said(&strings, open);
            for (case, expected) in [(0, true), (3, true), (1, false), (2, false)] {
                words.wave = case % 3;
                words.in_the_composer.has_the_keyboard = case == 3;
                if case == 1 {
                    words.in_the_composer.typed = words.prompt.clone();
                }
                if case == 2 {
                    words.in_the_composer.typed.clear();
                    words.prompt = words.prompt.repeat(5);
                }
                let dock = Dock::shipped();
                let drawn = crate::dock_raster::picture(
                    &dock,
                    look,
                    (scale.px(1440), scale.px(960)),
                    &[],
                    &[],
                    (open, &words),
                    None,
                    &alo_dock::artwork::NOTHING,
                    &mut crate::WindowControlLabels::new()
                        .expect("bundled faces")
                        .fonts,
                    scale,
                )
                .expect("the dock draws");
                for (width, height, present) in [(40, 30, true), (20, 20, expected)] {
                    let icon = drawn.inked.iter().find(|item| {
                        item.area.size.w == scale.px(width) && item.area.size.h == scale.px(height)
                    });
                    assert_eq!(
                        icon.is_some(),
                        present,
                        "{scheme:?} {scale:?} case {case} width {width}"
                    );
                    let Some(mark) = icon else { continue };
                    let at = crate::painted::on_the_frame(mark.area);
                    if width == 40 {
                        let target =
                            crate::dock_wave::target(&drawn.standing).expect("drop target");
                        assert!(target.contains_rect(at));
                        let field = crate::dock_raster::where_this_slot_is(
                            &drawn.standing,
                            &alo_dock::places::WhatIsHere::TheComposer,
                        )
                        .expect("composer");
                        assert!(field.contains_rect(target));
                        assert!(target.loc.x + target.size.w < field.loc.x + field.size.w);
                    }
                    assert!(
                        mark.pixels
                            .iter()
                            .any(|pixel| Some(pixel) != mark.pixels.first())
                    );
                    assert_eq!(
                        drawn
                            .inked
                            .iter()
                            .filter(|item| crate::painted::on_the_frame(item.area).overlaps(at))
                            .count(),
                        1
                    );
                }
            }
        }
    }
}
