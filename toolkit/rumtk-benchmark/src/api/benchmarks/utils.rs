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
use rumtk_web::rumtk_core::base::{RUMResult, RUMVec};
use rumtk_web::rumtk_core::buffers::constants::*;
use rumtk_web::rumtk_core::buffers::new_random_string_set;
use rumtk_web::rumtk_core::buffers::*;
use rumtk_web::rumtk_core::pipelines::pipeline_types::RUMCommandLine;
use rumtk_web::rumtk_core::strings::{rumtk_format, string_format, RUMString};
use rumtk_web::rumtk_core::{rumtk_pipeline_patch_args, rumtk_pipeline_run_async};
use rumtk_web::{rumtk_web_get_pipelines, SharedAppState, TextMap};

use rumtk_web::rumtk_core::dependencies::clap::builder::TypedValueParser;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use tempfile::{tempdir, NamedTempFile, TempDir};

pub const FILE_SIZE_KB: usize = 1024;
pub const FILE_SIZE_MB: usize = 1024 * 1024;

pub type RUMPipelineRuns = Vec<RUMCommandLine>;
pub type RUMPerfReport<'a> = (RUMBuffer, &'a mut NamedTempFile);

pub struct TempData {
    pub temp_dir: TempDir,
    pub test_files: Vec<NamedTempFile>,
    pub perf_files: Vec<NamedTempFile>,
}

impl TempData {
    pub fn get_test_file_sizes<const SIZE: usize>(&self) -> RUMResult<Vec<f32>> {
        let mut sizes = Vec::<f32>::with_capacity(self.test_files.len());

        for file in &self.test_files {
            let new_size = match fs::metadata(file.path().to_str().unwrap()) {
                Ok(metadata) => metadata.len() as f32 / SIZE as f32,
                Err(e) => return rumtk_error!("Maybe a temp file is unexpectedly missing??? => {}",e),
            };
            sizes.push(new_size);
        }

        Ok(sizes)
    }

    pub fn new_test_file(&mut self) -> RUMResult<&mut NamedTempFile> {
        let temp_file = match NamedTempFile::new_in(&self.temp_dir) {
            Ok(temp_file) => temp_file,
            Err(e) => return rumtk_error!("Failed to create temporary test file because => {}",e)
        };
        self.test_files.push(temp_file);
        Ok(self.test_files.last_mut().unwrap())
    }

    pub fn new_perf_file(&mut self) -> RUMResult<&mut NamedTempFile> {
        let temp_file = match NamedTempFile::new_in(&self.temp_dir) {
            Ok(temp_file) => temp_file,
            Err(e) => return rumtk_error!("Failed to create temporary perf file because => {}",e)
        };
        self.perf_files.push(temp_file);
        Ok(self.perf_files.last_mut().unwrap())
    }
}

pub fn read_temp_buffer(temp_file: &mut NamedTempFile) -> RUMResult<RUMBuffer> {
    let mut data = RUMVec::<u8>::new();

    match temp_file.seek(SeekFrom::Start(0)) {
        Ok(_) => (),
        Err(e) => return rumtk_error!("Failed to seek to start of temp file: {}",e),
    };

    match temp_file.read_to_end(&mut data) {
        Ok(s) => s,
        Err(e) => return rumtk_error!("Failed to read temp file contents => {}",e),
    };

    Ok(RUMBuffer::from(data.as_slice()))
}

pub fn generate_data(template: &str, buffer: &RUMVec<RUMString>, item_pattern: &str) -> RUMString {
    let mut lines: RUMVec<RUMString> = RUMVec::with_capacity(buffer.len());

    for i in 0..buffer.len() {
        let item = buffer.get(i).unwrap();
        lines.push(string_format(item_pattern,
                                 &[
                                     ("{line}", item),
                                     ("{line_number}", i.to_string().as_str())
                                 ]
        ));
    }

    let data = lines.join("\r");

    template.replace("{data}", data.as_str()).to_string()
}

