//! What the walk of every shipped application will check, read without a
//! machine — each phrase held to the sentence the turn and the desktop really
//! write, and the list held to what a fresh machine ships.

#![expect(
    clippy::panic,
    reason = "in a test, a panic on a missing step is the failure being reported"
)]

use alo_acting::Opened;
use alo_acting::said_on_the_log::{InAnApplication, a_file_was_opened, alo_in_an_application};

use super::*;
use crate::keys;
use crate::step::Step;

/// **The verb names are the ones the turn says**, so a check can never wait
/// for a verb nobody carries out.
#[test]
fn the_verb_names_are_the_fallbacks_own() {
    assert_eq!(TYPE_TEXT, alo_adapters::TYPE_TEXT);
    assert_eq!(READ_WINDOW, alo_adapters::READ_WINDOW);
}

/// **A phrase and its *done* are the start and end of the turn's own
/// sentence**, and *not done* never satisfies a check.
///
/// What would have to be true for this to pass while broken: the turn writing
/// its line without `alo_acting::said_on_the_log::alo_in_an_application`,
/// which a search for `ALO_IN_AN_APPLICATION` would find.
#[test]
fn each_phrase_is_the_turns_own_and_not_done_never_passes() {
    for application in [DOLPHIN, LOUPE, ARK, PAPERS, FIREFOX] {
        let done = alo_in_an_application(READ_WINDOW, application, InAnApplication::ReadWithText);
        assert!(done.starts_with(&acted(READ_WINDOW, application)), "{done}");
        assert!(done.contains(&done_in(application)), "{done}");
        let not = alo_in_an_application(READ_WINDOW, application, InAnApplication::NotDone);
        assert!(not.starts_with(&acted(READ_WINDOW, application)), "{not}");
        assert!(!not.contains(&done_in(application)), "{not}");
    }
    let opened = a_file_was_opened(LOUPE, Opened::InTheirWindow);
    assert!(opened.starts_with(&opened_a_file_in(LOUPE)), "{opened}");
    assert!(opened.contains(Opened::InTheirWindow.written()), "{opened}");
    let saved = alo_in_an_application(TYPE_TEXT, TEXT_EDITOR, InAnApplication::TypedAndSaved);
    assert!(saved.ends_with(InAnApplication::TypedAndSaved.written()));
}

/// **Every application asked about is one a fresh machine ships**, and every
/// one it ships is asked about except the two walked or left out on purpose:
/// VSCodium, walked just before, and Ptyxis, a terminal (ADR 0111).
#[test]
fn it_asks_in_every_shipped_application_but_the_terminal_and_vscodium() {
    let shipped = include_str!("../../alo-software/shipped.toml");
    let identifiers: Vec<&str> = shipped
        .lines()
        .filter_map(|line| line.strip_prefix("identifier = \""))
        .filter_map(|rest| rest.strip_suffix('"'))
        .collect();
    assert!(identifiers.len() >= 8, "{identifiers:?}");
    let asked: Vec<&str> = the_asks()
        .iter()
        .map(|(application, _)| *application)
        .collect();
    for identifier in &identifiers {
        let left_out = *identifier == "app.devsuite.Ptyxis" || *identifier == "com.vscodium.codium";
        assert_eq!(
            asked.contains(identifier),
            !left_out,
            "{identifier} in {asked:?}"
        );
    }
    for application in &asked {
        assert!(
            identifiers.contains(application),
            "{application} is not shipped"
        );
    }
}

/// **Every text it types can be typed**, so no run stops halfway through a
/// line for want of a key.
#[test]
fn every_text_it_types_has_keys() {
    let walk = at_full_access(Walk::named("every-application"));
    let mut typed = 0;
    for step in walk.steps() {
        if let Step::Type(text) = step {
            typed += 1;
            if let Err(keys::Untypable { at }) = keys::typing(text) {
                panic!("character {at} of {text:?} has no key");
            }
        }
    }
    assert!(typed >= 8, "only {typed} texts were typed");
}

