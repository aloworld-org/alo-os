//! Simulated AT-SPI observations, including a sibling with the same basename.
use super::*;
use crate::{Facts, Running};
use std::collections::BTreeMap;

fn node(object: &str) -> NodeAt {
    NodeAt {
        holder: ":1.7".into(),
        object: object.into(),
    }
}

#[derive(Default)]
struct Changes {
    lookups: std::cell::Cell<usize>,
    peers: std::cell::Cell<usize>,
    fail_peer: Option<usize>,
    reads: std::cell::Cell<usize>,
    last_field: Option<Facts>,
}

struct Panel(BTreeMap<String, Facts>, Vec<Running>, Changes);
#[expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "missing test fixture nodes or states must fail the test"
)]
impl Panel {
    fn new() -> Self {
        let mut panel = Self(
            BTreeMap::new(),
            vec![Running {
                at: node("root"),
                is: Some(crate::text_editor::APPLICATION.into()),
            }],
            Changes::default(),
        );
        panel.put("root", 75, "", &["window"]);
        panel.put("window", 23, "note.txt", &["field", "list", "decoy"]);
        panel.put("field", 61, "", &[]);
        panel.get("field").states[0] |= (1 << FOCUSED) | (1 << EDITABLE);
        panel.put("decoy", 29, "/home/alo", &[]);
        panel.put("list", 31, "", &["file", "location"]);
        panel.put("file", 32, "File Name", &["container"]);
        panel.put("container", 20, "", &["file-title", "base"]);
        panel.put("file-title", 29, "File Name", &[]);
        panel.put("base", 29, "note.txt", &[]);
        panel.put("location", 32, "Location", &["loc-title", "folder"]);
        panel.put("loc-title", 29, "Location", &[]);
        panel.put("folder", 29, "/home/alo", &[]);
        panel
    }
    fn put(&mut self, id: &str, role: u32, name: &str, children: &[&str]) {
        self.0.insert(
            id.into(),
            Facts {
                role,
                name: name.into(),
                states: vec![1 << SHOWING],
                children: children.iter().map(|s| node(s)).collect(),
                has_text: false,
                unlisted_children: false,
            },
        );
    }
    fn get(&mut self, id: &str) -> &mut Facts {
        self.0.get_mut(id).expect("fixture node")
    }
    fn matches(&self) -> bool {
        shows_document(self, &node("field"), Path::new("/home/alo/note.txt")) == Ok(true)
    }
}
impl AccessibilityTree for Panel {
    fn is_flatpak_instance(&self, holder: &str, app: &str, id: &str) -> bool {
        holder == ":1.7" && app == crate::text_editor::APPLICATION && id == "123"
    }

    fn applications(&self) -> Result<Vec<Running>, TreeFault> {
        self.2.lookups.set(self.2.lookups.get() + 1);
        Ok(self.1.clone())
    }
    fn editor_sees_file(
        &self,
        holder: &str,
        instance: &str,
        path: &Path,
        pinned: &std::fs::File,
    ) -> bool {
        self.2.lookups.set(self.2.lookups.get() + 1);
        let count = self.2.peers.get() + 1;
        self.2.peers.set(count);
        holder == ":1.7"
            && instance == "123"
            && path == Path::new("/home/alo/note.txt")
            && pinned.metadata().is_ok_and(|m| m.is_file())
            && self.2.fail_peer != Some(count)
    }
    fn facts(&self, at: &NodeAt) -> Result<Facts, TreeFault> {
        self.2.lookups.set(self.2.lookups.get() + 1);
        if at.object == "field" {
            let previous = self.2.reads.get();
            self.2.reads.set(previous + 1);
            if previous != 0
                && let Some(last) = self.2.last_field.as_ref()
            {
                return Ok(last.clone());
            }
        }
        self.0.get(&at.object).cloned().ok_or(TreeFault::Vanished)
    }
    fn text(&self, _: &NodeAt) -> Result<String, TreeFault> {
        unreachable!()
    }
    fn actions(&self, _: &NodeAt) -> Result<Vec<String>, TreeFault> {
        unreachable!()
    }
    fn act(&self, _: &NodeAt, _: usize) -> Result<bool, TreeFault> {
        unreachable!()
    }
}

