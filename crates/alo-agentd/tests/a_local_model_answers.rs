//! Exercise the daemon's question handler in process with real local inference.
//! On a disposable machine with the pinned runtime and a local Q4_K_M model
//! named alo-walk-local, run
//! `cargo test -p alo-agentd --test a_local_model_answers -- --ignored --exact the_chosen_local_model_answers`.
//! No application privileges, kernel boundary or desktop session are exercised.

#![cfg(target_os = "linux")]
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a missing prerequisite or unexpected reply must fail the requested live test"
)]

use alo_agentd::questions::{Questions, TheBound, WhatAnswers, WhoseKeyring};
use alo_agentd::{starting, what_an_agent_said};
use alo_capability::Grants;
use alo_context::Context;
use alo_egress::Indicator;
use alo_files::OnThisMachine;
use alo_keeping::Writing;
use alo_models::{Catalogue, InferenceSource, ModelRuntime, SourcePolicy};
use alo_protocol::ToAnAgent;
use alo_turn::{Machine, Turning};
use std::time::{Duration, SystemTime};

const MODEL: &str = "alo-walk-local";

struct NoActions;
impl alo_turn::Bounding for NoActions {
    fn carrying_out(
        &mut self,
        _: &alo_files::Reaching,
        _: alo_turn::Doing<'_>,
    ) -> Result<alo_turn::Done, alo_turn::NoBoundary> {
        panic!("a local answer attempted a file action")
    }
    fn carrying_out_a_departure(
        &mut self,
        _: &[std::net::SocketAddr],
        _: &mut dyn FnMut(),
    ) -> Result<(), alo_turn::NoBoundary> {
        panic!("a local answer attempted a departure")
    }
}

#[test]
#[ignore = "requires a running local Ollama with alo-walk-local installed"]
fn the_chosen_local_model_answers() {
    let catalogue = Catalogue::built_in().expect("catalogue");
    let runtime = alo_models::found_on_this_machine(catalogue.clone()).expect("local runtime");
    let installed = runtime
        .installed()
        .expect("inventory")
        .into_iter()
        .find(|item| item.id == MODEL)
        .expect("install alo-walk-local first");
    assert_eq!(installed.quantisation.as_deref(), Some("Q4_K_M"));
    let folder = tempfile::tempdir().expect("isolated session");
    let config = folder.path().join("alo");
    std::fs::create_dir(&config).expect("config");
    std::fs::write(
        config.join("settings.toml"),
        format!(
            r#"format = 1
[answers]
brought = "{MODEL}"
[[brought]]
id = "{MODEL}"
bytes-on-disk = {}
quantisation = "Q4_K_M"
drives-verbs = "not-measured"
"#,
            installed.bytes_on_disk
        ),
    )
    .expect("local selection");
    let mut questions = Questions::of_a_session(
        Some(folder.path().into()),
        None,
        catalogue,
        TheBound::ThePersons(SourcePolicy::ThisMachineOnly),
        WhoseKeyring::ThisProcess,
    );
    let WhatAnswers::OnThisMachine { chosen, places, .. } = questions.what_answers() else {
        panic!("daemon did not select the local runtime")
    };
    assert_eq!(chosen.model(), MODEL);
    assert_eq!(chosen.source(), InferenceSource::ThisMachine);
    assert!(places.everywhere_else().is_empty());
    let strings = starting::what_this_machine_says()
        .expect("strings")
        .into_strings();
    let mut writing = Writing::opening(&folder.path().join("record.jsonl")).expect("record");
    let mut indicator = Indicator::default();
    let mut grants = Grants::default();
    let mut bounding = NoActions;
    let now = SystemTime::now();
    let standing = Duration::from_secs(300);
    let reply = {
        let mut machine = Machine::carrying_out_file_verbs(
            &strings,
            &OnThisMachine,
            &mut bounding,
            &mut indicator,
            &mut writing,
        )
        .expect("machine");
        let mut turning = Turning::beginning(
            Context::at_invocation(now),
            "@mail",
            standing,
            &mut grants,
            &mut machine,
        )
        .expect("turn");
        what_an_agent_said(
            r#"{"format":1,"asks":{"ask":{"question":"Calculate 240 + 36. Reply with just the number."}}}"#,
            &mut turning,
            &mut questions,
            None,
            &Grants::default(),
            &strings,
            standing,
            now,
            alo_agentd::running_a_command::Commands::where_nothing_was_chosen(),
        )
    };
    let ToAnAgent::Answered { text, model, .. } = reply else {
        panic!("expected a local answer")
    };
    assert_eq!(model, MODEL);
    assert!(indicator.showing().is_empty());
    assert!(
        runtime
            .loaded()
            .expect("loaded models")
            .iter()
            .any(|entry| entry.id == MODEL && entry.loaded_bytes > 0)
    );
    assert!(text.trim() == "276", "incorrect arithmetic answer");
}
