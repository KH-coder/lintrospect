use std::path::Path;

use anyhow::{bail, Result};
use chrono::{SecondsFormat, Utc};

use crate::guard::validate_enforced_by;
use crate::model::{
    has_rule_for_tag, should_prompt, uncovered_tags, uncovered_tags_at_threshold, Mistake, Rule,
};
use crate::store::Store;

pub fn log(store: &Store, tag: &str, summary: &str, source: Option<&str>) -> Result<()> {
    require_non_empty("tag", tag)?;
    require_non_empty("summary", summary)?;

    let existing = store.load_mistakes()?;
    let rules = store.load_rules()?;

    let now = Utc::now();
    let timestamp = now.to_rfc3339_opts(SecondsFormat::Millis, true);
    let mistake = Mistake {
        id: format!("m-{:04}-{}", existing.len() + 1, now.timestamp_millis()),
        timestamp,
        tag: tag.to_owned(),
        summary: summary.to_owned(),
        source: source.map(str::to_owned),
    };

    store.append_mistake(&mistake)?;

    let count = existing.iter().filter(|item| item.tag == tag).count() + 1;
    if should_prompt(count, has_rule_for_tag(&rules, tag)) {
        print_prompt(tag, count);
    }

    Ok(())
}

pub fn check(store: &Store) -> Result<u8> {
    let mistakes = store.load_mistakes()?;
    let rules = store.load_rules()?;
    let uncovered = uncovered_tags_at_threshold(&mistakes, &rules);
    if uncovered.is_empty() {
        return Ok(0);
    }

    for (tag, count) in &uncovered {
        println!("{tag}: {count} (no rule)");
    }
    Ok(1)
}

pub fn register_rule(
    store: &Store,
    id: &str,
    tag: &str,
    enforced_by: &Path,
    description: &str,
) -> Result<()> {
    require_non_empty("id", id)?;
    require_non_empty("tag", tag)?;
    require_non_empty("description", description)?;
    validate_enforced_by(enforced_by)?;

    let mut rules = store.load_rules()?;
    if rules.iter().any(|rule| rule.id == id) {
        bail!("rule id \"{id}\" is already registered");
    }

    let enforced_by_text = enforced_by.to_string_lossy().into_owned();
    let rule = Rule {
        id: id.to_owned(),
        tag: tag.to_owned(),
        description: description.to_owned(),
        enforced_by: enforced_by_text,
        created_at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
    };
    rules.push(rule);
    store.save_rules(&rules)?;

    println!(
        "registered rule \"{id}\" for tag \"{tag}\" (enforced by {})",
        enforced_by.display()
    );
    Ok(())
}

pub fn list(store: &Store) -> Result<()> {
    let mistakes = store.load_mistakes()?;
    let rules = store.load_rules()?;
    let uncovered = uncovered_tags(&mistakes, &rules);

    println!("Rules:");
    if rules.is_empty() {
        println!("  (none)");
    } else {
        for rule in &rules {
            println!("  {}", rule.id);
            println!("    tag: {}", rule.tag);
            println!("    enforced_by: {}", rule.enforced_by);
            println!("    description: {}", rule.description);
            println!("    created_at: {}", rule.created_at);
        }
    }

    println!("Uncovered tags:");
    if uncovered.is_empty() {
        println!("  (none)");
    } else {
        for (tag, count) in &uncovered {
            println!("  {tag}: {count}");
        }
    }

    Ok(())
}

fn require_non_empty(field: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        bail!("--{field} must not be empty");
    }
    Ok(())
}

fn print_prompt(tag: &str, count: usize) {
    println!(
        "tag \"{tag}\" 已出現 {count} 次。請建立 lint、type check、test 或改結構去防止，之後執行 register-rule。如果全部都做唔到，請停止並告知用家，由用家自行決定係咪寫入說明檔。"
    );
}
