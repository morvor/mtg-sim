//! Our compiled abilities (`mtg_engine::ability`) reduced to the neutral summary. The AST
//! is walked through [`super::tree`], which keeps every enum's type name.

use super::forge::push_number;
use super::mapping::{self, Side};
use super::summary::{Ability, Face, Kind};
use super::tree::{to_node, Node};
use mtg_engine::ability::{AbilityDef, AbilityKind, Body, Cost};
use mtg_engine::card::CardDef;
use std::collections::BTreeSet;

pub fn summarize(def: &CardDef) -> Vec<Face> {
    def.faces
        .iter()
        .map(|f| Face {
            name: f.chars.name.to_string(),
            abilities: f
                .chars
                .abilities
                .iter()
                .filter_map(|a| ability(a))
                .collect(),
        })
        .collect()
}

fn ability(a: &AbilityDef) -> Option<Ability> {
    let text = a.text.clone();
    let ab = match &a.kind {
        AbilityKind::Spell(s) => {
            let mut ab = Ability::new(Kind::Spell, &text);
            body(&s.body, &mut ab);
            ab
        }
        AbilityKind::Activated(x) => {
            let kind = if x.is_mana_ability {
                Kind::Mana
            } else if x.is_loyalty {
                Kind::Loyalty
            } else {
                Kind::Activated
            };
            let mut ab = Ability::new(kind, &text);
            cost(&x.cost, &mut ab.cost);
            let z = format!("{:?}", x.zone).to_lowercase();
            if z != "battlefield" {
                ab.zone = Some(z);
            }
            body(&x.body, &mut ab);
            ab
        }
        AbilityKind::Triggered(t) => {
            let mut ab = Ability::new(Kind::Triggered, &text);
            let tn = to_node(&t.trigger);
            ab.trigger = Some(trigger_token(&tn));
            ab.intervening_if = t.intervening_if.is_some();
            let z = format!("{:?}", t.zone).to_lowercase();
            if z != "battlefield" {
                ab.zone = Some(z);
            }
            body(&t.body, &mut ab);
            ab
        }
        AbilityKind::Static(s) => {
            let n = to_node(&s.effect);
            let (variant, payload) = match &n {
                Node::Variant {
                    variant, payload, ..
                } => (*variant, payload.as_ref()),
                _ => ("?", &Node::Unit),
            };
            let z = format!("{:?}", s.zone).to_lowercase();
            if variant == "Replacement" {
                let mut ab = Ability::new(Kind::Replacement, &text);
                let ev = payload.field("event").cloned().unwrap_or(Node::Unit);
                let mut t = match ev.variant() {
                    Some((_, v)) => format!("ours:R:{v}"),
                    None => "ours:R:?".into(),
                };
                if ev.is_variant("ReplacementEvent", "ZoneChange") {
                    let z = |k: &str| {
                        ev.field(k)
                            .and_then(Node::variant)
                            .map(|(_, z)| z)
                            .unwrap_or("Any")
                    };
                    t.push_str(&format!(":{}>{}", z("from"), z("to")));
                }
                if let Some(p) = ev.payload() {
                    // "dealt to ~" or "dealt by ~": any of the event's own filters.
                    let direct: Vec<&Node> = match p {
                        Node::Struct { fields, .. } => fields.iter().map(|(_, v)| v).collect(),
                        Node::Seq(v) => v.iter().collect(),
                        other => vec![other],
                    };
                    if direct.iter().any(|n| filter_is_self(n))
                        || first_filter(p).is_some_and(filter_is_self)
                    {
                        t.push_str(":self");
                    }
                }
                ab.trigger = Some(t);
                if z != "battlefield" {
                    ab.zone = Some(z.clone());
                }
                if payload
                    .field("optional")
                    .is_some_and(|o| matches!(o, Node::Bool(true)))
                {
                    ab.optional = true;
                }
                if let Some(action) = payload.field("action") {
                    if let Some((_, av)) = action.variant() {
                        ab.raw.insert(format!("action:{av}"));
                        // The replacement's own instructions ("instead" bodies).
                        effects(action, &mut ab);
                        extras(action, &mut ab);
                        replacement_action_tags(action, &mut ab);
                        if action
                            .payload()
                            .is_some_and(|p| matches!(p.field("optional"), Some(Node::Bool(true))))
                        {
                            ab.optional = true;
                        }
                    }
                }
                ab
            } else {
                let mut ab = Ability::new(Kind::Static, &text);
                if z != "battlefield" {
                    ab.zone = Some(z);
                }
                if s.condition.is_some() {
                    ab.raw.insert("condition".into());
                }
                for t in static_tags(variant, payload) {
                    ab.effects.push(t);
                }
                // "Cast ~ only ...": a restriction on casting it.
                if variant == "CastOnlyIf" {
                    ab.restrictions.insert("cant:cast".into());
                }
                // "As an additional cost to cast ~, ...": the cost's parts.
                payload.walk(&mut |x| {
                    if x.is_variant("CostChange", "AdditionalCost")
                        || x.is_variant("CostChange", "AdditionalCostChoice")
                    {
                        let mut parts = BTreeSet::new();
                        if let Some(c) = x.payload() {
                            flat_cost(c, &mut parts);
                        }
                        for p in parts {
                            ab.raw.insert(format!("addcost:{p}"));
                        }
                        return false;
                    }
                    true
                });
                values(payload, &mut ab.numbers);
                grants(payload, &mut ab.grants, &mut ab.loses);
                durations(payload, &mut ab.durations);
                ab.cda = s.is_cda;
                extras(payload, &mut ab);
                ab
            }
        }
        AbilityKind::Keyword(k) => {
            let mut ab = Ability::new(Kind::Keyword, &text);
            let kn = format!("{:?}", k.kind);
            ab.keyword = Some(mapping::keyword_name(Side::Ours, &kn));
            if let Some(c) = &k.cost {
                cost(c, &mut ab.cost);
            }
            if let Some(n) = k.n {
                push_number(n as i64, &mut ab.numbers);
            }
            ab
        }
        AbilityKind::Unsupported(_) => return None,
    };
    Some(ab)
}

