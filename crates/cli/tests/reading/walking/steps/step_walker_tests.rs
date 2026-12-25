// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::reading::walking::chains::argument::Argument;
use octopus4rust_cli::reading::walking::steps::step::Step;
use octopus4rust_cli::reading::walking::steps::step_run::StepRun;
use octopus4rust_cli::reading::walking::steps::step_walker::StepWalker;
use std::collections::BTreeMap;
use syn::Block;
use syn::parse_str;

fn call(segments: &[&str], arguments: Vec<Argument>) -> Step {
    Step::Call {
        segments: names(segments),
        arguments,
    }
}

fn chained(chain: &[&str], shared: bool) -> Argument {
    Argument {
        chain: Some(names(chain)),
        shared,
    }
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

fn plain() -> Argument {
    Argument {
        chain: None,
        shared: false,
    }
}

fn walked(block: &str) -> StepRun {
    let block: Block = parse_str(block).expect("the block parses");
    StepWalker::new(BTreeMap::from([(String::from("self"), Vec::new())])).walk(&block)
}

#[test]
fn walk_of_a_binding_lets_later_steps_resolve_through_it() {
    // Arrange & Act
    let run = walked("{ let parts = &mut self.parts; parts.clock.tick(); }");

    // Assert
    assert_eq!(
        run.steps,
        vec![Step::Method {
            receiver: Some(names(&["parts", "clock"])),
            method: String::from("tick"),
            arguments: Vec::new(),
        }]
    );
}

#[test]
fn walk_of_a_call_records_its_path_and_its_arguments() {
    // Arrange & Act
    let run = walked("{ settle(&mut self.parts, 1); }");

    // Assert
    assert_eq!(
        run.steps,
        vec![call(&["settle"], vec![chained(&["parts"], false), plain()])]
    );
}

#[test]
fn walk_of_a_let_else_records_its_else_and_the_path_going_on() {
    // Arrange & Act
    let run = walked("{ let Some(found) = value else { stop(); return; }; }");

    // Assert
    assert_eq!(
        run.branches,
        vec![vec![
            StepRun {
                steps: vec![call(&["stop"], Vec::new())],
                exited: true,
                ..StepRun::default()
            },
            StepRun::default(),
        ]]
    );
}

#[test]
fn walk_of_a_method_call_on_a_chain_records_the_chain() {
    // Arrange & Act
    let run = walked("{ self.log.put(&self.count); }");

    // Assert
    assert_eq!(
        run.steps,
        vec![Step::Method {
            receiver: Some(names(&["log"])),
            method: String::from("put"),
            arguments: vec![chained(&["count"], true)],
        }]
    );
}

#[test]
fn walk_of_a_method_call_on_an_expression_records_the_expression_s_steps_first() {
    // Arrange & Act
    let run = walked("{ make().put(1); }");

    // Assert
    assert_eq!(
        run.steps,
        vec![
            call(&["make"], Vec::new()),
            Step::Method {
                receiver: None,
                method: String::from("put"),
                arguments: vec![plain()],
            },
        ]
    );
}

#[test]
fn walk_of_a_return_marks_the_run_exited_unless_inside_a_loop() {
    // Arrange & Act
    let returning = walked("{ return; }");
    let looping = walked("{ loop { return; } }");

    // Assert
    assert!(returning.exited);
    assert!(!looping.exited);
}

#[test]
fn walk_of_an_if_records_both_branches_from_the_steps_before_it() {
    // Arrange & Act
    let run = walked("{ first(); if flag { second(); } }");

    // Assert
    assert_eq!(
        run.branches,
        vec![vec![
            StepRun {
                steps: vec![call(&["second"], Vec::new())],
                from: 1,
                ..StepRun::default()
            },
            StepRun {
                from: 1,
                ..StepRun::default()
            },
        ]]
    );
}
