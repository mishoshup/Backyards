use crate::review::RuleFile;
use crate::review::post::DropReason;
use crate::review::post::DroppedFinding;
use crate::review::post::ValidationOutcome;
use crate::review::prompt::collect_allowed_rule_identifiers;
use crate::review::roast::findings::UNSPECIFIED_RULE_IDENTIFIER;

pub(crate) fn drop_invented_rule_identifiers(
    outcome: ValidationOutcome,
    rules: &[RuleFile],
) -> ValidationOutcome {
    let allowed = collect_allowed_rule_identifiers(rules);
    let mut checked = ValidationOutcome {
        accepted: Vec::new(),
        dropped: outcome.dropped,
    };
    for violation in outcome.accepted {
        let is_known = violation.rule_identifier == UNSPECIFIED_RULE_IDENTIFIER
            || allowed.contains(violation.rule_identifier.as_str());
        if is_known {
            checked.accepted.push(violation);
        } else {
            checked.dropped.push(DroppedFinding {
                violation,
                reason: DropReason::UnknownRuleIdentifier,
            });
        }
    }
    checked
}
