use super::*;
use alo_adapters::{Facts, Running, TreeFault};
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::PathBuf;

const APP: &str = "org.example.Quill";
const TITLE: &str = "*Untitled";
const INITIAL: &str = "Meet on Friday at ten.";
const FORMAL: &str = "Dear team, please attend Friday’s meeting at ten.";
const SHORT: &str = "Friday at ten.";
fn node(object: &str) -> NodeAt {
    NodeAt {
        holder: ":1.8".into(),
        object: object.into(),
    }
}
struct Tree {
    text: RefCell<String>,
    calls: Cell<usize>,
    live: Cell<bool>,
    revoke_after: Cell<Option<usize>>,
    changed: Cell<bool>,
    lost_reply: Cell<bool>,
    password: Cell<bool>,
    partial: Cell<bool>,
    switched: Cell<bool>,
}
impl Tree {
    fn new() -> Self {
        Self {
            text: RefCell::new(INITIAL.into()),
            calls: Cell::new(0),
            live: Cell::new(true),
            revoke_after: Cell::new(None),
            changed: Cell::new(false),
            lost_reply: Cell::new(false),
            password: Cell::new(false),
            partial: Cell::new(false),
            switched: Cell::new(false),
        }
    }
}
impl AccessibilityTree for Tree {
    fn applications(&self) -> Result<Vec<Running>, TreeFault> {
        Ok(vec![Running {
            at: if self.switched.get() {
                NodeAt {
                    holder: ":1.9".into(),
                    ..node("/window")
                }
            } else {
                node("/window")
            },
            is: Some(APP.into()),
        }])
    }
    fn facts(&self, at: &NodeAt) -> Result<Facts, TreeFault> {
        let window = at.object == "/window";
        Ok(Facts {
            role: if window {
                23
            } else if self.password.get() {
                40
            } else {
                61
            },
            name: if window { TITLE.into() } else { String::new() },
            states: vec![(1 << 25) | (1 << 17) | (1 << 7)],
            children: if window {
                vec![node(if self.changed.get() {
                    "/other"
                } else {
                    "/draft"
                })]
            } else {
                vec![]
            },
            has_text: !window,
            unlisted_children: self.partial.get(),
        })
    }
    fn text(&self, at: &NodeAt) -> Result<String, TreeFault> {
        assert_eq!(*at, node("/draft"));
        if let Some(left) = self.revoke_after.get() {
            if left == 0 {
                self.live.set(false);
            } else {
                self.revoke_after.set(Some(left - 1));
            }
        }
        Ok(self.text.borrow().clone())
    }
    fn actions(&self, _: &NodeAt) -> Result<Vec<String>, TreeFault> {
        Ok(vec![])
    }
    fn act(&self, _: &NodeAt, _: usize) -> Result<bool, TreeFault> {
        unreachable!()
    }
    fn takes_text(&self, _: &NodeAt) -> Result<bool, TreeFault> {
        Ok(true)
    }
    fn replace_document(&self, at: &NodeAt, text: &str) -> Result<bool, TreeFault> {
        assert_eq!(*at, node("/draft"));
        self.calls.set(self.calls.get() + 1);
        *self.text.borrow_mut() = text.into();
        if self.lost_reply.get() {
            Err(TreeFault::Vanished)
        } else {
            Ok(true)
        }
    }
}
struct Owner<'a> {
    dir: PathBuf,
    live: &'a Cell<bool>,
    allow: bool,
    folder_live: bool,
}
impl Access for Owner<'_> {
    type Guard = ();
    fn check(&self, app: &str, at: &NodeAt) -> Result<(), Failure> {
        assert_eq!(app, APP);
        assert_eq!(*at, node("/draft"));
        self.live.get().then_some(()).ok_or(Failure::Denied)
    }
    fn generate(&mut self, how: Revision, _: &str) -> Result<String, Failure> {
        Ok(match how {
            Revision::Formal => FORMAL,
            Revision::Shorter => SHORT,
        }
        .into())
    }
    fn replacing(&mut self, at: &NodeAt, _: &str, _: &str) -> Result<(), Failure> {
        self.check(APP, at)
    }
    fn destination(&mut self, at: &NodeAt, name: &str, text: &str) -> Result<File, Failure> {
        self.check(APP, at)?;
        assert_eq!(name, "Invitation.txt");
        assert!(!text.is_empty());
        if !std::mem::take(&mut self.allow) {
            return Err(Failure::Denied);
        }
        File::open(&self.dir).map_err(|_| Failure::Denied)
    }
    fn still_allowed(&self, _: &File) -> bool {
        self.folder_live
    }
}
fn attach<'a>(
    tree: &'a Tree,
    dir: &tempfile::TempDir,
    live: &'a Cell<bool>,
    folder_live: bool,
) -> Result<DraftSession<NativeEditor<'a, Owner<'a>>>, Failure> {
    NativeEditor::attach(
        tree,
        Owner {
            dir: dir.path().to_owned(),
            live,
            allow: true,
            folder_live,
        },
        APP.into(),
        TITLE.into(),
        node("/draft"),
        INITIAL.into(),
    )
}

