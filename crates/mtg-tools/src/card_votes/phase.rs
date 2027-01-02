//! phase.rs's card data (`card-data.json`) as facets.
//!
//! Abilities are chains (`sub_ability`) of effects; filters are `Typed` nodes with types, a
//! controller and properties; `ParentTarget` is what an earlier link of the chain targeted.
//! Cards the project parsed with warnings and abilities it marks as not understood are left out.
//! A card it marks as misparsed (`metadata.confirmed_misparse` names one thing that is wrong, such
//! as a dropped qualifier) is compared like the others: the rest of it may still be right.

use super::facet::{self, turn, Ab, Amt, Cx, Face, Feat};
use super::ours::{pt_text, step, zone_event};
use serde_json::Value as J;
use std::collections::HashMap;

/// Cards (each face is its own entry) by lower-case name, with the face's Oracle text.
pub fn load(path: &str) -> HashMap<String, (Face, String)> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let j: J = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut out = HashMap::new();
    for (k, c) in j.as_object().into_iter().flatten() {
        if !arr(&c["parse_warnings"]).is_empty() {
            continue;
        }
        let mut r = Reader::default();
        r.card(c);
        out.insert(
            k.to_lowercase(),
            (
                Face::new(&s(&c["name"]), r.out),
                s(&c["oracle_text"]).to_string(),
            ),
        );
    }
    out
}

fn arr(j: &J) -> &[J] {
    j.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn s(j: &J) -> &str {
    j.as_str().unwrap_or("")
}
/// A node's type: `{"type": ..}`, a bare word, or a one-key object (`{"Non": ..}`).
fn t(j: &J) -> &str {
    match j {
        J::String(x) => x,
        J::Object(m) => match m.get("type") {
            Some(J::String(x)) => x,
            _ if m.len() == 1 => m.keys().next().unwrap(),
            _ => "",
        },
        _ => "",
    }
}
/// The value of a one-key object.
fn one(j: &J) -> &J {
    match j {
        J::Object(m) if m.len() == 1 => m.values().next().unwrap(),
        _ => &J::Null,
    }
}
fn yes(j: &J) -> bool {
    j.as_bool() == Some(true)
}
fn walk<'a>(j: &'a J, f: &mut dyn FnMut(&'a J) -> bool) {
    match j {
        J::Object(m) => {
            if f(j) {
                for x in m.values() {
                    walk(x, f);
                }
            }
        }
        J::Array(a) => {
            for x in a {
                walk(x, f);
            }
        }
        _ => {}
    }
}
fn contains(j: &J, word: &str) -> bool {
    let mut found = false;
    walk(j, &mut |x| {
        found |= x["type"].as_str() == Some(word);
        !found
    });
    found
}

fn int(j: &J) -> Option<i64> {
    match t(j) {
        "Fixed" => j["value"].as_i64().or(j["data"].as_i64()),
        "" => j.as_i64(),
        _ => None,
    }
}
fn amt(j: &J) -> Amt {
    match int(j) {
        Some(n) => Amt::N(n),
        None if j.is_null() => Amt::Unknown,
        None => Amt::Dyn,
    }
}
fn op(c: &str) -> Option<&'static str> {
    Some(match c {
        "LE" => "<=",
        "GE" => ">=",
        "EQ" => "=",
        "LT" => "<",
        "GT" => ">",
        _ => return None,
    })
}
fn rel(c: &str) -> Feat {
    match c {
        "You" | "Controller" => Feat::one("you"),
        "Opponent" => Feat::one("opp"),
        "ScopedPlayer" => Feat::one("iter"),
        "TargetPlayer" | "TargetedPlayer" => Feat::one("target"),
        "DefendingPlayer" | "TriggeringPlayer" | "ActivePlayer" => Feat::one("that-player"),
        "ParentTargetController" => Feat::one("t-ctrl"),
        _ => Feat::unknown(),
    }
}
fn prefixed(p: &str, f: Feat) -> Feat {
    Feat {
        set: f
            .set
            .into_iter()
            .filter(|s| s != "any" && s != "each")
            .map(|s| format!("{p}{s}"))
            .collect(),
        open: f.open,
    }
}
fn prefixed_all(p: &str, f: Feat) -> Feat {
    Feat {
        set: f.set.into_iter().map(|s| format!("{p}{s}")).collect(),
        open: f.open,
    }
}
fn all(mut w: Feat) -> Feat {
    if w.set.remove("any") || w.set.is_empty() {
        w.add("each");
    }
    w
}
fn by(cx: &Cx, mut w: Feat) -> Feat {
    if let Some(b) = &cx.who {
        // Inside "each player ...", "you" is that player here.
        if w.set.remove("iter") || w.set.remove("you") {
            w.add(b.clone());
        }
    }
    w
}

fn filt(j: &J) -> Feat {
    match t(j) {
        "" | "Any" | "None" | "StackSpell" | "StackAbility" | "Card" => {
            match j["controller"].as_str() {
                Some(c) => prefixed("ctrl:", rel(c)),
                None => Feat::none(),
            }
        }
        "SelfRef" => Feat::one("self"),
        "AttachedTo" => Feat::one("attached"),
        "Player" => Feat::none(),
        "Or" | "And" => {
            let mut f = Feat::none();
            for x in arr(&j["filters"]) {
                f.join(filt(x));
            }
            f
        }
        "Not" => filt(&j["filter"]).negated(),
        "Named" | "HasName" => Feat::one("named"),
        "HasChosenName" => Feat::one("chosen"),
        "TrackedSetFiltered" => {
            let mut f = filt(&j["filter"]);
            f.open = true;
            f
        }
        "Typed" => {
            let mut f = Feat::none();
            for x in arr(&j["type_filters"]) {
                f.join(type_filter(x));
            }
            match &j["controller"] {
                J::String(c) => f.join(prefixed("ctrl:", rel(c))),
                J::Null => {}
                _ => f.open = true,
            }
            for p in arr(&j["properties"]) {
                f.join(prop(p));
                if t(p) == "InZone" && s(&p["zone"]) == "Hand" {
                    f.set.remove("ctrl:you");
                    f.set.remove("own:you");
                }
            }
            f
        }
        _ => Feat::unknown(),
    }
}

fn type_filter(x: &J) -> Feat {
    match x {
        J::String(w) => match w.as_str() {
            "Permanent" | "Card" | "Spell" | "Any" => Feat::none(),
            w => Feat::one(w.to_lowercase()),
        },
        _ => match t(x) {
            "Subtype" => Feat::one(s(one(x)).to_lowercase()),
            "Non" => type_filter(one(x)).negated(),
            "AnyOf" => {
                let mut f = Feat::none();
                for y in arr(one(x)) {
                    f.join(type_filter(y));
                }
                f
            }
            _ => Feat::unknown(),
        },
    }
}