/// The tags of a replacement action and of the actions nested in it ("exile it instead.
/// When you do, ...": `Then(MoveInstead(..), ..)`). The effects in it ("instead" and
/// "also" bodies) are [`effects`]'.
fn replacement_action_tags(action: &Node, ab: &mut Ability) {
    action.walk(&mut |x| {
        let Some(("ReplacementAction", av)) = x.variant() else {
            return !matches!(x.variant(), Some(("Effect", _)));
        };
        if matches!(av, "MoveInstead" | "RevealAndMoveInstead") {
            let mut z = None;
            x.walk(&mut |y| {
                if z.is_none() {
                    if let Some(("ZoneKind", zv)) = y.variant() {
                        z = Some(zv);
                        return false;
                    }
                }
                true
            });
            ab.effects.push(match z {
                Some("Exile") => "exile".into(),
                Some(zv) => format!("move:{}", zv.to_lowercase()),
                None => "move:?".into(),
            });
            return false;
        }
        ab.effects.extend(mapping::our_replacement_action(av));
        true
    });
}

pub fn cost(c: &Cost, out: &mut BTreeSet<String>) {
    if let Some(m) = &c.mana {
        let s = m.to_string();
        let mut syms: Vec<String> = s
            .split_inclusive('}')
            .map(|t| t.to_string())
            .filter(|t| t != "{0}")
            .collect();
        syms.sort();
        if !syms.is_empty() {
            out.insert(format!("mana:{}", syms.join("")));
        }
    }
    for p in &c.parts {
        let n = to_node(p);
        if let Some((_, v)) = n.variant().filter(|(_, v)| *v != "And") {
            out.insert(mapping::our_cost_part(v, &n));
        }
    }
}

fn body(b: &Body, ab: &mut Ability) {
    for t in &b.targets {
        push_target(&to_node(t), ab);
    }
    let en = to_node(&b.effect);
    effects(&en, ab);
    extras(&en, ab);
    if let Some(m) = &b.modal {
        for mode in &m.modes {
            for t in &mode.targets {
                push_target(&to_node(t), ab);
            }
            let mn = to_node(&mode.effect);
            effects(&mn, ab);
            extras(&mn, ab);
        }
        if m.optional {
            ab.optional = true;
        }
        // "An opponent chooses one —" (CR 700.2e).
        if matches!(m.chooser, mtg_engine::ability::ModeChooser::Opponent) {
            ab.players.insert("choose@opp".into());
        }
    }
}

