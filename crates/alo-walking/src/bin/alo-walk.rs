//! `alo-walk`: boot a written alo disk in qemu, walk it, and keep what it saw.
//!
//! ```text
//! alo-walk --disk alo.raw --firmware OVMF_CODE_4M.fd --variables vars.fd \
//!          --out the-walk --scratch walk-scratch [--no-kvm] [--first-task | --local-applications] [--memory-mib N] [--vcpus N]
//! ```
//!
//! Into `--out`, which is what a workflow uploads: one picture per look,
//! `report.txt`, and `serial.log` — the machine's serial log **with every
//! secret the walk typed taken out**. The raw log stays in `--scratch`, which
//! is never uploaded. The report is also printed, and appended as a table to
//! `$GITHUB_STEP_SUMMARY` where that is set.
//!
//! Exits 0 when the walk passed, 1 when it did not, and 2 when it could not
//! walk at all.

use std::path::PathBuf;
use std::process::ExitCode;

use alo_walking::qemu::Qemu;
use alo_walking::redacting;
use alo_walking::{Booting, Pace, the_first_walk, walk};

/// A focused Walk cannot fall through to the normal desktop provider steps.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Journey {
    /// Regular desktop coverage.
    Desktop,
    /// Hosted first task.
    FirstTask,
    /// All application checks with the measured guest model.
    LocalApplications,
}

/// What the command line named.
struct Asked {
    /// The machine to boot.
    booting: Booting,
    /// Where what is kept goes.
    out: PathBuf,
    /// Where what is not kept goes.
    scratch: PathBuf,
    /// Which checks to require.
    journey: Journey,
}