fn prop(p: &J) -> Feat {
    let low = |j: &J| match j {
        J::String(x) => x.to_lowercase(),
        j => t(j).to_lowercase(),
    };
    let cmp = |what: &str| {
        let Some(o) = op(s(&p["comparator"])) else {
            return Feat::unknown();
        };
        let v = if p["value"].is_null() {
            &p["count"]
        } else {
            &p["value"]
        };
        let mut f = Feat::one(facet::cmp(what, o, int(v)));
        if int(v).is_none() {
            f.join(number(v));
        }
        f
    };
    match t(p) {
        "InZone" | "InAnyZone" => Feat::none(),
        "Another" => Feat::one("other"),
        "EnchantedBy" | "EquippedBy" => Feat::one("attached"),
        "AttachedTo" => Feat::one("attached"),
        "HasColor" => Feat::one(low(&p["color"])),
        "NotColor" => Feat::one(format!("!{}", low(&p["color"]))),
        "Owned" => prefixed("own:", rel(s(&p["controller"]))),
        "Cmc" => cmp("mv"),
        "PtComparison" => match s(&p["stat"]) {
            "Power" => cmp("power"),
            "Toughness" => cmp("toughness"),
            _ => Feat::unknown(),
        },
        "HasSupertype" => Feat::one(low(&p["value"])),
        "NotSupertype" => Feat::one(format!("!{}", low(&p["value"]))),
        "Attacking" => match &p["defender"] {
            J::Null => Feat::one("attacking"),
            _ => Feat::one("attacking"),
        },
        "WithKeyword" | "HasKeywordKind" => Feat::one(format!("kw:{}", facet::kw(t(&p["value"])))),
        "WithoutKeyword" | "WithoutKeywordKind" => {
            Feat::one(format!("!kw:{}", facet::kw(t(&p["value"]))))
        }
        "NonToken" => Feat::one("!token"),
        "Token" => Feat::one("token"),
        "Counters" => Feat::one("counter"),
        "Named" => Feat::one("named"),
        "ColorCount" => match (s(&p["comparator"]), p["count"].as_i64()) {
            ("EQ", Some(0)) => Feat::one("colorless"),
            ("EQ", Some(1)) => Feat::one("monocolored"),
            ("GE", Some(2)) => Feat::one("multicolored"),
            _ => Feat::unknown(),
        },
        "Tapped" => Feat::one("tapped"),
        "Untapped" => Feat::one("untapped"),
        "Blocking" | "BlockingSource" => Feat::one("blocking"),
        "IsCommander" => Feat::one("commander"),
        "IsChosenCreatureType" | "IsChosenColor" | "IsChosenCardType" => Feat::one("chosen"),
        "Historic" => Feat::one("historic"),
        "Modified" => Feat::one("modified"),
        "FaceDown" => Feat::one("facedown"),
        "EnteredThisTurn" => Feat::one("entered"),
        "BlockStatus" => Feat::one(low(&p["status"])),
        "Not" => prop(&p["prop"]).negated(),
        "AnyOf" => {
            let mut f = Feat::none();
            for x in arr(&p["props"]) {
                f.join(prop(x));
            }
            f
        }
        "HasAttachment" => Feat::one(if s(&p["kind"]) == "Aura" {
            "enchanted"
        } else {
            "equipped"
        }),
        _ => Feat::unknown(),
    }
}

/// What an amount measures, and the filters in it.
fn number(j: &J) -> Feat {
    let mut f = Feat::none();
    walk(j, &mut |x| {
        let k = x["type"].as_str().unwrap_or("");
        match k {
            "Power" => f.add("q:power"),
            "Toughness" => f.add("q:toughness"),
            "ObjectManaValue" | "SelfManaValue" => f.add("q:mv"),
            "LifeTotal" => f.add("q:life"),
            "HandSize" => f.add("q:hand"),
            "CountersOn" | "CountersOnObjects" => f.add("q:counters"),
            "PropertyAggregate" => match s(&x["property"]) {
                "Power" => f.add("q:power"),
                "Toughness" => f.add("q:toughness"),
                "ManaValue" => f.add("q:mv"),
                _ => {}
            },
            "ZoneCardCount" => {
                for c in arr(&x["card_types"]) {
                    f.join(type_filter(c));
                }
                match s(&x["scope"]) {
                    "Controller" => f.add("own:you"),
                    "Opponents" => f.add("own:opp"),
                    _ => f.open = true,
                }
            }
            "GraveyardSize" => {
                if t(&x["player"]) == "Controller" {
                    f.add("own:you");
                }
            }
            "Typed" | "Or" | "And" | "SelfRef" => {
                f.join(filt(x));
                return false;
            }
            ""
            | "Ref"
            | "Fixed"
            | "Multiply"
            | "Offset"
            | "Sum"
            | "Difference"
            | "ObjectCount"
            | "ClampMin"
            | "DivideRounded"
            | "Variable"
            | "EventContextAmount"
            | "UpTo"
            | "Controller"
            | "Objects"
            | "PreviousEffectAmount"
            | "CostXPaid"
            | "Quantity" => {}
            _ => f.open = true,
        }
        true
    });
    f
}

/// What a condition tests. Conditions have many shapes: only these are compared, and
/// even those say nothing about what is missing.
fn cond(c: &J) -> Feat {
    match t(c) {
        "QuantityComparison" | "QuantityCheck" | "OnlyIfQuantity" => {
            let mut f = number(&c["lhs"]);
            f.join(number(&c["rhs"]));
            f
        }
        "And" | "Or" => {
            let mut f = Feat::none();
            for x in arr(&c["conditions"]) {
                f.join(cond(x));
            }
            f
        }
        "Not" => cond(&c["condition"]).another_turn(),
        "ControlsType" | "IsPresent" => {
            let mut f = filt(&c["filter"]);
            f.add("p-controls");
            f
        }
        "DuringYourTurn" => turn("you"),
        "DuringOpponentsTurn" => turn("opp"),
        "DuringPlayersTurn" => turn(match t(&c["player"]) {
            "Controller" => "you",
            "Opponent" => "opp",
            _ => "that",
        }),
        "EffectOutcome" | "WhenYouDo" => Feat::none(),
        "TargetMatchesFilter"
        | "SourceMatchesFilter"
        | "ZoneChangeObjectMatchesFilter"
        | "RecipientMatchesFilter" => filt(&c["filter"]),
        "SourceIsTapped" => Feat::one("tapped"),
        _ => Feat::unknown(),
    }
}

#[derive(Default)]
struct Reader {
    out: Vec<Ab>,
    inner: Vec<(&'static str, J)>,
    /// Targets seen in this ability: what `ParentTarget` can be.
    targets: usize,
}

impl Reader {
    fn card(&mut self, c: &J) {
        for a in arr(&c["triggers"]) {
            self.trig(a, false);
        }
        // A modal spell's modes are top-level spell abilities.
        let abs = arr(&c["abilities"]);
        let spells = abs.iter().filter(|a| s(&a["kind"]) == "Spell").count();
        let mut modal: Option<Ab> = None;
        for a in abs {
            if s(&a["kind"]) == "Spell" && spells > 1 {
                let ab = modal.get_or_insert_with(|| Ab::new("spell", false, ""));
                self.targets = 0;
                self.chain(a, &Cx::default(), ab);
                continue;
            }
            self.ability(a, false);
        }
        if let Some(mut ab) = modal {
            if !c["modal"].is_null() {
                ab.add("modes", spells.to_string());
            }
            self.push(ab);
        }
        for a in arr(&c["static_abilities"]) {
            self.stat(a, false);
        }
        for a in arr(&c["replacements"]) {
            self.repl(a);
        }
    }

    fn push(&mut self, ab: Ab) {
        self.out.push(ab);
        for (k, j) in std::mem::take(&mut self.inner) {
            match k {
                "t" => self.trig(&j, true),
                "a" => self.ability(&j, true),
                _ => self.stat(&j, true),
            }
        }
    }

