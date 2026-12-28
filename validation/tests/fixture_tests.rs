// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serde_json::Value;
use serde_json::from_slice;
use serde_json::json;
use std::path::Path;
use validation::fixture::Fixture;

const CASES: [&str; 13] = [
    "aliased-record",
    "at-threshold",
    "builder-root",
    "clean-body",
    "crossing-path",
    "dispatch",
    "exposed-step",
    "hand-offs",
    "interior-reader",
    "record-of-arms",
    "recorded-risen",
    "split-crossing",
    "stepped-dispatch",
];

fn body(report: &Value, case: &str, name: &str) -> Value {
    report["bodies"]
        .as_array()
        .expect("the report lists the bodies")
        .iter()
        .find(|body| {
            body["name"] == name
                && body["file"]
                    .as_str()
                    .is_some_and(|file| file.starts_with(&format!("{case}/src/")))
        })
        .cloned()
        .unwrap_or_else(|| panic!("{case} holds the body {name}"))
}

fn figure(body: &Value, name: &str) -> u64 {
    body["figures"][name]
        .as_u64()
        .expect("every figure is a count")
}

fn fixture() -> Fixture {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("validation lives one directory below the repository's root")
        .to_path_buf();
    Fixture::new(String::from(env!("CARGO")), repository)
}

fn report() -> Value {
    let output = fixture().run(&["--json"]).expect("cargo runs");
    assert_eq!(output.status.code(), Some(2));
    from_slice(&output.stdout).expect("the report is JSON")
}

#[test]
fn metadata_of_the_fixture_lists_every_case_member() {
    // Arrange
    let fixture = fixture();

    // Act
    let metadata = fixture.metadata().expect("cargo reads the fixture");

    // Assert
    let mut names: Vec<&str> = metadata["packages"]
        .as_array()
        .expect("cargo metadata lists the packages")
        .iter()
        .map(|package| package["name"].as_str().expect("every package has a name"))
        .collect();
    names.sort_unstable();
    assert_eq!(names, CASES);
}

#[test]
fn run_of_what_if_over_a_refused_body_finds_the_knot_its_first_proposal_names() {
    // Arrange
    let first = body(&report(), "at-threshold", "Ledger")["proposals"][0].clone();

    // Act
    let output = fixture()
        .run(&[
            "what-if",
            "--reaction",
            "Ledger@at-threshold/src/lib.rs::store:log",
            "--json",
        ])
        .expect("cargo runs");

    // Assert
    let trial: Value = from_slice(&output.stdout).expect("the trial is JSON");
    assert_eq!(
        (
            output.status.code(),
            &trial["knot_before"],
            &trial["knot_after"],
            &first["edits"]
        ),
        (
            Some(0),
            &json!(6),
            &first["knot_after"],
            &json!([{ "reaction": { "from": "store", "to": "log" } }])
        )
    );
}

#[test]
fn run_over_a_body_at_its_threshold_refuses_it() {
    // Arrange & Act
    let ledger = body(&report(), "at-threshold", "Ledger");

    // Assert
    assert_eq!(
        ledger["refused"],
        json!([{ "figure": "crossings", "value": 6, "threshold": 6 }])
    );
}

#[test]
fn run_over_a_body_refused_names_its_pairs_and_its_proposals_ranked() {
    // Arrange & Act
    let ledger = body(&report(), "at-threshold", "Ledger");

    // Assert
    let ranked: Vec<(Value, Value)> = ledger["proposals"]
        .as_array()
        .expect("a refused body lists its proposals")
        .iter()
        .map(|proposal| (proposal["code"].clone(), proposal["knot_after"].clone()))
        .collect();
    assert_eq!(
        (&ledger["pairs"], ranked, &ledger["proposals"][0]["files"]),
        (
            &json!([{
                "arms": ["store", "log"],
                "methods": ["opened", "credited", "debited", "frozen", "thawed", "closed"]
            }]),
            vec![
                (json!("P3"), json!(2)),
                (json!("P3"), json!(4)),
                (json!("P4"), json!(6)),
            ],
            &json!([
                "at-threshold/src/reactions/store_to_log.rs",
                "at-threshold/src/facts_and_commands/store_fact.rs",
                "at-threshold/src/facts_and_commands/log_command.rs"
            ])
        )
    );
}

#[test]
fn run_over_a_builder_marks_it_and_its_product_composition_roots() {
    // Arrange
    let report = report();

    // Act
    let roots = [
        body(&report, "builder-root", "LedgerBuilder")["composition_root"].clone(),
        body(&report, "builder-root", "Ledger")["composition_root"].clone(),
    ];

    // Assert
    assert_eq!(roots, [Value::Bool(true), Value::Bool(true)]);
}

#[test]
fn run_over_a_clean_body_finds_no_crossing() {
    // Arrange & Act
    let ledger = body(&report(), "clean-body", "Ledger");

    // Assert
    assert_eq!(
        (figure(&ledger, "crossings"), figure(&ledger, "knot")),
        (0, 0)
    );
    assert_eq!(figure(&ledger, "pass_throughs"), 2);
}

