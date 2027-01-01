//! Costs ([`Cost`], CR 118) and activated abilities.

use super::effects::{join_words, third_person};
use super::*;

impl Renderer<'_> {
    /// A cost as printed before the colon: "{2}, {T}, Sacrifice a creature".
    pub(crate) fn cost(&mut self, c: &Cost) -> String {
        let mut parts: Vec<String> = Vec::new();
        // Loyalty costs come alone (CR 606.4).
        for p in &c.parts {
            if let CostPart::Loyalty(n) = p {
                parts.push(if *n > 0 {
                    format!("+{n}")
                } else if *n < 0 {
                    format!("−{}", -n)
                } else {
                    "0".into()
                });
            }
        }
        if let Some(m) = &c.mana {
            parts.push(m.to_string());
        }
        for p in &c.parts {
            if matches!(p, CostPart::Tap) {
                parts.push("{T}".into());
            }
            if matches!(p, CostPart::Untap) {
                parts.push("{Q}".into());
            }
        }
        // "Exile ~ and artifacts you control named Eye of Vecna and Hand of Vecna".
        if let Some(s) = self.self_and_named(c) {
            parts.push(s);
            return parts.join(", ");
        }
        // "Remove three quest counters from ~ and sacrifice it": a later cost names the
        // object again as "it".
        let mut named_self = false;
        let mut instructions: Vec<Vec<String>> = parts.into_iter().map(|p| vec![p]).collect();
        let mut joined = false;
        for p in &c.parts {
            match p {
                CostPart::Tap | CostPart::Untap | CostPart::Loyalty(_) => {}
                CostPart::And => joined = true,
                other => {
                    let mut s = self.cost_part(other);
                    if named_self {
                        s = s.replace(" ~ ", " ~it ");
                        if let Some(x) = s.strip_suffix(" ~") {
                            s = format!("{x} ~it");
                        }
                    }
                    named_self |= s.contains('~');
                    let s = capitalize(&s);
                    match instructions.last_mut().filter(|_| joined) {
                        Some(i) => i.push(s),
                        None => instructions.push(vec![s]),
                    }
                    joined = false;
                }
            }
        }
        if instructions.is_empty() {
            return "{0}".into();
        }
        // "Sacrifice a black creature, a red creature, and a green creature", "Sacrifice ~
        // and another green creature": one instruction names its verb once.
        let one = |i: Vec<String>| {
            let verb = i[0].split(' ').next().unwrap_or_default();
            let named = i.iter().map(|s| s.strip_prefix(verb)?.strip_prefix(' '));
            match named
                .map(|s| s.map(str::to_string))
                .collect::<Option<Vec<_>>>()
            {
                Some(named) if i.len() > 1 => format!("{verb} {}", join_list(&named, "and")),
                _ => i.join(", "),
            }
        };
        let merged: Vec<String> = instructions.into_iter().map(one).collect();
        // Costs are paid in any order (CR 601.2h, 602.2b): cards list an energy payment
        // before the other instructions ("Pay {E}{E}, Sacrifice ~").
        let is_energy = |p: &String| p.starts_with("Pay ") && p.contains("{E}");
        let symbols = |p: &String| p.starts_with('{') || p.starts_with('+') || p.starts_with('−');
        if let Some(i) = merged.iter().position(is_energy) {
            let first_other = merged.iter().position(|p| !symbols(p) && !is_energy(p));
            if let Some(j) = first_other.filter(|j| *j < i) {
                let mut alt = merged.clone();
                let e = alt.remove(i);
                alt.insert(j, e);
                return format!("{{alt:{}|{}}}", merged.join(", "), alt.join(", "));
            }
        }
        merged.join(", ")
    }

    /// One non-mana cost, as an imperative ("sacrifice a creature").
    pub(crate) fn cost_part(&mut self, p: &CostPart) -> String {
        match p {
            CostPart::And => "and".into(),
            CostPart::Tap => "{T}".into(),
            CostPart::Untap => "{Q}".into(),
            CostPart::PayLife(v) => {
                let (a, w) = self.amount(v);
                // "Pay life equal to ~'s power" (CR 119.4).
                if let (Some(def), "X") = (
                    w.as_deref().and_then(|w| w.strip_prefix(", where X is ")),
                    a.as_str(),
                ) {
                    if !def.contains(['{', '.']) {
                        // "you may pay that much life again" (Verrak, Warped Sengir).
                        let again = if def == "the life paid to activate it" {
                            "|pay that much life again"
                        } else {
                            ""
                        };
                        // "Pay 1 life for each card in your hand", "Pay 3 life for each
                        // velocity counter on ~": so much life for each thing counted.
                        let per = def
                            .strip_prefix("the number of ")
                            .map(|r| (1, r))
                            .or_else(|| {
                                let (k, r) = def.split_once(" times the number of ")?;
                                let k = (1..=20).find(|n| number_word(*n) == k)?;
                                Some((k, r))
                            })
                            .map(|(k, r)| format!("|pay {k} life for each {r}"))
                            .unwrap_or_default();
                        return format!(
                            "{{alt:pay X life, where X is {def}|pay life equal to {def}{again}{per}}}"
                        );
                    }
                }
                format!("pay {a} life{}", w.unwrap_or_default())
            }
            CostPart::Loyalty(n) => format!("{n}"),
            CostPart::SacrificeSelf => "sacrifice ~".into(),
            CostPart::Sacrifice { filter, count } => {
                // "Sacrifice all permanents you control": as many as there are.
                if matches!(count, Value::Count(g) if format!("{g:?}") == format!("{filter:?}")) {
                    let f = super::effects::strip_controller(filter);
                    let n = self.noun(&f, Num::Many);
                    return format!("sacrifice all {n} you control");
                }
                let det = self.det_for(count);
                let f = super::effects::strip_controller(filter);
                // "Sacrifice Blazing Torch" in an ability it grants: the object itself.
                if matches!(&f, Filter::Custom(n) if n == crate::granted_by::GRANTER) {
                    self.sacrificed = Some("~".into());
                    return "sacrifice ~".into();
                }
                let head = self.noun(&f, Num::One);
                self.sacrificed = head.split_whitespace().last().map(str::to_string);
                let n = self.noun_det(&f, det);
                format!("sacrifice {n}")
            }
            CostPart::DiscardSelf => "discard ~".into(),
            // "Discard the last card you drew this turn" (a single object a selection
            // names).
            CostPart::Discard {
                filter: Filter::In(sel),
                count: Value::Const(1),
                random: false,
            } if matches!(sel.as_ref(), Sel::Last(_)) => {
                format!("discard {}", self.sel(sel, players::Case::Obj))
            }
            CostPart::Discard {
                filter,
                count,
                random,
            } => {
                let noun = if matches!(filter, Filter::Any) {
                    "card".to_string()
                } else {
                    let n = self.noun(&filter.clone().in_zone(ZoneKind::Hand), Num::One);
                    n.trim_end_matches(" in a hand").to_string()
                };
                let (c, w) = self.counted(count, &noun);
                let r = if *random { " at random" } else { "" };
                format!("discard {c}{r}{}", w.unwrap_or_default())
            }
            CostPart::DiscardHand => "discard your hand".into(),
            CostPart::ExileSelf => match self.zone {
                FunctionZone::Graveyard => "exile ~ from your graveyard".into(),
                FunctionZone::Hand => "exile ~ from your hand".into(),
                _ => "exile ~".into(),
            },
            CostPart::Exile {
                filter,
                zone,
                count,
            } => {
                // A card in your graveyard or hand is yours; a permanent you control may
                // not be.
                let f = if matches!(zone, ZoneKind::Battlefield | ZoneKind::Stack) {
                    filter.clone()
                } else {
                    filter.clone().in_zone(*zone).and_owner_you()
                };
                let det = self.det_for(count);
                let mut n = self.noun_det(&f, det);
                // "Exile the top three black cards of your graveyard": all three.
                if let Filter::And(v) = &f {
                    let top = v
                        .iter()
                        .find_map(crate::kw::graveyard_top_n::number_and_quality);
                    if top.is_some_and(|(n, _)| !matches!(count, Value::Const(c) if *c == n)) {
                        n = self.gap(format!("some of {n}"));
                    }
                }
                // "Exile any number of historic cards from your graveyard with total mana
                // value 30 or greater" (The Capitoline Triad): the total after the zone.
                if let Some((head, tail)) = n.split_once(" with total ") {
                    let zone = [" in your graveyard", " in your hand"]
                        .into_iter()
                        .find(|z| tail.ends_with(z));
                    if let Some(z) = zone {
                        let total = &tail[..tail.len() - z.len()];
                        n = format!("{head}{z} with total {total}");
                    }
                }
                format!("exile {n}")
            }
            CostPart::ReturnToHand { filter, count } => {
                let det = self.det_for(count);
                let n = self.noun_det(filter, det);
                let owner = if matches!(count, Value::Const(1)) {
                    "its owner's"
                } else {
                    "their owners'"
                };
                format!("return {n} to {owner} hand")
            }
            CostPart::ReturnSelfToHand => "return ~ to its owner's hand".into(),
            CostPart::RemoveCounters { kind, count } => {
                if let Value::Const(n) = count {
                    if *n >= 1000 {
                        return format!("remove all {} from ~", plural(&counter_name(kind)));
                    }
                }
                // "Remove any number of storage counters from ~: Add {W} for each storage
                // counter removed this way."
                if matches!(count, Value::X) {
                    self.x_for_each =
                        Some(format!("for each {} removed this way", counter_name(kind)));
                }
                let (c, w) = self.counted(count, &counter_name(kind));
                // "sacrifice ~ unless you remove a +1/+1 counter from it".
                let me = self.me();
                format!("remove {c} from {me}{}", w.unwrap_or_default())
            }
            CostPart::RemoveCountersFromAmong {
                kind,
                filter,
                count,
            } => {
                let noun = match kind {
                    Some(k) => counter_name(k),
                    None => "counter".into(),
                };
                let (c, w) = self.counted(count, &noun);
                let w = w.unwrap_or_default();
                // "Remove two counters from ~" (counters of any kinds).
                if matches!(filter, Filter::Source) {
                    let m = self.me();
                    return format!("remove {c} from {m}{w}");
                }
                // "Remove a counter from a creature you control": one counter comes from
                // one of them.
                if matches!(count, Value::Const(1)) {
                    let f = self.noun_det(filter, nouns::Det::A);
                    return format!("remove {c} from {f}{w}");
                }
                let f = self.noun(filter, Num::Many);
                format!("remove {c} from among {f}{w}")
            }
            CostPart::AddCounters { kind, count } => {
                let (c, w) = self.counted(count, &counter_name(kind));
                format!("put {c} on ~{}", w.unwrap_or_default())
            }
            // "Tap enchanted creature": the permanent this one is attached to.
            CostPart::TapUntapped {
                filter: Filter::AttachedToSource,
                count: Value::Const(1),
            } => {
                let n = self.attached_noun();
                format!("tap {n}")
            }
            CostPart::TapUntapped { filter, count } => {
                let f = Filter::and(vec![Filter::Untapped, filter.clone()]);
                let det = self.det_for(count);
                let n = self.noun_det(&f, det);
                format!("tap {n}")
            }
            CostPart::TapTotalPower { filter, power, .. } => {
                let f = Filter::and(vec![Filter::Untapped, filter.clone()]);
                let n = self.noun(&f, Num::Many);
                let p = self.value(power);
                format!("tap any number of {n} with total power {p} or greater")
            }
            CostPart::UntapTapped { filter, count } => {
                let f = Filter::and(vec![Filter::Tapped, filter.clone()]);
                let det = self.det_for(count);
                let n = self.noun_det(&f, det);
                format!("untap {n}")
            }
            CostPart::PayEnergy(v) => match v {
                Value::Const(n) if *n > 0 => format!("pay {}", "{E}".repeat(*n as usize)),
                other => {
                    let s = self.value(other);
                    // "pay an amount of {E} equal to that creature's power" (a number
                    // that isn't just X).
                    if !matches!(other, Value::X | Value::Var(_)) {
                        format!("pay {{alt:{s} {{E}}|an amount of {{E}} equal to {s}}}")
                    } else {
                        format!("pay {s} {{E}}")
                    }
                }
            },
            CostPart::PayPlayerCounters { kind, count } if kind.as_str() == "energy" => match count
            {
                Value::Const(n) if *n > 0 => format!("pay {}", "{E}".repeat(*n as usize)),
                other => {
                    let s = self.value(other);
                    // "pay an amount of {E} equal to that creature's power" (a number
                    // that isn't just X).
                    if !matches!(other, Value::X | Value::Var(_)) {
                        format!("pay {{alt:{s} {{E}}|an amount of {{E}} equal to {s}}}")
                    } else {
                        format!("pay {s} {{E}}")
                    }
                }
            },
            CostPart::PayPlayerCounters { kind, count } => {
                let (c, w) = self.counted(count, &counter_name(kind));
                format!("pay {c}{}", w.unwrap_or_default())
            }
            CostPart::Mill(v) => {
                let (c, w) = self.counted(v, "card");
                format!("mill {c}{}", w.unwrap_or_default())
            }
            CostPart::RevealFromHand { filter, count } => {
                let noun = {
                    let n = self.noun(&filter.clone().in_zone(ZoneKind::Hand), Num::One);
                    n.trim_end_matches(" in a hand")
                        .trim_end_matches(" in your hand")
                        .to_string()
                };
                let (c, w) = self.counted(count, &noun);
                let s = format!("reveal {c} from your hand{}", w.unwrap_or_default());
                // "Reveal two cards from your hand that share a color".
                if !matches!(count, Value::Const(1)) {
                    let many = self.noun(&filter.clone().in_zone(ZoneKind::Hand), Num::Many);
                    let many = many
                        .trim_end_matches(" in hands")
                        .trim_end_matches(" in your hand")
                        .to_string();
                    if let (Some((head, _)), Some((_, rel))) =
                        (noun.split_once(" that "), many.split_once(" that "))
                    {
                        let (c2, w2) = self.counted(count, head);
                        return format!(
                            "{{alt:{s}|reveal {c2} from your hand that {rel}{}}}",
                            w2.unwrap_or_default()
                        );
                    }
                }
                s
            }
            CostPart::OneOf(costs) => {
                let items: Vec<String> = costs
                    .iter()
                    .map(|c| super::effects::lower_first(&self.cost(c)))
                    .collect();
                let mut s = items.join(" or ");
                // "pay {2}" rather than a bare "{2}" in a list of costs; after another
                // payment ("Pay 2 life or {2}", Tidal Control) the verb is shared.
                let shared_pay = items
                    .first()
                    .is_some_and(|f| f.to_lowercase().starts_with("pay "));
                for c in costs {
                    if c.parts.is_empty() {
                        if let Some(m) = &c.mana {
                            let m = m.to_string();
                            let pay = if shared_pay {
                                format!("{{alt:pay {m}|{m}}}")
                            } else {
                                format!("pay {m}")
                            };
                            s = s.replacen(&m, &pay, 1);
                        }
                    }
                }
                s
            }
            CostPart::RevealSelf => "reveal ~ from your hand".into(),
            // "exile one or more other artifacts you control with total mana value X".
            CostPart::AnyNumberOf { part, min } => {
                let two = match &**part {
                    CostPart::Exile { filter, zone, .. } => CostPart::Exile {
                        filter: filter.clone(),
                        zone: *zone,
                        count: Value::c(2),
                    },
                    CostPart::Sacrifice { filter, .. } => CostPart::Sacrifice {
                        filter: filter.clone(),
                        count: Value::c(2),
                    },
                    other => other.clone(),
                };
                let s = self.cost_part(&two);
                let n = if *min >= 1 {
                    "one or more"
                } else {
                    "any number of"
                };
                s.replacen(" two ", &format!(" {n} "), 1)
            }
            CostPart::AndPayItsManaCost(part) => {
                format!("{} and pay its mana cost", self.cost_part(part))
            }
            CostPart::RemoveCountersFromOne {
                kind,
                filter,
                count,
            } => {
                let noun = match kind {
                    Some(k) => counter_name(k),
                    None => "counter".into(),
                };
                let (c, w) = self.counted(count, &noun);
                let f = self.noun_det(filter, nouns::Det::A);
                format!("remove {c} from {f}{}", w.unwrap_or_default())
            }
            CostPart::ExertSelf => "exert ~".into(),
            CostPart::CollectEvidence(n) => format!("collect evidence {n}"),
            CostPart::CollectEvidenceOf(v) => {
                let v = self.value(v);
                format!("collect evidence X, where X is {v}")
            }
            CostPart::Forage => "forage".into(),
            CostPart::PutFromHandOnLibrary { filter, count, top } => {
                let noun = {
                    let n = self.noun(&filter.clone().in_zone(ZoneKind::Hand), Num::One);
                    n.trim_end_matches(" in a hand")
                        .trim_end_matches(" in your hand")
                        .to_string()
                };
                let (c, w) = self.counted(count, &noun);
                let pos = if *top {
                    "on top of"
                } else {
                    "on the bottom of"
                };
                let order = if matches!(count, Value::Const(1)) {
                    ""
                } else {
                    " in any order"
                };
                format!(
                    "put {c} from your hand {pos} your library{order}{}",
                    w.unwrap_or_default()
                )
            }
            CostPart::Effect(e) => {
                let s = self.effect(e);
                // "Cumulative upkeep—Have an opponent create a 1/1 red Survivor creature
                // token" ("—An opponent gains 1 life"): a cost another player performs.
                let last = match &**e {
                    Effect::Seq(v) => v.last(),
                    e => Some(e),
                };
                let by_other = last
                    .and_then(|l| self.actor_vp_peek(l))
                    .is_some_and(|(w, _, _)| !matches!(w, PlayerRef::You));
                if by_other {
                    format!("{{opt:have}} {s}")
                } else {
                    s
                }
            }
            CostPart::PayManaCostOf(s) => {
                let s = self.sel(s, players::Case::Poss);
                format!("pay {s} mana cost")
            }
            CostPart::PayManaCostOfLess(s, n) => {
                let s = self.sel(s, players::Case::Poss);
                format!("pay {s} mana cost reduced by {{{n}}}")
            }
            // "{X}, where X is the number of enchantments you control" (CR 107.3c).
            CostPart::DefinedX(v) => {
                let v = self.value(v);
                format!("{{X}}, where X is {v}")
            }
            CostPart::Repeated { cost, times } => {
                if let Some(s) = self.repeated_any_number(cost, times) {
                    return s;
                }
                let c = self.cost(cost);
                let t = match times {
                    Value::Count(f) => {
                        let n = self.for_each_noun(f);
                        format!("for each {n}")
                    }
                    // "{X}, where X is ~'s power": X generic mana is {1} X times.
                    other if c == "{1}" => {
                        let v = self.value(other);
                        // "{1} for each card in your graveyard".
                        if let Some(each) = v.strip_prefix("the number of ") {
                            return format!("{c} for each {each}");
                        }
                        return format!("{{X}}, where X is {v}");
                    }
                    other => {
                        let v = self.value(other);
                        format!("X times, where X is {v}")
                    }
                };
                format!("{c} {t}")
            }
        }
    }

    /// A cost as a verb phrase after "may"/"unless [player]": "pay {2}", "pay 3 life",
    /// "sacrifice a creature".
    pub(crate) fn cost_as_payment(&mut self, c: &Cost) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(m) = &c.mana {
            // "pays {1} for each {E} paid this way" (Aether Spike): X is the energy paid.
            if self.extra.x_paid && self.extra.x_energy && m.to_string() == "{X}" {
                parts.push("pay {alt:{X}|{1} for each {E} paid this way}".into());
            } else {
                parts.push(format!("pay {m}"));
            }
        }
        // What's done for each of several age counters: "have an opponent gain 1 life twice".
        if let Some((e, times)) = done_several_times(&c.parts) {
            let s = self.effect_as_payment(e);
            let times = match times {
                2 => "twice".into(),
                n => format!("{} times", number_word(n)),
            };
            parts.push(format!("{s} {times}"));
            return join_list(&parts, "and");
        }
        // The verb of the instruction that [`CostPart::And`] continues, once one has been met.
        let mut joined: Option<String> = None;
        for p in &c.parts {
            // "discard an Island card and another card": an instruction names its verb once.
            if let Some(verb) = joined.take() {
                let s = self.cost_part(p);
                parts.push(match s.split_once(' ') {
                    Some((v, "a card")) if v == verb => "another card".into(),
                    Some((v, what)) if v == verb => what.into(),
                    _ => s,
                });
                continue;
            }
            match p {
                CostPart::And => {
                    let of = |s: &String| s.split(' ').next().map(str::to_string);
                    joined = parts.last().and_then(of);
                }
                CostPart::Tap => parts.push("tap ~".into()),
                CostPart::Untap => parts.push("untap ~".into()),
                CostPart::Effect(e) => {
                    let s = self.effect_as_payment(e);
                    parts.push(s);
                }
                other => {
                    let s = self.cost_part(other);
                    // "pay {1} for each card revealed this way".
                    if matches!(other, CostPart::Repeated { .. }) && s.starts_with('{') {
                        parts.push(format!("pay {s}"));
                    } else {
                        parts.push(s);
                    }
                }
            }
        }
        // "pay {2} and 2 life".
        if parts.len() > 1 && parts.iter().all(|x| x.starts_with("pay ")) {
            for x in parts.iter_mut().skip(1) {
                *x = x["pay ".len()..].to_string();
            }
        }
        join_list(&parts, "and")
    }

    /// A cost that's an effect, as what the player who pays it does: "have ~ deal 4 damage to [that
    /// player]", "have an opponent gain 1 life".
    fn effect_as_payment(&mut self, e: &Effect) -> String {
        match e {
            Effect::DealDamage {
                source: Sel::This,
                amount,
                to: Sel::Players(PlayerRef::You),
            } => {
                return match amount {
                    Value::Const(n) => format!("have ~ deal {n} damage to you"),
                    v => format!("have ~ deal damage to you equal to {}", self.value(v)),
                }
            }
            Effect::Seq(v) => {
                if let [Effect::Choose {
                    kind: ChoiceKind::Opponent,
                    ..
                }, act] = &v[..]
                {
                    if let Some((_, does, _)) = self.actor_vp(act) {
                        return format!("have an opponent {does}");
                    }
                }
            }
            _ => {}
        }
        self.cost_part(&CostPart::Effect(Box::new(e.clone())))
    }

    /// An activated ability: "{cost}: {effect} {restrictions}".
    pub(crate) fn activated(&mut self, a: &ActivatedAbility) -> String {
        let saved = self.zone;
        self.zone = a.zone;
        let mut cost = self.cost(&a.cost);
        // "Exile any number of historic cards from your graveyard with total mana value 30
        // or greater: ..." (the amount chosen as X, `cost_parts::amount_as_x`): an X
        // nothing else in the ability uses is "any number of".
        if !a.is_loyalty && !x_used_beyond_cost(a) {
            for (from, to) in [
                ("Exile X ", "Exile any number of "),
                ("exile X ", "exile any number of "),
                ("Sacrifice X ", "Sacrifice any number of "),
                ("sacrifice X ", "sacrifice any number of "),
            ] {
                if cost.matches(from).count() == 1 {
                    cost = cost.replacen(from, to, 1);
                }
            }
        }
        // CR 606.4: a loyalty ability's "−X" cost removes X loyalty counters.
        if a.is_loyalty
            && a.cost.mana.is_none()
            && matches!(a.cost.parts.as_slice(), [CostPart::RemoveCounters { kind, count: Value::X }]
                if kind == crate::types::counters::LOYALTY)
        {
            cost = "−X".to_string();
        }
        // CR 717.2a: "[Cost]: Level N" is "[Cost]: This Class's level becomes N. Activate
        // only if this Class is level N-1 and only as a sorcery."
        if let Effect::SetClassLevel { level } = &a.body.effect {
            if matches!(a.timing, ActivationTiming::Sorcery)
                && matches!(&a.condition, Some(Condition::Compare(Value::ClassLevel, Cmp::Eq, Value::Const(n))) if *n as i64 + 1 == *level as i64)
                && a.max_per_turn.is_none()
                && a.max_per_turn_value.is_none()
                && a.max_total.is_none()
                && a.own_cost_changes.is_empty()
            {
                self.zone = saved;
                return format!("{cost}: Level {level}");
            }
        }
        let saved_salient = self.self_salient;
        // "Sacrifice ~: It deals 2 damage to any target."
        self.self_salient = cost.contains('~');
        let saved_exiles = std::mem::replace(
            &mut self.cost_exiles_self,
            a.cost
                .parts
                .iter()
                .any(|p| matches!(p, CostPart::ExileSelf)),
        );
        // "Remove any number of charge counters from ~: It deals that much damage": X is
        // the number removed.
        let saved_removed = std::mem::replace(
            &mut self.extra.x_removed,
            !a.is_loyalty
                && a.cost.parts.iter().any(|p| {
                    matches!(
                        p,
                        CostPart::RemoveCounters {
                            count: Value::X,
                            ..
                        }
                    )
                }),
        );
        let mut body = self.body(&a.body);
        self.extra.x_removed = saved_removed;
        self.self_salient = saved_salient;
        self.cost_exiles_self = saved_exiles;
        // "Remove all +1/+1 counters from ~: ... X ..., where X is the number of +1/+1
        // counters removed this way": X counters removed, X being all of them.
        let remove_all = super::tail_filters::remove_all_counters(a);
        if let Some(kind) = &remove_all {
            cost = cost.replacen(
                &format!("Remove X {kind} counters"),
                &format!("Remove all {kind} counters"),
                1,
            );
            if body.split(|c: char| !c.is_alphanumeric()).any(|w| w == "X") {
                // (Only counters of that kind were removed: "the number of counters
                // removed this way" is the same number.)
                let def =
                    format!(", where X is the number of {{opt:{kind}}} counters removed this way");
                body = match body.strip_suffix('.') {
                    Some(b) => format!("{b}{def}."),
                    None => format!("{body}{def}"),
                };
            }
        }
        let mut restr: Vec<String> = Vec::new();
        match a.timing {
            ActivationTiming::Instant => {}
            ActivationTiming::Sorcery => restr.push("as a sorcery".into()),
            ActivationTiming::YourUpkeep => restr.push("during your upkeep".into()),
            ActivationTiming::Combat => restr.push("during combat".into()),
            ActivationTiming::BeforeBlockers => {
                restr.push("during combat before blockers are declared".into())
            }
            ActivationTiming::YourTurn => restr.push("during your turn".into()),
            ActivationTiming::OpponentsTurn => restr.push("during an opponent's turn".into()),
            ActivationTiming::CombatWindow(ct) => restr.push(self.combat_timing(&ct)),
            ActivationTiming::AsInstant => restr.push("as an instant".into()),
        }
        // CR 702.142a: a boast ability can be activated only if the creature attacked this
        // turn and only once each turn; that's what "Boast —" says.
        let boast = self.keyword_ability == Some(crate::keywords::KeywordKind::Boast);
        // CR 702.57b: a forecast ability may be activated only during its owner's upkeep
        // and only once each turn; that's what "Forecast —" says.
        let forecast = self.keyword_ability == Some(crate::keywords::KeywordKind::Forecast);
        if forecast && matches!(a.timing, ActivationTiming::YourUpkeep) {
            restr.retain(|r| r != "during your upkeep");
        }
        if self.activated_only_if_exiled(a, &body) {
            restr.push("if ~ is exiled".into());
        }
        match a.max_per_turn {
            Some(1) if boast || forecast => {}
            None => {}
            Some(1) => restr.push("once each turn".into()),
            Some(2) => restr.push("twice each turn".into()),
            Some(n) => restr.push(format!("{} times each turn", number_word(n as i32))),
        }
        match a.max_total {
            None => {}
            Some(1) => restr.push("once".into()),
            Some(n) => restr.push(format!("{} times", number_word(n as i32))),
        }
        let solved = a.condition.as_ref().is_some_and(super::is_solved);
        // "X can't be 0." (CR 107.3a): the condition on the announced X alone.
        let x_not_zero = matches!(
            &a.condition,
            Some(Condition::Compare(Value::X, Cmp::Ge, Value::Const(1)))
        );
        // "Only the player ~ is attacking may activate this ability and only during the
        // declare attackers step": there is such a player only while ~ attacks one.
        let by_defender = matches!(&a.activator, Some(PlayerFilter::Ref(r))
            if matches!(r.as_ref(), PlayerRef::DefendingPlayer))
            && matches!(&a.condition, Some(Condition::And(v)) if matches!(v.as_slice(),
                [Condition::Phase(PhaseCond::DeclareAttackers), Condition::SelMatches(Sel::This, Filter::AttackingPlayer(PlayerRel::Any))]));
        // "Any player may activate this ability but only during their draw step": "your
        // turn" is the turn of the player activating it (CR 602.5b).
        let their = match (&a.condition, a.any_player) {
            (Some(Condition::And(v)), true) => match v.as_slice() {
                [Condition::YourTurn, Condition::Custom(c)] if c == "activation:draw_step" => {
                    Some("their draw step")
                }
                [Condition::YourTurn, Condition::Custom(c)]
                    if c == "activation:before_end_step" =>
                {
                    Some("their turn before the end step")
                }
                _ => None,
            },
            // "Any player may activate this ability but only during any upkeep step."
            (Some(Condition::Phase(PhaseCond::Upkeep)), true) => Some("any upkeep step"),
            _ => None,
        };
        // "{X}, {T}: Create a token that's a copy of the exiled card. X is the mana value
        // of that card.": X is defined by the card, so there's no X to pay without one
        // (Prototype Portal's ruling: it can't be activated then).
        let x_is = match &a.condition {
            Some(Condition::And(v)) => match v.as_slice() {
                [Condition::SelNonEmpty(s), Condition::Compare(Value::X, Cmp::Eq, Value::ManaValueOf(s2))]
                    if format!("{s:?}") == format!("{:?}", s2.as_ref()) =>
                {
                    let o = self.sel(s, players::Case::Poss);
                    Some(format!("X is {o} mana value."))
                }
                _ => None,
            },
            _ => None,
        };
        match a.condition.as_ref().filter(|_| {
            !solved
                && !boast
                && !x_not_zero
                && remove_all.is_none()
                && !by_defender
                && their.is_none()
                && x_is.is_none()
        }) {
            // "Activate only during your turn before attackers are declared."
            Some(Condition::YourTurn) => {
                if let ActivationTiming::CombatWindow(_) = a.timing {
                    let t = restr.remove(0);
                    restr.insert(0, format!("during your turn {t}"));
                } else {
                    restr.push("during your turn".into());
                }
            }
            // "Activate only during any upkeep step" / "... during your upkeep" / "...
            // during an opponent's upkeep".
            Some(Condition::Phase(PhaseCond::Upkeep)) => {
                restr.push("during any upkeep step".into())
            }
            Some(Condition::And(v))
                if matches!(
                    v.as_slice(),
                    [
                        Condition::YourTurn | Condition::NotYourTurn,
                        Condition::Phase(PhaseCond::Upkeep)
                    ]
                ) =>
            {
                let whose = if matches!(v[0], Condition::YourTurn) {
                    "your"
                } else {
                    "an opponent's"
                };
                restr.push(format!("during {whose} upkeep"));
            }
            // "Activate only during the declare blockers step."
            Some(Condition::Custom(n)) if n == "restrictions:declare_blockers_step" => {
                restr.push("during the declare blockers step".into())
            }
            // CR 702.178a: "Max speed — [ability]": the object has the ability as long as
            // your speed is 4.
            Some(Condition::MaxSpeed) => {}
            Some(c) => {
                let c = self.condition(c);
                restr.push(format!("if {c}"));
            }
            None => {}
        }
        let mut s = format!("{cost}: {body}");
        if let Some(x) = x_is {
            s = join_words(&[s, x]);
        }
        // "For each mana in this ability's activation cost, you may tap an untapped creature
        // you control rather than pay that mana." (before the activation instructions).
        for r in crate::payment_rules::ability_rules(a) {
            if let CostRule::TapRatherThanPayMana(f) = &r {
                let n = self.noun(f, Num::One);
                s = join_words(&[
                    s,
                    format!("For each mana in this ability's activation cost, you may tap an untapped {n} rather than pay that mana."),
                ]);
            }
        }
        if matches!(a.condition, Some(Condition::MaxSpeed)) && !solved && !boast {
            s = format!("Max speed — {s}");
        }
        for oc in &a.own_cost_changes {
            // Payment rules ("Spend only black mana on X") are written below.
            if matches!(oc.change, CostChange::Rule(_)) && oc.condition.is_none() {
                continue;
            }
            let c = self.own_cost_change(oc);
            s = join_words(&[s, c]);
        }
        if !restr.is_empty() {
            let r: Vec<String> = restr
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    if i == 0 {
                        r.clone()
                    } else {
                        format!("only {r}")
                    }
                })
                .collect();
            let restriction = format!("Activate only {}.", join_list(&r, "and"));
            // A modal ability says it on its header line ("{G}: Choose one. Activate only
            // once each turn.").
            match s.split_once('\n') {
                Some((head, modes)) if a.body.modal.is_some() && head.ends_with(" —") => {
                    let head = head.trim_end_matches(" —");
                    s = format!("{head}. {restriction}\n{modes}");
                }
                _ => s = join_words(&[s, restriction]),
            }
        }
        // "Activate no more times each turn than the number of snow Swamps you control."
        if let Some(v) = &a.max_per_turn_value {
            let n = self.value(v);
            s = join_words(&[s, format!("Activate no more times each turn than {n}.")]);
        }
        // "Any player may activate this ability but only as a sorcery."
        let sorcery_only = " Activate only as a sorcery.";
        if a.any_player && s.ends_with(sorcery_only) {
            s.truncate(s.len() - sorcery_only.len());
            s.push_str(" Any player may activate this ability but only as a sorcery.");
        } else if let (true, Some(t)) = (a.any_player, their) {
            s.push_str(&format!(
                " Any player may activate this ability but only during {t}."
            ));
        } else if a.any_player {
            s.push_str(" Any player may activate this ability.");
        }
        if a.only_opponents {
            s.push_str(" Only your opponents may activate this ability.");
        }
        if let Some(f) = &a.activator {
            let w = match f {
                PlayerFilter::Ref(r) if matches!(r.as_ref(), PlayerRef::ControllerOf(s) if matches!(s.as_ref(), Sel::AttachedTo)) => {
                    "the controller of the enchanted creature".to_string()
                }
                // "Only the player ~ is attacking may activate this ability" (CR 506.2).
                PlayerFilter::Ref(r) if matches!(r.as_ref(), PlayerRef::DefendingPlayer) => {
                    format!("the player {} is attacking", self.me())
                }
                // "Only ~'s owner may activate this ability."
                PlayerFilter::Ref(r) if matches!(r.as_ref(), PlayerRef::OwnerOf(s) if matches!(s.as_ref(), Sel::This)) =>
                {
                    format!("{}'s owner", self.me())
                }
                other => self.gap(format!("who may activate: {other:?}")),
            };
            if by_defender {
                s.push_str(&format!(
                    " Only {w} may activate this ability and only during the declare attackers step."
                ));
            } else {
                s.push_str(&format!(" Only {w} may activate this ability."));
            }
        }
        match (a.cant_be_copied, x_not_zero) {
            (true, true) => s.push_str(" This ability can't be copied and X can't be 0."),
            (true, false) => s.push_str(" This ability can't be copied."),
            (false, true) => s.push_str(" X can't be 0."),
            (false, false) => {}
        }
        // "Spend only black mana on X." (see `payment_rules`): after each mode of a modal
        // ability, as the card says it.
        for r in crate::payment_rules::ability_rules(a) {
            if matches!(r, CostRule::TapRatherThanPayMana(_)) {
                continue;
            }
            let t = format!(" {}.", capitalize(&super::statics::cost_rule_text(&r)));
            if a.body.modal.is_some() && s.contains("\n•") {
                s = s
                    .lines()
                    .map(|l| {
                        if l.trim_start().starts_with('•') {
                            format!("{l}{t}")
                        } else {
                            l.to_string()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
            } else {
                s.push_str(&t);
            }
        }
        self.zone = saved;
        let _ = third_person;
        if solved {
            return format!("Solved — {s}");
        }
        s
    }
}

pub(crate) trait OwnerYou {
    fn and_owner_you(self) -> Filter;
}

impl OwnerYou for Filter {
    /// Cost zones are the payer's own ("Exile a card from your graveyard").
    fn and_owner_you(self) -> Filter {
        let has_owner = match &self {
            Filter::And(v) => v.iter().any(|f| matches!(f, Filter::OwnedBy(_))),
            Filter::OwnedBy(_) => true,
            _ => false,
        };
        if has_owner {
            self
        } else {
            Filter::and(vec![self, Filter::OwnedBy(PlayerRel::You)])
        }
    }
}

/// The effect that the parts of a cost, joined into one instruction, all are, and how many of them
/// there are: a cumulative upkeep's for several age counters
/// (`cumulative_upkeep::expand_repeated`).
fn done_several_times(parts: &[CostPart]) -> Option<(&Effect, i32)> {
    let [first @ CostPart::Effect(e), rest @ ..] = parts else {
        return None;
    };
    let said = format!("{first:?}");
    let again = |x: &[CostPart]| matches!(x, [CostPart::And, p] if format!("{p:?}") == said);
    let times = 1 + rest.len() / 2;
    (times > 1 && rest.chunks(2).all(again)).then_some((&**e, times as i32))
}

/// Whether an activated ability uses its X anywhere but in a cost part's count: in its mana
/// cost, its effect, its targets or its condition.
fn x_used_beyond_cost(a: &ActivatedAbility) -> bool {
    fn walk(v: &serde_json::Value) -> bool {
        match v {
            serde_json::Value::String(s) => s == "X",
            serde_json::Value::Object(m) => m.values().any(walk),
            serde_json::Value::Array(a) => a.iter().any(walk),
            _ => false,
        }
    }
    let uses = |v: Result<serde_json::Value, _>| v.is_ok_and(|v| walk(&v));
    a.cost.mana.as_ref().is_some_and(|m| m.has_x())
        || uses(serde_json::to_value(&a.body))
        || uses(serde_json::to_value(&a.condition))
}