    fn ability(&mut self, a: &J, nested: bool) {
        // Keyword abilities written out (equip, cycling): keywords elsewhere.
        if matches!(
            t(&a["ability_tag"]),
            "Equip" | "Cycling" | "Backup" | "Evolve" | "Modular" | "Augment" | "Outlast"
        ) {
            return;
        }
        let kind = if s(&a["kind"]) == "Activated" {
            "activated"
        } else {
            "spell"
        };
        let mut ab = Ab::new(kind, nested, s(&a["description"]));
        self.targets = 0;
        if kind == "activated" {
            cost(&a["cost"], &mut ab, "cost");
            match a["activation_zone"].as_str() {
                Some(z) => ab.add("zone", z.to_lowercase()),
                None => ab.add("zone", "battlefield"),
            }
            for r in arr(&a["activation_restrictions"]) {
                match t(r) {
                    "AsSorcery" => {
                        // Loyalty abilities carry it too.
                        if t(&a["cost"]) != "Loyalty" {
                            ab.add("act", "sorcery");
                        }
                    }
                    "OnlyOnceEachTurn" => ab.add("act", "perturn1"),
                    "OnlyOnce" => ab.add("act", "total"),
                    "DuringYourTurn" => ab.add("act", "yourturn"),
                    "DuringYourUpkeep" => ab.add("act", "upkeep"),
                    "RequiresCondition" => {
                        ab.add("act", "if");
                        ab.doubt("flt");
                    }
                    "AsInstant" => {}
                    _ => ab.add("act", "window"),
                }
            }
            if !a["ability_tag"].is_null() {
                ab.doubt("act");
            }
        }
        self.chain(a, &Cx::default(), &mut ab);
        if contains(a, "Unimplemented") || contains(a, "Unrecognized") {
            unsure(&mut ab);
        }
        self.push(ab);
    }

    fn trig(&mut self, a: &J, nested: bool) {
        let mut ab = Ab::new("triggered", nested, s(&a["description"]));
        self.targets = 0;
        self.event(a, &mut ab, "");
        let zs = arr(&a["trigger_zones"]);
        if zs.is_empty() {
            ab.doubt("zone");
        }
        for z in zs {
            ab.add("zone", s(z).to_lowercase());
        }
        match &a["condition"] {
            J::Null => ab.add("iif", "no"),
            c => {
                // "EventTime": a condition of the event itself, not an intervening "if".
                if t(c) == "EventTime" {
                    ab.add("iif", "no");
                    ab.doubt("iif");
                    ab.feat("flt", cond(&c["condition"]));
                } else {
                    ab.add("iif", "yes");
                    ab.feat("flt", cond(c));
                }
                if matches!(
                    t(c),
                    "MinCoAttackers" | "ActivatedAbilityIsNonMana" | "SourceInZone"
                ) {
                    ab.doubt("iif");
                }
            }
        }
        match t(&a["constraint"]) {
            "OncePerTurn" => ab.add("act", "perturn1"),
            "" | "OnlyDuringYourTurn" => {}
            _ => {
                ab.doubt("act");
                ab.doubt("ts");
                ab.doubt("iif");
            }
        }
        let mut cx = Cx::default();
        // The flag repeats the one on the executed ability, except where only it is set.
        if yes(&a["optional"]) && !yes(&a["execute"]["optional"]) {
            cx.may = true;
        }
        if !a["unless_pay"].is_null() {
            self.unless(&a["unless_pay"], &cx, &mut ab);
        }
        self.chain(&a["execute"], &cx, &mut ab);
        if contains(a, "Unimplemented") || contains(a, "Unrecognized") {
            unsure(&mut ab);
        }
        self.push(ab);
    }

    fn unless(&mut self, u: &J, cx: &Cx, ab: &mut Ab) {
        let w = by(cx, self.who(&u["payer"]));
        ab.feat("payer", w);
        cost(&u["cost"], ab, "pay");
        if t(&u["cost"]) != "Mana" {
            pay_open(ab);
        }
    }

    fn event(&mut self, a: &J, ab: &mut Ab, pre: &str) {
        let k = |x: &str| format!("{pre}{x}");
        let card = &a["valid_card"];
        let subj = |ab: &mut Ab, j: &J| {
            let f = if j.is_null() { Feat::none() } else { filt(j) };
            if pre.is_empty() {
                ab.feat("flt", f.clone());
            }
            ab.feat(&k("ts"), f);
        };
        let player = |me: &mut Reader, ab: &mut Ab| {
            let w = if a["valid_target"].is_null() {
                Feat::unknown()
            } else {
                let mut w = me.who(&a["valid_target"]);
                if w.set.remove("player") || w.set.remove("target") {
                    w.add("any");
                }
                w
            };
            ab.feat(&k("tw"), w);
        };
        let zone = |x: &J| match x.as_str() {
            Some(z) => z.to_lowercase(),
            None => "any".into(),
        };
        let m = t(&a["mode"]);
        let simple = match m {
            "Attacks" | "AttackersDeclared" => "attacks",
            "Blocks" => "blocks",
            "BecomesBlocked" => "blocked",
            "Taps" => "tapped",
            "Untaps" => "untapped",
            "TurnFaceUp" => "faceup",
            "DamageReceived" => "dealtdamage",
            "LeavesBattlefield" => "ltb",
            "Transformed" => "transforms",
            _ => "",
        };
        if !simple.is_empty() {
            ab.add(&k("ev"), simple);
            subj(ab, card);
            if m == "DamageReceived" && card.is_null() {
                ab.doubt(&k("ts"));
            }
            return;
        }
        match m {
            "ChangesZone" | "ChangesZoneAll" => {
                let (f, to) = (zone(&a["origin"]), zone(&a["destination"]));
                if a["zone_change_clauses"].is_null() && a["origin_zones"].is_null() {
                    ab.add(&k("ev"), zone_event(&f, &to));
                } else {
                    ab.doubt(&k("ev"));
                }
                subj(ab, card);
            }
            "EntersOrAttacks" => {
                ab.add(&k("ev"), "etb");
                ab.add(&k("ev"), "attacks");
                subj(ab, card);
            }
            "Phase" => {
                let st = match s(&a["phase"]) {
                    "BeginCombat" => "combat",
                    "EndCombat" => "endcombat",
                    "PreCombatMain" => "main1",
                    "PostCombatMain" => "main2",
                    p => step(p),
                };
                ab.add(&k("ev"), format!("step:{st}"));
                match t(&a["constraint"]) {
                    "OnlyDuringYourTurn" => ab.add(&k("tw"), "you"),
                    "OnlyDuringOpponentsTurn" => ab.add(&k("tw"), "opp"),
                    "" if a["valid_target"].is_null() => ab.add(&k("tw"), "any"),
                    _ => player(self, ab),
                }
            }
            "SpellCast" => {
                ab.add(&k("ev"), "cast");
                player(self, ab);
                subj(ab, card);
                if !a["spell_cast_origin"].is_null() {
                    ab.doubt("flt");
                }
            }
            "DamageDone" | "DamageDoneOnceByController" => {
                ab.add(
                    &k("ev"),
                    if s(&a["damage_kind"]) == "CombatOnly" {
                        "combatdamage"
                    } else {
                        "damage"
                    },
                );
                subj(ab, &a["valid_source"]);
                let to = &a["valid_target"];
                match t(to) {
                    "" => ab.add(&k("to"), "any"),
                    "Player" => ab.add(&k("to"), "p:any"),
                    "Controller" => ab.add(&k("to"), "p:you"),
                    "Opponent" => ab.add(&k("to"), "p:opp"),
                    "Typed" if arr(&to["type_filters"]).is_empty() => {
                        ab.feat(&k("to"), prefixed_all("p:", rel(s(&to["controller"]))))
                    }
                    "Typed" => {
                        ab.add(&k("to"), "object");
                        ab.feat("flt", filt(to));
                    }
                    _ => ab.doubt(&k("to")),
                }
            }
            "YouAttack" => {
                ab.add(&k("ev"), "attacks");
                ab.add(&k("tw"), "you");
                subj(ab, card);
                ab.doubt(&k("ts"));
            }
            "CounterAdded" | "CounterRemoved" => {
                if !a["saga_chapter"].is_null() {
                    ab.add(&k("ev"), "chapter");
                    return;
                }
                ab.add(
                    &k("ev"),
                    if m == "CounterAdded" {
                        "counters+"
                    } else {
                        "counters-"
                    },
                );
                subj(ab, card);
            }
            "Drawn" => {
                ab.add(&k("ev"), "draw");
                player(self, ab);
            }
            "Discarded" | "DiscardedAll" => {
                ab.add(&k("ev"), "discard");
                player(self, ab);
                subj(ab, card);
            }
            "Sacrificed" | "SacrificedOnce" => {
                ab.add(&k("ev"), "sacrificed");
                player(self, ab);
                subj(ab, card);
            }
            "Cycled" => {
                ab.add(&k("ev"), "cycled");
                player(self, ab);
                subj(ab, card);
            }
            "LifeGained" | "LifeLost" => {
                ab.add(
                    &k("ev"),
                    if m == "LifeGained" {
                        "gainlife"
                    } else {
                        "loselife"
                    },
                );
                player(self, ab);
            }
            "BecomesTarget" => {
                ab.add(&k("ev"), "target");
                subj(ab, card);
                ab.doubt(&k("tw"));
            }
            "LandPlayed" => {
                ab.add(&k("ev"), "playland");
                player(self, ab);
                subj(ab, card);
            }
            "TapsForMana" => {
                ab.add(&k("ev"), "tapmana");
                player(self, ab);
                subj(ab, card);
            }
            x => {
                let x = x.to_string();
                ab.doubt(&k("ev"));
                ab.doubt(&k("tw"));
                ab.doubt(&k("ts"));
                ab.doubt("flt");
                ab.add("?", format!("T:{x}"));
            }
        }
    }

