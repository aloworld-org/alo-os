//! Optional native Geany session. Only query a fresh, dedicated instance
//! after a granted file open. Never enumerate the user's usual editors.
use std::fs::{self, File, Metadata};
use std::io::{Read, Write};
use std::os::unix::{fs::MetadataExt, net::UnixStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Local to one dispatch. Keeping the inode pinned prevents inode reuse.
pub(crate) struct Pending {
    /// Private endpoint reserved for this editor.
    socket: PathBuf,
    /// Never accept the native editor for a sandboxed request or vice versa.
    packaged: bool,
    /// Keep the approved inode alive.
    pinned: File,
    /// Original identity and change time.
    before: Metadata,
}

impl Pending {
    /// Capture the approved target before dispatch.
    pub(crate) fn before(application: &str, file: &Path, runtime: &Path) -> Option<Self> {
        let packaged = match application {
            "geany" => false,
            "org.aloworld.Geany" => true,
            _ => return None,
        };
        let endpoint = runtime.join("alo-geany");
        let runtime = if packaged {
            endpoint.as_path()
        } else {
            runtime
        };
        let socket = alo_acting::opening_a_file::available_geany_socket(
            runtime,
            rustix::process::geteuid().as_raw(),
        )?;
        let pinned = pin(file)?;
        let before = pinned.metadata().ok()?;
        before.is_file().then_some(Self {
            socket,
            packaged,
            pinned,
            before,
        })
    }

    /// Require both editor evidence and stable file identity.
    pub(crate) fn confirmed(self, opened: alo_acting::Opened, file: &Path, editor: &Path) -> bool {
        if opened != alo_acting::Opened::InTheirWindow {
            return false;
        }
        let until = Instant::now().checked_add(Duration::from_secs(12));
        while until.is_some_and(|end| !end.saturating_duration_since(Instant::now()).is_zero()) {
            if let Some(stream) = connect(&self.socket) {
                let trusted = if self.packaged {
                    packaged_peer(&stream, editor, file, &self.before, Path::new("/proc"))
                } else {
                    peer_is_geany(&stream, editor)
                };
                return trusted
                    && exact(stream, file)
                    && self.pinned.metadata().is_ok_and(|m| same(&self.before, &m))
                    && pin(file)
                        .and_then(|f| f.metadata().ok())
                        .is_some_and(|m| same(&self.before, &m));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }
}

/// Hold a path without reading its contents or following a final symlink.
fn pin(file: &Path) -> Option<File> {
    use rustix::fs::{Mode, OFlags, open};
    open(
        file,
        OFlags::PATH.union(OFlags::NOFOLLOW).union(OFlags::CLOEXEC),
        Mode::empty(),
    )
    .ok()
    .map(File::from)
}

/// Check the inode and change time.
fn same(a: &Metadata, b: &Metadata) -> bool {
    (a.dev(), a.ino(), a.ctime(), a.ctime_nsec()) == (b.dev(), b.ino(), b.ctime(), b.ctime_nsec())
}

/// Do not block on a full listen queue.
fn connect(path: &Path) -> Option<UnixStream> {
    use rustix::net::{
        AddressFamily, SocketAddrUnix, SocketFlags, SocketType, connect, socket_with,
    };
    let fd = socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        SocketFlags::NONBLOCK.union(SocketFlags::CLOEXEC),
        None,
    )
    .ok()?;
    connect(&fd, &SocketAddrUnix::new(path).ok()?).ok()?;
    let stream = UnixStream::from(fd);
    stream.set_nonblocking(false).ok()?;
    Some(stream)
}

/// Only query a same-user system Geany process.
fn peer_is_geany(stream: &UnixStream, editor: &Path) -> bool {
    let Ok(peer) = rustix::net::sockopt::socket_peercred(stream) else {
        return false;
    };
    peer.uid == rustix::process::geteuid()
        && fs::read_link(format!("/proc/{}/exe", peer.pid.as_raw_nonzero()))
            .is_ok_and(|p| p == editor)
}

/// Require the live sandbox, the exact Fedora executable, and the same
/// approved inode inside the editor's mount namespace. A document portal
/// alias without matching inode evidence cannot confirm this operation.
fn packaged_peer(
    stream: &UnixStream,
    editor: &Path,
    file: &Path,
    before: &Metadata,
    processes: &Path,
) -> bool {
    use alo_portals::{HeldProcess, Sandboxes};
    let Ok(peer) = rustix::net::sockopt::socket_peercred(stream) else {
        return false;
    };
    if peer.uid != rustix::process::geteuid() {
        return false;
    }
    let Some(held) = u32::try_from(peer.pid.as_raw_nonzero().get())
        .ok()
        .and_then(HeldProcess::opened_for)
    else {
        return false;
    };
    if Sandboxes::under(processes)
        .application_of(&held)
        .into_application()
        .as_deref()
        != Some("org.aloworld.Geany")
    {
        return false;
    }
    let base = processes.join(held.number().to_string());
    let Ok(relative) = file.strip_prefix("/") else {
        return false;
    };
    if !pin(&base.join("root").join(relative))
        .and_then(|f| f.metadata().ok())
        .is_some_and(|seen| same(before, &seen))
    {
        return false;
    }
    let Ok(reference) = fs::read(editor) else {
        return false;
    };
    let Ok(binary) = File::open(base.join("exe")) else {
        return false;
    };
    let mut actual = Vec::new();
    !reference.is_empty()
        && binary
            .take(reference.len() as u64 + 1)
            .read_to_end(&mut actual)
            .is_ok()
        && actual == reference
        && held.is_still_alive()
}

/// Geany's doclist response ends with LF, ETX and EOF. Require the
/// complete single-document response. Never send it the expected path.
fn exact(mut stream: UnixStream, file: &Path) -> bool {
    let mut expected = file.as_os_str().as_encoded_bytes().to_vec();
    if expected.iter().any(u8::is_ascii_control) {
        return false;
    }
    if !file.is_absolute() {
        return false;
    }
    expected.extend_from_slice(b"\n\x03");
    // Geany accepts several commands per connection. End our request
    // stream so the editor can close after its single response.
    let wait = Duration::from_secs(8);
    if stream
        .set_write_timeout(Some(wait))
        .and_then(|()| stream.write_all(b"doclist\n"))
        .and_then(|()| stream.shutdown(std::net::Shutdown::Write))
        .is_err()
    {
        return false;
    }
    let Some(until) = Instant::now().checked_add(wait) else {
        return false;
    };
    let mut buffer = [0; 512];
    let mut rest = expected.as_slice();
    loop {
        if stream
            .set_read_timeout(Some(until.saturating_duration_since(Instant::now())))
            .is_err()
        {
            return false;
        }
        match stream.read(&mut buffer) {
            Ok(0) => return rest.is_empty(),
            Ok(count) => {
                let Some(tail) = buffer
                    .get(..count)
                    .and_then(|chunk| rest.strip_prefix(chunk))
                else {
                    return false;
                };
                rest = tail;
            }
            Err(_) => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packaged_session_needs_private_endpoint_and_sandbox() -> std::io::Result<()> {
        use std::os::unix::fs::PermissionsExt as _;
        let root = tempfile::tempdir()?;
        let runtime = root.path();
        let file = runtime.join("notes");
        fs::write(&file, "")?;
        let app = "org.aloworld.Geany";
        assert!(Pending::before(app, &file, runtime).is_none());
        let endpoint = runtime.join("alo-geany");
        fs::create_dir(&endpoint)?;
        fs::set_permissions(&endpoint, fs::Permissions::from_mode(0o700))?;
        let pending = Pending::before(app, &file, runtime)
            .ok_or_else(|| std::io::Error::other("expected a private endpoint"))?;
        assert!(pending.packaged);
        assert_eq!(pending.socket, endpoint.join("alo-geany.sock"));
        let (client, _peer) = UnixStream::pair()?;
        assert!(!packaged_peer(
            &client,
            &std::env::current_exe()?,
            &file,
            &pending.before,
            Path::new("/proc")
        ));
        fs::set_permissions(&endpoint, fs::Permissions::from_mode(0o755))?;
        assert!(Pending::before(app, &file, runtime).is_none());
        Ok(())
    }

    /// Keep kernel peer credentials and the live process handle real. Only
    /// the proc files are fixtures. Production always reads them from /proc.
    #[test]
    fn packaged_peer_requires_the_application_document_and_entire_binary() -> std::io::Result<()> {
        let (client, _server) = UnixStream::pair()?;
        let temp = tempfile::tempdir()?;
        let processes = temp.path();
        let process = processes.join(std::process::id().to_string());
        let root = process.join("root");
        fs::create_dir_all(&root)?;
        let info = root.join(".flatpak-info");
        let binary = process.join("exe");
        let reference = processes.join("system-geany");
        let approved = processes.join("approved");
        fs::write(&approved, "same contents")?;
        let document = root.join("notes");
        fs::hard_link(&approved, &document)?;
        let before = fs::metadata(&approved)?;
        let accepts =
            || packaged_peer(&client, &reference, Path::new("/notes"), &before, processes);

        // A one-byte prefix must not pass as the entire executable.
        fs::write(&reference, b"G")?;
        fs::write(&binary, b"G")?;
        fs::write(&info, "[Application]\nname=org.example.Other\n")?;
        assert!(!accepts());
        fs::write(&info, "[Application]\nname=org.aloworld.Geany\n")?;
        assert!(accepts());
        for bytes in [b"GX".as_slice(), b"X", b""] {
            fs::write(&binary, bytes)?;
            assert!(!accepts());
        }
        fs::write(&reference, b"")?;
        assert!(!accepts());
        fs::write(&reference, b"Geany")?;
        fs::write(&binary, b"Geany")?;
        assert!(accepts());
        let replacement = root.join("replacement");
        fs::write(&replacement, "same contents")?;
        fs::rename(replacement, &document)?;
        assert!(!accepts());
        Ok(())
    }

    #[test]
    fn only_a_matching_editor_and_unchanged_document_can_confirm() -> std::io::Result<()> {
        use std::os::unix::{fs::PermissionsExt as _, net::UnixListener};
        let exe = std::env::current_exe()?;
        for case in [
            "match",
            "changed",
            "other-path",
            "wrong-reply",
            "wrong-peer",
        ] {
            let dir = tempfile::tempdir()?;
            let runtime = dir.path();
            fs::set_permissions(runtime, fs::Permissions::from_mode(0o700))?;
            let path = runtime.join("notes");
            fs::write(&path, "original")?;
            assert!(Pending::before("other", &path, runtime).is_none());
            assert!(Pending::before("geany", runtime, runtime).is_none());
            let check = Pending::before("geany", &path, runtime)
                .ok_or_else(|| std::io::Error::other("no pin"))?;
            let private = Pending::before("geany", &path, runtime)
                .ok_or_else(|| std::io::Error::other("no pin"))?;
            assert!(!private.confirmed(alo_acting::Opened::InAlosCopy, &path, &exe));
            let server = UnixListener::bind(&check.socket)?;
            assert!(Pending::before("geany", &path, runtime).is_none());
            let other = runtime.join("another");
            fs::write(&other, "original")?;
            if case == "changed" {
                fs::write(&path, "changed")?;
                fs::rename(&other, &path)?;
            }
            let target = if case == "other-path" { &other } else { &path };
            let reply = if case == "wrong-reply" {
                &other
            } else {
                target
            };
            let bytes = format!("{}\n\x03", reply.display());
            let editor = if case == "wrong-peer" {
                Path::new("/usr/bin/geany")
            } else {
                &exe
            };
            let responder = std::thread::spawn(move || -> std::io::Result<()> {
                server.set_nonblocking(true)?;
                let (mut client, _) = (0..200)
                    .find_map(|_| {
                        let accepted = server.accept().ok();
                        if accepted.is_none() {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                        accepted
                    })
                    .ok_or_else(|| std::io::Error::other("no query"))?;
                client.set_read_timeout(Some(Duration::from_secs(1)))?;
                let mut query = String::new();
                client.read_to_string(&mut query)?;
                if case == "wrong-peer" {
                    assert!(query.is_empty());
                    return Ok(());
                }
                assert_eq!(query, "doclist\n");
                client.write_all(bytes.as_bytes())
            });
            let yes = check.confirmed(alo_acting::Opened::InTheirWindow, target, editor);
            responder
                .join()
                .map_err(|_| std::io::Error::other("responder"))??;
            assert_eq!(yes, case == "match", "{case}");
        }
        Ok(())
    }

    #[test]
    fn relative_or_control_paths_are_not_queried() -> std::io::Result<()> {
        for path in ["notes", "/work/notes\n"] {
            let (client, mut app) = UnixStream::pair()?;
            app.shutdown(std::net::Shutdown::Write)?;
            assert!(!exact(client, Path::new(path)));
            assert_eq!(app.read(&mut [0; 1])?, 0);
        }
        Ok(())
    }

    #[test]
    fn replacement_and_symlink_are_not_the_pinned_document() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("notes");
        fs::write(&path, "original")?;
        let pinned = pin(&path).ok_or_else(|| std::io::Error::other("pin"))?;
        let original = pinned.metadata()?;
        assert!(same(&original, &fs::metadata(&path)?));
        fs::rename(&path, dir.path().join("previous"))?;
        fs::write(&path, "original")?;
        assert!(!same(&original, &fs::metadata(&path)?));
        std::os::unix::fs::symlink(&path, dir.path().join("link"))?;
        assert!(
            pin(&dir.path().join("link"))
                .is_some_and(|link| link.metadata().is_ok_and(|m| !m.is_file()))
        );
        Ok(())
    }

    #[test]
    fn editor_can_wait_for_request_eof_before_closing() -> std::io::Result<()> {
        let (client, mut app) = UnixStream::pair()?;
        app.set_read_timeout(Some(Duration::from_secs(2)))?;
        let editor = std::thread::spawn(move || -> std::io::Result<()> {
            let mut query = String::new();
            app.read_to_string(&mut query)?;
            assert_eq!(query, "doclist\n");
            app.write_all(b"/work/notes.txt\n\x03")
        });
        let verified = exact(client, Path::new("/work/notes.txt"));
        editor
            .join()
            .map_err(|_| std::io::Error::other("editor"))??;
        assert!(verified);
        Ok(())
    }

    #[test]
    fn only_a_single_exact_document_counts() -> std::io::Result<()> {
        for (reply, expected) in [
            ("/work/notes.txt\n\x03", true),
            ("/other/notes.txt\n\x03", false),
            ("/work/notes.txt\n", false),
            ("/work/notes.txt\n/other\n\x03", false),
            ("/work/notes.txt\n\x03extra", false),
            ("", false),
        ] {
            let (client, mut app) = UnixStream::pair()?;
            assert!(!peer_is_geany(&client, Path::new("/usr/bin/geany")));
            app.write_all(reply.as_bytes())?;
            app.shutdown(std::net::Shutdown::Write)?;
            assert_eq!(exact(client, Path::new("/work/notes.txt")), expected);
            let mut query = String::new();
            app.read_to_string(&mut query)?;
            assert_eq!(query, "doclist\n");
        }
        Ok(())
    }
}
