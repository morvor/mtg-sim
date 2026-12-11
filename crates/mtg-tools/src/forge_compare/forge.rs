//! Reading Forge card scripts (`forge-gui/res/cardsfolder/**/*.txt`) at run time, and
//! summarizing them in the neutral form of [`super::summary`].
//!
//! Nothing of Forge's is copied here: this is our own reader of its documented line
//! format (`Name:`, `ManaCost:`, `Types:`, `PT:`, `K:`, `A:`, `T:`, `S:`, `R:`, `SVar:`,
//! `AlternateMode:` with faces separated by a line `ALTERNATE`), whose parameters are
//! `Key$ Value` pairs separated by `|`.

use super::mapping::{self, Side};
use super::summary::{Ability, Face, Kind};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// One face of a Forge card script.
#[derive(Clone, Debug, Default)]
pub struct ForgeFace {
    pub name: String,
    pub mana_cost: String,
    pub types: String,
    /// `PT:` ("1/1"), if any.
    pub pt: Option<String>,
    pub keywords: Vec<String>,
    pub abilities: Vec<String>,
    pub triggers: Vec<String>,
    pub statics: Vec<String>,
    pub replacements: Vec<String>,
    pub svars: HashMap<String, String>,
    pub oracle: String,
}

#[derive(Clone, Debug)]
pub struct ForgeCard {
    pub file: PathBuf,
    /// `AlternateMode:` (Split, Adventure, DoubleFaced, Modal, Flip, Meld, ...).
    pub mode: Option<String>,
    pub faces: Vec<ForgeFace>,
}

/// Forge's token scripts (`forge-gui/res/tokenscripts/<name>.txt`), by file name, read by
/// [`load_tokens`]; empty until then.
static TOKENS: std::sync::OnceLock<HashMap<String, ForgeFace>> = std::sync::OnceLock::new();

/// Reads the token scripts next to the cards folder (`TokenScript$ <name>`), for the
/// created tokens' summaries.
pub fn load_tokens(forge: &Path) -> usize {
    let mut dir = forge.join("forge-gui/res/tokenscripts");
    if !dir.is_dir() {
        dir = forge.join("../tokenscripts");
    }
    let mut files = Vec::new();
    collect(&dir, &mut files);
    let mut out = HashMap::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        let Some(stem) = f.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if let Some(face) = parse(&text, f.clone()).faces.into_iter().next() {
            out.insert(stem.to_string(), face);
        }
    }
    let n = out.len();
    let _ = TOKENS.set(out);
    n
}

/// Every card script under `<forge>/forge-gui/res/cardsfolder` (or under `forge` itself if
/// it is the cards folder), keyed by lowercased front-face name. A card scripted twice
/// (an Alchemy rebalance in `rebalanced/`) keeps the first one found outside it.
pub fn load_all(forge: &Path) -> Result<HashMap<String, ForgeCard>, String> {
    let mut root = forge.join("forge-gui/res/cardsfolder");
    if !root.is_dir() {
        root = forge.to_path_buf();
    }
    if !root.is_dir() {
        return Err(format!("no Forge cards folder at {}", forge.display()));
    }
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    let mut out: HashMap<String, ForgeCard> = HashMap::new();
    for f in files {
        let rebalanced = f.components().any(|c| c.as_os_str() == "rebalanced");
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        let card = parse(&text, f.clone());
        let Some(front) = card.faces.first() else {
            continue;
        };
        if front.name.is_empty() {
            continue;
        }
        let key = front.name.to_lowercase();
        if rebalanced && out.contains_key(&key) {
            continue;
        }
        if let Some(old) = out.get(&key) {
            let old_rebalanced = old.file.components().any(|c| c.as_os_str() == "rebalanced");
            if !old_rebalanced {
                continue;
            }
        }
        out.insert(key, card);
    }
    Ok(out)
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|x| x == "txt") {
            out.push(p);
        }
    }
}

pub fn parse(text: &str, file: PathBuf) -> ForgeCard {
    let mut faces = vec![ForgeFace::default()];
    let mut mode = None;
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if line.trim() == "ALTERNATE" {
            faces.push(ForgeFace::default());
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let face = faces.last_mut().unwrap();
        let value = value.trim().to_string();
        match key {
            "Name" => face.name = value,
            "ManaCost" => face.mana_cost = value,
            "Types" => face.types = value,
            "PT" => face.pt = Some(value),
            "K" => face.keywords.push(value),
            "A" => face.abilities.push(value),
            "T" => face.triggers.push(value),
            "S" => face.statics.push(value),
            "R" => face.replacements.push(value),
            "Oracle" => face.oracle = value,
            "AlternateMode" => mode = Some(value),
            "SVar" => {
                if let Some((n, v)) = value.split_once(':') {
                    face.svars.insert(n.to_string(), v.to_string());
                }
            }
            _ => {}
        }
    }
    ForgeCard { file, mode, faces }
}

/// `Key$ Value | Key$ Value` → ordered pairs (keys as written).
pub fn params(s: &str) -> Vec<(String, String)> {
    s.split('|')
        .filter_map(|p| {
            let (k, v) = p.split_once('$')?;
            Some((k.trim().to_string(), v.trim().to_string()))
        })
        .collect()
}

pub struct P(pub Vec<(String, String)>);

impl P {
    pub fn get(&self, k: &str) -> Option<&str> {
        self.0.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }
    pub fn has(&self, k: &str) -> bool {
        self.get(k).is_some()
    }
    pub fn is_true(&self, k: &str) -> bool {
        self.get(k).is_some_and(|v| v.eq_ignore_ascii_case("true"))
    }
    /// The ability's API: the value of `SP$`, `AB$` or `DB$`.
    pub fn api(&self) -> Option<&str> {
        self.get("SP").or(self.get("AB")).or(self.get("DB"))
    }
}

/// One parsed ability line with its card face (for SVars).
struct Ctx<'a> {
    face: &'a ForgeFace,
    seen: BTreeSet<String>,
    /// The player of an enclosing `RepeatEach | RepeatPlayers$` (its `Remembered`).
    iter: Option<String>,
}

