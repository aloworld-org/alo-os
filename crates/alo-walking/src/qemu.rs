//! **A real machine**: qemu started from `crate::booting`, spoken to over QMP,
//! photographed with `screendump`, and read from its serial file.
//!
//! The only file in this crate that touches a process or a socket, and so the
//! only one no test here drives: it is exercised by the walk workflow, on a
//! runner, against a booted alo disk.

use std::io::BufReader;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::json;

use crate::booting::Booting;
use crate::frame::Frame;
use crate::machine::{Machine, MachineError};
use crate::qmp::Qmp;
use crate::strokes::{self, Stroke};

/// How long qemu has to open its QMP port.
const QMP_OPENS_WITHIN: Duration = Duration::from_secs(30);

/// A booted qemu.
pub struct Qemu {
    /// The process.
    child: Child,
    /// The QMP session.
    qmp: Qmp<BufReader<TcpStream>, TcpStream>,
    /// The serial file qemu writes.
    serial: PathBuf,
    /// Where kept pictures go.
    pictures: PathBuf,
    /// Where the pictures compared are written and read back.
    scratch: PathBuf,
    /// When it started.
    started: Instant,
    /// How many pictures have been kept, for their order in a listing.
    kept: usize,
    /// The screen's size, from the last picture, for placing the pointer.
    screen: Option<(usize, usize)>,
}

impl Qemu {
    /// Start qemu and open QMP.
    ///
    /// # Errors
    ///
    /// When qemu does not start, or its QMP port does not open in time.
    pub fn boot(booting: &Booting, pictures: &Path, scratch: &Path) -> Result<Self, MachineError> {
        let child = Command::new("qemu-system-x86_64")
            .args(booting.arguments())
            .env_remove(crate::THE_PROVIDER_KEY)
            .stdin(Stdio::null())
            .spawn()
            .map_err(|why| MachineError(format!("qemu did not start: {why}")))?;
        let started = Instant::now();
        let stream = loop {
            match TcpStream::connect(("127.0.0.1", booting.qmp_port)) {
                Ok(stream) => break stream,
                Err(why) if started.elapsed() > QMP_OPENS_WITHIN => {
                    return Err(MachineError(format!(
                        "qemu's QMP port did not open within {}s: {why}",
                        QMP_OPENS_WITHIN.as_secs()
                    )));
                }
                Err(_) => std::thread::sleep(Duration::from_millis(250)),
            }
        };
        let reader = stream
            .try_clone()
            .map_err(|why| MachineError(format!("the QMP connection: {why}")))?;
        let qmp = Qmp::open(BufReader::new(reader), stream)
            .map_err(|why| MachineError(why.to_string()))?;
        Ok(Self {
            child,
            qmp,
            serial: booting.serial.clone(),
            pictures: pictures.to_path_buf(),
            scratch: scratch.to_path_buf(),
            started,
            kept: 0,
            screen: None,
        })
    }

    /// Ask qemu to stop, and wait for it.
    pub fn stop(mut self) {
        let _ = self.qmp.execute(&json!({ "execute": "quit" }));
        let _ = self.child.wait();
    }

    /// Ask qemu for a picture in a file.
    fn screendump(&mut self, file: &Path, format: Option<&str>) -> Result<(), MachineError> {
        let mut arguments = json!({ "filename": file.display().to_string() });
        if let (Some(format), Some(object)) = (format, arguments.as_object_mut()) {
            object.insert("format".to_owned(), json!(format));
        }
        self.qmp
            .execute(&json!({ "execute": "screendump", "arguments": arguments }))
            .map(|_| ())
            .map_err(|why| MachineError(why.to_string()))
    }
}

/// A machine nobody stopped is stopped anyway: a walk that ends early never
/// leaves qemu running on the runner.
impl Drop for Qemu {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

impl Machine for Qemu {
    fn stroke(&mut self, stroke: &Stroke) -> Result<(), MachineError> {
        self.qmp
            .execute(&strokes::command(stroke))
            .map(|_| ())
            .map_err(|why| MachineError(why.to_string()))
    }

    fn point_at(&mut self, at: (usize, usize)) -> Result<(), MachineError> {
        let size = match self.screen {
            Some(size) => size,
            None => self.frame()?.size(),
        };
        self.qmp
            .execute(&crate::pointer_moves::command(at, size))
            .map(|_| ())
            .map_err(|why| MachineError(why.to_string()))
    }

