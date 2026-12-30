//! A real private D-Bus and process credentials, with synthetic Flatpak metadata.
#![cfg(target_os = "linux")]
use alo_adapters::AccessibleSession;
use alo_portals::Sandboxes;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

/// Stop the private bus even if a peer assertion fails.
struct Bus(Child);
impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn instance_proof_tracks_the_connected_peer() -> Result<(), Box<dyn std::error::Error>> {
    let mut bus = Bus(Command::new("dbus-daemon")
        .args(["--session", "--nofork", "--print-address"])
        .stdout(Stdio::piped())
        .spawn()?);
    let mut address = String::new();
    BufReader::new(bus.0.stdout.take().ok_or("missing address pipe")?).read_line(&mut address)?;
    let processes = std::env::temp_dir().join(format!("alo-instance-{}", std::process::id()));
    std::fs::create_dir(&processes)?;
    let root = processes.join(std::process::id().to_string()).join("root");
    std::fs::create_dir_all(&root)?;
    let connect = || {
        AccessibleSession::at(address.trim(), Sandboxes::under(&processes))
            .map_err(|_| "connection failed")
    };
    let observer = connect()?;
    let peer = connect()?;
    let holder = peer.asks_as().ok_or("no bus name")?;
    let app = "org.gnome.TextEditor";
    let tree: &dyn alo_adapters::AccessibilityTree = &observer;
    let check = |id: &str| tree.is_flatpak_instance(&holder, app, id);
    assert!(!check("123"));
    let file = root.join(".flatpak-info");
    let info = format!("[Application]\nname={app}\n[Instance]\ninstance-id=123\n");
    std::fs::write(&file, &info)?;
    assert!(check("123"));
    assert!(!check("124"));
    assert!(!observer.is_flatpak_instance(&holder, "org.gnome.Other", "123"));
    let named = zbus::blocking::connection::Builder::address(address.trim())?.build()?;
    named.request_name("org.example.Editor")?;
    assert!(!observer.is_flatpak_instance("org.example.Editor", app, "123"));
    assert!(observer.is_flatpak_instance(
        named.unique_name().ok_or("no unique name")?.as_str(),
        app,
        "123"
    ));
    let path = std::path::Path::new("/note.txt");
    let note = root.join("note.txt");
    std::fs::write(&note, "same")?;
    let pinned = std::fs::File::open(&note)?;
    let sees = |owner: &str, id: &str| tree.editor_sees_file(owner, id, path, &pinned);
    assert!(sees(&holder, "123"));
    assert!(!sees("org.example.Editor", "123"));
    assert!(!sees(&holder, "124"));
    std::fs::write(&file, info.replace(app, "org.example.Other"))?;
    assert!(!sees(&holder, "123"));
    std::fs::write(&file, &info)?;
    std::fs::rename(&note, root.join("original"))?;
    std::fs::write(&note, "same")?;
    assert!(!sees(&holder, "123"));
    std::fs::rename(root.join("original"), &note)?;
    assert!(sees(&holder, "123"));
    std::fs::write(&file, format!("{info}{}", "#".repeat(65536)))?;
    assert!(!check("123"));
    std::fs::write(&file, info.replace("123", "124"))?;
    assert!(!check("123"));
    assert!(check("124"));
    drop(peer);
    for _ in 0..100 {
        if !check("124") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!check("124"));
    assert!(!sees(&holder, "124"));
    std::fs::remove_dir_all(processes)?;
    Ok(())
}
