//! Keep the grant, intent, network indicator and inventory in the daemon.
//! Only the already-authorized Flatpak operation needs the active session.
//! Never fall back to another installer after dispatch.
use alo_applications::Application;
use alo_software::{Configured, Failed, SourceName, TheRentedTool, Tool};
use std::io::{Read as _, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The usual system inventory and the signed-in desktop's door.
pub(crate) struct DesktopInstaller {
    /// Queries stay independent of the session's acknowledgement.
    local: TheRentedTool,
    /// The compositor's existing private socket.
    socket: PathBuf,
}

impl DesktopInstaller {
    /// Use the same endpoint as the other application verbs.
    pub(crate) fn at(socket: &Path) -> Self {
        Self {
            local: TheRentedTool::on_this_machine(),
            socket: socket.into(),
        }
    }
}

/// A missing or ambiguous acknowledgement is never a reason to run again.
fn unavailable() -> Failed {
    Failed::DidNotAnswer {
        said: "No confirmed installation from the signed-in desktop".into(),
    }
}

/// Require the exact final acknowledgement including EOF.
fn dispatch(mut stream: UnixStream, id: &str) -> std::io::Result<()> {
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    stream.set_read_timeout(Some(Duration::from_secs(300)))?;
    writeln!(stream, "install-flathub-v1 {id}")?;
    let mut reply = Vec::new();
    stream.take(4).read_to_end(&mut reply)?;
    if reply == b"ok\n" {
        Ok(())
    } else {
        Err(std::io::ErrorKind::InvalidData.into())
    }
}

/// Do not disclose the application to a different process listening at the path.
fn check_desktop(uid: u32, exe: &Path) -> Result<(), Failed> {
    if uid != rustix::process::geteuid().as_raw() || exe != Path::new("/usr/bin/alo-desktop") {
        return Err(unavailable());
    }
    Ok(())
}

/// Other sources and managed network routes retain their existing installers.
fn use_desktop(source: &str, direct: bool) -> bool {
    source == "flathub" && direct
}

impl Tool for DesktopInstaller {
    fn sources(&self) -> Result<Vec<Configured>, Failed> {
        self.local.sources()
    }
    fn installed(&self) -> Result<Vec<String>, Failed> {
        self.local.installed()
    }
    fn open(&self) -> Result<Vec<String>, Failed> {
        self.local.open()
    }
    fn updates(&self, s: &SourceName) -> Result<Vec<String>, Failed> {
        self.local.updates(s)
    }
    fn update(&self, a: &Application) -> Result<(), Failed> {
        self.local.update(a)
    }
    fn remove(&self, a: &Application) -> Result<(), Failed> {
        self.local.remove(a)
    }
    fn install_a_file(&self, a: &Application, path: &Path) -> Result<(), Failed> {
        self.local.install_a_file(a, path)
    }
    fn install(&self, source: &SourceName, app: &Application) -> Result<(), Failed> {
        if !use_desktop(source.as_str(), self.local.through().is_straight()) {
            return self.local.install(source, app);
        }
        let stream = UnixStream::connect(&self.socket).map_err(|_| unavailable())?;
        let peer = rustix::net::sockopt::socket_peercred(&stream).map_err(|_| unavailable())?;
        let executable = std::fs::read_link(format!("/proc/{}/exe", peer.pid.as_raw_nonzero()))
            .map_err(|_| unavailable())?;
        check_desktop(peer.uid.as_raw(), &executable)?;
        dispatch(stream, app.identifier()).map_err(|_| unavailable())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_failures_are_neither_empty_inventories_nor_successful_changes()
    -> Result<(), &'static str> {
        let tool = DesktopInstaller {
            local: TheRentedTool::at("/usr/bin/false"),
            socket: PathBuf::new(),
        };
        let catalogue = alo_software::Catalogue::decided().map_err(|_| "catalogue")?;
        let kate = catalogue
            .every()
            .iter()
            .find(|app| app.application().identifier() == "org.kde.kate")
            .ok_or("missing Kate")?;
        let app = kate.application();
        assert!(tool.sources().is_err());
        assert!(tool.installed().is_err());
        assert!(tool.open().is_err());
        assert!(tool.updates(kate.source()).is_err());
        assert!(tool.update(app).is_err());
        assert!(tool.remove(app).is_err());
        assert!(
            tool.install_a_file(app, Path::new("example.flatpak"))
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn missing_desktop_does_not_fall_back_to_the_local_installer() -> Result<(), &'static str> {
        let local = DesktopInstaller {
            local: TheRentedTool::at("/usr/bin/true"),
            socket: PathBuf::new(),
        };
        let catalogue = alo_software::Catalogue::decided().map_err(|_| "catalogue")?;
        let kate = catalogue
            .every()
            .iter()
            .find(|app| app.application().identifier() == "org.kde.kate")
            .ok_or("missing Kate")?;
        assert!(local.install(kate.source(), kate.application()).is_err());
        assert!(
            local
                .install(
                    &SourceName::checked("other").ok_or("invalid source")?,
                    kate.application()
                )
                .is_ok()
        );
        Ok(())
    }
    #[test]
    fn direct_flathub_requires_the_actual_desktop() {
        let uid = rustix::process::geteuid().as_raw();
        let exe = Path::new("/usr/bin/alo-desktop");
        assert!(check_desktop(uid, exe).is_ok());
        assert!(check_desktop(uid.wrapping_add(1), exe).is_err());
        assert!(check_desktop(uid, Path::new("/tmp/alo-desktop")).is_err());
        assert!(use_desktop("flathub", true));
        assert!(!use_desktop("flathub", false));
        assert!(!use_desktop("other", true));
    }
    #[test]
    fn only_a_single_complete_acknowledgement_counts() -> std::io::Result<()> {
        use std::io::{BufRead as _, BufReader};
        for reply in ["ok\n", "ok", "ok\nok\n", "", "failed\n"] {
            let (client, server) = UnixStream::pair()?;
            let worker = std::thread::spawn(move || dispatch(client, "org.example.Editor"));
            let mut reader = BufReader::new(server);
            let mut line = String::new();
            reader.read_line(&mut line)?;
            assert_eq!(line, "install-flathub-v1 org.example.Editor\n");
            reader.get_mut().write_all(reply.as_bytes())?;
            drop(reader);
            assert!(matches!(worker.join(),Ok(result) if result.is_ok()==(reply=="ok\n")));
        }
        Ok(())
    }
}