impl Ctx<'_> {
    fn svar(&self, name: &str) -> Option<&str> {
        self.face.svars.get(name).map(String::as_str)
    }

    /// Resolves an amount parameter to number tokens: a literal ("3", "+2", "-1"), an SVar
    /// holding `Number$N`, or what an SVar counts (`Count$xPaid` → X, other `Count$...`).
    fn amount(&self, v: &str, out: &mut BTreeSet<String>) {
        let v = v.trim();
        if let Ok(n) = v.trim_start_matches('+').parse::<i64>() {
            push_number(n, out);
            return;
        }
        let v = v.trim_start_matches(['+', '-']);
        if v == "X" && self.svar("X").is_none() {
            out.insert("X".into());
            return;
        }
        match self.svar(v) {
            Some(sv) => {
                let sv = sv.trim();
                if let Some(n) = sv.strip_prefix("Number$") {
                    match n.trim().parse::<i64>() {
                        // A placeholder set while the ability resolves.
                        Ok(0) => {
                            out.insert("ref".into());
                        }
                        Ok(n) => push_number(n, out),
                        Err(_) => {
                            out.insert("ref".into());
                        }
                    }
                } else {
                    // "Count$Kicked.5.3", "Count$Compare Y GE3.4.2": the two literal
                    // amounts of a conditional number.
                    if let Some((a, b)) = conditional_pair(sv) {
                        push_number(a, out);
                        push_number(b, out);
                    } else {
                        out.insert(mapping::forge_count(sv));
                        // Arithmetic on the count: "/Plus.2", "/Times.3", "/Minus.1".
                        for op in ["/Plus.", "/Minus.", "/Times.", "/Twice", "/Div."] {
                            if let Some(i) = sv.find(op) {
                                let rest = &sv[i + op.len()..];
                                let n: String =
                                    rest.chars().take_while(|c| c.is_ascii_digit()).collect();
                                if let Ok(n) = n.parse::<i64>() {
                                    push_number(n, out);
                                }
                            }
                        }
                    }
                }
            }
            None => {
                // "Count$..." inline, or an unresolvable name.
                if v.contains('$') {
                    out.insert(mapping::forge_count(v));
                }
            }
        }
    }
}

/// The two literal results of a conditional SVar ("...<cond>.N.M").
fn conditional_pair(sv: &str) -> Option<(i64, i64)> {
    let mut it = sv.rsplitn(3, '.');
    let b = it.next()?.trim().parse::<i64>().ok()?;
    let a = it.next()?.trim().parse::<i64>().ok()?;
    let head = it.next()?;
    if !head.starts_with("Count$") {
        return None;
    }
    Some((a, b))
}

/// Numbers below 2 are left out on both sides: one card, one counter, +1/+1 are written
/// implicitly too often to compare.
pub fn push_number(n: i64, out: &mut BTreeSet<String>) {
    let n = n.abs();
    // 99 and more: "any number" written as a large bound.
    if (2..99).contains(&n) {
        out.insert(n.to_string());
    }
}

const AMOUNT_KEYS: &[&str] = &[
    "NumDmg",
    "NumCards",
    "LifeAmount",
    "CounterNum",
    "NumAtt",
    "NumDef",
    "TokenAmount",
    "ChangeNum",
    "DigNum",
    "Amount",
    "PeekAmount",
    "ScryNum",
    "SurveilNum",
    "Num",
    "NumTurns",
    "AddPower",
    "AddToughness",
    "Power",
    "Toughness",
    "DamageAmount",
    "Defense",
    "SetPower",
    "SetToughness",
    "Monstrosity",
    "Adapt",
    "Bolster",
    "Support",
    "DividedAsYouChoose",
];

thread_local! {
    /// The SVars of the face being summarized, for amounts in costs (`Sac<X/...>` with
    /// `SVar:X:Count$...`).
    static FACE_SVARS: std::cell::RefCell<HashMap<String, String>> = Default::default();
}

/// Summarizes one card face: its keywords, abilities, triggers, statics and replacements.
pub fn summarize_face(face: &ForgeFace) -> Face {
    let outer = FACE_SVARS.with(|s| s.replace(face.svars.clone()));
    let f = summarize_face_inner(face);
    FACE_SVARS.with(|s| s.replace(outer));
    f
}