/// Effect tags, numbers, durations, optionality and grants from an effect tree.
fn effects(n: &Node, ab: &mut Ability) {
    n.walk(&mut |x| {
        match x {
            Node::Struct {
                ty: "AbilityDef", ..
            } => return false,
            Node::Struct {
                ty: "TargetSpec", ..
            } => {
                push_target(x, ab);
                return false;
            }
            Node::Struct {
                ty: "TokenSpec", ..
            } => return false,
            Node::Struct { ty: "Cost", .. } => return false,
            _ => {}
        }
        if let Some((ty, v)) = x.variant() {
            match ty {
                "Effect" => {
                    if matches!(v, "May" | "PayOptional") {
                        // "you may" (the controller's choice); another player's choice
                        // ("unless its controller pays") is kept apart.
                        let who = x.field("who").and_then(Node::variant).map(|(_, w)| w);
                        if matches!(who, None | Some("You")) {
                            ab.optional = true;
                        } else {
                            ab.raw.insert("unless".into());
                        }
                    }
                    if matches!(
                        x.payload().and_then(|p| p.field("optional")),
                        Some(Node::Bool(true))
                    ) {
                        ab.optional = true;
                    }
                    if v == "CreateEmblem" {
                        ab.durations.insert("perm".into());
                    }
                    if v == "ExileUntil" || v == "PhaseOutUntil" {
                        let mut until = None;
                        x.walk(&mut |y| {
                            if until.is_none() {
                                if let Some(("UntilEvent", uv)) = y.variant() {
                                    until = Some(uv);
                                    return false;
                                }
                            }
                            true
                        });
                        ab.durations.insert(match until {
                            Some(u) if u.contains("Leaves") => "whilesource".into(),
                            Some(u) => format!("until:{u}"),
                            None => "until:?".into(),
                        });
                    }
                    if v == "AddMana" {
                        // "Add {C}{C}": the amount is the number of symbols.
                        x.walk(&mut |y| {
                            if y.is_variant("ManaProduction", "Fixed") {
                                if let Some(Node::Seq(syms)) = y.payload() {
                                    push_number(syms.len() as i64, &mut ab.numbers);
                                }
                                return false;
                            }
                            if y.is_variant("ManaProduction", "OneOf") {
                                return false;
                            }
                            true
                        });
                    }
                    if v == "May" {
                        if let Some(inner) = x.field("effect") {
                            let mut first = None;
                            inner.walk(&mut |y| {
                                if first.is_some() {
                                    return false;
                                }
                                if let Some(("Effect", iv)) = y.variant() {
                                    let tags =
                                        mapping::our_effect(iv, y.payload().unwrap_or(&Node::Unit));
                                    if let Some(t) = tags.into_iter().next() {
                                        first = Some(t);
                                        return false;
                                    }
                                }
                                !matches!(
                                    y,
                                    Node::Struct {
                                        ty: "AbilityDef",
                                        ..
                                    }
                                )
                            });
                            if let Some(t) = first {
                                ab.raw.insert(format!("may:{t}"));
                            }
                        }
                    }
                    if v == "PayOptional" {
                        if let Some(c) = x.field("cost") {
                            let mut parts = BTreeSet::new();
                            if let Some(m) = c.field("mana") {
                                if !matches!(m, Node::Unit) {
                                    parts.insert("mana".to_string());
                                }
                            }
                            if let Some(Node::Seq(ps)) = c.field("parts") {
                                for cp in ps {
                                    if let Some((_, cv)) = cp.variant() {
                                        parts.insert(mapping::our_cost_part(cv, cp));
                                    }
                                }
                            }
                            for p in parts {
                                ab.raw.insert(format!("paycost:{p}"));
                            }
                        }
                    }
                    for t in mapping::our_effect(v, x.payload().unwrap_or(&Node::Unit)) {
                        ab.effects.push(t);
                    }
                }
                "Value" => {
                    value(x, &mut ab.numbers);
                    if v != "Const" {
                        ab.raw.insert(format!("value:{v}"));
                    }
                    return false;
                }
                "Sel" if v == "Choose" => {
                    // "You may choose a card ...": a choice of up to N by the controller.
                    let up_to = matches!(x.field("up_to"), Some(Node::Bool(true)));
                    let you = x
                        .field("chooser")
                        .and_then(Node::variant)
                        .is_none_or(|(_, c)| c == "You");
                    if up_to && you {
                        ab.raw.insert("choose-up-to".into());
                    }
                }
                "Filter" | "Condition" | "PlayerFilter" => return false,
                "Duration" => {
                    ab.durations.insert(mapping::our_duration(v));
                }
                // A triggered ability an effect creates for a while ("until end of turn,
                // whenever ...").
                "TriggerCond" if v == "ThisTurn" => {
                    ab.durations.insert("eot".into());
                }
                "TriggerCond" if v == "ThisCombat" => {
                    ab.durations.insert("combat".into());
                }
                "TriggerCond" if v == "UntilYourNextTurn" => {
                    ab.durations.insert("yournextturn".into());
                }
                "Modification" => {
                    grant_or_lose(x, &mut ab.grants, &mut ab.loses);
                }
                _ => {}
            }
        }
        true
    });
}

fn keyword_of(m: &Node) -> Option<String> {
    let mut out = None;
    m.walk(&mut |x| {
        if out.is_some() {
            return false;
        }
        if let Node::Struct { ty: "Keyword", .. } = x {
            if let Some((_, k)) = x.field("kind").and_then(Node::variant) {
                out = Some(mapping::keyword_name(Side::Ours, k));
            }
            return false;
        }
        // "Loses flying" (`RemoveKeyword(KeywordKind)`, `LoseKeywordWithQuality`).
        if let Some(("KeywordKind", k)) = x.variant() {
            out = Some(mapping::keyword_name(Side::Ours, k));
            return false;
        }
        if let Node::Struct {
            ty: "AbilityDef", ..
        } = x
        {
            return false;
        }
        true
    });
    out
}

fn value(v: &Node, out: &mut BTreeSet<String>) {
    match v.variant() {
        Some(("Value", "Const")) => {
            if let Some(i) = v.payload().and_then(Node::as_int) {
                push_number(i, out);
            }
        }
        Some(("Value", "X")) => {
            out.insert("X".into());
        }
        Some(("Value", _)) => {
            // Classify the leaves under arithmetic: X wins, then a count, then a
            // property of an object, then a reference to an earlier result.
            let mut classes = BTreeSet::new();
            v.walk(&mut |y| match y.variant() {
                Some(("Value", "X")) => {
                    classes.insert("X");
                    false
                }
                Some(("Value", "Const")) => {
                    // The literal branches of a conditional or a sum.
                    if let Some(i) = y.payload().and_then(Node::as_int) {
                        push_number(i, out);
                    }
                    false
                }
                Some((
                    "Value",
                    "Sum" | "Diff" | "Mul" | "Div" | "DivBy" | "Min" | "Max" | "Pow" | "If",
                )) => true,
                Some(("Value", leaf)) => {
                    classes.insert(mapping::our_value_class(leaf));
                    false
                }
                Some(("Filter" | "Condition" | "PlayerFilter" | "Sel", _)) => false,
                _ => true,
            });
            let c = ["X", "count", "prop", "ref"]
                .into_iter()
                .find(|c| classes.contains(c))
                .unwrap_or("count");
            out.insert(c.into());
        }
        _ => {}
    }
}

fn values(n: &Node, out: &mut BTreeSet<String>) {
    n.walk(&mut |x| {
        match x.variant() {
            Some(("Value", _)) => {
                value(x, out);
                return false;
            }
            Some(("Filter" | "Condition" | "PlayerFilter" | "Sel", _)) => return false,
            _ => {}
        }
        !matches!(
            x,
            Node::Struct {
                ty: "AbilityDef",
                ..
            }
        )
    });
}

