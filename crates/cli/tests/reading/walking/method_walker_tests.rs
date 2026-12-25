// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust_cli::reading::index::workspace_index::WorkspaceIndex;
use octopus4rust_cli::reading::sources::parsed_source::ParsedSource;
use octopus4rust_cli::reading::walking::effects::body_frame::BodyFrame;
use octopus4rust_cli::reading::walking::effects::run_paths::RunPaths;
use octopus4rust_cli::reading::walking::effects::walked_method::WalkedMethod;
use octopus4rust_cli::reading::walking::method_walker::MethodWalker;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use syn::parse_file;

const R: Access = Access::Read;
const SOURCE: &str = r#"
pub trait Store { fn put(&mut self, value: u32); fn get(&self) -> u32; }
pub trait Clock { fn now(&self) -> u32; fn tick(&mut self); }
pub struct Parts { pub store: Box<dyn Store>, pub clock: Box<dyn Clock> }
pub struct Pair(pub Box<dyn Store>);
pub struct Hub { parts: Parts, log: Box<dyn Store>, pair: Pair, count: u32 }
pub struct Other;
fn settle(parts: &mut Parts) { parts.store.put(1); parts.clock.tick(); }
fn settle_guarded(parts: &mut Parts, flag: bool) { if flag { parts.store.put(1); return; } parts.clock.tick(); }
fn observe(store: &Box<dyn Store>) {}
impl Hub {
    pub fn crossing(&mut self) { self.parts.store.put(1); self.log.put(2); }
    pub fn branching(&mut self, flag: bool) { if flag { self.parts.store.put(1); } else { self.log.put(2); } }
    pub fn matching(&mut self, value: u32) { match value { 0 => self.parts.store.put(1), _ => self.log.put(2) } }
    pub fn calling(&mut self) { self.crossing(); Self::helper(self); }
    fn helper(&mut self) {}
    pub fn aliasing(&mut self) { let parts = &mut self.parts; parts.clock.tick(); }
    pub fn destructuring(&mut self) { let Parts { store, .. } = &mut self.parts; store.put(1); }
    pub fn handing(&mut self) { settle(&mut self.parts); }
    pub fn unresolved(&mut self) { external::settle(&mut self.parts); }
    pub fn lending(&mut self) { observe(&self.log); }
    pub fn announcing(&mut self) { assert_eq!(self.log.get(), 0); }
    pub fn closing(&mut self) { let mut put = || self.log.put(1); put(); }
    pub fn guarding(&mut self, flag: bool) { if flag { self.log.put(1); return; } self.parts.clock.tick(); }
    pub fn unwrapping(&mut self) { let Some(parts) = self.parts.as_mut() else { self.log.put(1); return; }; parts.clock.tick(); }
    pub fn returning_closure(&mut self, flag: bool) { if flag { let mut put = || { return self.log.put(1); }; put(); } self.parts.clock.tick(); }
    pub fn looping(&mut self, flag: bool) { for _ in 0..2 { if flag { self.log.put(1); return; } self.parts.clock.tick(); } }
    pub fn if_letting(&mut self) { if let Parts { clock, .. } = &mut self.parts { clock.tick(); } }
    pub fn handing_guarded(&mut self, flag: bool) { settle_guarded(&mut self.parts, flag); self.log.put(1); }
    pub fn typing(&mut self) { let parts: &mut Parts = &mut self.parts; parts.clock.tick(); }
    pub fn referring(&self) { let &log = &&self.log; log.get(); }
    pub fn indexing(&mut self) { let Pair { 0: first } = &mut self.pair; first.put(1); }
    pub fn discarding(&mut self) { let _ = &mut self.log; }
    pub fn repeating(&mut self) { self.helper(); self.helper(); }
    pub fn counting(&mut self) { observe(&self.count); }
    pub fn merging(&mut self) { self.log.merge(&mut self.parts); }
    pub fn invoking(&mut self) { (|| self.log.put(1))(); }
    pub fn forwarding(&mut self, other: &mut Other) { other.absorb(&mut self.parts); }
    pub fn nesting(&mut self) { fn inner(hub: &mut Hub) { hub.log.put(1); } }
    pub fn deferring(&mut self) { let later; self.log.put(1); later = 1; }
    pub fn waiting(&mut self, flag: bool) { if flag { while flag { return self.log.put(1); } } self.parts.clock.tick(); }
    pub fn spinning(&mut self, flag: bool) { if flag { loop { return self.log.put(1); } } self.parts.clock.tick(); }
    pub fn awaiting(&mut self, flag: bool) { if flag { let later = async { return self.log.put(1); }; } self.parts.clock.tick(); }
    pub fn matching_value(&mut self) { if let Some(value) = Some(1) { self.log.put(value); } }
    pub fn guarded(&mut self, value: u32) { match value { 0 if self.log.get() == 0 => self.parts.store.put(1), _ => {} } }
    pub fn splitting(&mut self) { self.put_store(); self.put_log(); }
    pub fn dispatching(&mut self, value: u32) { match value { 0 => self.put_store(), _ => self.put_log() } }
    pub fn recursing(&mut self) { self.log.put(1); self.recursing(); }
    pub fn handing_own(&mut self) { Self::settle_own(&mut self.parts); }
    fn put_store(&mut self) { self.parts.store.put(1); }
    fn put_log(&mut self) { self.log.put(2); }
    fn settle_own(parts: &mut Parts) { parts.clock.tick(); }
}
impl Other { fn absorb(&mut self, parts: &mut Parts) { parts.store.put(1); } }
"#;
const W: Access = Access::Write;

