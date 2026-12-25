// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::sources::macro_arguments::MacroArguments;
use crate::reading::walking::chains::chain_resolver::ChainResolver;
use crate::reading::walking::chains::pattern_binding::PatternBinding;
use crate::reading::walking::steps::step::Step;
use crate::reading::walking::steps::step_run::StepRun;
use std::collections::BTreeMap;
use std::mem::replace;
use std::mem::take;
use syn::Block;
use syn::Expr;
use syn::ExprAsync;
use syn::ExprCall;
use syn::ExprClosure;
use syn::ExprForLoop;
use syn::ExprIf;
use syn::ExprLet;
use syn::ExprLoop;
use syn::ExprMatch;
use syn::ExprMethodCall;
use syn::ExprReturn;
use syn::ExprWhile;
use syn::Item;
use syn::Local;
use syn::Macro;
use syn::visit::Visit;
use syn::visit::visit_block;
use syn::visit::visit_expr_async;
use syn::visit::visit_expr_call;
use syn::visit::visit_expr_closure;
use syn::visit::visit_expr_for_loop;
use syn::visit::visit_expr_loop;
use syn::visit::visit_expr_return;
use syn::visit::visit_expr_while;

pub struct StepWalker {
    scope: BTreeMap<String, Vec<String>>,
    exits_held: usize,
    current: StepRun,
}

impl StepWalker {
    pub fn new(scope: BTreeMap<String, Vec<String>>) -> Self {
        Self {
            scope,
            exits_held: 0,
            current: StepRun::default(),
        }
    }

    pub fn walk(self, block: &Block) -> StepRun {
        let mut walker = self;
        visit_block(&mut walker, block);
        walker.current
    }

    fn branch(
        &mut self,
        scope: BTreeMap<String, Vec<String>>,
        visit: impl FnOnce(&mut Self),
    ) -> StepRun {
        let from = self.current.steps.len();
        let outer_run = take(&mut self.current);
        let outer_scope = replace(&mut self.scope, scope);
        visit(self);
        self.scope = outer_scope;
        StepRun {
            from,
            ..replace(&mut self.current, outer_run)
        }
    }

    fn holding<'ast, T>(&mut self, item: &'ast T, visit: fn(&mut Self, &'ast T)) {
        self.exits_held += 1;
        visit(self, item);
        self.exits_held -= 1;
    }
}

impl<'ast> Visit<'ast> for StepWalker {
    fn visit_expr_async(&mut self, expr: &'ast ExprAsync) {
        self.holding(expr, visit_expr_async);
    }

    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Expr::Path(path) = call.func.as_ref() {
            self.current.steps.push(Step::Call {
                segments: path
                    .path
                    .segments
                    .iter()
                    .map(|segment| segment.ident.to_string())
                    .collect(),
                arguments: ChainResolver::new(&self.scope).arguments(&call.args),
            });
        }
        visit_expr_call(self, call);
    }

    fn visit_expr_closure(&mut self, expr: &'ast ExprClosure) {
        self.holding(expr, visit_expr_closure);
    }

    fn visit_expr_for_loop(&mut self, expr: &'ast ExprForLoop) {
        self.holding(expr, visit_expr_for_loop);
    }

    fn visit_expr_if(&mut self, expr: &'ast ExprIf) {
        let outer = self.scope.clone();
        self.visit_expr(&expr.cond);
        let inner = replace(&mut self.scope, outer.clone());
        let then = self.branch(inner, |walker| walker.visit_block(&expr.then_branch));
        let otherwise = match &expr.else_branch {
            Some((_, otherwise)) => self.branch(outer, |walker| walker.visit_expr(otherwise)),
            None => self.branch(outer, |_| {}),
        };
        self.current.branches.push(vec![then, otherwise]);
    }

    fn visit_expr_let(&mut self, expr: &'ast ExprLet) {
        self.visit_expr(&expr.expr);
        let chain = ChainResolver::new(&self.scope).chain(&expr.expr);
        self.scope
            .extend(PatternBinding::new(&expr.pat).bindings(chain));
    }

    fn visit_expr_loop(&mut self, expr: &'ast ExprLoop) {
        self.holding(expr, visit_expr_loop);
    }

    fn visit_expr_match(&mut self, expr: &'ast ExprMatch) {
        self.visit_expr(&expr.expr);
        let runs: Vec<StepRun> = expr
            .arms
            .iter()
            .map(|arm| {
                let scope = self.scope.clone();
                self.branch(scope, |walker| {
                    walker.visit_pat(&arm.pat);
                    walker.visit_expr(&arm.body);
                })
            })
            .collect();
        self.current
            .branches
            .extend((!runs.is_empty()).then_some(runs));
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let receiver = ChainResolver::new(&self.scope).chain(&call.receiver);
        if receiver.is_none() {
            self.visit_expr(&call.receiver);
        }
        self.current.steps.push(Step::Method {
            receiver,
            method: call.method.to_string(),
            arguments: ChainResolver::new(&self.scope).arguments(&call.args),
        });
        call.args
            .iter()
            .for_each(|argument| self.visit_expr(argument));
    }

    fn visit_expr_return(&mut self, expr: &'ast ExprReturn) {
        visit_expr_return(self, expr);
        self.current.exited |= self.exits_held == 0;
    }

    fn visit_expr_while(&mut self, expr: &'ast ExprWhile) {
        self.holding(expr, visit_expr_while);
    }

    fn visit_item(&mut self, _item: &'ast Item) {}

    fn visit_local(&mut self, local: &'ast Local) {
        let Some(init) = &local.init else {
            return;
        };
        self.visit_expr(&init.expr);
        let chain = ChainResolver::new(&self.scope).chain(&init.expr);
        self.scope
            .extend(PatternBinding::new(&local.pat).bindings(chain));
        if let Some((_, diverge)) = &init.diverge {
            let scope = self.scope.clone();
            let otherwise = self.branch(scope.clone(), |walker| walker.visit_expr(diverge));
            let going_on = self.branch(scope, |_| {});
            self.current.branches.push(vec![otherwise, going_on]);
        }
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        MacroArguments::new(mac).each(|argument| Visit::visit_expr(self, argument));
    }
}
