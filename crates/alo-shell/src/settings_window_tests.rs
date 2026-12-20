//! Settings, walked on a real machine's files: every section changed through
//! the crate that owns it — byte for byte what that crate writes on its own —
//! and every refusal those crates make, drawn and leaving the files as they
//! were.
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "in a test, a panic on an unexpected None, Err or variant is the failure being reported"
)]

use std::path::{Path, PathBuf};

use super::*;
use crate::settings_page::{APage, ARow, TheKind};
use crate::settings_testing::{
    CountingDoor, Machine, PROVIDER, RECEPTION, a_persons_machine, bytes, doors, noon, words,
};
use alo_capability::Grants;
use alo_changing::{Changing, Gone, Row, Stood, Unpaired};
use alo_choosing::{Choosing, MayUseAnother, Picked};
use alo_granted::Listing;
use alo_shortcuts::Modifier;
use alo_strings::Filling;

use crate::a_folder_is_picked_in_settings::PickingRow;
use crate::how_long_a_grant_lasts::HowLong;
use crate::settings_granted::SettingsGave;

/// A key that means `key` and makes no chord.
pub(super) fn key(key: SettingsKey) -> SettingsPress {
    SettingsPress {
        key,
        chord: None,
        filling: crate::a_key_fills_in_a_provider::FillingInKey::Nothing,
    }
}

/// A press that is the chord `held` + `pressed` and means nothing to the list.
fn chord(held: Modifiers, pressed: Key) -> SettingsPress {
    SettingsPress {
        key: SettingsKey::Nothing,
        chord: Some((held, pressed)),
        filling: crate::a_key_fills_in_a_provider::FillingInKey::Nothing,
    }
}

/// Move the focus to `row`, the way a person does: the page it is on chosen
/// in the side column, into the page, and down from its first row.
pub(super) fn focus_on(
    window: &mut SettingsWindow,
    row: &SettingsRow,
    strings: &Strings,
    door: &CountingDoor,
) {
    // A list left open from before is closed first, as a person would.
    if window.open().is_some_and(|open| open.picker.is_some()) {
        window.pressed(key(SettingsKey::Close), doors(strings, door));
    }
    // **A region or a time zone is in the list its row opens**: that row,
    // Enter, and down the list from its top.
    let opens = match row {
        SettingsRow::WrittenAs(_) => Some(SettingsPicker::Region),
        SettingsRow::TimeZone(_) => Some(SettingsPicker::TimeZone),
        _ => None,
    };
    if let Some(which) = opens {
        focus_on(window, &SettingsRow::OpenThePicker(which), strings, door);
        window.pressed(key(SettingsKey::Choose), doors(strings, door));
        window.pressed(key(SettingsKey::First), doors(strings, door));
        for _ in 0..1024 {
            if window.focused(noon()).as_ref() == Some(row) {
                return;
            }
            window.pressed(key(SettingsKey::Next), doors(strings, door));
        }
        panic!("{row:?} is not in its list");
    }
    let page = SettingsCategory::of(row.section());
    // Out of the page, if the keyboard is in one, and to the first category.
    for _ in 0..64 {
        if !window.is_in_the_page() {
            break;
        }
        window.pressed(key(SettingsKey::PreviousSection), doors(strings, door));
    }
    window.pressed(key(SettingsKey::First), doors(strings, door));
    for _ in 0..SettingsCategory::ALL.len() {
        if window.category() == Some(page) {
            break;
        }
        window.pressed(key(SettingsKey::Next), doors(strings, door));
    }
    window.pressed(key(SettingsKey::NextSection), doors(strings, door));
    // **Enough for every region**, which since 2026-10-28 is a section of 251
    // rows.
    for _ in 0..1024 {
        if window.focused(noon()).as_ref() == Some(row) {
            return;
        }
        window.pressed(key(SettingsKey::Next), doors(strings, door));
    }
    panic!("{row:?} is not a row: {:?}", window.rows(noon()));
}

/// Every row every page draws, page by page, as `crate::settings_page` lays
/// them out — the second reader of the question `Open::rows` answers.
fn drawn_rows(window: &SettingsWindow) -> Vec<SettingsRow> {
    let open = window.open().unwrap();
    SettingsCategory::ALL
        .into_iter()
        .flat_map(|category| {
            crate::settings_page::the_page(open, category, &words(), noon()).rows()
        })
        .collect()
}

/// Focus `row` and press Enter on it.
pub(super) fn chosen(
    window: &mut SettingsWindow,
    row: &SettingsRow,
    strings: &Strings,
    door: &CountingDoor,
) -> Option<SettingsDid> {
    focus_on(window, row, strings, door);
    window.pressed(key(SettingsKey::Choose), doors(strings, door))
}

/// A folder of the test's own, for what a crate writes on its own.
fn a_twin() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

/// The page `category` draws, as the window holds it at `at`.
fn the_page_at(
    window: &SettingsWindow,
    category: SettingsCategory,
    strings: &Strings,
    at: std::time::SystemTime,
) -> APage {
    crate::settings_page::the_page(window.open().unwrap(), category, strings, at)
}