#[test]
fn run_over_a_crossing_path_finds_one_crossing_and_its_pair() {
    // Arrange & Act
    let ledger = body(&report(), "crossing-path", "Ledger");

    // Assert
    let figures = ["arms", "crossings", "knot", "pairs"].map(|name| figure(&ledger, name));
    assert_eq!(figures, [2, 1, 1, 1]);
}

#[test]
fn run_over_a_crossing_split_across_own_methods_finds_it() {
    // Arrange & Act
    let ledger = body(&report(), "split-crossing", "Ledger");

    // Assert
    let figures =
        ["arms", "crossings", "knot", "pairs", "pass_throughs"].map(|name| figure(&ledger, name));
    assert_eq!(figures, [2, 1, 1, 1, 2]);
}

#[test]
fn run_over_a_dispatch_finds_a_route_and_no_crossing() {
    // Arrange & Act
    let router = body(&report(), "dispatch", "Router");

    // Assert
    let figures = ["crossings", "knot", "routes"].map(|name| figure(&router, name));
    assert_eq!(figures, [0, 0, 1]);
}

#[test]
fn run_over_a_reader_with_interior_mutability_counts_it_written() {
    // Arrange & Act
    let ledger = body(&report(), "interior-reader", "Ledger");

    // Assert
    let figures = ["crossings", "knot"].map(|name| figure(&ledger, name));
    assert_eq!(figures, [1, 1]);
}

#[test]
fn run_over_a_record_of_arms_counts_its_arms_and_a_join() {
    // Arrange & Act
    let hub = body(&report(), "record-of-arms", "Hub");

    // Assert
    let figures = ["arms", "crossings", "joins", "knot"].map(|name| figure(&hub, name));
    assert_eq!(figures, [3, 0, 1, 0]);
}

#[test]
fn run_over_a_recorded_body_whose_figures_rose_refuses_it() {
    // Arrange & Act
    let hub = body(&report(), "recorded-risen", "Hub");

    // Assert
    assert_eq!(
        hub["refused"],
        json!([
            { "figure": "crossings", "value": 2, "recorded": 1 },
            { "figure": "knot", "value": 2, "recorded": 1 }
        ])
    );
}

#[test]
fn run_over_an_aliased_and_a_destructured_record_finds_both_crossings() {
    // Arrange & Act
    let hub = body(&report(), "aliased-record", "Hub");

    // Assert
    let figures = ["crossings", "knot", "pairs"].map(|name| figure(&hub, name));
    assert_eq!(figures, [2, 2, 1]);
}

#[test]
fn run_over_an_exposed_step_counts_it() {
    // Arrange & Act
    let ledger = body(&report(), "exposed-step", "Ledger");

    // Assert
    let figures = ["exposed_steps", "pass_throughs"].map(|name| figure(&ledger, name));
    assert_eq!(figures, [1, 2]);
}

#[test]
fn run_over_hand_offs_follows_one_and_names_the_other_unresolved() {
    // Arrange & Act
    let hub = body(&report(), "hand-offs", "Hub");

    // Assert
    let figures = ["crossings", "knot"].map(|name| figure(&hub, name));
    assert_eq!(figures, [2, 2]);
    assert_eq!(hub["unresolved"], json!(["drop"]));
}

#[test]
fn run_over_steps_handed_on_in_one_call_finds_each_a_crossing() {
    // Arrange & Act
    let machine = body(&report(), "stepped-dispatch", "Machine");

    // Assert
    let figures = ["arms", "crossings", "knot", "routes"].map(|name| figure(&machine, name));
    assert_eq!(figures, [2, 5, 5, 1]);
}

#[test]
fn run_over_the_fixture_as_text_names_the_bodies_refused_and_fails() {
    // Arrange
    let fixture = fixture();

    // Act
    let output = fixture.run(&[]).expect("cargo runs");

    // Assert
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("  refused   crossings 6 reaches the threshold 6\n"));
    assert!(text.ends_with(", 2 refused\n"));
}

#[test]
fn run_over_the_fixture_reads_every_body_and_no_record() {
    // Arrange & Act
    let report = report();

    // Assert
    let mut names: Vec<String> = report["bodies"]
        .as_array()
        .expect("the report lists the bodies")
        .iter()
        .map(|body| {
            format!(
                "{} {}",
                body["file"].as_str().unwrap_or_default(),
                body["name"].as_str().unwrap_or_default()
            )
        })
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        vec![
            "aliased-record/src/lib.rs Hub",
            "at-threshold/src/lib.rs Ledger",
            "builder-root/src/lib.rs Ledger",
            "builder-root/src/lib.rs LedgerBuilder",
            "clean-body/src/lib.rs Ledger",
            "crossing-path/src/lib.rs Ledger",
            "dispatch/src/lib.rs Router",
            "exposed-step/src/lib.rs Ledger",
            "hand-offs/src/lib.rs Hub",
            "interior-reader/src/lib.rs Ledger",
            "record-of-arms/src/lib.rs Hub",
            "recorded-risen/src/lib.rs Hub",
            "split-crossing/src/lib.rs Ledger",
            "stepped-dispatch/src/lib.rs Machine",
        ]
    );
}