pub fn generate_test_run_data(settings: &TextMap) -> RUMString {
    // Generate the data.
    let random_data = new_random_string_set::<DEFAULT_BUFFER_CHUNK_SIZE>(DEFAULT_BUFFER_ITEM_COUNT * 2);
    let template = match settings.get("template") {
        Some(template) => template,
        None => &RUMString::default(),
    };
    let line_pattern = match settings.get("line_pattern") {
        Some(line_pattern) => line_pattern,
        None => &RUMString::default(),
    };
    generate_data(template.as_str(), &random_data, line_pattern.as_str())
}

pub fn generate_temp_test_run_data<'a>(profile: &'a str, temp_file: &'a mut NamedTempFile, state: &'a SharedAppState) -> RUMResult<&'a NamedTempFile> {
    let settings = get_template_settings(profile, state);

    // Extract settings.
    let binding = RUMString::default();
    let template = match settings.get("template"){
        Some(template) => template,
        None => &binding,
    };;
    let line_pattern = match settings.get("line_pattern"){
        Some(line_pattern) => line_pattern,
        None => &binding,
    };
    let target_size = match settings.get("target_size"){
        Some(target_size) => target_size,
        None => &binding,
    }.parse::<usize>().unwrap_or_default();
    let range = match settings.get("range"){
        Some(range) => range,
        None => &binding,
    }.parse::<bool>().unwrap_or_default();

    // Generate data
    let random_data = new_random_string_set::<DEFAULT_BUFFER_CHUNK_SIZE>(DEFAULT_BUFFER_ITEM_COUNT * target_size);
    let data = generate_data(template.as_str(), &random_data, line_pattern.as_str());

    match temp_file.as_file().write(data.as_bytes()) {
        Ok(_) => (),
        Err(e) => return rumtk_error!("Failed to write temporary file because => {}",e)
    };

    Ok(temp_file)
}

pub fn generate_test_run(pipeline: &RUMCommandLine, template_profile: &str, temp_file: &mut NamedTempFile, state: &SharedAppState) -> RUMResult<RUMCommandLine> {
    let mut new_pipeline = pipeline.clone();
    let temp_file = generate_temp_test_run_data(template_profile, temp_file, state)?;
    rumtk_pipeline_patch_args!(&mut new_pipeline, &[("{test_file}", temp_file.path().to_str().unwrap())]);

    Ok(new_pipeline)
}

pub fn get_template_settings(profile: &str, state: &SharedAppState) -> TextMap {
    match rumtk_web_get_pipelines!(state).get_template(profile) {
        Some(settings) => settings.clone(),
        None => TextMap::new()
    }
}

pub fn generate_test_runs(pipeline_category: &str, pipeline_name: &str, template_profile: &str, state: &SharedAppState, count: usize, temp: &mut TempData) -> RUMResult<RUMPipelineRuns> {
    let mut pipeline_runs = RUMPipelineRuns::with_capacity(count);
    let pipeline = rumtk_web_get_pipelines!(state).get_pipeline(pipeline_category, pipeline_name);

    // Generate a series of pipelines ready for testing.
    for i in 0..count {
        let new_pipeline = generate_test_run(&pipeline, template_profile, temp.new_test_file()?, state);
        pipeline_runs.push(new_pipeline?);
    }

    Ok(pipeline_runs)
}

pub fn generate_temp_dir() -> RUMResult<TempData> {
    match tempdir() {
        Ok(dir) => Ok(TempData {
            temp_dir: dir,
            test_files: vec![],
            perf_files: vec![]
        }),
        Err(e) => rumtk_error!("Failed to create temporary directory because => {}",e)
    }
}

pub async fn run_hyperfine(profile: &str, template_profile: &str, state: &SharedAppState, temp_data: &mut TempData) -> RUMResult<RUMBuffer> {
    let mut pipeline_runs = generate_test_runs("basic", "hyperfine", template_profile, &state, 1, temp_data)?;
    let mut pipeline = pipeline_runs.first_mut().unwrap();
    let target = rumtk_web_get_pipelines!(state).get_target(profile);
    rumtk_pipeline_patch_args!(&mut pipeline, &[
        ("{target}", &target)
    ]);

    // Execute the pipeline
    Ok(rumtk_pipeline_run_async!(pipeline).await?)
}