/// Every row a page draws, in reading order.
fn rows_drawn(page: &APage) -> Vec<&ARow> {
    page.blocks
        .iter()
        .flat_map(|block| match block {
            crate::settings_page::ABlock::Section(section) => section.rows.iter().collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// Every sentence Settings draws above its rows, on every page.
pub(super) fn said(window: &SettingsWindow) -> Vec<String> {
    SettingsCategory::ALL
        .into_iter()
        .flat_map(|category| the_page_at(window, category, &words(), noon()).blocks)
        .filter_map(|block| match block {
            crate::settings_page::ABlock::Said(it) => Some(it),
            _ => None,
        })
        .collect()
}

/// The grant's row and the pairing's row, as Settings lists them.
fn the_two_rows(window: &SettingsWindow) -> (SettingsRow, SettingsRow) {
    let granted: Vec<SettingsRow> = window
        .rows(noon())
        .into_iter()
        .filter(|row| row.section() == SettingsSection::Granted)
        // **The row that opens the picker is in this section and is not one of
        // the list's rows.** This helper is about the grant and the pairing —
        // what the one list holds and how both are revoked — and the row that
        // gives alo a folder sits above them making neither claim.
        // So is the row that opens the record, since 2026-10-27, for the same
        // reason. And the row that gives alo an application, since 2026-11-15.
        .filter(|row| {
            !matches!(
                row,
                SettingsRow::GrantAFolder
                    | SettingsRow::GrantAnApplication
                    | SettingsRow::SeeWhatAloDid
            )
        })
        .collect();
    assert_eq!(granted.len(), 2, "{granted:?}");
    (granted[0].clone(), granted[1].clone())
}

/// A copy of a machine file in a folder of the test's own, mode and all.
fn copied(at: &Path, into: &Path) -> PathBuf {
    let copy = into.join(at.file_name().unwrap());
    std::fs::copy(at, &copy).unwrap();
    copy
}

/// **Every setting the machine has is in one window**, in the order drawn:
/// the ways to answer questions this person's settings hold, the five accents,
/// the four edges, every shortcut, and the grant and the pairing in one list —
/// and the rows a person acts on are exactly the rows drawn.
#[test]
fn every_setting_the_machine_has_is_in_one_window() {
    let machine = a_persons_machine("one-window");
    let mut window = machine.opened();
    window.the_applications_are(crate::settings_testing::a_browser_and_a_mail_app());
    let rows = window.rows(noon());

    let answers: Vec<&SettingsRow> = rows
        .iter()
        .filter(|row| row.section() == SettingsSection::Answering)
        .collect();
    let provider = SettingsChoice::Provider {
        provider: PROVIDER.to_owned(),
        model: "harbour-small".to_owned(),
    };
    let said_where = window
        .open()
        .unwrap()
        .answering
        .the_provider(PROVIDER)
        .is_some_and(|it| matches!(it.region, alo_models::Region::Declared(_)));
    let mut expected = vec![
        // **All four ways, each a choice of its own**, as the redesign of
        // 2026-10-31 draws them — the one on this machine with nothing under
        // it, because this person brought no weights.
        SettingsRow::Way(Offered::OnThisMachine),
        SettingsRow::Way(Offered::OnAMachineOnThisNetwork),
        SettingsRow::Answer(SettingsChoice::Paired(RECEPTION.to_owned())),
        SettingsRow::Way(Offered::FromAProvider),
        SettingsRow::Answer(provider),
    ];
    if !said_where {
        expected.push(SettingsRow::SayWhereItRuns(PROVIDER.to_owned()));
    }
    expected.extend([
        // **alo's own service inside the providers, with no exemption**, and
        // then the row that adds another — always offered, because it is how
        // the list of ways gets longer.
        SettingsRow::AlosOwnService,
        SettingsRow::AddAProvider,
        SettingsRow::Answer(SettingsChoice::NotAtAll),
        // **Beneath the four**, and only because this person chose a
        // provider: *Unless the person says otherwise, in Settings*.
        SettingsRow::UsingAnother,
    ]);
    assert_eq!(answers, expected.iter().collect::<Vec<_>>());
    // **Light and dark, then the accents**, the Look section as `551:280`
    // draws it.
    let accents: Vec<SettingsRow> = LightOrDark::ALL
        .into_iter()
        .map(SettingsRow::LightOrDark)
        .chain(Accent::ALL.into_iter().map(SettingsRow::Accent))
        // **Then the titles switch**, under *Windows*.
        .chain(std::iter::once(SettingsRow::WindowControls))
        // **Then where a new window goes when there is no room**, gliding
        // first because it is how this computer comes.
        .chain(
            alo_appearance::WhenThereIsNoRoom::ALL
                .into_iter()
                .map(SettingsRow::WhenThereIsNoRoom),
        )
        .collect();
    // **The Dock's four edges, then what it does when a window needs the
    // room**: where it sits is chosen in Settings again (`docs/features.md`).
    let edges: Vec<SettingsRow> = alo_dock::Edge::EVERY
        .into_iter()
        .map(SettingsRow::Edge)
        .chain(Hiding::ALL.into_iter().map(SettingsRow::Hiding))
        .collect();
    let actions: Vec<SettingsRow> = Action::ALL
        .iter()
        .copied()
        .map(SettingsRow::Shortcut)
        .collect();
    let in_section = |section| -> Vec<SettingsRow> {
        rows.iter()
            .filter(|row| row.section() == section)
            .cloned()
            .collect()
    };
    assert_eq!(in_section(SettingsSection::Appearance), accents);
    assert_eq!(in_section(SettingsSection::Dock), edges);
    // **The browser, then the mail application**, each an installed handler
    // of its kind of link (frame `25:2`).
    assert_eq!(
        in_section(SettingsSection::DefaultApps),
        [
            SettingsRow::DefaultFor(
                alo_applications::LinkKind::Web,
                "org.mozilla.firefox".to_owned()
            ),
            SettingsRow::DefaultFor(
                alo_applications::LinkKind::Mail,
                "org.mozilla.Thunderbird".to_owned()
            ),
        ]
    );
    assert_eq!(in_section(SettingsSection::Shortcuts), actions);
    let (grant, pairing) = the_two_rows(&window);
    assert!(matches!(grant, SettingsRow::Granted(Row::Grant(_))));
    assert!(matches!(pairing, SettingsRow::Granted(Row::Pairing(_))));

    // **Page by page, in the side column's order.**
    let mut sorted = rows.clone();
    sorted.sort_by_key(|row| SettingsCategory::of(row.section()));
    assert_eq!(sorted, rows, "the pages are not in the order drawn");

    assert_eq!(
        drawn_rows(&window),
        rows,
        "a row is acted on that is not drawn, or drawn and not acted on"
    );

    // What the settings are now is what is marked, and nothing is chosen that
    // the person did not choose.
    let open = window.open().unwrap();
    let chosen: Vec<SettingsRow> = SettingsCategory::ALL
        .into_iter()
        .flat_map(|category| {
            crate::settings_page::the_page(open, category, &words(), noon()).blocks
        })
        .filter_map(|block| match block {
            crate::settings_page::ABlock::Section(section) => Some(section.rows),
            crate::settings_page::ABlock::Said(_) | crate::settings_page::ABlock::AnAction(_) => {
                None
            }
        })
        .flatten()
        .flat_map(|row| {
            let marked = matches!(
                row.kind,
                crate::settings_page::TheKind::AChoice { chosen: true }
                    | crate::settings_page::TheKind::ANestedChoice { chosen: true }
                    | crate::settings_page::TheKind::ASwitch(crate::settings_page::SwitchIs::On)
            );
            let mut them: Vec<SettingsRow> =
                row.row.clone().filter(|_| marked).into_iter().collect();
            them.extend(
                row.parts
                    .iter()
                    .filter(|part| part.chosen)
                    .map(|part| part.row.clone()),
            );
            them
        })
        .collect();
    assert_eq!(
        chosen,
        [
            SettingsRow::Way(Offered::FromAProvider),
            SettingsRow::Answer(SettingsChoice::Provider {
                provider: PROVIDER.to_owned(),
                model: "harbour-small".to_owned(),
            }),
            // alo works in its own copy where an application has one and in
            // the person's window where it has none, as a machine arrives
            // (ADR 0143, the owner's decision of 2026-11-16).
            SettingsRow::WhereAloWorks(
                alo_capability::AloInApplications::InItsOwnCopyOrTheirWindow
            ),
            // No one reads the pictures alo would take, as a machine arrives
            // (ADR 0147 §4, the owner's answer of 2026-11-17).
            SettingsRow::WhoReadsPictures(alo_capability::WhoReadsPictures::NoOne),
            SettingsRow::LightOrDark(LightOrDark::of(Appearance::shipped().following())),
            SettingsRow::Accent(Appearance::shipped().accent()),
            SettingsRow::WindowControls,
            // A new window with no room glides to empty space, as it ships.
            SettingsRow::WhenThereIsNoRoom(alo_appearance::WhenThereIsNoRoom::GlideToEmptySpace),
            SettingsRow::Edge(Dock::shipped().edge()),
            SettingsRow::Hiding(Dock::shipped().hiding()),
            // **What opens each kind of link now**, ringed though the person
            // has chosen nothing: the only installed handler of each is what
            // a link opens in, and the ring says so rather than nothing.
            SettingsRow::DefaultFor(
                alo_applications::LinkKind::Web,
                "org.mozilla.firefox".to_owned()
            ),
            SettingsRow::DefaultFor(
                alo_applications::LinkKind::Mail,
                "org.mozilla.Thunderbird".to_owned()
            ),
            // **The region and the time zone are not marked on a page**: each
            // is chosen in its list, and the list opens on what the file says
            // — for nobody having chosen a region, the language's own way.
            // `the_country_is_chosen_from_a_list_that_typing_narrows` holds
            // that.
            // The pointer is the size it ships at.
            SettingsRow::PointerSize(PointerSize::Default),
            // And the arrow it ships as.
            SettingsRow::PointerShape(alo_appearance::PointerShape::Kite),
            // And the colour it ships in.
            SettingsRow::PointerColour(alo_appearance::PointerColour::Navy),
            // **And applications describe themselves**: the one switch on as a
            // machine comes, the owner's decision of 2026-11-11.
            SettingsRow::AppsDescribeThemselves,
        ]
    );
}

/// **No choice the old window offered is dropped by the redesign** — law 5,
/// and the owner's condition of 2026-10-31: *every row in today's Settings
/// must appear in the new design.*
///
/// Today's choices are enumerated here **as the one-list window offered them
/// before the redesign**, by kind, from the crates that own each: every way to
/// answer the person's settings hold, adding a provider, whether alo may use
/// another, every accent, every way of writing dates, every time zone, both
/// things the Dock may do, every shortcut, both terminal rows, the three
/// levels of running code, seeing what alo did, giving alo a folder, and every
/// grant and pairing. **Each is then found on a page, by the keyboard**: the
/// page chosen in the side column and the row reached by Down. A row that the
/// redesign left off a page fails here by name.
///
/// The two answers to *may alo use another* became one switch, so they are
/// one row now — and pressing it twice writes each answer, which
/// `using_another_changes_nothing_alo_choosing_would_not` holds.
#[test]
fn no_choice_the_old_window_offered_is_dropped() {
    let machine = a_persons_machine("nothing-dropped");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    window.the_applications_are(crate::settings_testing::a_browser_and_a_mail_app());
    let open = window.open().unwrap();
    let pairings = open.pairings();
    let mut before: Vec<SettingsRow> = Vec::new();
    for (_, choices) in open.answering.offered(&pairings, noon()) {
        before.extend(choices.into_iter().map(SettingsRow::Answer));
    }
    before.push(SettingsRow::AddAProvider);
    before.push(SettingsRow::UsingAnother);
    before.extend(Accent::ALL.into_iter().map(SettingsRow::Accent));
    before.extend(
        open.formats
            .choices()
            .into_iter()
            .map(SettingsRow::WrittenAs),
    );
    before.extend(
        open.time_zone
            .choices()
            .into_iter()
            .map(SettingsRow::TimeZone),
    );
    before.extend(Hiding::ALL.into_iter().map(SettingsRow::Hiding));
    before.extend(
        open.shortcuts
            .drawn()
            .bindings()
            .map(|binding| SettingsRow::Shortcut(binding.action)),
    );
    if open.shell_integration.offers_a_row() {
        before.push(SettingsRow::ShellIntegration);
    }
    if open.a_place_to_return_to.offers_a_row() {
        before.push(SettingsRow::APlaceToReturnTo);
    }
    before.push(SettingsRow::ActWithoutAsking);
    before.push(SettingsRow::AloUsesATerminal);
    before.extend(
        alo_capability::HowCodeRuns::ALL
            .into_iter()
            .map(SettingsRow::HowCodeRuns),
    );
    before.push(SettingsRow::SeeWhatAloDid);
    if open.granted.a_folder_can_be_given() {
        before.push(SettingsRow::GrantAFolder);
    }
    // **Giving alo an application** (ADR 0143 Q10), added 2026-11-15: this
    // machine was told of a browser and a mail application, so it is offered.
    assert!(open.granted.an_application_can_be_given(), "the control");
    before.push(SettingsRow::GrantAnApplication);
    before.extend(
        open.granted
            .rows(noon())
            .into_iter()
            .map(SettingsRow::Granted),
    );
    // **Where alo works in an application** (ADR 0143 Q6), added 2026-11-10.
    before.extend(
        alo_capability::AloInApplications::ALL
            .into_iter()
            .map(SettingsRow::WhereAloWorks),
    );
    // **Whether applications describe themselves**, added 2026-11-11: on as a
    // machine comes, so it is a row a person must always be able to reach.
    before.push(SettingsRow::AppsDescribeThemselves);
    // **Whether alo works fully inside apps like VSCodium**, added 2026-11-12:
    // off as a machine comes, and a choice the person must be able to reach.
    before.push(SettingsRow::AloWorksFullyInsideApps);
    // **Whether the screen reader runs**, added 2026-11-12 (ADR 0151): off as a
    // machine comes, and the one switch a person who needs it must reach.
    before.push(SettingsRow::ScreenReader);
    // **Every installed browser and mail application**, added 2026-11-12 with
    // the Default apps page.
    before.extend(open.default_apps.rows());
    assert_eq!(
        open.default_apps.rows().len(),
        2,
        "the control: the machine has a browser and a mail application"
    );
    assert!(
        before.len() > 30,
        "the control: today's window had dozens of choices on this machine"
    );

    let drawn = drawn_rows(&window);
    for row in before {
        // **A region and a time zone are rows of the list their page opens.**
        let in_a_list = matches!(row, SettingsRow::WrittenAs(_) | SettingsRow::TimeZone(_));
        assert!(
            in_a_list || drawn.contains(&row),
            "{row:?} is not on any page"
        );
        focus_on(&mut window, &row, &strings, &door);
        assert_eq!(window.focused(noon()), Some(row));
    }
}

/// **A way to answer questions with nothing under it is drawn, and choosing it
/// says why and changes nothing**: with no provider, no brought weights and no
/// pairing, the four ways are drawn as the redesign draws them, *not at all*
/// is the one answer that can be written, and Enter on any of the other three
/// writes nothing and says in words why there is nothing there.
///
/// **This was *absent rather than disabled* until 2026-10-31**, when the
/// owner's redesign drew the four always. The honesty is the same by another
/// road: nothing is offered that does nothing silently.
#[test]
fn a_way_with_nothing_under_it_says_why_and_changes_nothing() {
    let strings = words();
    let door = CountingDoor::revoking();
    let held = a_twin();
    let home = held.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let var = held.path().join("var");
    std::fs::create_dir_all(&var).unwrap();
    let places = SettingsPlaces::of(
        None,
        Some(home.as_os_str()),
        None,
        &var.join("grants"),
        &var.join("pairings"),
        &var.join("agentd.sock"),
        &var.join("how-code-runs.toml"),
        Some("alo"),
    );
    let mut window = SettingsWindow::closed();
    window.opened_by_hand(&places, noon());
    assert_eq!(
        window.rows_on_the_page(noon()),
        [
            SettingsRow::Way(Offered::OnThisMachine),
            SettingsRow::Way(Offered::OnAMachineOnThisNetwork),
            SettingsRow::Way(Offered::FromAProvider),
            SettingsRow::AlosOwnService,
            SettingsRow::AddAProvider,
            SettingsRow::Answer(SettingsChoice::NotAtAll),
        ]
    );
    let settings = places.choosing().unwrap().to_owned();
    let before = bytes(&settings);
    for (way, why) in [
        (
            Offered::OnThisMachine,
            crate::the_settings_words::NO_MODEL_HERE_YET,
        ),
        (
            Offered::OnAMachineOnThisNetwork,
            crate::the_settings_words::NOTHING_PAIRED_YET,
        ),
        (
            Offered::FromAProvider,
            crate::the_settings_words::NO_PROVIDER_YET,
        ),
    ] {
        assert_eq!(
            chosen(&mut window, &SettingsRow::Way(way), &strings, &door),
            Some(SettingsDid::Answered(SettingsAnswered::NothingChanged))
        );
        let told = strings.say(&why.key(), &Filling::nothing()).into_text();
        assert!(
            said(&window).contains(&told),
            "{way:?}: {:?}",
            said(&window)
        );
        assert_eq!(bytes(&settings), before, "{way:?} wrote the settings");
    }
    // **alo's own service says it is not here yet**, and writes nothing.
    assert_eq!(
        chosen(&mut window, &SettingsRow::AlosOwnService, &strings, &door),
        Some(SettingsDid::Answered(SettingsAnswered::NothingChanged))
    );
    let not_yet = strings
        .say(
            &crate::the_settings_words::NOT_ON_THIS_COMPUTER_YET.key(),
            &Filling::nothing(),
        )
        .into_text();
    assert!(said(&window).contains(&not_yet));
    assert_eq!(bytes(&settings), before);
}

/// **On a fresh machine the one answer that can be written is *not at all***,
/// nothing is marked, and nothing granted is a sentence with the way in under
/// it rather than an empty list.
#[test]
fn a_fresh_machine_can_answer_only_not_at_all_and_is_offered_the_way_in() {
    let held = a_twin();
    let home = held.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let var = held.path().join("var");
    std::fs::create_dir_all(&var).unwrap();
    let places = SettingsPlaces::of(
        None,
        Some(home.as_os_str()),
        None,
        &var.join("grants"),
        &var.join("pairings"),
        &var.join("agentd.sock"),
        &var.join("how-code-runs.toml"),
        Some("alo"),
    );
    let mut window = SettingsWindow::closed();
    let opened = window.opened_by_hand(&places, noon());
    assert!(opened.not_remembered.is_empty());

    let page = the_page_at(&window, SettingsCategory::AloAndAi, &words(), noon());
    let rows = rows_drawn(&page);
    // **The one answer that is a choice on its own is *not at all*.** Since
    // the redesign of 2026-10-31 the four ways are drawn whatever the person
    // has, as the design draws them, and the other three are chosen by what is
    // under them — here, nothing. `docs/design/the-settings-window.md` asks the
    // owner whether that is meant. `Add a provider` is the road to something
    // under a way, which is the whole reason it is always offered: a fresh
    // machine could otherwise be told only *not at all*.
    let answers: Vec<_> = rows
        .iter()
        .filter(|row| matches!(row.row, Some(SettingsRow::Answer(_))))
        .collect();
    assert_eq!(answers.len(), 1, "{rows:#?}");
    assert_eq!(
        answers[0].row,
        Some(SettingsRow::Answer(SettingsChoice::NotAtAll))
    );
    let heads = rows
        .iter()
        .filter(|row| {
            matches!(
                row.row,
                Some(SettingsRow::Way(_) | SettingsRow::Answer(SettingsChoice::NotAtAll))
            )
        })
        .count();
    assert_eq!(heads, 4, "the four ways, each drawn: {rows:#?}");
    assert!(
        rows.iter()
            .any(|row| row.row == Some(SettingsRow::AddAProvider)),
        "and the one row always offered is here: {rows:#?}"
    );
    assert_eq!(
        answers[0].kind,
        TheKind::AChoice { chosen: false },
        "nobody has answered, so nothing is chosen"
    );

    // And nothing granted is a sentence, not an empty list.
    let granted = the_page_at(
        &window,
        SettingsCategory::FoldersAloCanUse,
        &words(),
        noon(),
    );
    // **The one row here is the way in, and it is the whole point of it.**
    // This asserted an empty list until 2026-10-24, when it was true and was
    // the fault: a person on a machine with nothing granted was shown a
    // sentence saying so and *no way to grant anything*, which is why every
    // file verb on every alo machine was refused forever. The row that gives
    // alo a folder is drawn exactly when there is nothing granted as well as
    // when there is something — a door that opened once you were through it
    // would be no door at all.
    assert_eq!(
        granted.rows(),
        // And the record's row under it since 2026-10-27, which is offered
        // whether or not anything is granted: the record answers *what
        // happened*, and a machine with nothing granted now may have done
        // things under a grant since taken back.
        // And where alo works in an application since 2026-11-10, which
        // needs nothing granted either — three answers since 2026-11-16.
        [
            SettingsRow::GrantAFolder,
            SettingsRow::SeeWhatAloDid,
            SettingsRow::WhereAloWorks(
                alo_capability::AloInApplications::InItsOwnCopyOrTheirWindow
            ),
            SettingsRow::WhereAloWorks(alo_capability::AloInApplications::InItsOwnCopy),
            SettingsRow::WhereAloWorks(alo_capability::AloInApplications::InTheirWindow),
        ],
        "{:?}",
        granted.blocks
    );
    assert_eq!(
        granted
            .blocks
            .iter()
            .filter_map(|block| match block {
                crate::settings_page::ABlock::Said(it) => Some(it.clone()),
                _ => None,
            })
            .collect::<Vec<_>>(),
        [Listing::of(&Grants::default(), noon())
            .said(&words())
            .unwrap()
            .into_text()]
    );
}

/// **Appearance changes nothing `alo-appearance` would not**: choosing an
/// accent writes exactly the file its keeper writes for that change on its
/// own, and Settings then holds what a sign-in reads back from it.
#[test]
fn appearance_changes_nothing_its_crate_would_not() {
    let machine = a_persons_machine("appearance");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.kept(alo_appearance::keeping::THE_FILE);
    assert_eq!(bytes(&at), None, "opening Settings wrote appearance");

    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::Accent(Accent::Moss),
            &strings,
            &door
        ),
        Some(SettingsDid::Kept(
            SettingsSection::Appearance,
            SettingsKept::Written
        ))
    );

    let twin = a_twin();
    let mut expected = Appearance::shipped();
    expected.set_accent(Accent::Moss);
    let twin_at = twin.path().join(alo_appearance::keeping::THE_FILE);
    alo_appearance::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));
    assert_eq!(window.appearance(), Some(&expected));
    assert_eq!(alo_appearance::keeping::at_sign_in(&at), (expected, None));
    assert_eq!(
        door.knocks.get(),
        0,
        "a change of accent knocked on the daemon"
    );
}

