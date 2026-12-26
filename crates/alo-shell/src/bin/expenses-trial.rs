//! Disposable Walk client. Only synthetic data inside the isolated VM.
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "Disposable VM test fixture. Abort the test at any unexpected response."
)]
use alo_capability::{GrantId, Grants, HowCodeRuns};
use alo_changing::{Answering, Changing, Made, Row, TheDaemonsDoor};
use alo_picking::{Applications, Chosen, Granting, OnThisDisk, Picker};
use std::{path::Path,time::{Duration,SystemTime}};
/// Test calculator.
const CALC: &str = "org.aloworld.Galculator";
/// Test editor.
const EDIT: &str = "org.aloworld.Geany";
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
    /// Prepare explicit permissions for the duration of this disposable VM test.
    fn run(&mut self, home:&Path,stop:bool){
        let mut picker=Picker::standing_in(home,&OnThisDisk).unwrap();
        picker.go_into("ExpensesDemo",&OnThisDisk).unwrap();
        self.give(picker.pick().unwrap());
        self.app(CALC);
        let source=home.join("ExpensesDemo/expenses.txt");
        let output=home.join(if stop{"ExpensesDemo/Result/stop.txt"}else{"ExpensesDemo/Result/summary.txt"});
        if stop {std::fs::write(&output,b"").unwrap();}
        let mut client=std::process::Command::new("systemd-cat").args(["-t","expense-trace","/usr/bin/alo-expenses"]).arg(source).arg(&output).spawn().unwrap();
        let mut paused=false;
        for _ in 0..440 {
            if client.try_wait().unwrap().is_some(){break}
            if !paused && home.join("ExpensesDemo/paused").is_file(){
                paused=true; std::fs::remove_file(home.join("ExpensesDemo/paused")).unwrap();
                if stop {show("stop-at-pause");} else {
                    show("geany-pause");
                    std::thread::sleep(Duration::from_secs(3));
                    self.app(EDIT);
                }
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        let status=client.try_wait().unwrap().unwrap();
        assert!(paused);
        if stop{
            assert!(!status.success());
            assert!(std::fs::read(&output).unwrap().is_empty());
            std::fs::remove_file(output).unwrap();
            show("Stopped | destination still empty");
        }else{
            assert!(status.success());
            show("Agent confirmed | saved and verified");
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
    { let stop=std::env::args().any(|a|a=="stop");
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
