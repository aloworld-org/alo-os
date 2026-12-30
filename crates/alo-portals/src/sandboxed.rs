//! Which application is asking, as its sandbox says and never as it says.
//!
//! ADR 0005: applications install as Flatpaks, sandboxed. A request on the bus
//! carries nothing an application could not have written itself — its bus name,
//! its arguments — so none of those can say which application it is. What can
//! is the sandbox: Flatpak places `.flatpak-info` at the root of every sandbox
//! it starts, read-only to the application, naming it under `[Application]`.
//! `xdg-desktop-portal` identifies applications the same way.
//!
//! `Sandboxes::application_of` (Linux) reads that file through the process's own
//! root, `/proc/<pid>/root/.flatpak-info`, for the process the bus says sent the
//! request. The bus says it, not the caller: the backend asks
//! `GetConnectionCredentials` of the bus daemon, which read it from the socket.
//!
//! # Named by the process, never by a number
//!
//! The process is handed in **held** — `HeldProcess`, a process descriptor —
//! never as a bare number, and what its root says counts only if the process
//! held is still alive once the file has been read. A process that ended while
//! its sandbox was read may have had its number given to another process, whose
//! root was read in its place: that caller is [`Sandboxed::Gone`], never named.
//! `crate::caller` says how the process is held for each kind of bus daemon.
//!
//! # A process with no sandbox is nobody
//!
//! A program outside a sandbox has no `.flatpak-info`, and is answered with the
//! portal's refusal and recorded as unidentified. It is refused rather than
//! waved through because nothing says which application it is, so there is no
//! grant it could be judged against — and a program running unconfined as the
//! person does not need a portal to reach what the person can reach.
//!
//! # What this does not stop
//!
//! A process running as the person can build its own mount namespace, put a
//! `.flatpak-info` of its choosing at its root, and be named as that
//! application. It gains nothing by it: such a process already reaches the
//! person's files and keyring directly (ADR 0022's limitation), which is more
//! than any grant it could borrow. What this does hold is what matters for a
//! sandboxed application — that one cannot name itself as another, because it
//! cannot write the file at its own root.

use std::io::Read;
use std::path::{Path, PathBuf};

/// The most bytes of `.flatpak-info` that are read.
///
/// Flatpak writes a few hundred; anything this long is not one of its files.
const LONGEST_INFO: u64 = 64 * 1024;

/// Where processes are found, and how their sandbox is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sandboxes {
    /// The directory each process is a numbered directory in.
    processes: PathBuf,
}

impl Sandboxes {
    /// This machine's processes, under `/proc`.
    #[must_use]
    pub fn of_this_machine() -> Self {
        Self::under("/proc")
    }

    /// Processes under another directory laid out as `/proc` is — for a test
    /// that cannot start a sandbox, and still reads the file this reads.
    #[must_use]
    pub fn under(processes: impl Into<PathBuf>) -> Self {
        Self {
            processes: processes.into(),
        }
    }

