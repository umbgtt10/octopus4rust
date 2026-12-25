// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::verdict::thresholds::Thresholds;
use octopus4rust_cli::failures::run_failure::RunFailure;
use octopus4rust_cli::workspace::config::Config;
use octopus4rust_cli::workspace::config_reading::ConfigReading;
use octopus4rust_cli::workspace::reading_scope::ReadingScope;

fn defaults() -> Config {
    Config {
        thresholds: Thresholds {
            crossings: Some(6),
            knot: Some(8),
        },
        composition_roots: Vec::new(),
        max_files: 20,
        max_subfolders: 5,
        scope: ReadingScope::default(),
    }
}

#[test]
fn config_of_a_file_absent_or_empty_is_the_defaults() {
    // Arrange & Act
    let configs = [
        ConfigReading::new(None).config(),
        ConfigReading::new(Some(String::new())).config(),
    ];

    // Assert
    assert_eq!(configs, [Ok(defaults()), Ok(defaults())]);
}

#[test]
fn config_of_a_file_that_is_not_toml_fails_saying_why() {
    // Arrange & Act
    let config = ConfigReading::new(Some(String::from("[refuse_at"))).config();

    // Assert
    assert!(
        matches!(&config, Err(RunFailure::Config { reason }) if !reason.is_empty()),
        "{config:?}"
    );
}

#[test]
fn config_of_a_key_holding_a_value_it_cannot_take_fails_naming_it() {
    // Arrange & Act
    let configs = [
        "[refuse_at]\ncrossings = 0\n",
        "[refuse_at]\nknot = true\n",
        "[arms]\ncomposition_roots = \"Hub\"\n",
        "[placement]\nmax_files = 0\n",
        "[placement]\nmax_subfolders = -1\n",
        "[scope]\nexclude = [1]\n",
        "[arms]\nwritten = 3\n",
        "[arms]\nread = [true]\n",
    ]
    .map(|text| ConfigReading::new(Some(String::from(text))).config());

    // Assert
    let refused = |reason: &str| {
        Err(RunFailure::Config {
            reason: String::from(reason),
        })
    };
    assert_eq!(
        configs,
        [
            refused("refuse_at.crossings must be a count of 1 or more, or false to switch it off"),
            refused("refuse_at.knot must be a count of 1 or more, or false to switch it off"),
            refused("arms.composition_roots must be a list of names"),
            refused("placement.max_files must be a count of 1 or more"),
            refused("placement.max_subfolders must be a count of 1 or more"),
            refused("scope.exclude must be a list of names"),
            refused("arms.written must be a list of names"),
            refused("arms.read must be a list of names"),
        ]
    );
}

#[test]
fn config_of_a_table_holding_an_unknown_key_fails_naming_it() {
    // Arrange & Act
    let config = ConfigReading::new(Some(String::from("[scope]\ninclude = []\n"))).config();

    // Assert
    assert_eq!(
        config,
        Err(RunFailure::Config {
            reason: String::from("unknown key scope.include: the keys of scope are exclude"),
        })
    );
}

#[test]
fn config_of_an_unknown_table_or_a_bare_key_fails_naming_it() {
    // Arrange & Act
    let configs = [
        ConfigReading::new(Some(String::from("[limits]\nknot = 3\n"))).config(),
        ConfigReading::new(Some(String::from("knot = 3\n"))).config(),
    ];

    // Assert
    let reason = |key: &str| RunFailure::Config {
        reason: format!("unknown table {key}: the tables are refuse_at, arms, placement, scope"),
    };
    assert_eq!(configs, [Err(reason("limits")), Err(reason("knot"))]);
}

#[test]
fn config_of_each_table_holding_an_unknown_key_fails_naming_its_keys() {
    // Arrange & Act
    let configs = [
        "[refuse_at]\nreach = 3\n",
        "[arms]\nroots = []\n",
        "[placement]\nmax_depth = 2\n",
    ]
    .map(|text| ConfigReading::new(Some(String::from(text))).config());

    // Assert
    let refused = |reason: &str| {
        Err(RunFailure::Config {
            reason: String::from(reason),
        })
    };
    assert_eq!(
        configs,
        [
            refused("unknown key refuse_at.reach: the keys of refuse_at are crossings, knot"),
            refused(
                "unknown key arms.roots: the keys of arms are written, read, composition_roots"
            ),
            refused(
                "unknown key placement.max_depth: the keys of placement are max_files, max_subfolders"
            ),
        ]
    );
}

#[test]
fn config_of_every_table_takes_each_key() {
    // Arrange
    let text = "[refuse_at]\ncrossings = 4\nknot = false\n\n\
                [arms]\nwritten = [\"Door\"]\nread = [\"Clock\"]\ncomposition_roots = [\"Wiring\"]\n\n\
                [placement]\nmax_files = 12\nmax_subfolders = 3\n\n\
                [scope]\nexclude = [\"generated/\"]\n";

    // Act
    let config = ConfigReading::new(Some(String::from(text))).config();

    // Assert
    assert_eq!(
        config,
        Ok(Config {
            thresholds: Thresholds {
                crossings: Some(4),
                knot: None,
            },
            composition_roots: vec![String::from("Wiring")],
            max_files: 12,
            max_subfolders: 3,
            scope: ReadingScope {
                exclude: vec![String::from("generated/")],
                written: vec![String::from("Door")],
                read: vec![String::from("Clock")],
            },
        })
    );
}
