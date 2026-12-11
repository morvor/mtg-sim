//! The neutral per-card summary both engines' abilities are reduced to before diffing.

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Spell,
    Activated,
    Mana,
    Loyalty,
    Triggered,
    Static,
    Replacement,
    Keyword,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Spell => "spell",
            Kind::Activated => "activated",
            Kind::Mana => "mana",
            Kind::Loyalty => "loyalty",
            Kind::Triggered => "triggered",
            Kind::Static => "static",
            Kind::Replacement => "replacement",
            Kind::Keyword => "keyword",
        }
    }
}

/// One ability, reduced to what both engines' representations can say.
#[derive(Clone, Debug)]
pub struct Ability {
    pub kind: Kind,
    /// For keywords: the keyword's canonical name.
    pub keyword: Option<String>,
    /// Cost parts: `mana:{1}{G}` (symbols sorted), `tap`, `untap`, `sac:creature`, ...
    pub cost: BTreeSet<String>,
    /// Triggered abilities: the event; replacement effects: the replaced event.
    pub trigger: Option<String>,
    pub intervening_if: bool,
    /// Where it functions, when not the battlefield (or the stack, for a spell).
    pub zone: Option<String>,
    /// One entry per instance of the word "target": `kinds[min..max]`.
    pub targets: Vec<String>,
    /// Effect kinds in order (compared as sets).
    pub effects: Vec<String>,
    /// Literal numbers ≥ 2 and what variable numbers count (`X`, `count`, ...).
    pub numbers: BTreeSet<String>,
    /// Durations of the effects that last (`eot`, `perm`, `combat`, ...).
    pub durations: BTreeSet<String>,
    /// "You may" somewhere in the ability.
    pub optional: bool,
    /// Keywords the ability grants (statics and effects).
    pub grants: BTreeSet<String>,
    /// Extra facts kept for display and for mapping rules, never diffed.
    pub raw: BTreeSet<String>,
    /// Text for the report (our Oracle text, or Forge's description).
    pub text: String,
}

impl Ability {
    pub fn new(kind: Kind, text: &str) -> Ability {
        Ability {
            kind,
            keyword: None,
            cost: BTreeSet::new(),
            trigger: None,
            intervening_if: false,
            zone: None,
            targets: vec![],
            effects: vec![],
            numbers: BTreeSet::new(),
            durations: BTreeSet::new(),
            optional: false,
            grants: BTreeSet::new(),
            raw: BTreeSet::new(),
            text: text.to_string(),
        }
    }

    pub fn effect_set(&self) -> BTreeSet<&str> {
        self.effects.iter().map(String::as_str).collect()
    }

    /// A one-line label for the report.
    pub fn label(&self) -> String {
        match &self.keyword {
            Some(k) => format!("keyword {k}"),
            None => self.kind.name().to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Face {
    pub name: String,
    pub abilities: Vec<Ability>,
}

pub fn fmt_set<'a>(s: impl IntoIterator<Item = &'a String>) -> String {
    let v: Vec<&str> = s.into_iter().map(String::as_str).collect();
    if v.is_empty() {
        "-".into()
    } else {
        v.join(", ")
    }
}

/// A printable dump of a face's summary.
pub fn dump(f: &Face) -> String {
    let mut s = format!("  face {}\n", f.name);
    for (i, a) in f.abilities.iter().enumerate() {
        s.push_str(&format!("   [{i}] {} :: {}\n", a.label(), a.text));
        if !a.cost.is_empty() {
            s.push_str(&format!("       cost: {}\n", fmt_set(&a.cost)));
        }
        if let Some(t) = &a.trigger {
            s.push_str(&format!(
                "       trigger: {t}{}\n",
                if a.intervening_if { " (if)" } else { "" }
            ));
        }
        if let Some(z) = &a.zone {
            s.push_str(&format!("       zone: {z}\n"));
        }
        if !a.targets.is_empty() {
            s.push_str(&format!("       targets: {}\n", a.targets.join("; ")));
        }
        if !a.effects.is_empty() {
            s.push_str(&format!("       effects: {}\n", a.effects.join(", ")));
        }
        if !a.numbers.is_empty() {
            s.push_str(&format!("       numbers: {}\n", fmt_set(&a.numbers)));
        }
        if !a.durations.is_empty() {
            s.push_str(&format!("       durations: {}\n", fmt_set(&a.durations)));
        }
        if a.optional {
            s.push_str("       optional\n");
        }
        if !a.grants.is_empty() {
            s.push_str(&format!("       grants: {}\n", fmt_set(&a.grants)));
        }
        if !a.raw.is_empty() {
            s.push_str(&format!("       raw: {}\n", fmt_set(&a.raw)));
        }
    }
    s
}