/// Boot, walk, keep, and say.
fn main() -> ExitCode {
    let asked = match asked(std::env::args().skip(1).collect()) {
        Ok(asked) => asked,
        Err(why) => {
            eprintln!("alo-walk: {why}");
            return ExitCode::from(2);
        }
    };
    let available = std::thread::available_parallelism().map(|n| n.get());
    if let Err(why) = check_capacity(asked.booting.processors, available) {
        eprintln!("alo-walk: {why}");
        return ExitCode::from(2);
    }
    for directory in [&asked.out, &asked.scratch] {
        if let Err(why) = std::fs::create_dir_all(directory) {
            eprintln!("alo-walk: {} could not be made: {why}", directory.display());
            return ExitCode::from(2);
        }
    }
    let secret = |name: &str| std::env::var(name).ok().filter(|it| !it.is_empty());
    let every_app = alo_walking::in_every_shipped_application::EVERY_APPLICATION;
    if asked.journey == Journey::LocalApplications {
        for name in [alo_walking::THE_PROVIDER_KEY, every_app] {
            if std::env::var_os(name).is_some_and(|value| !value.is_empty()) {
                eprintln!("alo-walk: --local-applications refuses {name}");
                return ExitCode::from(2);
            }
        }
    }
    let requires_provider = match (
        asked.journey == Journey::FirstTask,
        secret(every_app).is_some(),
    ) {
        (true, true) => {
            eprintln!("alo-walk: {every_app} requires the desktop walk");
            return ExitCode::from(2);
        }
        (true, false) => Some("--first-task"),
        (false, true) => Some(every_app),
        (false, false) => None,
    };
    if let Some(request) = requires_provider
        && secret(alo_walking::THE_PROVIDER_KEY).is_none_or(|key| key.trim().is_empty())
    {
        eprintln!("alo-walk: {request} requires ALO_WALK_PROVIDER_KEY");
        return ExitCode::from(2);
    }
    let the_walk = match asked.journey {
        Journey::Desktop => the_first_walk(),
        Journey::FirstTask => alo_walking::first_task::journey(),
        Journey::LocalApplications => alo_walking::in_every_shipped_application::local_journey(),
    };
    let mut machine = match Qemu::boot(&asked.booting, &asked.out, &asked.scratch) {
        Ok(machine) => machine,
        Err(why) => {
            eprintln!("alo-walk: {why}");
            return ExitCode::from(2);
        }
    };
    let report = walk(&mut machine, &the_walk, &secret, Pace::UNDER_KVM);
    machine.stop();

    let secrets: Vec<String> = the_walk.secrets().into_iter().filter_map(&secret).collect();
    let mut kept_everything = true;
    match std::fs::read(&asked.booting.serial) {
        Ok(raw) => {
            let cleaned = redacting::without(&raw, &secrets);
            if let Err(why) = std::fs::write(asked.out.join("serial.log"), cleaned) {
                eprintln!("alo-walk: the serial log was not kept: {why}");
                kept_everything = false;
            }
        }
        Err(why) => {
            eprintln!("alo-walk: the serial log could not be read: {why}");
            kept_everything = false;
        }
    }
    let text = report.as_text();
    print!("{text}");
    if let Err(why) = std::fs::write(asked.out.join("report.txt"), &text) {
        eprintln!("alo-walk: the report was not kept: {why}");
        kept_everything = false;
    }
    if let Some(summary) = std::env::var_os("GITHUB_STEP_SUMMARY") {
        let appended = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(summary)
            .and_then(|mut file| {
                std::io::Write::write_all(&mut file, report.as_markdown().as_bytes())
            });
        if let Err(why) = appended {
            eprintln!("alo-walk: the run's summary was not written: {why}");
        }
    }
    if report.passed() && kept_everything {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// A larger VM needs real host capacity. Keep the original four-CPU
/// configuration usable on small machines, including emulated runs.
fn check_capacity(requested: u32, available: std::io::Result<usize>) -> Result<(), String> {
    if requested <= 4 {
        return Ok(());
    }
    let capacity =
        available.map_err(|why| format!("cannot check host capacity for --vcpus: {why}"))?;
    if requested as usize > capacity {
        return Err(format!(
            "--vcpus requested {requested} but only {capacity} available"
        ));
    }
    Ok(())
}

/// Read the command line.
fn asked(arguments: Vec<String>) -> Result<Asked, String> {
    let mut disk = None;
    let mut firmware = None;
    let mut variables = None;
    let mut out = None;
    let mut scratch = None;
    let mut journey = Journey::Desktop;
    let mut kvm = true;
    let mut memory = None;
    let mut processors = None;
    let mut given = arguments.into_iter();
    while let Some(argument) = given.next() {
        let mut value = || {
            given
                .next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("{argument} needs a value"))
        };
        match argument.as_str() {
            "--disk" => disk = Some(value()?),
            "--firmware" => firmware = Some(value()?),
            "--variables" => variables = Some(value()?),
            "--out" => out = Some(value()?),
            "--scratch" => scratch = Some(value()?),
            "--first-task" | "--local-applications" => {
                if journey != Journey::Desktop {
                    return Err("choose only one journey".to_owned());
                }
                journey = if argument == "--first-task" {
                    Journey::FirstTask
                } else {
                    Journey::LocalApplications
                };
            }
            "--no-kvm" => kvm = false,
            "--vcpus" => {
                if processors.is_some() {
                    return Err("--vcpus may only be specified once".to_owned());
                }
                let count = given
                    .next()
                    .and_then(|s| s.parse::<std::num::NonZeroU32>().ok())
                    .ok_or_else(|| "--vcpus needs a positive integer".to_owned())?;
                processors = Some(count.get());
            }
            "--memory-mib" => {
                if memory.is_some() {
                    return Err("--memory-mib may only be specified once".to_owned());
                }
                let mib = given
                    .next()
                    .and_then(|s| s.parse::<std::num::NonZeroU32>().ok())
                    .ok_or_else(|| "--memory-mib needs a positive integer in MiB".to_owned())?;
                memory = Some(mib.get());
            }
            other => return Err(format!("{other} is not something alo-walk takes")),
        }
    }
    let needed = |it: Option<PathBuf>, name: &str| it.ok_or_else(|| format!("{name} is needed"));
    let scratch = needed(scratch, "--scratch")?;
    let absolute = |it: PathBuf| std::path::absolute(&it).unwrap_or(it);
    let scratch = absolute(scratch);
    let memory = if journey == Journey::LocalApplications {
        let mib = memory.unwrap_or(12288);
        if mib < 10240 {
            return Err("--local-applications needs at least 10240 MiB".to_owned());
        }
        mib
    } else {
        memory.unwrap_or(6144)
    };
    Ok(Asked {
        journey,
        booting: Booting {
            disk: absolute(needed(disk, "--disk")?),
            firmware: absolute(needed(firmware, "--firmware")?),
            variables: absolute(needed(variables, "--variables")?),
            serial: scratch.join("serial.raw.log"),
            qmp_port: 4444,
            kvm,
            memory,
            processors: processors.unwrap_or(4),
        },
        out: absolute(needed(out, "--out")?),
        scratch,
    })
}

#[cfg(test)]
mod tests {
    use super::{Asked, asked};

    fn request(extra: &[&str]) -> Result<Asked, String> {
        let required = [
            "--disk",
            "alo.raw",
            "--firmware",
            "code.fd",
            "--variables",
            "vars.fd",
            "--out",
            "out",
            "--scratch",
            "scratch",
        ];
        asked(
            required
                .iter()
                .chain(extra)
                .map(|s| (*s).to_owned())
                .collect(),
        )
    }

    #[test]
    fn larger_local_guest_changes_only_the_cpu_count() -> Result<(), String> {
        for mode in [&[][..], &["--first-task"], &["--local-applications"]] {
            assert_eq!(request(mode)?.booting.processors, 4);
        }
        let mut expected = request(&["--local-applications"])?.booting;
        expected.processors = 16;
        let larger = request(&["--vcpus", "16", "--local-applications"])?.booting;
        assert_eq!(larger, expected);
        assert!(
            larger
                .arguments()
                .windows(2)
                .any(|pair| pair == ["-smp", "16"])
        );
        super::check_capacity(4, Ok(2))?;
        super::check_capacity(2, Ok(1))?;
        assert!(super::check_capacity(5, Ok(4)).is_err());
        super::check_capacity(16, Ok(16))?;
        super::check_capacity(16, Ok(17))?;
        assert!(super::check_capacity(16, Ok(15)).is_err());
        assert!(super::check_capacity(16, Err(std::io::Error::other("unknown"))).is_err());
        Ok(())
    }

    #[test]
    fn invalid_cpu_counts_never_reach_qemu() {
        for extra in [
            &["--vcpus"][..],
            &["--vcpus", "0"],
            &["--vcpus", "-1"],
            &["--vcpus", "16x"],
            &["--vcpus", "4294967296"],
            &["--vcpus", "4", "--vcpus", "8"],
        ] {
            assert!(
                matches!(request(extra), Err(why) if why.contains("--vcpus")),
                "{extra:?}"
            );
        }
    }

    #[test]
    fn guest_memory_reaches_qemu_without_changing_the_other_devices() -> Result<(), String> {
        let mut default = request(&[])?.booting;
        assert_eq!(default.memory, 6144);
        let larger = request(&["--memory-mib", "12288"])?.booting;
        default.memory = 12288;
        assert_eq!(larger, default);
        assert!(
            larger
                .arguments()
                .windows(2)
                .any(|pair| pair == ["-m", "12288"])
        );
        Ok(())
    }

    #[test]
    fn local_guest_has_room_for_the_model() -> Result<(), String> {
        assert_eq!(request(&["--local-applications"])?.booting.memory, 12288);
        assert_eq!(
            request(&["--local-applications", "--memory-mib", "10240"])?
                .booting
                .memory,
            10240
        );
        Ok(())
    }

    #[test]
    fn invalid_guest_memory_is_rejected_before_boot() {
        for extra in [
            &["--memory-mib"][..],
            &["--memory-mib", "0"],
            &["--memory-mib", "-1"],
            &["--memory-mib", "12G"],
            &["--memory-mib", "4294967296"],
            &["--memory-mib", "6144", "--memory-mib", "12288"],
        ] {
            assert!(
                matches!(request(extra), Err(why) if why.contains("--memory-mib")),
                "{extra:?}"
            );
        }
    }
}
