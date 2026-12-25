// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::baseline::baseline_reading::BaselineReading;
use crate::check::baseline::baseline_writing::BaselineWriting;
use crate::check::report::body_ranking::BodyRanking;
use crate::check::report::json_report::JsonReport;
use crate::check::report::text_report::TextReport;
use crate::command::configured_read::ConfiguredRead;
use crate::command::failure_text::FailureText;
use crate::command::invocation::Invocation;
use crate::command::mode::Mode;
use crate::command::outcome::Outcome;
use crate::failures::run_failure::RunFailure;
use crate::workspace::config::Config;
use crate::workspace::settings_store::SettingsStore;
use crate::workspace::workspace_reader::WorkspaceReader;
use octopus4rust::model::body::Body;
use octopus4rust::proposals::placement::Placement;
use octopus4rust::proposals::placement_limits::PlacementLimits;
use octopus4rust::verdict::baseline::Baseline;
use octopus4rust::verdict::judge::Judge;
use octopus4rust::verdict::recording::Recording;
use std::path::Path;

const FAILED: u8 = 1;
const PASSED: u8 = 0;
const REFUSED: u8 = 2;
const BASELINE: &str = "octopus4rust-baseline.json";

pub struct CheckRun {
    reader: WorkspaceReader,
    settings: Box<dyn SettingsStore>,
}

impl CheckRun {
    pub fn new(reader: WorkspaceReader, settings: Box<dyn SettingsStore>) -> Self {
        Self { reader, settings }
    }

    pub fn check(&self, invocation: &Invocation) -> Outcome {
        self.outcome(invocation).unwrap_or_else(|failure| Outcome {
            code: FAILED,
            text: FailureText::new(&failure).text(),
        })
    }

    fn outcome(&self, invocation: &Invocation) -> Result<Outcome, RunFailure> {
        let folder = invocation.manifest.parent().unwrap_or(Path::new(""));
        let configured =
            ConfiguredRead::new(&self.reader, self.settings.as_ref()).read(&invocation.manifest)?;
        let config = configured.config;
        let read = configured.workspace;
        let bodies = read.bodies;
        let placement = Placement::new(
            &read.files,
            PlacementLimits {
                files: config.max_files,
                subfolders: config.max_subfolders,
            },
        );
        if invocation.mode == Mode::WriteBaseline {
            return self.recorded(&folder.join(BASELINE), &bodies, &config, &placement);
        }
        let baseline =
            BaselineReading::new(self.settings.text(&folder.join(BASELINE))?).baseline()?;
        let judge = Judge::new(config.thresholds, &baseline);
        let ranked =
            BodyRanking::new(&bodies, &judge, &config.composition_roots, &placement).ranked();
        Ok(Outcome {
            code: match ranked.iter().any(|each| !each.refusals.is_empty()) {
                true => REFUSED,
                false => PASSED,
            },
            text: match invocation.json {
                true => JsonReport::new(&ranked).text(),
                false => TextReport::new(&ranked).text(),
            },
        })
    }

    fn recorded(
        &self,
        file: &Path,
        bodies: &[Body],
        config: &Config,
        placement: &Placement,
    ) -> Result<Outcome, RunFailure> {
        let unrecorded = Baseline::default();
        let judge = Judge::new(config.thresholds, &unrecorded);
        let recording = Recording::new(config.thresholds);
        let baseline = Baseline {
            bodies: BodyRanking::new(bodies, &judge, &config.composition_roots, placement)
                .ranked()
                .iter()
                .filter_map(|each| recording.recorded(each.body, &each.figures, each.root))
                .collect(),
        };
        self.settings
            .write(file, &BaselineWriting::new(&baseline).text())?;
        let recorded = match baseline.bodies.len() {
            1 => String::from("1 body recorded"),
            count => format!("{count} bodies recorded"),
        };
        Ok(Outcome {
            code: PASSED,
            text: format!("octopus4rust: baseline written, {recorded}\n"),
        })
    }
}
