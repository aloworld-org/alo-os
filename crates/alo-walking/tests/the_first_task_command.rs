//! Check journey and provider requirements without starting a machine.

use std::process::Command;

fn check_walk(
    first_task: bool,
    every_app: bool,
    key: Option<&str>,
    expected: &str,
) -> std::io::Result<()> {
    let mut walk = Command::new(env!("CARGO_BIN_EXE_alo-walk"));
    walk.args([
        "--disk",
        "disk",
        "--variables",
        "vars",
        "--firmware",
        "firmware",
        "--out",
        ".",
        "--scratch",
        ".",
    ])
    .env("PATH", "/dev/null")
    .env_remove("ALO_WALK_PROVIDER_KEY")
    .env_remove("ALO_WALK_EVERY_APPLICATION");
    if first_task {
        walk.arg("--first-task");
    }
    if every_app {
        walk.env("ALO_WALK_EVERY_APPLICATION", "yes");
    }
    if let Some(value) = key {
        walk.env("ALO_WALK_PROVIDER_KEY", value);
    }
    let output = walk.output()?;
    assert_eq!(output.status.code(), Some(2));
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(!log.contains("test-provider-key"));
    assert!(log.contains(expected), "{log}");
    Ok(())
}

#[test]
fn the_first_task_needs_a_key_before_booting() -> std::io::Result<()> {
    for key in [None, Some(""), Some("  ")] {
        check_walk(
            true,
            false,
            key,
            "--first-task requires ALO_WALK_PROVIDER_KEY",
        )?;
    }
    check_walk(true, false, Some("test-provider-key"), "qemu did not start")
}

#[test]
fn every_application_needs_the_desktop_and_a_key_before_booting() -> std::io::Result<()> {
    for key in [None, Some(""), Some("  ")] {
        check_walk(
            false,
            true,
            key,
            "ALO_WALK_EVERY_APPLICATION requires ALO_WALK_PROVIDER_KEY",
        )?;
    }
    check_walk(
        true,
        true,
        Some("test-provider-key"),
        "ALO_WALK_EVERY_APPLICATION requires the desktop walk",
    )?;
    check_walk(false, true, Some("test-provider-key"), "qemu did not start")?;
    check_walk(false, false, None, "qemu did not start")
}

#[test]
fn local_applications_never_use_a_provider_or_the_optional_section() -> std::io::Result<()> {
    for (extra, variable, expected) in [
        (vec![], None, "qemu did not start"),
        (
            vec![],
            Some("ALO_WALK_PROVIDER_KEY"),
            "refuses ALO_WALK_PROVIDER_KEY",
        ),
        (
            vec![],
            Some("ALO_WALK_EVERY_APPLICATION"),
            "refuses ALO_WALK_EVERY_APPLICATION",
        ),
        (vec!["--first-task"], None, "choose only one journey"),
        (
            vec!["--local-applications"],
            None,
            "choose only one journey",
        ),
        (vec!["--memory-mib", "6144"], None, "at least 10240 MiB"),
    ] {
        let mut walk = Command::new(env!("CARGO_BIN_EXE_alo-walk"));
        walk.args([
            "--disk",
            "disk",
            "--variables",
            "vars",
            "--firmware",
            "firmware",
            "--out",
            ".",
            "--scratch",
            ".",
            "--local-applications",
        ])
        .args(extra)
        .env("PATH", "/dev/null")
        .env_remove("ALO_WALK_PROVIDER_KEY")
        .env_remove("ALO_WALK_EVERY_APPLICATION");
        if let Some(name) = variable {
            walk.env(name, "test-provider-key");
        }
        let output = walk.output()?;
        let log = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2));
        assert!(!log.contains("test-provider-key"));
        assert!(log.contains(expected), "{log}");
    }
    Ok(())
}