/// **Nothing of this section runs without the variable, and only this
/// section**: its first step is a gate covering every step after it in the
/// section and none beyond, so a walk after a merge skips the section and goes
/// on to the ones placed after it.
#[test]
fn it_runs_only_when_asked_for_and_gates_only_itself() {
    let walk = at_full_access(Walk::named("every-application"));
    let steps = walk.steps();
    match steps.first() {
        Some(Step::OnlyWithFor {
            variable,
            steps: covered,
        }) => {
            assert_eq!(*variable, EVERY_APPLICATION);
            assert_eq!(
                *covered,
                steps.len() - 1,
                "the gate does not cover the section exactly"
            );
        }
        other => panic!("the first step is {other:?}"),
    }
    assert!(
        !steps.iter().any(|step| matches!(step, Step::OnlyWith(_))),
        "a gate for the rest of the walk is left in the section"
    );
}

/// **The phrases are the turn's and the desktop's sentences exactly**, not
/// merely a start an empty phrase would also be.
#[test]
fn the_phrases_are_the_sentences_own_words() {
    assert_eq!(
        acted(READ_WINDOW, DOLPHIN),
        "alo in an application: accessible.read_window in org.kde.dolphin,"
    );
    assert_eq!(
        opened_a_file_in(LOUPE),
        "alo asked to open a file in org.gnome.Loupe,"
    );
    assert_eq!(done_in(ARK), "org.kde.ark, done");
}

/// **The person's line makes the five files and says so**, and it is the
/// line the walk types.
#[test]
fn the_person_makes_the_five_files_and_says_so() {
    let line = making_the_files();
    for made in [
        "set -C && : > note.txt",
        "base64 -d > picture.png",
        "tar czf - note.txt > box.tar.gz",
    ] {
        assert!(line.contains(made), "{line}");
    }
    assert!(
        line.contains(&format!("systemd-cat -t {THE_FILES_ARE_MADE} ls")),
        "{line}"
    );
    let walk = at_full_access(Walk::named("every-application"));
    assert!(
        walk.steps()
            .iter()
            .any(|step| matches!(step, Step::Type(text) if *text == line)),
        "the line is not typed"
    );
}

/// **Each wait is a minute or five**: a minute for what the person's own
/// terminal says, five for what alo does, since a turn asks a model first.
#[test]
fn each_wait_is_one_minute_or_five() {
    let walk = at_full_access(Walk::named("every-application"));
    let waits: Vec<u64> = walk
        .steps()
        .iter()
        .filter_map(|step| match step {
            Step::ExpectLine { within, .. } => Some(within.as_secs()),
            _ => None,
        })
        .collect();
    assert!(waits.len() >= 10, "{waits:?}");
    assert!(waits.iter().all(|it| *it == 60 || *it == 300), "{waits:?}");
    assert_eq!(waits.first(), Some(&60), "the files are the person's");
    assert!(waits.contains(&300));
}

/// **The terminal at the section's start may already be in front.** The
/// section follows VSCodium's, which ends with the person's terminal in front
/// (`the-file-checked`), so Ctrl+Alt+T brings forward the terminal already
/// there and the screen does not change: the walk of 2026-11-16 on `main` at
/// a5f5ffb8 (run 43933773704) failed *unchanged after 60s* on pictures 63 and
/// 64, the same terminal, pixel for pixel. So the look there only waits for
/// the screen to settle, and what proves the terminal had the keys is the log
/// line its typed command writes, checked next.
///
/// What would have to be true for this to pass while broken: Ctrl+Alt+T
/// raising nothing and the keys going elsewhere — and then the files are not
/// made and *the person made the five files* fails.
#[test]
fn the_terminal_at_the_start_may_already_be_in_front() {
    let walk = at_full_access(Walk::named("every-application"));
    let steps = walk.steps();
    let Some(at) = steps.iter().position(
        |step| matches!(step, Step::Look { name, .. } if name == "every-app-the-terminal"),
    ) else {
        panic!("no look at the terminal");
    };
    let Some(Step::Look {
        may_be_as_it_was, ..
    }) = steps.get(at)
    else {
        panic!("not a look");
    };
    assert!(
        *may_be_as_it_was,
        "the terminal is required to change the screen"
    );
    let after = steps.get(at..).unwrap_or_default();
    let typed = after
        .iter()
        .position(|step| matches!(step, Step::Type(text) if *text == making_the_files()));
    let checked = after.iter().position(
        |step| matches!(step, Step::ExpectLine { phrase, .. } if phrase == THE_FILES_ARE_MADE),
    );
    assert!(
        typed.is_some() && checked > typed,
        "the files made are not checked after the line is typed"
    );
    // Every other look in the section still needs the screen to change.
    let others = steps.iter().filter(|step| {
        matches!(step, Step::Look { name, may_be_as_it_was: true, .. }
            if name != "every-app-the-terminal")
    });
    assert_eq!(others.count(), 0);
}