/// A modification's keyword: granted (`grants`), or removed (`loses`: "loses flying",
/// "can't have or gain hexproof", "loses all abilities" as `all`).
fn grant_or_lose(m: &Node, grants: &mut BTreeSet<String>, loses: &mut BTreeSet<String>) {
    let v = m.variant().map(|(_, v)| v).unwrap_or("");
    if v == "RemoveAllAbilities" {
        loses.insert("all".into());
        return;
    }
    if let Some(k) = keyword_of(m) {
        if matches!(
            v,
            "RemoveKeyword" | "LoseKeyword" | "LoseKeywordWithQuality" | "CantHaveKeyword"
        ) {
            loses.insert(k);
        } else {
            grants.insert(k);
        }
    }
}

fn grants(n: &Node, grants: &mut BTreeSet<String>, loses: &mut BTreeSet<String>) {
    n.walk(&mut |x| {
        if let Some(("Modification", _)) = x.variant() {
            grant_or_lose(x, grants, loses);
            return false;
        }
        !matches!(
            x,
            Node::Struct {
                ty: "AbilityDef",
                ..
            }
        )
    });
}

fn durations(n: &Node, out: &mut BTreeSet<String>) {
    n.walk(&mut |x| {
        if let Some(("Duration", v)) = x.variant() {
            out.insert(mapping::our_duration(v));
            return false;
        }
        !matches!(
            x,
            Node::Struct {
                ty: "AbilityDef",
                ..
            }
        )
    });
}

/// Our static effect kinds → tags.
fn static_tags(variant: &str, payload: &Node) -> Vec<String> {
    match variant {
        "Continuous" => {
            let mut v = Vec::new();
            if let Some(Node::Seq(mods)) = payload.field("mods") {
                for m in mods {
                    if let Some((_, mv)) = m.variant() {
                        let t = match mv {
                            "CdaPT" | "SetPT" | "ModifyPT" | "SwitchPT" => "pt",
                            "AddAbility"
                            | "AddThisAbility"
                            | "AddKeyword"
                            | "AddKeywordX"
                            | "AddKeywordOwnCost"
                            | "AddKeywordsOf"
                            | "AddAbilitiesOf"
                            | "RemoveKeyword"
                            | "LoseKeyword"
                            | "LoseKeywordWithQuality"
                            | "RemoveAllAbilities"
                            | "CantHaveKeyword" => "abilities",
                            "AddTypes"
                            | "RemoveTypes"
                            | "AddSupertypes"
                            | "RemoveSupertypes"
                            | "AddSubtypes"
                            | "RemoveSubtypes"
                            | "SetSubtypes"
                            | "SetTypes"
                            | "AllCreatureTypes"
                            | "RemoveAllCreatureTypes"
                            | "CreatureTypesOf"
                            | "SetBasicLandType"
                            | "AddChosenType"
                            | "SetChosenBasicLandType" => "types",
                            "SetColors"
                            | "SetLinkedChosenColor"
                            | "AddColors"
                            | "SetChosenColor"
                            | "SetChosenColors"
                            | "AddChosenColor" => "color",
                            "SetController" => "control",
                            _ => "ours:mod",
                        };
                        v.push(t.to_string());
                    }
                }
            }
            v.sort();
            v.dedup();
            v
        }
        "CostModifier" => {
            // CostModifier { change: CostChange::Reduce/Increase.. }
            let mut tag = "ours:CostModifier".to_string();
            payload.walk(&mut |x| {
                if let Some(("CostChange", cv)) = x.variant() {
                    tag = match cv {
                        "ReduceGeneric"
                        | "ReduceColored"
                        | "ReduceGenericMinOne"
                        | "ReduceMana" => "costless".into(),
                        "IncreaseGeneric"
                        | "IncreaseMana"
                        | "AdditionalCost"
                        | "AdditionalCostChoice" => "costmore".into(),
                        "OptionalAdditionalCost" => "altcost".into(),
                        "AlternativeCost" | "AlternativeCostWithFlash" => "altcost".into(),
                        other => format!("ours:CostChange:{other}"),
                    };
                    return false;
                }
                true
            });
            vec![tag]
        }
        "Restriction" => {
            let r = payload.variant().map(|(_, v)| v).unwrap_or("?");
            vec![mapping::our_restriction(r)]
        }
        "FlashPermission" => vec!["flashpermission".into()],
        "PlayerEffect" => vec!["playereffect".into()],
        "LookAtTopCard" => vec!["lookattop".into()],
        "RevealTopCard" => vec!["revealtop".into()],
        "PlayPermission" => vec!["mayplay".into()],
        "AdditionalTrigger" => vec!["extratrigger".into()],
        other => vec![format!("ours:S:{other}")],
    }
}

