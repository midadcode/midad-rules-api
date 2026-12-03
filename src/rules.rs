use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Links {
    pub en: String,
    pub ar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub severity: String,
    pub title: String,
    pub title_ar: String,
    pub summary: String,
    pub summary_ar: String,
    pub links: Links,
}

static RULES: LazyLock<Vec<Rule>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/rules.json")).expect("data/rules.json is valid"));

pub fn all() -> &'static [Rule] {
    &RULES
}

/// Look up a rule by ID. Matching ignores case, so `md-001` finds `MD-001`.
pub fn find(id: &str) -> Option<&'static Rule> {
    RULES.iter().find(|rule| rule.id.eq_ignore_ascii_case(id))
}