fn summarize_face_inner(face: &ForgeFace) -> Face {
    let mut abilities = Vec::new();
    for k in &face.keywords {
        keyword(face, k, &mut abilities);
    }
    for a in &face.abilities {
        let p = P(params(a));
        let kind = if p.has("SP") {
            Kind::Spell
        } else if p.is_true("Planeswalker") {
            Kind::Loyalty
        } else {
            Kind::Activated
        };
        let mut ab = Ability::new(kind, &format!("A:{}", short(a)));
        if let Some(c) = p.get("Cost") {
            cost(c, &mut ab.cost);
        }
        if kind != Kind::Spell && p.get("ActivationZone").is_some_and(|z| z != "Battlefield") {
            let mut z = p.get("ActivationZone").unwrap().to_string();
            // "Return this card from your graveyard or from exile": a second zone.
            if let Some(more) = p.get("AdditionalActivationZone") {
                z = format!("{z},{more}");
            }
            ab.zone = Some(forge_zone(&z));
        }
        // Forecast: activated from the hand (CR 702.57a).
        if p.is_true("Forecast") {
            ab.zone = Some("hand".into());
        }
        if kind == Kind::Spell
            && [
                "ActivationPhases",
                "PlayerTurn",
                "OpponentTurn",
                "ActivationFirstCombat",
            ]
            .iter()
            .chain(&["ConditionPhases", "CheckSVar", "IsPresent"])
            .any(|k| p.has(k))
        {
            ab.raw.insert("cast-restricted".into());
        }
        let mut ctx = Ctx {
            face,
            seen: BTreeSet::new(),
            iter: None,
        };
        chain(&mut ctx, &p, &mut ab, 0);
        abilities.push(ab);
    }
    for t in &face.triggers {
        let p = P(params(t));
        let mut ab = Ability::new(Kind::Triggered, &format!("T:{}", short(t)));
        if p.is_true("Static") {
            ab.raw.insert("static-trigger".into());
        }
        ab.trigger = Some(trigger_event(&p));
        let mode = p.get("Mode").unwrap_or("");
        if mode != "Always"
            && !p.is_true("NoResolvingCheck")
            && (p.has("CheckSVar") || p.has("IsPresent") || p.has("CheckDefinedPlayer"))
        {
            ab.intervening_if = true;
        }
        // Conditions Forge writes into the trigger's own parameters (qualifiers on the
        // triggering object, "defending player is poisoned", ...).
        let plain = [
            "Mode",
            "Origin",
            "Destination",
            "Execute",
            "TriggerZones",
            "TriggerDescription",
            "Secondary",
            "Static",
            "ValidPlayer",
            "Phase",
            "OptionalDecider",
            "ValidActivatingPlayer",
            "ValidTarget",
            "ValidSource",
            "ValidCard",
            "CombatDamage",
            "ValidAttacker",
            "ValidBlocker",
        ];
        let plain_q = [
            "Self", "YouCtrl", "OppCtrl", "Other", "YouOwn", "OppOwn", "nonToken", "token",
        ];
        let qualified = |v: &str| {
            v.split(',')
                .any(|alt| alt.split(['.', '+']).skip(1).any(|q| !plain_q.contains(&q)))
        };
        if p.0.iter().any(|(k, _)| !plain.contains(&k.as_str()))
            || ["ValidCard", "ValidSource", "ValidTarget"]
                .iter()
                .any(|k| p.get(k).is_some_and(qualified))
        {
            ab.raw.insert("trigger-qualified".into());
        }
        if let Some(d) = p.get("OptionalDecider") {
            if matches!(d, "You" | "TriggeredCardController" | "Controller") {
                ab.optional = true;
            } else {
                ab.raw.insert("unless".into());
            }
        }
        if let Some(z) = p.get("TriggerZones") {
            if z != "Battlefield" {
                ab.zone = Some(forge_zone(z));
            }
        }
        if ab.trigger.as_deref() == Some("forge:SpellCast:self") {
            ab.zone = Some("stack".into());
        }
        if ab.trigger.as_deref() == Some("forge:Cycled:self") {
            ab.zone = Some("anywhere".into());
        }
        let mut ctx = Ctx {
            face,
            seen: BTreeSet::new(),
            iter: None,
        };
        if let Some(ex) = p.get("Execute") {
            if let Some(sv) = ctx.svar(ex).map(str::to_string) {
                ctx.seen.insert(ex.to_string());
                let sp = P(params(&sv));
                chain(&mut ctx, &sp, &mut ab, 1);
            }
        }
        abilities.push(ab);
    }
    for s in &face.statics {
        let p = P(params(s));
        let mut ab = Ability::new(Kind::Static, &format!("S:{}", short(s)));
        if p.is_true("CharacteristicDefining") {
            ab.zone = Some("anywhere".into());
        } else if let Some(z) = p.get("EffectZone") {
            if z != "Battlefield" {
                ab.zone = Some(forge_zone(z));
            }
        }
        static_effects(face, &p, &mut ab);
        abilities.push(ab);
    }
    for r in &face.replacements {
        let p = P(params(r));
        let mut ab = Ability::new(Kind::Replacement, &format!("R:{}", short(r)));
        let ev = p.get("Event").unwrap_or("?");
        let mut t = format!("forge:R:{ev}");
        if ev == "Moved" {
            t.push_str(&format!(
                ":{}>{}",
                p.get("Origin").unwrap_or("Any"),
                p.get("Destination").unwrap_or("Any")
            ));
        }
        if ["ValidCard", "ValidSource", "ValidTarget"]
            .iter()
            .any(|k| p.get(k).is_some_and(|v| v.split(',').all(is_self_filter)))
        {
            t.push_str(":self");
        }
        ab.trigger = Some(t);
        if let Some(z) = p.get("ActiveZones") {
            if z != "Battlefield" {
                ab.zone = Some(forge_zone(z));
            }
        }
        match ev {
            "Untap" => {
                ab.restrictions.insert("cant:untap".into());
            }
            "Counter" => {
                ab.restrictions.insert("cant:becountered".into());
            }
            _ => {}
        }
        if p.has("Optional") || p.has("OptionalDecider") {
            ab.optional = true;
        }
        let mut ctx = Ctx {
            face,
            seen: BTreeSet::new(),
            iter: None,
        };
        if p.is_true("Prevent") || p.is_true("Skip") || p.is_true("PreventionEffect") {
            ab.effects.push("prevent".into());
        }
        if let Some(w) = p.get("ReplaceWith") {
            if let Some(sv) = ctx.svar(w).map(str::to_string) {
                ctx.seen.insert(w.to_string());
                chain(&mut ctx, &P(params(&sv)), &mut ab, 1);
            }
        }
        abilities.push(ab);
    }
    Face {
        name: face.name.clone(),
        abilities,
    }
}

/// A Forge zone list (`TriggerZones$`, `EffectZone$`, `ActiveZones$`) in our
/// `FunctionZone` spelling: `All` is `anywhere`, `Graveyard,Exile` is `graveyardorexile`.
pub fn forge_zone(z: &str) -> String {
    let mut v: Vec<String> = z.split(',').map(|x| x.trim().to_lowercase()).collect();
    v.sort();
    v.dedup();
    match v.join(",").as_str() {
        "all" | "any" => "anywhere".into(),
        "exile,graveyard" => "graveyardorexile".into(),
        other => other.into(),
    }
}

fn short(s: &str) -> String {
    // The description, when the line has one, is the most readable part of it.
    let p = P(params(s));
    let d = p
        .get("SpellDescription")
        .or(p.get("TriggerDescription"))
        .or(p.get("Description"));
    match d {
        Some(d) => d.to_string(),
        None => s.chars().take(120).collect(),
    }
}

