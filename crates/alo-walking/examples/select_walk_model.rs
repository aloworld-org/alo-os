//! Select the measured local profile in a disposable Walk login only.
//! Build with `cargo build --locked -p alo-walking --example select_walk_model`.
//! In a new synthetic login on the verified Walk image, run the resulting
//! `select_walk_model --fresh-walk` before asking the installed agent.
//! The image build verifies each blob. Here the runtime reports which
//! manifest it actually serves. A successful selection proves neither
//! inference nor execution and gives the agent no application grants.
//!
//! Evidence from alo-driving at 3c8f64a, 2026-12-26, in the envelope with
//! current instructions. Each of list, read, find, rename, move, archive,
//! open, focus, close and arrange drove in all four fixed-seed rounds.
//! Those were proposals only, with LLAMA_ARG_REPACK=0 and CPU inference.
//! The default refuses existing settings. The scripted English first boot
//! opts in to carrying over only the exact language file the desktop writes.

use alo_choosing::{Choosing, Chosen, Picked, Settings, Which};
use alo_models::{Driving, Installed, MeasuredOn, Weights};
use alo_models::{THE_WORDS_A_TURN_SHOWS, ollama::DEFAULT_ENDPOINT};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{env, fs, io, path::Path, time::Duration};

/// Manifest of the profile evaluated on 2026-12-26, including generation parameters.
const DIGEST: &str = "bd75424089debbbafb2ef0582587f6f33cddf6e3ef7d1f3a2ca806cf74c05a16";
/// A new set of instructions requires another measurement.
const WORDS: &str = "1dd7243b1984c2a710b0da702edbad2652e150caba7029641da271c8de0f641e";
/// Ollama counts all six blobs, including configuration.
const SIZE: u64 = 4_683_087_073;