#[test]
fn same_document_and_independent_saved_copy() -> Result<(), Failure> {
    let dir = tempfile::tempdir().map_err(|_| Failure::Denied)?;
    let tree = Tree::new();
    let live = Cell::new(true);
    let mut session = attach(&tree, &dir, &live, true)?;
    session.follow_up("Make it more professional.")?;
    session.follow_up("Make it shorter.")?;
    session.follow_up("Save it as Invitation.")?;
    assert_eq!(
        session.follow_up("Save as Invitation"),
        Err(Failure::Denied)
    );
    session.follow_up("Undo the last change.")?;
    assert_eq!(*tree.text.borrow(), FORMAL);
    assert_eq!(
        fs::read_to_string(dir.path().join("Invitation.txt"))
            .ok()
            .as_deref(),
        Some(SHORT)
    );
    assert_eq!(tree.calls.get(), 3);
    Ok(())
}
#[test]
fn fail_closed_on_lost_grant_document_or_acknowledgement() -> Result<(), Failure> {
    let dir = tempfile::tempdir().map_err(|_| Failure::Denied)?;
    let tree = Tree::new();
    let live = Cell::new(true);
    let mut session = attach(&tree, &dir, &live, false)?;
    assert_eq!(
        session.follow_up("save as Invitation"),
        Err(Failure::Denied)
    );
    assert!(!dir.path().join("Invitation.txt").exists());
    live.set(false);
    assert_eq!(session.follow_up("shorten it"), Err(Failure::Denied));
    live.set(true);
    for flag in [&tree.changed, &tree.password, &tree.partial, &tree.switched] {
        flag.set(true);
        assert_eq!(session.follow_up("shorten it"), Err(Failure::Changed));
        flag.set(false);
    }
    assert_eq!(tree.calls.get(), 0);
    tree.lost_reply.set(true);
    for _ in 0..2 {
        assert_eq!(session.follow_up("shorten it"), Err(Failure::Unverified));
    }
    assert_eq!(tree.calls.get(), 1);
    Ok(())
}

#[test]
fn revoked_while_reading_the_final_preimage_never_writes() -> Result<(), Failure> {
    let dir = tempfile::tempdir().map_err(|_| Failure::Denied)?;
    let tree = Tree::new();
    let mut session = attach(&tree, &dir, &tree.live, true)?;
    // First read validates the follow-up. The second runs under the edit lease.
    tree.revoke_after.set(Some(1));
    assert_eq!(session.follow_up("Make it shorter."), Err(Failure::Denied));
    assert!(!tree.live.get());
    assert_eq!(tree.calls.get(), 0);
    assert_eq!(*tree.text.borrow(), INITIAL);
    Ok(())
}
