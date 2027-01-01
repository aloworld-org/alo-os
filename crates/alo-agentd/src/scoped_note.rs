//! Bind a scoped editor launch to one regular file across the socket wait.
//! This is metadata only. It proves neither the active tab nor write authority.
use rustix::fs::{CWD, Mode, OFlags, ResolveFlags, openat2};
use std::fs::{File, Metadata};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

/// Hold the inode so the filesystem cannot recycle its number during launch.
pub(crate) struct Pin {
    /// A path descriptor, with no ability to read or write the file.
    file: File,
    /// Snapshot before dispatch, including change time.
    before: Metadata,
}

impl Pin {
    /// The daemon has already resolved the path and checked both grants.
    /// Reject links anywhere in the resolved path, including replaced parents.
    pub(crate) fn capture(path: &Path) -> Option<Self> {
        let file = File::from(
            openat2(
                CWD,
                path,
                OFlags::PATH.union(OFlags::CLOEXEC),
                Mode::empty(),
                ResolveFlags::NO_SYMLINKS,
            )
            .ok()?,
        );
        let before = file.metadata().ok()?;
        (before.is_file() && before.nlink() == 1).then_some(Self { file, before })
    }

    /// Reopen independently and check the original descriptor again.
    pub(crate) fn still_at(&self, path: &Path) -> bool {
        let Some(now) = Self::capture(path) else {
            return false;
        };
        let identity = |m: &Metadata| (m.dev(), m.ino(), m.len(), m.ctime(), m.ctime_nsec());
        let original = identity(&self.before);
        original == identity(&now.before)
            && self
                .file
                .metadata()
                .is_ok_and(|held| identity(&held) == original)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::symlink;

    #[test]
    fn only_one_regular_name_without_links() -> std::io::Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("note");
        assert!(Pin::capture(&path).is_none());
        assert!(Pin::capture(root.path()).is_none());
        fs::write(&path, "before")?;
        let held = Pin::capture(&path).ok_or(std::io::ErrorKind::NotFound)?;
        assert!(held.still_at(&path));
        let other = root.path().join("other");
        fs::write(&other, "before")?;
        assert!(!held.still_at(&other));
        let alias = root.path().join("alias");
        symlink(&path, &alias)?;
        assert!(!held.still_at(&alias));
        let parent = root.path().join("parent");
        symlink(root.path(), &parent)?;
        assert!(!held.still_at(&parent.join("note")));
        fs::hard_link(&path, root.path().join("second"))?;
        assert!(Pin::capture(&path).is_none());
        assert!(!held.still_at(&path));
        Ok(())
    }

    #[test]
    fn change_in_place_invalidates_the_snapshot() -> std::io::Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("note");
        fs::write(&path, "first")?;
        let held = Pin::capture(&path).ok_or(std::io::ErrorKind::NotFound)?;
        fs::write(&path, "second")?;
        assert!(!held.still_at(&path));
        Ok(())
    }
}
