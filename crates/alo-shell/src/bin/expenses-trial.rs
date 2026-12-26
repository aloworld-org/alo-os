//! Disposable Walk client. Only synthetic data inside the isolated VM.
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "Disposable VM test fixture. Abort the test at any unexpected response."
)]
use alo_capability::{GrantId, Grants, HowCodeRuns};
use alo_changing::AskingWhatIsWanted;
use alo_changing::{Answering, Changing, Made, Row, TheDaemonsDoor};
use alo_picking::{Applications, Chosen, Granting, OnThisDisk, Picker};
use alo_protocol::what_the_agent_says_back::*;
use alo_protocol::{Done, Touched};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::Path,
    time::{Duration, SystemTime},
};
/// Test calculator.
const CALC: &str = "org.aloworld.Galculator";
/// Test editor.
const EDIT: &str = "org.aloworld.Geany";
/// Exact expected output.
const SUMMARY: &str = "Subtotal 240.00 | Tax (15%) 36.00 | Total 276.00";
/// Keep a timestamped record alongside the VM frames.
fn show(s: &str) {
    println!("{s}");
    std::process::Command::new("systemd-cat")
        .args(["-t", "expenses-trial", "echo", s])
        .status()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1100));
}
/// Read current grants, failing closed on malformed data.
fn grants() -> Grants {
    match alo_remembering::remembered(&alo_remembering::this_persons_grants(), SystemTime::now()) {
        Ok(g) => g,
        Err(alo_remembering::NotRemembered::NotThere { .. }) => Grants::default(),
        Err(e) => panic!("{e:?}"),
    }
}
/// One scripted task in a fresh VM.
struct Task {
    /// Production daemon on the person side.
    door: TheDaemonsDoor,
    /// Only grants created by this task.
    ids: Vec<GrantId>,
}
impl Task {
    /// Commit a picked grant using Settings' API.
    fn give(&mut self, chosen: Chosen) {
        let mut g = grants();
        let at = alo_remembering::this_persons_grants();
        let mut c = Changing::of(&mut g, &at, &self.door);
        let Made::Granted { id, .. } = c
            .granted(
                &Granting::to_until_sign_out("alo"),
                &chosen,
                SystemTime::now(),
            )
            .unwrap()
        else {
            panic!()
        };
        self.ids.push(id);
    }
    /// Scope access to the requested application.
    fn app(&mut self, id: &str) {
        self.give(
            Applications::of([(id.to_owned(), Some(id.to_owned()))])
                .pick(id)
                .unwrap(),
        );
        show(&format!("This task only | {id}"));
    }
    /// Hold one agent connection through all permission decisions.
    fn run(&mut self, home: &Path, stop: bool) {
        let mut picker = Picker::standing_in(home, &OnThisDisk).unwrap();
        picker.go_into("ExpensesDemo", &OnThisDisk).unwrap();
        self.give(picker.pick().unwrap());
        show("This task only | ExpensesDemo folder");
        self.app(CALC);
        let mut sock = UnixStream::connect("/run/alo-asking/socket").unwrap();
        sock.set_read_timeout(Some(Duration::from_secs(90)))
            .unwrap();
        let dir = home.join("ExpensesDemo");
        let d = dir.display();
        writeln!(sock,"Total expenses in {d}/expenses.txt with 15% tax and save to {d}/Result/summary.txt in Geany\nalo-earlier:\nalo-this-window:{{\"title\":\"galculator\",\"application\":\"{CALC}\"}}\nalo-their-folders:\nalo-full-access:\nalo-their-applications:\n{}",the_answer_follows_line()).unwrap();
        let mut lines = BufReader::new(sock.try_clone().unwrap()).lines();
        let mut approvals = 0;
        let mut editor = false;
        loop {
            let mut reply = String::new();
            loop {
                let line = lines.next().expect("unexpected end of turn").unwrap();
                if line == THE_REPLY_WAITS {
                    break;
                }
                if line == "Expense summary saved and verified on disk." {
                    assert!(!stop && editor && approvals == 7);
                    show("Agent confirmed | saved and verified");
                    return;
                }
                println!("{line}");
                reply.push_str(&line);
                reply.push('\n');
            }
            if reply.trim() == AN_APPLICATION_WAS_REFUSED {
                assert!(!stop && approvals == 5 && !editor);
                show("Paused before Geany | Calculator finished");
                assert_eq!(self.door.wanted().unwrap(), [EDIT]);
                self.app(EDIT);
                editor = true;
                writeln!(sock, "{THE_APPLICATION_WAS_GIVEN}").unwrap();
                continue;
            }
            let (n, s) = the_change_said_to_be_waiting(&reply).expect("expected approval");
            let pending = self.door.waiting().unwrap();
            assert_eq!(pending.len(), 1);
            let card = pending.first().unwrap();
            assert_eq!(card.number(), n);
            assert_eq!(card.sentence().text(), s);
            assert!(card.from().is_none());
            let id = if approvals < 5 { CALC } else { EDIT };
            assert!(
                card.touches()
                    .contains(&Touched::Application(id.to_owned())),
                "{card:?}"
            );
            for touch in card.touches() {
                match touch {
                    Touched::Path(path) => {
                        assert_eq!(Path::new(path), dir.join("Result/summary.txt"))
                    }
                    Touched::Application(name) => assert_eq!(name, id),
                }
            }
            if stop {
                show("STOP | first Calculator key still pending");
                sock.shutdown(std::net::Shutdown::Write).unwrap();
                for line in lines {
                    println!("{}", line.unwrap());
                }
                assert_eq!(std::fs::read(dir.join("Result/summary.txt")).unwrap(), b"");
                show("Stopped | destination still empty");
                return;
            }
            assert!(approvals < 7);
            if approvals == 6 {
                assert_eq!(card.texts().len(), 1);
                assert_eq!(card.texts().first().unwrap().text(), SUMMARY);
            } else {
                assert!(card.texts().is_empty());
            }
            show(&format!("Allow once | {s}"));
            let answer = self.door.approve(n).unwrap();
            assert!(answer.was_done(), "{answer:?}");
            match answer.did().unwrap() {
                Done::Pressed {
                    application,
                    name,
                    unanswered: false,
                    ..
                } if approvals < 5 => {
                    assert_eq!(application, CALC);
                    assert_eq!(
                        name,
                        ["1", "2", "*", "3", "="].get(approvals).copied().unwrap()
                    );
                    show(&format!("Verified key | {name}"));
                }
                Done::Reached {
                    application, act, ..
                } if approvals == 5 => {
                    assert_eq!(application, EDIT);
                    assert_eq!(act, alo_protocol::VERIFIED_FILE);
                    show("Verified Geany document");
                }
                Done::Typed {
                    application,
                    name,
                    characters,
                    saved: true,
                    ..
                } if approvals == 6 => {
                    assert_eq!(application, EDIT);
                    assert_eq!(name, "summary.txt");
                    assert_eq!(*characters, SUMMARY.len());
                    show("Geany saved once | awaiting disk check");
                }
                other => panic!("Unexpected receipt {other:?}"),
            }
            approvals += 1;
            writeln!(sock, "{}", answer.told_to_the_agent().unwrap()).unwrap();
        }
    }
}
impl Drop for Task {
    fn drop(&mut self) {
        let at = alo_remembering::this_persons_grants();
        for id in self.ids.drain(..).rev() {
            let now = SystemTime::now();
            let mut g = grants();
            let row = alo_granted::Listing::of(&g, now)
                .rows()
                .iter()
                .find(|r| r.id() == id)
                .unwrap()
                .clone();
            Changing::of(&mut g, &at, &self.door)
                .revoked(&Row::Grant(row), now)
                .unwrap();
        }
    }
}
fn main() {
    assert_eq!(
        alo_remembering::the_level_remembered(Path::new(alo_remembering::THE_LEVEL)).unwrap(),
        Some(HowCodeRuns::AskingEachTime)
    );
    let home = std::fs::canonicalize(std::env::var_os("HOME").unwrap()).unwrap();
    for stop in [true, false] {
        let door = TheDaemonsDoor::at(&alo_changing::this_persons_door());
        assert!(door.waiting().unwrap().is_empty());
        assert!(
            alo_granted::Listing::of(&grants(), SystemTime::now())
                .rows()
                .is_empty()
        );
        let mut t = Task { door, ids: vec![] };
        t.run(&home, stop);
        drop(t);
        assert!(
            alo_granted::Listing::of(&grants(), SystemTime::now())
                .rows()
                .is_empty()
        );
        show("Task grants removed");
    }
}
