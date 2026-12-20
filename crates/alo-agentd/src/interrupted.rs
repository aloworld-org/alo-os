//! Read-only restart diagnostics. Neither a marker nor a record authorizes
//! a retry. Even a recorded execution says nothing about the current outcome.
use alo_keeping::{ActionKind, NotKept, Reading, Writing};
use std::collections::HashMap;

/// Only aggregate counts may enter the service log.
#[derive(Default, Debug, PartialEq, Eq)]
struct Counts {
    /// One matching record says the verb ran.
    recorded: usize,
    /// No unique matching execution, or a marker we cannot trust.
    unknown: usize,
}

/// A scan failure invalidates all partial observations. Never print its path.
pub(super) fn report(writer: &Writing) {
    match inspect(writer) {
        Ok(Counts {
            recorded: 0,
            unknown: 0,
        }) => {}
        Ok(Counts { recorded, unknown }) => eprintln!(
            "alo-agentd: pending markers with recorded execution {recorded}, unknown {unknown}, outcomes unverified"
        ),
        Err(_) => eprintln!("alo-agentd: pending action evidence unavailable, outcomes unknown"),
    }
}

/// Compare only exact identities and typed verbs. A second entry for the
/// same identity makes the evidence ambiguous, even if both agree.
fn inspect(writer: &Writing) -> Result<Counts, NotKept> {
    let mut pending = HashMap::new();
    let mut counts = Counts::default();
    writer.visit_pending(|marker| {
        if let Some((id, kind)) = marker {
            pending.insert(id, (kind, None));
        } else {
            counts.unknown += 1;
        }
    })?;
    if pending.is_empty() {
        return Ok(counts);
    }
    let reading = Reading::believed_at(writer.path())?;
    if reading.damage().nothing_wrong() && reading.disagreement().agrees() {
        for entry in reading.record().everything() {
            let Some((kind, seen)) = entry.action_attempt().and_then(|id| pending.get_mut(&id))
            else {
                continue;
            };
            let verb = match kind {
                ActionKind::Install => alo_software::INSTALL_APPLICATION,
                ActionKind::OpenFile => alo_applications::OPEN_FILE_IN_APPLICATION,
            };
            *seen = Some(
                seen.is_none()
                    && entry.happened().ran()
                    && entry.what().is_some_and(|what| what.verb().is(verb)),
            );
        }
    }
    counts.recorded = pending
        .values()
        .filter(|(_, seen)| *seen == Some(true))
        .count();
    counts.unknown += pending.len() - counts.recorded;
    Ok(counts)
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "unexpected storage and fixture errors fail the test"
)]
mod tests {
    use super::*;
    use alo_record::{ActionAttempt, Entry};
    use std::fs;

    /// A retry of the third step.
    const ID: ActionAttempt = ActionAttempt {
        task: [7; 16],
        step: 2,
        attempt: 1,
    };

    /// A result fixture without invoking a capability.
    fn ran(verb: &str) -> Entry {
        serde_json::from_value(serde_json::json!({
            "at": std::time::SystemTime::now(),
            "happened": {"ran":{"agent":"@test", "against":[], "from_approval":1,
                "what":{"verb":verb,"effect":"change","sentence":"test","arguments":{}}}}
        }))
        .unwrap()
    }

    #[test]
    fn restart_observes_without_consuming_or_replaying() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("record");
        let mut writer = Writing::opening(&path).unwrap();
        assert_eq!(inspect(&writer).unwrap(), Counts::default());
        drop(writer.begin_action(ID, ActionKind::Install).unwrap());
        let entry = ran(alo_software::INSTALL_APPLICATION);
        writer.keep(&entry).unwrap();
        writer
            .keep(
                &entry
                    .clone()
                    .for_attempt(ActionAttempt { attempt: 0, ..ID }),
            )
            .unwrap();
        assert_eq!(inspect(&writer).unwrap().unknown, 1);
        writer.keep(&entry.for_attempt(ID)).unwrap();
        drop(writer);
        let before = fs::read(&path).unwrap();
        for _ in 0..2 {
            let reopened = Writing::opening(&path).unwrap();
            assert_eq!(
                inspect(&reopened).unwrap(),
                Counts {
                    recorded: 1,
                    unknown: 0
                }
            );
            assert_eq!(fs::read(&path).unwrap(), before);
        }
    }

    #[test]
    fn conflicting_duplicate_or_torn_records_never_confirm_execution() {
        use std::io::Write;
        for verb in [
            alo_software::INSTALL_APPLICATION,
            alo_applications::OPEN_FILE_IN_APPLICATION,
        ] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("record");
            let mut writer = Writing::opening(&path).unwrap();
            drop(writer.begin_action(ID, ActionKind::OpenFile).unwrap());
            let entry = ran(verb).for_attempt(ID);
            writer.keep(&entry).unwrap();
            assert_eq!(
                inspect(&writer).unwrap().recorded,
                usize::from(verb == alo_applications::OPEN_FILE_IN_APPLICATION)
            );
            let original = fs::read(&path).unwrap();
            writer.keep(&entry).unwrap();
            assert_eq!(inspect(&writer).unwrap().unknown, 1);
            fs::write(&path, original).unwrap();
            fs::OpenOptions::new()
                .append(true)
                .open(&path)
                .unwrap()
                .write_all(b"{")
                .unwrap();
            assert_eq!(inspect(&writer).unwrap().unknown, 1);
        }
    }

    #[test]
    fn untrusted_record_or_missing_directory_discards_all_findings() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("record");
        let mut writer = Writing::opening(&path).unwrap();
        drop(writer.begin_action(ID, ActionKind::Install).unwrap());
        writer
            .keep(&ran(alo_software::INSTALL_APPLICATION).for_attempt(ID))
            .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o660)).unwrap();
        assert!(inspect(&writer).is_err());
        drop(dir);
        assert!(inspect(&writer).is_err());
    }
}