/// **The screen reader turns on and off and is kept in the person's
/// `access.toml`**, off as this computer comes, with the rest of the file kept
/// as it was — and what the desktop answered is said under the switch, kept
/// while Settings is closed and gone once the reader does what it was asked
/// (ADR 0151).
#[test]
fn the_screen_reader_turns_on_and_off_and_says_what_went_wrong() {
    use alo_access::Setting;
    let machine = a_persons_machine("screen-reader");
    let at = machine.kept(alo_access::keeping::THE_FILE);
    let mut before = alo_access::TurnedOn::nothing();
    before.turn_on(Setting::ReducedMotion);
    let folder = at.parent().unwrap().to_path_buf();
    std::fs::create_dir_all(&folder).unwrap();
    alo_access::keeping::keep(&folder, &before).unwrap();
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    // **A start that failed, said while the page is open.**
    let sentence = crate::TheScreenReaderAnswered::DidNotStart.said(&strings);
    assert!(sentence.is_some(), "the control: a failure says something");
    window.the_screen_reader_answered(sentence.clone());
    assert_eq!(window.open().unwrap().the_screen_reader, sentence);
    assert_eq!(
        window.screen_reader_is_on(),
        Some(false),
        "the screen reader is not off as this computer comes"
    );
    for expected in [true, false] {
        assert_eq!(
            chosen(&mut window, &SettingsRow::ScreenReader, &strings, &door),
            Some(SettingsDid::Kept(
                SettingsSection::Accessibility,
                SettingsKept::Written
            ))
        );
        assert_eq!(window.screen_reader_is_on(), Some(expected));
        let read_back = alo_access::keeping::read(&folder).unwrap();
        assert_eq!(
            read_back.has(Setting::ScreenReader),
            expected,
            "what sign-in reads"
        );
        assert!(
            read_back.has(Setting::ReducedMotion),
            "the rest of the file was lost"
        );
    }
    // **A reader that did what it was asked clears the sentence.**
    window.the_screen_reader_answered(crate::TheScreenReaderAnswered::Stopped.said(&strings));
    assert_eq!(window.open().unwrap().the_screen_reader, None);
    assert_eq!(
        door.knocks.get(),
        0,
        "a screen reader switch knocked on the daemon"
    );
}

/// **What the desktop answered is kept while Settings is closed**, and is on
/// the page when it opens.
#[test]
fn a_failure_while_settings_was_closed_is_said_when_it_opens() {
    let machine = a_persons_machine("screen-reader-closed");
    let strings = words();
    let mut window = SettingsWindow::closed();
    let sentence = crate::TheScreenReaderAnswered::NotOnThisComputer.said(&strings);
    assert!(sentence.is_some(), "the control: a failure says something");
    window.the_screen_reader_answered(sentence.clone());
    let _ = window.opened_by_hand(&machine.places, noon());
    assert_eq!(window.open().unwrap().the_screen_reader, sentence);
}

/// **Reduced motion turns on and off and is kept in the person's
/// `access.toml`**, off as this computer comes, and whatever else the file
/// holds is kept as it was.
#[test]
fn reduced_motion_turns_on_and_off_and_keeps_the_rest_of_the_file() {
    use alo_access::Setting;
    let machine = a_persons_machine("reduced-motion");
    let at = machine.kept(alo_access::keeping::THE_FILE);
    // Something the person turned on some other way, which must survive.
    let mut before = alo_access::TurnedOn::nothing();
    before.turn_on(Setting::HighContrast);
    let folder = at.parent().unwrap().to_path_buf();
    std::fs::create_dir_all(&folder).unwrap();
    alo_access::keeping::keep(&folder, &before).unwrap();
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    assert_eq!(
        window.motion_is_reduced(),
        Some(false),
        "reduced motion is not off as this computer comes"
    );
    for expected in [true, false] {
        assert_eq!(
            chosen(&mut window, &SettingsRow::ReducedMotion, &strings, &door),
            Some(SettingsDid::Kept(
                SettingsSection::Accessibility,
                SettingsKept::Written
            ))
        );
        assert_eq!(window.motion_is_reduced(), Some(expected));
        let read_back = alo_access::keeping::read(&folder).unwrap();
        assert!(
            at.exists(),
            "it was not kept in access.toml, where sign-in reads it"
        );
        assert_eq!(
            read_back.has(Setting::ReducedMotion),
            expected,
            "what sign-in reads"
        );
        assert!(
            read_back.has(Setting::HighContrast),
            "the rest of the file was lost"
        );
    }
    assert_eq!(
        door.knocks.get(),
        0,
        "a motion switch knocked on the daemon"
    );
}

/// **Apps describe themselves until the person turns it off**, and each answer
/// is kept in their `access.toml` where the desktop reads it at the next
/// start, with the rest of the file kept as it was; the switch says what it
/// costs and when a change arrives.
#[test]
fn apps_describe_themselves_is_on_and_turns_off_and_back() {
    use alo_access::Setting;
    let machine = a_persons_machine("apps-describe");
    let at = machine.kept(alo_access::keeping::THE_FILE);
    let mut before = alo_access::TurnedOn::nothing();
    before.turn_on(Setting::ReducedMotion);
    let folder = at.parent().unwrap().to_path_buf();
    std::fs::create_dir_all(&folder).unwrap();
    alo_access::keeping::keep(&folder, &before).unwrap();
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    assert_eq!(
        window.apps_describe_themselves(),
        Some(true),
        "applications do not describe themselves as this computer comes"
    );
    assert!(
        window
            .rows(std::time::SystemTime::now())
            .contains(&SettingsRow::AppsDescribeThemselves),
        "the switch is not offered"
    );
    for expected in [false, true] {
        assert_eq!(
            chosen(
                &mut window,
                &SettingsRow::AppsDescribeThemselves,
                &strings,
                &door
            ),
            Some(SettingsDid::Kept(
                SettingsSection::Accessibility,
                SettingsKept::Written
            ))
        );
        assert_eq!(window.apps_describe_themselves(), Some(expected));
        let read_back = alo_access::keeping::read(&folder).unwrap();
        assert_eq!(
            read_back.apps_describe_themselves(),
            expected,
            "what the desktop reads at the next start"
        );
        assert!(read_back.chose_whether_apps_describe_themselves());
        assert!(
            read_back.has(Setting::ReducedMotion),
            "the rest of the file was lost"
        );
    }
    assert_eq!(door.knocks.get(), 0, "the switch knocked on the daemon");
}

/// **The switch says what it does, what it costs, and when a change arrives**
/// — the owner's words of 2026-11-11, *with its cost in plain words*.
#[test]
fn apps_describe_themselves_says_its_cost() {
    use crate::the_settings_words as w;
    assert_eq!(
        w::APPS_DESCRIBE_THEMSELVES.says(),
        "Apps describe themselves to alo and screen readers"
    );
    let is = w::APPS_DESCRIBE_THEMSELVES_IS.says();
    assert!(
        is.contains("a little more memory and processor time"),
        "{is}"
    );
    assert!(is.contains("Off,"), "turning it off is not said: {is}");
    let later = w::APPS_DESCRIBE_THEMSELVES_LATER.says();
    assert!(later.contains("already open"), "{later}");
}

/// **alo works fully inside apps like VSCodium only once the person turns it
/// on** — off as this computer comes, the owner's decision of 2026-11-12 — and
/// each answer is kept in their `access.toml`, where the desktop reads it at
/// the next start, without touching the other switch or the rest of the file.
#[test]
fn alo_works_fully_inside_apps_is_off_and_turns_on_and_back() {
    use alo_access::Setting;
    let machine = a_persons_machine("alo-works-fully");
    let at = machine.kept(alo_access::keeping::THE_FILE);
    let mut before = alo_access::TurnedOn::nothing();
    before.turn_on(Setting::ReducedMotion);
    let folder = at.parent().unwrap().to_path_buf();
    std::fs::create_dir_all(&folder).unwrap();
    alo_access::keeping::keep(&folder, &before).unwrap();
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    assert_eq!(
        window.alo_works_fully_inside_apps(),
        Some(false),
        "alo works fully inside apps as this computer comes"
    );
    assert!(
        window
            .rows(std::time::SystemTime::now())
            .contains(&SettingsRow::AloWorksFullyInsideApps),
        "the switch is not offered"
    );
    for expected in [true, false] {
        assert_eq!(
            chosen(
                &mut window,
                &SettingsRow::AloWorksFullyInsideApps,
                &strings,
                &door
            ),
            Some(SettingsDid::Kept(
                SettingsSection::Accessibility,
                SettingsKept::Written
            ))
        );
        assert_eq!(window.alo_works_fully_inside_apps(), Some(expected));
        let read_back = alo_access::keeping::read(&folder).unwrap();
        assert_eq!(
            read_back.alo_works_fully_inside_apps(),
            expected,
            "what the desktop reads at the next start"
        );
        assert!(
            read_back.apps_describe_themselves(),
            "it turned the other switch off"
        );
        assert!(
            !read_back.chose_whether_apps_describe_themselves(),
            "it answered the other switch for the person"
        );
        assert!(
            read_back.has(Setting::ReducedMotion),
            "the rest of the file was lost"
        );
    }
    assert_eq!(door.knocks.get(), 0, "the switch knocked on the daemon");
}

/// **The switch says what it does and what it changes in those apps** — the
/// owner's words of 2026-11-12, *its cost in plain words*: their editor goes
/// into screen reader mode and behaves differently.
#[test]
fn alo_works_fully_inside_apps_says_its_cost() {
    use crate::the_settings_words as w;
    assert_eq!(
        w::ALO_WORKS_FULLY_INSIDE_APPS.says(),
        "Let alo work fully inside apps like VSCodium"
    );
    let is = w::ALO_WORKS_FULLY_INSIDE_APPS_IS.says();
    assert!(is.contains("screen reader mode"), "{is}");
    assert!(is.contains("behaves differently"), "{is}");
    assert!(is.contains("Off,"), "being off is not said: {is}");
}

/// **A broken `access.toml` is said and never written over** by the switch.
#[test]
fn a_broken_access_file_is_said_and_not_written_over() {
    let machine = a_persons_machine("access-broken");
    let at = machine.kept(alo_access::keeping::THE_FILE);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, "this is not = [ settings").unwrap();
    let window = machine.opened();
    let open = window.open().unwrap();
    assert!(
        open.access.not_read().is_some(),
        "a broken file read as nothing changed"
    );
    assert!(
        !window
            .rows(std::time::SystemTime::now())
            .contains(&SettingsRow::ReducedMotion),
        "the switch is offered over a file that did not read"
    );
    assert!(
        !window
            .rows(std::time::SystemTime::now())
            .contains(&SettingsRow::AppsDescribeThemselves),
        "the apps switch is offered over a file that did not read"
    );
    assert!(
        !window
            .rows(std::time::SystemTime::now())
            .contains(&SettingsRow::AloWorksFullyInsideApps),
        "the working-fully switch is offered over a file that did not read"
    );
    assert!(
        !window
            .rows(std::time::SystemTime::now())
            .contains(&SettingsRow::ScreenReader),
        "the screen reader's switch is offered over a file that did not read"
    );
    assert_eq!(
        std::fs::read_to_string(&at).unwrap(),
        "this is not = [ settings",
        "opening Settings wrote over the person's file"
    );
}

