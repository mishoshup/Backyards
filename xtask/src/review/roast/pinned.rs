pub(crate) const ROAST_VERSION: &str = "v1.5.3";
pub(crate) const ROAST_PROGRAM: &str = "roast";
pub(crate) const API_KEY_VARIABLE: &str = "REVIEW_API_KEY";

#[derive(Debug, Clone, Copy)]
pub(crate) struct PinnedPrompt {
    pub path: &'static str,
    pub digest: &'static str,
}

pub(crate) const FINDER_CORE: PinnedPrompt = PinnedPrompt {
    path: "internal/prompts/templates/finder_core.tmpl",
    digest: "da4ee336853691002d3d7fe89aa2e1a42149721d0412e4cc91ef4346c88f90d9",
};

pub(crate) const VERIFIER_CORE: PinnedPrompt = PinnedPrompt {
    path: "internal/prompts/templates/verifier_system.tmpl",
    digest: "0cccdef5cc0775ea6bcec57d951d9c04748f29bf0e3f68262b79bc984e662c36",
};
