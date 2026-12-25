// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::walking::effects::callee::Callee;
use crate::reading::walking::effects::resolved_callee::ResolvedCallee;
use std::collections::BTreeMap;
use syn::Block;
use syn::FnArg;
use syn::Pat;
use syn::Signature;

const SELF: &str = "self";

pub struct HandOffResolver<'a> {
    index: &'a WorkspaceIndex,
    member: usize,
}

impl<'a> HandOffResolver<'a> {
    pub fn new(index: &'a WorkspaceIndex, member: usize) -> Self {
        Self { index, member }
    }

    pub fn own(
        &self,
        self_type: &str,
        callee: &Callee,
        given: &[Option<Vec<String>>],
    ) -> Option<ResolvedCallee> {
        let (name, receiver_given) = match callee {
            Callee::Path(segments) => (segments.last()?, true),
            Callee::Method(name) => (name, false),
        };
        let function = self.index.assoc_named(self_type, name, self.member)?;
        let mut resolved = Self::bound(
            name.clone(),
            &function.sig,
            &function.block,
            given,
            receiver_given,
        );
        if !receiver_given {
            resolved.scope.insert(String::from(SELF), Vec::new());
        }
        Some(resolved)
    }

    pub fn resolve(
        &self,
        callee: &Callee,
        given: &[Option<Vec<String>>],
    ) -> Option<ResolvedCallee> {
        match callee {
            Callee::Path(segments) => {
                let (name, owner) = segments.split_last()?;
                let (signature, block) = match owner.last() {
                    None => self
                        .index
                        .function_named(name, self.member)
                        .map(|entry| (&entry.item.sig, entry.item.block.as_ref()))?,
                    Some(type_name) => self
                        .index
                        .assoc_named(type_name, name, self.member)
                        .map(|function| (&function.sig, &function.block))?,
                };
                Some(Self::bound(
                    segments.join("::"),
                    signature,
                    block,
                    given,
                    true,
                ))
            }
            Callee::Method(name) => self.index.method_named(name, self.member).map(|function| {
                Self::bound(name.clone(), &function.sig, &function.block, given, false)
            }),
        }
    }

    fn bound(
        name: String,
        signature: &Signature,
        block: &Block,
        given: &[Option<Vec<String>>],
        receiver_given: bool,
    ) -> ResolvedCallee {
        let names = signature.inputs.iter().filter_map(|input| match input {
            FnArg::Receiver(_) if receiver_given => Some(Some(String::from(SELF))),
            FnArg::Receiver(_) => None,
            FnArg::Typed(typed) => Some(match typed.pat.as_ref() {
                Pat::Ident(ident) => Some(ident.ident.to_string()),
                _ => None,
            }),
        });
        let scope: BTreeMap<String, Vec<String>> = names
            .zip(given.iter())
            .filter_map(|(name, chain)| name.zip(chain.clone()))
            .collect();
        ResolvedCallee {
            name,
            block: block.clone(),
            scope,
        }
    }
}