/// **The window controls switch turns over and is kept**, and turns back:
/// always visible as shipped, and shown on approach when selected.
#[test]
fn the_controls_switch_turns_over_and_back_and_is_kept_each_time() {
    let machine = a_persons_machine("controls");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.kept(alo_appearance::keeping::THE_FILE);
    assert_eq!(
        window.window_controls(),
        Some(alo_appearance::WindowControls::Always),
        "a new machine shows controls without pointer motion"
    );
    for expected in [
        alo_appearance::WindowControls::WhenApproached,
        alo_appearance::WindowControls::Always,
    ] {
        assert_eq!(
            chosen(&mut window, &SettingsRow::WindowControls, &strings, &door),
            Some(SettingsDid::Kept(
                SettingsSection::Appearance,
                SettingsKept::Written
            ))
        );
        assert_eq!(window.window_controls(), Some(expected));
        assert_eq!(
            alo_appearance::keeping::at_sign_in(&at).0.window_controls(),
            expected,
            "what a sign-in reads back"
        );
    }
    assert_eq!(
        door.knocks.get(),
        0,
        "a controls switch knocked on the daemon"
    );
}

/// **Where a new window goes when there is no room is kept across sign-ins**,
/// each way: gliding as shipped, opening in front as the person's choice, and
/// back — and the file says it by name.
#[test]
fn the_no_room_choice_is_kept_each_way_and_read_back_at_sign_in() {
    use alo_appearance::WhenThereIsNoRoom;
    let machine = a_persons_machine("no-room");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.kept(alo_appearance::keeping::THE_FILE);
    assert_eq!(
        window.when_there_is_no_room(),
        Some(WhenThereIsNoRoom::GlideToEmptySpace),
        "a machine nobody changed glides to empty space"
    );
    for expected in [
        WhenThereIsNoRoom::OpenInFront,
        WhenThereIsNoRoom::GlideToEmptySpace,
    ] {
        assert_eq!(
            chosen(
                &mut window,
                &SettingsRow::WhenThereIsNoRoom(expected),
                &strings,
                &door
            ),
            Some(SettingsDid::Kept(
                SettingsSection::Appearance,
                SettingsKept::Written
            ))
        );
        assert_eq!(window.when_there_is_no_room(), Some(expected));
        assert_eq!(
            alo_appearance::keeping::at_sign_in(&at)
                .0
                .when_there_is_no_room(),
            expected,
            "what the next sign-in reads back"
        );
    }
    // **Choosing the shipped answer is kept too**, so it stays chosen if a
    // later release ships something else.
    let written = std::fs::read_to_string(&at).unwrap();
    assert!(
        written.contains("when_there_is_no_room = \"GlideToEmptySpace\""),
        "the file does not say the choice by name: {written}"
    );
    assert_eq!(
        door.knocks.get(),
        0,
        "a window choice knocked on the daemon"
    );
}

/// **The dock changes nothing `alo-dock` would not.**
#[test]
fn the_dock_changes_nothing_its_crate_would_not() {
    let machine = a_persons_machine("dock");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.kept(alo_dock::keeping::THE_FILE);

    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::Hiding(Hiding::WhenAWindowNeedsTheRoom),
            &strings,
            &door
        ),
        Some(SettingsDid::Kept(
            SettingsSection::Dock,
            SettingsKept::Written
        ))
    );

    let twin = a_twin();
    let mut expected = Dock::shipped();
    expected.set_hiding(Hiding::WhenAWindowNeedsTheRoom);
    let twin_at = twin.path().join(alo_dock::keeping::THE_FILE);
    alo_dock::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));
    assert_eq!(window.dock(), Some(&expected));
    assert_eq!(alo_dock::keeping::at_sign_in(&at), (expected, None));
}

/// **Shortcuts change nothing `alo-shortcuts` would not** — a chord bound,
/// an action left with none, and one put back — and every chord that crate
/// refuses is refused in its words with the file untouched.
#[test]
fn shortcuts_change_nothing_their_crate_would_not_and_refuse_in_its_words() {
    let machine = a_persons_machine("shortcuts");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.kept(alo_shortcuts::keeping::THE_FILE);
    let the_agent = SettingsRow::Shortcut(Action::TheAgent);
    let ctrl_alt = Modifiers::just(Modifier::Ctrl).and(Modifier::Alt);

    // Enter waits; a modifier on its own is no chord and it goes on waiting.
    assert_eq!(
        chosen(&mut window, &the_agent, &strings, &door),
        Some(SettingsDid::WaitingForAChord)
    );
    assert!(window.is_waiting_for_a_chord());
    assert_eq!(
        window.pressed(key(SettingsKey::Nothing), doors(&strings, &door)),
        Some(SettingsDid::WaitingForAChord)
    );

    // A chord with nothing held is refused in alo-shortcuts' words.
    assert_eq!(
        window.pressed(chord(Modifiers::none(), Key::T), doors(&strings, &door)),
        Some(SettingsDid::Kept(
            SettingsSection::Shortcuts,
            SettingsKept::Refused
        ))
    );
    let nothing_held = Chord::checked(Modifiers::none(), Key::T)
        .unwrap_err()
        .said(&strings)
        .into_text();
    assert!(said(&window).contains(&nothing_held), "{:?}", said(&window));
    assert_eq!(bytes(&at), None, "a refused chord wrote the file");
    assert!(!window.is_waiting_for_a_chord());

    // A chord another action has is refused, naming it.
    let taken_chord = Shortcuts::shipped().chord_for(Action::CloseWindow).unwrap();
    window.pressed(key(SettingsKey::Choose), doors(&strings, &door));
    assert_eq!(
        window.pressed(
            chord(taken_chord.modifiers(), taken_chord.key()),
            doors(&strings, &door)
        ),
        Some(SettingsDid::Kept(
            SettingsSection::Shortcuts,
            SettingsKept::Refused
        ))
    );
    let taken = Shortcuts::shipped()
        .bind(Action::TheAgent, taken_chord)
        .unwrap_err()
        .said(&strings)
        .into_text();
    assert!(said(&window).contains(&taken), "{:?}", said(&window));
    assert_eq!(bytes(&at), None);

    // Escape stops waiting and writes nothing.
    window.pressed(key(SettingsKey::Choose), doors(&strings, &door));
    assert_eq!(
        window.pressed(
            chord(Modifiers::none(), Key::Escape),
            doors(&strings, &door)
        ),
        Some(SettingsDid::StoppedWaiting)
    );
    assert!(window.is_open(), "Escape while waiting closed Settings");
    assert_eq!(bytes(&at), None);

    // A chord that is one is written exactly as alo-shortcuts writes it.
    window.pressed(key(SettingsKey::Choose), doors(&strings, &door));
    assert_eq!(
        window.pressed(chord(ctrl_alt, Key::Space), doors(&strings, &door)),
        Some(SettingsDid::Kept(
            SettingsSection::Shortcuts,
            SettingsKept::Written
        ))
    );
    let twin = a_twin();
    let twin_at = twin.path().join(alo_shortcuts::keeping::THE_FILE);
    let mut expected = Shortcuts::shipped();
    expected
        .bind(
            Action::TheAgent,
            Chord::checked(ctrl_alt, Key::Space).unwrap(),
        )
        .unwrap();
    alo_shortcuts::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));
    assert_eq!(window.shortcuts(), Some(&expected));

    // Backspace while waiting leaves the action with no shortcut.
    let launcher = SettingsRow::Shortcut(Action::Launcher);
    chosen(&mut window, &launcher, &strings, &door);
    assert_eq!(
        window.pressed(
            chord(Modifiers::none(), Key::Backspace),
            doors(&strings, &door)
        ),
        Some(SettingsDid::Kept(
            SettingsSection::Shortcuts,
            SettingsKept::Written
        ))
    );
    expected.unbind(Action::Launcher);
    alo_shortcuts::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));

    // Backspace on a row puts that one back as it ships.
    focus_on(&mut window, &the_agent, &strings, &door);
    assert_eq!(
        window.pressed(key(SettingsKey::PutBackThisOne), doors(&strings, &door)),
        Some(SettingsDid::Kept(
            SettingsSection::Shortcuts,
            SettingsKept::Written
        ))
    );
    expected.reset(Action::TheAgent);
    alo_shortcuts::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));
    assert_eq!(alo_shortcuts::keeping::at_sign_in(&at), (expected, None));
}

/// **Pressing the row writes exactly what `alo-choosing`'s own door writes.**
///
/// The same shape as the test below it, and for the same reason: this window
/// decides nothing about a person's settings. It presses the row, has a twin
/// settings file call `Choosing::may_use_another` directly, and compares the
/// two files byte for byte — so a surface that wrote its own idea of the
/// setting fails rather than looking right.
///
/// And it presses **both** rows, because a surface that could only ever say
/// yes would pass a test that only pressed yes.
#[test]
fn using_another_changes_nothing_alo_choosing_would_not() {
    let machine = a_persons_machine("using-another");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.choosing();
    let twin = a_twin();
    let twin_at = copied(&at, twin.path());
    let mut twin_choosing = Choosing::at(&twin_at).unwrap();

    // **One switch, pressed twice**: *Not set* turns it on, and on turns it
    // off — each answer written exactly as `alo-choosing` writes it.
    assert_eq!(
        window.open().unwrap().answering.may_use_another(),
        None,
        "the control: this person has never said"
    );
    for said in [MayUseAnother::Yes, MayUseAnother::No] {
        assert_eq!(
            chosen(&mut window, &SettingsRow::UsingAnother, &strings, &door),
            Some(SettingsDid::Answered(SettingsAnswered::Written)),
            "{said:?} was not written"
        );
        twin_choosing.may_use_another(Some(said)).unwrap();
        assert_eq!(
            bytes(&at),
            bytes(&twin_at),
            "{said:?}: the window wrote something its crate would not"
        );
    }
}

/// **The rows are absent for a person with nothing to cover for.**
///
/// Choosing *not at all* leaves nothing a fallback could stand in for, and a
/// row offered where it changes nothing is the advertisement ADR 0009 rejects.
/// Absent rather than drawn and disabled, which is this section's rule for the
/// four above them.
#[test]
fn using_another_is_no_question_when_nothing_answers() {
    let machine = a_persons_machine("using-another-nothing");
    let mut window = machine.opened();
    let strings = words();
    let door = CountingDoor::revoking();

    assert!(
        window
            .rows(noon())
            .iter()
            .any(|row| matches!(row, SettingsRow::UsingAnother)),
        "this fixture chose a provider, so the rows should be there before the change below"
    );

    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::Answer(SettingsChoice::NotAtAll),
            &strings,
            &door
        ),
        Some(SettingsDid::Answered(SettingsAnswered::Written))
    );

    let rows = window.rows(noon());
    assert!(
        !rows
            .iter()
            .any(|row| matches!(row, SettingsRow::UsingAnother)),
        "a person who chose that nothing answers was offered a fallback: {rows:?}"
    );
}

/// **What answers questions changes nothing `alo-choosing` would not**: each
/// choice writes the person's settings exactly as `Choosing::answered_by` does
/// on its own, a paired machine through the door that asks the pairing, and
/// *not at all* clears the choice without touching setup's own answer.
#[test]
fn what_answers_questions_changes_nothing_alo_choosing_would_not() {
    let machine = a_persons_machine("answering");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.choosing();
    let twin = a_twin();
    let twin_at = copied(&at, twin.path());
    let mut twin_choosing = Choosing::at(&twin_at).unwrap();

    let small = SettingsChoice::Provider {
        provider: PROVIDER.to_owned(),
        model: "harbour-small".to_owned(),
    };
    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::Answer(small.clone()),
            &strings,
            &door
        ),
        Some(SettingsDid::Answered(SettingsAnswered::Written))
    );
    twin_choosing
        .answered_by(Some(
            Picked::from_a_provider(PROVIDER, "harbour-small").unwrap(),
        ))
        .unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));

    let reception = SettingsRow::Answer(SettingsChoice::Paired(RECEPTION.to_owned()));
    assert_eq!(
        chosen(&mut window, &reception, &strings, &door),
        Some(SettingsDid::Answered(SettingsAnswered::Written))
    );
    twin_choosing
        .answered_by_a_paired_machine(
            RECEPTION,
            &crate::settings_paired::PairedAsked(&crate::settings_testing::the_pairings()),
            noon(),
        )
        .unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));
    assert!(
        !window.rows(noon()).contains(&SettingsRow::Answer(small)),
        "a provider's model the settings no longer name is still offered"
    );

    let not_at_all = SettingsRow::Answer(SettingsChoice::NotAtAll);
    assert_eq!(
        chosen(&mut window, &not_at_all, &strings, &door),
        Some(SettingsDid::Answered(SettingsAnswered::Written))
    );
    twin_choosing.answered_by(None).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));
    assert_eq!(
        Choosing::at(&at).unwrap().settings().setup(),
        Choosing::at(&twin_at).unwrap().settings().setup(),
    );
}