#[test]
fn follows_visible_properties_not_the_title_or_a_matching_label() {
    let mut p = Panel::new();
    assert!(p.matches());
    for path in [
        "/",
        "home/alo/note.txt",
        "/home/alo/note",
        "/home/other/note.txt",
    ] {
        assert_eq!(
            shows_document(&p, &node("field"), Path::new(path)),
            Ok(false)
        );
    }
    assert_eq!(
        shows_document(&p, &node("old"), Path::new("/home/alo/note.txt")),
        Ok(false)
    );
    p.get("folder").name = "/home/alo/side".into();
    assert!(!p.matches());
    p.get("folder").name = "/home/alo".into();
    assert!(p.matches());
}

#[test]
#[expect(
    clippy::indexing_slicing,
    reason = "missing fixture states or children must fail the test"
)]
fn hidden_missing_or_ambiguous_evidence_refuses() {
    for id in [
        "field",
        "file",
        "location",
        "base",
        "folder",
        "list",
        "file-title",
        "loc-title",
    ] {
        let mut p = Panel::new();
        p.get(id).states.clear();
        assert!(!p.matches(), "{id}");
    }
    for state in [FOCUSED, EDITABLE] {
        let mut p = Panel::new();
        p.get("field").states[0] &= !(1 << state);
        assert!(!p.matches());
    }
    let mut p = Panel::new();
    p.put("extra", 32, "Location", &[]);
    p.get("list").children.push(node("extra"));
    assert!(!p.matches());
    let mut p = Panel::new();
    p.get("decoy").unlisted_children = true;
    assert!(!p.matches());
    let mut p = Panel::new();
    p.get("list").children[0].holder = ":1.9".into();
    assert!(!p.matches());
    let mut p = Panel::new();
    p.get("list").children.push(node("list"));
    assert!(!p.matches());
}

#[test]
fn separate_lists_or_windows_do_not_combine() {
    let mut p = Panel::new();
    p.get("list").children.pop();
    p.put("other", 31, "", &["location"]);
    p.get("window").children.push(node("other"));
    assert!(!p.matches());
    let mut p = Panel::new();
    p.get("window").children = vec![node("field")];
    p.put("other", 23, "", &["list"]);
    p.get("root").children.push(node("other"));
    assert!(!p.matches());
}

#[test]
fn traversal_bounds_are_inclusive() {
    let mut p = Panel::new();
    let mut parent = "decoy".to_owned();
    for depth in 3..=DEEPEST {
        let id = format!("level{depth}");
        p.put(&id, 20, "", &[]);
        p.get(&parent).children.push(node(&id));
        parent = id;
    }
    assert!(p.matches());
    p.put("too_deep", 20, "", &[]);
    p.get(&parent).children.push(node("too_deep"));
    assert!(!p.matches());

    let mut p = Panel::new();
    for n in p.0.len()..MOST_ASKED {
        let id = format!("child{n}");
        p.put(&id, 20, "", &[]);
        p.get("window").children.push(node(&id));
    }
    assert!(p.matches());
    p.put("too_many", 20, "", &[]);
    p.get("window").children.push(node("too_many"));
    assert!(!p.matches());
}

#[test]
fn reject_lookalike_controls_and_a_second_window() {
    for id in [
        "window", "field", "list", "file", "location", "folder", "base",
    ] {
        let mut p = Panel::new();
        p.get(id).role = 20;
        assert!(!p.matches());
    }
    let mut p = Panel::new();
    p.put("second", 23, "", &[]);
    p.get("root").children.push(node("second"));
    assert!(!p.matches());
}

#[test]
fn a_matching_panel_cannot_override_a_wrong_or_ambiguous_owner() {
    let mut p = Panel::new();
    p.1.push(Running {
        at: node("duplicate"),
        is: Some(crate::text_editor::APPLICATION.into()),
    });
    assert!(!p.matches());
    p.1 = vec![Running {
        at: node("root"),
        is: Some("org.example.Other".into()),
    }];
    assert!(!p.matches());
    p.1 = vec![Running {
        at: node("root"),
        is: None,
    }];
    assert!(!p.matches());
}

fn observe(panel: &Panel, stop: usize) -> std::io::Result<bool> {
    let file = std::fs::File::open(std::env::current_exe()?)?;
    let mut calls = 0;
    matches_pinned_document(
        panel,
        &node("field"),
        "123",
        Path::new("/home/alo/note.txt"),
        &file,
        || {
            calls += 1;
            calls != stop
        },
    )
    .map_err(|_| std::io::Error::other("unexpected tree fault"))
}

