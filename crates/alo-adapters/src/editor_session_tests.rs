use super::*;

#[derive(Default)]
struct Buffer {
    text: String,
    copy: Option<(String, String)>,
    grant: bool,
    allow: bool,
    interrupted: bool,
    corrupt: bool,
    writes: usize,
    change_during_generation: bool,
    proposal: Option<String>,
}

impl Editor for Buffer {
    fn read(&mut self) -> Result<String, Failure> {
        self.grant.then(|| self.text.clone()).ok_or(Failure::Denied)
    }
    fn revise(&mut self, how: Revision, text: &str) -> Result<String, Failure> {
        assert_eq!(text, self.text);
        if self.change_during_generation {
            self.text.push('!');
        }
        Ok(self.proposal.take().unwrap_or_else(|| match how {
            Revision::Formal => "Dear colleagues, please join us Friday.".into(),
            Revision::Shorter => "Join Friday.".into(),
        }))
    }
    fn replace(&mut self, expected: &str, text: &str) -> Result<(), Failure> {
        if self.read()? != expected {
            return Err(Failure::Changed);
        }
        self.writes += 1;
        self.text = text.to_owned();
        if self.corrupt {
            self.text.pop();
        }
        Ok(())
    }
    fn save_new(&mut self, name: &str, expected: &str) -> Result<(), Failure> {
        if !std::mem::take(&mut self.allow) {
            return Err(Failure::Denied);
        }
        if self.read()? != expected {
            return Err(Failure::Changed);
        }
        if self.copy.is_some() {
            return Err(Failure::Exists);
        }
        self.writes += 1;
        self.copy = Some((
            name.into(),
            if self.corrupt {
                String::new()
            } else {
                expected.into()
            },
        ));
        if self.interrupted {
            return Err(Failure::Unverified);
        }
        Ok(())
    }
    fn read_copy(&mut self, name: &str) -> Result<String, Failure> {
        let (file, content) = self.copy.as_ref().ok_or(Failure::Unverified)?;
        assert_eq!(name, file);
        Ok(content.clone())
    }
}
fn draft() -> Result<DraftSession<Buffer>, Failure> {
    DraftSession::attach(
        Buffer {
            text: "Come on Friday!".into(),
            grant: true,
            ..Buffer::default()
        },
        "Come on Friday!".into(),
    )
}
#[test]
fn edit_copy_and_restore_are_separate_verified_turns() -> Result<(), Failure> {
    let mut s = draft()?;
    assert_eq!(s.follow_up("undo"), Err(Failure::NoUndo));
    assert_eq!(
        s.follow_up("Make it more professional."),
        Ok(Verified::Revised)
    );
    let formal = s.editor.text.clone();
    assert_eq!(
        s.follow_up("Please make it shorter!"),
        Ok(Verified::Revised)
    );
    let save = "Save it as Invitation.";
    assert_eq!(s.follow_up(save), Err(Failure::Denied));
    assert!(s.editor.copy.is_none());
    s.editor.allow = true;
    assert_eq!(s.follow_up(save), Ok(Verified::Saved));
    assert_eq!(s.follow_up(save), Err(Failure::Denied));
    s.editor.allow = true;
    assert_eq!(s.follow_up(save), Err(Failure::Exists));
    assert_eq!(s.follow_up("Undo the last change."), Ok(Verified::Restored));
    assert_eq!(s.editor.text, formal);
    assert_eq!(s.follow_up("undo"), Err(Failure::NoUndo));
    assert_eq!(
        s.editor.copy,
        Some(("Invitation.txt".into(), "Join Friday.".into()))
    );
    assert_eq!(s.editor.writes, 4);
    Ok(())
}
#[test]
fn revoked_or_changed_buffer_stays_untouched() -> Result<(), Failure> {
    let mut s = draft()?;
    s.editor.grant = false;
    assert_eq!(s.follow_up("shorten it"), Err(Failure::Denied));
    s.editor.grant = true;
    s.editor.change_during_generation = true;
    assert_eq!(s.follow_up("shorten it"), Err(Failure::Changed));
    assert_eq!(s.follow_up("make it more formal"), Err(Failure::Changed));
    assert_eq!(s.editor.writes, 0);
    assert!(matches!(
        DraftSession::attach(s.editor, "wrong".into()),
        Err(Failure::Changed)
    ));
    Ok(())
}
#[test]
fn no_replay_when_edit_or_save_is_uncertain() -> Result<(), Failure> {
    for (command, interrupted) in [
        ("save as Invite", true),
        ("save as Invite", false),
        ("shorten it", false),
    ] {
        let mut s = draft()?;
        s.editor.allow = true;
        s.editor.interrupted = interrupted;
        s.editor.corrupt = !interrupted;
        assert_eq!(s.follow_up(command), Err(Failure::Unverified));
        assert_eq!(s.follow_up("undo"), Err(Failure::Unverified));
        assert_eq!(s.editor.writes, 1);
    }
    Ok(())
}
#[test]
fn invalid_output_and_unsafe_names_never_reach_a_write() -> Result<(), Failure> {
    let mut s = draft()?;
    for t in [
        "",
        "   ",
        "\t",
        "Come on Friday!",
        "123456789012345",
        "much too long to use",
    ] {
        s.editor.proposal = Some(t.into());
        assert_eq!(s.follow_up("shorten it"), Err(Failure::InvalidRevision));
    }
    for t in [
        "save as ../bad",
        "save as .",
        "save as x/y",
        "send it",
        "save as x.txt",
        "save as a b",
    ] {
        assert_eq!(s.follow_up(t), Err(Failure::Clarify));
    }
    assert!(valid(&"x".repeat(4000)));
    assert!(!valid(&"x".repeat(4001)));
    assert!(!valid("a\tb"));
    assert!(valid("a\nb"));
    assert_eq!(s.editor.writes, 0);
    Ok(())
}
#[test]
fn exact_limits_and_unchanged_revisions() -> Result<(), Failure> {
    let mut s = draft()?;
    for c in ["Make it more formal", "make it more professional"] {
        s.editor.proposal = Some(s.editor.text.clone());
        assert_eq!(s.follow_up(c), Err(Failure::InvalidRevision));
    }
    for bad in ["", "     ", "abc\r", &"x".repeat(4001)] {
        let buffer = Buffer {
            text: bad.into(),
            grant: true,
            ..Buffer::default()
        };
        assert!(matches!(
            DraftSession::attach(buffer, bad.into()),
            Err(Failure::Changed)
        ));
    }
    for n in [1, 63, 64, 65] {
        let name = "a".repeat(n);
        assert_eq!(
            s.follow_up(&format!("save as {name}")),
            Err(if n > 64 {
                Failure::Clarify
            } else {
                Failure::Denied
            })
        );
    }
    s.editor.allow = true;
    assert_eq!(
        s.follow_up("Please save as Team_10-AM"),
        Ok(Verified::Saved)
    );
    assert_eq!(
        s.editor.copy.map(|pair| pair.0).as_deref(),
        Some("Team_10-AM.txt")
    );
    Ok(())
}
#[test]
fn unchanged_text_is_not_success_and_denial_keeps_undo() -> Result<(), Failure> {
    let mut s = draft()?;
    s.editor.proposal = Some("A more formal invitation for Friday.".into());
    assert_eq!(s.follow_up("make it more formal"), Ok(Verified::Revised));
    s.editor.proposal = Some("   ".into());
    assert_eq!(
        s.follow_up("make it more professional"),
        Err(Failure::InvalidRevision)
    );
    assert_eq!(s.follow_up("Save as Team"), Err(Failure::Denied));
    assert_eq!(s.follow_up("undo"), Ok(Verified::Restored));
    assert_eq!(s.editor.text, "Come on Friday!");
    assert_eq!(s.editor.writes, 2);
    Ok(())
}