fn path(touches: &[(usize, Access)]) -> MethodPath {
    MethodPath {
        touches: touches
            .iter()
            .map(|(arm, access)| ArmTouch {
                arm: *arm,
                access: *access,
            })
            .collect(),
    }
}

fn paths_of(method: &str) -> Vec<MethodPath> {
    RunPaths::new(&walked(method).run).paths()
}

fn walked(method: &str) -> WalkedMethod {
    let index = WorkspaceIndex::new(&[ParsedSource {
        path: String::from("src/lib.rs"),
        member: 0,
        syntax: parse_file(SOURCE).expect("the case parses"),
    }]);
    let impls = index.impls_of("Hub", 0);
    let function = impls
        .iter()
        .flat_map(|entry| entry.methods.iter())
        .find(|function| function.sig.ident == method)
        .expect("the case holds the method")
        .clone();
    let own: BTreeSet<String> = impls
        .iter()
        .flat_map(|entry| entry.methods.iter())
        .map(|function| function.sig.ident.to_string())
        .collect();
    let frame = BodyFrame {
        arms: [
            ("parts.store", "Store"),
            ("parts.clock", "Clock"),
            ("log", "Store"),
            ("pair.0", "Store"),
        ]
        .iter()
        .map(|(name, contract)| Arm {
            name: String::from(*name),
            contract: String::from(*contract),
        })
        .collect(),
        own,
        member: 0,
        self_type: String::from("Hub"),
    };
    let scope = BTreeMap::from([(String::from("self"), Vec::new())]);
    MethodWalker::new(&index, &frame, scope, 0).walk(&function.block)
}

#[test]
fn walk_of_a_binding_without_a_value_goes_on() {
    // Arrange & Act
    let paths = paths_of("deferring");

    // Assert
    assert_eq!(paths, vec![path(&[(2, W)])]);
}

#[test]
fn walk_of_a_branch_returning_early_ends_its_path_at_the_branch() {
    // Arrange & Act
    let paths = paths_of("guarding");

    // Assert
    assert_eq!(paths, vec![path(&[(2, W)]), path(&[(1, W)])]);
}

#[test]
fn walk_of_a_call_on_an_expression_walks_the_expression() {
    // Arrange & Act
    let paths = paths_of("invoking");

    // Assert
    assert_eq!(paths, vec![path(&[(2, W)])]);
}

#[test]
fn walk_of_a_closure_touches_its_arms_on_the_same_path() {
    // Arrange & Act
    let paths = paths_of("closing");

    // Assert
    assert_eq!(paths, vec![path(&[(2, W)])]);
}

#[test]
fn walk_of_a_dispatch_to_own_methods_gives_each_case_a_path_of_its_own() {
    // Arrange & Act
    let paths = paths_of("dispatching");

    // Assert
    assert_eq!(paths, vec![path(&[(0, W)]), path(&[(2, W)])]);
}

#[test]
fn walk_of_a_field_that_is_no_arm_handed_on_touches_nothing() {
    // Arrange & Act
    let paths = paths_of("counting");

    // Assert
    assert_eq!(paths, vec![path(&[])]);
}