    fn who(&mut self, j: &J) -> Feat {
        match t(j) {
            "Controller" | "OriginalController" => Feat::one("you"),
            "Opponent" => Feat::one("opp"),
            "All" => Feat::one("each"),
            "Player" => Feat::one("target"),
            "ScopedPlayer" => Feat::one("iter"),
            "TriggeringPlayer" | "DefendingPlayer" => Feat::one("that-player"),
            "ParentTargetController" | "ParentObjectTargetController" | "ParentTargetOwner" => {
                if self.targets > 0 {
                    Feat::one("t-ctrl")
                } else {
                    Feat::unknown()
                }
            }
            "ParentTarget" | "TargetPlayer" if self.targets > 0 => Feat::one("target"),
            "AllExcept" => match t(&j["exclude"]) {
                "Controller" => Feat::one("opp"),
                "TriggeringPlayer" => Feat::one("not-that"),
                _ => Feat::unknown(),
            },
            "AttachedTo" => Feat::one("attached"),
            "Typed" if arr(&j["type_filters"]).is_empty() && arr(&j["properties"]).is_empty() => {
                rel(s(&j["controller"]))
            }
            _ => Feat::unknown(),
        }
    }

    /// A player an effect names in its `target`: a player filter there is a target.
    fn patient(&mut self, j: &J, cx: &Cx, timing_later: bool, ab: &mut Ab) -> Feat {
        if j.is_null() {
            return by(cx, Feat::one("you"));
        }
        let is_target = t(j) == "Player"
            || (t(j) == "Typed" && arr(&j["type_filters"]).is_empty() && !timing_later);
        if is_target {
            let f = if s(&j["controller"]) == "Opponent" {
                "p:opp"
            } else {
                "player"
            };
            self.targets += 1;
            ab.add("tgt", f);
            ab.add("flt", f);
            ab.add("tnum", "1..1");
            if s(&j["controller"]) != "Opponent" && t(j) == "Typed" {
                ab.doubt("tgt");
                ab.doubt("flt");
            }
            return Feat::one("target");
        }
        by(cx, self.who(j))
    }

    /// The object an effect acts on.
    fn object(&mut self, a: &J, j: &J, ab: &mut Ab, each: bool) -> Feat {
        match t(j) {
            "SelfRef" => Feat::one("self"),
            "AttachedTo" => Feat::one("attached"),
            "ParentTarget" | "ParentTargetSlot" | "Target" => {
                Feat::one(if self.targets > 0 { "target" } else { "prev" })
            }
            "TriggeringSource" | "EventTarget" | "EventSource" => Feat::one("that"),
            "TrackedSet" | "TrackedSetFiltered" | "LastCreated" | "ExiledBySource" | "None" => {
                Feat::one("prev")
            }
            "Typed" | "Or" | "And" | "StackSpell" | "Any" | "Player" => {
                let f = filt(j);
                let attached = f.set.contains("attached");
                if each || attached {
                    let mut f = f;
                    if attached {
                        f.set.remove("attached");
                        f.set.remove("creature");
                        f.set.remove("land");
                        f.set.remove("artifact");
                        return Feat::one("attached");
                    }
                    ab.feat("flt", f);
                    return Feat::one("each");
                }
                if s(&a["target_choice_timing"]) == "Resolution" {
                    ab.feat("flt", f);
                    return Feat::one("some");
                }
                self.target(a, j, ab);
                Feat::one("target")
            }
            _ => Feat::unknown(),
        }
    }

    fn target(&mut self, a: &J, j: &J, ab: &mut Ab) {
        self.targets += 1;
        let mut f = filt(j);
        match t(j) {
            "Any" => f.add("any"),
            "Player" => f.add("player"),
            "Or" => {
                for x in arr(&j["filters"]) {
                    if t(x) == "Player" {
                        f.add("player");
                    }
                    if t(x) == "Typed" && arr(&x["type_filters"]).is_empty() {
                        f.open = true;
                    }
                }
            }
            "Typed" if arr(&j["type_filters"]).is_empty() => f.open = true,
            _ => {}
        }
        ab.feat("flt", f.clone());
        ab.feat("tgt", f);
        let m = &a["multi_target"];
        let n = if m.is_null() {
            "1..1".to_string()
        } else {
            let lo = m["min"].as_i64().unwrap_or(0);
            match (&m["max"], int(&m["max"])) {
                (J::Null, _) => format!("{lo}..n"),
                (_, Some(n)) => format!("{lo}..{n}"),
                _ => {
                    ab.doubt("tnum");
                    return;
                }
            }
        };
        if yes(&a["optional_targeting"]) {
            ab.add("tnum", "0..1");
        } else {
            ab.add("tnum", n);
        }
    }