    /// What the sandbox of the process `held` names, read through its number
    /// and counted only if the process held is still alive afterwards.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn application_of(&self, held: &crate::HeldProcess) -> Sandboxed {
        let named = self.named_by_number(held.number());
        if !held.is_still_alive() {
            return Sandboxed::Gone;
        }
        named.map_or(Sandboxed::Nobody, Sandboxed::Named)
    }

    /// Check a launch ID supplied by Flatpak against the same bounded snapshot
    /// as the application name. This identifies a process, never a document.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn matches_instance(
        &self,
        held: &crate::HeldProcess,
        application: &str,
        instance: &str,
    ) -> bool {
        self.info_for(held.number())
            .is_some_and(|info| matches_info(&info, application, instance))
            && held.is_still_alive()
    }

    /// Does this absolute path in the held process's mount namespace still
    /// refer to the regular file pinned by the caller? The caller must supply
    /// the granted path and descriptor and check the sandbox identity separately.
    /// This reads no contents and proves neither the active tab nor permission.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn sees_same_file(
        &self,
        held: &crate::HeldProcess,
        path: &Path,
        pinned: &std::fs::File,
    ) -> bool {
        use rustix::fs::{Mode, OFlags, ResolveFlags, open, openat2};
        use std::os::unix::fs::MetadataExt;
        let Ok(expected) = pinned.metadata() else {
            return false;
        };
        if !expected.is_file() || !path.is_absolute() {
            return false;
        }
        let root = self.processes.join(held.number().to_string()).join("root");
        let flags = OFlags::PATH.union(OFlags::CLOEXEC);
        let Ok(dir) = open(root, flags.union(OFlags::DIRECTORY), Mode::empty()) else {
            return false;
        };
        // Resolve absolute links such as Fedora's /home inside the peer root.
        // Never follow a final link or a procfs magic link into another tree.
        let Ok(fd) = openat2(
            dir,
            path,
            flags.union(OFlags::NOFOLLOW),
            Mode::empty(),
            ResolveFlags::IN_ROOT.union(ResolveFlags::NO_MAGICLINKS),
        ) else {
            return false;
        };
        std::fs::File::from(fd)
            .metadata()
            .is_ok_and(|seen| (seen.dev(), seen.ino()) == (expected.dev(), expected.ino()))
            && held.is_still_alive()
    }

    /// The identifier the sandbox under process number `process` names, or
    /// [`None`] for no sandbox, or one whose file says no application.
    ///
    /// Private, and only ever reached through a held process: a number on its
    /// own names whichever process has it now.
    #[cfg_attr(
        not(any(test, target_os = "linux")),
        expect(
            dead_code,
            reason = "read only through a held process, which is Linux's"
        )
    )]
    fn named_by_number(&self, process: u32) -> Option<String> {
        self.info_for(process)
            .and_then(|text| named_in(&text).map(str::to_owned))
    }

    /// Read one bounded Flatpak record through the held process’s root.
    fn info_for(&self, process: u32) -> Option<String> {
        let info = self
            .processes
            .join(process.to_string())
            .join("root")
            .join(".flatpak-info");
        read_bounded(&info)
    }
}

/// Require a single occurrence of each identity field. Keep the number as
/// written, with the same 20-digit limit as alo-launching's Flatpak reader.
#[cfg(target_os = "linux")]
fn matches_info(info: &str, application: &str, instance: &str) -> bool {
    if application.is_empty()
        || !(1..=20).contains(&instance.len())
        || !instance.bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    let mut group = "";
    let mut name = None;
    let mut id = None;
    for line in info.lines().map(str::trim) {
        if line.starts_with('[') {
            group = line;
        } else if let Some((key, value)) = line.split_once('=') {
            let field = match (group, key.trim()) {
                ("[Application]", "name") => &mut name,
                ("[Instance]", "instance-id") => &mut id,
                _ => continue,
            };
            if field.replace(value.trim()).is_some() {
                return false;
            }
        }
    }
    name == Some(application) && id == Some(instance)
}

/// Which application a caller is, as its sandbox says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sandboxed {
    /// The sandbox of the caller's process names this application, and the
    /// process was still the one held once it had been read.
    Named(String),
    /// Nothing names an application: a program with no sandbox, a sandbox
    /// that names none, or a bus that would not say which process is behind
    /// the connection.
    Nobody,
    /// The process behind the connection ended while it was being identified,
    /// or the bus no longer says it is the connection's, so whatever was read
    /// may have been another process's.
    Gone,
}

impl Sandboxed {
    /// The application named, and nothing for a caller nobody named or one
    /// that was gone.
    #[must_use]
    pub fn into_application(self) -> Option<String> {
        match self {
            Self::Named(application) => Some(application),
            Self::Nobody | Self::Gone => None,
        }
    }
}

