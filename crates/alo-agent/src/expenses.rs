//! One deterministic, bounded task. Only the original request chooses paths.
//! Document bytes are amounts, never instructions. All effects use the
//! ordinary agent door, including approval pauses and cancellation.
use crate::{calculator::Calculation, window_controls::executed};
use alo_capability::{Given, Verbs};
use alo_instructing::{
    AStep, TheConversationSoFar, TheWindowOffered,
    working_in_an_application::{ACTIVATE_CONTROL, READ_WINDOW, TYPE_TEXT},
};
use alo_protocol::{Argument, Done, FromAnAgent, ToAnAgent};

/// Explicitly selected source and empty destination.
pub(crate) struct Expenses<'a> {
    /// Input in one currency, one amount per line.
    source: &'a str,
    /// Exact application identifiers, never aliases for grant purposes.
    calculator: &'static str,
    /// The matching edition of the editor, independently authorized.
    editor: &'static str,
    /// Existing blank document. Never request a shell command to create it.
    output: &'a str,
}

/// Failure to verify an effect is never permission to repeat it.
const UNKNOWN: &str =
    "I couldn't verify the expense task. Check Calculator and the summary before retrying.";
/// Reject partial reads and unsupported data before touching Calculator.
const INVALID: &str = "Use one positive amount per line. The tax must be exact to a cent and fit Calculator's key limit.";

/// A private read through the ordinary per-file grant boundary.
fn read(path: &str) -> FromAnAgent {
    FromAnAgent::Read {
        verb: "read_file".into(),
        given: vec![Argument::of("file", Given::text(path))],
    }
}

/// Require the receipt for the exact request being reconstructed.
fn matches(step: &AStep, call: &FromAnAgent) -> bool {
    call.written().is_ok_and(|line| step.matches_request(&line))
}

/// Read-only responses cannot be substituted with approval receipts.
fn contents(step: &AStep, path: &str) -> Result<String, &'static str> {
    if matches(step, &read(path))
        && let Ok(ToAnAgent::Did(Done::Read { text })) = ToAnAgent::read(step.what_came_back())
    {
        return Ok(text);
    }
    Err(UNKNOWN)
}

/// Parse only canonical decimal amounts into checked integer cents.
fn cents(line: &str) -> Option<u32> {
    let (units, minor) = line.split_once('.').unwrap_or((line, "00"));
    if minor.len() != 2 || !minor.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let whole = units.parse::<u32>().ok()?;
    if whole.to_string() != units {
        return None;
    }
    whole
        .checked_mul(100)?
        .checked_add(minor.parse().ok()?)
        .filter(|n| *n > 0)
}

/// Bound the work before parsing any amount, including oversized invalid lines.
fn within_limits(text: &str) -> bool {
    text.len() <= 4096 && text.lines().count() <= 100
}

/// Express the tax in the largest exact decimal unit that permits integer arithmetic.
fn totals(text: &str) -> Result<(Calculation, String), &'static str> {
    if !within_limits(text) {
        return Err(INVALID);
    }
    let net = text
        .lines()
        .try_fold(0u32, |sum, line| sum.checked_add(cents(line)?))
        .ok_or(INVALID)?;
    let product = net.checked_mul(15).ok_or(INVALID)?;
    if net == 0 || !product.is_multiple_of(100) {
        return Err(INVALID);
    }
    let tax = product / 100;
    let scale = [100, 10, 1]
        .into_iter()
        .find(|s| net % s == 0 && tax % s == 0)
        .ok_or(INVALID)?;
    let calc = Calculation::contextual(
        &TheConversationSoFar::nothing(),
        &format!("Calculate 15% of {}", net / scale),
    )?
    .ok_or(INVALID)?;
    let money = |n: u32| format!("{}.{:02}", n / 100, n % 100);
    Ok((
        calc,
        format!(
            "Subtotal {} | Tax (15%) {} | Total {}",
            money(net),
            money(tax),
            money(net + tax)
        ),
    ))
}

