//! Person-side expense task. Requires existing Settings permissions. No grants
//! or access levels are changed here. A plan lives for one connection only.
use alo_capability::{Ask, Grantee, HowCodeRuns};
use alo_changing::{Answering, AskingWhatIsWanted, TheDaemonsDoor};
use alo_protocol::{
    Done, Standing, Touched,
    what_the_agent_says_back::{
        AN_APPLICATION_WAS_REFUSED, THE_APPLICATION_WAS_GIVEN, THE_REPLY_WAITS,
        the_answer_follows_line, the_change_said_to_be_waiting,
    },
};
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    path::Path,
    process::{Child, Command, Stdio},
    time::Duration,
};

/// The only supported calculator sandbox.
const CALC: &str = "org.aloworld.Galculator";
/// The exact native editor integration.
const EDIT: &str = "org.aloworld.Geany";
/// Stop instead of repeating an uncertain operation.
const HALT: &str = "Stopped. Check Calculator and the document before starting another task.";
/// Fail closed at each boundary.
fn require(ok: bool) -> io::Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::Error::other(HALT))
    }
}
/// Bound work before parsing any numbers, even malformed ones.
fn within_limits(input: &str) -> bool {
    input.len() <= 4096 && input.lines().count() <= 100
}
/// Independent integer calculation of the exact key sequence and save payload.
fn plan(input: &str) -> Option<(String, String)> {
    if !within_limits(input) {
        return None;
    }
    let net = input.lines().try_fold(0u32, |sum, line| {
        let (major, minor) = line.split_once('.').unwrap_or((line, "00"));
        let whole = major.parse::<u32>().ok()?;
        if major != whole.to_string()
            || minor.len() != 2
            || !minor.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let amount = whole.checked_mul(100)?.checked_add(minor.parse().ok()?)?;
        sum.checked_add(amount).filter(|_| amount > 0)
    })?;
    if net == 0 || !net.is_multiple_of(20) {
        return None;
    }
    let tax = net / 20 * 3;
    let unit = [100, 10, 1]
        .into_iter()
        .find(|u| net % u == 0 && tax % u == 0)?;
    let operand = u16::try_from(net / unit).ok()?;
    let keys = format!("{}*3=", operand / 20);
    let money = |n: u32| format!("{}.{:02}", n / 100, n % 100);
    (keys.len() <= 6).then(|| {
        (
            keys,
            format!(
                "Subtotal {} | Tax (15%) {} | Total {}",
                money(net),
                money(tax),
                money(net + tax)
            ),
        )
    })
}
/// A single, non-repeatable step.
#[derive(Clone, Copy)]
enum Step<'a> {
    /// One calculator button.
    Key(&'a str),
    /// Open exactly this blank document.
    Open(&'a str),
    /// Save this exact text to the verified editor.
    Save(&'a str, &'a str),
}
impl Step<'_> {
    /// Validate the daemon's typed description before redeeming its number.
    fn permits(self, c: &Standing) -> bool {
        if c.from().is_some() || c.lapses_in().is_none() {
            return false;
        }
        match self {
            Self::Key(k) => {
                c.operation() == Some(("accessible.activate_control", k))
                    && c.touches() == [Touched::Application(CALC.into())]
                    && c.texts().is_empty()
            }
            Self::Open(file) => {
                c.operation() == Some(("open_file_in_application", ""))
                    && c.touches().len() == 2
                    && c.touches().contains(&Touched::Application(EDIT.into()))
                    && c.touches().contains(&Touched::Path(file.into()))
                    && c.texts().is_empty()
            }
            Self::Save(name, text) => {
                c.operation() == Some(("accessible.type_text", name))
                    && c.touches() == [Touched::Application(EDIT.into())]
                    && matches!(c.texts(),[t] if t.text()==text)
            }
        }
    }
    /// Require positive evidence before allowing any successor.
    fn verified(self, d: Option<&Done>) -> bool {
        match (self, d) {
            (
                Self::Key(k),
                Some(Done::Pressed {
                    application,
                    name,
                    unanswered: false,
                    ..
                }),
            ) => application == CALC && name == k,
            (
                Self::Open(_),
                Some(Done::Reached {
                    application,
                    act,
                    types_into: None,
                }),
            ) => application == EDIT && act == alo_protocol::VERIFIED_FILE,
            (
                Self::Save(n, t),
                Some(Done::Typed {
                    application,
                    name,
                    characters,
                    saved: true,
                    ..
                }),
            ) => application == EDIT && name == n && *characters == t.len(),
            _ => false,
        }
    }
}
/// Keep document details out of process listings.
fn panel(mode: &str) -> Command {
    let mut cmd = Command::new("/usr/bin/python3");
    cmd.args(["-I", "/usr/libexec/expenses-dialog.py", mode])
        .stdin(Stdio::piped());
    cmd
}
/// Only a deliberate affirmative response starts work.
fn dialog(mode: &str, message: &str) -> io::Result<bool> {
    let mut child = panel(mode).spawn()?;
    child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other(HALT))?
        .write_all(message.as_bytes())?;
    match child.wait()?.code() {
        Some(0) => Ok(true),
        Some(2) => Ok(false),
        _ => Err(io::Error::other(HALT)),
    }
}
/// Require the ordinary per-change daemon path throughout.
fn checking() -> bool {
    matches!(
        alo_remembering::the_level_remembered(Path::new(alo_remembering::THE_LEVEL)),
        Ok(Some(HowCodeRuns::AskingEachTime))
    )
}
/// Resolve every component without following links in the same system call
/// that opens the file. Check the handle we read, even on later rechecks.
fn read(file: &str) -> io::Result<String> {
    use rustix::fs::{CWD, Mode, OFlags, ResolveFlags, openat2};

    require(
        file.ends_with(".txt")
            && file
                .strip_prefix('/')
                .is_some_and(|rest| rest.split('/').all(|part| !matches!(part, "" | "." | "..")))
            && file
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b)),
    )?;
    // A substituted pipe must not block Stop while we check its type.
    let flags = OFlags::RDONLY
        .union(OFlags::CLOEXEC)
        .union(OFlags::NONBLOCK)
        .union(OFlags::NOCTTY);
    let opened = std::fs::File::from(openat2(
        CWD,
        file,
        flags,
        Mode::empty(),
        ResolveFlags::NO_SYMLINKS,
    )?);
    require(opened.metadata()?.is_file())?;
    let mut text = String::new();
    opened.take(4097).read_to_string(&mut text)?;
    Ok(text)
}
/// Read just the single expected pause. No free-form reply can issue authority.
fn pending(
    lines: &mut impl Iterator<Item = io::Result<String>>,
    door: &dyn Answering,
) -> io::Result<Standing> {
    let mut reply = String::new();
    for _ in 0..3 {
        let line = lines.next().ok_or_else(|| io::Error::other(HALT))??;
        if line == THE_REPLY_WAITS {
            let (n, s) =
                the_change_said_to_be_waiting(&reply).ok_or_else(|| io::Error::other(HALT))?;
            let mut cards = door.waiting().unwrap_or_default();
            require(cards.len() == 1)?;
            return cards
                .pop()
                .filter(|c| c.number() == n && c.sentence().text() == s)
                .ok_or_else(|| io::Error::other(HALT));
        }
        reply.push_str(&line);
        reply.push('\n');
    }
    Err(io::Error::other(HALT))
}
/// A missing application grant is a pause before opening the editor. Only
/// Settings can supply it. Continue the same socket, never repeat the keys.
fn wait_for_editor(progress: &mut Child, sock: &mut UnixStream) -> io::Result<()> {
    let send = |progress: &mut Child, message: &str| {
        writeln!(
            progress
                .stdin
                .as_mut()
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, HALT))?,
            "{message}"
        )
    };
    for tick in 0..120 {
        if progress.try_wait()?.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "Stopped before opening Geany.",
            ));
        }
        if tick == 0 {
            send(progress, "Waiting for Geany access in Settings…")?;
        }
        require(checking())?;
        let now = std::time::SystemTime::now();
        if alo_remembering::remembered(&alo_remembering::this_persons_grants(), now)
            .is_ok_and(|g| g.permits(&Grantee::named("alo"), &Ask::Application(EDIT.into()), now))
        {
            send(progress, "Saving and checking your summary…")?;
            return writeln!(sock, "{THE_APPLICATION_WAS_GIVEN}");
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err(io::Error::other(HALT))
}
/// Exact data shown before approval.
struct Task<'a> {
    /// Source file.
    source: &'a str,
    /// Existing blank document.
    output: &'a str,
    /// Input snapshot, never logged.
    input: String,
    /// Ordered calculator operations.
    keys: String,
    /// Exact permitted save.
    summary: String,
}
impl Task<'_> {
    /// One connection and one forward-only iterator. Closing the Stop dialog
    /// prevents the next dispatch, even if a receipt was already in flight.
    fn run(&self, progress: &mut Child, log: &mut Vec<String>) -> io::Result<()> {
        require(progress.try_wait()?.is_none())?;
        let door = TheDaemonsDoor::at(&alo_changing::this_persons_door());
        require(checking() && door.waiting().is_some_and(|c| c.is_empty()))?;
        let mut sock = UnixStream::connect("/run/alo-asking/socket")?;
        sock.set_read_timeout(Some(Duration::from_secs(60)))?;
        writeln!(
            sock,
            "Total expenses in {} with 15% tax and save to {} in Geany\nalo-earlier:\nalo-this-window:{{\"title\":\"galculator\",\"application\":\"{CALC}\"}}\nalo-their-folders:\nalo-full-access:\nalo-their-applications:\n{}",
            self.source,
            self.output,
            the_answer_follows_line()
        )?;
        let mut lines = BufReader::new(sock.try_clone()?).lines().peekable();
        let leaf = self
            .output
            .rsplit('/')
            .next()
            .ok_or_else(|| io::Error::other(HALT))?;
        let steps = self
            .keys
            .as_bytes()
            .chunks(1)
            .filter_map(|b| std::str::from_utf8(b).ok())
            .map(Step::Key)
            .chain([Step::Open(self.output), Step::Save(leaf, &self.summary)]);
        for step in steps {
            if matches!(step, Step::Open(_))
                && matches!(lines.peek(),Some(Ok(line)) if line==AN_APPLICATION_WAS_REFUSED)
            {
                lines.next().transpose()?;
                require(
                    lines.next().transpose()?.as_deref() == Some(THE_REPLY_WAITS)
                        && door.wanted().is_some_and(|ids| ids == [EDIT]),
                )?;
                log.push("Paused before opening Geany".into());
                wait_for_editor(progress, &mut sock)?;
                log.push("Geany access restored. Continuing from Calculator result.".into());
            }
            // Leave time to Stop between independently verified actions.
            std::thread::sleep(Duration::from_secs(1));
            let c = pending(&mut lines, &door)?;
            require(
                step.permits(&c)
                    && read(self.source)? == self.input
                    && read(self.output)?.is_empty()
                    && checking()
                    && progress.try_wait()?.is_none(),
            )?;
            log.push(format!("{} — awaiting confirmation", c.sentence().text()));
            let answer = door
                .approve(c.number())
                .ok_or_else(|| io::Error::other(HALT))?;
            require(answer.was_done() && step.verified(answer.did()))?;
            if let Some(entry) = log.last_mut() {
                *entry = format!("{} — done", c.sentence().text());
            }
            // Allow the native document and display to settle before rereading.
            std::thread::sleep(Duration::from_millis(800));
            require(progress.try_wait()?.is_none())?;
            writeln!(
                sock,
                "{}",
                answer
                    .told_to_the_agent()
                    .ok_or_else(|| io::Error::other(HALT))?
            )?;
        }
        require(
            lines.next().transpose()?.as_deref()
                == Some("Expense summary saved and verified on disk.")
                && read(self.output)? == self.summary,
        )?;
        log.push("Verified saved file on disk".into());
        Ok(())
    }
}
/// Only a confirmed interruption and fresh evidence justify reporting an empty file.
fn outcome(result: &io::Result<()>, summary: &str, output: &str) -> String {
    if result.is_ok() {
        format!("Saved and verified in Geany\n\n{summary}\n\n{output}")
    } else if result
        .as_ref()
        .is_err_and(|e| e.kind() == io::ErrorKind::Interrupted)
        && read(output).is_ok_and(|text| text.is_empty())
    {
        "Stopped before saving. The destination is still empty.".into()
    } else {
        HALT.into()
    }
}
/// Keep activity in memory for inspection without another permission prompt.
fn start(args: &[String]) -> io::Result<()> {
    let [source, output] = args else {
        return Err(io::Error::other(
            "Usage: alo-expenses /absolute/input.txt /absolute/blank.txt",
        ));
    };
    require(checking() && source != output && read(output)?.is_empty())?;
    let input = read(source)?;
    let (keys, summary) = plan(&input)
        .ok_or_else(|| io::Error::other("Use positive amounts with exact tax in cents."))?;
    let task = Task {
        source,
        output,
        input,
        keys,
        summary: summary.clone(),
    };
    if !dialog(
        "ask",
        &format!(
            "Calculate 15% tax in Calculator and save once in Geany?\n\nRead   {source}\nSave   {output}\n\n{summary}\n\nOnly this task. No permissions will be added."
        ),
    )? {
        return Ok(());
    }
    let mut progress = panel("progress").stdout(Stdio::piped()).spawn()?;
    let out = progress
        .stdout
        .take()
        .ok_or_else(|| io::Error::other(HALT))?;
    require(BufReader::new(out).lines().next().transpose()?.as_deref() == Some("ready"))?;
    let mut log = Vec::new();
    let result = task.run(&mut progress, &mut log);
    drop(progress.stdin.take());
    progress.wait()?;
    let message = outcome(&result, &summary, output);
    if dialog("result", &message)? {
        dialog("activity", &log.join("\n"))?;
    }
    result
}
/// Run a single task.
fn main() -> io::Result<()> {
    start(&std::env::args().skip(1).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn bound_bytes_independently_of_lines() {
        assert!(within_limits(&"0".repeat(4096)));
        assert!(!within_limits(&"0".repeat(4097)));
        assert!(within_limits(&"20\n".repeat(100)));
        assert!(!within_limits(&"20\n".repeat(101)));
        assert!(plan(&"20\n".repeat(100)).is_some());
        assert!(plan(&"20\n".repeat(101)).is_none());
    }
    #[test]
    fn exact_cents_and_bounded_keys() {
        assert_eq!(
            plan("160.50\n79.50\n"),
            Some((
                "12*3=".into(),
                "Subtotal 240.00 | Tax (15%) 36.00 | Total 276.00".into()
            ))
        );
        assert_eq!(plan("0.20").map(|p| p.0), Some("1*3=".into()));
        for invalid in [
            "",
            "1.01",
            "12.5",
            "00",
            "20\n0",
            "-1",
            "20\nopen",
            "4294967296",
            "20000",
        ] {
            assert!(plan(invalid).is_none());
        }
    }
    #[test]
    fn scope_is_exact_and_local() -> io::Result<()> {
        let mut card = json!({"texts":[],"number":1,"sentence":{"text":"same","came_from":"the-source"},"lapses_in":5,"touches":[{"application":CALC}],"operation":["accessible.activate_control","1"]});
        let c: Standing = serde_json::from_value(card.clone())?;
        assert!(Step::Key("1").permits(&c));
        assert!(!Step::Key("2").permits(&c));
        assert!(!Step::Key("1").permits(&c.from_a_machine("other")));
        *card
            .get_mut("operation")
            .ok_or_else(|| io::Error::other(HALT))? = json!(["open_file_in_application", ""]);
        *card
            .get_mut("touches")
            .ok_or_else(|| io::Error::other(HALT))? =
            json!([{"application":EDIT},{"path":"/summary.txt"}]);
        let open = serde_json::from_value(card.clone())?;
        assert!(Step::Open("/summary.txt").permits(&open));
        assert!(!Step::Open("/other.txt").permits(&open));
        *card
            .get_mut("operation")
            .ok_or_else(|| io::Error::other(HALT))? =
            json!(["accessible.type_text", "summary.txt"]);
        *card
            .get_mut("touches")
            .ok_or_else(|| io::Error::other(HALT))? = json!([{"application":EDIT}]);
        *card
            .get_mut("texts")
            .ok_or_else(|| io::Error::other(HALT))? = json!([{"argument":"text","text":"exact"}]);
        let save = serde_json::from_value(card.clone())?;
        assert!(Step::Save("summary.txt", "exact").permits(&save));
        assert!(!Step::Save("summary.txt", "changed").permits(&save));
        assert!(!Step::Save("other.txt", "exact").permits(&save));
        *card
            .get_mut("operation")
            .ok_or_else(|| io::Error::other(HALT))? = json!(null);
        assert!(!Step::Save("summary.txt", "exact").permits(&serde_json::from_value(card)?));
        Ok(())
    }

    #[test]
    fn require_a_confirmed_receipt_before_moving_on() {
        let key = Step::Key("2");
        let press = |unanswered| Done::Pressed {
            application: CALC.into(),
            kind: "button".into(),
            name: "2".into(),
            unanswered,
        };
        assert!(key.verified(Some(&press(false))));
        assert!(!key.verified(Some(&press(true))));
        assert!(!Step::Key("1").verified(Some(&press(false))));
        assert!(!key.verified(None));
        let reached = |act: &str| Done::Reached {
            application: EDIT.into(),
            act: act.into(),
            types_into: None,
        };
        let open = Step::Open("/tmp/summary.txt");
        assert!(open.verified(Some(&reached(alo_protocol::VERIFIED_FILE))));
        assert!(!open.verified(Some(&reached("started"))));
        let save = Step::Save("summary.txt", "123");
        let typed = |saved, characters| Done::Typed {
            application: EDIT.into(),
            name: "summary.txt".into(),
            characters,
            saved,
            through_the_tree: false,
        };
        assert!(save.verified(Some(&typed(true, 3))));
        assert!(!save.verified(Some(&typed(false, 3))));
        assert!(!save.verified(Some(&typed(true, 2))));
    }
    #[test]
    fn each_read_rejects_a_replaced_parent_and_non_regular_files() -> io::Result<()> {
        use rustix::fs::{CWD, Mode, mkfifoat};
        use std::os::unix::fs::symlink;

        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let folder = root.join("selected");
        let moved = root.join("moved");
        std::fs::create_dir(&folder)?;
        let file = folder.join("input.txt");
        std::fs::write(&file, "240")?;
        assert_eq!(read(&file.to_string_lossy())?, "240");
        for alias in ["./input.txt", "../selected/input.txt", "/input.txt"] {
            assert!(read(&format!("{}/{alias}", folder.display())).is_err());
        }
        for invalid in ["input.csv", "new line.txt", "input\ncommand.txt"] {
            let path = folder.join(invalid);
            std::fs::write(&path, "240")?;
            assert!(read(&path.to_string_lossy()).is_err());
        }
        std::fs::rename(&folder, &moved)?;
        symlink(&moved, &folder)?;
        assert!(matches!(read(&file.to_string_lossy()), Err(e)
            if e.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error())));

        let pipe = root.join("pipe.txt");
        mkfifoat(CWD, &pipe, Mode::RUSR.union(Mode::WUSR))?;
        assert!(read(&pipe.to_string_lossy()).is_err());
        Ok(())
    }

    #[test]
    fn source_and_destination_are_read_again_without_aliases() -> io::Result<()> {
        use std::os::unix::fs::symlink;
        let dir = std::env::temp_dir()
            .canonicalize()?
            .join(format!("alo-expenses-{}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let file = dir.join("amounts.txt");
        let alias = dir.join("alias.txt");
        std::fs::write(&file, "20")?;
        symlink(&file, &alias)?;
        assert_eq!(read(&file.to_string_lossy())?, "20");
        assert!(read(&alias.to_string_lossy()).is_err());
        std::fs::write(&file, "40")?;
        assert_eq!(read(&file.to_string_lossy())?, "40");
        std::fs::remove_file(alias)?;
        std::fs::remove_file(file)?;
        std::fs::remove_dir(dir)
    }

    #[test]
    fn closing_progress_ends_the_pause_without_sending_a_grant() -> io::Result<()> {
        let mut closed = Command::new("/usr/bin/true")
            .stdin(Stdio::piped())
            .spawn()?;
        closed.wait()?;
        let (mut client, mut peer) = UnixStream::pair()?;
        let stopped = wait_for_editor(&mut closed, &mut client);
        assert!(matches!(stopped,Err(e) if e.kind()==io::ErrorKind::Interrupted));
        let task = Task {
            source: "",
            output: "",
            input: String::new(),
            keys: String::new(),
            summary: String::new(),
        };
        assert!(task.run(&mut closed, &mut Vec::new()).is_err());
        drop(closed);
        drop(client);
        let mut bytes = Vec::new();
        peer.read_to_end(&mut bytes)?;
        assert!(bytes.is_empty());
        Ok(())
    }

    #[test]
    fn missing_arguments_and_disconnected_progress_fail_closed() -> io::Result<()> {
        assert!(start(&[]).is_err());
        let mut live = Command::new("/usr/bin/cat").stdin(Stdio::piped()).spawn()?;
        let input = live.stdin.take();
        let (mut client, _peer) = UnixStream::pair()?;
        let paused = wait_for_editor(&mut live, &mut client);
        drop(input);
        live.wait()?;
        assert!(matches!(paused,Err(e) if e.kind()==io::ErrorKind::NotConnected));
        Ok(())
    }

    #[test]
    fn a_timeout_or_changed_file_is_not_a_confirmed_stop() -> io::Result<()> {
        let file = std::env::temp_dir()
            .canonicalize()?
            .join(format!("alo-stop-{}.txt", std::process::id()));
        std::fs::File::create_new(&file)?;
        let path = file.to_string_lossy();
        let interrupted = Err(io::Error::from(io::ErrorKind::Interrupted));
        assert!(outcome(&interrupted, "", &path).contains("still empty"));
        assert_eq!(
            outcome(&Err(io::Error::from(io::ErrorKind::TimedOut)), "", &path),
            HALT
        );
        std::fs::write(&file, "changed")?;
        assert_eq!(outcome(&interrupted, "", &path), HALT);
        std::fs::remove_file(file)?;
        assert_eq!(
            outcome(&Ok(()), "276.00", "result.txt"),
            "Saved and verified in Geany\n\n276.00\n\nresult.txt"
        );
        Ok(())
    }
}