/// `ours:Variant[:Step][:self]` for a trigger condition.
fn trigger_token(t: &Node) -> String {
    let Some((_, v)) = t.variant() else {
        return "ours:?".into();
    };
    // "Whenever one or more creatures [you control] attack": once per attack declaration.
    if v == "Batched"
        && t.field("per")
            .and_then(Node::variant)
            .is_some_and(|(_, per)| per == "Batch")
        && t.field("trigger")
            .and_then(Node::variant)
            .is_some_and(|(_, inner)| inner == "Attacks")
    {
        return "ours:PlayerAttacksWith".into();
    }
    // "Whenever a source deals damage to ~ / to you": the recipient's event.
    if v == "DealsDamage"
        && t.field("source")
            .is_some_and(|f| f.is_variant("Filter", "Any"))
    {
        match t
            .field("to")
            .and_then(|to| to.variant().map(|(_, tv)| (tv, to)))
        {
            Some(("Object", to)) if to.payload().is_some_and(filter_is_self) => {
                return "ours:IsDealtDamage:self".into();
            }
            Some(("Player", _)) => return "ours:PlayerDealtDamage".into(),
            _ => {}
        }
    }
    if matches!(v, "Batched" | "Where" | "FirstTimeEachTurn" | "Noncombat") {
        if let Some(inner) = t.field("trigger").or_else(|| match t.payload() {
            Some(Node::Seq(s)) => s.first(),
            Some(Node::Variant { .. }) => t.payload(),
            _ => None,
        }) {
            return trigger_token(inner);
        }
    }
    // Wrappers ("this turn", "until your next turn") keep the inner trigger.
    if matches!(
        v,
        "ThisTurn" | "UntilYourNextTurn" | "ForRestOfGame" | "ThisCombat" | "ForAsLongAs"
    ) {
        if let Some(inner) = t.payload().and_then(|p| match p {
            Node::Seq(s) => s.first(),
            other => Some(other),
        }) {
            return trigger_token(inner);
        }
    }
    let mut s = format!("ours:{v}");
    let p = t.payload().unwrap_or(&Node::Unit);
    if v == "Custom" {
        if let Some(name) = p.as_str() {
            return format!("ours:Custom:{name}");
        }
    }
    if v == "AnyOf" {
        if let Node::Seq(alts) = p {
            let toks: Vec<String> = alts.iter().map(trigger_token).collect();
            return format!("ours:AnyOf[{}]", toks.join("|"));
        }
    }
    if v == "PlayerAction" {
        if let Some(n) = p.field("name").and_then(Node::as_str) {
            return format!("ours:PlayerAction:{n}");
        }
    }
    if v == "ZoneChange" {
        let z = |k: &str| {
            p.field(k)
                .and_then(Node::variant)
                .map(|(_, z)| z)
                .unwrap_or("Any")
        };
        s.push_str(&format!(":{}>{}", z("from"), z("to")));
    }
    if v == "BeginningOf" {
        let mut step = None;
        p.walk(&mut |x| {
            if step.is_none() {
                if let Some(("TriggerStep", sv)) = x.variant() {
                    step = Some(sv);
                    return false;
                }
            }
            true
        });
        s.push_str(&format!(":{}", step.unwrap_or("?")));
    }
    if first_filter(p).is_some_and(filter_is_self) {
        s.push_str(":self");
    }
    s
}

/// The first `Filter` in a node (pre-order).
fn first_filter(n: &Node) -> Option<&Node> {
    let mut out = None;
    n.walk(&mut |x| {
        if out.is_some() {
            return false;
        }
        if let Some(("Filter", _)) = x.variant() {
            out = Some(x);
            return false;
        }
        true
    });
    out
}

/// Whether a filter is "this object" (`Source`, or an `And` that requires it).
pub fn filter_is_self(f: &Node) -> bool {
    match f.variant() {
        Some(("Filter", "Source")) => true,
        Some(("Filter", "And")) => match f.payload() {
            Some(Node::Seq(v)) => v.iter().any(filter_is_self),
            _ => false,
        },
        _ => false,
    }
}

/// `kinds[min..max]` for a target spec.
fn target_token(t: &Node) -> String {
    let what = t.field("what").cloned().unwrap_or(Node::Unit);
    let kinds = match what.variant() {
        Some((_, "AnyTarget")) => "any".to_string(),
        Some((_, "Player")) => "player".to_string(),
        Some((_, "Spell")) => "spell".to_string(),
        Some((_, "Ability")) | Some((_, "SpellOrAbility")) => "spell-or-ability".to_string(),
        Some((_, "ObjectOrPlayer")) => {
            let f = match what.payload() {
                Some(Node::Seq(v)) => v.first().unwrap_or(&Node::Unit),
                Some(other) => other,
                None => &Node::Unit,
            };
            let mut k = filter_kinds(f);
            k.push("player".into());
            k.sort();
            k.dedup();
            k.join("/")
        }
        Some((_, "Object")) => {
            let f = what.payload().unwrap_or(&Node::Unit);
            let mut s = filter_kinds(f).join("/");
            if let Some(z) = filter_zone(f) {
                if z == "stack" {
                    s = "spell".into();
                } else if z != "battlefield" {
                    s = format!("{s}@{z}");
                }
            }
            s
        }
        _ => "?".to_string(),
    };
    let num = |k: &str| -> String {
        match t.field(k) {
            Some(v) => match v.variant() {
                Some(("Value", "Const")) => match v.payload().and_then(Node::as_int) {
                    Some(i) if i >= 20 => "n".into(),
                    Some(i) => i.to_string(),
                    None => "?".into(),
                },
                Some(("Value", "X")) => "X".into(),
                _ => "n".into(),
            },
            None => "1".into(),
        }
    };
    // "For each opponent, up to one target creature that player controls": one target
    // slot per player, which Forge writes as up to any number of targets.
    let max = if matches!(t.field("per_player"), Some(Node::Unit) | None) {
        num("max")
    } else {
        "n".into()
    };
    format!("{kinds}[{}..{max}]", num("min"))
}

/// Card types a filter names (positively), lowercased; "permanent"/"card" when none.
pub(super) fn filter_kinds(f: &Node) -> Vec<String> {
    let mut out = Vec::new();
    collect_kinds(f, &mut out, false);
    if out.is_empty() {
        let mut perm = false;
        f.walk(&mut |x| {
            if x.is_variant("Filter", "Permanent") {
                perm = true;
            }
            !x.is_variant("Filter", "Not")
        });
        out.push(if perm {
            "permanent".into()
        } else {
            "card".into()
        });
    }
    out.sort();
    out.dedup();
    out
}