/// **A paired machine whose pairing does not let its models be asked is
/// refused by `alo-choosing`**, in its words, with the settings untouched —
/// the choice was listed at noon and the pairing has ended by the press.
#[test]
fn a_paired_machine_no_longer_permitted_is_refused_in_alo_choosings_words() {
    let machine = a_persons_machine("answering-refused");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.choosing();
    let before = bytes(&at);
    let reception = SettingsRow::Answer(SettingsChoice::Paired(RECEPTION.to_owned()));
    focus_on(&mut window, &reception, &strings, &door);

    let open = window.open.as_mut().unwrap();
    let a_day_later = noon() + std::time::Duration::from_secs(2 * 86_400);
    let pairings = open.pairings();
    assert_eq!(
        open.answering.choose(
            &SettingsChoice::Paired(RECEPTION.to_owned()),
            &pairings,
            a_day_later,
            &strings
        ),
        SettingsAnswered::NotWritten
    );
    assert_eq!(bytes(&at), before, "a refused choice wrote the settings");
    let told = open.answering.told().unwrap().to_owned();
    assert!(!told.is_empty());
    assert!(said(&window).contains(&told));
}

/// **Settings that did not read are not written over**: nothing is offered
/// under them, their refusal is drawn in `alo-choosing`'s words naming the
/// file, and the file is byte for byte what the person left.
#[test]
fn settings_that_did_not_read_are_drawn_as_refused_and_never_written_over() {
    let machine = a_persons_machine("answering-broken");
    let strings = words();
    let at = machine.choosing();
    std::fs::write(&at, "format = 1\nanswers = \n").unwrap();
    let before = bytes(&at);
    let mut window = machine.opened();

    assert!(
        window
            .rows(noon())
            .iter()
            .all(|row| row.section() != SettingsSection::Answering),
        "a choice was offered over settings that did not read"
    );
    let refusal = Choosing::at(&at).unwrap_err().said(&strings).into_text();
    assert!(refusal.contains(&at.display().to_string()), "{refusal}");
    assert!(said(&window).contains(&refusal), "{:?}", said(&window));

    let open = window.open.as_mut().unwrap();
    let pairings = open.pairings();
    assert_eq!(
        open.answering
            .choose(&SettingsChoice::NotAtAll, &pairings, noon(), &strings),
        SettingsAnswered::NowhereToWrite
    );
    assert_eq!(bytes(&at), before);
}

/// **A file that did not read is drawn as shipped with its refusal, is never
/// written over by a change, and is replaced only by putting the section back
/// as shipped** — after which the next change is written. Walked for the dock;
/// the same road serves appearance and shortcuts (`crate::settings_kept`).
#[test]
fn a_file_that_did_not_read_is_kept_until_the_section_is_put_back_as_shipped() {
    let machine = a_persons_machine("broken-dock");
    let strings = words();
    let door = CountingDoor::revoking();
    let at = machine.kept(alo_dock::keeping::THE_FILE);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, "format = 1\nwallpaper = \"harbour\"\n").unwrap();
    let edited = bytes(&at);
    let mut window = machine.opened();

    assert_eq!(window.dock(), Some(&Dock::shipped()));
    let (_, refused) = alo_dock::keeping::at_sign_in(&at);
    let refusal = refused.unwrap().said(&strings).into_text();
    assert!(refusal.contains("wallpaper"), "{refusal}");
    assert!(said(&window).contains(&refusal), "{:?}", said(&window));

    // A change is refused and the person's edit is there byte for byte.
    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::Hiding(Hiding::WhenAWindowNeedsTheRoom),
            &strings,
            &door
        ),
        Some(SettingsDid::Kept(
            SettingsSection::Dock,
            SettingsKept::NotWritten
        ))
    );
    assert_eq!(bytes(&at), edited);
    assert_eq!(window.dock(), Some(&Dock::shipped()));
    let mut top = Dock::shipped();
    top.set_hiding(Hiding::WhenAWindowNeedsTheRoom);
    let not_replaced = alo_dock::keeping::keep(&at, top.changes())
        .unwrap_err()
        .said(&strings)
        .into_text();
    assert!(said(&window).contains(&not_replaced), "{:?}", said(&window));
    assert_eq!(bytes(&at), edited);

    // Putting back a section whose file reads is not offered.
    let appearance_at = machine.kept(alo_appearance::keeping::THE_FILE);
    focus_on(
        &mut window,
        &SettingsRow::Accent(Accent::Rose),
        &strings,
        &door,
    );
    assert_eq!(
        window.pressed(key(SettingsKey::PutBackAsShipped), doors(&strings, &door)),
        Some(SettingsDid::Kept(
            SettingsSection::Appearance,
            SettingsKept::NotOffered
        ))
    );
    assert_eq!(bytes(&appearance_at), None);

    // Put back as shipped replaces it, and the next change is written.
    focus_on(
        &mut window,
        &SettingsRow::Hiding(Hiding::WhenAWindowNeedsTheRoom),
        &strings,
        &door,
    );
    assert_eq!(
        window.pressed(key(SettingsKey::PutBackAsShipped), doors(&strings, &door)),
        Some(SettingsDid::Kept(
            SettingsSection::Dock,
            SettingsKept::Written
        ))
    );
    let twin = a_twin();
    let twin_at = twin.path().join(alo_dock::keeping::THE_FILE);
    alo_dock::keeping::put_back_as_shipped(&twin_at).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));
    assert!(!said(&window).contains(&refusal));
    assert_eq!(
        window.pressed(key(SettingsKey::Choose), doors(&strings, &door)),
        Some(SettingsDid::Kept(
            SettingsSection::Dock,
            SettingsKept::Written
        ))
    );
    assert_eq!(alo_dock::keeping::at_sign_in(&at), (top, None));
}

/// **A grant and a pairing are revoked with the one call, the same way**: the
/// grant's row writes the grants file exactly as `alo-changing` does on its
/// own and knocks once; the pairing's row is asked of the daemon, writes
/// nothing, and leaves the list; and neither is drawn again.
#[test]
fn a_grant_and_a_pairing_are_revoked_the_same_way() {
    let machine = a_persons_machine("revoking");
    let strings = words();
    let door = CountingDoor::revoking();
    let grants_at = machine.grants();
    let pairings_at = machine.pairings();
    let twin = a_twin();
    let twin_grants = copied(&grants_at, twin.path());
    let pairings_before = bytes(&pairings_at);
    let mut window = machine.opened();
    let (grant, pairing) = the_two_rows(&window);

    let did = chosen(&mut window, &grant, &strings, &door);
    assert!(
        matches!(
            did,
            Some(SettingsDid::Revoked(SettingsRevoked::Gone(
                Gone::Revoked { .. }
            )))
        ),
        "{did:?}"
    );
    assert_eq!(door.knocks.get(), 1);
    let twin_door = CountingDoor::revoking();
    let mut twin_list = alo_remembering::remembered(&twin_grants, noon()).unwrap();
    let SettingsRow::Granted(row) = &grant else {
        panic!("{grant:?}");
    };
    assert_eq!(
        Changing::of(&mut twin_list, &twin_grants, &twin_door)
            .revoked(row, noon())
            .unwrap(),
        Gone::Revoked {
            stood: Stood::Heard { holding: 0 }
        }
    );
    assert_eq!(bytes(&grants_at), bytes(&twin_grants));
    assert!(said(&window).contains(&alo_granted::Revoked::Now.said(&strings).into_text()));

    let grants_after = bytes(&grants_at);
    let did = chosen(&mut window, &pairing, &strings, &door);
    assert!(
        matches!(
            did,
            Some(SettingsDid::Revoked(SettingsRevoked::Gone(
                Gone::Revoked { .. }
            )))
        ),
        "{did:?}"
    );
    assert_eq!(*door.unpaired.borrow(), [RECEPTION.to_owned()]);
    assert_eq!(door.knocks.get(), 1, "revoking a pairing knocked");
    assert_eq!(
        bytes(&grants_at),
        grants_after,
        "revoking a pairing wrote the grants"
    );
    assert_eq!(
        bytes(&pairings_at),
        pairings_before,
        "Settings wrote the pairings"
    );

    assert!(
        window
            .rows(noon())
            .iter()
            // The row that gives alo a folder stays whatever is revoked: it is
            // the way in, not a thing the person has, and it is exactly when
            // the list is empty that they most need it. The row that opens the
            // record stays for the same reason: what alo did under a grant is
            // still in the record after the grant is gone.
            .filter(|row| !matches!(row, SettingsRow::GrantAFolder | SettingsRow::SeeWhatAloDid))
            .all(|row| row.section() != SettingsSection::Granted),
        "a revoked row is still drawn"
    );
    assert!(
        !window
            .rows(noon())
            .contains(&SettingsRow::Answer(SettingsChoice::Paired(
                RECEPTION.to_owned()
            ))),
        "a machine whose pairing was revoked is still offered to answer questions"
    );
}

/// **A pairing the daemon did not revoke is still drawn**, with the daemon's
/// answer in `alo-changing`'s words — refused, nobody there, or no answer —
/// and nothing on this side written.
#[test]
fn a_pairing_the_daemon_did_not_revoke_stays_in_the_list_with_its_words() {
    let strings = words();
    for (answer, refusal) in [
        (
            Unpaired::Refused {
                told: "nothing is paired with that machine".to_owned(),
            },
            alo_changing::NotChanged::PairingRefused {
                told: "nothing is paired with that machine".to_owned(),
            },
        ),
        (
            Unpaired::NobodyThere,
            alo_changing::NotChanged::NobodyKeepsPairings,
        ),
        (
            Unpaired::NotAnswered,
            alo_changing::NotChanged::PairingNotAnswered,
        ),
    ] {
        let machine = a_persons_machine("pairing-refused");
        let door = CountingDoor::answering(answer);
        let grants_before = bytes(&machine.grants());
        let pairings_before = bytes(&machine.pairings());
        let mut window = machine.opened();
        let (_, pairing) = the_two_rows(&window);

        assert_eq!(
            chosen(&mut window, &pairing, &strings, &door),
            Some(SettingsDid::Revoked(SettingsRevoked::NotRevoked))
        );
        assert!(window.rows(noon()).contains(&pairing), "{refusal:?}");
        assert_eq!(said(&window), [refusal.said(&strings).into_text()]);
        assert_eq!(bytes(&machine.grants()), grants_before);
        assert_eq!(bytes(&machine.pairings()), pairings_before);
        assert_eq!(door.knocks.get(), 0);
    }
}

/// **A revocation *until a restart* is drawn with its warning, and the
/// pairing leaves the list** although the daemon's file still names it.
#[test]
fn a_pairing_revoked_until_a_restart_says_so_and_leaves_the_list() {
    let machine = a_persons_machine("until-a-restart");
    let strings = words();
    let door = CountingDoor::answering(Unpaired::RevokedUntilARestart);
    let mut window = machine.opened();
    let (_, pairing) = the_two_rows(&window);
    chosen(&mut window, &pairing, &strings, &door);
    assert!(!window.rows(noon()).contains(&pairing));
    assert_eq!(
        said(&window),
        [Stood::UntilARestart.explained(&strings).unwrap()]
    );
}

/// **An expired grant is no row, so it cannot be revoked**: a press at a
/// moment after it ended reaches no grant, writes nothing and knocks nobody.
#[test]
fn an_expired_grant_is_no_row_and_revokes_nothing() {
    let machine = a_persons_machine("expired");
    let strings = words();
    let door = CountingDoor::revoking();
    let before = bytes(&machine.grants());
    let mut window = machine.opened();
    let (grant, _) = the_two_rows(&window);
    let SettingsRow::Granted(row) = grant else {
        panic!("not a grant");
    };
    let later = noon() + std::time::Duration::from_secs(2 * 60 * 60);
    let open = window.open.as_mut().unwrap();
    assert_eq!(
        open.granted.revoked(&row, &door, later, &strings),
        SettingsRevoked::NoSuchRow
    );
    assert_eq!(bytes(&machine.grants()), before);
    assert_eq!(door.knocks.get(), 0);
}