/// The file's text, when it is there, is text, and is not too long to be one.
#[cfg_attr(
    not(any(test, target_os = "linux")),
    expect(
        dead_code,
        reason = "read only through a held process, which is Linux's"
    )
)]
fn read_bounded(at: &Path) -> Option<String> {
    let file = std::fs::File::open(at).ok()?;
    let mut text = String::new();
    let read = file.take(LONGEST_INFO + 1).read_to_string(&mut text).ok()?;
    (u64::try_from(read).ok()? <= LONGEST_INFO).then_some(text)
}

/// The `name` under `[Application]`, as a key file writes it.
///
/// A runtime's sandbox names itself under `[Runtime]`, and is not an
/// application.
#[cfg_attr(
    not(any(test, target_os = "linux")),
    expect(
        dead_code,
        reason = "read only through a held process, which is Linux's"
    )
)]
fn named_in(info: &str) -> Option<&str> {
    let mut in_application = false;
    for line in info.lines().map(str::trim) {
        if line.starts_with('[') {
            in_application = line == "[Application]";
            continue;
        }
        if !in_application {
            continue;
        }
        if let Some((key, value)) = line.split_once('=')
            && key.trim() == "name"
        {
            let value = value.trim();
            return (!value.is_empty()).then_some(value);
        }
    }
    None
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]
mod tests {
    use super::*;

    /// What Flatpak writes, cut to what matters.
    const FRACTAL: &str = "[Application]\nname=org.gnome.Fractal\nruntime=runtime/org.gnome.Platform/x86_64/48\n\n[Instance]\ninstance-id=1234\n";

    /// **The application is read from `[Application]`, and nowhere else.**
    #[test]
    fn the_name_is_read_from_the_application_group() {
        assert_eq!(named_in(FRACTAL), Some("org.gnome.Fractal"));
        assert_eq!(
            named_in("[Instance]\nname=org.forged.Name\n[Application]\nname = org.gnome.Fractal\n"),
            Some("org.gnome.Fractal")
        );
        for nobody in [
            "",
            "[Runtime]\nname=org.gnome.Platform\n",
            "name=org.gnome.Fractal\n",
            "[Application]\nname=\n",
            "[Application]\nruntime=runtime/org.gnome.Platform\n",
        ] {
            assert_eq!(named_in(nobody), None, "{nobody:?}");
        }
    }

    /// **A process's root is found under its number**, and a
    /// process with no sandbox, or a file too long to be Flatpak's, is nobody.
    #[test]
    fn a_process_is_read_through_its_own_root() {
        let processes =
            std::env::temp_dir().join(format!("alo-portals-sandboxes-{}", std::process::id()));
        let root = processes.join("41").join("root");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(".flatpak-info"), FRACTAL).unwrap();
        let long = processes.join("42").join("root");
        std::fs::create_dir_all(&long).unwrap();
        let padded = format!(
            "{FRACTAL}{}",
            "#".repeat(usize::try_from(LONGEST_INFO).unwrap())
        );
        std::fs::write(long.join(".flatpak-info"), padded).unwrap();

        let sandboxes = Sandboxes::under(&processes);
        assert_eq!(
            sandboxes.named_by_number(41).as_deref(),
            Some("org.gnome.Fractal")
        );
        assert_eq!(sandboxes.named_by_number(42), None);
        assert_eq!(sandboxes.named_by_number(43), None);
        std::fs::remove_dir_all(&processes).unwrap();
    }
}

#[cfg(all(test, target_os = "linux"))]
mod instances {
    use super::*;
    const APP: &str = "org.gnome.TextEditor";
    const INFO: &str = "[Application]\nname=org.gnome.TextEditor\n[Instance]\ninstance-id=123\n";

