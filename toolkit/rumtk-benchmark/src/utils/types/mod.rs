/*
 *     rumtk attempts to implement HL7 and medical protocols for interoperability in medicine.
 *     This toolkit aims to be reliable, simple, performant, and standards compliant.
 *     Copyright (C) 2026  Luis M. Santos, M.D. <lsantos@medicalmasses.com>
 *     Copyright (C) 2026  MedicalMasses L.L.C. <contact@medicalmasses.com>
 *
 *     This program is free software: you can redistribute it and/or modify
 *     it under the terms of the GNU General Public License as published by
 *     the Free Software Foundation, either version 3 of the License, or
 *     (at your option) any later version.
 *
 *     This program is distributed in the hope that it will be useful,
 *     but WITHOUT ANY WARRANTY; without even the implied warranty of
 *     MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 *     GNU General Public License for more details.
 *
 *     You should have received a copy of the GNU General Public License
 *     along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */
use rumtk_web::rumtk_core::buffers::*;
use rumtk_web::rumtk_core::serde::{RUMDeJson, RUMSerJson};
use rumtk_web::RUMWebTemplate;
use std::convert::TryFrom;
use std::fmt::Debug;

mod meta;
mod basic_report;
mod flamegraph;
mod cpu_report;

use crate::utils::types::basic_report::BasicBenchmarkReport;
use crate::utils::types::cpu_report::CPUBenchmarkReport;
use crate::utils::types::flamegraph::FlamegraphBenchmarkVisualizer;
pub use meta::*;

type ReportRawResults<'a> = (MetaData, &'a RUMBuffer, &'a RUMBuffer, &'a RUMBuffer, &'a RUMBuffer, &'a RUMBuffer);

#[derive(Default, Debug, RUMDeJson, RUMSerJson, RUMWebTemplate)]
#[template(
    source = "
        <details>
            <summary><strong>META</strong></summary>
            {{meta|safe}}
        </details>

        <details open>
            <summary><strong>BASIC</strong></summary>
            {{report|safe}}
            {{visualization|safe}}
        </details>

        <details>
            <summary><strong>CPU</strong></summary>
            {{cpu_summary|safe}}
            {{cpu_performance|safe}}
        </details>

        <details>
            <summary><strong>CACHE</strong></summary>
            {{cpu_cache_details|safe}}
        </details>
    ",
    ext = "html"
)]
pub struct BenchmarkReport {
    pub meta: BenchmarkMeta,
    pub report: BasicBenchmarkReport,
    pub visualization: FlamegraphBenchmarkVisualizer,
    pub cpu_summary: CPUBenchmarkReport,
    pub cpu_performance: CPUBenchmarkReport,
    pub cpu_cache_details: CPUBenchmarkReport,
}

impl<'a> TryFrom<ReportRawResults<'a>> for BenchmarkReport {
    type Error = RUMError;
    fn try_from(data: ReportRawResults) -> Result<Self, Self::Error>
    {
        let (cpu_info, raw_report, raw_visualization, cpu_summary, cpu_performance, cpu_cache_details) = data;
        let meta = BenchmarkMeta::try_from(cpu_info)?;
        let report = BasicBenchmarkReport::try_from(raw_report)?;
        let visualization = FlamegraphBenchmarkVisualizer::try_from(raw_visualization)?;
        let cpu_summary = CPUBenchmarkReport::try_from(cpu_summary)?;
        let cpu_performance = CPUBenchmarkReport::try_from(cpu_performance)?;
        let cpu_cache_details = CPUBenchmarkReport::try_from(cpu_cache_details)?;
        Ok(Self {
            meta,
            report,
            visualization,
            cpu_summary,
            cpu_performance,
            cpu_cache_details
        })
    }
}
