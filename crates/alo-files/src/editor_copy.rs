//! Create a separate UTF-8 copy inside an already opened and approved folder.
//! No path lookup above the leaf, temporary filename or overwrite fallback.
//! This is an execution primitive, never a source of approval.
use rustix::fs::{AtFlags, Mode, OFlags, linkat, openat};
use std::fs::File;
use std::io::{Read, Write};
use std::os::unix::fs::MetadataExt;

/// Distinguish pre-publication failures from a copy requiring inspection.
#[derive(Debug, PartialEq, Eq)]
pub enum CopyFailure {
    /// Not a supported filename or draft.
    Invalid,
    /// The new copy could not be staged or linked.
    Unavailable,
    /// A file already occupies the destination.
    Exists,
    /// The authorization or source document changed before publication.
    Cancelled,
    /// A copy was linked but could not be verified. Never retry automatically.
    Unverified,
}

/// Write a private anonymous inode and publish it once after rechecking the
/// exact approved request. Caller must hold a live grant and approval before
/// staging. The callback must revalidate the folder, document, cancellation
/// and grant immediately before the name becomes visible.
///
/// # Errors
/// Returns the stage of failure. Unsupported filesystems fail closed.
pub fn save_copy(
    folder: &File,
    name: &str,
    text: &str,
    still_current: impl FnOnce() -> bool,
) -> Result<(), CopyFailure> {
    save_copy_readback(folder, name, text, still_current).map(drop)
}

/// Like [save_copy], returning bytes read from the newly opened destination.
/// # Errors
/// Returns the same stage-specific failures as [save_copy].
pub fn save_copy_readback(
    folder: &File,
    name: &str,
    text: &str,
    still_current: impl FnOnce() -> bool,
) -> Result<String, CopyFailure> {
    let stem = name.strip_suffix(".txt").ok_or(CopyFailure::Invalid)?;
    if !(1..=64).contains(&stem.len())
        || !stem
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        || text.trim().is_empty()
        || text.len() > 4000
    {
        return Err(CopyFailure::Invalid);
    }
    publish(folder, name, text, still_current, |file| {
        file.write_all(text.as_bytes())
    })
}

/// Keep an incomplete write anonymous even when the filesystem fails mid-write.
fn publish(
    folder: &File,
    name: &str,
    text: &str,
    still_current: impl FnOnce() -> bool,
    write: impl FnOnce(&mut File) -> std::io::Result<()>,
) -> Result<String, CopyFailure> {
    let mut pending = File::from(
        openat(
            folder,
            ".",
            OFlags::TMPFILE.union(OFlags::WRONLY).union(OFlags::CLOEXEC),
            Mode::RUSR.union(Mode::WUSR),
        )
        .map_err(|_| CopyFailure::Unavailable)?,
    );
    write(&mut pending)
        .and_then(|()| pending.sync_all())
        .map_err(|_| CopyFailure::Unavailable)?;
    if !still_current() {
        return Err(CopyFailure::Cancelled);
    }
    linkat(&pending, "", folder, name, AtFlags::EMPTY_PATH).map_err(|e| {
        if e == rustix::io::Errno::EXIST {
            CopyFailure::Exists
        } else {
            CopyFailure::Unavailable
        }
    })?;
    verify(folder, name, &pending, text).map_err(|_| CopyFailure::Unverified)
}

