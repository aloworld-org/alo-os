//! Exercise the actual walk interpreter against a guest's observable events.
use super::*;
use crate::a_machine_of_pictures::PicturesAndLines;
use crate::{Frame, Pace, Step, THE_PROVIDER_KEY, keys, walk};
use alo_acting::said_on_the_log::{
    a_card_is_up, a_file_was_opened, alo_in_an_application, the_sheet_asks_for,
};

#[test]
fn the_journey_has_no_skips_and_asks_once_for_an_unshipped_editor() {
    let walk = journey();
    assert_eq!(walk.secrets(), [THE_PROVIDER_KEY]);
    let mut asks = 0;
    for step in walk.steps() {
        assert!(!matches!(
            step,
            Step::OnlyWith(_) | Step::OnlyWithFor { .. } | Step::Section { .. }
        ));
        if let Step::Type(text) = step {
            assert!(keys::typing(text).is_ok(), "{text}");
            if text == ASK {
                asks += 1;
            }
        }
    }
    assert_eq!(asks, 1);
    assert!(!include_str!("../../alo-software/shipped.toml").contains(KATE));
    assert!(alo_software::Catalogue::decided().is_ok_and(|catalogue| {
        catalogue.every().iter().any(|entry| {
            entry.application().identifier() == KATE && entry.source().as_str() == "flathub"
        })
    }));
    assert_eq!(alo_software::INSTALL_APPLICATION, "install_application");
    assert_eq!(
        alo_applications::OPEN_FILE_IN_APPLICATION,
        "open_file_in_application"
    );
}

/// Each key group takes a before frame followed by three settled frames.
fn replay(
    proposed: &str,
    installed: InAnApplication,
    sheet: &str,
    read: InAnApplication,
    reply_first: bool,
) -> (bool, Vec<&'static str>) {
    let frames = (0..4)
        .flat_map(|_| [0, 99, 99, 99])
        .map(|n| Frame::filled(16, 16, [n, n, n]))
        .collect();
    let at = Duration::from_secs;
    let mut machine = PicturesAndLines::showing(frames)
        .saying(
            at(1),
            &application_proposal("install_application", proposed),
        )
        .saying(at(1), &a_card_is_up(0))
        .saying(
            at(6),
            &alo_in_an_application("install_application", KATE, installed),
        )
        .saying(at(7), &the_sheet_asks_for(sheet))
        .saying(
            at(11),
            &application_proposal("open_file_in_application", KATE),
        )
        .saying(at(11), &a_card_is_up(0))
        .saying(at(16), &a_file_was_opened(KATE, Opened::InTheirWindow));
    // Both records arrive in one poll. Only their journal order distinguishes them.
    let reading = alo_in_an_application(READ_WINDOW, KATE, read);
    let reply = "alo-agent: answered in words after 3 step(s)";
    let mut records = [reading.as_str(), reply];
    if reply_first {
        records.reverse();
    }
    for line in records {
        machine = machine.saying(at(17), line);
    }
    let script = in_kate(Walk::named("first task").mark().press(Chord::key("ret")));
    let report = walk(
        &mut machine,
        &script,
        &|_| None,
        Pace {
            hold: Duration::ZERO,
            between: Duration::ZERO,
        },
    );
    (report.passed(), machine.keys_pressed())
}

#[test]
fn both_changes_and_a_readable_window_are_required() {
    use InAnApplication::{Done, NotDone, ReadWithNoText, ReadWithText};
    let (passed, keys) = replay(KATE, Done, KATE, ReadWithText, false);
    assert!(passed, "{keys:?}");
    assert_eq!(keys, ["ret", "tab", "ret", "ret", "tab", "ret"]);
    assert_eq!(
        replay("org.kde.kate.preview", Done, KATE, ReadWithText, false),
        (false, vec!["ret"])
    );
    assert_eq!(
        replay(KATE, NotDone, KATE, ReadWithText, false),
        (false, vec!["ret", "tab", "ret"])
    );
    assert_eq!(
        replay(KATE, Done, "org.kde.ark", ReadWithText, false),
        (false, vec!["ret", "tab", "ret"])
    );
    assert!(!replay(KATE, Done, KATE, ReadWithNoText, false).0);
    // A reply before the read cannot be the answer to what Kate shows.
    assert!(!replay(KATE, Done, KATE, ReadWithText, true).0);
}
