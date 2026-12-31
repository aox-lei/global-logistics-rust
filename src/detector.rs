// Adapted from erikwang2013/global-logistics v2.0.5, src/Detector.php.
// Copyright (c) 2026 erikwang2013. MIT License. See LICENSE and NOTICE.md.

use crate::rules::{Kind, Rule, RULES};
use crate::{Carrier, Channel, Detection, MatchStatus};
use regex::RegexSet;
use std::sync::LazyLock;

static PATTERNS: LazyLock<RegexSet> = LazyLock::new(|| {
    RegexSet::new(RULES.iter().map(|rule| rule.pattern)).expect("invalid built-in tracking rule")
});

/// 仅返回国内候选。若还匹配国际服务，即使国内仅有一个候选也不会建议自动填写。
pub fn detect_domestic(tracking_number: &str) -> Detection {
    detect(tracking_number, Some(Channel::Domestic))
}

/// 返回国内和国际候选。忽略首尾空白和 ASCII 字母大小写，保留前导零。
pub fn detect_global(tracking_number: &str) -> Detection {
    detect(tracking_number, None)
}

fn detect(input: &str, channel: Option<Channel>) -> Detection {
    let number = input.trim().to_ascii_uppercase();
    let matches = PATTERNS.matches(&number);
    // RegexSet 按规则索引递增返回，保留上游的首选顺序。
    let rules = matches.iter().map(|i| &RULES[i]);
    classify(rules, channel)
}

fn classify<'a>(rules: impl Iterator<Item = &'a Rule>, channel: Option<Channel>) -> Detection {
    let mut candidates: Vec<Carrier> = Vec::new();
    let mut has_prefix = false;
    let mut outside_scope = false;
    for rule in rules {
        let carrier = rule.carrier;
        if channel.is_some_and(|scope| scope != carrier.channel) {
            outside_scope = true;
            continue;
        }
        has_prefix |= rule.kind == Kind::Prefix;
        if !candidates
            .iter()
            .any(|candidate| candidate.code == carrier.code)
        {
            candidates.push(carrier);
        }
    }

    let status = match candidates.len() {
        0 => MatchStatus::Unknown,
        1 if has_prefix && !outside_scope => MatchStatus::Exact,
        1 => MatchStatus::Possible,
        _ => MatchStatus::Ambiguous,
    };
    Detection { status, candidates }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_rules_for_one_code_keep_the_first_position() {
        let dhl: Vec<_> = RULES.iter().filter(|r| r.carrier.code == "dhl").collect();
        let ups = RULES.iter().find(|r| r.carrier.code == "ups").unwrap();
        let result = classify([dhl[0], ups, dhl[1]].into_iter(), None);
        assert_eq!(result.candidates, [dhl[0].carrier, ups.carrier]);
        assert_eq!(result.status, MatchStatus::Ambiguous);
    }
}