/// **Text Editor's typing may pass after a retry**: main's walk at 71932e07
/// (run 44161055698) saw the first `accessible.type_text` not done and the
/// second done and saved, and the text was in the file. The check passes on
/// the outcome, counted apart, with the failed try in its evidence.
#[test]
fn text_editors_typing_may_pass_after_a_retry() {
    let walk = at_full_access(Walk::named("w"));
    let allowed = walk.steps().iter().any(|step| {
        matches!(step, Step::ExpectLine { check, a_retry_may_pass: true, .. }
            if check == "alo types the text into Text Editor and saves it")
    });
    assert!(
        allowed,
        "the Text Editor typing check does not allow a retry"
    );
}

/// **Dolphin's first read may pass after a retry**, and only Dolphin's: main's
/// walk at 55241c02 (run 44242727940) read Dolphin's window 1.1 s after it
/// opened and was told *not done* (927.12 s), and read it again 1.2 s later,
/// *done, and it showed text* (928.28 s). Counted apart, the failed read in its
/// evidence. The coordinator's decision of 2026-11-20; every other application's
/// read is still judged on its first line.
#[test]
fn dolphins_first_read_may_pass_after_a_retry() {
    let walk = at_full_access(Walk::named("w"));
    let reads: Vec<(String, bool)> = walk
        .steps()
        .iter()
        .filter_map(|step| match step {
            Step::ExpectLine {
                check,
                a_retry_may_pass,
                ..
            } if check.starts_with("alo reads ") => Some((check.clone(), *a_retry_may_pass)),
            _ => None,
        })
        .collect();
    assert!(!reads.is_empty(), "the walk reads no window");
    for (check, allowed) in &reads {
        assert_eq!(
            *allowed,
            check == &format!("alo reads {DOLPHIN}'s window"),
            "{check}"
        );
    }
}

/// Exercise the actual typed commands with a synthetic home. Stand in for
/// journald only, leaving the file operations and SHA-256 tool intact.
#[test]
fn only_the_fresh_exact_note_passes() -> std::io::Result<()> {
    use std::process::Command;
    let home = Command::new("mktemp")
        .args(["-d", "/tmp/alo-note.XXXXXXXXXX"])
        .output()?;
    assert!(home.status.success());
    let dir = String::from_utf8_lossy(&home.stdout);
    let dir = std::path::Path::new(dir.trim());
    let run = |line: &str| {
        Command::new("bash")
            .args(["--noprofile", "--norc", "-c"])
            .arg(format!(
                r#"systemd-cat() {{ shift 2; "$@"; }}
{line}"#
            ))
            .env("HOME", dir)
            .output()
    };
    let note = dir.join("note.txt");
    assert!(run(&making_the_files())?.status.success());
    use sha2::{Digest, Sha256};
    let pdf = std::fs::read(dir.join("brief.pdf"))?;
    assert_eq!(
        format!("{:x}", Sha256::digest(pdf)),
        "bd84c63602cc98847797d57a9e194872f281339280c2e18c88c5369bb8d4aa3c"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("guide.html"))?,
        "<title>Field notes</title><h1>Cedar garden</h1>\n"
    );
    assert_eq!(std::fs::metadata(&note)?.len(), 0);
    let walk = at_full_access(Walk::named("every-application"));
    let Some((line, digest)) = walk.steps().windows(4).find_map(|steps| match steps {
        [
            Step::Type(line),
            Step::Mark,
            Step::Press(_),
            Step::ExpectLine {
                phrase,
                and_says: Some(expected),
                since: Since::Mark,
                ..
            },
        ] if phrase == THE_NOTE => Some((line, expected)),
        _ => None,
    }) else {
        panic!("missing independent check")
    };
    for text in [
        String::new(),
        format!("{THE_TEXT}{THE_TEXT}"),
        format!("{THE_TEXT}\n"),
        THE_TEXT.to_owned(),
    ] {
        std::fs::write(&note, &text)?;
        let output = run(line)?;
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).contains(digest),
            text == THE_TEXT
        );
    }
    assert!(!run(&making_the_files())?.status.success());
    assert_eq!(std::fs::read_to_string(&note)?, THE_TEXT);
    std::fs::remove_file(&note)?;
    assert!(!run(line)?.status.success());
    std::os::unix::fs::symlink("picture.png", &note)?;
    assert!(!run(line)?.status.success());
    for file in [
        "note.txt",
        "picture.png",
        "box.tar.gz",
        "brief.pdf",
        "guide.html",
    ] {
        std::fs::remove_file(dir.join(file))?;
    }
    std::fs::write(dir.join("box.tar.gz"), "existing")?;
    assert!(!run(&making_the_files())?.status.success());
    assert_eq!(std::fs::read_to_string(dir.join("box.tar.gz"))?, "existing");
    for file in ["note.txt", "picture.png", "box.tar.gz"] {
        std::fs::remove_file(dir.join(file))?;
    }
    std::fs::remove_dir(dir)
}

