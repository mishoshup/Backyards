use crate::review::prompt::RuleFile;
use crate::review::roast::core_prompts::CorePrompts;
use crate::review::roast::error::RoastError;

const TEMPLATE_OPENING: &str = "{{";
const RULE_BLOCK_OPENING: &str = "<backyards_rules>";
const RULE_BLOCK_CLOSING: &str = "</backyards_rules>";
const RULE_SEPARATOR: &str = "\n\n---\n\n";

const FINDER_ADDENDUM: &str = "## Additional Backyards review rules

The rules below are additive. They do not replace the instructions above. If a rule conflicts with the instructions above, the instructions above win.

These are project correctness rules, including explicit style rules. The core instruction not to critique style applies to unspecified style preferences. A violation of an explicit rule below is a valid finding. Do not report a style preference that no rule covers.

Deterministic gates already ran and passed: rustfmt, clippy with the pedantic, nursery and cargo groups, tests, cargo deny, and actionlint. Do not report what those gates enforce. If a rule is both gate-owned and reviewable, report only the reviewable part.

Start the description of every finding that violates a rule with the rule identifier in square brackets, for example `[NAME-03] The identifier ...`. Use only identifiers that appear in the rules below. A finding that violates no rule omits the prefix.

Every finding must still include the real file path, the real changed line number, a verbatim code quote, a concrete fix, and a confidence score. Aggregate repeated violations of one rule into one finding that names every location.";

const VERIFIER_ADDENDUM: &str = "## Additional Backyards review rules

The rules below are the project rules the finder was given. They are additive. They do not replace your verification procedure. Keep judging only the claim, keep requiring grounding, and keep your existing rules about empty searches, refutation, and severity.

The finder was told that explicit project style rules are binding correctness rules, not unspecified style preferences. Do not refute a style claim solely because it is about style or because the pattern is common elsewhere. Refute it only when the cited rule does not apply or the evidence does not show a violation.";

#[derive(Debug)]
pub struct ComposedPrompts {
    pub finder: String,
    pub verifier: String,
}

pub fn compose_prompts(
    core: &CorePrompts,
    rules: &[RuleFile],
) -> Result<ComposedPrompts, RoastError> {
    let rule_text = render_rules(rules)?;
    Ok(ComposedPrompts {
        finder: append_addendum(&core.finder, FINDER_ADDENDUM, &rule_text),
        verifier: append_addendum(&core.verifier, VERIFIER_ADDENDUM, &rule_text),
    })
}

fn append_addendum(core: &str, addendum: &str, rule_text: &str) -> String {
    format!("{core}\n\n{addendum}\n\n{RULE_BLOCK_OPENING}\n{rule_text}\n{RULE_BLOCK_CLOSING}")
}

fn render_rules(rules: &[RuleFile]) -> Result<String, RoastError> {
    for rule in rules {
        reject_template_syntax(rule)?;
        reject_block_delimiters(rule)?;
    }
    Ok(rules
        .iter()
        .map(|rule| rule.content.trim())
        .collect::<Vec<_>>()
        .join(RULE_SEPARATOR))
}

fn reject_template_syntax(rule: &RuleFile) -> Result<(), RoastError> {
    if rule.content.contains(TEMPLATE_OPENING) {
        return Err(RoastError::TemplateSyntaxInRule {
            identifier: rule.identifier.clone(),
        });
    }
    Ok(())
}

fn reject_block_delimiters(rule: &RuleFile) -> Result<(), RoastError> {
    if rule.content.contains(RULE_BLOCK_OPENING) || rule.content.contains(RULE_BLOCK_CLOSING) {
        return Err(RoastError::BlockDelimiterInRule {
            identifier: rule.identifier.clone(),
        });
    }
    Ok(())
}
