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
        let text = request
            .trim()
            .trim_end_matches(['.', '?'])
            .to_ascii_lowercase();
        let body = text.strip_prefix("please ").unwrap_or(&text);
        let expr = body.strip_suffix(" in this window").unwrap_or(body);
        let words: Vec<_> = expr.split_whitespace().collect();
        let (left, op, right) = match words.as_slice() {
            ["multiply", a, "by", b] | ["what", "is", a, "times", b] => (*a, "*", *b),
            ["add", a, "and", b] | ["what", "is", a, "plus", b] => (*a, "+", *b),
            ["subtract", b, "from", a] | ["what", "is", a, "minus", b] => (*a, "-", *b),
            _ => {
                let formula = expr
                    .strip_prefix("calculate ")
                    .or_else(|| expr.strip_prefix("what is "))?;
                let at = formula.find(['+', '-', '*'])?;
                let (left, rest) = formula.split_at(at);
                let (op, right) = rest.split_at(1);
                (left, op, right)
            }
        };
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

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "Invalid fixtures are test failures")]
mod tests {
    use super::*;
    use crate::window_controls::{check, refresh};
    use alo_protocol::ToAPerson;

    #[test]
    fn the_native_plan_needs_both_identifiers_and_fits_the_round_budget() {
        let verbs = alo_turn::the_verbs_a_whole_machine_offers().unwrap();
        let plan = |title, app, task| {
            Calculation::requested(&TheWindowOffered::of(title, app).unwrap(), task, &verbs)
        };
        let app = "galculator";
        assert!(plan("Other", app, "Calculate 1+2").is_none());
        assert!(plan(app, "other", "Calculate 1+2").is_none());
        assert_eq!(
            plan(app, app, "Calculate 12+34").unwrap().equation(),
            "12+34=46"
        );
        for task in ["Calculate 123+45", "Calculate 01+2", "Calculate 1+02"] {
            assert!(plan(app, app, task).is_none(), "{task}");
        }
    }

    /// A daemon observation including a button and a readable display.
    fn observed(title: &str, app: &str, field: serde_json::Value) -> AStep {
        let line = serde_json::json!({"format":1,"tells":{"did":{"windows-showed":{
            "application":app,"not_all_read":false,"told":[],
            "windows":[{"title":title,"things":[field,{"is":"button","name":"2","greyed-out":false}]}]
        }}}});
        let reply = ToAnAgent::read(&line.to_string()).unwrap();
        AStep::of("read", &reply.written().unwrap())
    }

    /// A real approval result in the format used when resuming a turn.
    fn pressed(app: &str, kind: &str, name: &str) -> AStep {
        let reply = ToAPerson::Did(Done::of_a_press(app, kind, name, false));
        AStep::of(
            "press",
            &crate::shown_after_an_answer::the_step_after_an_answer(&reply, "Press").unwrap(),
        )
    }

    #[test]
    fn a_resumed_calculation_cannot_advance_on_mismatched_evidence() {
        let app = "galculator";
        let target = TheWindowOffered::of(app, app).unwrap();
        let plan = Calculation::requested(
            &target,
            "Calculate 2+3",
            &alo_turn::the_verbs_a_whole_machine_offers().unwrap(),
        )
        .unwrap();
        let field = serde_json::json!({"is":"field","name":"","greyed-out":false,"shows":"0"});
        let first = observed(app, app, field.clone());
        let next = plan.next(std::slice::from_ref(&first)).unwrap().unwrap();
        assert!(check(&target, &next, std::slice::from_ref(&first)).is_ok());
        for (title, id) in [("Other", app), (app, "other")] {
            assert!(plan.next(&[observed(title, id, field.clone())]).is_err());
        }
        for (key, value) in [
            ("is", serde_json::json!("button")),
            ("cut-short", serde_json::json!(true)),
            ("cannot-be-read", serde_json::json!("not-described")),
        ] {
            let mut bad = field.clone();
            bad.as_object_mut().unwrap().insert(key.into(), value);
            assert!(plan.next(&[observed(app, app, bad)]).is_err());
        }
        for (title, id) in [("", app), (app, "other")] {
            let offered = TheWindowOffered::of(title, id).unwrap();
            assert!(check(&offered, &next, &[observed(title, id, field.clone())]).is_err());
        }
        let second = observed(
            app,
            app,
            serde_json::json!({"is":"field","name":"","greyed-out":false,"shows":"2"}),
        );
        for (id, kind, name) in [
            ("other", "button", "2"),
            (app, "link", "2"),
            (app, "button", "3"),
        ] {
            let press = pressed(id, kind, name);
            assert_eq!(refresh(&target, &press).is_some(), id == app);
            assert!(plan.next(&[first.clone(), press, second.clone()]).is_err());
        }
    }
}
