//! The person has a fitted bubble. Only an assistant reply carries a mascot.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "in a test, a panic on a window that will not rasterise is the failure being reported, \
              and a formatted panic names the case it was on"
)]

use alo_tasks::WhoseBlock;
use smithay::utils::Rectangle;

use super::furniture;
use super::tests::a_look;
use crate::display_scale::DisplayScale;
use crate::painted::Inked;
use crate::task_text::{TheWordsInATaskWindow, WhatWasSaid};

/// One thing said, nothing waiting on it.
const fn said(whose: WhoseBlock, words: &'static str) -> WhatWasSaid<'static> {
    WhatWasSaid {
        whose,
        words,
        marks: &[],
        answers: None,
    }
}

/// Leave all furniture text empty to isolate the conversation.
fn drawn(wide: i32, said: &[WhatWasSaid<'_>], scale: DisplayScale) -> Vec<Inked> {
    let words = TheWordsInATaskWindow {
        title: "",
        kind: "",
        status: "",
        status_is: alo_tasks::TheStatus::Complete,
        model: "",
        destination: "",
        draft: "",
        draft_scroll: alo_tasks::TheScroll::at_the_newest(),
        invitation: "",
        scope_note: "",
        files: &[],
        how_many_files: "",
        you: "You",
        alo: "alo",
    };
    let per_cent = i32::from(scale.per_cent());
    furniture(
        Rectangle::new(
            (0, 0).into(),
            (wide * per_cent / 100, 800 * per_cent / 100).into(),
        ),
        a_look(),
        0,
        &words,
        said,
        alo_tasks::TheScroll::at_the_newest(),
        alo_tasks::TheOneButton::Stop,
        false,
        &mut crate::WindowControlLabels::new()
            .expect("the shell's own fonts")
            .fonts,
        scale,
    )
    .expect("the design's size")
    .inked
}

#[test]
fn the_mascot_marks_only_replies_and_short_messages_hug_the_right_edge() {
    let conversation = [
        said(WhoseBlock::ThePersons, "What should we change first?"),
        said(WhoseBlock::Alos, "Start with the opening."),
        said(WhoseBlock::ThePersons, "OK"),
        said(WhoseBlock::Alos, "Here is the draft."),
        said(WhoseBlock::AnAccount, "Reading your documents"),
    ];
    for scale in [
        DisplayScale::ONE,
        DisplayScale::of_per_cent(150),
        DisplayScale::of_per_cent(200),
    ] {
        let mut ink = drawn(840, &conversation, scale);
        ink.sort_by_key(|item| item.area.loc.y);
        let [first, mark, reply, short, again, second, account] = ink.as_slice() else {
            panic!("five messages and two greetings")
        };
        let expected =
            crate::the_docks_own_icons::greeting(scale.px(32), scale.px(24), [255; 3], [38; 3])
                .expect("the dock greeting");
        for (icon, body) in [(mark, reply), (again, second)] {
            assert_eq!(icon.pixels, expected);
            assert_eq!(icon.area.loc.x, body.area.loc.x);
            assert_eq!(body.area.loc.y - icon.area.loc.y, scale.px(32));
        }
        assert!(short.area.loc.x > first.area.loc.x);
        assert!(first.area.loc.x > reply.area.loc.x);
        // Position and width round independently at fractional display scales.
        let right = |ink: &Inked| ink.area.loc.x + ink.area.size.w;
        assert!(right(first).abs_diff(right(short)) <= 1);
        assert_eq!(
            mark.area.loc.y - first.area.loc.y - first.area.size.h,
            scale.px(10 + 24)
        );
        assert_eq!(
            account.area.loc.y - second.area.loc.y - second.area.size.h,
            scale.px(24 + 16)
        );
    }
}

#[test]
fn long_requests_wrap_at_three_quarters_of_the_reading_area() {
    let message = said(
        WhoseBlock::ThePersons,
        "Please review the launch brief and share a summary of the key decisions, owners, milestones, risks, and deadlines that the team should know about before our meeting.",
    );
    for width in [720, 840] {
        let ink = drawn(width, std::slice::from_ref(&message), DisplayScale::ONE);
        let [text] = ink.as_slice() else {
            panic!("one message with no label")
        };
        let inside = width - 2 * (1 + 32);
        assert!(text.area.size.h >= 2 * 24);
        assert!(text.area.size.w + 32 <= inside * 3 / 4);
        assert_eq!(text.area.loc.x + text.area.size.w + 16, width - 33);
    }
}