fn collect_kinds(f: &Node, out: &mut Vec<String>, negated: bool) {
    match f.variant() {
        Some(("Filter", "Type")) if !negated => {
            if let Some((_, t)) = f.payload().and_then(Node::variant) {
                out.push(t.to_lowercase());
            }
        }
        Some(("Filter", "Not")) => {}
        Some(("Filter", "Permanent")) if !negated => {}
        Some(("Filter", "PermanentCard")) if !negated => out.push("permanent".into()),
        Some(("Filter", "And")) => {
            // Card types that are all required ("artifact creature") are one kind: keep
            // the most specific (creature over artifact), as Forge's base type is the first
            // word of an alternative ("Creature.Artifact"). Alternatives inside ("artifact
            // or creature") each count. A subtype counts when no card type is named
            // ("target Knight").
            if let Some(Node::Seq(v)) = f.payload() {
                let mut direct = Vec::new();
                let mut alts = Vec::new();
                let mut subtypes = Vec::new();
                for x in v {
                    match x.variant() {
                        Some(("Filter", "Type")) => collect_kinds(x, &mut direct, negated),
                        Some(("Filter", "Subtype")) => collect_kinds(x, &mut subtypes, negated),
                        _ => collect_kinds(x, &mut alts, negated),
                    }
                }
                if direct.len() > 1 && direct.iter().any(|s| s == "creature") {
                    direct.retain(|s| s == "creature");
                }
                if !alts.is_empty() {
                    out.extend(alts);
                } else if !direct.is_empty() {
                    out.extend(direct);
                } else {
                    out.extend(subtypes);
                }
            }
        }
        Some(("Filter", "Or")) => {
            if let Some(Node::Seq(v)) = f.payload() {
                for x in v {
                    collect_kinds(x, out, negated);
                }
            }
        }
        Some(("Filter", "Subtype")) if !negated => {
            if let Some(s) = f.payload().and_then(|p| match p {
                Node::Str(s) => Some(s.clone()),
                other => other.variant().map(|(_, v)| v.to_string()),
            }) {
                out.push(s.to_lowercase());
            }
        }
        _ => {}
    }
}

fn filter_zone(f: &Node) -> Option<String> {
    let mut z = None;
    f.walk(&mut |x| {
        if z.is_some() {
            return false;
        }
        if x.is_variant("Filter", "InZone") {
            if let Some((_, zv)) = x.payload().and_then(Node::variant) {
                z = Some(zv.to_lowercase());
            }
            return false;
        }
        !x.is_variant("Filter", "Not")
    });
    z
}

/// Every cost part in a cost node, through `OneOf`, `AnyNumberOf` and `Repeated`; mana as
/// `mana:{..}` (symbols sorted).
fn flat_cost(c: &Node, out: &mut BTreeSet<String>) {
    c.walk(&mut |x| {
        if let Node::Struct { ty: "Cost", .. } = x {
            if let Some(m) = x.field("mana") {
                let syms = mana_symbols(m);
                if !syms.is_empty() {
                    out.insert(format!("mana:{}", syms.join("")));
                }
            }
            return true;
        }
        if let Some(("CostPart", "Repeated")) = x.variant() {
            // "[cost] for each ...", "you may sacrifice any number of creatures": the
            // inner parts repeated a number of times determined as the cost is paid.
            let times = mapping::our_amount(x.field("times"));
            let times = if times.parse::<i64>().is_ok() {
                times
            } else {
                "X".into()
            };
            let mut inner = BTreeSet::new();
            if let Some(c) = x.field("cost") {
                flat_cost(c, &mut inner);
            }
            for p in inner {
                out.insert(match p.split_once('#') {
                    Some((b, rest)) => {
                        let k = rest.split_once(' ').map(|(_, k)| k).unwrap_or("");
                        format!("{b}#{times} {k}").trim_end().to_string()
                    }
                    None => p,
                });
            }
            return false;
        }
        if let Some(("CostPart", cv)) = x.variant() {
            if !matches!(cv, "OneOf") {
                out.insert(mapping::our_cost_part(cv, x));
                return false;
            }
        }
        true
    });
}

/// A serialized `ManaCost` → sorted symbols ("{2}", "{W}", "{W/U}", ...).
pub(crate) fn mana_symbols(m: &Node) -> Vec<String> {
    let mut out = Vec::new();
    m.walk(&mut |x| {
        if let Some(("ManaSymbol", v)) = x.variant() {
            let p = x.payload().unwrap_or(&Node::Unit);
            let colors: Vec<&str> = match p {
                Node::Seq(s) => s
                    .iter()
                    .filter_map(|c| c.variant().map(|(_, n)| n))
                    .collect(),
                other => other.variant().map(|(_, n)| vec![n]).unwrap_or_default(),
            };
            let l = |c: &str| match c {
                "White" => "W",
                "Blue" => "U",
                "Black" => "B",
                "Red" => "R",
                "Green" => "G",
                _ => "?",
            };
            let sym = match v {
                "Generic" => p.as_int().map(|n| n.to_string()).unwrap_or("?".into()),
                "Colored" => l(colors.first().copied().unwrap_or("")).to_string(),
                "Colorless" => "C".into(),
                "Snow" => "S".into(),
                "X" | "Y" | "Z" => v.into(),
                "Hybrid" => colors.iter().map(|c| l(c)).collect::<Vec<_>>().join("/"),
                "TwoHybrid" => format!("2/{}", l(colors.first().copied().unwrap_or(""))),
                "ColorlessHybrid" => format!("C/{}", l(colors.first().copied().unwrap_or(""))),
                "Phyrexian" => format!("{}/P", l(colors.first().copied().unwrap_or(""))),
                "PhyrexianHybrid" => format!(
                    "{}/P",
                    colors.iter().map(|c| l(c)).collect::<Vec<_>>().join("/")
                ),
                other => other.to_string(),
            };
            if sym != "0" {
                out.push(format!("{{{sym}}}"));
            }
            return false;
        }
        true
    });
    out.sort();
    out
}

