//! The system Flatpak helper applies its normal active-session policy.
//! Only the machine's agent daemon can ask. No shell, URLs, extra flags,
//! arbitrary sources or arbitrary Flatpak refs are accepted.
use alo_software::{Catalogue, TheRentedTool, Tool};
use std::io::Write as _;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// Only one install may be in flight. Never queue another effect.
static BUSY: AtomicBool = AtomicBool::new(false);

/// A same-user socket alone is insufficient. Verify the service identity
/// supplied by the kernel, never a PID or executable supplied on the wire.
fn daemon(stream: &UnixStream) -> bool {
    let Ok(peer) = rustix::net::sockopt::socket_peercred(stream) else {
        return false;
    };
    let pid = peer.pid.as_raw_nonzero();
    peer.uid == rustix::process::geteuid()
        && std::fs::read_to_string(format!("/proc/{pid}/cgroup")).is_ok_and(|groups| {
            groups.lines().any(|line| {
                line.strip_prefix("0::").is_some_and(|path| {
                    Path::new(path).starts_with("/system.slice/alo-agentd.service")
                })
            })
        })
        && std::fs::read_link(format!("/proc/{pid}/exe"))
            .ok()
            .as_deref()
            == Some(Path::new("/usr/bin/alo-agentd"))
}

/// Only the exact catalogue ID from the built-in Flathub list.
fn listed<'a>(catalogue: &'a Catalogue, id: &str) -> Option<&'a alo_software::Listed> {
    catalogue.every().iter().find(|app| {
        app.application().identifier() == id
            && app.source().as_str() == "flathub"
            && app.signed_release().is_none()
    })
}

/// Start outside the frame loop. Absence of the final acknowledgement is
/// inconclusive. The daemon still checks the machine's own inventory.
pub(super) fn requested(mut stream: UnixStream, id: String) {
    eprintln!("install-trace: service authenticated {}", daemon(&stream));
    if !daemon(&stream) || BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    if std::thread::Builder::new()
        .name("desktop-install".into())
        .spawn(move || {
            let installed = Catalogue::decided().is_ok_and(|catalogue| {
                listed(&catalogue, &id).is_some_and(|app| {
                    TheRentedTool::on_this_machine()
                        .install(app.source(), app.application())
                        .is_ok()
                })
            });
            if installed {
                let _ = stream.write_all(b"ok\n");
            }
            BUSY.store(false, Ordering::Release);
        })
        .is_err()
    {
        BUSY.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_catalogue_identifiers_can_reach_flatpak() -> Result<(), alo_software::NotCatalogued> {
        let catalogue = Catalogue::decided()?;
        assert!(listed(&catalogue, "org.kde.kate").is_some());
        for id in [
            "",
            "--user",
            "org.example.unlisted",
            "org.kde.kate x",
            "org.kde.kate\n",
            "org.kde.kate//stable",
        ] {
            assert!(listed(&catalogue, id).is_none());
        }
        Ok(())
    }
    #[test]
    fn same_user_without_daemon_identity_is_refused() -> std::io::Result<()> {
        let (a, b) = UnixStream::pair()?;
        assert!(!daemon(&a));
        drop(b);
        Ok(())
    }
}
