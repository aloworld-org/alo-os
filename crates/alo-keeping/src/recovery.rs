//! Read-only discovery for restart reconciliation. A valid marker identifies
//! an intent, never a grant, an executed action or a verified result.
use crate::{ActionKind, NotKept, Writing};
use alo_record::ActionAttempt;
use rustix::fs::{Mode, OFlags};
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

impl Writing {
    /// Visit only this record's pending siblings. Each unreadable, malformed
    /// or untrusted marker yields None. Never expose its bytes or filename.
    /// The caller must discard partial findings if directory enumeration fails.
    ///
    /// # Errors
    /// Returns a record read error if the directory cannot be fully enumerated.
    pub fn visit_pending(
        &self,
        mut visit: impl FnMut(Option<(ActionAttempt, ActionKind)>),
    ) -> Result<(), NotKept> {
        let path = self.path();
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut prefix = path.file_name().unwrap_or_default().as_bytes().to_vec();
        prefix.extend_from_slice(b".pending-");
        let failed = |why| NotKept::reading(path, &why);
        for item in fs::read_dir(parent).map_err(failed)? {
            let item = item.map_err(failed)?;
            let name = item.file_name();
            if let Some(suffix) = name.as_bytes().strip_prefix(prefix.as_slice()) {
                visit(identity(suffix).and_then(|id| kind(&item).map(|action| (id, action))));
            }
        }
        Ok(())
    }
}

/// Only the writer's canonical form may correlate with an existing result.
fn identity(bytes: &[u8]) -> Option<ActionAttempt> {
    let suffix = std::str::from_utf8(bytes).ok()?;
    let (task, rest) = suffix.split_once('-')?;
    let (step, attempt) = rest.split_once('-')?;
    let task = u128::from_str_radix(task, 16).ok()?;
    let step: u32 = step.parse().ok()?;
    let attempt: u32 = attempt.parse().ok()?;
    (suffix == format!("{task:032x}-{step}-{attempt}")).then_some(ActionAttempt {
        task: task.to_be_bytes(),
        step,
        attempt,
    })
}

/// Reject special files before opening and recheck the opened descriptor.
/// Read at most one byte beyond the longest v1 payload, even during a race.
fn kind(item: &fs::DirEntry) -> Option<ActionKind> {
    if !item.file_type().ok()?.is_file() {
        return None;
    }
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = File::from(rustix::fs::open(item.path(), flags, Mode::empty()).ok()?);
    let meta = file.metadata().ok()?;
    if !meta.is_file()
        || meta.nlink() != 1
        || meta.uid() != rustix::process::geteuid().as_raw()
        || meta.mode() & 0o077 != 0
    {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(14).read_to_end(&mut bytes).ok()?;
    match bytes.as_slice() {
        b"v1 install\n" => Some(ActionKind::Install),
        b"v1 open-file\n" => Some(ActionKind::OpenFile),
        _ => None,
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "unexpected I/O errors fail the fixture")]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn findings(writer: &Writing) -> Vec<Option<(ActionAttempt, ActionKind)>> {
        let mut seen = Vec::new();
        writer.visit_pending(|item| seen.push(item)).unwrap();
        seen
    }

    #[test]
    fn restart_finds_only_our_attempts_without_consuming_them() {
        let folder = crate::testing::a_folder_of_our_own("restart");
        let path = folder.join("record");
        let mut writer = Writing::opening(&path).unwrap();
        let first = ActionAttempt {
            task: 0xabc_u128.to_be_bytes(),
            step: 12,
            attempt: 3,
        };
        let next = ActionAttempt {
            step: u32::MAX,
            attempt: 0,
            ..first
        };
        drop(writer.begin_action(first, ActionKind::Install).unwrap());
        drop(writer.begin_action(next, ActionKind::OpenFile).unwrap());
        drop(writer);
        let other = Writing::opening(&folder.join("other")).unwrap();
        assert!(findings(&other).is_empty());
        let writer = Writing::opening(&path).unwrap();
        for _ in 0..2 {
            let seen = findings(&writer);
            assert_eq!(seen.len(), 2);
            assert!(seen.contains(&Some((first, ActionKind::Install))));
            assert!(seen.contains(&Some((next, ActionKind::OpenFile))));
        }
        fs::remove_dir_all(folder).unwrap();
        assert!(writer.visit_pending(|_| {}).is_err());
    }

    #[test]
    fn partial_or_untrusted_markers_are_unknown() {
        let folder = crate::testing::a_folder_of_our_own("unknown");
        let writer = Writing::opening(&folder.join("record")).unwrap();
        let marker = folder.join(format!("record.pending-{:032x}-1-0", 7));
        for body in [
            "",
            "v1 inst",
            "v1 open-file",
            "v1 open-file\nx",
            "v2 install\n",
        ] {
            fs::write(&marker, body).unwrap();
            fs::set_permissions(&marker, fs::Permissions::from_mode(0o600)).unwrap();
            assert_eq!(findings(&writer), [None]);
        }
        fs::write(&marker, "v1 install\n").unwrap();
        fs::set_permissions(&marker, fs::Permissions::from_mode(0o640)).unwrap();
        assert_eq!(findings(&writer), [None]);
        fs::set_permissions(&marker, fs::Permissions::from_mode(0o600)).unwrap();
        let target = folder.join("private");
        fs::hard_link(&marker, &target).unwrap();
        assert_eq!(findings(&writer), [None]);
        fs::remove_file(&marker).unwrap();
        symlink(&target, &marker).unwrap();
        assert_eq!(findings(&writer), [None]);
        fs::remove_file(&marker).unwrap();
        fs::create_dir(&marker).unwrap();
        assert_eq!(findings(&writer), [None]);
        fs::remove_dir(&marker).unwrap();
        let alias = folder.join("record.pending-7-1-0");
        fs::rename(&target, alias).unwrap();
        assert_eq!(findings(&writer), [None]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn aliases_cannot_impersonate_an_attempt() {
        for suffix in [
            "1-2-3",
            "000000000000000000000000000000AF-2-3",
            "000000000000000000000000000000af-02-3",
            "000000000000000000000000000000af-2-+3",
            "000000000000000000000000000000af-2-4294967296",
        ] {
            assert_eq!(identity(suffix.as_bytes()), None);
        }
    }
}
