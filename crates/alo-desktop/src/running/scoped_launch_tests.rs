//! Exercise the desktop socket, process credentials and frame polling together.
//! Only the launcher executable and session manager are simulated.

use super::{TheDesktop, ThisPersonsDesktop};
use alo_acting::{Acting, Answer, InFront, ToOpenALink, WhereAlosTreeIs};
use alo_shell::the_application_door::{CarriesOutAnApplicationVerb, TheApplicationDoor};
use alo_shell::the_application_doors_place::ThePlace;
use std::io::{Read as _, Write as _};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::time::{Duration, Instant};

struct NoOtherAct;

impl CarriesOutAnApplicationVerb for NoOtherAct {
    fn carrying_out(&mut self, _: &Acting) -> Answer {
        unreachable!()
    }
    fn the_window_before_this_terminal(&mut self) -> InFront {
        unreachable!()
    }
    fn where_alos_tree_is(&self) -> WhereAlosTreeIs {
        unreachable!()
    }
    fn opening_a_link(&mut self, _: &ToOpenALink) -> Answer {
        unreachable!()
    }
}

#[test]
fn scoped_opening_requires_a_receipt_and_polls_it_once() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let bus = alo_keyring_fixture::AKeyringOfOurOwn::a_bus_with_no_keyring_on_it("scoped-editor");
    let connection =
        zbus::block_on(zbus::connection::Builder::address(bus.address().as_str())?.build())?;
    let mut desktop = ThisPersonsDesktop::made()?;
    desktop.entries = vec![root.path().to_owned()];
    desktop.opening_in_their_window = Some(
        crate::starting_what_a_person_pressed::HowThisMachineStartsThings::on(
            connection,
            std::path::Path::new("/test/wayland"),
        ),
    );
    desktop.editor_host.session = || Ok(vec![]);
    desktop.editor_host.command = |program| {
        assert_eq!(program, "/usr/bin/flatpak");
        let mut command = Command::new("/usr/bin/python3");
        command.args([
            "-c",
            r"
import os,sys,time
assert os.environ['WAYLAND_DISPLAY']=='/test/wayland'
assert sys.argv[1]=='run' and sys.argv[2].startswith('--instance-id-fd=')
assert sys.argv[-5:-2]==['org.gnome.TextEditor','--standalone','@@u'] and sys.argv[-1]=='@@'
reply={'/home/alo/my note.txt':b'42','/home/alo/bad.txt':b'invalid'}[sys.argv[-2]]
os.write(int(sys.argv[2].split('=')[1]),reply)
time.sleep(1)
",
        ]);
        command
    };
    let person = rustix::process::geteuid().as_raw();
    let place = ThePlace::beneath(root.path(), person);
    std::fs::create_dir_all(place.directory())?;
    let mut door = TheApplicationDoor::served(place.clone(), person)?;
    for (installed, name, expected) in [
        (false, "my note.txt", "could-not-start\n"),
        (true, "bad.txt", ""),
        (true, "my note.txt", "opened-in-their-window\n"),
    ] {
        if installed {
            std::fs::write(
                root.path().join("org.gnome.TextEditor.desktop"),
                "[Desktop Entry]\nType=Application\nName=Text Editor\nExec=/usr/bin/flatpak run --branch=stable --arch=x86_64 --command=gnome-text-editor --file-forwarding org.gnome.TextEditor @@u %U @@\n",
            )?;
        }
        let mut client = UnixStream::connect(place.socket())?;
        writeln!(
            client,
            "open-scoped-note org.gnome.TextEditor /home/alo/{name}"
        )?;
        door.answered(&mut NoOtherAct);
        let opened = desktop.alo_opens_files(door.asked_to_open_files());
        let mut response = String::new();
        if installed {
            assert_eq!(opened, ["org.gnome.TextEditor"]);
            client.set_nonblocking(true)?;
            let start = Instant::now();
            loop {
                match client.read_to_string(&mut response) {
                    Ok(_) => break,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(start.elapsed() < Duration::from_secs(5));
                        desktop.alo_at_work(vec![], Instant::now());
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(e) => return Err(e.into()),
                }
            }
        } else {
            assert!(opened.is_empty());
            client.set_read_timeout(Some(Duration::from_secs(1)))?;
            client.read_to_string(&mut response)?;
        }
        assert_eq!(response, expected);
    }
    Ok(())
}
