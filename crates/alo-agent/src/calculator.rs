//! A bounded native plan for explicit, short integer operations. A language
//! model can guess the result even when a button failed. Check every digit
//! and the final display independently, without clearing the person's work.
use alo_capability::{Given, Verbs};
use alo_instructing::{
    AStep, TheWindowOffered,
    working_in_an_application::{ACTIVATE_CONTROL, READ_WINDOW},
};
use alo_protocol::{Argument, Done, FromAnAgent, ToAnAgent};

/// Only the expression and expected evidence, never authority to press.
pub(crate) struct Calculation {
    /// Key names, ending in equals.
    keys: String,
    /// Expected display before each key and after equals.
    displays: Vec<String>,
}

impl Calculation {
    /// Accept a whole instruction only. Other requests use the regular agent.
    pub(crate) fn requested(
        window: &TheWindowOffered,
        request: &str,
        verbs: &Verbs,
    ) -> Option<Self> {
        if window.application() != "galculator" || window.title() != "galculator" {
            return None;
        }
        verbs.of(READ_WINDOW)?;
        verbs.of(ACTIVATE_CONTROL)?;
        let text = request.trim().trim_end_matches('.').to_ascii_lowercase();
        let body = text.strip_prefix("calculate ")?;
        let expr = body.strip_suffix(" in this window").unwrap_or(body);
        let at = expr.find(['+', '-', '*'])?;
        let (left, rest) = expr.split_at(at);
        let (op, right) = rest.split_at(1);
        let a = left.trim().parse::<u16>().ok()?;
        let b = right.trim().parse::<u16>().ok()?;
        let keys = format!("{a}{op}{b}=");
        // One initial read and one final check in the ordinary eight rounds.
        if keys.len() > 6 || left.trim() != a.to_string() || right.trim() != b.to_string() {
            return None;
        }
        let result = match op {
            "+" => a.checked_add(b)?,
            "-" => a.checked_sub(b)?,
            "*" => a.checked_mul(b)?,
            _ => return None,
        };
        let mut displays = vec!["0".into()];
        for (i, digits) in [left.trim(), right.trim()].into_iter().enumerate() {
            for end in 1..=digits.len() {
                displays.push(digits[..end].to_owned());
            }
            if i == 0 {
                // An operator leaves the first operand visible.
                displays.push(digits.to_owned());
            }
        }
        displays.push(result.to_string());
        Some(Self { keys, displays })
    }

    /// The result is shown only after a matching final read.
    pub(crate) fn equation(&self) -> String {
        format!(
            "{}{}",
            self.keys,
            self.displays.last().cloned().unwrap_or_default()
        )
    }

    /// Derive the next proposal from confirmed results, including after a
    /// person answered an approval. A missing reply never replays a key.
    pub(crate) fn next(&self, steps: &[AStep]) -> Result<Option<FromAnAgent>, &'static str> {
        let app = Argument::of("application", Given::text("galculator"));
        if steps.is_empty() {
            return Ok(Some(FromAnAgent::Read {
                verb: READ_WINDOW.into(),
                given: vec![app],
            }));
        }
        let unknown = "The calculator display could not be verified. No further keys were pressed.";
        if steps.len().is_multiple_of(2) {
            return Err(unknown);
        }
        for (index, step) in steps.iter().skip(1).step_by(2).enumerate() {
            let Some(Done::Pressed {
                application,
                kind,
                name,
                unanswered: false,
            }) = crate::window_controls::executed(step)
            else {
                return Err(unknown);
            };
            if application != "galculator"
                || kind != "button"
                || self.keys.get(index..=index) != Some(name.as_str())
            {
                return Err(unknown);
            }
        }
        let index = steps.len() / 2;
        let ToAnAgent::Did(Done::WindowsShowed {
            application,
            windows,
            not_all_read: false,
            ..
        }) = ToAnAgent::read(steps.last().ok_or(unknown)?.what_came_back()).map_err(|_| unknown)?
        else {
            return Err(unknown);
        };
        let [w] = windows.as_slice() else {
            return Err(unknown);
        };
        let mut values = w
            .things
            .iter()
            .filter(|t| t.is == "field" && !t.cut_short && t.cannot_be_read.is_none())
            .filter_map(|t| t.shows.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty());
        if application != "galculator"
            || w.title != "galculator"
            || values.next() != Some(self.displays.get(index).ok_or(unknown)?.as_str())
            || values.next().is_some()
        {
            return Err(unknown);
        }
        Ok(self
            .keys
            .get(index..=index)
            .map(|name| FromAnAgent::Propose {
                verb: ACTIVATE_CONTROL.into(),
                given: vec![
                    app,
                    Argument::of("kind", Given::text("button")),
                    Argument::of("name", Given::text(name)),
                ],
            }))
    }
}