    fn chain(&mut self, a: &J, cx: &Cx, ab: &mut Ab) {
        let mut cur = a;
        let mut cx = cx.clone();
        // "You may ...": the links that only happen with it stay optional; the others of the
        // chain are separate instructions.
        loop {
            if cur.is_null() {
                return;
            }
            let c = &cur["condition"];
            let mut here = cx.clone();
            match t(c) {
                "" => here.may = false || cx.may && std::ptr::eq(cur, a),
                "EffectOutcome" | "WhenYouDo" => here.may = true,
                "Not" if t(&c["condition"]) == "EffectOutcome" => {
                    ab.doubt("may");
                }
                "ConditionInstead" => {
                    here.cond = true;
                    ab.doubt("flt");
                    ab.doubt("eff");
                }
                _ => {
                    here.cond = true;
                    ab.feat("flt", cond(c));
                }
            }
            if yes(&cur["optional"]) {
                here.may = true;
                let p = &cur["optional_player"];
                let w = if p.is_null() {
                    Feat::one("you")
                } else {
                    self.who(p)
                };
                ab.feat("mayby", by(&here, w));
            }
            let ps = &cur["player_scope"];
            if !ps.is_null() {
                let w = self.who(ps);
                here.who = if w.open || w.set.len() != 1 {
                    Some("?".into())
                } else {
                    w.set.into_iter().next()
                };
            } else if !std::ptr::eq(cur, a) {
                // Later links say their own players, or use ScopedPlayer.
                here.who = here.who.clone();
            }
            if !cur["unless_pay"].is_null() {
                self.unless(&cur["unless_pay"], &here, ab);
            }
            if !cur["repeat_for"].is_null() {
                ab.feat("flt", number(&cur["repeat_for"]));
            }
            if !cur["modal"].is_null() {
                let ms = arr(&cur["mode_abilities"]);
                ab.add("modes", ms.len().to_string());
                for m in ms {
                    self.chain(m, &here, ab);
                }
            } else {
                self.effect(cur, &here, ab);
            }
            if let Some(d) = tok_dur(&cur["duration"]) {
                if d == "?" {
                    ab.doubt("dur");
                } else {
                    ab.add("dur", d);
                }
            }
            if !cur["else_ability"].is_null() {
                let mut c2 = cx.clone();
                c2.cond = here.cond;
                self.chain(&cur["else_ability"], &c2, ab);
            }
            if here.who.is_some() {
                cx.who = here.who.clone();
            }
            cur = &cur["sub_ability"];
        }
    }