    #[test]
    fn require_one_unambiguous_pair_in_the_right_groups() {
        assert!(matches_info(INFO, APP, "123"));
        assert!(!matches_info(INFO, "org.gnome.Other", "123"));
        assert!(!matches_info(INFO, APP, "0123"));
        for bad in ["", "123x", "+123", "١٢٣", "123456789012345678901"] {
            assert!(!matches_info(&INFO.replace("123", bad), APP, bad));
        }
        for good in ["0", "12345678901234567890"] {
            assert!(matches_info(&INFO.replace("123", good), APP, good));
        }
        for bad in [
            INFO.replace("[Instance]", "[Context]"),
            INFO.replace("[Application]", "[Runtime]"),
            INFO.replace("name=", "other="),
            INFO.replace("instance-id=", "other="),
            format!("{INFO}instance-id=123\n"),
            format!("{INFO}instance-id=456\n"),
            format!("{INFO}[Application]\nname={APP}\n"),
            format!("{INFO}[Instance]\ninstance-id=123\n"),
            INFO.replace("name=", "name=other\nname="),
            INFO.replace(APP, ""),
        ] {
            assert!(!matches_info(&bad, APP, "123"), "{bad}");
        }
        assert!(!matches_info(&INFO.replace(APP, ""), "", "123"));
    }

    #[test]
    fn compare_a_pinned_file_inside_the_peer_root() -> std::io::Result<()> {
        use std::fs::{self, File};
        use std::os::unix::fs::symlink;
        let held = crate::HeldProcess::opened_for(std::process::id())
            .ok_or_else(|| std::io::Error::other("pidfd"))?;
        let dir = std::env::temp_dir().join(format!("alo-file-view-{}", held.number()));
        fs::create_dir(&dir)?;
        let root = dir.join(held.number().to_string()).join("root");
        let boxes = Sandboxes::under(&dir);
        let original = dir.join("note.txt");
        fs::write(&original, "same")?;
        let pinned = File::open(&original)?;
        let sees = |name: &str| boxes.sees_same_file(&held, Path::new(name), &pinned);
        assert!(!sees("/note.txt"));
        fs::create_dir_all(root.join("var/home"))?;
        symlink("/var/home", root.join("home"))?;
        let target = root.join("var/home/note.txt");
        fs::hard_link(&original, &target)?;
        assert!(sees("/home/note.txt"));
        assert!(!sees("home/note.txt"));
        assert!(!sees("/missing"));
        assert!(!boxes.sees_same_file(&held, Path::new("/var"), &File::open(root.join("var"))?));
        symlink("/home/note.txt", root.join("link"))?;
        assert!(!sees("/link"));
        assert!(!sees(
            original
                .to_str()
                .ok_or_else(|| std::io::Error::other("path"))?
        ));
        fs::rename(&target, root.join("previous"))?;
        fs::write(target, "same")?;
        assert!(!sees("/home/note.txt"));
        fs::remove_dir_all(dir)
    }

    #[test]
    fn a_dead_process_cannot_keep_its_instance() -> std::io::Result<()> {
        let mut child = std::process::Command::new("sleep").arg("30").spawn()?;
        let held = crate::HeldProcess::opened_for(child.id())
            .ok_or_else(|| std::io::Error::other("pidfd"))?;
        let dir = std::env::temp_dir().join(format!("alo-dead-instance-{}", child.id()));
        let root = dir.join(child.id().to_string()).join("root");
        std::fs::create_dir_all(&root)?;
        std::fs::write(root.join(".flatpak-info"), INFO)?;
        let boxes = Sandboxes::under(&dir);
        assert!(boxes.matches_instance(&held, APP, "123"));
        let pinned = std::fs::File::open(root.join(".flatpak-info"))?;
        let path = Path::new("/.flatpak-info");
        assert!(boxes.sees_same_file(&held, path, &pinned));
        child.kill()?;
        child.wait()?;
        assert!(!boxes.sees_same_file(&held, path, &pinned));
        assert!(!boxes.matches_instance(&held, APP, "123"));
        std::fs::remove_dir_all(dir)
    }
}