#[test]
fn walk_of_a_let_else_gives_a_path_for_its_else_and_one_going_on() {
    // Arrange & Act
    let paths = paths_of("unwrapping");

    // Assert
    assert_eq!(paths, vec![path(&[(2, W)]), path(&[(1, W)])]);
}

#[test]
fn walk_of_a_macro_s_arguments_touches_their_arms() {
    // Arrange & Act
    let paths = paths_of("announcing");

    // Assert
    assert_eq!(paths, vec![path(&[(2, R)])]);
}

#[test]
fn walk_of_a_match_gives_a_path_for_each_arm() {
    // Arrange & Act
    let paths = paths_of("matching");

    // Assert
    assert_eq!(paths, vec![path(&[(0, W)]), path(&[(2, W)])]);
}

#[test]
fn walk_of_a_match_guard_touches_its_arms_on_its_case_s_path() {
    // Arrange & Act
    let paths = paths_of("guarded");

    // Assert
    assert_eq!(paths, vec![path(&[(2, R), (0, W)]), path(&[])]);
}

#[test]
fn walk_of_a_nested_item_leaves_it_out() {
    // Arrange & Act
    let paths = paths_of("nesting");

    // Assert
    assert_eq!(paths, vec![path(&[])]);
}

#[test]
fn walk_of_a_record_handed_outside_the_crate_writes_every_arm_given_and_names_it() {
    // Arrange & Act
    let walked = walked("unresolved");

    // Assert
    assert_eq!(
        RunPaths::new(&walked.run).paths(),
        vec![path(&[(0, W), (1, W)])]
    );
    assert_eq!(walked.unresolved, vec![String::from("external::settle")]);
}

#[test]
fn walk_of_a_record_handed_to_a_function_of_the_crate_credits_what_it_touches() {
    // Arrange & Act
    let walked = walked("handing");

    // Assert
    assert_eq!(
        RunPaths::new(&walked.run).paths(),
        vec![path(&[(0, W), (1, W)])]
    );
    assert!(walked.unresolved.is_empty());
}

#[test]
fn walk_of_a_record_handed_to_a_function_returning_early_joins_each_of_its_paths() {
    // Arrange & Act
    let paths = paths_of("handing_guarded");

    // Assert
    assert_eq!(
        paths,
        vec![path(&[(2, W), (0, W)]), path(&[(2, W), (1, W)])]
    );
}

#[test]
fn walk_of_a_record_handed_to_a_method_of_the_crate_credits_what_it_touches() {
    // Arrange & Act
    let paths = paths_of("forwarding");

    // Assert
    assert_eq!(paths, vec![path(&[(0, W)])]);
}

#[test]
fn walk_of_a_record_handed_to_an_own_function_follows_it() {
    // Arrange & Act
    let paths = paths_of("handing_own");

    // Assert
    assert_eq!(paths, vec![path(&[(1, W)])]);
}

#[test]
fn walk_of_a_record_handed_to_an_unknown_method_writes_its_arms_and_names_it() {
    // Arrange & Act
    let walked = walked("merging");

    // Assert
    assert_eq!(
        RunPaths::new(&walked.run).paths(),
        vec![path(&[(2, R), (0, W), (1, W)])]
    );
    assert_eq!(walked.unresolved, vec![String::from("merge")]);
}

#[test]
fn walk_of_a_return_inside_a_closure_does_not_end_the_branch() {
    // Arrange & Act
    let paths = paths_of("returning_closure");

    // Assert
    assert_eq!(paths, vec![path(&[(1, W), (2, W)]), path(&[(1, W)])]);
}

#[test]
fn walk_of_a_return_inside_a_loop_block_does_not_end_the_branch() {
    // Arrange & Act
    let paths = paths_of("spinning");

    // Assert
    assert_eq!(paths, vec![path(&[(1, W), (2, W)]), path(&[(1, W)])]);
}

#[test]
fn walk_of_a_return_inside_a_loop_does_not_end_the_branch() {
    // Arrange & Act
    let paths = paths_of("looping");

    // Assert
    assert_eq!(paths, vec![path(&[(1, W), (2, W)]), path(&[(1, W)])]);
}

#[test]
fn walk_of_a_return_inside_a_while_does_not_end_the_branch() {
    // Arrange & Act
    let paths = paths_of("waiting");

    // Assert
    assert_eq!(paths, vec![path(&[(1, W), (2, W)]), path(&[(1, W)])]);
}