#[test]
fn loss_of_authority_stops_the_next_lookup() -> std::io::Result<()> {
    // Two peer checks, two registry snapshots, every node and a final field read.
    let lookups = Panel::new().0.len() + 5;
    for stop in 1..=lookups + 1 {
        let p = Panel::new();
        assert!(!observe(&p, stop)?);
        assert_eq!(p.2.lookups.get(), stop - 1, "stop at check {stop}");
        let peers = usize::from(stop > 1) + usize::from(stop >= lookups);
        // The focused field is third in the walk and read again at the end.
        let reads = usize::from(stop > 5) + usize::from(stop > lookups);
        assert_eq!((p.2.peers.get(), p.2.reads.get()), (peers, reads));
    }
    let p = Panel::new();
    assert!(observe(&p, lookups + 2)?);
    assert_eq!(p.2.lookups.get(), lookups);
    Ok(())
}

#[test]
fn neither_the_panel_nor_the_file_alone_is_enough() -> std::io::Result<()> {
    for fail in [1, 2] {
        let mut p = Panel::new();
        p.2.fail_peer = Some(fail);
        assert!(!observe(&p, 0)?);
        assert_eq!(p.2.reads.get(), fail - 1);
    }
    let mut p = Panel::new();
    p.get("folder").name = "/home/alo/side".into();
    assert!(!observe(&p, 0)?);
    assert_eq!(p.2.peers.get(), 1);
    Ok(())
}

#[test]
fn a_stale_field_after_the_panel_walk_refuses() -> std::io::Result<()> {
    for lost in [SHOWING, EDITABLE, FOCUSED, 0] {
        let mut p = Panel::new();
        let mut last = p.get("field").clone();
        if lost == 0 {
            last.role = 20;
        } else {
            for word in &mut last.states {
                *word &= !(1 << lost);
            }
        }
        p.2.last_field = Some(last);
        assert!(!observe(&p, 0)?);
    }
    Ok(())
}

#[test]
fn a_single_line_control_cannot_stand_in_for_the_document_during_the_walk() {
    let mut panel = Panel::new();
    panel.get("field").states = vec![
        1 << SHOWING | 1 << EDITABLE | 1 << FOCUSED | 1 << crate::places_for_text::SINGLE_LINE,
    ];
    assert!(!panel.matches());
}

#[test]
fn the_same_field_can_become_single_line_after_the_walk() -> std::io::Result<()> {
    let mut panel = Panel::new();
    let mut changed = panel.get("field").clone();
    changed.states = vec![
        1 << SHOWING | 1 << EDITABLE | 1 << FOCUSED | 1 << crate::places_for_text::SINGLE_LINE,
    ];
    panel.2.last_field = Some(changed);
    assert!(!observe(&panel, 0)?);
    assert_eq!(panel.2.reads.get(), 2);
    Ok(())
}

#[test]
fn only_the_active_page_in_the_launched_instance_returns_a_field() -> std::io::Result<()> {
    let file = std::fs::File::open(std::env::current_exe()?)?;
    let path = Path::new("/home/alo/note.txt");
    let check = |panel: &Panel, id: &str| active_pinned_field(panel, id, path, &file, || true);
    let mut panel = Panel::new();
    assert_eq!(check(&panel, "124"), Err(TreeFault::Vanished));
    assert_eq!(panel.2.peers.get(), 0);
    assert_eq!(check(&panel, "123"), Ok(Some(node("field"))));
    panel.get("folder").name = "/home/alo/side".into();
    assert_eq!(check(&panel, "123"), Ok(None));
    panel.get("folder").name = "/home/alo".into();
    panel.2.fail_peer = Some(panel.2.peers.get() + 2);
    assert_eq!(check(&panel, "123"), Ok(None));
    Ok(())
}

#[test]
fn cancellation_is_shared_across_field_selection_and_page_verification() -> std::io::Result<()> {
    let file = std::fs::File::open(std::env::current_exe()?)?;
    let run = |stop: usize| {
        let panel = Panel::new();
        let mut calls = 0;
        let result = active_pinned_field(
            &panel,
            "123",
            Path::new("/home/alo/note.txt"),
            &file,
            || {
                calls += 1;
                calls != stop
            },
        );
        (calls, result)
    };
    let (total, found) = run(0);
    assert_eq!(found, Ok(Some(node("field"))));
    for stop in 1..=total {
        let (calls, result) = run(stop);
        assert_eq!(calls, stop);
        assert!(matches!(result, Ok(None) | Err(TreeFault::Vanished)));
    }
    Ok(())
}