fn keyword(face: &ForgeFace, k: &str, out: &mut Vec<Ability>) {
    let mut parts = k.split(':');
    let name = parts.next().unwrap_or("").trim();
    let rest: Vec<&str> = parts.collect();
    if name == "Chapter" {
        // "Chapter:N:SVar1,SVar2,..": one chapter ability per SVar.
        let svars: Vec<&str> = rest
            .get(1)
            .map(|s| s.split(',').collect())
            .unwrap_or_default();
        for (i, sv) in svars.iter().enumerate() {
            let mut ab = Ability::new(Kind::Triggered, &format!("K:Chapter {}", i + 1));
            ab.trigger = Some(format!("forge:Chapter:{}", i + 1));
            let mut ctx = Ctx {
                face,
                seen: BTreeSet::new(),
                iter: None,
            };
            if let Some(text) = ctx.svar(sv.trim()).map(str::to_string) {
                ctx.seen.insert(sv.trim().to_string());
                chain(&mut ctx, &P(params(&text)), &mut ab, 1);
            }
            out.push(ab);
        }
        return;
    }
    let mut ab = Ability::new(Kind::Keyword, &format!("K:{k}"));
    ab.keyword = Some(mapping::keyword_name(Side::Forge, name));
    ab.restrictions.extend(mapping::text_restrictions(name));
    match name {
        // Shorthands for replacement effects: "enters with N counters", "as ~ enters, ...".
        "etbCounter" => {
            ab.effects.push("r:enterwithcounters".into());
            if let Some(n) = rest.get(1) {
                if let Ok(n) = n.trim().parse::<i64>() {
                    push_number(n, &mut ab.numbers);
                } else {
                    let ctx = Ctx {
                        face,
                        seen: BTreeSet::new(),
                        iter: None,
                    };
                    ctx.amount(n, &mut ab.numbers);
                }
            }
            out.push(ab);
            return;
        }
        "ETBReplacement" => {
            if rest.iter().any(|r| *r == "Optional") {
                ab.optional = true;
            }
            // "Other:SVar:Mandatory:Graveyard:<ValidCard>": the zone it functions in.
            if let Some(z) = rest
                .get(3)
                .filter(|z| !z.is_empty() && **z != "Battlefield")
            {
                ab.zone = Some(forge_zone(z));
            }
            // "Other:SVar:Mandatory:Battlefield:<ValidCard>": the replacement applies to
            // other objects entering.
            if let Some(v) = rest.get(4) {
                if !v.split(',').all(is_self_filter) {
                    ab.raw.insert("etb-other".into());
                }
            }
            let mut ctx = Ctx {
                face,
                seen: BTreeSet::new(),
                iter: None,
            };
            if let Some(sv) = rest.get(1) {
                if let Some(text) = ctx.svar(sv.trim()).map(str::to_string) {
                    ctx.seen.insert(sv.trim().to_string());
                    chain(&mut ctx, &P(params(&text)), &mut ab, 1);
                }
            }
            // As the permanent enters: counters and tapping are part of its entering.
            for e in &mut ab.effects {
                match e.as_str() {
                    "counters+" => *e = "r:enterwithcounters".into(),
                    "tap" => *e = "r:entertapped".into(),
                    _ => {}
                }
            }
            out.push(ab);
            return;
        }
        _ => {}
    }
    // The keyword's parameters: a number (Bushido:2), a cost (Equip:1, Cycling:2 U), or
    // both (Suspend:4:1 U); a quality (Enchant:Creature, Protection from red) is kept raw.
    if name == "TypeCycling" {
        if let Some(c) = rest.get(1) {
            cost(c.trim(), &mut ab.cost);
        }
        out.push(ab);
        return;
    }
    if name == "AlternateAdditionalCost" {
        for p in &rest {
            cost(p.trim(), &mut ab.cost);
        }
        out.push(ab);
        return;
    }
    let number_first = NUMBER_KEYWORDS.contains(&name);
    // "Splice:Arcane:1 R": the quality first, then the cost.
    let cost_second = name == "Splice";
    for (i, p) in rest.iter().enumerate() {
        let p = p.trim();
        if p.is_empty() {
            continue;
        }
        if i == 0 && number_first {
            // A number ("Crew:3") or a variable ("Casualty:X"), never a cost.
            if let Ok(n) = p.parse::<i64>() {
                push_number(n, &mut ab.numbers);
            } else {
                ab.raw.insert(format!("kwparam:{p}"));
            }
            continue;
        }
        if (i == 0 || (number_first || cost_second) && i == 1) && looks_like_cost(p) {
            cost(p, &mut ab.cost);
        } else if i == 0 {
            ab.raw.insert(format!("kwparam:{p}"));
        }
    }
    out.push(ab);
}

/// Keywords whose first parameter is a number, not a cost.
const NUMBER_KEYWORDS: &[&str] = &[
    "Crew",
    "Toxic",
    "Bushido",
    "Saddle",
    "Backup",
    "Soulshift",
    "Modular",
    "Devour",
    "Firebending",
    "Starting intensity",
    "Bloodthirst",
    "Renown",
    "Vanishing",
    "Fading",
    "Hideaway",
    "Fabricate",
    "Rampage",
    "Casualty",
    "Mobilize",
    "Dredge",
    "Annihilator",
    "Graft",
    "Tribute",
    "Afterlife",
    "Afflict",
    "Amplify",
    "Ripple",
    "Absorb",
    "Frenzy",
    "Poisonous",
    "Suspend",
    "Awaken",
    "Reinforce",
    "Class",
    "Specialize",
    "Station",
    "Monstrosity",
    "Adapt",
    "Teamwork",
    "Impending",
];

fn looks_like_cost(p: &str) -> bool {
    let parts = cost_parts(p);
    !parts.is_empty()
        && parts.iter().all(|t| {
            t.chars()
                .all(|c| c.is_ascii_digit() || "WUBRGCXSP/".contains(c))
                || t.contains('<')
                || matches!(t.as_str(), "T" | "Q" | "XMin1")
        })
}

