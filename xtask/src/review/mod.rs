mod cli;
mod diff;
mod error;
mod local;
mod mode;
mod model;
mod pipeline;
mod post;
mod prompt;
mod prompt_file;
mod removal;
mod roast;
mod runner;
mod worker;

pub use cli::{ReviewTask, run_review_task};
pub use diff::{
    MAXIMUM_DIFF_BYTES, parse_added_lines, reject_oversized_diff, split_diff_into_shards,
};
pub use error::ReviewError;
pub use mode::{ALL_REVIEWER_MODES, ReviewerMode};
pub use model::{Confidence, Violation};
pub use pipeline::ReviewContext;
pub use post::{ValidationOutcome, validate_violations};
pub use prompt::{
    RuleFile, build_rule_checklist, build_system_prompt, build_user_prompt,
    collect_allowed_rule_identifiers, load_reviewer_instructions, load_rule_files,
};
pub use roast::{CorePrompts, RoastError, compose_prompts, parse_roast_violations};
