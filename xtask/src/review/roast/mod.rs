mod core_prompts;
mod error;
mod findings;
mod invocation;
mod pinned;
mod prompts;
mod rule_check;
mod workspace;

pub use core_prompts::CorePrompts;
pub use error::RoastError;
pub use findings::parse_roast_violations;
pub(crate) use invocation::RoastOptions;
pub(crate) use invocation::run_roast_review;
pub use prompts::compose_prompts;