    fn effect(&mut self, a: &J, cx: &Cx, ab: &mut Ab) {
        let e = &a["effect"];
        let k = t(e);
        let later = s(&a["target_choice_timing"]) == "Resolution";
        const PLAYER: &[(&str, &str, &str)] = &[
            ("Draw", "draw", "count"),
            ("Mill", "mill", "count"),
            ("Scry", "scry", "count"),
            ("Surveil", "surveil", "count"),
            ("LoseLife", "loselife", "amount"),
            ("GainLife", "gainlife", "amount"),
            ("Discard", "discard", "count"),
            ("GainEnergy", "pcounters", "amount"),
            ("GivePlayerCounter", "pcounters", "count"),
        ];
        if let Some((_, kind, n)) = PLAYER.iter().find(|p| p.0 == k) {
            let p = if k == "GainLife" {
                &e["player"]
            } else {
                &e["target"]
            };
            let w = self.patient(p, cx, later, ab);
            ab.feat("flt", number(&e[*n]));
            if !e["filter"].is_null() {
                ab.feat("flt", filt(&e["filter"]));
            }
            ab.eff(cx, kind, Some(all(w)), None, Some(amt(&e[*n])));
            return;
        }
        const BARE: &[(&str, &str)] = &[
            ("WinTheGame", "win"),
            ("LoseTheGame", "lose"),
            ("ExtraTurn", "extraturn"),
            ("BecomeMonarch", "monarch"),
        ];
        if let Some((_, kind)) = BARE.iter().find(|p| p.0 == k) {
            let w = self.patient(&e["target"], cx, later, ab);
            ab.eff(cx, kind, Some(all(w)), None, None);
            return;
        }
        const OBJ: &[(&str, &str, bool)] = &[
            ("Destroy", "destroy", false),
            ("DestroyAll", "destroy", true),
            ("Bounce", "tohand", false),
            ("BounceAll", "tohand", true),
            ("Counter", "counter", false),
            ("CopySpell", "copyspell", false),
            ("Transform", "transform", false),
            ("Regenerate", "regenerate", false),
            ("PhaseOut", "phaseout", false),
            ("Goad", "goad", false),
        ];
        if let Some((_, kind, each)) = OBJ.iter().find(|p| p.0 == k) {
            let each = *each || t(&e["scope"]) == "All";
            let o = self.object(a, &e["target"], ab, each);
            ab.eff(cx, kind, None, Some(o), None);
            return;
        }
        const KWA: &[(&str, &str)] = &[
            ("Proliferate", "proliferate"),
            ("Investigate", "investigate"),
            ("Connive", "connive"),
            ("Explore", "explore"),
            ("Amass", "amass"),
            ("RingTemptsYou", "ringtempts"),
            ("Populate", "populate"),
            ("Bolster", "bolster"),
            ("Discover", "discover"),
        ];
        if let Some((_, kind)) = KWA.iter().find(|p| p.0 == k) {
            ab.eff(cx, kind, None, None, None);
            return;
        }
        match k {
            "" | "Shuffle" | "Choose" | "NoOp" => {}
            "TargetOnly" => {
                self.target(a, &e["target"], ab);
            }
            "ChangeZone" | "ChangeZoneAll" => {
                let kind = match s(&e["destination"]) {
                    "Hand" => "tohand",
                    "Exile" => "exile",
                    "Battlefield" => "tobf",
                    "Library" => "tolib",
                    "Graveyard" => "togy",
                    _ => {
                        ab.eff_unknown("A:ChangeZone");
                        return;
                    }
                };
                let from = s(&e["origin"]);
                if from == "Library" {
                    // What a search found.
                    ab.doubt(&format!("eff:{kind}"));
                    ab.eff(cx, kind, None, Some(Feat::unknown()), None);
                    return;
                }
                let j = &e["target"];
                let o = if t(j) == "Any" {
                    Feat::unknown()
                } else {
                    self.object(a, j, ab, k == "ChangeZoneAll")
                };
                // A card from a hidden zone is chosen, never targeted.
                let o = if from == "Hand" && o.set.contains("target") {
                    ab.doubt("tgt");
                    ab.doubt("tnum");
                    Feat::one("some")
                } else {
                    o
                };
                ab.eff(cx, kind, None, Some(o), None);
                // `enters_under` is "You", the default (`Ab::finish`), on all but four cards.
                ab.doubt("under");
            }
            "PutAtLibraryPosition" => {
                let j = &e["target"];
                let o = if t(j) == "Any" {
                    Feat::unknown()
                } else {
                    self.object(a, j, ab, false)
                };
                ab.eff(cx, "tolib", None, Some(o), None);
                ab.doubt("tgt");
                ab.doubt("tnum");
            }
            "DealDamage" => {
                let j = &e["target"];
                ab.feat("flt", number(&e["amount"]));
                let player = matches!(
                    t(j),
                    "Controller"
                        | "ParentTargetController"
                        | "TriggeringPlayer"
                        | "ScopedPlayer"
                        | "DefendingPlayer"
                        | "ParentTargetOwner"
                        | "OriginalController"
                );
                let o = if player {
                    let w = self.who(j);
                    prefixed_all("p:", by(cx, w))
                } else {
                    self.object(a, j, ab, false)
                };
                ab.eff(cx, "damage", None, Some(o), Some(amt(&e["amount"])));
            }
            "DamageAll" => {
                ab.feat("flt", number(&e["amount"]));
                let mut o = self.object(a, &e["target"], ab, true);
                if !e["player_filter"].is_null() {
                    let mut w = self.who(&e["player_filter"]);
                    if w.set.remove("each") {
                        w.add("all");
                    }
                    o.join(prefixed_all("p:", w));
                }
                ab.eff(cx, "damage", None, Some(o), Some(amt(&e["amount"])));
            }
            "DamageEachPlayer" => {
                ab.feat("flt", number(&e["amount"]));
                let mut w = self.who(&e["player_filter"]);
                if w.set.remove("each") {
                    w.add("all");
                }
                ab.eff(
                    cx,
                    "damage",
                    None,
                    Some(prefixed_all("p:", w)),
                    Some(amt(&e["amount"])),
                );
            }
            "PutCounter" | "PutCounterAll" | "RemoveCounter" => {
                let o = self.object(a, &e["target"], ab, k == "PutCounterAll");
                ab.feat("flt", number(&e["count"]));
                let am = if k == "RemoveCounter" {
                    None
                } else {
                    Some(amt(&e["count"]))
                };
                let kind = if k == "RemoveCounter" {
                    "counters-"
                } else {
                    "counters+"
                };
                let am = if a["distribute"].is_null() { am } else { None };
                ab.eff(cx, kind, None, Some(o), am);
            }
            "SetTapState" => {
                let kind = if t(&e["state"]) == "Tap" {
                    "tap"
                } else {
                    "untap"
                };
                let o = self.object(a, &e["target"], ab, t(&e["scope"]) == "All");
                ab.eff(cx, kind, None, Some(o), None);
            }
            "Token" => {
                let w = if e["owner"].is_null() {
                    by(cx, Feat::one("you"))
                } else {
                    self.patient(&e["owner"], cx, later, ab)
                };
                ab.feat("flt", number(&e["count"]));
                ab.eff(cx, "token", Some(w), None, Some(amt(&e["count"])));
                if let (Some(p), Some(q)) = (int(&e["power"]), int(&e["toughness"])) {
                    if arr(&e["types"]).iter().any(|x| s(x) == "Creature") {
                        ab.add("tpt", format!("{p}/{q}"));
                    }
                }
                for w in arr(&e["keywords"]) {
                    ab.add("tkw", facet::kw(t(w)));
                }
                for x in arr(&e["static_abilities"]) {
                    self.inner.push(("s", x.clone()));
                }
            }
            "CopyTokenOf" => {
                let o = self.object(a, &e["target"], ab, false);
                ab.eff(cx, "copytoken", None, Some(o), None);
            }
            "Sacrifice" => {
                let j = &e["target"];
                ab.feat("flt", number(&e["count"]));
                if matches!(t(j), "Typed" | "Or" | "And") {
                    ab.feat("flt", filt(j));
                    ab.eff(
                        cx,
                        "sacrifice",
                        Some(by(cx, Feat::one("you"))),
                        None,
                        Some(amt(&e["count"])),
                    );
                } else {
                    let o = self.object(a, j, ab, false);
                    ab.eff(cx, "sacrifice", None, Some(o), None);
                }
            }
            "Pump" | "PumpAll" => {
                let side = |x: &J| match t(x) {
                    "Fixed" => x["value"].as_i64(),
                    _ => None,
                };
                let o = self.object(a, &e["target"], ab, k == "PumpAll");
                for z in ["power", "toughness"] {
                    ab.feat("flt", number(&e[z]));
                }
                ab.add("pt", pt_text(side(&e["power"]), side(&e["toughness"])));
                ab.eff(cx, "pump", None, Some(o), None);
            }
            "GenericEffect" => {
                if !e["target"].is_null() && t(&e["target"]) != "ParentTarget" {
                    // The subject of the statics below.
                    let o = self.object(a, &e["target"], ab, false);
                    let _ = o;
                }
                for x in arr(&e["static_abilities"]) {
                    let o = self.affected(x, ab);
                    self.static_mode(x, &o, cx, ab);
                    if !x["condition"].is_null() {
                        ab.doubt("flt");
                    }
                }
                if let Some(d) = tok_dur(&e["duration"]) {
                    if d == "?" {
                        ab.doubt("dur");
                    } else {
                        ab.add("dur", d);
                    }
                }
            }
            "GainControl" | "GiveControl" => {
                let o = self.object(a, &e["target"], ab, false);
                let w = if k == "GainControl" {
                    Feat::one("you")
                } else {
                    self.patient(&e["recipient"], cx, later, ab)
                };
                ab.eff(cx, "gaincontrol", Some(w), Some(o), None);
            }
            "Mana" => ab.eff(cx, "mana", None, None, None),
            "SearchLibrary" => {
                let w = if e["target_player"].is_null() {
                    Feat::one("you")
                } else {
                    Feat::unknown()
                };
                let mut f = filt(&e["filter"]);
                f.set.remove("other");
                ab.feat("flt", f);
                ab.eff(cx, "search", Some(by(cx, w)), None, None);
                for k in ["tohand", "tobf", "togy", "exile", "tolib", "reveal"] {
                    ab.doubt(&format!("eff:{k}"));
                }
            }
            "RevealHand" => {
                let j = &e["target"];
                if matches!(t(j), "Player" | "Typed") {
                    self.patient(j, cx, later, ab);
                }
                ab.eff(cx, "revealhand", None, None, None);
                ab.doubt("flt");
                ab.doubt("eff");
            }
            "Dig" | "RevealTop" | "RevealUntil" | "ExileTop" | "ExileFromTopUntil"
            | "ChooseFromZone" => {
                ab.add("eff", "look");
                for k in [
                    "tohand", "tobf", "togy", "exile", "tolib", "reveal", "look", "play",
                ] {
                    ab.doubt(&format!("eff:{k}"));
                }
                if k != "ExileTop" {
                    ab.feat("flt", filt(&e["filter"]));
                    ab.doubt("flt");
                } else {
                    ab.eff(cx, "exile", None, Some(Feat::one("top")), None);
                }
            }
            "Fight" => {
                for j in [&e["target"], &e["subject"]] {
                    if matches!(t(j), "Typed" | "Or") {
                        self.target(a, j, ab);
                    }
                }
                ab.eff(cx, "fight", None, None, None);
            }
            "Attach" => ab.eff(cx, "attach", None, None, None),
            "PayCost" => {
                cost(&e["cost"], ab, "pay");
                let w = if e["payer"].is_null() {
                    Feat::one("you")
                } else {
                    self.who(&e["payer"])
                };
                ab.feat("payer", by(cx, w));
                if t(&e["cost"]) != "Mana" {
                    pay_open(ab);
                }
            }
            "CreateDelayedTrigger" => {
                let mut c = cx.clone();
                c.later = true;
                let d = &e["condition"];
                match t(d) {
                    "AtNextPhase" | "AtNextPhaseForPlayer" => {
                        let st = match s(&d["phase"]) {
                            "EndCombat" => "endcombat",
                            p => step(p),
                        };
                        ab.add("d-ev", format!("step:{st}"));
                    }
                    "WheneverEvent" | "WhenNextEvent" => {
                        self.event(&d["trigger"], ab, "d-");
                        ab.doubt("flt");
                        ab.doubt("d-tw");
                        ab.doubt("d-ts");
                    }
                    _ => {
                        ab.doubt("d-ev");
                        ab.doubt("d-ts");
                    }
                }
                self.chain(&e["effect"], &c, ab);
            }
            "PreventDamage" => {
                ab.eff(cx, "prevent", None, None, None);
                ab.doubt("flt");
                ab.doubt("tgt");
                ab.doubt("tnum");
                ab.doubt("dur");
            }
            "CastFromZone" | "GrantCastingPermission" => {
                let mut c = cx.clone();
                c.may = true;
                ab.eff(&c, "play", None, None, None);
                ab.doubt("flt");
                ab.doubt("dur");
            }
            "CreateEmblem" => {
                ab.eff(cx, "emblem", None, None, None);
                for x in arr(&e["triggers"]) {
                    self.inner.push(("t", x.clone()));
                }
                for x in arr(&e["statics"]) {
                    self.inner.push(("s", x.clone()));
                }
            }
            "AdditionalPhase" => ab.eff(cx, "extracombat", None, None, None),
            "MoveCounters" => ab.eff(cx, "movecounters", None, None, None),
            "BecomeCopy" => {
                ab.eff(cx, "becomecopy", None, None, None);
                ab.doubt("tgt");
                ab.doubt("tnum");
                ab.doubt("flt");
            }
            _ => {
                ab.eff_unknown(&format!("A:{k}"));
                unsure(ab);
            }
        }
    }

