// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::sources::macro_arguments::MacroArguments;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use syn::Expr;
use syn::ExprCall;
use syn::ExprMethodCall;
use syn::Macro;
use syn::visit::Visit;
use syn::visit::visit_expr_call;
use syn::visit::visit_expr_method_call;
use syn::visit::visit_impl_item_fn;
use syn::visit::visit_item_fn;

#[derive(Default)]
pub struct CallCollector {
    enclosing: Vec<String>,
    calls: BTreeMap<String, BTreeSet<String>>,
}

impl CallCollector {
    pub fn calls(self, index: &WorkspaceIndex) -> BTreeMap<String, BTreeSet<String>> {
        let mut collector = self;
        for entry in index.functions() {
            collector.within(String::new(), &entry.item, visit_item_fn);
        }
        for entry in index.impls() {
            for method in &entry.methods {
                collector.within(entry.self_type.clone(), method, visit_impl_item_fn);
            }
        }
        collector.calls
    }

    fn noted(&mut self, name: String) {
        let enclosing = self.enclosing.last().cloned().unwrap_or_default();
        self.calls.entry(name).or_default().insert(enclosing);
    }

    fn within<'ast, T>(&mut self, enclosing: String, item: &'ast T, visit: fn(&mut Self, &'ast T)) {
        self.enclosing.push(enclosing);
        visit(self, item);
        self.enclosing.pop();
    }
}

impl<'ast> Visit<'ast> for CallCollector {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Expr::Path(path) = call.func.as_ref()
            && let Some(segment) = path.path.segments.last()
        {
            self.noted(segment.ident.to_string());
        }
        visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        self.noted(call.method.to_string());
        visit_expr_method_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        MacroArguments::new(mac).each(|argument| Visit::visit_expr(self, argument));
    }
}