/// **A session with no folder writes nothing of the person's anywhere**: the
/// three kept sections and what answers questions offer nothing, the machine's
/// grants and pairings are still listed, and no folder is made.
#[test]
fn a_session_with_no_folder_offers_nothing_it_could_not_keep() {
    let machine: Machine = a_persons_machine("no-folder");
    let strings = words();
    let door = CountingDoor::revoking();
    let folder = machine.folder();
    let before: Vec<Option<Vec<u8>>> = [
        alo_appearance::keeping::THE_FILE,
        alo_dock::keeping::THE_FILE,
        alo_shortcuts::keeping::THE_FILE,
    ]
    .into_iter()
    .map(|file| bytes(&folder.join(file)))
    .collect();
    let choosing_before = bytes(&machine.choosing());

    let mut window = SettingsWindow::closed();
    let opened = window.opened_by_hand(&machine.with_no_folder(), noon());
    assert!(opened.not_remembered.is_empty());
    let rows = window.rows(noon());
    // **The sections whose file is the machine's rather than the person's
    // folder.** Granted was the only one of those until 2026-10-22; how code
    // runs is the second, kept at `/var/lib/alo/how-code-runs.toml` beside the
    // grants because ADR 0064 makes running code a grant. A session with no
    // home directory can still keep it, so it is still offered — which is what
    // this test is about: *nothing it could **not** keep*, rather than nothing.
    // **And the row that opens the Running code page**, which keeps nothing
    // and is offered whatever the session has.
    assert!(
        rows.iter().all(|row| matches!(
            row.section(),
            SettingsSection::Granted
                | SettingsSection::HowCodeRuns
                // **And where alo works in an application**, kept in the same
                // machine file.
                | SettingsSection::InApplications
        ) || matches!(
            row,
            SettingsRow::GoTo(SettingsCategory::RunningCode)
                // **And the switch to act without asking**, kept in the same
                // machine file as how code runs, so keepable here too.
                | SettingsRow::ActWithoutAsking
                // **And whether alo may use a terminal**, kept there too.
                | SettingsRow::AloUsesATerminal
        )),
        "{rows:?}"
    );
    // **No pointer row**: its size and shape are kept with the appearance,
    // which a session with no folder cannot keep.
    assert_eq!(
        rows.len(),
        12,
        "one grant, one pairing, the record's row, the three answers for applications, the \
         three levels, their page's row, the two switches"
    );
    assert_eq!(window.appearance(), Some(&Appearance::shipped()));
    assert_eq!(window.dock(), Some(&Dock::shipped()));
    assert_eq!(window.shortcuts(), Some(&Shortcuts::shipped()));

    for row in rows {
        focus_on(&mut window, &row, &strings, &door);
        window.pressed(key(SettingsKey::PutBackAsShipped), doors(&strings, &door));
        window.pressed(key(SettingsKey::PutBackThisOne), doors(&strings, &door));
    }
    let after: Vec<Option<Vec<u8>>> = [
        alo_appearance::keeping::THE_FILE,
        alo_dock::keeping::THE_FILE,
        alo_shortcuts::keeping::THE_FILE,
    ]
    .into_iter()
    .map(|file| bytes(&folder.join(file)))
    .collect();
    assert_eq!(after, before);
    assert_eq!(bytes(&machine.choosing()), choosing_before);
}

/// **A closed window does nothing, and closing writes nothing**: every key
/// before opening and after Escape answers nothing, and no file changes.
#[test]
fn a_closed_window_does_nothing_and_closing_writes_nothing() {
    let machine = a_persons_machine("closed");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = SettingsWindow::closed();
    let files = [machine.grants(), machine.pairings(), machine.choosing()];
    let before: Vec<_> = files.iter().map(|at| bytes(at)).collect();
    for pressed in [
        SettingsKey::Choose,
        SettingsKey::PutBackAsShipped,
        SettingsKey::PutBackThisOne,
        SettingsKey::Close,
    ] {
        assert_eq!(window.pressed(key(pressed), doors(&strings, &door)), None);
    }
    assert!(window.rows(noon()).is_empty());
    assert_eq!(window.focused(noon()), None);

    window.opened_by_hand(&machine.places, noon());
    assert!(window.is_open());
    assert_eq!(
        window.pressed(key(SettingsKey::Close), doors(&strings, &door)),
        Some(SettingsDid::Closed)
    );
    assert!(!window.is_open());
    assert_eq!(
        window.pressed(key(SettingsKey::Choose), doors(&strings, &door)),
        None
    );
    let after: Vec<_> = files.iter().map(|at| bytes(at)).collect();
    assert_eq!(after, before);
    assert_eq!(door.knocks.get(), 0);
    assert!(door.unpaired.borrow().is_empty());
}

/// **The keyboard walks the side column and every page, and nothing but
/// Enter, Backspace or Delete acts**: Down chooses the page, Tab goes into it
/// and from section to section and back out, End reaches the page's last row,
/// and walking every row of every page changes no file.
#[test]
fn moving_between_pages_rows_and_sections_changes_nothing() {
    let machine = a_persons_machine("moving");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let files = [machine.grants(), machine.pairings(), machine.choosing()];
    let before: Vec<_> = files.iter().map(|at| bytes(at)).collect();
    let press = |window: &mut SettingsWindow, pressed: SettingsKey| {
        window.pressed(key(pressed), doors(&strings, &door));
    };

    // **It opens on alo and AI, with the keyboard in the side column**, and
    // Down and Up choose the page there.
    assert_eq!(window.category(), Some(SettingsCategory::AloAndAi));
    assert!(!window.is_in_the_page());
    assert_eq!(window.focused(noon()), None);
    let mut pages = Vec::new();
    for _ in 0..11 {
        pages.push(window.category().unwrap());
        press(&mut window, SettingsKey::Next);
    }
    assert_eq!(pages[..10], SettingsCategory::ALL);
    assert_eq!(
        pages[10],
        SettingsCategory::Accessibility,
        "it stays on the last"
    );
    press(&mut window, SettingsKey::First);
    assert_eq!(window.category(), Some(SettingsCategory::AloAndAi));

    // **Tab goes into the page, then from section to section, and from the
    // last back to the side column.** alo and AI has two: the four ways, and
    // whether alo may use another.
    press(&mut window, SettingsKey::NextSection);
    assert!(window.is_in_the_page());
    assert_eq!(
        window.focused(noon()),
        Some(SettingsRow::Way(Offered::OnThisMachine))
    );
    press(&mut window, SettingsKey::NextSection);
    assert_eq!(window.focused(noon()), Some(SettingsRow::UsingAnother));
    press(&mut window, SettingsKey::NextSection);
    assert!(!window.is_in_the_page(), "Tab from the last section");
    press(&mut window, SettingsKey::PreviousSection);
    assert_eq!(
        window.focused(noon()),
        Some(SettingsRow::UsingAnother),
        "Shift+Tab from the side column goes to the page's last section"
    );

    // **End reaches the page's last row, Home its first.**
    press(&mut window, SettingsKey::First);
    assert_eq!(
        window.focused(noon()),
        Some(SettingsRow::Way(Offered::OnThisMachine))
    );
    press(&mut window, SettingsKey::Last);
    assert_eq!(
        window.focused(noon()),
        window.rows_on_the_page(noon()).last().cloned()
    );

    // **Enter on a way with something under it goes to the choice there**,
    // and writes nothing.
    focus_on(
        &mut window,
        &SettingsRow::Way(Offered::FromAProvider),
        &strings,
        &door,
    );
    press(&mut window, SettingsKey::Choose);
    assert_eq!(
        window.focused(noon()),
        Some(SettingsRow::Answer(SettingsChoice::Provider {
            provider: PROVIDER.to_owned(),
            model: "harbour-small".to_owned(),
        }))
    );

    // Every row of every page, walked.
    for category in SettingsCategory::ALL {
        while window.is_in_the_page() {
            press(&mut window, SettingsKey::PreviousSection);
        }
        press(&mut window, SettingsKey::First);
        while window.category() != Some(category) {
            press(&mut window, SettingsKey::Next);
        }
        press(&mut window, SettingsKey::NextSection);
        for _ in 0..300 {
            press(&mut window, SettingsKey::Next);
            press(&mut window, SettingsKey::Nothing);
        }
    }
    let after: Vec<_> = files.iter().map(|at| bytes(at)).collect();
    assert_eq!(after, before);
    for file in [
        alo_appearance::keeping::THE_FILE,
        alo_dock::keeping::THE_FILE,
        alo_shortcuts::keeping::THE_FILE,
    ] {
        assert_eq!(bytes(&machine.kept(file)), None);
    }
    assert_eq!(door.knocks.get(), 0);

    // **Escape closes it from the side column too.**
    while window.is_in_the_page() {
        press(&mut window, SettingsKey::PreviousSection);
    }
    press(&mut window, SettingsKey::Close);
    assert!(!window.is_open());
}

/// **A folder given until the person removes it is on the list, and the list
/// says so** — the walk a person actually makes: open the picker, go into the
/// folder, give it, choose the length that does not end. Then the three
/// things that have to be true of it, because none of them is expiry any
/// more:
///
/// 1. it is a row, at the moment it was made and a year later;
/// 2. the row reads differently from every other row, in the words
///    `picker.it-lasts-until-removed` declares;
/// 3. the machine's own file holds it as `expires = "removed"`, so it is
///    still there after a restart.
///
/// **What this would have caught.** `Grant::expires_in` answers `None` both
/// for a grant that has run out and for one that never will, and the list
/// dropped a row whenever it was `None`. So the grant was in force, the
/// daemon honoured it, and there was no row to take it back by. Measured on
/// 2026-10-25 before the fix: `Listing::of` gave **zero** rows for it.
#[test]
fn a_folder_given_until_removed_is_on_the_list_and_says_so() {
    let machine = a_persons_machine("until-removed");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();

    // The walk: the row that opens the picker, into Invoices, give it, and
    // the last of the four lengths.
    assert_eq!(
        chosen(&mut window, &SettingsRow::GrantAFolder, &strings, &door),
        Some(SettingsDid::Gave(SettingsGave::ItChanged))
    );
    for row in [
        PickingRow::IntoFolder(String::from("Invoices")),
        PickingRow::PickThisFolder,
    ] {
        assert_eq!(
            chosen(&mut window, &SettingsRow::Picking(row), &strings, &door),
            Some(SettingsDid::Gave(SettingsGave::ItChanged))
        );
    }
    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::Picking(PickingRow::For(HowLong::UntilIRemoveIt)),
            &strings,
            &door
        ),
        Some(SettingsDid::Gave(SettingsGave::ItWasGiven))
    );

    // 1. It is a row now, and it is a row a year on. The fixture's own
    //    hour-long grant is the control at the other end: it is a row now and
    //    gone by then, so a list that simply kept everything fails here.
    let a_year = std::time::Duration::from_secs(365 * 24 * 60 * 60);
    let rows = |at| {
        window
            .rows(at)
            .into_iter()
            .filter(|row| matches!(row, SettingsRow::Granted(Row::Grant(_))))
            .count()
    };
    assert_eq!(rows(noon()), 2, "the hour-long grant and the endless one");
    assert_eq!(rows(noon() + a_year), 1, "only the endless one is left");

    // 2. The row says what it is, in the declared words and not in ours.
    let until_removed = strings
        .say(
            &crate::the_pickers_words::IT_LASTS_UNTIL_REMOVED.key(),
            &Filling::nothing(),
        )
        .into_text();
    let until_removed = crate::settings_type::as_a_name(&until_removed);
    // **A grant's row is the one whose button takes it back.**
    let notes = |at| -> Vec<Option<String>> {
        rows_drawn(&the_page_at(
            &window,
            SettingsCategory::FoldersAloCanUse,
            &strings,
            at,
        ))
        .into_iter()
        .filter(|row| matches!(row.button, Some((_, SettingsRow::Granted(Row::Grant(_))))))
        .map(|row| row.note.as_ref().map(|note| note.words.clone()))
        .collect()
    };
    let lines = notes(noon() + a_year);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(
        lines[0].as_ref(),
        Some(&until_removed),
        "the row does not say it lasts until removed: {lines:?}"
    );
    assert!(!until_removed.is_empty(), "the word is not declared");

    // And the control: the hour-long grant's row does **not** say it, so the
    // sentence is about this grant rather than about every row.
    let an_hour_in = notes(noon())
        .into_iter()
        .filter(|note| note.as_ref() != Some(&until_removed))
        .count();
    assert_eq!(an_hour_in, 1, "the grant that ends says it does not");

    // 3. The machine's own file holds it, in the word the contract names, so
    //    it is still there at the next sign-in.
    let kept = String::from_utf8(std::fs::read(machine.grants()).unwrap()).unwrap();
    assert!(kept.contains("expires = \"removed\""), "{kept}");
    assert!(kept.contains("format = 3"), "{kept}");
}

/// **Where the Dock sits is written exactly as `alo-dock` writes it**, and
/// the Terminal page's row that names Running code shows that page.
///
/// `docs/features.md` promises *the person decides where it goes — bottom,
/// left, right or top, chosen in Settings*. Until the redesign nothing in
/// Settings could choose it.
#[test]
fn where_the_dock_sits_is_chosen_as_alo_dock_writes_it_and_a_row_opens_its_page() {
    let machine = a_persons_machine("dock-edge");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.kept(alo_dock::keeping::THE_FILE);
    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::Edge(alo_dock::Edge::Left),
            &strings,
            &door
        ),
        Some(SettingsDid::Kept(
            SettingsSection::Dock,
            SettingsKept::Written
        ))
    );
    let twin = a_twin();
    let mut expected = Dock::shipped();
    expected.set_edge(alo_dock::Edge::Left);
    let twin_at = twin.path().join(alo_dock::keeping::THE_FILE);
    alo_dock::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));
    assert_eq!(window.dock().map(Dock::edge), Some(alo_dock::Edge::Left));

    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::GoTo(SettingsCategory::RunningCode),
            &strings,
            &door
        ),
        Some(SettingsDid::WentTo(SettingsCategory::RunningCode))
    );
    assert_eq!(window.category(), Some(SettingsCategory::RunningCode));
    assert_eq!(
        window.focused(noon()),
        Some(SettingsRow::HowCodeRuns(
            alo_capability::HowCodeRuns::InASealedBox
        ))
    );
}