    fn button(&mut self, down: bool) -> Result<(), MachineError> {
        self.qmp
            .execute(&crate::pointer_moves::button(down))
            .map(|_| ())
            .map_err(|why| MachineError(why.to_string()))
    }

    fn frame(&mut self) -> Result<Frame, MachineError> {
        let file = self.scratch.join("the-screen-now.ppm");
        self.screendump(&file, None)?;
        let bytes = std::fs::read(&file)
            .map_err(|why| MachineError(format!("the picture qemu wrote: {why}")))?;
        let frame = Frame::from_ppm(&bytes).map_err(|why| MachineError(why.to_string()))?;
        self.screen = Some(frame.size());
        Ok(frame)
    }

    fn keep_picture(&mut self, name: &str) -> Result<String, MachineError> {
        if name == "choose-geany" {
            let bytes = self.log()?;
            let pos = String::from_utf8_lossy(&bytes)
                .lines()
                .rev()
                .find_map(|line| {
                    line.split_once("alo-walk-geany-index=")?
                        .1
                        .split_once('.')?
                        .0
                        .parse::<usize>()
                        .ok()
                })
                .filter(|n| *n < 100)
                .ok_or_else(|| MachineError("No Geany row".into()))?;
            for _ in 0..pos {
                for stroke in strokes::of(&crate::Chord::key("down"), crate::Pace::UNDER_KVM) {
                    self.stroke(&stroke)?;
                    self.wait(stroke.then);
                }
            }
        }
        if name == "install-ready" {
            let folder = self.pictures.join("frames");
            std::thread::spawn(move || {
                let Ok(stream) = TcpStream::connect(("127.0.0.1", 4446)) else {
                    return;
                };
                let Ok(reader) = stream.try_clone() else {
                    return;
                };
                let Ok(mut camera) = Qmp::open(BufReader::new(reader), stream) else {
                    return;
                };
                if std::fs::create_dir_all(&folder).is_err() {
                    return;
                }
                let start = Instant::now();
                let mut last = Vec::new();
                let temp = folder.join("current.png");
                while start.elapsed() < Duration::from_secs(1400) {
                    let ms = start.elapsed().as_millis();
                    if camera.execute(&json!({"execute":"screendump","arguments":{"filename":temp,"format":"png"}})).is_err(){break;}
                    if let Ok(frame) = std::fs::read(&temp)
                        && frame != last
                    {
                        let _ = std::fs::rename(&temp, folder.join(format!("{ms:08}.png")));
                        last = frame;
                    }
                    std::thread::sleep(Duration::from_millis(220));
                }
            });
        }
        self.kept += 1;
        let png = format!("{:02}-{name}.png", self.kept);
        let file = self.pictures.join(&png);
        if self.screendump(&file, Some("png")).is_ok() {
            if name == "human-decision" {
                // A missing response is never permission. Only a separate runner
                // step may forward an explicit response for this card.
                let pending = self.scratch.join("pending.png");
                std::fs::copy(&file, &pending).map_err(|why| MachineError(why.to_string()))?;
                std::fs::rename(&pending, self.scratch.join("review.png"))
                    .map_err(|why| MachineError(why.to_string()))?;
                let start = Instant::now();
                while !self.scratch.join("allow-once").is_file() {
                    if start.elapsed() >= Duration::from_secs(235)
                        || self.scratch.join("deny").exists()
                    {
                        return Err(MachineError(
                            "No user approval. Leaving the request unanswered.".into(),
                        ));
                    }
                    self.wait(Duration::from_millis(250));
                }
                std::fs::remove_file(self.scratch.join("allow-once"))
                    .map_err(|why| MachineError(why.to_string()))?;
            }
            return Ok(png);
        }
        if name == "human-decision" {
            return Err(MachineError("No review image".into()));
        }
        // A qemu built without PNG writes the PPM it always can.
        let ppm = format!("{:02}-{name}.ppm", self.kept);
        let file = self.pictures.join(&ppm);
        self.screendump(&file, None)?;
        Ok(ppm)
    }

    fn log(&mut self) -> Result<Vec<u8>, MachineError> {
        std::fs::read(&self.serial).map_err(|why| MachineError(format!("the serial log: {why}")))
    }

    fn wait(&mut self, for_how_long: Duration) {
        std::thread::sleep(for_how_long);
    }

    fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }
}