/// A cost's parts: split on spaces outside angle brackets (`Sac<1/Creature/a creature>`
/// is one part).
fn cost_parts(c: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for ch in c.chars() {
        match ch {
            '<' => {
                depth += 1;
                cur.push(ch)
            }
            '>' => {
                depth -= 1;
                cur.push(ch)
            }
            ' ' if depth <= 0 => {
                if !cur.is_empty() {
                    parts.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    parts
}

/// Forge cost syntax: mana symbols, `T`, `Q`, `Sac<1/Creature>`, `Discard<1/Card>`,
/// `PayLife<2>`, `SubCounter<1/P1P1>`, `AddCounter<1/LOYALTY>`, `Exile<1/Card>`, ...
pub fn cost(c: &str, out: &mut BTreeSet<String>) {
    let mut mana = Vec::new();
    for t in cost_parts(c) {
        if t == "Mandatory" || t == "XMin1" {
            // Flags, not cost parts: a sub-ability's cost paid if able; "X can't be 0".
            continue;
        }
        if t == "T" {
            out.insert("tap".into());
        } else if t == "Q" {
            out.insert("untap".into());
        } else if let Some((head, _)) = t.split_once('<') {
            let args = t[head.len() + 1..].trim_end_matches('>');
            let mut a = args.split('/');
            let n = a.next().unwrap_or("");
            let what = a.next().unwrap_or("");
            // An amount named by an SVar: X paid as the cost is, or a count.
            let n = match FACE_SVARS.with(|s| s.borrow().get(n).cloned()) {
                Some(sv) if sv.contains("xPaid") => "X".to_string(),
                Some(sv) => match sv.trim().strip_prefix("Number$") {
                    Some(k) if k.trim().parse::<i64>().is_ok() => k.trim().to_string(),
                    _ => "var".to_string(),
                },
                None => n.to_string(),
            };
            out.insert(mapping::forge_cost_part(head, &n, what));
        } else if t
            .chars()
            .all(|c| c.is_ascii_digit() || "WUBRGCXSP/".contains(c))
            && !t.is_empty()
        {
            if t != "0" {
                // Forge writes hybrid and Phyrexian symbols without the slash ("UR",
                // "UP", "2W"); ours have it.
                let sym = if t.len() == 2
                    && !t.contains('/')
                    && t.chars().any(|c| c.is_ascii_alphabetic())
                    && t != "XX"
                {
                    let (a, b) = t.split_at(1);
                    format!("{a}/{b}")
                } else {
                    t.clone()
                };
                mana.push(format!("{{{sym}}}"));
            }
        } else {
            out.insert(format!("forge:cost:{t}"));
        }
    }
    if !mana.is_empty() {
        mana.sort();
        out.insert(format!("mana:{}", mana.join("")));
    }
}

fn trigger_event(p: &P) -> String {
    let mode = p.get("Mode").unwrap_or("?");
    let mut t = format!("forge:{mode}");
    match mode {
        "ChangesZone" | "ChangesZoneAll" => {
            t.push_str(&format!(
                ":{}>{}",
                p.get("Origin").unwrap_or("Any"),
                p.get("Destination").unwrap_or("Any")
            ));
        }
        "Phase" => {
            t.push_str(&format!(":{}", p.get("Phase").unwrap_or("?")));
        }
        _ => {}
    }
    // The trigger's subject: whose event it is.
    let key = match mode {
        "DamageDone" | "DamageDoneOnce" | "DamageAll" | "DamageDealtOnce" => "ValidSource",
        "BecomesTarget" | "BecomesTargetOnce" => "ValidTarget",
        "AttackerBlockedByCreature" => "ValidCard",
        "Blocks" => "ValidCard",
        _ => "ValidCard",
    };
    let mut subject = p.get(key).unwrap_or("");
    if (mode == "AttackerBlockedByCreature" || mode == "AttackerBlocked")
        && p.get("ValidBlocker")
            .is_some_and(|b| b.split(',').all(is_self_filter))
    {
        t = "forge:Blocks".into();
        subject = p.get("ValidBlocker").unwrap_or("");
    }
    if mode == "Attacks" && p.is_true("Alone") {
        t = "forge:AttacksAlone".into();
    }
    if mode == "DamageDone" || mode == "DamageDoneOnce" {
        // "deals damage" names its source; "is dealt damage" only its target.
        let src = p.get("ValidSource").unwrap_or("");
        let src_is_self = !src.is_empty() && src.split(',').all(is_self_filter);
        if !src_is_self && (src.is_empty() || src == "Card,Emblem" || src == "Any") {
            t = format!("forge:{mode}Target");
            subject = p.get("ValidTarget").unwrap_or("");
        }
    }
    if !subject.is_empty() && subject.split(',').all(is_self_filter) {
        t.push_str(":self");
    }
    t
}

/// "Card.Self", "Creature.Self+kicked", ...: this object.
fn is_self_filter(s: &str) -> bool {
    let s = s.trim();
    s.split(['.', '+']).skip(1).any(|q| q == "Self")
}

/// The effects of an ability line and the sub-abilities it chains to.
fn chain(ctx: &mut Ctx, p: &P, ab: &mut Ability, depth: usize) {
    if depth > 40 {
        return;
    }
    let api = p.api().unwrap_or("?").to_string();
    effect_tags(ctx, &api, p, ab);
    extras(ctx, &api, p, ab);
    // Targets.
    if let Some(t) = p.get("ValidTgts") {
        let min = p
            .get("TargetMin")
            .map(|v| count_tok(ctx, v))
            .unwrap_or("1".into());
        let max = p
            .get("TargetMax")
            .map(|v| count_tok(ctx, v))
            .unwrap_or("1".into());
        // A zone change targets cards in its origin zone.
        let zone = p.get("TgtZone").or(if api.starts_with("ChangeZone") {
            p.get("Origin").filter(|o| !o.contains(','))
        } else {
            None
        });
        let zone = zone.filter(|_| {
            !t.split(',')
                .all(|k| k.starts_with("Player") || k.starts_with("Opponent"))
        });
        let kinds = mapping::forge_target_kinds(t, zone, p.get("TargetType"));
        ab.targets.push(format!("{kinds}[{min}..{max}]"));
    }
    let decider_is_you = p
        .get("OptionalDecider")
        .is_none_or(|d| matches!(d, "You" | "TriggeredCardController" | "Controller"));
    if (p.has("OptionalDecider") || p.is_true("Optional")) && !decider_is_you {
        ab.raw.insert("unless".into());
    } else if p.has("OptionalDecider") || p.is_true("Optional") {
        if matches!(
            api.as_str(),
            "Dig" | "DigUntil" | "DigMultiple" | "PeekAndReveal"
        ) {
            // "You may put a card from among them ...": the dig's choice, not a "you may"
            // around the instruction.
            ab.raw.insert("dig-optional".into());
        } else {
            ab.optional = true;
        }
    }
    // "Sacrifice it at the beginning of the next end step" as a parameter of the effect
    // that put the permanent onto the battlefield or animated it.
    if let Some(at) = p.get("AtEOT") {
        // "SacrificeCombat" (at end of combat), "YourExileUpkeep" (at the beginning of
        // your next upkeep), "SacrificeCtrl": the action is the word in the middle.
        let at = at.strip_prefix("Your").unwrap_or(at);
        let at = ["Combat", "Upkeep", "Ctrl"]
            .iter()
            .fold(at, |a, suf| a.strip_suffix(suf).unwrap_or(a));
        ab.effects.push("delayed".into());
        ab.effects.push(match at {
            "Sacrifice" => "sacrifice".into(),
            "Exile" => "exile".into(),
            "Hand" => "move:hand".into(),
            "Destroy" => "destroy".into(),
            other => format!("forge:AtEOT:{other}"),
        });
    }
    if p.is_true("RevealOptional") {
        ab.optional = true;
    }
    if api == "Mana" {
        if let Some(pr) = p.get("Produced") {
            let n = pr.split_whitespace().count();
            if !pr.starts_with("Combo") && !pr.starts_with("Any") && n >= 2 {
                push_number(n as i64, &mut ab.numbers);
            }
        }
    }
    // A sub-ability with its own cost ("you may pay ... If you do, ..."), or an "unless
    // you pay" cost: an optional payment while the ability resolves. A cost marked
    // `Mandatory` ("Sacrifice ~. If you do, ...") is paid if able: not a choice.
    if depth > 0 && p.has("AB") {
        if let Some(c) = p.get("Cost") {
            if c.split_whitespace().next() != Some("Mandatory") {
                ab.optional = true;
            }
            let mut parts = BTreeSet::new();
            cost(c, &mut parts);
            for x in parts {
                ab.raw.insert(format!("paycost:{x}"));
            }
        }
    }
    if let Some(c) = p.get("UnlessCost") {
        if p.get("UnlessPayer").is_some_and(|w| w == "You") {
            ab.optional = true;
            let mut parts = BTreeSet::new();
            cost(c, &mut parts);
            for x in parts {
                ab.raw.insert(format!("paycost:{x}"));
            }
        } else {
            ab.raw.insert("unless".into());
        }
    }
    if (api == "ChangeZone" || api == "ChangeZoneAll") && p.has("ChangeType") && !p.has("Mandatory")
    {
        ab.raw.insert("hidden-optional".into());
    }
    // Numbers.
    for k in AMOUNT_KEYS {
        if let Some(v) = p.get(k) {
            ctx.amount(v, &mut ab.numbers);
        }
    }
    // Durations of effects that last.
    if let Some(d) = mapping::forge_duration(&api, p.get("Duration"), p) {
        ab.durations.insert(d);
    }
    // Sub-abilities: SubAbility$, a charm's Choices$, a delayed or reflexive trigger's
    // Execute$, a branch's two sides, a repeat's body.
    let mut subs: Vec<String> = Vec::new();
    if api == "RepeatEach" {
        if let (Some(players), Some(sub)) = (p.get("RepeatPlayers"), p.get("RepeatSubAbility")) {
            if let Some(text) = ctx.svar(sub).map(str::to_string) {
                if ctx.seen.insert(sub.to_string()) {
                    let who = mapping::forge_player(players, ctx.iter.as_deref())
                        .into_iter()
                        .next();
                    let outer = std::mem::replace(&mut ctx.iter, who);
                    let sp = P(params(&text));
                    if sp.api().is_some() {
                        chain(ctx, &sp, ab, depth + 1);
                    }
                    ctx.iter = outer;
                }
            }
        }
    }
    for key in [
        "SubAbility",
        "Execute",
        "RepeatSubAbility",
        "TrueSubAbility",
        "FalseSubAbility",
        "ChosenPile",
        "UnchosenPile",
        "WinSubAbility",
        "LoseSubAbility",
        "HeadsSubAbility",
        "TailsSubAbility",
    ] {
        if let Some(v) = p.get(key) {
            subs.push(v.to_string());
        }
    }
    // Any other parameter naming a sub-ability SVar ("ResultSubAbilities$ 1-9:DBA,10-20:DBB",
    // a vote's or a choice's outcomes).
    for (k, v) in &p.0 {
        if matches!(
            k.as_str(),
            "SP" | "AB" | "DB" | "SpellDescription" | "StackDescription"
        ) {
            continue;
        }
        for tok in v.split([',', ':', ' ', '&']) {
            if ctx
                .svar(tok)
                .is_some_and(|sv| sv.trim_start().starts_with("DB$"))
            {
                subs.push(tok.to_string());
            }
        }
    }
    // Keywords given to created tokens last only with PumpDuration$ (TokenEffectBase).
    match p.get("PumpDuration") {
        Some("UntilYourNextTurn") => {
            ab.durations.insert("yournextturn".into());
        }
        Some(_) => {
            ab.durations.insert("eot".into());
        }
        None => {}
    }
    if api == "DelayedTrigger" && p.is_true("ThisTurn") {
        ab.durations.insert("eot".into());
    }
    if p.is_true("ReplaceDying") || p.has("ReplaceDyingDefined") {
        ab.durations.insert("eot".into());
    }
    if api == "Charm" || api == "GenericChoice" {
        if let Some(c) = p.get("Choices") {
            subs.extend(c.split(',').map(|s| s.trim().to_string()));
        }
    }
    for s in subs {
        if !ctx.seen.insert(s.clone()) {
            continue;
        }
        let Some(text) = ctx.svar(&s).map(str::to_string) else {
            continue;
        };
        let sp = P(params(&text));
        if sp.api().is_none() {
            continue;
        }
        chain(ctx, &sp, ab, depth + 1);
    }
}

fn count_tok(ctx: &Ctx, v: &str) -> String {
    if let Ok(n) = v.parse::<i64>() {
        return n.to_string();
    }
    match ctx.svar(v) {
        Some(sv) if sv.starts_with("Number$") => sv[7..].trim().to_string(),
        Some(sv) if sv.contains("xPaid") => "X".into(),
        _ => "n".into(),
    }
}

fn effect_tags(ctx: &Ctx, api: &str, p: &P, ab: &mut Ability) {
    if api == "Effect" && p.get("Name").is_some_and(|n| n.contains("Emblem")) {
        ab.effects.push("emblem".into());
    } else if api == "Effect" {
        // An effect object: what it does is in the statics, triggers and replacement
        // effects it carries.
        let mut tags = Vec::new();
        for st in p.get("StaticAbilities").unwrap_or("").split(',') {
            let Some(sv) = ctx.svar(st.trim()) else {
                continue;
            };
            let sp = P(params(sv));
            let mode = sp.get("Mode").unwrap_or("");
            if sp.has("MayPlay") || sp.has("MayLookAt") {
                tags.push("mayplay".to_string());
            } else if mode == "Continuous" && (sp.has("Affected") || sp.has("AffectedDefined")) {
                tags.push("modify".to_string());
            } else {
                tags.extend(mapping::forge_effect_static(mode));
            }
        }
        if p.has("Triggers") {
            tags.push("delayed".into());
        }
        if p.has("ReplacementEffects") {
            tags.push("effect".into());
        }
        if tags.is_empty() {
            tags.push("effect".into());
        }
        ab.effects.extend(tags);
    } else {
        for t in mapping::forge_effect(api, p) {
            ab.effects.push(t);
        }
    }
    // Things an Effect / Animate / Pump grant: keywords and abilities; a Debuff's
    // keywords are lost.
    if let Some(kws) = p
        .get("KW")
        .or(p.get("Keywords"))
        .or(p.get("AddKeywords"))
        .or(p.get("AddKWs"))
        .or(p.get("PumpKeywords"))
    {
        for k in kws.split('&') {
            let n = k.split(':').next().unwrap_or("").trim();
            if !n.is_empty() {
                if api == "Debuff" {
                    ab.loses.insert(mapping::keyword_name(Side::Forge, n));
                } else {
                    ab.grants.insert(mapping::keyword_name(Side::Forge, n));
                    ab.restrictions.extend(mapping::text_restrictions(k));
                }
            }
        }
    }
    loses(p, ab);
}

/// Keywords removed (`RemoveKeyword$`, `RemoveKeywords$`) and "loses all abilities"
/// (`RemoveAllAbilities$ True`).
fn loses(p: &P, ab: &mut Ability) {
    for key in ["RemoveKeyword", "RemoveKeywords"] {
        if let Some(kws) = p.get(key) {
            for k in kws.split('&') {
                let n = k.split(':').next().unwrap_or("").trim();
                if !n.is_empty() {
                    ab.loses.insert(mapping::keyword_name(Side::Forge, n));
                }
            }
        }
    }
    if p.is_true("RemoveAllAbilities") {
        ab.loses.insert("all".into());
    }
}

/// Whether a `ValidTgts$` names only players.
fn player_targets(p: &P) -> bool {
    p.get("ValidTgts").is_some_and(|t| {
        t.split(',')
            .all(|k| k.starts_with("Player") || k.starts_with("Opponent"))
    })
}

/// The players a defined-player parameter names, or the targeted players, or you.
fn defined_players(ctx: &Ctx, p: &P, key: &str) -> Vec<String> {
    match p.get(key) {
        Some(d) => mapping::forge_player(d, ctx.iter.as_deref()),
        None if player_targets(p) => vec!["target".into()],
        None => vec!["you".into()],
    }
}

/// The fields forge-compare-2 added, for one ability line: which player acts or chooses,
/// restrictions an effect object imposes, tokens, copy exceptions, created triggers.
fn extras(ctx: &Ctx, api: &str, p: &P, ab: &mut Ability) {
    // Which player.
    for t in mapping::forge_effect(api, p) {
        if !mapping::is_who_tag(&t) {
            continue;
        }
        if (api == "Sacrifice" && !p.has("SacValid")) || api == "SacrificeAll" {
            // "Sacrifice it", "sacrifice all ...": the objects, not a player's choice.
            continue;
        }
        if api == "GainControlVariant" {
            let w = match p.get("ChangeController") {
                Some("CardOwner") => vec!["each-player".to_string()],
                Some(d) => mapping::forge_player(d, ctx.iter.as_deref()),
                None => vec!["you".into()],
            };
            for w in w {
                ab.players.insert(format!("{t}@{w}"));
            }
            continue;
        }
        let key = match api {
            "Token" => "TokenOwner",
            "CopyPermanent" => "Controller",
            "GainControl" => "NewController",
            "ManifestDread" => "DefinedPlayer",
            _ if t == "search" => "DefinedPlayer",
            _ => "Defined",
        };
        // A copy's controller is `Controller$` or you, whatever the line targets.
        let who = if api == "CopyPermanent" {
            match p.get(key) {
                Some(d) => mapping::forge_player(d, ctx.iter.as_deref()),
                None => vec!["you".into()],
            }
        } else {
            defined_players(ctx, p, key)
        };
        for w in who {
            ab.players.insert(format!("{t}@{w}"));
        }
    }
    let other = |w: &String| w != "you";
    if api == "TwoPiles" {
        let sep = p.get("Separator").unwrap_or("You");
        for w in mapping::forge_player(sep, ctx.iter.as_deref()) {
            ab.players.insert(format!("separate@{w}"));
        }
        let ch = match p.get("Chooser") {
            Some(c) => mapping::forge_player(c, ctx.iter.as_deref()),
            None => defined_players(ctx, p, "Defined"),
        };
        for w in ch {
            ab.players.insert(format!("choosepile@{w}"));
        }
    } else {
        let mut choosers = Vec::new();
        if let Some(c) = p.get("Chooser") {
            choosers.extend(mapping::forge_player(c, ctx.iter.as_deref()));
        }
        if let Some(c) = p.get("AlternativeDecider") {
            choosers.extend(mapping::forge_player(c, ctx.iter.as_deref()));
        }
        if matches!(
            api,
            "ChooseCard"
                | "ChoosePlayer"
                | "ChooseType"
                | "ChooseColor"
                | "ChooseNumber"
                | "NameCard"
                | "GenericChoice"
                | "ChooseSource"
                | "ChooseEvenOdd"
                | "ChooseDirection"
        ) {
            choosers.extend(defined_players(ctx, p, "Defined"));
        }
        // A hidden-zone move without `Chooser$`: the fetching player (`DefinedPlayer$`,
        // you by default; a targeted player only names whose zone it is) chooses.
        if (api == "ChangeZone" && (p.has("ChangeType") || p.is_true("Hidden")))
            && !p.has("Chooser")
        {
            if let Some(d) = p.get("DefinedPlayer") {
                choosers.extend(mapping::forge_player(d, ctx.iter.as_deref()));
            }
        }
        for w in choosers.iter().filter(|w| other(w)) {
            ab.players
                .insert(format!("choose@{}", mapping::some_player(w)));
        }
    }
    if p.has("UnlessCost") {
        let payer = p.get("UnlessPayer").unwrap_or("TargetedController");
        for w in mapping::forge_player(payer, ctx.iter.as_deref())
            .iter()
            .filter(|w| other(w))
        {
            ab.players
                .insert(format!("unless@{}", mapping::some_player(w)));
        }
    }
    if let Some(d) = p.get("OptionalDecider") {
        if !matches!(d, "You" | "Controller" | "True") {
            for w in mapping::forge_player(d, ctx.iter.as_deref())
                .iter()
                .filter(|w| other(w))
            {
                ab.players
                    .insert(format!("unless@{}", mapping::some_player(w)));
            }
        }
    }
    // Restrictions and lost keywords an effect object's statics impose.
    if api == "Effect" {
        for st in p.get("StaticAbilities").unwrap_or("").split(',') {
            let Some(sv) = ctx.svar(st.trim()) else {
                continue;
            };
            let sp = P(params(sv));
            for m in sp.get("Mode").unwrap_or("").split(',') {
                ab.restrictions
                    .extend(mapping::forge_restriction_static(m.trim(), &sp));
            }
            for key in ["AddKeyword", "AddHiddenKeyword"] {
                if let Some(k) = sp.get(key) {
                    ab.restrictions.extend(mapping::text_restrictions(k));
                }
            }
            loses(&sp, ab);
        }
        for tr in p.get("Triggers").unwrap_or("").split(',') {
            if let Some(sv) = ctx.svar(tr.trim()) {
                let tp = P(params(sv));
                ab.created_triggers.insert(format!(
                    "delayed:{}",
                    mapping::canonical_trigger(&trigger_event(&tp))
                ));
            }
        }
    }
    // Created triggers.
    if api == "DelayedTrigger" {
        ab.created_triggers.insert(format!(
            "delayed:{}",
            mapping::canonical_trigger(&trigger_event(p))
        ));
    }
    if api == "ImmediateTrigger" {
        ab.created_triggers.insert("reflexive".into());
    }
    if let Some(at) = p.get("AtEOT") {
        ab.created_triggers.insert(
            if at.ends_with("Combat") {
                "delayed:endcombat"
            } else if at.ends_with("Upkeep") {
                "delayed:upkeep"
            } else {
                "delayed:endstep"
            }
            .into(),
        );
    } else if p.has("AtEOTTrig") {
        ab.created_triggers.insert("delayed:endstep".into());
    }
    if api == "Effect" {
        for r in p.get("ReplacementEffects").unwrap_or("").split(',') {
            if let Some(sv) = ctx.svar(r.trim()) {
                match P(params(sv)).get("Event") {
                    Some("Untap") => {
                        ab.restrictions.insert("cant:untap".into());
                    }
                    Some("Counter") => {
                        ab.restrictions.insert("cant:becountered".into());
                    }
                    _ => {}
                }
            }
        }
    }
    match api {
        "MustBlock" => {
            ab.restrictions.insert("must:block".into());
        }
        _ => {}
    }
    if p.is_true("NoPrevention") {
        ab.restrictions.insert("cant:prevent".into());
    }
    // Tokens.
    if api == "Token" {
        for name in p.get("TokenScript").unwrap_or("").split(',') {
            let name = name.trim();
            if name.is_empty() {
                continue;
            }
            ab.tokens.insert(forge_token(name, p));
        }
    }
    // Copy exceptions.
    if matches!(api, "CopyPermanent" | "Clone" | "CopySpellAbility") {
        // "except it has '... exile this token'": an ability the copy has.
        if p.has("AtEOTTrig") {
            ab.copy_except.insert("copy:abilities".into());
        }
        if let Some(kws) = p.get("AddKeywords") {
            for k in kws.split('&') {
                let n = k.split(':').next().unwrap_or("").trim();
                if !n.is_empty() {
                    ab.copy_except
                        .insert(format!("copy:kw:{}", mapping::keyword_name(Side::Forge, n)));
                }
            }
        }
        for (key, t) in [
            ("SetPower", "copy:pt"),
            ("SetToughness", "copy:pt"),
            ("AddTypes", "copy:types"),
            ("SetCreatureTypes", "copy:types"),
            ("RemoveCardTypes", "copy:types"),
            ("RemoveSubTypes", "copy:types"),
            ("SetColor", "copy:color"),
            ("AddColors", "copy:color"),
            ("AddTriggers", "copy:abilities"),
            ("AddStaticAbilities", "copy:abilities"),
            ("AddAbilities", "copy:abilities"),
            ("AddReplacementEffects", "copy:abilities"),
            ("GainThisAbility", "copy:abilities"),
            ("NewName", "copy:name"),
        ] {
            if p.has(key) {
                ab.copy_except.insert(t.into());
            }
        }
        if p.is_true("NonLegendary") {
            ab.copy_except.insert("copy:nonlegendary".into());
        }
    }
}

/// A token script's summary: `token:P/T keywords [ability kinds]` (see
/// [`mapping::token_token`]).
fn forge_token(name: &str, p: &P) -> String {
    let Some(face) = TOKENS.get().and_then(|t| t.get(name)) else {
        return format!("token:forge:{name}");
    };
    let mut pt = face.pt.clone().unwrap_or("-".into());
    if let (Some(pw), Some(th)) = (p.get("TokenPower"), p.get("TokenToughness")) {
        pt = format!(
            "{}/{}",
            mapping::forge_amount(pw),
            mapping::forge_amount(th)
        );
    }
    let sum = summarize_face(face);
    let mut kws = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for a in &sum.abilities {
        match a.kind {
            Kind::Keyword => {
                let k = a.keyword.clone().unwrap_or_default();
                if !(k.contains("cardname") || k.len() > 24) {
                    kws.insert(k);
                }
            }
            Kind::Activated if a.targets.is_empty() && a.effects.iter().any(|e| e == "mana") => {
                kinds.insert("mana".to_string());
            }
            k => {
                kinds.insert(k.name().to_string());
            }
        }
    }
    mapping::token_token(&pt, &kws, kinds)
}

fn static_effects(face: &ForgeFace, p: &P, ab: &mut Ability) {
    let modes = p.get("Mode").unwrap_or("?");
    for m in modes.split(',') {
        let m = m.trim();
        for t in mapping::forge_static(m, p) {
            ab.effects.push(t);
        }
    }
    let ctx = Ctx {
        face,
        seen: BTreeSet::new(),
        iter: None,
    };
    for k in AMOUNT_KEYS {
        if let Some(v) = p.get(k) {
            ctx.amount(v, &mut ab.numbers);
        }
    }
    if let Some(k) = p.get("AddKeyword") {
        for k in k.split('&') {
            let n = k.split(':').next().unwrap_or("").trim();
            if !n.is_empty() {
                ab.grants.insert(mapping::keyword_name(Side::Forge, n));
            }
        }
    }
    for m in modes.split(',') {
        ab.restrictions
            .extend(mapping::forge_restriction_static(m.trim(), p));
    }
    for key in ["AddKeyword", "AddHiddenKeyword"] {
        if let Some(k) = p.get(key) {
            ab.restrictions.extend(mapping::text_restrictions(k));
        }
    }
    loses(p, ab);
    ab.cda = p.is_true("CharacteristicDefining");
    if p.has("CheckSVar") || p.has("IsPresent") || p.has("Condition") {
        ab.raw.insert("condition".into());
    }
    // A continuous static whose only change is `AddSVar$` gives the affected cards a hint
    // for Forge's AI ("AE", "AITap"): no game effect.
    if p.has("AddSVar") && ab.effects == ["forge:Continuous"] {
        ab.raw.insert("ai-hint".into());
    }
}