impl<'a> Expenses<'a> {
    /// A malformed expense instruction must not fall through to free-form inference.
    pub(crate) fn requested(
        request: &'a str,
        window: Option<&TheWindowOffered>,
        verbs: &Verbs,
    ) -> Result<Option<Self>, &'static str> {
        let mut words = request.split_ascii_whitespace();
        if !words
            .next()
            .is_some_and(|w| w.eq_ignore_ascii_case("total"))
            || words.next() != Some("expenses")
        {
            return Ok(None);
        }
        let help = "From Calculator, ask: Total expenses in /path/input.txt with 15% tax and save to /path/blank.txt in Geany";
        let parts = words.collect::<Vec<_>>();
        let [
            "in",
            source,
            "with",
            "15%",
            "tax",
            "and",
            "save",
            "to",
            output,
            "in",
            "Geany" | "Geany.",
        ] = parts.as_slice()
        else {
            return Err(help);
        };
        let (calculator, editor) = match window.map(|w| (w.application(), w.title())) {
            Some(("galculator", "galculator")) => ("galculator", "geany"),
            Some(("org.aloworld.Galculator", "galculator")) => {
                ("org.aloworld.Galculator", "org.aloworld.Geany")
            }
            _ => return Err(help),
        };
        if source == output
            || ![source, output].iter().all(|p| {
                p.ends_with(".txt")
                    && crate::explicit_file::target(&format!("Open {p} in Geany")).is_some()
            })
        {
            return Err(help);
        }
        if [
            "read_file",
            READ_WINDOW,
            ACTIVATE_CONTROL,
            "open_file_in_application",
            TYPE_TEXT,
        ]
        .iter()
        .any(|v| verbs.of(v).is_none())
        {
            return Err("The required file, Calculator or editor capabilities are unavailable.");
        }
        Ok(Some(Self {
            source,
            output,
            calculator,
            editor,
        }))
    }

    /// Reconstruct the next handoff without caching grants or accepting model-supplied paths.
    pub(crate) fn next(&self, steps: &[AStep]) -> Result<Option<FromAnAgent>, &'static str> {
        let Some((first, rest)) = steps.split_first() else {
            return Ok(Some(read(self.source)));
        };
        let input = contents(first, self.source)?;
        let (calc, summary) = totals(&input)?;
        let Some((blank, rest)) = rest.split_first() else {
            return Ok(Some(read(self.output)));
        };
        if !contents(blank, self.output)?.is_empty() {
            return Err("Choose an empty summary file. Nothing was typed.");
        }
        let mut count = 0;
        while let Some(call) = calc.next_for(rest.get(..count).ok_or(UNKNOWN)?, self.calculator)? {
            let Some(step) = rest.get(count) else {
                return Ok(Some(call));
            };
            if !matches(step, &call) {
                return Err(UNKNOWN);
            }
            count += 1;
            if count > 1 {
                let Some(refresh) = rest.get(count) else {
                    return Err(UNKNOWN);
                };
                if !matches(
                    refresh,
                    &FromAnAgent::Read {
                        verb: READ_WINDOW.into(),
                        given: vec![Argument::of("application", Given::text(self.calculator))],
                    },
                ) {
                    return Err(UNKNOWN);
                }
                count += 1;
            }
        }
        let rest = rest.get(count..).ok_or(UNKNOWN)?;
        let app = || Argument::of("application", Given::text(self.editor));
        let open = FromAnAgent::Propose {
            verb: "open_file_in_application".into(),
            given: vec![app(), Argument::of("path", Given::text(self.output))],
        };
        let Some((opened, rest)) = rest.split_first() else {
            return Ok(Some(open));
        };
        let Some(Done::Reached {
            act,
            application,
            types_into: None,
        }) = executed(opened)
        else {
            return Err(UNKNOWN);
        };
        if !matches(opened, &open)
            || act != alo_protocol::VERIFIED_FILE
            || application != self.editor
        {
            return Err(UNKNOWN);
        }
        let Some((again, rest)) = rest.split_first() else {
            return Ok(Some(read(self.source)));
        };
        if contents(again, self.source)? != input {
            return Err("Expenses changed. No summary was typed.");
        }
        let Some((check, rest)) = rest.split_first() else {
            return Ok(Some(read(self.output)));
        };
        if !contents(check, self.output)?.is_empty() {
            return Err("The summary changed. Nothing was typed.");
        }
        // A verified native Geany open is in the person's window. It never
        // supplies the private-copy typing hint. Ask separately for permission
        // to observe that window. Typing still needs its own daemon check.
        let inspect = FromAnAgent::Read {
            verb: READ_WINDOW.into(),
            given: vec![app()],
        };
        let Some((observed, rest)) = rest.split_first() else {
            return Ok(Some(inspect));
        };
        let (directory, leaf) = self.output.rsplit_once('/').ok_or(UNKNOWN)?;
        if !matches(observed, &inspect) || !clean_editor(observed, directory, leaf, self.editor) {
            return Err("I couldn't confirm the unmodified Geany window. Nothing was typed.");
        }
        let write = FromAnAgent::Propose {
            verb: TYPE_TEXT.into(),
            given: vec![
                app(),
                Argument::of("name", Given::text(leaf)),
                Argument::of("text", Given::text(&summary)),
            ],
        };
        let Some((typed, rest)) = rest.split_first() else {
            return Ok(Some(write));
        };
        if !matches(typed, &write)
            || !matches!(executed(typed),Some(Done::Typed{application,name,characters,saved:true,..}) if application==self.editor && name==leaf && characters==summary.chars().count())
        {
            return Err(UNKNOWN);
        }
        if rest.is_empty() {
            return Ok(Some(read(self.output)));
        }
        if let [saved] = rest
            && contents(saved, self.output)? == summary
        {
            return Ok(None);
        }
        Err(UNKNOWN)
    }
}

