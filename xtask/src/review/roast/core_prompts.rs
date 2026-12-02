use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;

use sha2::Digest as _;
use sha2::Sha256;

use crate::report::GateError;
use crate::review::error::ReviewError;
use crate::review::roast::error::RoastError;
use crate::review::roast::pinned::FINDER_CORE;
use crate::review::roast::pinned::PinnedPrompt;
use crate::review::roast::pinned::ROAST_VERSION;
use crate::review::roast::pinned::VERIFIER_CORE;

const RAW_BASE_URL: &str = "https://raw.githubusercontent.com/bluesky-social/roast";
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30);
const MAXIMUM_PROMPT_BYTES: u64 = 256_000;
const CACHE_DIRECTORY_NAME: &str = ".cache/backyards-roast";

#[derive(Debug)]
pub struct CorePrompts {
    pub finder: String,
    pub verifier: String,
}

pub(crate) fn load_core_prompts() -> Result<CorePrompts, GateError> {
    let cache = prepare_cache_directory()?;
    Ok(CorePrompts {
        finder: load_pinned_prompt(&cache, FINDER_CORE)?,
        verifier: load_pinned_prompt(&cache, VERIFIER_CORE)?,
    })
}

fn prepare_cache_directory() -> Result<PathBuf, GateError> {
    let home =
        std::env::var("HOME").map_err(|error| ReviewError::unusable_environment("HOME", &error))?;
    let directory = Path::new(&home)
        .join(CACHE_DIRECTORY_NAME)
        .join(ROAST_VERSION);
    std::fs::create_dir_all(&directory).map_err(|source| GateError::WriteFile {
        path: directory.clone(),
        source,
    })?;
    Ok(directory)
}

fn load_pinned_prompt(cache: &Path, pinned: PinnedPrompt) -> Result<String, GateError> {
    let cached_path = cache.join(pinned.path.replace('/', "_"));
    if let Some(text) = read_matching_cache(&cached_path, pinned)? {
        return Ok(text);
    }
    let text = download_prompt(pinned)?;
    verify_digest(pinned, &text)?;
    std::fs::write(&cached_path, &text).map_err(|source| GateError::WriteFile {
        path: cached_path,
        source,
    })?;
    Ok(text)
}

fn read_matching_cache(
    cached_path: &Path,
    pinned: PinnedPrompt,
) -> Result<Option<String>, RoastError> {
    let text = match std::fs::read_to_string(cached_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(describe_cache_failure(cached_path, &error)),
    };
    Ok((digest_of(&text) == pinned.digest).then_some(text))
}

fn describe_cache_failure(cached_path: &Path, error: &std::io::Error) -> RoastError {
    RoastError::CacheUnavailable {
        reason: format!("{}: {error}", cached_path.display()),
    }
}

fn download_prompt(pinned: PinnedPrompt) -> Result<String, RoastError> {
    let url = format!("{RAW_BASE_URL}/{ROAST_VERSION}/{}", pinned.path);
    let fail = |reason: String| RoastError::PromptDownload {
        path: pinned.path.to_owned(),
        reason,
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(DOWNLOAD_TIMEOUT))
        .build()
        .into();
    agent
        .get(&url)
        .call()
        .map_err(|source| fail(source.to_string()))?
        .into_body()
        .with_config()
        .limit(MAXIMUM_PROMPT_BYTES)
        .read_to_string()
        .map_err(|source| fail(source.to_string()))
}

fn verify_digest(pinned: PinnedPrompt, text: &str) -> Result<(), RoastError> {
    let actual = digest_of(text);
    if actual == pinned.digest {
        return Ok(());
    }
    Err(RoastError::PromptDigestMismatch {
        path: pinned.path.to_owned(),
        expected: pinned.digest.to_owned(),
        actual,
    })
}

fn digest_of(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}
