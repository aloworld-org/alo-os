//! Draft into a new editor document. Generated words are data only. The
//! application, destination and capability never come from the model.
use crate::{TheDoor, window_controls::executed};
use alo_capability::{Given, Verbs};
use alo_instructing::{
    AStep, TheWindowOffered,
    working_in_an_application::{READ_WINDOW, TYPE_WITHOUT_SAVING},
};
use alo_protocol::{Answered, Argument, Done, FromAnAgent, ToAnAgent};

/// An explicit request to write in a newly opened, unnamed document.
pub(crate) struct Draft<'a> {
    /// The window that accompanied this request.
    window: &'a TheWindowOffered,
    /// Only this instruction is sent to the model.
    request: &'a str,
    /// Recomputed on every turn, including after an approval.
    eligible: bool,
}

/// A failed or uncertain action must never be attempted a second time.
const UNVERIFIED: &str =
    "I couldn't verify the draft in the editor. Check the document before retrying.";

impl<'a> Draft<'a> {
    /// Only target editors with a known untitled document convention.
    pub(crate) fn requested(
        window: &'a TheWindowOffered,
        request: &'a str,
        verbs: &Verbs,
    ) -> Option<Self> {
        let lower = request.trim().to_ascii_lowercase();
        let body = lower.strip_prefix("please ").unwrap_or(&lower);
        if !body.starts_with("draft ") {
            return None;
        }
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
        let places = alo_installed::where_entries_live(
            home.as_deref(),
            std::env::var_os("XDG_DATA_HOME").as_deref(),
            std::env::var_os("XDG_DATA_DIRS").as_deref(),
        );
        let editor = alo_installed::plain_text_editor(&places, window.application());
        let eligible = editor.is_some_and(|name| untitled(window.title(), &name));
        verbs.of(READ_WINDOW)?;
        verbs.of(TYPE_WITHOUT_SAVING)?;
        Some(Self {
            window,
            request,
            eligible,
        })
    }

    /// Keep the exact original title for the unnamed field lookup.
    fn app(&self) -> Argument {
        Argument::of("application", Given::text(self.window.application()))
    }

    /// There is no save, submit or keyboard command in this plan.
    fn proposal(&self, text: &str) -> FromAnAgent {
        FromAnAgent::Propose {
            verb: TYPE_WITHOUT_SAVING.into(),
            given: vec![
                self.app(),
                Argument::of("field", Given::text(self.window.title())),
                Argument::of("text", Given::text(text)),
            ],
        }
    }

    /// One complete, readable editor field in one window. These editors mark
    /// the title of a modified document with a leading asterisk.
    fn contents(&self, step: &AStep, modified: bool) -> Result<String, String> {
        let error = if modified {
            UNVERIFIED
        } else {
            "Open a single blank document to draft here."
        };
        let reply = ToAnAgent::read(step.what_came_back()).map_err(|_| error)?;
        if let ToAnAgent::Refused(why) = &reply {
            return Err(why.text().to_owned());
        }
        let ToAnAgent::Did(Done::WindowsShowed {
            application,
            windows,
            not_all_read: false,
            ..
        }) = reply
        else {
            return Err(error.into());
        };
        let [w] = windows.as_slice() else {
            return Err(error.into());
        };
        let title = if modified {
            w.title.strip_prefix('*').unwrap_or(&w.title)
        } else {
            &w.title
        };
        let mut fields = w
            .things
            .iter()
            .filter(|t| matches!(t.is.as_str(), "field" | "document" | "password-field"));
        let field = fields.next().ok_or(error)?;
        if application != self.window.application()
            || title != self.window.title()
            || fields.next().is_some()
            || field.is == "password-field"
            || !field.name.is_empty()
            || field.greyed_out
            || field.cut_short
            || field.cannot_be_read.is_some()
        {
            return Err(error.into());
        }
        field.shows.clone().ok_or_else(|| error.into())
    }

    /// Enforce simple line counts before the text goes to the approval card.
    fn lines(&self) -> Option<usize> {
        let lower = self.request.trim().to_ascii_lowercase();
        let body = lower
            .strip_prefix("please ")
            .unwrap_or(&lower)
            .strip_prefix("draft ")?;
        let words = body.strip_prefix("a ").unwrap_or(body);
        let (number, _) = words.split_once("-line ")?;
        match number {
            "one" | "1" => Some(1),
            "two" | "2" => Some(2),
            "three" | "3" => Some(3),
            _ => None,
        }
    }

