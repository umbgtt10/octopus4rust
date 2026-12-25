// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::callers::caller_index::CallerIndex;
use crate::reading::index::receiver_reading::ReceiverReading;
use crate::reading::index::struct_entry::StructEntry;
use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::types::arm_finder::ArmFinder;
use crate::reading::walking::effects::body_frame::BodyFrame;
use crate::reading::walking::effects::run_paths::RunPaths;
use crate::reading::walking::method_walker::MethodWalker;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::receiver::Receiver;
use std::collections::BTreeMap;
use syn::ImplItemFn;
use syn::ReturnType;
use syn::Type;
use syn::Visibility;

const BUILD: &str = "build";
const SELF: &str = "self";
const SELF_TYPE: &str = "Self";

pub struct BodyReader<'a> {
    index: &'a WorkspaceIndex,
    callers: &'a CallerIndex,
}

impl<'a> BodyReader<'a> {
    pub fn new(index: &'a WorkspaceIndex, callers: &'a CallerIndex) -> Self {
        Self { index, callers }
    }

    pub fn bodies(&self) -> Vec<Body> {
        self.index
            .structs()
            .iter()
            .filter_map(|entry| self.body(entry))
            .collect()
    }

    fn body(&self, entry: &StructEntry) -> Option<Body> {
        let arms = ArmFinder::new(self.index).arms(entry);
        if arms.is_empty() || !self.index.behaves(&entry.name, entry.member) {
            return None;
        }
        let impls = self.index.impls_of(&entry.name, entry.member);
        let functions: Vec<(bool, &ImplItemFn)> = impls
            .iter()
            .flat_map(|found| {
                found
                    .methods
                    .iter()
                    .map(|function| (found.trait_name.is_some(), function))
            })
            .collect();
        let frame = BodyFrame {
            arms,
            own: functions
                .iter()
                .map(|(_, function)| function.sig.ident.to_string())
                .collect(),
            member: entry.member,
            self_type: entry.name.clone(),
        };
        let methods = functions
            .iter()
            .map(|(traited, function)| self.method(&frame, *traited, function))
            .collect();
        Some(Body {
            name: entry.name.clone(),
            file: entry.path.clone(),
            line: entry.line,
            builder: functions
                .iter()
                .any(|(_, function)| Self::builds(function, &entry.name)),
            arms: frame.arms,
            methods,
        })
    }

    fn builds(function: &ImplItemFn, name: &str) -> bool {
        let returned = match &function.sig.output {
            ReturnType::Type(_, ty) => match ty.as_ref() {
                Type::Path(path) => path
                    .path
                    .segments
                    .last()
                    .map(|segment| segment.ident.to_string()),
                _ => None,
            },
            ReturnType::Default => None,
        };
        function.sig.ident == BUILD
            && ReceiverReading::new(&function.sig).receiver() == Receiver::Owned
            && returned.is_some_and(|returned| returned != SELF_TYPE && returned != name)
    }

    fn method(&self, frame: &BodyFrame, traited: bool, function: &ImplItemFn) -> Method {
        let name = function.sig.ident.to_string();
        let scope = BTreeMap::from([(String::from(SELF), Vec::new())]);
        let walked = MethodWalker::new(self.index, frame, scope, 0).walk(&function.block);
        Method {
            line: function.sig.ident.span().start().line,
            public: traited || matches!(function.vis, Visibility::Public(_)),
            receiver: ReceiverReading::new(&function.sig).receiver(),
            paths: RunPaths::new(&walked.run).paths(),
            calls: walked.calls,
            called_outside: self.callers.called_outside(&name, &frame.self_type),
            unresolved: walked.unresolved,
            helpers: walked.helpers,
            name,
        }
    }
}