pub async fn run_perf<'a>(command: &str, target: &str, template_profile: &str, state: &SharedAppState, temp_data: &'a mut TempData) -> RUMResult<RUMPerfReport<'a>> {
    let perf = rumtk_web_get_pipelines!(state).get_pipeline("perf", command);
    let mut run = generate_test_run(&perf, template_profile, temp_data.new_perf_file()?, state)?;
    let mut perfdata = temp_data.new_perf_file()?;

    rumtk_pipeline_patch_args!(&mut run, &[
        ("{target}", &target),
        ("{perfdata}", &perfdata.path().to_str().unwrap_or_default())
    ]);

    // Execute the pipeline
    let results = rumtk_pipeline_run_async!(&run).await?;

    Ok((results, perfdata))
}

pub async fn run_perf_stat(profile: &str, command: &str, template_profile: &str, state: &SharedAppState, temp_data: &mut TempData) -> RUMResult<RUMBuffer> {
    let target = rumtk_web_get_pipelines!(state).get_target(profile);
    let (report, mut perfdata) = run_perf(command, &target, template_profile, &state, temp_data).await?;

    read_temp_buffer(&mut perfdata)
}

pub async fn run_pipe(
    category: &str,
    command: &str,
    target: &str,
    perfdata: &NamedTempFile,
    state: &SharedAppState
) -> RUMResult<RUMBuffer>
{
    let mut report_pipeline = rumtk_web_get_pipelines!(state).get_pipeline(category, command);

    rumtk_pipeline_patch_args!(&mut report_pipeline, &[
        ("{target}", &target),
        ("{perfdata}", &perfdata.path().to_str().unwrap_or_default())
    ]);

    // Execute the pipeline
    let vis_data = rumtk_pipeline_run_async!(&report_pipeline).await?;
    Ok(vis_data)
}

pub async fn run_perf_vis(
    visualizer: &str,
    target: &str,
    perfdata: &NamedTempFile,
    state: &SharedAppState
) -> RUMResult<RUMBuffer>
{
    run_pipe("visualizers", visualizer, target, perfdata, &state).await
}

pub async fn run_cpu_info(profile: &str, template_profile: &str, state: &SharedAppState, temp_data: &mut TempData) -> RUMResult<(RUMBuffer, RUMBuffer, RUMBuffer)> {
    let command_cpu = "cpu_info";
    let command_metrics_hw = "cpu_hw_metrics";
    let command_metrics_cache = "cpu_cache_metrics";
    let target = rumtk_web_get_pipelines!(state).get_target(profile);

    let (report, mut perfdata) = run_perf(command_cpu, &target, template_profile, &state, temp_data).await?;
    let cpu_info = run_perf_vis(command_cpu, "", &perfdata, &state).await?;

    let report_metrics_hw = run_pipe("info", command_metrics_hw, "", &perfdata, &state).await?;

    let report_metrics_cache = run_pipe("info", command_metrics_cache, "", &perfdata, &state).await?;

    Ok((cpu_info, report_metrics_hw, report_metrics_cache))
}

pub async fn run_perf_report(profile: &str, command: &str, template_profile: &str, state: &SharedAppState, temp_data: &mut TempData) -> RUMResult<RUMBuffer> {
    let target = rumtk_web_get_pipelines!(state).get_target(profile);
    let (report, mut perfdata) = run_perf(command, &target, template_profile, &state, temp_data).await?;
    run_perf_vis("perf", "", &perfdata, &state).await
}

pub async fn run_flamegraph(profile: &str, template_profile: &str, state: &SharedAppState, temp_data: &mut TempData) -> RUMResult<RUMBuffer> {
    let target = rumtk_web_get_pipelines!(state).get_target(profile);
    let (report, mut perfdata) = run_perf("perf", &target, template_profile, &state, temp_data).await?;
    run_perf_vis("flamegraph", &target, &perfdata, &state).await
}

