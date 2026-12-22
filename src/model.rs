use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const THRESHOLD: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mistake {
    pub id: String,
    pub timestamp: String,
    pub tag: String,
    pub summary: String,
    pub source: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub tag: String,
    pub description: String,
    pub enforced_by: String,
    pub created_at: String,
}

pub fn has_rule_for_tag(rules: &[Rule], tag: &str) -> bool {
    rules.iter().any(|rule| rule.tag == tag)
}

pub fn should_prompt(count: usize, has_rule: bool) -> bool {
    !has_rule && count >= THRESHOLD
}

pub fn tag_counts(mistakes: &[Mistake]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for mistake in mistakes {
        *counts.entry(mistake.tag.clone()).or_insert(0) += 1;
    }
    counts
}

pub fn uncovered_tags(mistakes: &[Mistake], rules: &[Rule]) -> Vec<(String, usize)> {
    tag_counts(mistakes)
        .into_iter()
        .filter(|(tag, _)| !has_rule_for_tag(rules, tag))
        .collect()
}

pub fn uncovered_tags_at_threshold(mistakes: &[Mistake], rules: &[Rule]) -> Vec<(String, usize)> {
    uncovered_tags(mistakes, rules)
        .into_iter()
        .filter(|(_, count)| *count >= THRESHOLD)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mistake(tag: &str) -> Mistake {
        Mistake {
            id: format!("id-{tag}"),
            timestamp: "2026-01-01T00:00:00.000Z".to_string(),
            tag: tag.to_string(),
            summary: "summary".to_string(),
            source: None,
        }
    }

    fn rule(tag: &str) -> Rule {
        Rule {
            id: format!("rule-{tag}"),
            tag: tag.to_string(),
            description: "description".to_string(),
            enforced_by: "tests/check.rs".to_string(),
            created_at: "2026-01-01T00:00:00.000Z".to_string(),
        }
    }

    #[test]
    fn prompts_at_two_occurrences_only_when_uncovered() {
        assert!(!should_prompt(0, false));
        assert!(!should_prompt(1, false));
        assert!(should_prompt(2, false));
        assert!(should_prompt(3, false));
        assert!(!should_prompt(2, true));
        assert!(!should_prompt(10, true));
    }

    #[test]
    fn check_and_list_ignore_covered_tags() {
        let mistakes = vec![
            mistake("covered"),
            mistake("covered"),
            mistake("covered"),
            mistake("uncovered-once"),
            mistake("uncovered-repeated"),
            mistake("uncovered-repeated"),
        ];
        let rules = vec![rule("covered")];

        assert_eq!(
            uncovered_tags_at_threshold(&mistakes, &rules),
            vec![("uncovered-repeated".to_string(), 2)]
        );
        assert_eq!(
            uncovered_tags(&mistakes, &rules),
            vec![
                ("uncovered-once".to_string(), 1),
                ("uncovered-repeated".to_string(), 2),
            ]
        );
    }
}
