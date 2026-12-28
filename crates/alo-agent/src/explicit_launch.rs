//! Bind a standalone “Open App” to one installed application. The shell's
//! inventory identifies a target. Only the daemon can authorize the launch.
use alo_capability::Given;
use alo_instructing::{AStep, WhatItMayReach};
use alo_protocol::{Argument, Done, FromAnAgent};

/// An exact, single-word app name or final component of its desktop ID.
pub(crate) fn target<'a>(request: &str, reach: &'a WhatItMayReach) -> Result<Option<&'a str>, ()> {
    let request = request.trim();
    let Some((verb, name)) = request.strip_suffix('.').unwrap_or(request).split_once(' ') else {
        return Ok(None);
    };
    if !verb.eq_ignore_ascii_case("open")
        || name.is_empty()
        || !name.chars().all(char::is_alphanumeric)
    {
        return Ok(None);
    }
    let Some(installed) = reach.applications() else {
        return Ok(None);
    };
    let mut matches = installed.applications().iter().filter(|(id, label)| {
        label.eq_ignore_ascii_case(name)
            || id
                .rsplit('.')
                .next()
                .is_some_and(|part| part.eq_ignore_ascii_case(name))
    });
    let first = matches.next();
    if matches.next().is_some() {
        return Err(());
    }
    Ok(first.map(|(id, _)| id.as_str()))
}

/// Canonical form for comparing both model output and resumed history.
pub(crate) fn proposal(id: &str) -> FromAnAgent {
    FromAnAgent::Propose {
        verb: "open_application".into(),
        given: vec![Argument::of("application", Given::text(id))],
    }
}

/// The only optional follow-up is observing the same application's window.
pub(crate) fn observe(id: &str) -> FromAnAgent {
    FromAnAgent::Read {
        verb: alo_instructing::working_in_an_application::READ_WINDOW.into(),
        given: vec![Argument::of("application", Given::text(id))],
    }
}

/// The daemon confirms the launch request, not window readiness. A failed
/// observation must never authorize another launch or a file operation.
pub(crate) fn confirmed(id: &str, history: &[AStep]) -> bool {
    let Some((step, rest)) = history.split_first() else {
        return false;
    };
    proposal(id)
        .written()
        .is_ok_and(|line| step.matches_request(&line))
        && crate::window_controls::executed(step) == Some(Done::of_an_application_act("open", id))
        && match rest {
            [] => true,
            [read] => observe(id)
                .written()
                .is_ok_and(|line| read.matches_request(&line)),
            _ => false,
        }
}

/// Recognize a terminal description only. The subject must still pass target().
pub(crate) fn description_subject(request: &str) -> Option<String> {
    let lower = request.trim().to_ascii_lowercase();
    let sentence = lower.strip_suffix('.').unwrap_or(&lower);
    [
        " and tell me what its window shows",
        " and describe its window",
    ]
    .into_iter()
    .find_map(|ending| sentence.strip_suffix(ending).map(str::to_owned))
}