/// A target spec's token, and the amount it divides ("N damage divided as you choose").
fn push_target(t: &Node, ab: &mut Ability) {
    ab.targets.push(target_token(t));
    if let Some(d) = t.field("divide") {
        value(d, &mut ab.numbers);
    }
}

// ---------------------------------------------------------------------------
// forge-compare-2: which player, restrictions, tokens, copy exceptions, created triggers
// ---------------------------------------------------------------------------

/// The fields forge-compare-2 added, from an effect tree (or a static's payload, or a
/// replacement's action).
fn extras(n: &Node, ab: &mut Ability) {
    players(n, None, None, ab);
    n.walk(&mut |x| {
        if let Node::Struct {
            ty: "AbilityDef" | "Cost",
            ..
        } = x
        {
            return false;
        }
        if let Node::Struct {
            ty: "TokenSpec", ..
        } = x
        {
            ab.tokens.insert(token_of(x, None));
            return false;
        }
        match x.variant() {
            Some(("Restriction", v)) => {
                ab.restrictions
                    .extend(mapping::our_restriction_tokens(v, x));
            }
            Some(("Effect", v)) => {
                let p = x.payload().unwrap_or(&Node::Unit);
                match v {
                    "CreateTokenWithPT" => {
                        if let Some(spec) = p.field("spec") {
                            let pt = format!(
                                "{}/{}",
                                mapping::our_amount(p.field("power")),
                                mapping::our_amount(p.field("toughness"))
                            );
                            ab.tokens.insert(token_of(spec, Some(pt)));
                        }
                        // Not walked again (its spec would count as a second token).
                        return false;
                    }
                    "CreateTokenCopy" | "CopySpellExcept" => {
                        copy_mods(p.field("mods"), ab);
                    }
                    "BecomeCopyExcept" => copy_mods(p.field("exceptions"), ab),
                    "EnterCopyExceptions" => copy_mods(Some(p), ab),
                    "EnterCopyExtra" => copy_mods(p.field("mods"), ab),
                    "DelayedTrigger" => {
                        if let Some(t) = p.field("trigger") {
                            // Each alternative event of "when X or Y" on its own.
                            let tok = trigger_token(t);
                            let alts: Vec<String> = match tok
                                .strip_prefix("ours:AnyOf[")
                                .and_then(|x| x.strip_suffix(']'))
                            {
                                Some(x) => x.split('|').map(str::to_string).collect(),
                                None => vec![tok],
                            };
                            for a in alts {
                                ab.created_triggers
                                    .insert(format!("delayed:{}", mapping::canonical_trigger(&a)));
                            }
                        }
                    }
                    "AtNext" => {
                        let step = p
                            .field("step")
                            .and_then(Node::variant)
                            .map(|(_, s)| s)
                            .unwrap_or("?");
                        ab.created_triggers.insert(format!(
                            "delayed:{}",
                            mapping::canonical_trigger(&format!("ours:BeginningOf:{step}"))
                        ));
                    }
                    "Reflexive" => {
                        ab.created_triggers.insert("reflexive".into());
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        true
    });
}

/// A created token: `token:P/T keywords [other ability kinds]`.
fn token_of(spec: &Node, pt: Option<String>) -> String {
    let pt = pt.unwrap_or_else(|| {
        if spec
            .field("pt_values")
            .is_some_and(|v| !matches!(v, Node::Unit))
        {
            return "var/var".into();
        }
        let n = |k: &str| match spec.field(k) {
            Some(Node::Int(i)) => i.to_string(),
            _ => "-".into(),
        };
        let (p, t) = (n("power"), n("toughness"));
        if p == "-" && t == "-" {
            "-".into()
        } else {
            format!("{p}/{t}")
        }
    });
    let mut kws = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    if let Some(Node::Seq(abs)) = spec.field("abilities") {
        for a in abs {
            let Some(kind) = a.field("kind") else {
                continue;
            };
            match kind.variant() {
                Some((_, "Keyword")) => {
                    if let Some((_, k)) = kind
                        .payload()
                        .and_then(|p| p.field("kind"))
                        .and_then(Node::variant)
                    {
                        kws.insert(mapping::keyword_name(Side::Ours, k));
                    }
                }
                Some((_, "Activated")) => {
                    let p = kind.payload().unwrap_or(&Node::Unit);
                    kinds.insert(
                        if matches!(p.field("is_mana_ability"), Some(Node::Bool(true))) {
                            "mana"
                        } else if matches!(p.field("is_loyalty"), Some(Node::Bool(true))) {
                            "loyalty"
                        } else {
                            "activated"
                        },
                    );
                }
                Some((_, "Triggered")) => {
                    kinds.insert("triggered");
                }
                Some((_, "Static")) => {
                    let replacement = kind
                        .payload()
                        .and_then(|p| p.field("effect"))
                        .is_some_and(|e| e.is_variant("StaticEffect", "Replacement"));
                    kinds.insert(if replacement { "replacement" } else { "static" });
                }
                _ => {}
            }
        }
    }
    mapping::token_token(&pt, &kws, kinds.into_iter().map(str::to_string).collect())
}

/// Copy exceptions ("except it's a 1/1 / has haste / isn't legendary").
fn copy_mods(mods: Option<&Node>, ab: &mut Ability) {
    let Some(Node::Seq(mods)) = mods else {
        return;
    };
    for m in mods {
        let Some((_, v)) = m.variant() else { continue };
        let t = match v {
            "AddKeyword" | "AddKeywordX" | "AddKeywordOwnCost" => match keyword_of(m) {
                Some(k) => format!("copy:kw:{k}"),
                None => "copy:kw:?".into(),
            },
            "CdaPT" | "SetPT" => "copy:pt".into(),
            "RemoveSupertypes" => "copy:nonlegendary".into(),
            "AddTypes"
            | "RemoveTypes"
            | "AddSupertypes"
            | "AddSubtypes"
            | "RemoveSubtypes"
            | "SetSubtypes"
            | "SetTypes"
            | "AllCreatureTypes"
            | "RemoveAllCreatureTypes" => "copy:types".into(),
            "SetColors" | "AddColors" => "copy:color".into(),
            "AddAbility" | "AddThisAbility" | "AddAbilitiesOf" => "copy:abilities".into(),
            "SetName" => "copy:name".into(),
            "NoManaCost" => "copy:manacost".into(),
            other => format!("copy:ours:{other}"),
        };
        ab.copy_except.insert(t);
    }
}

/// Which player does what, in an effect tree: `draw@each-opp`, `token@you`, `choose@opp`,
/// `unless@target-controller`. `iter` is the player of an enclosing "for each player";
/// `you` the player an enclosing `AsPlayer` performs the effect as ("you" in it).
fn players(n: &Node, iter: Option<&str>, you: Option<&str>, ab: &mut Ability) {
    match n {
        Node::Struct {
            ty: "AbilityDef" | "TokenSpec" | "Cost",
            ..
        } => return,
        _ => {}
    }
    let pl = |w: &Node| mapping::our_player(w, iter, you);
    match n.variant() {
        Some(("Filter" | "Condition" | "PlayerFilter" | "Value", _)) => return,
        Some(("Effect", v)) => {
            let p = n.payload().unwrap_or(&Node::Unit);
            if matches!(v, "ForEachPlayer" | "InTurnOrder") {
                let who = p.field("who").map(pl);
                for c in n.children() {
                    players(c, who.as_deref().or(iter), you, ab);
                }
                return;
            }
            // "Choose a player. They [A]. Choose a second player to [B]. ...": each
            // instruction performed by a player the controller chooses.
            if v == "Procedure" && p.variant().is_some_and(|(_, pv)| pv == "DifferentPlayers") {
                for c in p.children() {
                    players(c, iter, Some("chosen"), ab);
                }
                return;
            }
            if v == "AsPlayer" {
                let who = p.field("who").map(pl);
                if let Some(e) = p.field("effect") {
                    players(e, iter, who.as_deref().or(you), ab);
                }
                return;
            }
            let field = match v {
                "CreateToken" | "CreateTokenWithPT" | "CreateTokenAttached" | "CreateTokenCopy" => {
                    "controller"
                }
                "Search" | "SearchCards" => "whose",
                _ => "who",
            };
            for t in mapping::our_effect(v, p) {
                if !mapping::is_who_tag(&t) || v == "KeepAndSacrificeRest" {
                    continue;
                }
                let Some(w) = p.field(field) else { continue };
                let w = if field == "whose" && iter.is_none() {
                    // "Each player searches their library": `whose` iterates `who`.
                    let who = p.field("who").map(pl);
                    mapping::our_player(w, who.as_deref(), you)
                } else {
                    pl(w)
                };
                ab.players.insert(format!("{t}@{w}"));
            }
            match v {
                "May" | "PayOptional" => {
                    if let Some(w) = p.field("who") {
                        let w = pl(w);
                        if w != "you" {
                            ab.players
                                .insert(format!("unless@{}", mapping::some_player(&w)));
                        }
                    }
                }
                "Choose" | "ChooseOne" => {
                    if let Some(w) = p.field("who") {
                        let w = pl(w);
                        if w != "you" {
                            ab.players
                                .insert(format!("choose@{}", mapping::some_player(&w)));
                        }
                    }
                }
                "KeepAndSacrificeRest" => {
                    // The player keeps the permanents they choose.
                    if let Some(w) = p.field("who") {
                        let w = pl(w);
                        if w != "you" {
                            ab.players
                                .insert(format!("choose@{}", mapping::some_player(&w)));
                        }
                    }
                }
                "ChooseForEachPlayer" | "DealDamageDividedAmong" => {
                    if let Some(w) = p.field("chooser") {
                        let w = pl(w);
                        if w != "you" {
                            ab.players
                                .insert(format!("choose@{}", mapping::some_player(&w)));
                        }
                    }
                }
                _ => {}
            }
        }
        // Any other choice with a named chooser (`Sel::Choose`, `DigStep::Take`, ...).
        Some((ty, _)) if !matches!(ty, "Effect" | "PileAction") && n.field("chooser").is_some() => {
            if let Some(w) = n.field("chooser") {
                let w = pl(w);
                if w != "you" {
                    ab.players
                        .insert(format!("choose@{}", mapping::some_player(&w)));
                }
            }
        }
        Some(("PileAction", v)) => {
            let (k, tag) = match v {
                "Separate" | "SeparateFaceDown" => ("separator", "separate"),
                "Choose" => ("chooser", "choosepile"),
                _ => ("", ""),
            };
            if let Some(w) = n.field(k) {
                ab.players.insert(format!("{tag}@{}", pl(w)));
            }
        }
        _ => {}
    }
    for c in n.children() {
        players(c, iter, you, ab);
    }
}
