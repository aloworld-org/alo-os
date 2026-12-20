//! Private write-ahead markers beside the single-writer record. A marker is
//! evidence of intent only, even if a crash left it beside a complete result.
//! No prompt, application, path, grant or replayable arguments are stored.
use crate::{NotKept, Writing};
use alo_record::ActionAttempt;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

/// The two operations currently assigned durable attempt identities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    /// Install a catalogued application.
    Install,
    /// Request that an application open a file.
    OpenFile,
}

/// Dropping this handle deliberately leaves the evidence on disk.
#[derive(Debug)]
#[must_use]
pub struct PendingAction {
    /// Unique to the record and opaque attempt, independent of user input.
    path: PathBuf,
    /// Sync both creation and removal against the same parent.
    directory: File,
}

impl Writing {
    /// Exclusively reserve the attempt before execution. A truncated marker
    /// blocks reuse exactly like an intact one. The record format is unchanged.
    ///
    /// # Errors
    /// Refuses collisions, failed writes and failed durability barriers.
    pub fn begin_action(
        &mut self,
        id: ActionAttempt,
        kind: ActionKind,
    ) -> Result<PendingAction, NotKept> {
        let mut name = self.path().as_os_str().to_owned();
        name.push(format!(
            ".pending-{:032x}-{}-{}",
            u128::from_be_bytes(id.task),
            id.step,
            id.attempt
        ));
        let path = PathBuf::from(name);
        let create = || -> std::io::Result<File> {
            let directory = File::open(
                path.parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(std::path::Path::new(".")),
            )?;
            let mut options = OpenOptions::new();
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            let mut file = options.write(true).create_new(true).open(&path)?;
            file.write_all(match kind {
                ActionKind::Install => b"v1 install\n",
                ActionKind::OpenFile => b"v1 open-file\n",
            })?;
            file.sync_all()?;
            directory.sync_all()?;
            Ok(directory)
        };
        let directory = create().map_err(|error| NotKept::adding(&path, &error.to_string()))?;
        Ok(PendingAction { path, directory })
    }
}

impl PendingAction {
    /// Remove the marker only after the matching result has been synced.
    ///
    /// # Errors
    /// Returns the storage error if cleanup could not be confirmed.
    pub fn recorded(self) -> Result<(), NotKept> {
        fs::remove_file(&self.path)
            .and_then(|()| self.directory.sync_all())
            .map_err(|error| NotKept::adding(&self.path, &error.to_string()))
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "unexpected storage errors fail the fixture"
)]
mod tests {
    use super::*;

    #[test]
    fn an_interruption_leaves_private_evidence_and_blocks_duplicate_attempts() {
        let folder = crate::testing::a_folder_of_our_own("pending");
        let path = folder.join("record");
        let id = ActionAttempt {
            task: [3; 16],
            step: 4,
            attempt: 0,
        };
        let mut writer = Writing::opening(&path).unwrap();
        let original = fs::read(&path).unwrap();
        let first = writer.begin_action(id, ActionKind::Install).unwrap();
        // Syncing the working directory instead of the actual parent can
        // succeed while leaving the new directory entry vulnerable to loss.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let expected = fs::metadata(&folder).unwrap();
            let opened = first.directory.metadata().unwrap();
            assert_eq!(
                (opened.dev(), opened.ino()),
                (expected.dev(), expected.ino())
            );
        }
        let marker = first.path.clone();
        drop(first);
        drop(writer);
        let mut writer = Writing::opening(&path).unwrap();
        assert!(writer.begin_action(id, ActionKind::OpenFile).is_err());
        assert_eq!(fs::read(&marker).unwrap(), b"v1 install\n");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&marker).unwrap().permissions().mode() & 0o077,
                0
            );
        }
        fs::write(&marker, b"v1 ins").unwrap();
        assert!(writer.begin_action(id, ActionKind::Install).is_err());
        let second = writer
            .begin_action(ActionAttempt { step: 5, ..id }, ActionKind::OpenFile)
            .unwrap();
        let other = second.path.clone();
        assert_eq!(fs::read(&other).unwrap(), b"v1 open-file\n");
        second.recorded().unwrap();
        assert!(!other.exists());
        assert_eq!(fs::read(&marker).unwrap(), b"v1 ins");
        assert_eq!(fs::read(path).unwrap(), original);
        fs::remove_dir_all(folder).unwrap();
    }
}