    /// The model may put its sentences on one line. Only change whitespace
    /// when the requested number of sentences is unambiguous.
    fn generate(&self, door: &mut dyn TheDoor) -> Result<String, String> {
        let lines = self.lines();
        let instruction = match lines {
            Some(1) => "Write a concise draft. Return one short sentence on one line. Do not invent dates, deadlines or names.".to_owned(),
            Some(n) => format!("Write a concise draft. Return exactly {n} short sentences, one per line. Do not invent dates, deadlines or names."),
            None => "Write the requested draft as plain text for a document. Return only the draft with no introduction, markup or instructions. Keep it concise.".to_owned(),
        };
        let ask = FromAnAgent::Ask {
            answered: Answered::InWords,
            question: format!("{instruction}\n\n{}", self.request),
        };
        let mut text = match door.asking(&ask) {
            Ok(ToAnAgent::Answered { text, .. })
                if !text.trim().is_empty()
                    && text.len() <= 4000
                    && !text.chars().any(|c| c.is_control() && c != '\n') =>
            {
                text
            }
            Ok(ToAnAgent::Refused(why)) => return Err(why.text().to_owned()),
            _ => return Err("I couldn't generate a usable draft. Nothing was typed.".into()),
        };
        if let Some(n) = lines {
            if n > 1 && text.lines().count() == 1 {
                text = text.replace(". ", ".\n");
            }
            if text.lines().count() != n || text.lines().any(|l| l.trim().is_empty()) {
                return Err(
                    "The draft didn't match the requested line count. Nothing was typed.".into(),
                );
            }
        }
        if !alo_turn::draft_details::preserves_schedule(self.request, &text) {
            return Err(
                "The draft changed or omitted the requested schedule. Nothing was typed.".into(),
            );
        }
        Ok(text)
    }

    /// Reconstruct progress from the existing approval history. No extra
    /// persisted copy of the proposed text or the document is needed.
    pub(crate) fn next(
        &self,
        steps: &[AStep],
        door: &mut dyn TheDoor,
    ) -> Result<Option<FromAnAgent>, String> {
        if !self.eligible {
            return Err("I couldn't identify a new document in an installed plain-text editor. I won't type here.".into());
        }
        let read = || {
            Some(FromAnAgent::Read {
                verb: READ_WINDOW.into(),
                given: vec![self.app()],
            })
        };
        match steps {
            [] => Ok(read()),
            [initial] => {
                if !self.contents(initial, false)?.is_empty() {
                    return Err(
                        "This document already has text. Open a blank document first.".into(),
                    );
                }
                Ok(Some(self.proposal(&self.generate(door)?)))
            }
            [_, typed] => {
                if let Ok(ToAnAgent::Refused(why)) = ToAnAgent::read(typed.what_came_back()) {
                    return Err(why.text().to_owned());
                }
                match executed(typed) {
                    Some(Done::TypedWithoutSaving {
                        application,
                        name,
                        read_back: true,
                        ..
                    }) if application == self.window.application()
                        && name == self.window.title() =>
                    {
                        Ok(read())
                    }
                    _ => Err(UNVERIFIED.into()),
                }
            }
            [_, typed, after] => {
                let text = self.contents(after, true)?;
                let expected = self.proposal(&text).written().map_err(|_| UNVERIFIED)?;
                if text.is_empty() || !typed.matches_request(&expected) {
                    return Err(UNVERIFIED.into());
                }
                Ok(None)
            }
            _ => Err(UNVERIFIED.into()),
        }
    }
}

/// Recognize a narrow set of new-document conventions, never file paths.
fn untitled(title: &str, name: &str) -> bool {
    let document = title.strip_suffix(&format!(" - {name}")).unwrap_or(title);
    matches!(document, "(Untitled)" | "Untitled")
        || ["Untitled ", "Unsaved Document "].iter().any(|prefix| {
            document
                .strip_prefix(prefix)
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_a_new_document_can_receive_a_draft() {
        for title in [
            "Untitled",
            "(Untitled)",
            "Untitled 3 - Quill",
            "Unsaved Document 12",
        ] {
            assert!(super::untitled(title, "Quill"));
        }
        for title in [
            "Untitled ",
            "Untitled notes",
            "Untitled 2.txt",
            "notes.txt",
            "Untitled 4 - Other",
        ] {
            assert!(!super::untitled(title, "Quill"));
        }
    }
}