/// **The country is chosen from a list with a search**, by the keyboard: its
/// row opens the list on what is chosen now, typing narrows it, Enter chooses
/// and closes it — writing exactly what the old list's row wrote — and Escape
/// closes it without choosing and leaves Settings open.
#[test]
fn the_country_is_chosen_from_a_list_that_typing_narrows() {
    let machine = a_persons_machine("country-list");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let typed = |letter: char| SettingsPress {
        key: SettingsKey::Nothing,
        chord: None,
        filling: crate::a_key_fills_in_a_provider::FillingInKey::Typed(letter),
    };

    focus_on(
        &mut window,
        &SettingsRow::OpenThePicker(SettingsPicker::Region),
        &strings,
        &door,
    );
    assert_eq!(
        window.pressed(key(SettingsKey::Choose), doors(&strings, &door)),
        Some(SettingsDid::TheList(SettingsPicker::Region))
    );
    // **It opens on what is chosen now**, which on a fresh file is the
    // language's own way.
    assert_eq!(window.focused(noon()), Some(SettingsRow::WrittenAs(None)));

    // Escape closes the list and nothing else.
    assert_eq!(
        window.pressed(key(SettingsKey::Close), doors(&strings, &door)),
        Some(SettingsDid::TheList(SettingsPicker::Region))
    );
    assert!(window.is_open());
    assert!(window.open().is_some_and(|open| open.picker.is_none()));

    window.pressed(key(SettingsKey::Choose), doors(&strings, &door));
    for letter in ['b', 'e', 'l', 'g'] {
        window.pressed(typed(letter), doors(&strings, &door));
    }
    assert_eq!(
        window.focused(noon()),
        Some(SettingsRow::WrittenAs(Some("BE"))),
        "Belgium is the one match for belg"
    );
    assert_eq!(
        window.pressed(key(SettingsKey::Choose), doors(&strings, &door)),
        Some(SettingsDid::Kept(
            SettingsSection::Formats,
            SettingsKept::Written
        ))
    );
    assert!(window.open().is_some_and(|open| open.picker.is_none()));
    assert_eq!(window.formats().and_then(|it| it.region()), Some("BE"));
}

/// **Typing narrows the list to what contains it, and the whole list stays
/// under the matches**, as frame `551:751` draws it.
#[test]
fn typing_narrows_the_list_and_the_whole_list_stays_under_it() {
    let machine = a_persons_machine("picker-narrows");
    let strings = crate::settings_testing::settings_words();
    let mut window = machine.opened();
    let open = window.open.as_mut().unwrap_or_else(|| unreachable!());
    open.the_list_opens(SettingsPicker::Region, &strings);
    let every = open.every_entry(SettingsPicker::Region, &strings).len();
    assert!(every > 200, "the control: every region is offered");
    open.the_search_is("bel".to_owned(), &strings);
    let picker = open.picker.clone().unwrap_or_else(|| unreachable!());
    let names: Vec<String> = open
        .the_matches(SettingsPicker::Region, "bel", &strings)
        .into_iter()
        .map(|it| it.label)
        .collect();
    for expected in ["Belarus", "Belgium", "Belize"] {
        assert!(names.iter().any(|it| it == expected), "{names:?}");
    }
    assert!(names.iter().all(|it| it.to_lowercase().contains("bel")));
    assert_eq!(picker.matches, names.len());
    assert_eq!(picker.shown.len(), names.len() + every);
    assert_eq!(picker.focus, 0);
}

/// **Light and dark and the text size are written exactly as
/// `alo-appearance` writes them**, and so is the pointer's size.
#[test]
fn light_and_dark_and_the_text_size_are_kept_as_alo_appearance_keeps_them() {
    let machine = a_persons_machine("light-dark-text");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.kept(alo_appearance::keeping::THE_FILE);

    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::LightOrDark(LightOrDark::FollowTheTimeOfDay),
            &strings,
            &door
        ),
        Some(SettingsDid::Kept(
            SettingsSection::Appearance,
            SettingsKept::Written
        ))
    );
    let mut expected = Appearance::shipped();
    expected.follow(alo_appearance::Following::TheClock(
        alo_appearance::Shipped::the_evening_schedule(),
    ));
    let twin = a_twin();
    let twin_at = twin.path().join(alo_appearance::keeping::THE_FILE);
    alo_appearance::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));

    // **Right makes the text larger, Left smaller**, 25 per cent a step.
    focus_on(&mut window, &SettingsRow::TextSize, &strings, &door);
    assert_eq!(
        window.pressed(key(SettingsKey::More), doors(&strings, &door)),
        Some(SettingsDid::Kept(
            SettingsSection::Appearance,
            SettingsKept::Written
        ))
    );
    assert_eq!(
        window.appearance().map(|it| it.text().as_percent()),
        Some(125)
    );
    window.pressed(key(SettingsKey::Less), doors(&strings, &door));
    window.pressed(key(SettingsKey::Less), doors(&strings, &door));
    assert_eq!(
        window.appearance().map(|it| it.text().as_percent()),
        Some(75)
    );
    // And never past the smallest it may be.
    window.pressed(key(SettingsKey::Less), doors(&strings, &door));
    assert_eq!(
        window.appearance().map(|it| it.text().as_percent()),
        Some(75)
    );
    expected.set_text(alo_appearance::TextScale::percent(75).unwrap());
    alo_appearance::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));

    // **And the pointer's size is kept the same way**: written beside the
    // rest, and what Settings now holds.
    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::PointerSize(PointerSize::Larger),
            &strings,
            &door
        ),
        Some(SettingsDid::Kept(
            SettingsSection::Appearance,
            SettingsKept::Written
        ))
    );
    expected.set_pointer_size(PointerSize::Larger);
    alo_appearance::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));
    assert_eq!(window.pointer_size(), Some(PointerSize::Larger));
}

/// **The pointer's colour is a choice of three, kept as `alo-appearance` keeps
/// it** — the owner's yes of 2026-11-06 — and never deep teal, which is not
/// offered at all.
#[test]
fn the_pointers_colour_is_a_choice_kept_with_the_appearance() {
    let machine = a_persons_machine("pointer-colour");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.kept(alo_appearance::keeping::THE_FILE);
    let offered: Vec<alo_appearance::PointerColour> = window
        .rows(noon())
        .into_iter()
        .filter_map(|row| match row {
            SettingsRow::PointerColour(colour) => Some(colour),
            _ => None,
        })
        .collect();
    assert_eq!(offered, alo_appearance::PointerColour::ALL);
    assert_eq!(
        window.pointer_colour(),
        Some(alo_appearance::PointerColour::Navy)
    );

    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::PointerColour(alo_appearance::PointerColour::White),
            &strings,
            &door
        ),
        Some(SettingsDid::Kept(
            SettingsSection::Appearance,
            SettingsKept::Written
        ))
    );
    assert_eq!(
        window.pointer_colour(),
        Some(alo_appearance::PointerColour::White)
    );
    let mut expected = Appearance::shipped();
    expected.set_pointer_colour(alo_appearance::PointerColour::White);
    let twin = a_twin();
    let twin_at = twin.path().join(alo_appearance::keeping::THE_FILE);
    alo_appearance::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));
}

/// **The familiar arrow is a choice, kept as `alo-appearance` keeps it**: on
/// the Accessibility page beside the pointer's size, marked where it ships, and
/// written to `appearance.toml` byte for byte as that crate writes it.
#[test]
fn the_familiar_arrow_is_a_choice_kept_with_the_appearance() {
    let machine = a_persons_machine("pointer-shape");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let at = machine.kept(alo_appearance::keeping::THE_FILE);
    assert!(
        window.rows(noon()).contains(&SettingsRow::PointerShape(
            alo_appearance::PointerShape::Classic
        )),
        "the familiar arrow is not offered"
    );
    assert_eq!(
        window.pointer_shape(),
        Some(alo_appearance::PointerShape::Kite)
    );

    assert_eq!(
        chosen(
            &mut window,
            &SettingsRow::PointerShape(alo_appearance::PointerShape::Classic),
            &strings,
            &door
        ),
        Some(SettingsDid::Kept(
            SettingsSection::Appearance,
            SettingsKept::Written
        ))
    );
    assert_eq!(
        window.pointer_shape(),
        Some(alo_appearance::PointerShape::Classic)
    );
    let mut expected = Appearance::shipped();
    expected.set_pointer_shape(alo_appearance::PointerShape::Classic);
    let twin = a_twin();
    let twin_at = twin.path().join(alo_appearance::keeping::THE_FILE);
    alo_appearance::keeping::keep(&twin_at, expected.changes()).unwrap();
    assert_eq!(bytes(&at), bytes(&twin_at));

    // **Back to the kite is a choice too**, written as one.
    chosen(
        &mut window,
        &SettingsRow::PointerShape(alo_appearance::PointerShape::Kite),
        &strings,
        &door,
    );
    assert_eq!(
        window.pointer_shape(),
        Some(alo_appearance::PointerShape::Kite)
    );
}

/// **A paired computer is shown by the name the person gave it**, in *alo and
/// AI* and in the list of what alo can reach — and by its identity only when
/// it has none. Until 2026-11-01 Settings never read the names file the daemon
/// keeps beside the pairings, so it was always the 32-character identity.
#[test]
fn a_paired_computer_is_shown_by_its_name() {
    let machine = a_persons_machine("paired-by-name");
    let unnamed = machine.opened();
    let titles = |window: &SettingsWindow, category| -> Vec<String> {
        rows_drawn(&the_page_at(window, category, &words(), noon()))
            .into_iter()
            .map(|row| row.title.clone())
            .collect()
    };
    assert!(
        titles(&unnamed, SettingsCategory::AloAndAi).contains(&RECEPTION.to_owned()),
        "the control: with no name given, the identity is what is shown"
    );

    let mut names = alo_remembering::MachineNames::none();
    names.name(
        alo_nearby::MachineId::read(RECEPTION).unwrap(),
        alo_remembering::MachineName::checked("Reception").unwrap(),
    );
    alo_remembering::machine_names_kept(
        &crate::settings_places::the_names_beside(&machine.pairings()),
        &names,
    )
    .unwrap();
    let named = machine.opened();

    for category in [
        SettingsCategory::AloAndAi,
        SettingsCategory::FoldersAloCanUse,
    ] {
        let shown = titles(&named, category);
        assert!(
            shown.contains(&"Reception".to_owned()),
            "{category:?} does not show the paired computer by its name: {shown:?}"
        );
        assert!(
            !shown.contains(&RECEPTION.to_owned()),
            "{category:?} still shows the identity: {shown:?}"
        );
    }
    // **What is chosen and revoked is still the identity**: the name is only
    // what is shown.
    assert!(
        named
            .rows(noon())
            .contains(&SettingsRow::Answer(SettingsChoice::Paired(
                RECEPTION.to_owned()
            )))
    );
}

/// **A provider saved from the form is on the page at once, and chosen**,
/// without closing Settings. Until 2026-11-01 the page was read only when
/// Settings opened, and a booted machine showed the new provider only after
/// Settings was closed and opened again.
///
/// The provider is written the way `alo-desktop` writes it — onto the list,
/// then chosen — into the very file the window opened with.
#[test]
fn a_provider_saved_from_the_form_is_on_the_page_at_once_and_chosen() {
    let strings = words();
    let door = CountingDoor::revoking();
    let machine = a_persons_machine("saved-at-once");
    let mut window = machine.opened();
    focus_on(&mut window, &SettingsRow::AddAProvider, &strings, &door);
    let lantern = SettingsChoice::Provider {
        provider: "Lantern".to_owned(),
        model: "lantern-large".to_owned(),
    };
    assert!(
        !window
            .rows(noon())
            .contains(&SettingsRow::Answer(lantern.clone())),
        "the control: the provider was on the page before it was saved"
    );

    let mut choosing = Choosing::at(&machine.choosing()).unwrap();
    choosing
        .adding(
            alo_models::Provider::checked(
                "Lantern",
                "https://lantern.example",
                alo_models::Region::Unknown,
                None,
            )
            .unwrap(),
        )
        .unwrap();
    choosing
        .answered_by(Some(
            Picked::from_a_provider("Lantern", "lantern-large").unwrap(),
        ))
        .unwrap();
    assert!(
        !window
            .rows(noon())
            .contains(&SettingsRow::Answer(lantern.clone())),
        "the control: the window read the file by itself, so this test proves nothing"
    );

    window.what_answers_is_read_again(&machine.places, noon());

    assert!(
        window
            .rows(noon())
            .contains(&SettingsRow::Answer(lantern.clone())),
        "the provider just saved is not on the page"
    );
    assert_eq!(
        window.open().unwrap().answering.chosen(),
        Some(lantern),
        "the provider just saved is on the page and not chosen"
    );
    assert_eq!(
        window.focused(noon()),
        Some(SettingsRow::AddAProvider),
        "the keyboard moved to another row under the person's hand"
    );
}

