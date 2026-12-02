mod added_lines;
mod shards;
mod size_limit;
mod source;

pub(crate) use added_lines::AddedLines;
pub use added_lines::parse_added_lines;
pub use shards::split_diff_into_shards;
pub use size_limit::MAXIMUM_DIFF_BYTES;
pub use size_limit::reject_oversized_diff;
pub(crate) use source::read_local_diff;
pub(crate) use source::resolve_merge_base_commit;