/// Reopen through the approved folder. Reject substitutions before reading.
fn verify(folder: &File, name: &str, created: &File, text: &str) -> std::io::Result<String> {
    folder.sync_all()?;
    let saved = File::from(openat(
        folder,
        name,
        OFlags::RDONLY
            .union(OFlags::CLOEXEC)
            .union(OFlags::NOFOLLOW)
            .union(OFlags::NONBLOCK),
        Mode::empty(),
    )?);
    let a = created.metadata()?;
    let b = saved.metadata()?;
    if (a.dev(), a.ino()) != (b.dev(), b.ino()) || b.nlink() != 1 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut content = Vec::new();
    saved.take(4001).read_to_end(&mut content)?;
    if content != text.as_bytes() {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    String::from_utf8(content).map_err(|_| std::io::ErrorKind::InvalidData.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::a_folder_of_our_own;
    use std::fs;

    #[test]
    fn only_a_complete_private_copy_becomes_visible() -> std::io::Result<()> {
        let dir = a_folder_of_our_own("editor-copy");
        let folder = File::open(&dir)?;
        let name = "Invitation.txt";
        let target = dir.join(name);
        let draft = "Friday at ten.\nCafé";
        assert_eq!(
            save_copy(&folder, name, draft, || false),
            Err(CopyFailure::Cancelled)
        );
        assert_eq!(fs::read_dir(&dir)?.count(), 0);
        assert_eq!(save_copy(&folder, name, draft, || !target.exists()), Ok(()));
        assert_eq!(
            save_copy(&folder, name, "duplicate", || true),
            Err(CopyFailure::Exists)
        );
        assert_eq!(fs::read_to_string(&target)?, draft);
        assert_eq!(target.metadata()?.mode() & 0o777, 0o600);
        let original = File::open(&target)?;
        assert!(verify(&folder, name, &original, "Friday").is_err());
        fs::rename(&target, dir.join("old"))?;
        // A symlink to the very same inode would pass a metadata and byte check.
        std::os::unix::fs::symlink(dir.join("old"), &target)?;
        assert!(verify(&folder, name, &original, draft).is_err());
        fs::remove_file(&target)?;
        fs::write(&target, draft)?;
        assert!(verify(&folder, name, &original, draft).is_err());
        fs::remove_dir_all(dir)
    }

    #[test]
    fn invalid_names_and_symlinks_never_replace_files() -> std::io::Result<()> {
        let dir = a_folder_of_our_own("editor-links");
        let folder = File::open(&dir)?;
        for name in [
            "../other.txt",
            "a/b.txt",
            ".txt",
            "a.txt.txt",
            "test",
            "/absolute.txt",
        ] {
            assert_eq!(
                save_copy(&folder, name, "new", || true),
                Err(CopyFailure::Invalid)
            );
        }
        let other = dir.join("private");
        fs::write(&other, "original")?;
        std::os::unix::fs::symlink(&other, dir.join("Link.txt"))?;
        assert_eq!(
            save_copy(&folder, "Link.txt", "new", || true),
            Err(CopyFailure::Exists)
        );
        assert_eq!(fs::read_to_string(other)?, "original");
        fs::remove_dir_all(dir)
    }

    #[test]
    fn interrupted_writes_and_racing_names_are_safe() -> std::io::Result<()> {
        let dir = a_folder_of_our_own("editor-interrupted");
        let folder = File::open(&dir)?;
        let name = "Plan.txt";
        let target = dir.join(name);
        let result = publish(
            &folder,
            name,
            "full draft",
            || true,
            |file| {
                file.write_all(b"full")?;
                Err(std::io::ErrorKind::WriteZero.into())
            },
        );
        assert_eq!(result, Err(CopyFailure::Unavailable));
        assert_eq!(fs::read_dir(&dir)?.count(), 0);
        let result = save_copy(&folder, name, "full draft", || {
            fs::write(&target, "someone else").is_ok()
        });
        assert_eq!(result, Err(CopyFailure::Exists));
        assert_eq!(fs::read_to_string(&target)?, "someone else");
        let original = File::open(&target)?;
        fs::hard_link(&target, dir.join("alias"))?;
        assert!(verify(&folder, name, &original, "someone else").is_err());
        let mismatched = publish(
            &folder,
            "Other.txt",
            "exact",
            || true,
            |file| file.write_all(b"wrong"),
        );
        assert_eq!(mismatched, Err(CopyFailure::Unverified));
        fs::remove_dir_all(dir)
    }

    #[test]
    fn require_a_safe_stem_and_bounded_content() -> std::io::Result<()> {
        let dir = a_folder_of_our_own("editor-limits");
        let folder = File::open(&dir)?;
        for text in ["", "  ", &"x".repeat(4001)] {
            assert_eq!(
                save_copy(&folder, "A.txt", text, || true),
                Err(CopyFailure::Invalid)
            );
        }
        let name = format!("{}.txt", "x".repeat(65));
        assert_eq!(
            save_copy(&folder, &name, "ok", || true),
            Err(CopyFailure::Invalid)
        );
        for stem in ["A", "Work_1-2", &"x".repeat(64)] {
            let name = format!("{stem}.txt");
            assert_eq!(
                save_copy(&folder, &name, &"x".repeat(4000), || true),
                Ok(())
            );
        }
        fs::remove_dir_all(dir)
    }
}