    /// The objects a static affects.
    fn affected(&mut self, x: &J, ab: &mut Ab) -> Feat {
        let j = &x["affected"];
        match t(j) {
            "SelfRef" => Feat::one("self"),
            "ParentTarget" => Feat::one(if self.targets > 0 { "target" } else { "prev" }),
            "TriggeringSource" => Feat::one("that"),
            "LastCreated" | "TrackedSet" => Feat::one("prev"),
            "Typed" | "And" | "Or" => {
                let mut f = filt(j);
                if f.set.remove("attached") {
                    return Feat::one("attached");
                }
                let me = f.set.contains("self");
                ab.feat("flt", f);
                if me && t(j) == "Or" {
                    let mut o = Feat::one("self");
                    o.add("each");
                    return o;
                }
                Feat::one(if me { "self" } else { "each" })
            }
            "" => {
                ab.doubt("flt");
                Feat::unknown()
            }
            _ => Feat::unknown(),
        }
    }

    fn static_mode(&mut self, x: &J, o: &Feat, cx: &Cx, ab: &mut Ab) {
        let m = &x["mode"];
        const T: &[(&str, &str)] = &[
            ("CantBlock", "cantblock"),
            ("CantAttack", "cantattack"),
            ("CantUntap", "cantuntap"),
            ("CantBeBlocked", "unblockable"),
            ("CantBeBlockedBy", "unblockable"),
            ("CantBeBlockedExceptBy", "unblockable"),
            ("CantBeBlockedByMoreThan", "unblockable"),
            ("MustAttack", "mustattack"),
            ("MustBlock", "mustblock"),
            ("MustBeBlocked", "mustbeblocked"),
            ("MustBeBlockedByAll", "mustbeblocked"),
            ("CantBeCountered", "uncounterable"),
            ("CanAttackWithDefender", "attackdefender"),
            ("Goaded", "goad"),
            ("ExtraBlockers", "extrablocks"),
            ("CantBeSacrificed", "cantsacrifice"),
        ];
        let n = t(m);
        if n == "Continuous" {
            self.mods(arr(&x["modifications"]), o, cx, ab);
            return;
        }
        if let Some((_, k)) = T.iter().find(|p| p.0 == n) {
            let f = &one(m)["filter"];
            if !f.is_null() {
                let f = filt(f);
                ab.feat(
                    "flt",
                    if n == "CantBeBlockedExceptBy" {
                        f.negated()
                    } else {
                        f
                    },
                );
            }
            ab.eff(cx, k, None, Some(o.clone()), None);
            return;
        }
        match n {
            "CantAttackOrBlock" => {
                ab.eff(cx, "cantattack", None, Some(o.clone()), None);
                ab.eff(cx, "cantblock", None, Some(o.clone()), None);
            }
            "ModifyCost" => {
                let v = one(m);
                ab.eff(cx, "costmod", None, None, None);
                walk(v, &mut |y| {
                    if matches!(y["type"].as_str(), Some("Typed" | "Or" | "And")) {
                        ab.feat("flt", filt(y));
                        return false;
                    }
                    true
                });
                ab.doubt("flt");
            }
            "NoMaximumHandSize" | "MaximumHandSize" => ab.eff(cx, "handsize", None, None, None),
            "MayPlayAdditionalLand" => ab.eff(cx, "landplays", None, None, None),
            "CantGainLife" => ab.eff(cx, "cantgainlife", None, None, None),
            "CantBeCast" => {
                ab.eff(cx, "cantcast", None, None, None);
                ab.doubt("flt");
            }
            _ => {
                ab.eff_unknown(&format!("S:{n}"));
                ab.doubt("flt");
            }
        }
    }

    fn mods(&mut self, l: &[J], o: &Feat, cx: &Cx, ab: &mut Ab) {
        let (mut p, mut q, mut pump) = (Some(0), Some(0), false);
        for m in l {
            let o = Some(o.clone());
            let v = &m["value"];
            match t(m) {
                "AddPower" => {
                    p = v.as_i64();
                    pump = true;
                }
                "AddToughness" => {
                    q = v.as_i64();
                    pump = true;
                }
                "AddDynamicPower" | "AddDynamicToughness" => {
                    if t(m) == "AddDynamicPower" {
                        p = None;
                    } else {
                        q = None;
                    }
                    ab.feat("flt", number(v));
                    pump = true;
                }
                "AddKeyword" => {
                    ab.add("kw", facet::kw(t(&m["keyword"])));
                    ab.eff(cx, "grant", None, o, None);
                }
                "RemoveKeyword" => {
                    ab.add("lose", facet::kw(t(&m["keyword"])));
                    ab.eff(cx, "losekw", None, o, None);
                }
                "RemoveAllAbilities" => ab.eff(cx, "loseall", None, o, None),
                "SetPower"
                | "SetToughness"
                | "SetDynamicPower"
                | "SetDynamicToughness"
                | "SetPowerDynamic"
                | "SetToughnessDynamic" => {
                    if !v.is_number() {
                        ab.feat("flt", number(v));
                    }
                    ab.eff(cx, "setpt", None, o, None);
                }
                "AddStaticMode" => {
                    let w = Feat {
                        ..o.clone().unwrap()
                    };
                    let fake = serde_json::json!({"mode": m["mode"], "modifications": []});
                    self.static_mode(&fake, &w, cx, ab);
                }
                "GrantAbility" => {
                    self.inner.push(("a", m["definition"].clone()));
                    ab.eff(cx, "grantability", None, o, None);
                }
                "GrantTrigger" => {
                    self.inner.push(("t", m["trigger"].clone()));
                    ab.eff(cx, "grantability", None, o, None);
                }
                "GrantStaticAbility" => {
                    self.inner.push(("s", m["definition"].clone()));
                    ab.eff(cx, "grantability", None, o, None);
                }
                "ChangeController" => ab.eff(cx, "gaincontrol", Some(Feat::one("you")), o, None),
                "AssignNoCombatDamage" => ab.eff(cx, "nocombatdamage", None, o, None),
                "SetColor" | "AddColor" | "AddChosenColor" => ab.eff(cx, "color", None, o, None),
                k if k.contains("Type") || k.contains("Subtype") || k.contains("Supertype") => {
                    ab.eff(cx, "types", None, o, None)
                }
                k => {
                    ab.eff_unknown(&format!("M:{k}"));
                    ab.doubt("flt");
                }
            }
        }
        if pump {
            ab.add("pt", pt_text(p, q));
            ab.eff(cx, "pump", None, Some(o.clone()), None);
        }
    }

