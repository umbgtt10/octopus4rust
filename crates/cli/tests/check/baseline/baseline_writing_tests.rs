// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::verdict::baseline::Baseline;
use octopus4rust::verdict::recorded_body::RecordedBody;
use octopus4rust_cli::check::baseline::baseline_reading::BaselineReading;
use octopus4rust_cli::check::baseline::baseline_writing::BaselineWriting;
use serde_json::Value;
use serde_json::from_str;
use serde_json::json;

fn baseline() -> Baseline {
    Baseline {
        bodies: vec![RecordedBody {
            file: String::from("src/hub.rs"),
            name: String::from("Hub"),
            crossings: 9,
            knot: 20,
        }],
    }
}

#[test]
fn text_of_a_baseline_is_json_holding_its_version_and_each_body() {
    // Arrange
    let baseline = baseline();

    // Act
    let text = BaselineWriting::new(&baseline).text();

    // Assert
    let value: Value = from_str(&text).expect("the baseline is JSON");
    assert_eq!(
        value,
        json!({
            "version": 1,
            "bodies": [{"file": "src/hub.rs", "name": "Hub", "crossings": 9, "knot": 20}]
        })
    );
    assert!(text.ends_with("}\n"));
}

#[test]
fn text_of_a_baseline_reads_back_as_the_same_baseline() {
    // Arrange
    let baseline = baseline();

    // Act
    let read = BaselineReading::new(Some(BaselineWriting::new(&baseline).text())).baseline();

    // Assert
    assert_eq!(read, Ok(baseline));
}
