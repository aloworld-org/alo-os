//! Check the first task's key requirement before starting a machine.

use std::process::Command;

/// Only a nonblank key should take the walk as far as trying to boot.
#[test]
fn the_first_task_needs_a_key_before_booting() -> std::io::Result<()> {
    for key in [None, Some(""), Some("  "), Some("test-provider-key")] {
        let mut walk = Command::new(env!("CARGO_BIN_EXE_alo-walk"));
        walk.args([
            "--first-task",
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
        .env_remove("ALO_WALK_PROVIDER_KEY");
        if let Some(value) = key {
            walk.env("ALO_WALK_PROVIDER_KEY", value);
        }
        let output = walk.output()?;
        assert_eq!(output.status.code(), Some(2));
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(!log.contains("test-provider-key"));
        if key == Some("test-provider-key") {
            assert!(log.contains("qemu did not start"), "{log}");
        } else {
            assert!(
                log.contains("--first-task requires ALO_WALK_PROVIDER_KEY"),
                "{log}"
            );
        }
    }
    Ok(())
}