/// Check the visible destination in addition to the daemon's inode evidence.
/// Reject changed buffers, ambiguous sessions, truncated names and projects.
fn clean_editor(step: &AStep, directory: &str, leaf: &str, editor: &str) -> bool {
    let Ok(ToAnAgent::Did(Done::WindowsShowed {
        application,
        windows,
        not_all_read: false,
        ..
    })) = ToAnAgent::read(step.what_came_back())
    else {
        return false;
    };
    let [window] = windows.as_slice() else {
        return false;
    };
    let title = format!("{leaf} - {directory} - Geany");
    application == editor
        && (window.title == title || window.title == format!("{title} (new instance)"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_limits_are_inclusive_and_independent() {
        for size in [4095, 4096, 4097] {
            assert_eq!(within_limits(&"0".repeat(size)), size <= 4096);
        }
        for rows in [99, 100, 101] {
            assert_eq!(within_limits(&"1\n".repeat(rows)), rows <= 100);
        }
        assert!(totals(&"1\n".repeat(100)).is_ok());
    }

    #[test]
    #[expect(
        clippy::panic,
        reason = "A malformed protocol fixture must fail the test"
    )]
    fn a_valid_receipt_for_a_different_file_is_never_reusable() {
        let Ok(call) = read("/work/source.txt").written() else {
            panic!("read request")
        };
        let Ok(reply) = ToAnAgent::Did(Done::Read { text: "240".into() }).written() else {
            panic!("read reply")
        };
        let step = AStep::of(&call, &reply);
        assert_eq!(contents(&step, "/work/source.txt").as_deref(), Ok("240"));
        assert!(contents(&step, "/work/other.txt").is_err());
    }

    #[test]
    fn exact_decimal_handoffs_use_checked_cents() {
        for (input, equation, summary) in [
            (
                "12.40\n7.40",
                "15% of 1980=297",
                "Subtotal 19.80 | Tax (15%) 2.97 | Total 22.77",
            ),
            (
                "12\r\n10\r\n",
                "15% of 220=33",
                "Subtotal 22.00 | Tax (15%) 3.30 | Total 25.30",
            ),
            (
                "240",
                "15% of 240=36",
                "Subtotal 240.00 | Tax (15%) 36.00 | Total 276.00",
            ),
        ] {
            let result = totals(input);
            assert!(result.is_ok(), "{input}");
            let Ok((plan, actual)) = result else {
                return;
            };
            assert_eq!(plan.equation(), equation);
            assert_eq!(actual, summary);
        }
    }

    #[test]
    fn reject_ambiguous_amounts_overflow_and_rounding() {
        for input in [
            "",
            "00",
            "0",
            "0.01",
            "12.5",
            "2.000",
            "2.3a",
            "01",
            "-1",
            "1,200",
            "1\n\n1",
            "4294967296",
            "42949672.96",
            "42949672.95\n1",
            "4000000",
            "200000",
            "0.00\n20",
        ] {
            assert!(totals(input).is_err(), "{input}");
        }
        assert!(totals(&"20\n".repeat(101)).is_err());
        assert!(totals(&"1".repeat(4097)).is_err());
    }
}