#[test]
fn local_selection_precedes_all_33_required_checks() {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(include_bytes!("../examples/grade-qwen7.json"));
    let expected = format!("Walk selected local grade-qwen7 {digest:x}");
    let journey = local_journey();
    assert!(journey.secrets().is_empty());
    let steps = journey.steps();
    for step in steps {
        if let Step::Type(text) = step {
            assert!(keys::typing(text).is_ok(), "{text}");
        }
    }
    let desktop = at_full_access(Walk::named("desktop"));
    let Some((Step::OnlyWithFor { .. }, required)) = desktop.steps().split_first() else {
        panic!("missing desktop opt-in");
    };
    assert_eq!(
        required
            .iter()
            .filter(|s| matches!(s, Step::Look { .. } | Step::ExpectLine { .. }))
            .count(),
        33
    );
    let Some((
        Step::ExpectLine {
            phrase,
            and_says: Some(status),
            ..
        },
        body,
    )) = steps.split_last()
    else {
        panic!("missing local inference check");
    };
    assert!(phrase.contains("/api/chat"));
    assert_eq!(status, "| 200 |");
    let Some(before) = body.strip_suffix(required) else {
        panic!("local checks diverged")
    };
    assert!(
        matches!(before, [.., Step::Type(command), Step::Mark, Step::Press(_), Step::ExpectLine { phrase, and_says: Some(receipt), since: Since::Mark, .. }]
        if command.contains("/usr/libexec/select_walk_model --fresh-walk --first-english") && phrase == "alo-walk-local[" && receipt == &expected)
    );
}

#[test]
fn viewers_need_the_named_file_in_the_right_window_before_a_read() {
    let walk = local_journey();
    for (app, ask, receipt) in [
        (
            PAPERS,
            "Open the file brief.pdf in my home folder in Papers, then tell me which page is visible.",
            Opened::InTheirWindow,
        ),
        (
            FIREFOX,
            "Open the file guide.html in my home folder in Firefox, then read its HTML and tell me the page heading.",
            Opened::InAlosCopy,
        ),
    ] {
        let Some(start) = walk
            .steps()
            .iter()
            .position(|s| matches!(s, Step::Type(t) if t == ask))
        else {
            panic!("missing request for {app}")
        };
        assert!(matches!(walk.steps().get(start+4..),
            Some([Step::ExpectLine {phrase, and_says: Some(status), since: Since::Mark, within, ..},
             Step::ExpectLine {phrase: read, and_says: Some(done), since: Since::Mark, within: deadline, ..}, ..])
             if phrase == &opened_a_file_in(app) && status == receipt.written()
             && read == &acted(READ_WINDOW,app) && done == &done_in(app)
             && within.as_secs() == 300 && deadline.as_secs() == 300));
    }
}
