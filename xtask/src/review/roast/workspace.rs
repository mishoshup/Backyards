use std::os::unix::fs::DirBuilderExt as _;
use std::path::Path;
use std::path::PathBuf;

use crate::report::GateError;
use crate::review::prompt_file::build_unique_temporary_path;
use crate::review::prompt_file::write_private_file;
use crate::review::removal::report_removal_result;
use crate::review::roast::pinned::API_KEY_VARIABLE;
use crate::review::roast::prompts::ComposedPrompts;

const DIRECTORY_MODE: u32 = 0o700;
const MAXIMUM_OUTPUT_TOKENS: u32 = 65_536;
const ROAST_CONFIG_VERSION: u32 = 1;
const CONFIDENCE_FLOOR: f64 = 0.65;

#[derive(Debug, Clone)]
pub(crate) struct RoastSettings {
    pub endpoint: String,
    pub model: String,
}

pub(crate) struct RoastWorkspace {
    directory: PathBuf,
    is_removed: bool,
}

impl RoastWorkspace {
    pub(crate) fn create(
        prompts: &ComposedPrompts,
        settings: &RoastSettings,
    ) -> Result<Self, GateError> {
        let directory = build_unique_directory();
        create_private_directory(&directory)?;
        let workspace = Self {
            directory,
            is_removed: false,
        };
        workspace.write_files(prompts, settings)?;
        Ok(workspace)
    }

    #[must_use]
    pub(crate) fn config_path(&self) -> PathBuf {
        self.directory.join("config.yaml")
    }

    pub(crate) fn remove(mut self) -> Result<(), GateError> {
        std::fs::remove_dir_all(&self.directory).map_err(|source| GateError::RemoveFile {
            path: self.directory.clone(),
            source,
        })?;
        self.is_removed = true;
        Ok(())
    }

    fn write_files(
        &self,
        prompts: &ComposedPrompts,
        settings: &RoastSettings,
    ) -> Result<(), GateError> {
        let finder_path = self.directory.join("finder.md");
        let verifier_path = self.directory.join("verifier.md");
        write_file(&finder_path, &prompts.finder)?;
        write_file(&verifier_path, &prompts.verifier)?;
        let config = render_config(settings, (&finder_path, &verifier_path));
        write_file(&self.config_path(), &config)
    }
}

impl Drop for RoastWorkspace {
    fn drop(&mut self) {
        if !self.is_removed {
            report_removal_failure(&self.directory);
        }
    }
}

fn report_removal_failure(directory: &Path) {
    report_removal_result(directory, std::fs::remove_dir_all(directory));
}

fn write_file(path: &Path, content: &str) -> Result<(), GateError> {
    write_private_file(path, content).map_err(|source| GateError::WriteFile {
        path: path.to_path_buf(),
        source,
    })
}

fn create_private_directory(directory: &Path) -> Result<(), GateError> {
    std::fs::DirBuilder::new()
        .mode(DIRECTORY_MODE)
        .create(directory)
        .map_err(|source| GateError::WriteFile {
            path: directory.to_path_buf(),
            source,
        })
}

fn build_unique_directory() -> PathBuf {
    build_unique_temporary_path("backyards-roast", "")
}

fn render_config(settings: &RoastSettings, prompt_paths: (&Path, &Path)) -> String {
    let (finder_path, verifier_path) = prompt_paths;
    format!(
        "version: {ROAST_CONFIG_VERSION}
inference_profiles:
  review:
    endpoint: {endpoint}
    protocol: chat
    model: {model}
    api_key_env: {API_KEY_VARIABLE}
    max_output_tokens: {MAXIMUM_OUTPUT_TOKENS}
roles:
  finder:
    profile: review
  verifier:
    profile: review
prompts:
  finder_code: {finder}
  verifier: {verifier}
review:
  confidence_floor: {CONFIDENCE_FLOOR}
",
        endpoint = quote_as_yaml_double_quoted_scalar(&settings.endpoint),
        model = quote_as_yaml_double_quoted_scalar(&settings.model),
        finder = quote_as_yaml_double_quoted_scalar(&finder_path.display().to_string()),
        verifier = quote_as_yaml_double_quoted_scalar(&verifier_path.display().to_string()),
    )
}

fn quote_as_yaml_double_quoted_scalar(value: &str) -> String {
    serde_json::Value::String(value.to_owned()).to_string()
}