#[test]
fn walk_of_a_return_inside_an_async_block_does_not_end_the_branch() {
    // Arrange & Act
    let paths = paths_of("awaiting");

    // Assert
    assert_eq!(paths, vec![path(&[(1, W), (2, W)]), path(&[(1, W)])]);
}

#[test]
fn walk_of_a_wildcard_binding_touches_nothing() {
    // Arrange & Act
    let paths = paths_of("discarding");

    // Assert
    assert_eq!(paths, vec![path(&[])]);
}

#[test]
fn walk_of_an_if_gives_a_path_for_each_branch() {
    // Arrange & Act
    let paths = paths_of("branching");

    // Assert
    assert_eq!(paths, vec![path(&[(0, W)]), path(&[(2, W)])]);
}

#[test]
fn walk_of_an_if_let_over_a_value_that_is_no_chain_binds_nothing_and_goes_on() {
    // Arrange & Act
    let paths = paths_of("matching_value");

    // Assert
    assert_eq!(paths, vec![path(&[(2, W)]), path(&[])]);
}

#[test]
fn walk_of_an_if_without_else_keeps_the_path_skipping_it() {
    // Arrange & Act
    let paths = paths_of("if_letting");

    // Assert
    assert_eq!(paths, vec![path(&[(1, W)]), path(&[])]);
}

#[test]
fn walk_of_an_own_method_calling_itself_ends_at_the_deepest_hand_off() {
    // Arrange & Act
    let walked = walked("recursing");

    // Assert
    assert_eq!(walked.calls, vec![String::from("recursing")]);
    assert_eq!(RunPaths::new(&walked.run).paths(), vec![path(&[(2, W); 5])]);
}

#[test]
fn walk_of_calls_to_the_body_s_own_methods_names_them_and_takes_their_paths() {
    // Arrange & Act
    let walked = walked("calling");

    // Assert
    assert_eq!(
        walked.calls,
        vec![String::from("crossing"), String::from("helper")]
    );
    assert_eq!(
        RunPaths::new(&walked.run).paths(),
        vec![path(&[(0, W), (2, W)])]
    );
}

#[test]
fn walk_of_one_arm_lent_by_shared_borrow_reads_it() {
    // Arrange & Act
    let paths = paths_of("lending");

    // Assert
    assert_eq!(paths, vec![path(&[(2, R)])]);
}

#[test]
fn walk_of_one_own_method_called_twice_names_it_once() {
    // Arrange & Act
    let walked = walked("repeating");

    // Assert
    assert_eq!(walked.calls, vec![String::from("helper")]);
}

#[test]
fn walk_of_two_calls_on_arms_in_a_row_gives_one_path_writing_both() {
    // Arrange & Act
    let paths = paths_of("crossing");

    // Assert
    assert_eq!(paths, vec![path(&[(0, W), (2, W)])]);
}

#[test]
fn walk_of_writes_split_across_own_methods_gives_one_path_writing_both() {
    // Arrange & Act
    let paths = paths_of("splitting");

    // Assert
    assert_eq!(paths, vec![path(&[(0, W), (2, W)])]);
}

#[test]
fn walk_through_a_destructured_record_touches_its_arm() {
    // Arrange & Act
    let paths = paths_of("destructuring");

    // Assert
    assert_eq!(paths, vec![path(&[(0, W)])]);
}

#[test]
fn walk_through_a_reference_pattern_touches_its_arm() {
    // Arrange & Act
    let paths = paths_of("referring");

    // Assert
    assert_eq!(paths, vec![path(&[(2, R)])]);
}

#[test]
fn walk_through_a_tuple_field_named_by_position_touches_its_arm() {
    // Arrange & Act
    let paths = paths_of("indexing");

    // Assert
    assert_eq!(paths, vec![path(&[(3, W)])]);
}

#[test]
fn walk_through_a_typed_binding_touches_its_arm() {
    // Arrange & Act
    let paths = paths_of("typing");

    // Assert
    assert_eq!(paths, vec![path(&[(1, W)])]);
}

#[test]
fn walk_through_an_alias_of_a_record_touches_its_arm() {
    // Arrange & Act
    let paths = paths_of("aliasing");

    // Assert
    assert_eq!(paths, vec![path(&[(1, W)])]);
}