    fn stat(&mut self, x: &J, nested: bool) {
        let mut ab = Ab::new("static", nested, s(&x["description"]));
        self.targets = 0;
        let c = &x["condition"];
        ab.add("sif", if c.is_null() { "no" } else { "yes" });
        if !c.is_null() {
            ab.feat("flt", cond(c));
        }
        for z in arr(&x["active_zones"]) {
            ab.add("zone", s(z).to_lowercase());
        }
        let o = self.affected(x, &mut ab);
        self.static_mode(x, &o, &Cx::default(), &mut ab);
        if contains(x, "Unimplemented") || contains(x, "Unrecognized") {
            unsure(&mut ab);
        }
        self.push(ab);
    }

    fn repl(&mut self, r: &J) {
        let mut ab = Ab::new("replacement", false, s(&r["description"]));
        self.targets = 0;
        let c = &r["condition"];
        ab.add("sif", if c.is_null() { "no" } else { "yes" });
        if !c.is_null() {
            ab.feat("flt", cond(c));
            ab.doubt("flt");
        }
        let ev = match (s(&r["event"]), s(&r["destination_zone"])) {
            ("Moved" | "ChangeZone", "Battlefield") => "r:enter",
            ("Moved" | "ChangeZone", _) => "r:move",
            ("DamageDone", _) => "r:damage",
            ("Draw", _) => "r:draw",
            ("AddCounter", _) => "r:counters",
            ("CreateToken", _) => "r:token",
            ("GainLife", _) => "r:gainlife",
            ("Destroy", _) => "r:destroy",
            _ => "",
        };
        if ev.is_empty() {
            ab.doubt("rev");
        } else {
            ab.add("rev", ev);
        }
        if ev == "r:enter" {
            ab.feat("flt", filt(&r["valid_card"]));
            let mut a = &r["execute"];
            while !a.is_null() {
                let e = &a["effect"];
                match t(e) {
                    "SetTapState" if t(&e["target"]) == "SelfRef" => {
                        ab.eff(&Cx::default(), "etapped", None, None, None)
                    }
                    "PutCounter" if t(&e["target"]) == "SelfRef" => {
                        ab.feat("flt", number(&e["count"]));
                        ab.eff(
                            &Cx::default(),
                            "ecounters",
                            None,
                            None,
                            Some(amt(&e["count"])),
                        );
                    }
                    "Choose" => {}
                    _ => unsure(&mut ab),
                }
                if !a["condition"].is_null() {
                    ab.doubt("flt");
                    ab.doubt("sif");
                }
                a = &a["sub_ability"];
            }
            if t(&r["mode"]) != "Mandatory" {
                unsure(&mut ab);
            }
        } else {
            ab.doubt("eff");
            ab.doubt("flt");
        }
        if contains(r, "Unimplemented") || contains(r, "Unrecognized") {
            unsure(&mut ab);
        }
        self.push(ab);
    }
}

/// Nothing is missing from this ability as far as we can tell.
fn unsure(ab: &mut Ab) {
    for k in ["eff", "flt", "tgt", "tnum", "sif", "iif", "*"] {
        ab.doubt(k);
    }
}

/// An action as a price: others write it as an instruction.
fn pay_open(ab: &mut Ab) {
    ab.doubt("pay");
    ab.doubt("payer");
    for k in [
        "sacrifice",
        "discard",
        "exile",
        "counters-",
        "counters+",
        "tap",
        "tohand",
        "loselife",
        "mill",
        "damage",
        "reveal",
        "untap",
    ] {
        ab.doubt(&format!("eff:{k}"));
    }
}

fn tok_dur(d: &J) -> Option<&'static str> {
    Some(match t(d) {
        "" | "Permanent" => return None,
        "UntilEndOfTurn" => "eot",
        "UntilEndOfCombat" => "combat",
        "UntilHostLeavesPlay" | "WhileHostOnBattlefield" => "whilesource",
        "WhileControllingHost" => "whilecontrol",
        "UntilNextTurnOf" if contains(d, "Controller") => "yournextturn",
        "UntilEndOfNextTurnOf" if contains(d, "Controller") => "endofyournext",
        _ => "?",
    })
}

fn cost(c: &J, ab: &mut Ab, key: &str) {
    let n = |j: &J| match int(j) {
        Some(n) => n.to_string(),
        None => "dyn".into(),
    };
    let mana = |ab: &mut Ab, m: &J| {
        if t(m) != "Cost" {
            ab.doubt(key);
            return;
        }
        let mut syms = Vec::new();
        for x in arr(&m["shards"]) {
            syms.push(
                match s(x) {
                    "White" => "W",
                    "Blue" => "U",
                    "Black" => "B",
                    "Red" => "R",
                    "Green" => "G",
                    "Colorless" => "C",
                    "X" => "X",
                    "Snow" => "S",
                    _ => {
                        ab.doubt(key);
                        return;
                    }
                }
                .to_string(),
            );
        }
        ab.add(
            key,
            format!(
                "mana:{}",
                facet::mana_text(m["generic"].as_i64().unwrap_or(0), syms)
            ),
        );
    };
    let tok = match t(c) {
        "" => return,
        "Composite" => {
            for x in arr(&c["costs"]) {
                cost(x, ab, key);
            }
            return;
        }
        "Mana" => {
            mana(ab, &c["cost"]);
            return;
        }
        "Tap" => "tap".to_string(),
        "Untap" => "untap".into(),
        "Loyalty" => format!("loyalty{}", c["amount"].as_i64().unwrap_or(0)),
        "Sacrifice" => {
            if t(&c["target"]) == "SelfRef" {
                "sac-self".into()
            } else {
                ab.feat("cflt", filt(&c["target"]));
                match c["count"].as_i64() {
                    Some(n) => format!("sac{n}"),
                    None => {
                        ab.doubt(key);
                        return;
                    }
                }
            }
        }
        "Discard" => {
            if yes(&c["self_ref"]) {
                "discard-self".into()
            } else {
                ab.feat("cflt", filt(&c["filter"]));
                format!("discard{}", n(&c["count"]))
            }
        }
        "Exile" => {
            if t(&c["filter"]) == "SelfRef" {
                "exile-self".into()
            } else {
                ab.feat("cflt", filt(&c["filter"]));
                format!("exile{}", n(&c["count"]))
            }
        }
        "RemoveCounter" => format!("counters-{}", n(&c["count"])),
        "PayLife" => format!("life{}", n(&c["amount"])),
        "PayEnergy" => format!("energy{}", n(&c["amount"])),
        "TapCreatures" => {
            ab.feat("cflt", filt(&c["filter"]));
            match c["requirement"]["count"].as_i64() {
                Some(n) => format!("tapother{n}"),
                None => {
                    ab.doubt(key);
                    return;
                }
            }
        }
        "ReturnToHand" => {
            if t(&c["filter"]) == "SelfRef" {
                "return-self".into()
            } else {
                ab.feat("cflt", filt(&c["filter"]));
                format!("return{}", n(&c["count"]))
            }
        }
        _ => {
            ab.doubt(key);
            return;
        }
    };
    ab.add(key, tok);
}
