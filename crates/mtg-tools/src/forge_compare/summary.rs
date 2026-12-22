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
    /// Cost parts: `mana:{1}{G}` (symbols sorted), `tap`, `untap`, `sac`, ...; a part
    /// that has an amount carries it after `#`: `sac#2 creature`, `life#3`,
    /// `counters-#1 p1p1`, `exile#1 card@graveyard` (see [`cost_base`]).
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
    /// Keywords the ability removes ("loses flying", "can't have or gain hexproof").
    pub loses: BTreeSet<String>,
    /// Which player does what: `draw@you`, `sacrifice@each-opp`, `token@target`,
    /// `choose@opp` (a player other than the controller chooses), `unless@target-controller`
    /// (see [`super::mapping`]'s player tokens).
    pub players: BTreeSet<String>,
    /// "Can't" restrictions and requirements the ability imposes: `cant:block`,
    /// `cant:becountered`, `must:attack`, ...
    pub restrictions: BTreeSet<String>,
    /// Tokens the ability creates: `token:P/T` with the token's keywords and its other
    /// abilities' kinds (`token:1/1 flying`, `token:-/- [activated]`).
    pub tokens: BTreeSet<String>,
    /// Exceptions of copy effects ("except it's a 1/1 / has haste / isn't legendary"):
    /// `copy:pt`, `copy:types`, `copy:kw:haste`, `copy:nonlegendary`, `copy:abilities`.
    pub copy_except: BTreeSet<String>,
    /// Triggered abilities the ability creates: `delayed:<event>` (CR 603.7) and
    /// `reflexive` (CR 603.12).
    pub created_triggers: BTreeSet<String>,
    /// A characteristic-defining ability (CR 604.3).
    pub cda: bool,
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
            loses: BTreeSet::new(),
            players: BTreeSet::new(),
            restrictions: BTreeSet::new(),
            tokens: BTreeSet::new(),
            copy_except: BTreeSet::new(),
            created_triggers: BTreeSet::new(),
            cda: false,
            raw: BTreeSet::new(),
            text: text.to_string(),
        }
    }

    /// Adds the new fields of `b` (the ones forge-compare-2 added) to this ability's, for
    /// rules that merge abilities.
    pub fn extend_extra(&mut self, b: &Ability) {
        self.loses.extend(b.loses.iter().cloned());
        self.players.extend(b.players.iter().cloned());
        self.restrictions.extend(b.restrictions.iter().cloned());
        self.tokens.extend(b.tokens.iter().cloned());
        self.copy_except.extend(b.copy_except.iter().cloned());
        self.created_triggers
            .extend(b.created_triggers.iter().cloned());
        self.cda |= b.cda;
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

/// A cost part without its amount: `sac#2 creature` -> `sac`.
pub fn cost_base(c: &str) -> &str {
    c.split('#').next().unwrap_or(c)
}

/// The cost parts without their amounts.
pub fn cost_bases(c: &BTreeSet<String>) -> BTreeSet<String> {
    c.iter().map(|x| cost_base(x).to_string()).collect()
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
        for (name, set) in [
            ("loses", &a.loses),
            ("players", &a.players),
            ("restrictions", &a.restrictions),
            ("tokens", &a.tokens),
            ("copy-except", &a.copy_except),
            ("created-triggers", &a.created_triggers),
        ] {
            if !set.is_empty() {
                s.push_str(&format!("       {name}: {}\n", fmt_set(set)));
            }
        }
        if a.cda {
            s.push_str("       characteristic-defining\n");
        }
        if !a.raw.is_empty() {
            s.push_str(&format!("       raw: {}\n", fmt_set(&a.raw)));
        }
    }
    s
}
