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

struct Panel(BTreeMap<String, Facts>, Vec<Running>);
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
    fn applications(&self) -> Result<Vec<Running>, TreeFault> {
        Ok(self.1.clone())
    }
    fn facts(&self, at: &NodeAt) -> Result<Facts, TreeFault> {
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