/// Only these two fixed loopback resources are needed. No redirects or proxy.
fn read(agent: &ureq::Agent, resource: &str) -> io::Result<Value> {
    let mut response = agent
        .get(format!("{DEFAULT_ENDPOINT}/api/{resource}"))
        .call()
        .map_err(|_| io::Error::other("local model service unavailable"))?;
    if response.status() != 200 {
        return Err(io::Error::other("unexpected local model response"));
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(65536)
        .read_to_vec()
        .map_err(|_| io::Error::other("cannot read local model response"))?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// Require the single profile in the test image. Never infer a grade from a tag alone.
fn select(path: &Path, version: &Value, tags: &Value) -> io::Result<()> {
    let mismatch = || io::Error::other("expected only the measured Walk profile on Ollama 0.34.0");
    let [model] = tags
        .get("models")
        .and_then(Value::as_array)
        .ok_or_else(mismatch)?
        .as_slice()
    else {
        return Err(mismatch());
    };
    if version.get("version").and_then(Value::as_str) != Some("0.34.0")
        || THE_WORDS_A_TURN_SHOWS != WORDS
        || format!("{:x}", Sha256::digest(include_bytes!("grade-qwen7.json"))) != DIGEST
        || model.get("name").and_then(Value::as_str) != Some("grade-qwen7:latest")
        || model.get("digest").and_then(Value::as_str) != Some(DIGEST)
        || model.get("size").and_then(Value::as_u64) != Some(SIZE)
        || model
            .pointer("/details/quantization_level")
            .and_then(Value::as_str)
            != Some("Q4_K_M")
    {
        return Err(mismatch());
    }
    let folder = path.parent().ok_or_else(mismatch)?;
    fs::create_dir_all(folder)?;
    // Let the real settings writer record this profile as brought weights.
    // Never attach the measurement to a stock model or change setup consent.
    let pending = tempfile::tempdir_in(folder)?;
    let file = pending.path().join(alo_choosing::THE_SETTINGS);
    let mut choice = Choosing::at(&file).map_err(|_| mismatch())?;
    let profile = Weights::found(&Installed {
        id: "grade-qwen7".into(),
        bytes_on_disk: SIZE,
        quantisation: Some("Q4_K_M".into()),
    })
    .map_err(|_| mismatch())?
    .measured(
        Driving::Reliably,
        MeasuredOn {
            machine: "Linux CPU, 16 GiB workspace limit, seed 42, temperature 0".into(),
            date: "2026-12-26".into(),
            runtime: "Ollama 0.34.0".into(),
            drove: Some(40),
            of: Some(40),
            loaded_bytes: None,
            on_the_gpu_bytes: None,
            held_to: None,
            instructions: Some(WORDS.into()),
        },
    );
    let local = Chosen::of(Which::Brought, &profile.id).map_err(|_| mismatch())?;
    choice.bringing(profile).map_err(|_| mismatch())?;
    choice
        .answered_by(Some(Picked::OnThisMachine(local)))
        .map_err(|_| mismatch())?;
    let settings = Settings::at(&file).map_err(|_| mismatch())?;
    if !settings
        .weights()
        .is_some_and(|w| w.id == "grade-qwen7" && w.can_be_the_agent())
    {
        return Err(mismatch());
    }
    // Publish the complete choice only if no settings exist, even in a race.
    fs::hard_link(file, path)?;
    Ok(())
}

/// First sign-in saves the language before the Walk can reach a terminal.
/// Accept exactly that fixture, including the format and absence of any choice.
const ENGLISH: &str = "format = 3\n\n[reading]\nlanguages = [\"en\"]\n";

/// Report invalid settings without logging their contents.
fn bad_settings() -> io::Error {
    io::Error::other("unexpected Walk login settings")
}

/// Refuse even a link to a valid fixture.
fn check_language(path: &Path) -> io::Result<()> {
    if !path.symlink_metadata()?.is_file() || fs::read(path)? != ENGLISH.as_bytes() {
        return Err(io::Error::other(
            "expected only the first English login language",
        ));
    }
    Ok(())
}

/// Stage and validate the whole choice before moving the fixture. Revalidate
/// the file actually moved and never replace a concurrent writer's settings.
fn first_english(path: &Path, version: &Value, tags: &Value) -> io::Result<()> {
    check_language(path)?;
    let pending = tempfile::tempdir_in(path.parent().ok_or_else(bad_settings)?)?;
    let staged = pending.path().join("selected");
    select(&staged, version, tags)?;
    let initial = Settings::at(path).map_err(|_| bad_settings())?;
    Choosing::at(&staged)
        .map_err(|_| bad_settings())?
        .reading(initial.languages().to_vec())
        .map_err(|_| bad_settings())?;
    publish(path, pending, &staged)
}

/// Move the old entry aside so the final hard link cannot clobber a new one.
fn publish(path: &Path, pending: tempfile::TempDir, staged: &Path) -> io::Result<()> {
    let original = pending.path().join("original");
    fs::rename(path, &original)?;
    if let Err(error) = check_language(&original).and_then(|()| fs::hard_link(staged, path)) {
        if fs::hard_link(&original, path).is_err() {
            // A concurrent change must survive even if restoration is impossible.
            let saved = pending.keep();
            return Err(io::Error::other(format!(
                "original retained in {}",
                saved.display()
            )));
        }
        return Err(error);
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let choose = match args.as_slice() {
        [flag] if flag == "--fresh-walk" => select,
        [flag, language] if flag == "--fresh-walk" && language == "--first-english" => {
            first_english
        }
        _ => {
            return Err(io::Error::other(
                "usage: select_walk_model --fresh-walk [--first-english]",
            ));
        }
    };
    let path = alo_choosing::where_it_is(
        env::var_os(alo_choosing::CONFIG_HOME).as_deref(),
        env::var_os(alo_choosing::HOME).as_deref(),
    )
    .ok_or_else(|| io::Error::other("no Walk login"))?;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(5)))
        .build()
        .into();
    choose(&path, &read(&agent, "version")?, &read(&agent, "tags")?)?;
    println!("Walk selected local grade-qwen7 {DIGEST}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn profile() -> Value {
        json!({"name":"grade-qwen7:latest","size":SIZE,"digest":DIGEST,"details":{"quantization_level":"Q4_K_M"}})
    }

    #[test]
    fn a_changed_entry_or_failed_link_restores_the_original() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let staged = dir.path().join("selected");
        fs::write(&path, ENGLISH)?;
        assert!(publish(&path, tempfile::tempdir_in(dir.path())?, &staged).is_err());
        assert_eq!(fs::read_to_string(&path)?, ENGLISH);
        fs::write(&staged, "new")?;
        fs::write(&path, "changed")?;
        assert!(publish(&path, tempfile::tempdir_in(dir.path())?, &staged).is_err());
        assert_eq!(fs::read_to_string(path)?, "changed");
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_the_language_file_is_never_a_fixture() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("other");
        let path = dir.path().join("settings.toml");
        fs::write(&target, ENGLISH)?;
        std::os::unix::fs::symlink(&target, &path)?;
        assert!(check_language(&path).is_err());
        assert_eq!(fs::read_link(path)?, target);
        Ok(())
    }

    #[test]
    fn only_the_desktops_initial_language_is_carried_over() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let version = json!({"version":"0.34.0"});
        let tags = json!({"models":[profile()]});
        fs::write(&path, ENGLISH)?;
        let languages = Settings::at(&path)
            .map_err(|_| bad_settings())?
            .languages()
            .to_vec();
        let fixture = dir.path().join("desktop");
        Choosing::at(&fixture)
            .map_err(|_| bad_settings())?
            .reading(languages)
            .map_err(|_| bad_settings())?;
        assert_eq!(fs::read_to_string(fixture)?, ENGLISH);
        assert!(select(&path, &version, &tags).is_err());
        assert!(first_english(&path, &version, &json!({})).is_err());
        assert_eq!(fs::read_to_string(&path)?, ENGLISH);
        first_english(&path, &version, &tags)?;
        let settings = Settings::at(&path).map_err(|_| bad_settings())?;
        assert_eq!(settings.languages()[0].tag(), "en");
        assert!(settings.weights().is_some_and(|w| w.can_be_the_agent()));
        let selected = fs::read(&path)?;
        assert!(first_english(&path, &version, &tags).is_err());
        assert_eq!(fs::read(&path)?, selected);
        for other in [
            ENGLISH.replace("en", "fr"),
            format!("{ENGLISH}\n[setup]\nanswered = true\n"),
        ] {
            fs::write(&path, &other)?;
            assert!(first_english(&path, &version, &tags).is_err());
            assert_eq!(fs::read_to_string(&path)?, other);
        }
        Ok(())
    }

    #[test]
    fn only_a_fresh_login_gets_the_measured_choice() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("alo/settings.toml");
        let version = json!({"version":"0.34.0"});
        let tags = json!({"models":[profile()]});
        select(&path, &version, &tags)?;
        let settings = Settings::at(&path).map_err(|_| io::Error::other("unreadable choice"))?;
        assert!(settings.provider().is_none());
        assert!(settings.weights().is_some_and(|w| w.can_be_the_agent()
            && w.measured.as_ref().is_some_and(|m| m.drove == Some(40)
                && m.of == Some(40)
                && m.instructions.as_deref() == Some(WORDS))));
        fs::write(&path, "existing")?;
        assert!(select(&path, &version, &tags).is_err());
        assert_eq!(fs::read_to_string(path)?, "existing");
        Ok(())
    }

    #[test]
    fn mismatches_write_nothing() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let version = json!({"version":"0.34.0"});
        let tags = json!({"models":[profile()]});
        assert!(select(&path, &json!({"version":"0.33.0"}), &tags).is_err());
        for bad in [
            json!({}),
            json!({"models":[]}),
            json!({"models":[profile(),profile()]}),
        ] {
            assert!(select(&path, &version, &bad).is_err());
        }
        for (field, value) in [
            ("name", json!("qwen2.5:7b")),
            ("size", json!(SIZE - 1)),
            ("digest", json!("other")),
            ("details", json!({"quantization_level":"Q5_K_M"})),
        ] {
            let mut model = profile();
            *model
                .get_mut(field)
                .ok_or_else(|| io::Error::other("missing fixture field"))? = value;
            assert!(select(&path, &version, &json!({"models":[model]})).is_err());
        }
        assert!(!path.exists());
        Ok(())
    }
}