/// Quote a small sample of accessible labels, never editable field values.
/// No window content is parsed as a request or sent for another inference.
pub(crate) fn describe(id: &str, answer: &alo_protocol::ToAnAgent) -> Option<String> {
    let alo_protocol::ToAnAgent::Did(Done::WindowsShowed {
        application,
        windows,
        ..
    }) = answer
    else {
        return None;
    };
    let [window] = windows.as_slice() else {
        return None;
    };
    if application != id {
        return None;
    }
    if id == "org.kde.dolphin"
        && let Some(files) = crate::explicit_file::visible_files(window, "")
    {
        return Some(format!("Dolphin shows “{files}”."));
    }
    let mut labels = Vec::new();
    for raw in std::iter::once(&window.title).chain(
        window
            .things
            .iter()
            .filter(|t| {
                !t.cut_short
                    && t.cannot_be_read.is_none()
                    && matches!(t.is.as_str(), "button" | "label" | "menu item" | "tab")
            })
            .map(|t| &t.name),
    ) {
        let label = raw.trim();
        if label.is_empty()
            || label.contains(char::is_control)
            || label.chars().count() > 80
            || labels.contains(&label)
        {
            continue;
        }
        labels.push(label);
        if labels.len() == 4 {
            break;
        }
    }
    if labels.is_empty() {
        return None;
    }
    Some(format!("The window shows “{}”.", labels.join("”, “")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alo_instructing::TheApplicationsInstalled;

    #[test]
    fn only_a_unique_installed_name_is_a_launch() {
        let reach = WhatItMayReach::nothing().with_these_applications(Some(
            TheApplicationsInstalled::of([
                ("org.example.Reader", Some("Books")),
                ("org.other.Books", Some("Library")),
                ("org.example.Editor", Some("Notepad")),
                ("org.example.More", Some("Editor Plus")),
            ]),
        ));
        assert_eq!(target("Open Books.", &reach), Err(()));
        assert_eq!(
            target("open NOTEPAD", &reach),
            Ok(Some("org.example.Editor"))
        );
        assert_eq!(
            target("Open Reader.", &reach),
            Ok(Some("org.example.Reader"))
        );
        for text in [
            "Close Reader",
            "Open Editor Plus",
            "Open notes.txt",
            "Open Reader and print",
            "Open Missing",
            "Open .",
        ] {
            assert_eq!(target(text, &reach), Ok(None), "{text}");
        }
        assert_eq!(target("Open Reader", &WhatItMayReach::not_said()), Ok(None));
    }
}

#[cfg(test)]
mod description_tests {
    use super::*;
    use alo_protocol::{AWindowShowed, OneThingShown, ToAnAgent};

    #[test]
    fn only_bounded_distinct_readable_labels_are_quoted() {
        let label = |name: &str| OneThingShown {
            is: "label".into(),
            name: name.into(),
            shows: Some("private".into()),
            greyed_out: false,
            on: None,
            cannot_be_read: None,
            cut_short: false,
            selected: None,
            value: None,
        };
        let window = |things| AWindowShowed {
            title: String::new(),
            things,
        };
        let reply = |windows| {
            ToAnAgent::Did(Done::WindowsShowed {
                application: "app".into(),
                windows,
                not_all_read: true,
                told: vec![],
            })
        };
        let listing = |app: &str, things| {
            ToAnAgent::Did(Done::WindowsShowed {
                application: app.into(),
                windows: vec![window(things)],
                not_all_read: true,
                told: vec![],
            })
        };
        let file = |name| OneThingShown {
            is: "item".into(),
            ..label(name)
        };
        let dolphin = "org.kde.dolphin";
        let entries = vec![
            label("Back"),
            label("Forward"),
            label("View Settings"),
            label("Home"),
            file("Map.png"),
            file("Map.png"),
            file("note.txt"),
            OneThingShown {
                cut_short: true,
                ..file("private.txt")
            },
        ];
        assert_eq!(
            describe(dolphin, &listing(dolphin, entries.clone())).as_deref(),
            Some("Dolphin shows “Map.png”, “note.txt”.")
        );
        assert_eq!(
            describe("app", &listing("app", entries)).as_deref(),
            Some("The window shows “Back”, “Forward”, “View Settings”, “Home”.")
        );
        assert_eq!(
            describe(dolphin, &listing(dolphin, vec![label("Home")])).as_deref(),
            Some("The window shows “Home”.")
        );
        let mut things = vec![
            label(" "),
            label("a\nb"),
            label(&"x".repeat(81)),
            OneThingShown {
                cut_short: true,
                ..label("partial")
            },
            OneThingShown {
                cannot_be_read: Some("hidden".into()),
                ..label("secret")
            },
            OneThingShown {
                is: "entry".into(),
                ..label("input")
            },
        ];
        assert_eq!(describe("app", &reply(vec![window(things.clone())])), None);
        things.extend([
            label(&"a".repeat(80)),
            label("B"),
            label(" B "),
            label("C"),
            label("D"),
            label("E"),
        ]);
        let shown = window(things);
        assert_eq!(
            describe("app", &reply(vec![shown.clone(), shown.clone()])),
            None
        );
        assert_eq!(
            describe("app", &reply(vec![shown])),
            Some(format!(
                "The window shows “{}”, “B”, “C”, “D”.",
                "a".repeat(80)
            ))
        );
    }
}