/// **Reading what answers again leaves a closed window closed.**
#[test]
fn reading_what_answers_again_does_not_open_settings() {
    let machine = a_persons_machine("closed-stays-closed");
    let mut window = SettingsWindow::closed();
    window.what_answers_is_read_again(&machine.places, noon());
    assert!(!window.is_open());
}

/// **Let alo use a terminal: on in one press, off again in one press**
/// (ADR 0111), pressed as a person presses it in the window, each written to
/// the person's file before the switch moves — and the level kept as it was.
#[test]
fn one_press_lets_alo_use_a_terminal_and_one_press_stops_it() {
    use alo_capability::ATerminalForTheAgent;
    let machine = a_persons_machine("alo-uses-a-terminal-pressed");
    let strings = words();
    let door = CountingDoor::revoking();
    let at = machine.places.how_code_runs().to_owned();
    alo_remembering::the_level_kept(&at, alo_capability::HowCodeRuns::AskingEachTime).unwrap();
    let mut window = machine.opened();
    assert_eq!(
        alo_remembering::alo_uses_a_terminal_remembered(&at).unwrap(),
        ATerminalForTheAgent::NotAtAll,
        "the switch arrived on"
    );
    assert_eq!(
        chosen(&mut window, &SettingsRow::AloUsesATerminal, &strings, &door),
        Some(SettingsDid::Kept(
            SettingsSection::Terminal,
            SettingsKept::Written
        ))
    );
    assert_eq!(
        alo_remembering::alo_uses_a_terminal_remembered(&at).unwrap(),
        ATerminalForTheAgent::MayOpenOne
    );
    assert_eq!(
        window.pressed(key(SettingsKey::Choose), doors(&strings, &door)),
        Some(SettingsDid::Kept(
            SettingsSection::Terminal,
            SettingsKept::Written
        ))
    );
    assert_eq!(
        alo_remembering::alo_uses_a_terminal_remembered(&at).unwrap(),
        ATerminalForTheAgent::NotAtAll,
        "one press from on did not turn it off"
    );
    assert_eq!(
        alo_remembering::the_level_remembered(&at).unwrap(),
        Some(alo_capability::HowCodeRuns::AskingEachTime),
        "the switch changed how code runs"
    );
}

/// **Let alo act without asking: on in one press, off again in one press**,
/// each written to the person's file before the switch moves — and the level
/// for running code, kept in the same file, is left as the person chose it.
#[test]
fn one_press_lets_alo_act_without_asking_and_one_press_stops_it() {
    let machine = a_persons_machine("act-without-asking-pressed");
    let strings = words();
    let door = CountingDoor::revoking();
    let at = machine.places.how_code_runs().to_owned();
    alo_remembering::the_level_kept(&at, alo_capability::HowCodeRuns::AskingEachTime).unwrap();
    let mut window = machine.opened();
    let off = || alo_capability::AloInTheTerminal::AsksFirst;
    assert_eq!(
        alo_remembering::alo_in_the_terminal_remembered(&at).unwrap(),
        off(),
        "the switch arrived on"
    );

    assert_eq!(
        chosen(&mut window, &SettingsRow::ActWithoutAsking, &strings, &door),
        Some(SettingsDid::Kept(
            SettingsSection::Terminal,
            SettingsKept::Written
        ))
    );
    assert_eq!(
        alo_remembering::alo_in_the_terminal_remembered(&at).unwrap(),
        alo_capability::AloInTheTerminal::ActsWithoutAsking
    );

    // **One press, and it is off**: no confirmation on the way back.
    assert_eq!(
        window.pressed(key(SettingsKey::Choose), doors(&strings, &door)),
        Some(SettingsDid::Kept(
            SettingsSection::Terminal,
            SettingsKept::Written
        ))
    );
    assert_eq!(
        alo_remembering::alo_in_the_terminal_remembered(&at).unwrap(),
        off(),
        "one press from on did not turn it off"
    );
    assert_eq!(
        alo_remembering::the_level_remembered(&at).unwrap(),
        Some(alo_capability::HowCodeRuns::AskingEachTime),
        "the switch changed how code runs"
    );
}

/// **Every pointer choice is reached and chosen from the keyboard**, by the
/// rule every segmented row in Settings follows
/// (`docs/design/the-settings-window.md`, *The keyboard*): each part is a row
/// of its own, so **Down** walks Default, Large, Larger, Kite, Classic, Navy,
/// White and Black in turn; **Enter** chooses the one it is on; **Tab** goes to
/// the next section; and **Left and Right** move along each row of choices and
/// stop at its ends — the owner's *"Yes, also Left/Right"* of 2026-11-08.
///
/// The walk of 2026-11-08 pressed Tab and Right on *Pointer size* and read
/// the Pointer section as out of reach. Tab leaving the section is the rule;
/// Right now moves along the row, and Down still reaches every choice — both
/// held here, from the keys the walk pressed.
#[test]
fn every_pointer_choice_is_reached_and_chosen_from_the_keyboard() {
    let machine = a_persons_machine("pointer-keys");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let appearance = machine.kept(alo_appearance::keeping::THE_FILE);
    let press = |window: &mut SettingsWindow, pressed: SettingsKey| {
        window.pressed(key(pressed), doors(&strings, &door))
    };
    let mut parts: Vec<SettingsRow> = PointerSize::ALL
        .into_iter()
        .map(SettingsRow::PointerSize)
        .collect();
    parts.extend(
        alo_appearance::PointerShape::ALL
            .into_iter()
            .map(SettingsRow::PointerShape),
    );
    parts.extend(
        alo_appearance::PointerColour::ALL
            .into_iter()
            .map(SettingsRow::PointerColour),
    );

    // **The walk's own keys**: Accessibility in the side column, Tab into the
    // page — which lands on the screen reader's switch, first on the page
    // since 2026-11-12 (ADR 0151) — Tab to Text, Tab to the Pointer section.
    press(&mut window, SettingsKey::Last);
    assert_eq!(window.category(), Some(SettingsCategory::Accessibility));
    press(&mut window, SettingsKey::NextSection);
    assert_eq!(window.focused(noon()), Some(SettingsRow::ScreenReader));
    press(&mut window, SettingsKey::NextSection);
    assert_eq!(window.focused(noon()), Some(SettingsRow::TextSize));
    press(&mut window, SettingsKey::NextSection);
    assert_eq!(window.focused(noon()), Some(parts[0].clone()));

    // **Right and Left move along each row and stop at its ends**, and write
    // nothing: three rows, of three, two and three choices.
    for row in [&parts[0..3], &parts[3..5], &parts[5..8]] {
        focus_on(&mut window, &row[0], &strings, &door);
        assert_eq!(
            press(&mut window, SettingsKey::Less),
            None,
            "Left at the start"
        );
        assert_eq!(window.focused(noon()).as_ref(), Some(&row[0]), "{row:?}");
        for part in &row[1..] {
            assert_eq!(press(&mut window, SettingsKey::More), None);
            assert_eq!(window.focused(noon()).as_ref(), Some(part), "Right");
        }
        let last = row.last().unwrap();
        press(&mut window, SettingsKey::More);
        assert_eq!(
            window.focused(noon()).as_ref(),
            Some(last),
            "Right left the row at its end"
        );
        for part in row.iter().rev().skip(1) {
            press(&mut window, SettingsKey::Less);
            assert_eq!(window.focused(noon()).as_ref(), Some(part), "Left");
        }
    }
    assert_eq!(bytes(&appearance), None, "Right or Left wrote the file");
    // **Moving is not choosing**: what a machine comes with is still held.
    assert_eq!(window.pointer_size(), Some(PointerSize::Default));
    focus_on(&mut window, &parts[0], &strings, &door);

    // **Down walks every choice of the section, in the order drawn**, and
    // then leaves it for the next.
    for (at, part) in parts.iter().enumerate() {
        assert_eq!(window.focused(noon()).as_ref(), Some(part), "Down {at}");
        press(&mut window, SettingsKey::Next);
    }
    assert_eq!(window.focused(noon()), Some(SettingsRow::ReducedMotion));
    assert_eq!(bytes(&appearance), None, "moving wrote the file");

    // **Tab leaves the section and Shift+Tab comes back to its start.**
    press(&mut window, SettingsKey::PreviousSection);
    assert_eq!(window.focused(noon()), Some(parts[0].clone()));
    press(&mut window, SettingsKey::NextSection);
    assert_eq!(window.focused(noon()), Some(SettingsRow::ReducedMotion));

    // **Enter chooses each one**, backwards so that every press changes
    // something, and the switch the walk saw turned over is left alone.
    for part in parts.iter().rev() {
        focus_on(&mut window, part, &strings, &door);
        assert_eq!(
            press(&mut window, SettingsKey::Choose),
            Some(SettingsDid::Kept(
                SettingsSection::Appearance,
                SettingsKept::Written
            )),
            "{part:?}"
        );
        let (kept, _) = alo_appearance::keeping::at_sign_in(&appearance);
        let (held, read) = match part {
            SettingsRow::PointerSize(size) => (
                window.pointer_size() == Some(*size),
                kept.pointer_size() == *size,
            ),
            SettingsRow::PointerShape(shape) => (
                window.pointer_shape() == Some(*shape),
                kept.pointer_shape() == *shape,
            ),
            SettingsRow::PointerColour(colour) => (
                window.pointer_colour() == Some(*colour),
                kept.pointer_colour() == *colour,
            ),
            _ => (false, false),
        };
        assert!(held && read, "Enter on {part:?} did not choose it");
        assert_eq!(window.motion_is_reduced(), Some(false), "{part:?}");
    }
    assert_eq!(
        bytes(&machine.kept(alo_access::keeping::THE_FILE)),
        None,
        "a pointer choice wrote access.toml"
    );
}

/// **Where alo works in an application is a choice on What alo can use**
/// (ADR 0143 Q6 and the owner's decision of 2026-11-16): alo's own copy where
/// an app has one and the person's window where it has none, chosen as a
/// machine arrives, tagged *Default* and with what it costs; alo's own copy
/// only, the default switched off; and the person's own window, with what it
/// costs said in ADR 0143's words — and the refusal for an
/// application with no copy of its own names that row and its page exactly.
#[test]
fn where_alo_works_is_offered_with_its_cost_and_the_refusal_names_it() {
    use alo_capability::AloInApplications;
    let machine = a_persons_machine("where-alo-works");
    let strings = words();
    let door = CountingDoor::revoking();
    let mut window = machine.opened();
    let page = the_page_at(
        &window,
        SettingsCategory::FoldersAloCanUse,
        &strings,
        noon(),
    );
    let rows: Vec<&ARow> = rows_drawn(&page)
        .into_iter()
        .filter(|row| matches!(row.row, Some(SettingsRow::WhereAloWorks(_))))
        .collect();
    let names: Vec<(&str, bool, Option<&str>)> = rows
        .iter()
        .map(|row| {
            (
                row.title.as_str(),
                matches!(row.kind, TheKind::AChoice { chosen: true }),
                row.risk.as_ref().map(|risk| risk.words.as_str()),
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            (
                "alo works in its own copy where an app has one, and in your window where it \
                 has none",
                true,
                Some(
                    "Where an app has no copy of its own, alo works in your window: the indicator \
                     shows that it may send, but cannot count it"
                )
            ),
            ("alo works in its own copy of an application", false, None),
            (
                "alo may work in your own window",
                false,
                Some(
                    "alo will show that the application is sending, but cannot count what it \
                     sends, and works where your other tabs are"
                )
            ),
        ]
    );

    // **The refusal points at this row, on this page, in their own words** —
    // the English each is declared with, which is what a translator is told
    // to keep the same.
    let refusal = alo_capability::words::NO_COPY_OF_ITS_OWN.says();
    let page_name = SettingsCategory::FoldersAloCanUse.word().says();
    let row_name = AloInApplications::InTheirWindow.the_word().says();
    assert_eq!(rows[2].title, row_name);
    // **Only the first row is tagged *Default***, the answer a machine arrives
    // with since 2026-11-16.
    let tagged: Vec<bool> = rows.iter().map(|row| row.tag.is_some()).collect();
    assert_eq!(tagged, [true, false, false]);
    assert!(
        refusal.contains(&format!("“{row_name}” in Settings → {page_name}")),
        "the refusal does not name the row and its page exactly: {refusal}"
    );

    // **Choosing the person's window is written first and ticked second**, and
    // the door reads the same file.
    let at = machine.places.how_code_runs().to_owned();
    for answer in [
        AloInApplications::InTheirWindow,
        AloInApplications::InItsOwnCopy,
        AloInApplications::InItsOwnCopyOrTheirWindow,
    ] {
        assert_eq!(
            chosen(
                &mut window,
                &SettingsRow::WhereAloWorks(answer),
                &strings,
                &door
            ),
            Some(SettingsDid::Kept(
                SettingsSection::InApplications,
                SettingsKept::Written
            ))
        );
        assert_eq!(
            alo_remembering::alo_in_applications_remembered(&at).unwrap(),
            answer
        );
    }
}

#[path = "pictures_and_keys_page_tests.rs"]
mod pictures_and_keys_page_tests;

#[path = "who_reads_pictures_page_tests.rs"]
mod who_reads_pictures_page_tests;
