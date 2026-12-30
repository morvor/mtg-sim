//! Static abilities ([`StaticAbility`], CR 604), restrictions, replacement effects
//! (CR 614–616), cost modifiers, and named custom behaviors.

use super::effects::{join_words, lower_first, third_person};
use super::nouns::Det;
use super::players::Case;
use super::values::split_controller;
use super::*;

/// A verb phrase with plural agreement: "gets +1/+1 and has flying" → "get +1/+1 and
/// have flying" (the comparison ignores agreement; this keeps renderings readable).
pub(crate) fn plural_vp(vp: &str) -> String {
    let fix = |w: &str| -> String {
        match w {
            "gets" => "get".into(),
            "has" => "have".into(),
            "is" => "are".into(),
            "gains" => "gain".into(),
            "loses" => "lose".into(),
            "can't" | "can" => w.into(),
            other => other.into(),
        }
    };
    let mut out = Vec::new();
    let mut first = true;
    for part in vp.split(" and ") {
        let (w, rest) = match part.split_once(' ') {
            Some((w, r)) => (w, format!(" {r}")),
            None => (part, String::new()),
        };
        if first || ["gets", "has", "is", "gains", "loses"].contains(&w) {
            out.push(format!("{}{rest}", fix(w)));
        } else {
            out.push(part.to_string());
        }
        first = false;
    }
    out.join(" and ")
}

/// A cost's instructions with the first verb as a gerund ("by sacrificing a land", "by
/// removing a counter").
pub(crate) fn gerund_first(s: &str) -> String {
    let (verb, rest) = s.split_once(' ').unwrap_or((s, ""));
    let g = match verb {
        "pay" => "paying",
        "sacrifice" => "sacrificing",
        "remove" => "removing",
        "discard" => "discarding",
        "exile" => "exiling",
        "tap" => "tapping",
        "untap" => "untapping",
        "return" => "returning",
        "put" => "putting",
        "reveal" => "revealing",
        "collect" => "collecting",
        other => return format!("{other} {rest}").trim_end().to_string(),
    };
    format!("{g} {rest}").trim_end().to_string()
}

/// `[common] and (a land or a nonland card)`: the cards a permission to "play lands and
/// cast spells from among [cards]" is for (a land is played, a nonland card cast, CR
/// 305.9): the common part.
fn lands_or_spells(f: &Filter) -> Option<Filter> {
    let Filter::And(v) = f else {
        return None;
    };
    let is_land = |x: &Filter| match x {
        Filter::Type(CardType::Land) => true,
        Filter::And(w) => w.iter().all(|y| matches!(y, Filter::Type(CardType::Land))),
        _ => false,
    };
    let is_nonland_card = |x: &Filter| match x {
        Filter::And(w) => w.iter().all(|y| {
            matches!(y, Filter::Card)
                || matches!(y, Filter::Not(l) if matches!(l.as_ref(), Filter::Type(CardType::Land)))
        }),
        _ => false,
    };
    let i = v.iter().position(|x| {
        matches!(x, Filter::Or(alts) if alts.len() == 2
            && alts.iter().any(is_land) && alts.iter().any(is_nonland_card))
    })?;
    let common: Vec<Filter> = v
        .iter()
        .enumerate()
        .filter(|(j, x)| *j != i && !matches!(x, Filter::Card))
        .map(|(_, x)| x.clone())
        .collect();
    Some(Filter::and(common))
}

/// "abilities": what isn't a spell.
fn is_no_spell(f: &Filter) -> bool {
    matches!(f, Filter::Not(x) if matches!(x.as_ref(), Filter::Spell))
}

/// "lands and [creature spells]": what a permission to play lands and cast spells of a kind
/// is for, besides lands.
fn lands_or_kind(f: &Filter) -> Option<Filter> {
    let Filter::Or(v) = f else {
        return None;
    };
    match v.as_slice() {
        [Filter::Type(CardType::Land), kind @ Filter::And(k)]
            if k.iter().any(|x| matches!(x, Filter::Spell)) =>
        {
            Some(kind.clone())
        }
        _ => None,
    }
}

/// The permanent this one is attached to, only while it's a creature.
fn attached_creature(f: &Filter) -> bool {
    attached_of_type(f, CardType::Creature)
}

/// "Fortified land": what the source is attached to while it's a land (CR 301.5f, 301.6).
fn attached_land(f: &Filter) -> bool {
    attached_of_type(f, CardType::Land)
}

fn attached_of_type(f: &Filter, ty: CardType) -> bool {
    matches!(f, Filter::And(v) if v.len() == 2
        && v.iter().any(|x| matches!(x, Filter::AttachedToSource))
        && v.iter().any(|x| matches!(x, Filter::Type(t) if *t == ty)))
}

fn filter_has(f: &Filter, p: &dyn Fn(&Filter) -> bool) -> bool {
    p(f) || match f {
        Filter::And(v) | Filter::Or(v) => v.iter().any(|x| filter_has(x, p)),
        Filter::Not(x) => filter_has(x, p),
        _ => false,
    }
}

/// Whether a static ability grants abilities to Equipment: the objects it affects are
/// Equipment, or it affects the permanent this one is attached to only as long as that
/// permanent is an Equipment. An ability granted to an Equipment calls the creature it's
/// attached to "equipped creature" (CR 301.5).
pub(crate) fn grants_to_equipment(s: &StaticAbility) -> bool {
    let StaticEffect::Continuous { affected, mods } = &s.effect else {
        return false;
    };
    if !mods
        .iter()
        .any(|m| matches!(m, Modification::AddAbility(_)))
    {
        return false;
    }
    let equipment = |f: &Filter| match f {
        Filter::Subtype(t) => t == "Equipment",
        Filter::And(v) => v
            .iter()
            .any(|x| matches!(x, Filter::Subtype(t) if t == "Equipment")),
        _ => false,
    };
    equipment(affected)
        || (matches!(affected, Filter::AttachedToSource)
            && matches!(&s.condition, Some(Condition::SelMatches(Sel::AttachedTo, f)) if equipment(f)))
        // "Clues you control are Equipment in addition to their other types and have
        // "Equipped creature gets +2/+0"": the objects it makes Equipment.
        || mods.iter().any(|m| {
            matches!(m, Modification::AddSubtypes(v) | Modification::SetSubtypes(v) if v.iter().any(|t| t == "Equipment"))
        })
}

impl Renderer<'_> {
    pub(crate) fn static_ability(&mut self, s: &StaticAbility) -> String {
        if let Some(l) = self.infinity_static(s) {
            return l;
        }
        // "[...] loses all abilities and becomes [...]. If ~ leaves the battlefield, this
        // effect continues until end of turn." (`patterns/lingering_statics.rs`): what
        // the objects are while it applies, said as what they become.
        if let Some(d) = &s.lingers {
            let mut inner = s.clone();
            inner.lingers = None;
            let l = self.static_ability(&inner);
            let l = l
                .trim_end_matches('.')
                .replace(" and are ", " and {alt:are|is|becomes} ")
                .replace(" and is ", " and {alt:are|is|becomes} ");
            let until = match d {
                Duration::EndOfTurn => "end of turn",
                _ => return self.gap("a static ability's effect continuing"),
            };
            return format!(
                "{l}. If ~ leaves the battlefield, this effect continues until {until}."
            );
        }
        // "Creature spells you cast gain offspring {2} as you cast them." (CR 610.5)
        if s.as_cast {
            let mut inner = s.clone();
            inner.as_cast = false;
            let l = self.static_ability(&inner);
            if let Some(at) = l.find(" you cast") {
                let (head, tail) = l.split_at(at);
                if let Some((before, after)) = tail.split_once(" have ") {
                    return format!("{head}{before} gain {after} as you cast them");
                }
            }
            return l;
        }
        if matches!(&s.effect, StaticEffect::Continuous { affected: Filter::Or(v), .. } if v.len() > 6)
        {
            if let Some(l) = self.attempt(|r| r.off_battlefield_static(s)) {
                return l;
            }
        }
        // CR 702.178a: "Max speed — [ability]" means "As long as your speed is 4, this
        // object has [ability]": a static ability that applies as long as you have max
        // speed. Cards may also say the condition.
        if matches!(s.condition, Some(Condition::MaxSpeed)) {
            let mut inner = s.clone();
            inner.condition = None;
            // "Max speed — [activated ability]" is a static ability that gives it.
            let granted = match &s.effect {
                StaticEffect::Continuous {
                    affected: Filter::Source,
                    mods,
                } => match mods.as_slice() {
                    [Modification::AddAbility(a)] => Some(a.clone()),
                    _ => None,
                },
                _ => None,
            };
            let (i, c) = self.two_ways(
                |r| match &granted {
                    Some(a) => r.ability(a),
                    None => r.static_ability(&inner),
                },
                |r| r.static_ability_conditioned(s),
            );
            return format!("{{alt:Max speed — {i}|{c}}}");
        }
        self.static_ability_conditioned(s)
    }

    pub(crate) fn static_ability_conditioned(&mut self, s: &StaticAbility) -> String {
        // Duplicant's "has the power, toughness, and creature types of the last creature
        // card exiled with it" (`last_exiled_terms.rs`).
        if let Some(l) = self.last_exiled_static(s) {
            return l;
        }
        if let Some(l) = self.statics_7(s) {
            return l;
        }
        // "Cast this spell only during combat": no player can cast it unless (CR 601.3).
        if let (
            Some(Condition::Not(c)),
            StaticEffect::Restriction(Restriction::CantCast {
                who: PlayerFilter::Any,
                what: Filter::Source,
            }),
        ) = (&s.condition, &s.effect)
        {
            let m = self.me();
            let when = match c.as_ref() {
                Condition::YourTurn => "during your turn".to_string(),
                Condition::Phase(PhaseCond::Combat) => "during combat".to_string(),
                // "You can't cast ~ unless there are seven or more cards in your graveyard."
                // (the player who would cast it, CR 601.3).
                other => {
                    let c = self.condition(other);
                    return format!("{{alt:Cast {m} only if {c}|You can't cast {m} unless {c}}}.");
                }
            };
            return format!("Cast {m} only {when}.");
        }
        // CR 717.2a: the abilities printed with a class level bar: "As long as this Class
        // is level N or greater, it has [abilities]" (the bar is the activated ability).
        if let (
            Some(Condition::Compare(Value::ClassLevel, Cmp::Ge, Value::Const(_))),
            StaticEffect::Continuous {
                affected: Filter::Source,
                mods,
            },
        ) = (&s.condition, &s.effect)
        {
            if !mods.is_empty()
                && mods
                    .iter()
                    .all(|m| matches!(m, Modification::AddAbility(_)))
            {
                let lines: Vec<String> = mods
                    .iter()
                    .filter_map(|m| match m {
                        Modification::AddAbility(a) => Some(self.nested_ability(a)),
                        _ => None,
                    })
                    .collect();
                return lines.join("\n");
            }
        }
        if let Some(t) = self.level_symbol(s).or_else(|| self.station_symbol(s)) {
            return t;
        }
        // "Solved — [ability]" (CR 720.3b), compiled as the ability granted while solved.
        if s.condition.as_ref().is_some_and(super::is_solved) {
            if let StaticEffect::Continuous {
                affected: Filter::Source,
                mods,
            } = &s.effect
            {
                if let [Modification::AddAbility(a)] = mods.as_slice() {
                    let inner = self.nested_ability(a);
                    return format!("Solved — {inner}");
                }
            }
            let mut s2 = s.clone();
            s2.condition = None;
            let inner = self.static_ability(&s2);
            return format!("Solved — {inner}");
        }
        let saved = self.self_salient;
        self.self_salient = false;
        if let StaticEffect::Continuous {
            affected: Filter::Source,
            ..
        } = &s.effect
        {
            self.subject_types = self.info.card_types.iter().collect();
        }
        let e = match &s.condition {
            // "Once during each of your turns, you may cast a Zombie creature spell from
            // your graveyard" (`once_each_turn.rs`).
            Some(Condition::And(v)) if self.once_each_turn_permission(v, &s.effect).is_some() => {
                self.once_each_turn_permission(v, &s.effect)
                    .unwrap_or_default()
            }
            Some(c @ Condition::Custom(_))
                if self
                    .once_each_turn_permission(std::slice::from_ref(c), &s.effect)
                    .is_some() =>
            {
                self.once_each_turn_permission(std::slice::from_ref(c), &s.effect)
                    .unwrap_or_default()
            }
            // A once-each-turn permission or alternative cost ("Once during each of your
            // turns, you may cast a creature spell from your graveyard", see
            // `kw/once_each_turn_cast.rs`).
            Some(c) if crate::kw::once_each_turn_cast::condition_slot(c).is_some() => {
                let yours = matches!(c, Condition::And(v) if v.iter().any(|x| matches!(x, Condition::YourTurn)));
                // (One such spell: "for a spell you cast from exile", "you may cast a spell
                // from your hand".)
                let one = match &s.effect {
                    StaticEffect::PlayPermission(pp) if pp.terms.limit.is_none() => {
                        let mut one = pp.clone();
                        one.terms.limit = Some(1);
                        StaticEffect::PlayPermission(one)
                    }
                    e => e.clone(),
                };
                let e = self.static_effect(&one).replace(
                    "the mana cost for spells you cast",
                    "the mana cost for a spell you cast",
                );
                let when = if yours {
                    "once during each of your turns"
                } else {
                    "once each turn"
                };
                format!("{when}, {}", lower_first(&e))
            }
            // "You may pay {0} rather than pay the power-up cost of the first power-up
            // ability you activate during each of your turns."
            Some(Condition::YourTurn)
                if matches!(&s.effect, StaticEffect::CostModifier(cm)
                    if super::tail_parts::first_ability_alt_cost(self, cm, true).is_some()) =>
            {
                let StaticEffect::CostModifier(cm) = &s.effect else {
                    return self.gap("cost modifier");
                };
                super::tail_parts::first_ability_alt_cost(self, cm, true).unwrap_or_default()
            }
            // "During turns other than yours, spells you cast cost {1} less to cast."
            Some(c @ (Condition::NotYourTurn | Condition::YourTurn))
                if matches!(&s.effect, StaticEffect::CostModifier(cm) if matches!(cm.change, CostChange::ReduceGeneric(_) | CostChange::IncreaseGeneric(_)))
                    && !self.static_if =>
            {
                let e = self.static_effect(&s.effect);
                let e = e.trim_end_matches('.').to_string();
                let (cond, during) = if matches!(c, Condition::YourTurn) {
                    ("it's your turn", "during your turn")
                } else {
                    ("it's not your turn", "during turns other than yours")
                };
                format!("{{alt:{e} if {cond}|{e} {during}}}")
            }
            // Cost modifiers state their condition with "if" ("This spell costs {2} less
            // to cast if ...").
            Some(c) if matches!(s.effect, StaticEffect::CostModifier(_)) => {
                let e = self.static_effect(&s.effect);
                let c = self.condition(c);
                let e = e.trim_end_matches('.');
                // Or "As long as ..." (a static ability's condition, CR 611.3a; see
                // `RenderedFace::static_if`).
                if self.static_if {
                    format!("as long as {c}, {}", lower_first(e))
                } else {
                    format!("{e} if {c}")
                }
            }
            Some(Condition::YourTurn) => {
                let e = self.static_effect(&s.effect);
                format!("during your turn, {}", lower_first(&e))
            }
            Some(Condition::NotYourTurn) => {
                let e = self.static_effect(&s.effect);
                format!("during turns other than yours, {}", lower_first(&e))
            }
            // "Players can't cast spells during combat."
            Some(Condition::Phase(PhaseCond::Combat)) => {
                let e = self.static_effect(&s.effect);
                format!("{} during combat", e.trim_end_matches('.'))
            }
            // "~ can't attack or block unless an opponent has eight or more cards in their
            // graveyard."
            Some(Condition::Not(c)) if matches!(s.effect, StaticEffect::Restriction(_)) => {
                let e = self.static_effect(&s.effect);
                let c = self.condition(c);
                format!("{} unless {c}", e.trim_end_matches('.'))
            }
            // "If you would draw a card while you have no cards in hand, draw two cards
            // instead": a replacement effect that applies while the condition is true.
            Some(c) if matches!(s.effect, StaticEffect::Replacement(_)) && self.static_if => {
                let c = self.condition(c);
                let e = self.static_effect(&s.effect);
                match e.split_once(", ") {
                    // (Not inside one of several alternative wordings: the others would go
                    // without the condition.)
                    Some((head, rest))
                        if (head.starts_with("if ") || head.starts_with("If "))
                            && head.matches('{').count() == head.matches('}').count() =>
                    {
                        format!("{head} while {c}, {rest}")
                    }
                    // "If you control a creature, damage that would reduce your life total
                    // to less than 1 reduces it to 1 instead."
                    _ => format!("if {c}, {}", lower_first(&e)),
                }
            }
            Some(c) => {
                // "As long as ~ is enchanted, it has ..." / "~ has ... as long as it's
                // enchanted": the condition comes first or last, so the object itself is
                // named by "~" or "it" in either place.
                self.self_salient = true;
                let mut c = self.condition(c);
                // "As long as ~ is in your graveyard and you control a Forest": an ability
                // that functions only from the graveyard (CR 113.6).
                if s.zone == FunctionZone::Graveyard
                    && matches!(&s.effect, StaticEffect::Continuous { affected, .. }
                        if !matches!(affected, Filter::Source))
                    && !c.contains("graveyard")
                {
                    c = format!("{} is in your graveyard and {c}", self.me());
                }
                let e = self.static_effect(&s.effect);
                // A static ability's effect applies whenever its condition is true (CR
                // 604.2, 611.3a): "~ can't attack if defending player controls an
                // untapped creature" says the same as "as long as" (the face's other
                // rendering, `RenderedFace::static_if`).
                if self.static_if {
                    format!("if {c}, {}", lower_first(&e))
                } else if let Some(rest) = c.strip_prefix("it's your turn and ") {
                    // "As long as it's your turn and you control an Army, ~ is an artifact
                    // creature" / "During your turn, as long as ~ is equipped, it has
                    // double strike": the condition after the effect, joined either way.
                    let e = lower_first(&e);
                    let e = e.trim_end_matches('.');
                    format!("{e} {{alt:as long as it's your turn and|during your turn, as long as}} {rest}")
                } else {
                    format!("as long as {c}, {}", lower_first(&e))
                }
            }
            // "As long as ~ isn't on the battlefield, it's a 1/1 Insect creature in
            // addition to its other types." (CR 113.6c)
            None if s.zone == FunctionZone::AnywhereExcept(ZoneKind::Battlefield) => {
                // What it is elsewhere isn't known: "in addition to its other types".
                self.subject_types.clear();
                let me = self.me();
                let e = self.static_effect(&s.effect);
                let e = match e
                    .strip_prefix(&format!("{me} is "))
                    .or_else(|| e.strip_prefix("~it is "))
                {
                    Some(rest) => format!("it's {rest}"),
                    None => lower_first(&e),
                };
                format!("as long as {me} isn't on the battlefield, {e}")
            }
            // "As long as ~ is on the stack, spells that target it cost {2} more to cast."
            // (an instant's or sorcery's static ability, CR 113.6).
            None if s.zone == FunctionZone::Stack
                && matches!(
                    s.effect,
                    StaticEffect::CostModifier(_) | StaticEffect::Continuous { .. }
                ) =>
            {
                let me = self.me();
                let e = lower_first(&self.static_effect(&s.effect))
                    .replace(&format!("target {me} "), "target it ")
                    .replace(&format!("targets {me} "), "target it ");
                format!("as long as {me} is on the stack, {e}")
            }
            None => self.static_effect(&s.effect),
        };
        self.subject_types.clear();
        self.self_salient = saved;
        let mut e = e;
        // CR 702.16n, 702.16p: protection that doesn't make some permanents fall off.
        if let StaticEffect::Continuous { mods, .. } = &s.effect {
            for m in mods {
                let Modification::AddKeyword(k) = m else {
                    continue;
                };
                if k.kind != crate::keywords::KeywordKind::Protection {
                    continue;
                }
                let what = match k.text.as_deref() {
                    Some(crate::choices::DOESNT_REMOVE_SOURCE) => self.me(),
                    Some(crate::kw::protection::DOESNT_REMOVE_AURAS) => "Auras".into(),
                    Some(crate::kw::protection::DOESNT_REMOVE_ATTACHED) => {
                        "Auras and Equipment you control that are already attached to it".into()
                    }
                    _ => continue,
                };
                e = format!(
                    "{}. This effect doesn't remove {what}",
                    e.trim_end_matches('.')
                );
                break;
            }
        }
        let e = capitalize(e.trim());
        if e.ends_with('.') || e.ends_with('"') {
            e
        } else {
            format!("{e}.")
        }
    }

    pub(crate) fn restriction_subject(&mut self, f: &Filter) -> String {
        self.affected_subject(f)
    }

    /// The subject for a static effect on objects: "~", "enchanted creature", "creatures
    /// you control".
    /// `f` without the "first ... each turn" quality (`kw::first_spell_each_turn`), when
    /// it has it.
    fn first_each_turn(f: &Filter) -> Option<Filter> {
        let first = crate::kw::first_spell_each_turn::FIRST_THIS_TURN;
        let Filter::And(v) = f else {
            return None;
        };
        if !v
            .iter()
            .any(|x| matches!(x, Filter::Custom(n) if n == first))
        {
            return None;
        }
        let rest: Vec<Filter> = v
            .iter()
            .filter(|x| !matches!(x, Filter::Custom(n) if n == first))
            .cloned()
            .collect();
        Some(if rest.len() == 1 {
            rest.into_iter().next().unwrap_or(Filter::Any)
        } else {
            Filter::And(rest)
        })
    }

    /// "instant or sorcery spell" (singular, no article).
    pub(crate) fn spell_noun_one(&mut self, f: &Filter) -> String {
        let n = self.noun(f, Num::One);
        let n = n.trim_end_matches(" you control").to_string();
        if n.contains("spell") {
            n
        } else if n == "permanent" || n == "card" {
            "spell".into()
        } else {
            format!("{n} spell")
        }
    }

    /// The subject of a restriction: spells are the ones on the stack ("spells you control
    /// can't be countered").
    fn restricted_subject(&mut self, f: &Filter) -> String {
        if filter_has(f, &|x| matches!(x, Filter::Spell)) && Self::first_each_turn(f).is_none() {
            return self.noun_det(f, Det::Plural);
        }
        self.affected_subject(f)
    }

    /// The subject of a static effect on `f` ("enchanted creature", "~").
    pub(crate) fn static_subject(&mut self, f: &Filter) -> String {
        self.affected_subject(f)
    }

    pub(crate) fn affected_subject(&mut self, f: &Filter) -> String {
        if let Some(base) = Self::first_each_turn(f) {
            // "The first historic spell you cast each turn has convoke."
            let n = self.spell_noun_one(&base);
            return format!("the first {n} you cast each turn");
        }
        if attached_creature(f) {
            // "Enchanted creature gets -4/-0" on an Aura that can enchant a Vehicle: the
            // enchanted permanent while it's a creature ("enchanted"/"equipped" as the
            // attachment is named).
            let n = self.attached_noun();
            let head = n.split(' ').next().unwrap_or("enchanted");
            return format!("{head} creature");
        }
        if attached_land(f) {
            return self.attached_noun();
        }
        match f {
            Filter::Source => self.me(),
            Filter::AttachedToSource => self.attached_noun(),
            Filter::In(sel) => self.sel(sel, Case::Subj),
            other => {
                let s = self.noun_det(other, Det::Plural);
                // Abilities granted to spells are granted as they're cast (CR 601.2a, see
                // `next_spell::is_cast_grant`): "spells you cast have convoke".
                if filter_has(other, &|x| matches!(x, Filter::Spell)) {
                    s.replace("spells you control", "spells you cast")
                        .replace("spell you control", "spell you cast")
                        .replace("spells} you control", "spells} you cast")
                } else {
                    s
                }
            }
        }
    }

    pub(crate) fn static_effect(&mut self, e: &StaticEffect) -> String {
        if let Some(s) = self.one_off_static(e) {
            return s;
        }
        if let Some(s) = self.procedure_static(e) {
            return s;
        }
        match e {
            StaticEffect::Continuous { affected, mods } => {
                if let Some(s) = self.spent_some_static(affected, mods) {
                    return s;
                }
                if mods.len() == 1 {
                    if let Modification::CdaPT(p, t) = &mods[0] {
                        return self.cda_pt(affected, p, t);
                    }
                    // "You control enchanted creature."
                    if let Modification::SetController(p) = &mods[0] {
                        let obj = self.affected_subject(affected);
                        let w = self.player(p, Case::Subj);
                        let verb = if w == "you" { "control" } else { "controls" };
                        return format!("{w} {verb} {obj}");
                    }
                }
                let subj = self.affected_subject(affected);
                let vp = self.mods_vp(mods, false);
                let plural = !matches!(
                    affected,
                    Filter::Source | Filter::AttachedToSource | Filter::In(_)
                ) && !attached_creature(affected)
                    && !attached_land(affected);
                if plural {
                    format!("{subj} {}", plural_vp(&vp))
                } else {
                    format!("{subj} {vp}")
                }
            }
            StaticEffect::PlayerEffect { affected, effect } => {
                let who = self.player_filter_as_ref(affected);
                self.player_modification(&who, effect)
            }
            StaticEffect::Restriction(r) => self.restriction(r),
            StaticEffect::Rule(r) => self.game_rule(r),
            StaticEffect::CostModifier(cm) => self.cost_modifier(cm),
            StaticEffect::Replacement(def) => self.replacement(def, None),
            StaticEffect::PlayPermission(pp) => self.play_permission(pp),
            StaticEffect::ActivationPermission(ap) => self.activation_permission("you", ap),
            StaticEffect::FlashPermission { who, what } => {
                if let Some(s) = self.flash_permission_named(*who, what) {
                    return s;
                }
                // "Any player may cast Sliver spells as though they had flash."
                let w = if matches!(who, PlayerRel::Any) {
                    "any player".to_string()
                } else {
                    self.rel_subject(*who)
                };
                let s = self.spell_noun_plural(what);
                format!("{w} may cast {s} as though they had flash")
            }
            StaticEffect::AdditionalTrigger { sources, cause } => {
                let s = self.noun_det(sources, Det::A);
                // "Room abilities of dungeons you own trigger an additional time": a
                // dungeon's triggered abilities are its room abilities (CR 309.4c), and a
                // dungeon is only ever in the command zone (CR 309.2a).
                let dungeons_you_own = matches!(sources, Filter::And(v)
                    if v.len() == 3
                        && v.iter().any(|x| matches!(x, Filter::Type(CardType::Dungeon)))
                        && v.iter().any(|x| matches!(x, Filter::OwnedBy(PlayerRel::You)))
                        && v.iter().any(|x| matches!(x, Filter::InZone(ZoneKind::Command))));
                match cause {
                    None if dungeons_you_own => format!(
                        "{{alt:if a triggered ability of {s} triggers, that ability triggers an additional time|room abilities of dungeons you own trigger an additional time}}"
                    ),
                    None => format!(
                        "if a triggered ability of {s} triggers, that ability triggers an additional time"
                    ),
                    Some(c) => {
                        let t = self.trigger_text(c);
                        let t = t.trim_start_matches("whenever ").to_string();
                        // "If an artifact or creature entering causes ...": the event as a
                        // gerund.
                        let t = if let TriggerCond::TurnedFaceUp(_) = c.as_ref() {
                            "turning a face-down permanent face up".to_string()
                        } else if let Some(x) = t.strip_suffix(" enters") {
                            format!("{x} entering {{opt:the battlefield}}")
                        } else if let Some(x) = t.strip_suffix(" is dealt damage") {
                            format!("{x} being dealt damage")
                        } else if let Some(x) = t.strip_suffix(" dies") {
                            format!("{x} dying")
                        } else if let Some(x) = t.strip_suffix(" attacks") {
                            format!("{x} attacking")
                        } else if let Some((x, y)) = t.split_once(" deals ") {
                            format!("{x} dealing {y}")
                        } else if let Some((x, y)) = t.split_once(" draws ") {
                            format!("{x} drawing {y}")
                        } else if let Some(x) = t.strip_suffix(" gain life") {
                            format!("{x} gaining life")
                        } else {
                            t
                        };
                        format!(
                            "if {t} causes a triggered ability of {s} to trigger, that ability triggers an additional time"
                        )
                    }
                }
            }
            StaticEffect::SpendAsAnyColor { applies_to, types } => {
                let what = self.cost_target(applies_to);
                let t = if types.is_empty() {
                    "mana".to_string()
                } else {
                    let w: Vec<String> = types.iter().map(|t| mana_symbol(*t)).collect();
                    format!("{} mana", join_list(&w, "or"))
                };
                format!("you may spend {t} as though it were mana of any color to pay {what}")
            }
            StaticEffect::OpeningHand {
                delayed,
                not_starting_player,
                counters,
                then,
            } => match delayed {
                None => {
                    let mut s = String::from("if ~ is in your opening hand");
                    if *not_starting_player {
                        s.push_str(" and you're not the starting player");
                    }
                    s.push_str(", you may begin the game with ~it on the battlefield");
                    for (k, n) in counters {
                        let c = super::counter_name(k);
                        let c = match n {
                            1 if c.starts_with(['a', 'e', 'i', 'o', 'u']) => format!("an {c}"),
                            1 => format!("a {c}"),
                            n => format!("{} {c}s", super::number_word(*n as i32)),
                        };
                        s.push_str(&format!(" with {c} on ~it"));
                    }
                    if let Some(e) = then {
                        let e = self.effect(e);
                        s.push_str(&format!(". If you do, {}", lower_first(&e)));
                    }
                    s
                }
                Some(d) => {
                    let (t, b) = d.as_ref();
                    // CR 103.? leylines and chancellors: the first upkeep of the game.
                    let t = match t {
                        TriggerCond::BeginningOf {
                            step: TriggerStep::Upkeep,
                            whose: PlayerRel::Any,
                        } => "at the beginning of the first upkeep".to_string(),
                        TriggerCond::Custom(n)
                            if n
                                == crate::kw::first_spell_of_game::OPPONENT_FIRST_SPELL_OF_GAME =>
                        {
                            "when each opponent casts their first spell of the game".to_string()
                        }
                        t => self.trigger_text(t),
                    };
                    // The delayed triggered ability's event ("counter that spell"): its
                    // body is about the triggering spell.
                    let b = self.in_event_scope(|r| r.body(b));
                    format!(
                        "you may reveal ~ from your opening hand. If you do, {t}, {}",
                        lower_first(&b)
                    )
                }
            },
            StaticEffect::PregameChoice {
                kind,
                only_if_commander,
            } => {
                let c = self.choice(kind);
                if *only_if_commander {
                    format!("if ~ is your commander, choose {c} before the game begins")
                } else {
                    format!("choose {c} before the game begins")
                }
            }
            StaticEffect::BeforeShuffleExile { what, at_least: 0 } => {
                let n = self.noun_det(what, Det::A);
                format!(
                    "before you shuffle your deck to start the game, you may reveal ~ from your deck and exile {n} you drafted that isn't in your deck"
                )
            }
            StaticEffect::BeforeShuffleExile { what, at_least } => {
                let n = self.noun_det(
                    what,
                    Det::Count(format!("{} or more", number_word(*at_least as i32))),
                );
                format!(
                    "before you shuffle your deck to start the game, you may reveal ~ from your deck and exile {n} you drafted that aren't in your deck"
                )
            }
            StaticEffect::Companion(dc) => {
                let c = self.deck_condition(dc);
                format!("companion — {c}")
            }
            StaticEffect::AnyTimeCouldMulligan(e) => {
                let e = self.effect(e);
                format!("any time you could mulligan and ~ is in your hand, you may {e}")
            }
            StaticEffect::DelayedTriggerAsEnters {
                condition,
                trigger,
                body,
            } => {
                let t = self.trigger_text(trigger);
                let b = self.in_event_scope(|r| r.body(body));
                match condition {
                    Some(c) => {
                        let c = self.condition(c);
                        format!("if {c}, {t}, {}", lower_first(&b))
                    }
                    None => format!("{t}, {}", lower_first(&b)),
                }
            }
            StaticEffect::SpecialAction(def) => {
                let who = self.player_filter_object(&def.who);
                let c = self.cost_as_payment(&def.cost);
                let what = match &def.action {
                    SpecialActionEffect::Effect(e) => self.effect(e),
                    SpecialActionEffect::IgnoreSourceEffects => {
                        "that player ignores this effect until end of turn".into()
                    }
                    SpecialActionEffect::StopDelayedTrigger => {
                        "that ability doesn't trigger".into()
                    }
                };
                format!("{who} may {c} any time they could cast an instant. If they do, {what}")
            }
            StaticEffect::LookAtTopCard(r) => {
                let w = self.rel_subject(*r);
                let p = if w == "you" { "your" } else { "their" };
                format!("{w} may look at the top card of {p} library any time")
            }
            // "Players play with the top card of their libraries revealed": each player
            // with their own.
            StaticEffect::RevealTopCard(PlayerRel::Any) => {
                "players play with the top card of their libraries revealed".into()
            }
            StaticEffect::RevealTopCard(PlayerRel::Opponent) => {
                "your opponents play with the top card of their libraries revealed".into()
            }
            StaticEffect::RevealTopCard(r) => {
                let p = self.rel_possessive(*r, Num::One);
                format!("play with the top card of {p} library revealed")
            }
            StaticEffect::AdditionalLandPlays(r, n) if *n == ANY_NUMBER_OF_LANDS => {
                let w = self.rel_subject(*r);
                let p = if w == "you" { "your" } else { "their" };
                format!("{w} may play any number of lands on each of {p} turns")
            }
            StaticEffect::AdditionalLandPlays(r, n) => {
                let w = self.rel_subject(*r);
                // "Each player may play an additional land on each of their turns."
                let w = if w == "a player" {
                    "{alt:a player|each player}".to_string()
                } else {
                    w
                };
                let p = if w == "you" { "your" } else { "their" };
                match n {
                    1 => format!("{w} may play an additional land on each of {p} turns"),
                    n => format!(
                        "{w} may play {} additional lands on each of {p} turns",
                        number_word(*n as i32)
                    ),
                }
            }
            StaticEffect::Dice(d) => self.dice_static(d),
            StaticEffect::AttachOnlyTo(f) => {
                let n = self.noun_det(f, super::nouns::Det::A);
                format!("~ can be attached only to {n}")
            }
            // "You can't cast ~ during your first, second, or third turns of the game."
            StaticEffect::CastOnlyIf(Condition::Not(inner))
                if crate::rule_statics::turns_taken::early_turns_n(inner).is_some() =>
            {
                let n = crate::rule_statics::turns_taken::early_turns_n(inner).unwrap_or(1);
                let l = crate::rule_statics::turns_taken::ordinal_list(n);
                format!("you can't cast ~ during your {l} turns of the game")
            }
            StaticEffect::CastOnlyIf(c) => {
                let c = self.cast_only_condition(c);
                format!("cast ~ only {c}")
            }
            StaticEffect::OptionalAttackCost { cost, then } => {
                let c = self.cost_as_payment(cost);
                let mut s = format!("you may {c} as ~ attacks");
                if let Some(b) = then {
                    let b = self.body(b);
                    s.push_str(&format!(". When you do, {}", lower_first(&b)));
                }
                s
            }
            StaticEffect::Custom(name) => self.custom_static(name),
            StaticEffect::CastGrant { zone, what, mods } => {
                let w = self.noun(what, Num::One);
                let vp = self.mods_vp(mods, true);
                format!(
                    "if you cast {} from your {} this way, it {vp}",
                    with_article(&w),
                    zone_word(*zone)
                )
            }
            StaticEffect::LegendRuleExempt(f) => {
                let n = self.noun(f, Num::Many);
                format!("the \"legend rule\" doesn't apply to {n}")
            }
            StaticEffect::DamageNotRemoved(f) => {
                let n = self.affected_subject(f);
                format!("damage isn't removed from {n} during cleanup steps")
            }
            StaticEffect::CountersRemain => {
                let me = self.me();
                format!(
                    "counters remain on {me} as it moves to any zone other than a player's hand or library"
                )
            }
        }
    }

    fn cast_only_condition(&mut self, c: &Condition) -> String {
        match c {
            Condition::CombatTiming(ct) => self.combat_timing(ct),
            Condition::YourTurn => "during your turn".into(),
            Condition::NotYourTurn => "during an opponent's turn".into(),
            Condition::Phase(PhaseCond::Combat) => "during combat".into(),
            Condition::Phase(PhaseCond::Upkeep) => "during any upkeep step".into(),
            Condition::And(v)
                if matches!(
                    v.as_slice(),
                    [Condition::NotYourTurn, Condition::Phase(PhaseCond::Upkeep)]
                ) =>
            {
                "during an opponent's upkeep".into()
            }
            Condition::And(v)
                if matches!(
                    v.as_slice(),
                    [Condition::YourTurn, Condition::Phase(PhaseCond::Upkeep)]
                ) =>
            {
                "during your upkeep".into()
            }
            Condition::Phase(PhaseCond::DeclareAttackers) => {
                "during the declare attackers step".into()
            }
            // "Cast this spell only during your declare attackers step." (Camouflage).
            Condition::And(v)
                if matches!(
                    v.as_slice(),
                    [
                        Condition::YourTurn,
                        Condition::Phase(PhaseCond::DeclareAttackers)
                    ]
                ) =>
            {
                "during your declare attackers step".into()
            }
            Condition::Phase(PhaseCond::EndStep) => "during the end step".into(),
            Condition::Phase(PhaseCond::DrawStep) => "during the draw step".into(),
            Condition::Custom(n) if n == "restrictions:declare_blockers_step" => {
                "during the declare blockers step".into()
            }
            // CR 503.2: after the first upkeep step of the turn, on an opponent's turn or
            // on yours.
            Condition::And(v)
                if matches!(v.as_slice(), [Condition::NotYourTurn | Condition::YourTurn, Condition::Custom(n)]
                    if n == crate::turn_structure::AFTER_UPKEEP) =>
            {
                if matches!(v[0], Condition::YourTurn) {
                    "during your turn after your upkeep step".into()
                } else {
                    "during an opponent's turn after their upkeep step".into()
                }
            }
            // "Cast ~ only during combat on your turn [before blockers are declared]": the
            // combat of that turn.
            Condition::And(v)
                if matches!(
                    v.as_slice(),
                    [
                        Condition::YourTurn | Condition::NotYourTurn,
                        Condition::Phase(PhaseCond::Combat) | Condition::CombatTiming(_)
                    ]
                ) =>
            {
                let whose = if matches!(v[0], Condition::YourTurn) {
                    "your turn"
                } else {
                    "an opponent's turn"
                };
                let b = self.cast_only_condition(&v[1]);
                match b.strip_prefix("during combat") {
                    Some(rest) => format!("during combat on {whose}{rest}"),
                    None => {
                        let a = self.cast_only_condition(&v[0]);
                        format!("{a} and only {b}")
                    }
                }
            }
            // "Cast ~ only during the declare attackers step and only if you've been
            // attacked this step."
            Condition::And(v) if v.len() == 2 => {
                let a = self.cast_only_condition(&v[0]);
                let b = self.cast_only_condition(&v[1]);
                format!("{a} and only {b}")
            }
            other => {
                let c = self.condition(other);
                format!("if {c}")
            }
        }
    }

    fn cda_pt(&mut self, affected: &Filter, p: &Option<Value>, t: &Option<Value>) -> String {
        let subj = self.affected_subject(affected);
        let subj = nouns::possessive(&subj);
        match (p, t) {
            // One ability with a value for each of two opposite conditions (Angry Mob, Gaea's
            // Liege).
            (Some(Value::If(c, a, b)), Some(u))
                if format!("{:?}", p.as_ref()) == format!("{:?}", Some(u)) =>
            {
                self.cda_pt_either(&subj, c, a, b)
            }
            (Some(a), Some(b)) if format!("{a:?}") == format!("{b:?}") => {
                let v = self.value(a);
                format!("{subj} power and toughness are each equal to {v}")
            }
            // "its toughness is equal to that number plus 1".
            (Some(a), Some(Value::Sum(v)))
                if v.len() == 2 && format!("{:?}", v[0]) == format!("{a:?}") =>
            {
                let a = self.value(a);
                let k = self.value(&v[1]);
                format!("{subj} power is equal to {a} and its toughness is equal to that number plus {k}")
            }
            (Some(a), Some(b)) => {
                let a = self.value(a);
                let b = self.value(b);
                format!("{subj} power is equal to {a} and its toughness is equal to {b}")
            }
            (Some(a), None) => {
                let a = self.value(a);
                format!("{subj} power is equal to {a}")
            }
            (None, Some(b)) => {
                let b = self.value(b);
                format!("{subj} toughness is equal to {b}")
            }
            (None, None) => self.gap("CdaPT without values"),
        }
    }

    /// "During your turn, ~'s power and toughness are each equal to A. During turns other than
    /// yours, ~'s power and toughness are each 2." or "As long as [c], ~'s power and toughness
    /// are each equal to A. As long as [not c], ...".
    fn cda_pt_either(&mut self, subj: &str, c: &Condition, a: &Value, b: &Value) -> String {
        let (when, otherwise) = if matches!(c, Condition::YourTurn) {
            (
                "during your turn".to_string(),
                "During turns other than yours".to_string(),
            )
        } else {
            let not = match c {
                Condition::Not(x) => (**x).clone(),
                c => Condition::Not(Box::new(c.clone())),
            };
            (
                format!("as long as {}", self.condition(c)),
                format!("As long as {}", self.condition(&not)),
            )
        };
        // "As long as ~ isn't attacking, its power and toughness ..."
        let subj = if matches!(c, Condition::YourTurn) {
            subj
        } else {
            "~it's"
        };
        let mut each = |v: &Value| match v {
            Value::Const(n) => format!("{subj} power and toughness are each {n}"),
            v => format!(
                "{subj} power and toughness are each equal to {}",
                self.value(v)
            ),
        };
        let (a, b) = (each(a), each(b));
        format!("{when}, {a}. {otherwise}, {b}")
    }

    fn player_filter_as_ref(&mut self, pf: &PlayerFilter) -> PlayerRef {
        match pf {
            PlayerFilter::You | PlayerFilter::Controller => PlayerRef::You,
            PlayerFilter::Opponent => PlayerRef::Each(PlayerFilter::Opponent),
            PlayerFilter::Any => PlayerRef::EachPlayer,
            PlayerFilter::Ref(r) => (**r).clone(),
            other => PlayerRef::Each(other.clone()),
        }
    }

    /// Effects on players: "you have hexproof", "your maximum hand size is reduced by
    /// two".
    pub(crate) fn player_modification(
        &mut self,
        who: &PlayerRef,
        m: &PlayerModification,
    ) -> String {
        let subj = match who {
            PlayerRef::Each(PlayerFilter::Opponent) | PlayerRef::EachOpponent => {
                "{alt:your opponents|each opponent}".to_string()
            }
            PlayerRef::EachPlayer => "each player".into(),
            other => self.player(other, Case::Subj),
        };
        let poss = match subj.as_str() {
            "you" => "your".to_string(),
            "your opponents" => "your opponents'".into(),
            "{alt:your opponents|each opponent}" => "{alt:your opponents'|each opponent's}".into(),
            "each player" => "each player's".into(),
            s => nouns::possessive(s),
        };
        match m {
            PlayerModification::Hexproof => format!("{subj} have hexproof"),
            PlayerModification::ActivationPermission(ap) => {
                let who = subj.clone();
                self.activation_permission(&who, ap)
            }
            PlayerModification::AdditionalTriggers(f) => {
                let s = self.noun_det(f, Det::A);
                format!(
                    "if a triggered ability of {s} triggers, that ability triggers an additional time"
                )
            }
            PlayerModification::Shroud => format!("{subj} have shroud"),
            PlayerModification::HexproofFrom(f) => {
                let q = self.quality(f);
                format!("{subj} have hexproof from {q}")
            }
            PlayerModification::ProtectionFrom(f) => {
                let q = self.quality(f);
                format!("{subj} have protection from {q}")
            }
            PlayerModification::MaxHandSize(None) => {
                format!("{subj} have no maximum hand size")
            }
            PlayerModification::MaxHandSize(Some(v)) => {
                let v = self.value(v);
                format!("{poss} maximum hand size is {v}")
            }
            PlayerModification::HandSizeDelta(n) if *n > 0 => {
                format!(
                    "{poss} maximum hand size is increased by {}",
                    number_word(*n)
                )
            }
            PlayerModification::HandSizeDelta(n) => {
                format!(
                    "{poss} maximum hand size is reduced by {}",
                    number_word(-*n)
                )
            }
            PlayerModification::AdditionalLandPlays(n) => {
                let p = if subj == "you" { "your" } else { "their" };
                match n {
                    1 => format!("{subj} may play an additional land on each of {p} turns"),
                    n => format!(
                        "{subj} may play {} additional lands on each of {p} turns",
                        number_word(*n as i32)
                    ),
                }
            }
            PlayerModification::CantLoseGame => format!("{subj} can't lose the game"),
            PlayerModification::CostModifier(cm) => {
                let s = self.cost_modifier(cm);
                s.replacen("you cast", &format!("{subj} cast"), 1)
            }
            PlayerModification::FlashPermission(f) => {
                let s = self.spell_noun_plural(f);
                format!("{subj} may cast {s} as though they had flash")
            }
            PlayerModification::PlayPermission(pp) => {
                let s = self.play_permission(pp);
                if subj != "you" {
                    s.replacen("you may", &format!("{subj} may"), 1)
                } else {
                    s
                }
            }
            PlayerModification::PayLifeForMana { color, life } => {
                let sym = mana_symbol(crate::mana::ManaType::from_color(*color));
                format!(
                    "for each {sym} in a cost, {subj} may pay {} life rather than pay that mana",
                    number_word(*life as i32)
                )
            }
            PlayerModification::LookAtTopCardOf(who) => {
                let whose = self.player(who, Case::Poss);
                format!("{subj} may look at the top card of {whose} library any time")
            }
            PlayerModification::Custom(name) => self.custom_player_mod(name, &subj, &poss),
            PlayerModification::Rule {
                rule,
                condition,
                once,
            } => self.game_rule_effect(who, rule, condition.as_ref(), *once, &Duration::Permanent),
        }
    }

    pub(crate) fn spell_noun_plural(&mut self, f: &Filter) -> String {
        if matches!(f, Filter::Source) {
            return self.me();
        }
        // "Red spells and white spells you cast cost {1} less".
        let saved = (self.alt_and, self.plural_alts, self.default_head);
        (self.alt_and, self.plural_alts) = (true, true);
        // "noncreature spells": what's cast is a spell.
        self.default_head = Some("spell");
        let n = self.noun(f, Num::Many);
        (self.alt_and, self.plural_alts, self.default_head) = saved;
        // "Dragon spells and artifact spells": each kind of spell said in full, where the
        // kinds said together don't all say "spells" ("Dragon spells and artifacts").
        if let Filter::Or(v) = f {
            if v.len() > 1 && v.iter().all(Self::is_type_like) && n.contains("spell") {
                let parts: Vec<String> = v.iter().map(|x| self.spell_noun_plural(x)).collect();
                let each = join_list(&parts, "and");
                if each != n {
                    return format!("{{alt:{n}|{each}}}");
                }
            }
        }
        if n.contains("spell") {
            n
        } else if n == "permanents" || n == "cards" {
            "spells".into()
        } else if let Some(r) = n
            .strip_prefix("permanents ")
            .filter(|_| !format!("{f:?}").contains("Permanent"))
        {
            // "spells from anywhere other than your hand" (no type named).
            format!("spells {r}")
        } else if let Some((head, rel)) = n.split_once(" with ") {
            // "Aura spells with enchant creature": the noun, then its qualifier.
            let one = super::singular(head);
            format!("{one} spells with {rel}")
        } else {
            // "sorcery spells" (not "sorcerie spells").
            let one = super::singular(&n);
            format!("{one} spells")
        }
    }

    pub(crate) fn play_permission(&mut self, pp: &PlayPermission) -> String {
        // Only a library and a graveyard are kept in order (CR 401.2, 404.2).
        if pp.top_only && !matches!(pp.zone, ZoneKind::Library | ZoneKind::Graveyard) {
            return self.gap("the top card of a zone without an order");
        }
        if let Some(s) = self.one_play_permission(pp) {
            return s;
        }
        // "from any graveyard", "from that player's graveyard": a permission for cards in
        // graveyards other than its player's (`PlayTerms::any_owner`).
        // "You may play lands and cast spells from that player's hand" (Sen Triplets).
        let owned_by = |f: &Filter| match f {
            Filter::OwnedByPlayer(p) => Some((**p).clone()),
            Filter::And(v) => v.iter().find_map(|x| match x {
                Filter::OwnedByPlayer(p) => Some((**p).clone()),
                _ => None,
            }),
            _ => None,
        };
        if pp.terms.any_owner && pp.zone == ZoneKind::Hand {
            if let Some(p) = owned_by(&pp.what) {
                let mut q = pp.clone();
                q.terms.any_owner = false;
                q.what = match &pp.what {
                    Filter::And(v) => Filter::and(
                        v.iter()
                            .filter(|x| !matches!(x, Filter::OwnedByPlayer(_)))
                            .cloned()
                            .collect(),
                    ),
                    _ => Filter::Any,
                };
                let p = self.player(&p, Case::Poss);
                return self.play_permission_from(&q, Some(format!("from {p} hand")));
            }
        }
        // "you may play the top card of their library" (Xanathar, Guild Kingpin): the top
        // card of another player's library.
        if pp.terms.any_owner && pp.zone == ZoneKind::Library && pp.top_only {
            let parts: Vec<Filter> = match &pp.what {
                Filter::And(v) => v.clone(),
                other => vec![other.clone()],
            };
            let whose = parts.iter().find_map(|x| match x {
                Filter::OwnedByPlayer(p) => Some(self.player(p, Case::Poss)),
                Filter::OwnedBy(PlayerRel::Opponent) => Some("each opponent's".to_string()),
                _ => None,
            });
            let rest_any = parts.iter().all(|x| {
                matches!(
                    x,
                    Filter::Card | Filter::OwnedByPlayer(_) | Filter::OwnedBy(_)
                )
            });
            if let (Some(whose), true) = (whose, rest_any) {
                let mut s = match (pp.lands, pp.spells) {
                    (true, true) => format!("you may play the top card of {whose} library"),
                    (false, true) => format!("you may cast spells from the top of {whose} library"),
                    _ => return self.gap("a land permission over another player's library"),
                };
                if pp.terms.spend_as_any_color {
                    s.push_str(
                        ", and you may spend mana as though it were mana of any color to cast spells this way",
                    );
                }
                return s;
            }
        }
        if pp.terms.any_owner && pp.zone == ZoneKind::Graveyard {
            let mut q = pp.clone();
            q.terms.any_owner = false;
            let parts: Vec<Filter> = match &pp.what {
                Filter::And(v) => v.clone(),
                other => vec![other.clone()],
            };
            let owner = parts.iter().find_map(|x| match x {
                Filter::OwnedByPlayer(p) => Some((**p).clone()),
                _ => None,
            });
            let from = match owner {
                Some(p) => {
                    q.what = Filter::and(
                        parts
                            .into_iter()
                            .filter(|x| !matches!(x, Filter::OwnedByPlayer(_)))
                            .collect(),
                    );
                    let p = self.player(&p, Case::Poss);
                    format!("from {p} graveyard")
                }
                None => "from any graveyard".into(),
            };
            return self.play_permission_from(&q, Some(from));
        }
        self.play_permission_from(pp, None)
    }

    /// [`Self::play_permission`], saying where the cards are with `from` if given.
    fn play_permission_from(&mut self, pp: &PlayPermission, from: Option<String>) -> String {
        let who = self.rel_subject(pp.who);
        // A permission for any player is for each player.
        let who = if matches!(pp.who, PlayerRel::Any) && who == "a player" {
            "{alt:a player|each player}".to_string()
        } else {
            who
        };
        let p = if who == "you" { "your" } else { "their" };
        // A spell isn't a land, and it's the card that's cast (CR 305.9): "nonland" and
        // "card" in what may be cast say nothing more.
        let spell_what = |f: &Filter| {
            match f {
            Filter::And(v) => Filter::and(
                v.iter()
                    .filter(|x| {
                        !matches!(x, Filter::Not(l) if matches!(l.as_ref(), Filter::Type(CardType::Land)))
                    })
                    .map(|x| match x {
                        Filter::Card => Filter::Spell,
                        x => x.clone(),
                    })
                    .collect(),
            ),
            Filter::Not(l) if matches!(l.as_ref(), Filter::Type(CardType::Land)) => Filter::Any,
            other => other.clone(),
        }
        };
        let verb = match (pp.lands, pp.spells) {
            (true, true) => {
                if matches!(pp.what, Filter::Any) {
                    "play lands and cast spells".to_string()
                } else if let Some(common) = lands_or_spells(&pp.what) {
                    // "play lands and cast spells from among cards you own with croak
                    // counters on them": cards of the group, as lands or as spells.
                    let n = self.noun(&Filter::and(vec![Filter::Card, common]), Num::Many);
                    format!("play lands and cast spells from among {n}")
                } else if let Some(k) = lands_or_kind(&pp.what) {
                    // "You may play lands and cast creature spells from the top of your
                    // library."
                    let k = self.spell_noun_plural(&k);
                    format!("play lands and cast {k}")
                } else {
                    let n = self.noun(&pp.what, Num::Many);
                    format!("play {n}")
                }
            }
            (true, false) => {
                if matches!(pp.what, Filter::Type(CardType::Land)) {
                    "play lands".to_string()
                } else {
                    let n = self.noun(&pp.what, Num::Many);
                    format!("play {n}")
                }
            }
            (false, _) => {
                let w = spell_what(&pp.what);
                let s = if matches!(w, Filter::Any | Filter::Spell) {
                    "spells".to_string()
                } else {
                    self.spell_noun_plural(&w)
                };
                // "cast spells from among cards exiled with ~", "cast creature spells
                // from among cards you own exiled with ~": cards an ability of this object
                // exiled (CR 607.2a).
                let parts: Vec<Filter> = match &pp.what {
                    Filter::And(v) => v.clone(),
                    other => vec![other.clone()],
                };
                let linked = parts
                    .iter()
                    .any(|x| matches!(x, Filter::In(l) if matches!(l.as_ref(), Sel::Linked)));
                let owned = parts
                    .iter()
                    .any(|x| matches!(x, Filter::OwnedBy(PlayerRel::You)));
                if linked && owned {
                    let kind = spell_what(&Filter::and(
                        parts
                            .iter()
                            .filter(|x| {
                                !matches!(
                                    x,
                                    Filter::In(_)
                                        | Filter::InZone(_)
                                        | Filter::OwnedBy(PlayerRel::You)
                                )
                            })
                            .cloned()
                            .collect(),
                    ));
                    let k = if matches!(kind, Filter::Any | Filter::Spell) {
                        "spells".to_string()
                    } else {
                        self.spell_noun_plural(&kind)
                    };
                    format!("cast {{alt:{s}|{k} from among cards you own exiled with ~}}")
                } else {
                    match s.strip_prefix("spells exiled with ") {
                        Some(r) => {
                            format!("cast {{alt:{s}|spells from among cards exiled with {r}}}")
                        }
                        None => format!("cast {s}"),
                    }
                }
            }
        };
        // Cards "exiled with ~" are in exile (CR 607.2a): the quality says where they are.
        let linked = format!("{:?}", pp.what).contains("In(Linked)");
        let zone = match (pp.zone, from) {
            (_, Some(f)) => f,
            (ZoneKind::Library, None) if pp.top_only => format!("from the top of {p} library"),
            (ZoneKind::Exile, None) if linked => String::new(),
            (ZoneKind::Exile, None) => "from exile".into(),
            (z, None) if pp.top_only => format!("from the top of {p} {}", zone_word(z)),
            (z, None) => format!("from {p} {}", zone_word(z)),
        };
        let mut s = format!("{who} may {verb} {zone}").trim_end().to_string();
        // "You may play the top card of your library": any card, while it's on top.
        if pp.top_only
            && pp.zone == ZoneKind::Library
            && pp.lands
            && pp.spells
            && matches!(pp.what, Filter::Any | Filter::Card)
        {
            s = format!("{{alt:{s}|{who} may play the top card of {p} library}}");
        }
        if let Some(c) = &pp.cost {
            if c.is_free() {
                s.push_str(" without paying their mana costs");
            } else {
                let c = self.cost_as_payment(c);
                s.push_str(&format!(" by {}", c.replacen("pay", "paying", 1)));
            }
        }
        let tail = self.static_permission_terms(pp);
        s.push_str(&tail);
        s
    }

    /// The terms a static ability's permission to play cards comes with: "If you cast a
    /// spell this way, you may cast it as though it had flash", "by removing a counter
    /// from a creature you control in addition to paying their other costs", "If a spell
    /// cast this way would be put into your graveyard, exile it instead" (see
    /// [`PlayTerms`]).
    pub(crate) fn static_permission_terms(&mut self, pp: &PlayPermission) -> String {
        let t = &pp.terms;
        let mut s = String::new();
        if let Some(c) = &t.extra_cost {
            let pay = self.cost_as_payment(c);
            s.push_str(&format!(
                " by {} in addition to paying their other costs",
                gerund_first(&pay)
            ));
        }
        if pp.flash || t.flash {
            s.push_str(
                " {alt:. If you cast a spell this way, you may cast it as though it had flash|as though they had flash|as though it had flash}",
            );
        }
        if let Some(c) = &t.alt_cost {
            // "by paying {U} rather than paying its mana cost", "If you cast a spell this
            // way, pay life equal to its mana value rather than pay its mana cost" (an
            // alternative cost, CR 118.9).
            let pay = match c.parts.as_slice() {
                [CostPart::PayLife(Value::ManaValueOf(x))]
                    if c.mana.is_none() && matches!(x.as_ref(), Sel::This) =>
                {
                    "pay life equal to its mana value".to_string()
                }
                _ => self.cost_as_payment(c),
            };
            let by = gerund_first(&pay);
            s.push_str(&format!(
                "{{alt: by {by} rather than paying its mana cost|. If you cast a spell this way, {pay} rather than pay its mana cost}}"
            ));
        }
        // "If you do, it gains ...": the same for a land played this way and a spell
        // cast this way (CR 305.1, 601.2).
        let same_on_land = match (&t.on_cast, &t.on_land) {
            (Some(a), Some(b)) => format!("{a:?}") == format!("{b:?}"),
            _ => false,
        };
        // "If you do, it enters with two +1/+1 counters on it": what casting it this way
        // does to the spell.
        if let Some(e) = &t.on_cast {
            let w = self.effect(e);
            s.push_str(&format!(
                ". {{alt:If you do|If you cast it this way|If you cast a spell this way}}, {w}"
            ));
        }
        if t.spend_as_any_color {
            s.push_str(
                " {alt:. If you cast a spell this way, you may spend mana as though it were mana of any color to cast it|and you may spend mana as though it were mana of any color to cast those spells}",
            );
        }
        if t.spend_any_type {
            s.push_str(" {alt:and mana of any type can be spent to cast those spells|. Mana of any type can be spent to cast those spells}");
        }
        if t.cost_increase > 0 {
            s.push_str(&format!(
                ". {{alt:A|Each}} spell cast this way costs {{{}}} more to cast",
                t.cost_increase
            ));
        }
        if t.lands_enter_tapped {
            s.push_str(". Each land played this way enters tapped");
        }
        if let Some(c) = &t.condition {
            let c = self.condition(c);
            s.push_str(&format!(" {{alt:if|as long as}} {c}"));
        }
        if t.what.is_some() || t.limit.is_some() || t.until_another || t.later_turn {
            s.push_str(&self.gap("terms of a static permission to play cards"));
        }
        // "if you pay {1} more to cast it for each other creature card in your graveyard"
        // (CR 601.2f).
        if let Some(Value::Count(f)) = &t.cost_increase_each {
            let n = self.noun(f, Num::One);
            s.push_str(&format!(" if you pay {{1}} more to cast it for each {n}"));
        }
        // "and you may spend mana from snow sources as though it were mana of any color to
        // cast those spells" (CR 609.4b).
        if t.snow_as_any_color {
            s.push_str(" and you may spend mana from snow sources as though it were mana of any color to cast those spells");
        }
        let mut worded = t.clone();
        if same_on_land {
            worded.on_land = None;
        }
        if matches!(worded.cost_increase_each, Some(Value::Count(_))) {
            worded.cost_increase_each = None;
        }
        worded.snow_as_any_color = false;
        if let Some(what) = super::play_terms::unworded_static_terms(&worded) {
            s.push_str(&self.gap(format!("static permission term: {what}")));
        }
        if t.exile_instead && matches!(pp.what, Filter::Source) {
            // "If you cast ~ this way and it would be put into your graveyard, exile it
            // instead" (the card itself, cast from its owner's graveyard).
            let m = self.me();
            s.push_str(&format!(
                "{{alt:. If a spell cast this way would be put into its owner's graveyard, exile it instead|. If you cast {m} this way and it would be put into your graveyard, exile it instead}}"
            ));
        } else if t.exile_instead {
            s.push_str(
                ". If a spell cast this way would be put into its owner's graveyard, exile it instead",
            );
        }
        s
    }

    /// What a cost modifier applies to ("spells you cast", "activated abilities of
    /// creatures").
    fn cost_target(&mut self, t: &CostTarget) -> String {
        match t {
            // A card cast from a zone is judged while it's still there or by the zone it
            // was cast from (CR 601.2a): "spells you cast from your graveyard".
            CostTarget::Spells(f) => self.spell_noun_plural(f),
            CostTarget::Abilities(f) => {
                if matches!(f, Filter::Source) {
                    "activated abilities of ~".into()
                } else {
                    let n = self.noun(f, Num::Many);
                    format!("activated abilities of {n}")
                }
            }
            CostTarget::ThisSpell => self.me(),
            CostTarget::Keyword(k) => format!("{} abilities", k.name().to_lowercase()),
            CostTarget::KeywordAbilitiesOf(k, f) => {
                let n = self.noun_det(f, Det::Plural);
                format!("{} abilities of {n}", k.name().to_lowercase())
            }
            CostTarget::LoyaltyAbilities(f) => {
                let n = self.noun_det(f, Det::Plural);
                format!("{{opt:the}} loyalty abilities of {n}")
            }
            CostTarget::ActivatedAbilities(scope) => self.ability_scope(scope),
        }
    }

    /// Activated abilities by kind, source, and targets: "the first equip ability you
    /// activate each turn", "abilities of creatures you control that target a Merfolk".
    pub(crate) fn ability_scope(&mut self, scope: &AbilityScope) -> String {
        let kind = match scope.class {
            AbilityClass::Any if scope.nonmana => {
                "activated abilities that aren't mana abilities".to_string()
            }
            AbilityClass::Any => "activated abilities".to_string(),
            AbilityClass::Loyalty => "loyalty abilities".to_string(),
            AbilityClass::Mana => "mana abilities".to_string(),
            AbilityClass::Keyword(k) => format!("{} abilities", k.name().to_lowercase()),
        };
        let mut s = if scope.first_each_turn {
            format!("the first {}", kind.replacen("abilities", "ability", 1))
        } else {
            kind
        };
        if !matches!(scope.sources, Filter::Any) {
            let n = if matches!(scope.sources, Filter::Source) {
                self.me()
            } else {
                self.noun_det(&scope.sources, Det::Plural)
            };
            s = format!("{s} of {n}");
        }
        if let Some(t) = &scope.targeting {
            let n = self.noun_det(t, Det::A);
            s = format!("{s} that target {n}");
        }
        if scope.first_each_turn {
            s.push_str(" you activate each turn");
        }
        s
    }

    /// "You may activate loyalty abilities of planeswalkers you control any time you could
    /// cast an instant", "... twice each turn rather than only once", "... as though those
    /// creatures had haste" (CR 602.5d, 606.3, 302.6).
    pub(crate) fn activation_permission(&mut self, who: &str, ap: &ActivationPermission) -> String {
        let what = self.ability_scope(&ap.scope);
        // Only activated abilities are activated (CR 602.1): "activate abilities of
        // creatures you control".
        let what = match what.strip_prefix("activated abilities ") {
            Some(rest) => format!("{{opt:activated}} abilities {rest}"),
            None => what,
        };
        let mut parts = Vec::new();
        if ap.instant_timing {
            // Loyalty abilities are otherwise activated only on your turn (CR 606.3); an
            // instant can be cast on any player's turn (CR 117.1a).
            if matches!(ap.scope.class, AbilityClass::Loyalty) {
                parts.push(
                    "{opt:on any player's turn} any time you could cast an instant".to_string(),
                );
            } else {
                parts.push("any time you could cast an instant".to_string());
            }
        }
        if let Some(n) = ap.loyalty_per_turn {
            let t = match n {
                1 => "once".to_string(),
                2 => "twice".to_string(),
                n => format!("{} times", number_word(n as i32)),
            };
            parts.push(format!("{t} each turn rather than only once"));
        }
        // "You may activate the loyalty abilities of planeswalkers you control twice each
        // turn": those of each of them.
        let what = match what.strip_prefix("loyalty abilities ") {
            Some(rest) if ap.loyalty_per_turn.is_some() => {
                format!("{{opt:the}} loyalty abilities {rest}")
            }
            _ => what,
        };
        if ap.as_though_haste {
            parts.push("as though those creatures had haste".to_string());
        }
        let tail = if parts.is_empty() {
            String::new()
        } else {
            format!(" {}", join_list(&parts, "and"))
        };
        format!("{who} may activate {what}{tail}")
    }

    pub(crate) fn cost_modifier(&mut self, cm: &CostModifier) -> String {
        if let Some(s) = self.qualified_cost_modifier(cm) {
            return s;
        }
        if let (CostTarget::Abilities(Filter::Source), CostChange::SpendAnyType) =
            (&cm.applies_to, &cm.change)
        {
            return "mana of any type can be spent to activate ~'s abilities".into();
        }
        if let Some(s) = self
            .first_spell_each_player_free(cm)
            .or_else(|| self.additional_cost_per_symbol(cm))
        {
            return s;
        }
        // "The first creature spell you cast each turn costs {2} less to cast."
        let first = match &cm.applies_to {
            CostTarget::Spells(f) => Self::first_each_turn(f),
            _ => None,
        };
        if let Some(base) = first {
            let n = self.spell_noun_one(&base);
            let mut cm2 = cm.clone();
            cm2.applies_to = CostTarget::Spells(base);
            let s = self.cost_modifier(&cm2);
            let who = if cm.who == PlayerRel::You {
                "you".to_string()
            } else {
                self.rel_subject(cm.who)
            };
            if let Some(i) = s.find(&format!(" {who} cast cost")) {
                let rest = &s[i + format!(" {who} cast").len()..];
                return format!("the first {n} {who} cast each turn{rest}");
            }
            return s;
        }
        // A card cast from a zone is judged while it's still there or by the zone it was
        // cast from (CR 601.2a): "spells you cast from your graveyard".
        let target = match &cm.applies_to {
            CostTarget::Spells(f) => self.cost_target(&CostTarget::Spells(cast_from_zone_only(f))),
            other => self.cost_target(other),
        };
        let is_spell = matches!(cm.applies_to, CostTarget::Spells(_) | CostTarget::ThisSpell);
        let who = match (&cm.applies_to, cm.who) {
            (CostTarget::ThisSpell, _) => String::new(),
            (_, PlayerRel::Any) => String::new(),
            (CostTarget::Spells(_), r) => {
                let w = self.rel_subject(r);
                let w = if w == "an opponent" {
                    "your opponents".to_string()
                } else {
                    w
                };
                format!(" {w} cast")
            }
            (_, PlayerRel::You) => " you activate".into(),
            (_, r) => {
                let w = self.rel_subject(r);
                let w = if w == "an opponent" {
                    "your opponents".to_string()
                } else {
                    w
                };
                format!(" {w} activate")
            }
        };
        // "Spells your opponents cast that target ~": the caster before a relative
        // clause.
        // "Spells you cast from your graveyard": the caster before where they're cast
        // from.
        let from = [
            " from your ",
            " from anywhere ",
            " cast from ",
            " {opt:cast} from ",
        ]
        .iter()
        .find_map(|p| target.find(p))
        .filter(|_| {
            matches!(
                cm.change,
                CostChange::ReduceGeneric(_) | CostChange::IncreaseGeneric(_)
            )
        });
        // "Spells you cast of the chosen type": the caster before or after the type.
        let chosen_type = match &cm.applies_to {
            CostTarget::Spells(Filter::And(v))
                if !who.is_empty() && v.iter().any(|x| matches!(x, Filter::ChosenType)) =>
            {
                let rest: Vec<Filter> = v
                    .iter()
                    .filter(|x| !matches!(x, Filter::ChosenType))
                    .cloned()
                    .collect();
                let base =
                    self.cost_target(&CostTarget::Spells(cast_from_zone_only(&Filter::and(rest))));
                (!base.contains('{')).then(|| {
                    let of = "of {alt:the chosen type|that type}";
                    format!("{{alt:{base}{who} {of}|{base} {of}{who}}}")
                })
            }
            _ => None,
        };
        let (target, who) = match target.find(" that ").or(from) {
            _ if chosen_type.is_some() => (chosen_type.unwrap_or_default(), String::new()),
            Some(i) if !who.is_empty() && !target[..i].contains('{') => (
                format!("{}{who}{}", &target[..i], &target[i..]),
                String::new(),
            ),
            // "Noncreature spells your opponents cast with mana value 4 or greater": the
            // caster before or after a quality.
            _ if who.split_whitespace().count() >= 2
                && matches!(
                    cm.change,
                    CostChange::ReduceGeneric(_) | CostChange::IncreaseGeneric(_)
                )
                && !target.contains('{')
                && target.contains(" with ") =>
            {
                let i = target.find(" with ").unwrap_or(0);
                (
                    format!(
                        "{{alt:{target}{who}|{}{who}{}}}",
                        &target[..i],
                        &target[i..]
                    ),
                    String::new(),
                )
            }
            _ => (target, who),
        };
        // "Abilities you activate that aren't mana abilities": abilities a player
        // activates are activated abilities (CR 602.1).
        let target = match target.strip_prefix("activated abilities ") {
            Some(r) if r.contains(" activate ") => format!("{{opt:activated}} abilities {r}"),
            _ => target,
        };
        let act = if is_spell { "to cast" } else { "to activate" };
        // "Dash costs you pay cost {2} less", "Flashback costs your opponents pay cost {2}
        // more": the costs of a keyword ability (to cast or activate with it) a player
        // pays.
        let keyword_costs = match (&cm.applies_to, cm.who) {
            (CostTarget::Keyword(k), PlayerRel::You) => {
                Some(format!("{} costs you pay cost", k.name()))
            }
            (CostTarget::Keyword(k), PlayerRel::Opponent) => {
                Some(format!("{} costs your opponents pay cost", k.name()))
            }
            _ => None,
        };
        if let (Some(kc), CostChange::IncreaseGeneric(v) | CostChange::ReduceGeneric(v)) =
            (&keyword_costs, &cm.change)
        {
            if !matches!(v, Value::Min(..)) {
                let (amt, tail) = self.cost_amount(v);
                let dir = if matches!(cm.change, CostChange::IncreaseGeneric(_)) {
                    "more"
                } else {
                    "less"
                };
                let one = format!("{target}{who} cost {amt} {dir} {act}{tail}");
                return format!("{{alt:{one}|{kc} {amt} {dir}{tail}}}");
            }
        }
        let costs = if matches!(cm.applies_to, CostTarget::ThisSpell) {
            "costs"
        } else {
            "cost"
        };
        match &cm.change {
            CostChange::IncreaseGeneric(v) => {
                let (amt, tail) = self.cost_amount(v);
                format!("{target}{who} {costs} {amt} more {act}{tail}")
            }
            // "This effect can't reduce the amount of mana ~ costs by more than {5}": the
            // reduction is at most 5.
            CostChange::ReduceGeneric(Value::Min(v, cap))
                if matches!(cm.applies_to, CostTarget::ThisSpell)
                    && matches!(cap.as_ref(), Value::Const(_)) =>
            {
                let (amt, tail) = self.cost_amount(v);
                let cap = self.value(cap);
                format!("{target}{who} {costs} {amt} less {act}{tail}. This effect can't reduce the amount of mana ~ costs by more than {{{cap}}}")
            }
            CostChange::ReduceGeneric(v) => {
                let (amt, tail) = self.cost_amount(v);
                let one = format!("{target}{who} {costs} {amt} less {act}{tail}");
                // "{1} less to cast for each 1 life you gained this turn": the same amount
                // counted one by one.
                let each = tail
                    .strip_prefix(", where X is ")
                    .filter(|_| amt == "{X}")
                    .and_then(|s| self.per_life(s));
                match each {
                    Some(r) => {
                        format!("{{alt:{one}|{target}{who} {costs} {{1}} less {act} for each {r}}}")
                    }
                    None => one,
                }
            }
            CostChange::ReduceGenericMinOne(v) => {
                let (amt, tail) = self.cost_amount(v);
                format!(
                    "{target}{who} {costs} {amt} less {act}{tail}. This effect can't reduce the mana in that cost to less than one mana"
                )
            }
            CostChange::SpendAnyType => {
                let t = target.clone();
                format!("you can spend mana of any type to cast {t}")
            }
            // "Spend only mana produced by basic lands to cast ~" (the permanents on the
            // battlefield that produced it).
            CostChange::Rule(CostRule::OnlyManaFrom(f)) => {
                let f = match &*f.0 {
                    Filter::And(v) => Filter::and(
                        v.iter()
                            .filter(|x| !matches!(x, Filter::InZone(ZoneKind::Battlefield)))
                            .cloned()
                            .collect(),
                    ),
                    other => other.clone(),
                };
                let n = self.noun(&f, Num::Many);
                format!("spend only mana produced by {n} to cast ~")
            }
            // "Spend only mana produced by Treasures to cast it this way."
            CostChange::Rule(CostRule::CastThisWay { rule, .. })
                if matches!(&**rule, CostRule::OnlyManaFrom(_)) =>
            {
                let f = match &**rule {
                    CostRule::OnlyManaFrom(f) => &*f.0,
                    _ => &Filter::Any,
                };
                let f = match f {
                    Filter::And(v) => Filter::and(
                        v.iter()
                            .filter(|x| !matches!(x, Filter::InZone(ZoneKind::Battlefield)))
                            .cloned()
                            .collect(),
                    ),
                    other => other.clone(),
                };
                let n = self.noun(&f, Num::Many);
                format!("spend only mana produced by {n} to cast it this way")
            }
            CostChange::Rule(CostRule::XAtMost(v)) => {
                let v = self.value(v);
                format!("X can't be greater than {v}")
            }
            // "X is the number of artifact and/or creature cards in an opponent's graveyard
            // as you cast ~."
            CostChange::Rule(CostRule::XOneOf(PlayerFilter::Opponent, v)) => {
                let v = self.value(v);
                let v = v
                    .replace(
                        "{alt:that player's|their} graveyard",
                        "an opponent's graveyard",
                    )
                    .replace("their graveyard", "an opponent's graveyard");
                format!("X is {v} as you cast ~")
            }
            CostChange::Rule(r) => cost_rule_text(r),
            CostChange::IncreaseMana(m) => format!("{target}{who} {costs} {m} more {act}"),
            CostChange::ReduceColored(c, v) => {
                let sym = mana_symbol(crate::mana::ManaType::from_color(*c));
                let (s, tail) = match v {
                    Value::Const(n) if *n > 0 => (sym.repeat(*n as usize), String::new()),
                    // "~ costs {G} less to cast for each green creature you control".
                    other => match self.per_each(other) {
                        Some((k, each)) if k > 0 => {
                            (sym.repeat(k as usize), format!(" for each {each}"))
                        }
                        _ => {
                            let v = self.value(other);
                            (sym.to_string(), format!(" for each {v}"))
                        }
                    },
                };
                format!("{target}{who} {costs} {s} less {act}{tail}")
            }
            CostChange::ReduceMana { mana, colored_only } => {
                // "As an additional cost to cast green permanent spells, you may pay 2 life.
                // Those spells cost {G} less to cast if you paid life this way." (see
                // `kw/offered_costs.rs`).
                let paid_life = match &cm.applies_to {
                    CostTarget::Spells(Filter::And(v)) => v.iter().any(|f| {
                        matches!(f, Filter::Custom(n)
                            if n.strip_prefix(crate::kw::offered_costs::PAID_OFFERED_COST)
                                .is_some_and(|c| c.starts_with("pay ") && c.ends_with(" life")))
                    }),
                    _ => false,
                };
                let mut s = if paid_life && cm.who == PlayerRel::You {
                    format!("those spells cost {mana} less {act} if you paid life this way")
                } else {
                    format!("{target}{who} {costs} {mana} less {act}")
                };
                if *colored_only {
                    // A reduction of mana of one color reduces only that color's mana.
                    let syms = mana.to_string();
                    let colors: Vec<&str> = syms
                        .split('}')
                        .filter_map(|x| x.strip_prefix('{'))
                        .collect();
                    let one = match colors.first() {
                        Some(c) if colors.iter().all(|x| x == c) => match *c {
                            "W" => Some("white"),
                            "U" => Some("blue"),
                            "B" => Some("black"),
                            "R" => Some("red"),
                            "G" => Some("green"),
                            _ => None,
                        },
                        _ => None,
                    };
                    let which = match one {
                        Some(c) => format!("{{alt:colored|{c}}}"),
                        None => "colored".into(),
                    };
                    s.push_str(&format!(
                        ". This effect reduces only the amount of {which} mana you pay"
                    ));
                }
                s
            }
            // "This spell costs {R} more to cast for each target beyond the first": paid
            // with the spell's total cost like an additional cost (CR 601.2f).
            CostChange::AdditionalCost(Cost { mana: None, parts })
                if matches!(cm.applies_to, CostTarget::ThisSpell)
                    && matches!(parts.as_slice(), [CostPart::Repeated { cost, times: Value::Custom(t) }]
                        if t == "spell_targets_beyond_first" && cost.parts.is_empty() && cost.mana.is_some()) =>
            {
                let [CostPart::Repeated { cost, .. }] = parts.as_slice() else {
                    return self.gap("cost per target");
                };
                let mana = cost
                    .mana
                    .as_ref()
                    .map(|m| m.to_string())
                    .unwrap_or_default();
                format!("~ costs {mana} more to cast for each target beyond the first")
            }
            // "Planeswalkers' loyalty abilities you activate cost an additional +1 to
            // activate" (CR 606.4: the loyalty cost changes).
            CostChange::AdditionalCost(Cost { mana: None, parts })
                if matches!(cm.applies_to, CostTarget::LoyaltyAbilities(_))
                    && matches!(parts.as_slice(), [CostPart::Loyalty(_)]) =>
            {
                let [CostPart::Loyalty(n)] = parts.as_slice() else {
                    return self.gap("loyalty cost");
                };
                let n = if *n > 0 {
                    format!("+{n}")
                } else {
                    n.to_string()
                };
                let CostTarget::LoyaltyAbilities(f) = &cm.applies_to else {
                    return self.gap("loyalty cost");
                };
                let o = self.noun(f, Num::Many);
                let who = if cm.who == PlayerRel::You {
                    " you activate"
                } else {
                    ""
                };
                format!(
                    "{} loyalty abilities{who} cost an additional {n} to activate",
                    super::nouns::possessive(&o)
                )
            }
            CostChange::AdditionalCost(c) => {
                if matches!(cm.applies_to, CostTarget::ThisSpell) {
                    if let Some(s) = self.additional_cost_extra(c) {
                        return s;
                    }
                }
                let c = self.cost_as_payment(c);
                if matches!(cm.applies_to, CostTarget::ThisSpell) {
                    format!("as an additional cost to cast ~, {c}")
                } else {
                    format!("as an additional cost to cast {target}, {c}")
                }
            }
            // An alternative cost offered for the spells a player casts (CR 118.9; see
            // `kw/offered_costs.rs`).
            CostChange::AlternativeCost(c) if matches!(cm.applies_to, CostTarget::Spells(_)) => {
                self.offered_alternative_cost(&cm.applies_to, c, &target, &who)
            }
            // "You may cast creature spells with mana value 3 or less by paying {E} rather
            // than paying their mana costs. If you cast a spell this way, you may cast it as
            // though it had flash."
            // "Any player may cast creature spells with mana value 3 or less without paying
            // their mana costs and as though they had flash." (Aluren)
            CostChange::AlternativeCostWithFlash(c)
                if c.is_free() && matches!(cm.applies_to, CostTarget::Spells(_)) =>
            {
                let subject = if cm.who == PlayerRel::Any {
                    "any player"
                } else {
                    "you"
                };
                format!(
                    "{subject} may cast {target} without paying their mana costs and as though they had flash"
                )
            }
            CostChange::AlternativeCostWithFlash(c) => {
                let c = self.cost_as_payment(c);
                let c = c.strip_prefix("pay ").unwrap_or(&c);
                let flash = "If you cast a spell this way, you may cast it as though it had flash";
                if matches!(cm.applies_to, CostTarget::Spells(_)) {
                    format!(
                        "you may cast {target} by paying {c} rather than paying their mana costs. {flash}"
                    )
                } else {
                    format!(
                        "you may cast ~ by paying {c} rather than paying its mana cost. {flash}"
                    )
                }
            }
            CostChange::AlternativeCost(_)
                if super::tail_parts::first_ability_alt_cost(self, cm, false).is_some() =>
            {
                super::tail_parts::first_ability_alt_cost(self, cm, false).unwrap_or_default()
            }
            // "You may pay {0} rather than pay cycling costs": an alternative cost for a
            // keyword's activated abilities (CR 118.9).
            CostChange::AlternativeCost(c)
                if matches!(&cm.applies_to, CostTarget::ActivatedAbilities(sc)
                    if matches!(sc.class, AbilityClass::Keyword(_)) && matches!(sc.sources, Filter::Any)) =>
            {
                let CostTarget::ActivatedAbilities(sc) = &cm.applies_to else {
                    return self.gap("an alternative activation cost");
                };
                let AbilityClass::Keyword(k) = sc.class else {
                    return self.gap("an alternative activation cost");
                };
                let pay = match &c.mana {
                    Some(m) if c.parts.is_empty() => format!("pay {m}"),
                    _ => self.cost_as_payment(c),
                };
                format!(
                    "you may {pay} rather than pay {} costs",
                    k.name().to_lowercase()
                )
            }
            // "You may pay {0} rather than pay ~'s mana cost": an alternative cost of
            // nothing, as casting it without paying its mana cost is (CR 118.5, 118.9).
            CostChange::AlternativeCost(c) if c.is_free() && c.mana.is_some() => {
                "you may pay {0} rather than pay ~'s mana cost".to_string()
            }
            CostChange::AlternativeCost(c) if c.is_free() => {
                let m = self.me();
                format!("you may cast {m} without paying its mana cost")
            }
            CostChange::AlternativeCost(c) => {
                let c = self.cost_as_payment(c);
                format!(
                    "{{alt:you may {c} rather than pay ~'s mana cost|rather than pay ~'s mana cost, you may {c}}}"
                )
            }
            CostChange::FlashForAdditionalCost(c) if c.is_free() => {
                format!("you may cast {} as though it had flash", self.me())
            }
            CostChange::FlashForAdditionalCost(c) => {
                let c = self.cost(c);
                format!("you may cast ~ as though it had flash if you pay {c} more to cast it")
            }
            CostChange::OptionalAdditionalCost { cost, .. } => {
                let c = self.cost_as_payment(cost);
                if matches!(cm.applies_to, CostTarget::ThisSpell) {
                    format!("as an additional cost to cast ~, you may {c}")
                } else {
                    format!("as an additional cost to cast {target}, you may {c}")
                }
            }
            CostChange::AdditionalCostChoice(v) => {
                let parts: Vec<String> = v.iter().map(|(_, c)| self.cost_as_payment(c)).collect();
                format!(
                    "as an additional cost to cast ~, {}",
                    join_list(&parts, "or")
                )
            }
        }
    }

    /// "This ability costs {1} less to activate for each legendary creature you control",
    /// "... during your turn", "... if you control an artifact" (an activated ability's own
    /// cost change, CR 601.2f).
    pub(crate) fn own_cost_change(&mut self, oc: &OwnCostChange) -> String {
        let (dir, amt, tail) = match &oc.change {
            CostChange::IncreaseGeneric(v) => {
                let (a, t) = self.cost_amount(v);
                ("more", a, t)
            }
            CostChange::ReduceGeneric(v) => {
                let (a, t) = self.cost_amount(v);
                ("less", a, t)
            }
            CostChange::IncreaseMana(m) => ("more", m.to_string(), String::new()),
            CostChange::ReduceMana { mana, .. } => ("less", mana.to_string(), String::new()),
            CostChange::ReduceColored(c, v) => {
                let sym = mana_symbol(crate::mana::ManaType::from_color(*c));
                match v {
                    Value::Const(n) if *n > 0 => ("less", sym.repeat(*n as usize), String::new()),
                    other => match self.per_each(other) {
                        Some((k, each)) if k > 0 => {
                            ("less", sym.repeat(k as usize), format!(" for each {each}"))
                        }
                        _ => {
                            let v = self.value(other);
                            ("less", sym.to_string(), format!(" for each {v}"))
                        }
                    },
                }
            }
            other => {
                return self.gap(format!("own cost change {other:?}"));
            }
        };
        let cond = match &oc.condition {
            None => String::new(),
            Some(Condition::YourTurn) => " during your turn".into(),
            Some(c) => match self.targets_condition(c) {
                Some(t) => format!(" if {t}"),
                None => format!(" if {}", self.condition(c)),
            },
        };
        format!("This ability costs {amt} {dir} to activate{tail}{cond}.")
    }

    /// An alternative cost offered for the spells `t` describes (CR 118.9): "You may cast
    /// Dragon spells without paying their mana costs", "You may pay {W}{U}{B}{R}{G} rather
    /// than pay the mana cost for spells you cast", "... for a creature spell you cast from
    /// exile", "you may cast an enchantment spell by paying life equal to its mana value
    /// rather than paying its mana cost" (see `kw/offered_costs.rs`).
    fn offered_alternative_cost(
        &mut self,
        t: &CostTarget,
        c: &Cost,
        target: &str,
        who: &str,
    ) -> String {
        let CostTarget::Spells(f) = t else {
            return String::new();
        };
        if c.mana.is_none() && c.parts.is_empty() {
            return format!("you may cast {target} without paying their mana costs");
        }
        let (kind, quals) = self.offered_spells(f);
        if let [CostPart::PayLife(Value::ManaValueOf(s))] = c.parts.as_slice() {
            if c.mana.is_none() && matches!(**s, Sel::This) {
                let a = if kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    "an"
                } else {
                    "a"
                };
                return format!(
                    "you may cast {a} {kind}{quals} by paying life equal to its mana value rather than paying its mana cost"
                );
            }
        }
        // "{X}, where X is that spell's mana value" (Kentaro).
        if let [CostPart::DefinedX(Value::ManaValueOf(s))] = c.parts.as_slice() {
            if c.mana.is_none() && matches!(**s, Sel::This) {
                return format!(
                    "you may pay {{X}} rather than pay the mana cost for {kind}s{who}{quals}, where X is that spell's mana value"
                );
            }
        }
        let c = self.cost_as_payment(c);
        format!("you may {c} rather than pay the mana cost for {kind}s{who}{quals}")
    }

    /// The spells an offered alternative cost is for, as a kind of spell ("Zombie creature
    /// spell") and the qualifiers that follow "you cast" ("from exile", "that you don't
    /// own", "with mana value 3 or less").
    fn offered_spells(&mut self, f: &Filter) -> (String, String) {
        let parts: Vec<Filter> = match f {
            Filter::And(v) => v
                .iter()
                .flat_map(|x| match x {
                    Filter::And(w) => w.clone(),
                    other => vec![other.clone()],
                })
                .collect(),
            Filter::Any => vec![],
            other => vec![other.clone()],
        };
        let mut kind = Vec::new();
        let mut quals = String::new();
        for p in parts {
            match &p {
                Filter::Or(v) if matches!(v.as_slice(), [Filter::InZone(a), Filter::CastFrom(b)] if a == b) =>
                {
                    let Filter::InZone(z) = v[0] else {
                        continue;
                    };
                    quals.push_str(match z {
                        ZoneKind::Exile => " from exile",
                        ZoneKind::Hand => " from your hand",
                        ZoneKind::Graveyard => " from your graveyard",
                        _ => " from somewhere",
                    });
                }
                Filter::Not(x) if matches!(**x, Filter::OwnedBy(PlayerRel::You)) => {
                    quals.push_str(" that you don't own")
                }
                // (Whose hand "from your hand" is.)
                Filter::OwnedBy(PlayerRel::You) if quals.ends_with(" from your hand") => {}
                Filter::ManaValue(Cmp::Le, v) => match &**v {
                    Value::Const(n) => quals.push_str(&format!(" with mana value {n} or less")),
                    other => {
                        let v = self.value(other);
                        quals.push_str(&format!(" with mana value X or less, where X is {v}"));
                    }
                },
                Filter::Spell => {}
                _ => kind.push(p),
            }
        }
        let kind = if kind.is_empty() {
            "spell".to_string()
        } else {
            kind.push(Filter::Spell);
            let n = self.spell_noun_plural(&Filter::and(kind));
            n.strip_suffix('s').unwrap_or(&n).to_string()
        };
        (kind, quals)
    }

    /// "{1}" / "{1} for each artifact you control" / "{X}, where X is ...".
    fn cost_amount(&mut self, v: &Value) -> (String, String) {
        if let Some(r) = self.cost_amount_extra(v) {
            return r;
        }
        match v {
            Value::Const(n) => (format!("{{{n}}}"), String::new()),
            Value::X => ("{X}".into(), String::new()),
            Value::Count(f) => {
                let n = self.for_each_noun(f);
                ("{1}".into(), format!(" for each {n}"))
            }
            Value::Custom(n) if n == "party_size" => {
                ("{1}".into(), " for each creature in your party".into())
            }
            Value::Custom(n) if n == "spell_targets_beyond_first" => {
                ("{1}".into(), " for each target beyond the first".into())
            }
            Value::Sum(v) if v.iter().all(|x| matches!(x, Value::Count(_))) => {
                let parts: Vec<String> = v
                    .iter()
                    .map(|x| match x {
                        Value::Count(f) => format!("each {}", self.for_each_noun(f)),
                        _ => String::new(),
                    })
                    .collect();
                ("{1}".into(), format!(" for {}", join_list(&parts, "and")))
            }
            other => {
                // "{2} less to cast for each creature card in your graveyard": an amount
                // for each of something counted.
                if let Some((k, each)) = self.per_each(other) {
                    return (format!("{{{k}}}"), format!(" for each {each}"));
                }
                let s = self.value(other);
                ("{X}".into(), format!(", where X is {s}"))
            }
        }
    }

    /// A number written as an amount "for each" thing counted: (the amount per thing,
    /// the thing). `2 × the number of creature cards in your graveyard` is {2} for each
    /// creature card in your graveyard; the amount of life gained is one for each 1 life.
    pub(crate) fn per_each(&mut self, v: &Value) -> Option<(i32, String)> {
        let (k, inner) = match v {
            Value::Mul(a, b) => match (a.as_ref(), b.as_ref()) {
                (Value::Const(k), x) | (x, Value::Const(k)) if *k > 0 => (*k, x),
                _ => return None,
            },
            other => (1, other),
        };
        if let Value::Count(f) = inner {
            return Some((k, self.for_each_noun(f)));
        }
        let s = self.value(inner);
        if let Some(r) = s.strip_prefix("the number of ") {
            // "the number of times you've cast ..." is one for each time.
            if let Some(t) = r.strip_prefix("times ") {
                return Some((k, format!("time {t}")));
            }
            return Some((k, r.to_string()));
        }
        None
    }

    /// The text of a restriction (a rule-modifying effect, CR 613.11).
    pub(crate) fn restriction(&mut self, r: &Restriction) -> String {
        let subj = |me: &mut Self, f: &Filter| me.restricted_subject(f);
        match r {
            Restriction::CantAttack(f) => format!("{} can't attack", subj(self, f)),
            Restriction::AttackOnlyNearestOpponent { side } => {
                let d = match side {
                    SeatSide::Left => "to the left",
                    SeatSide::Right => "to the right",
                    SeatSide::Chosen => "in the {alt:chosen|last chosen} direction",
                };
                format!("each player may attack only the nearest opponent {d} and planeswalkers controlled by that opponent")
            }
            Restriction::CantBlock(f) => format!("{} can't block", subj(self, f)),
            Restriction::CantAttackOrBlock(f) => {
                format!("{} can't attack or block", subj(self, f))
            }
            Restriction::CantAttackPlayer {
                attackers,
                defender,
                planeswalkers,
                battles,
            } => {
                let a = subj(self, attackers);
                // "Creatures can't attack a player unless that player cast a spell ...
                // during their last turn."
                if let (PlayerFilter::Not(inner), false, false) =
                    (defender, *planeswalkers, *battles)
                {
                    if let PlayerFilter::History(c) = inner.as_ref() {
                        if let Some(d) = self.did_during_their_last_turn(c) {
                            return format!("{a} can't attack a player unless that player {d}");
                        }
                    }
                }
                // "~ can't attack unless defending player controls an Island".
                if let (PlayerFilter::Not(inner), true) = (defender, *planeswalkers) {
                    // "~ can't attack unless you control more creatures than defending
                    // player."
                    if let Some(n) = self.fewer_than_yours(inner) {
                        return format!(
                            "{a} can't attack unless you control more {n} than defending player"
                        );
                    }
                    let c = self.condition(&Condition::PlayerMatches(
                        PlayerRef::DefendingPlayer,
                        (**inner).clone(),
                    ));
                    return format!("{a} can't attack unless {c}");
                }
                let d = self.player_filter_object(defender);
                let mut s = format!("{a} can't attack {d}");
                if *planeswalkers {
                    let p = if d == "you" {
                        "you control"
                    } else {
                        "they control"
                    };
                    s.push_str(&format!(" or planeswalkers {p}"));
                }
                if *battles {
                    s.push_str(" or battles they protect");
                }
                // "~ can't attack if defending player controls an untapped land": the
                // player, planeswalkers they control and battles they protect are the
                // ones whose defending player that is (CR 506.2).
                if *planeswalkers && *battles && !matches!(defender, PlayerFilter::Any) {
                    let c = self.condition(&Condition::PlayerMatches(
                        PlayerRef::DefendingPlayer,
                        defender.clone(),
                    ));
                    // (Said with the condition, as a static ability's condition, in the
                    // face's other rendering, `RenderedFace::static_if`.)
                    if self.static_if {
                        return format!("{a} can't attack if {c}");
                    }
                    return format!("{{alt:{s}|{a} can't attack if {c}}}");
                }
                s
            }
            Restriction::Goaded(f) => format!("{} is goaded", subj(self, f)),
            Restriction::DamageByToughness(f) => format!(
                "{} assigns combat damage equal to its toughness rather than its power",
                subj(self, f)
            ),
            Restriction::AssignsNoCombatDamage(f) => {
                format!("{} assigns no combat damage", subj(self, f))
            }
            Restriction::MustAttack(f) => {
                format!("{} attacks each combat if able", subj(self, f))
            }
            Restriction::MustAttackPlayer {
                attackers,
                defender,
            } => {
                let a = subj(self, attackers);
                let d = self.player_filter_object(defender);
                format!("{a} attacks {d} each combat if able")
            }
            Restriction::MustAttackObject { attackers, target } => {
                let a = subj(self, attackers);
                let t = if matches!(target, Filter::Source) {
                    self.me()
                } else {
                    self.noun(target, Num::One)
                };
                format!("{a} attacks {t} each combat if able")
            }
            Restriction::MustBlock(f) => format!("{} blocks each combat if able", subj(self, f)),
            Restriction::MustBeBlocked(f) => {
                format!("{} must be blocked if able", subj(self, f))
            }
            Restriction::CantBeBlocked(f) => format!("{} can't be blocked", subj(self, f)),
            // "~ can't block creatures with power greater than ~'s power."
            Restriction::CantBeBlockedBy {
                attacker,
                blocker: Filter::Source,
            } => {
                let m = self.me();
                let a = self.noun(attacker, Num::Many);
                format!("{m} can't block {a}")
            }
            // "Target creature can't block ~ this turn": a blocking restriction between
            // two objects (CR 509.1b).
            Restriction::CantBeBlockedBy {
                attacker: Filter::Source,
                blocker: Filter::In(b),
            } if matches!(b.as_ref(), Sel::Target(_)) => {
                let b = self.sel(b, Case::Subj);
                let m = self.me();
                format!("{b} can't block {m}")
            }
            // "~ can't be blocked except by creatures with flying."
            Restriction::CantBeBlockedBy {
                attacker,
                blocker: Filter::Not(allowed),
            } => {
                let a = subj(self, attacker);
                let b = self.noun_det(allowed, Det::Plural);
                format!("{a} can't be blocked except by {b}")
            }
            Restriction::CantBeBlockedBy { attacker, blocker } => {
                let a = subj(self, attacker);
                let b = self.noun(blocker, Num::Many);
                format!("{a} can't be blocked by {b}")
            }
            Restriction::MinBlockers { attacker, n } => {
                let a = subj(self, attacker);
                format!(
                    "{a} can't be blocked except by {} or more creatures",
                    number_word(*n as i32)
                )
            }
            Restriction::MaxBlockedBy { attacker, n } => {
                let a = subj(self, attacker);
                let c = if *n == 1 {
                    "one creature".to_string()
                } else {
                    format!("{} creatures", number_word(*n as i32))
                };
                format!("{a} can't be blocked by more than {c}")
            }
            Restriction::ExtraBlocks { blocker, n } => {
                let b = subj(self, blocker);
                match n {
                    None => format!("{b} can block any number of creatures"),
                    Some(1) => format!("{b} can block an additional creature each combat"),
                    Some(n) => format!(
                        "{b} can block an additional {} creatures each combat",
                        number_word(*n as i32)
                    ),
                }
            }
            Restriction::ExtraBlocksCounted { blocker, n } => {
                let b = subj(self, blocker);
                match n {
                    Value::Count(f) => {
                        let f = self.for_each_noun(f);
                        format!("{b} can block an additional creature each combat for each {f}")
                    }
                    other => {
                        let v = self.value(other);
                        format!("{b} can block X additional creatures each combat, where X is {v}")
                    }
                }
            }
            Restriction::AssignAsThoughUnblocked { what, may } => match (what, may) {
                (Filter::AttachedToSource, true) => {
                    let w = self.sel(&Sel::AttachedTo, Case::Poss);
                    format!("{w} controller may have it assign its combat damage as though it weren't blocked")
                }
                (_, true) => {
                    let n = self.noun(what, Num::One);
                    format!("for each {n}, you may have that creature assign its combat damage as though it weren't blocked")
                }
                (_, false) => {
                    let w = subj(self, what);
                    format!("{w} assigns its combat damage as though it weren't blocked")
                }
            },
            Restriction::CanBlockOnly { blocker, attackers } => {
                let b = subj(self, blocker);
                // "~ can't block unless you control more creatures than attacking player":
                // the attacking creatures are all the attacking player's (CR 506.2).
                if let Filter::ControllerMatches(p) = attackers {
                    if let Some(n) = self.fewer_than_yours(p) {
                        return format!(
                            "{b} can't block unless you control more {n} than attacking player"
                        );
                    }
                }
                // (What attacks is a creature, CR 506.4.)
                let saved = self.default_head.replace("creature");
                let a = self.noun(attackers, Num::Many);
                self.default_head = saved;
                format!("{b} can block only {a}")
            }
            Restriction::AttackDespiteDefender(f) => format!(
                "{} can attack as though it didn't have defender",
                subj(self, f)
            ),
            Restriction::AttackPlayersDespiteDefender { attackers, players } => {
                let a = subj(self, attackers);
                let c = self.condition(players);
                // "players who attacked you during their last turn".
                let who = match c.strip_prefix("{alt:that player|they} ") {
                    Some(r) => {
                        format!("|{a} can attack players who {r} as though it didn't have defender")
                    }
                    None => String::new(),
                };
                format!("{{alt:{a} can attack players for whom {c} as though it didn't have defender{who}}}")
            }
            Restriction::AttackAsThoughHaste {
                attackers,
                defender,
            } => {
                let a = if matches!(attackers, Filter::Type(CardType::Creature)) {
                    "all creatures".to_string()
                } else {
                    subj(self, attackers)
                };
                match defender {
                    None => format!("{a} can attack as though it had haste"),
                    Some(d) => {
                        let d = match d {
                            PlayerFilter::Opponent => "your opponents".to_string(),
                            d => self.player_filter_object(d),
                        };
                        format!(
                            "{a} can attack {d} and planeswalkers {d} control as though those creatures had haste"
                        )
                    }
                }
            }
            Restriction::BlockAsThoughUntapped(f) => {
                format!("{} can block as though it were untapped", subj(self, f))
            }
            Restriction::CantAttackAlone(f) => format!("{} can't attack alone", subj(self, f)),
            Restriction::CantBlockAlone(f) => format!("{} can't block alone", subj(self, f)),
            Restriction::TargetableAsThoughNo { what, by, keyword } => {
                let w = subj(self, what);
                let p = self.player_filter_object(by);
                let k = keyword.name().to_lowercase();
                format!(
                    "{w} can be the target of spells and abilities controlled by {p} as though it didn't have {k}"
                )
            }
            Restriction::CantAttackUnlessOthersAttack { what, n } => format!(
                "{} can't attack unless at least {} other {} attack",
                subj(self, what),
                number_word(*n as i32),
                if *n == 1 { "creature" } else { "creatures" }
            ),
            Restriction::CantBlockUnlessOthersBlock { what, n } => format!(
                "{} can't block unless at least {} other {} block",
                subj(self, what),
                number_word(*n as i32),
                if *n == 1 { "creature" } else { "creatures" }
            ),
            Restriction::MaxAttackers(n) => format!(
                "no more than {} creatures can attack each combat",
                number_word(*n as i32)
            ),
            Restriction::MaxBlockers(n) => format!(
                "no more than {} creatures can block each combat",
                number_word(*n as i32)
            ),
            Restriction::MustBeBlockedByAll(f) => {
                let a = self.noun_det(f, Det::A);
                format!("all creatures able to block {a} do so")
            }
            Restriction::MustBlockAttacker { blocker, attacker } => {
                let named = self.self_salient;
                let b = subj(self, blocker);
                // "target creature blocks it": the object of "blocks" isn't its subject
                // (that would be "itself"), so "it" is ~ when ~ was named before.
                let a = if named && matches!(attacker, Filter::Source) {
                    "~it".to_string()
                } else if matches!(attacker, Filter::And(v) if v.len() == 2
                    && v.iter().any(|x| matches!(x, Filter::Attacking))
                    && v.iter().any(|x| matches!(x, Filter::Type(CardType::Creature))))
                {
                    // "blocks each attacking creature" (a requirement for each).
                    "each attacking creature".to_string()
                } else {
                    self.noun_det(attacker, Det::A)
                };
                format!("{b} blocks {a} each combat if able")
            }
            Restriction::AttackCost {
                attackers,
                defender,
                planeswalkers,
                cost,
            } => {
                // "Creatures can't attack planeswalkers you control unless ...": only the
                // creatures attacking a planeswalker are taxed (`combat_history_4`).
                let pw_only = crate::kw::combat_history_4::ATTACKING_A_PLANESWALKER;
                if let (Filter::And(v), PlayerFilter::You, true) =
                    (attackers, defender, *planeswalkers)
                {
                    if v.iter()
                        .any(|x| matches!(x, Filter::Custom(n) if n == pw_only))
                    {
                        let rest = Filter::and(
                            v.iter()
                                .filter(|x| !matches!(x, Filter::Custom(n) if n == pw_only))
                                .cloned()
                                .collect(),
                        );
                        let a = subj(self, &rest);
                        let n = self.noun(&rest, Num::One);
                        let c = self.cost(cost);
                        return format!(
                            "{a} can't attack planeswalkers you control unless their controller pays {c} for each {n} they control that's attacking a planeswalker you control"
                        );
                    }
                }
                let a = subj(self, attackers);
                // Attacking anything (a player, a planeswalker, or a battle, `combat.rs`):
                // "Leviathan can't attack unless you sacrifice two Islands", "Green
                // creatures can't attack unless their controller sacrifices a land for
                // each green creature they control that's attacking".
                if matches!(defender, PlayerFilter::Any) && *planeswalkers {
                    let pay = self.cost_as_payment(cost);
                    if matches!(attackers, Filter::Source) {
                        return format!("{a} can't attack unless you {pay}");
                    }
                    // One creature: "enchanted creature can't attack unless its controller
                    // pays {3}".
                    if matches!(attackers, Filter::AttachedToSource) {
                        let pays = super::effects::third_person(&pay);
                        return format!("{a} can't attack unless its controller {pays}");
                    }
                    let pays = super::effects::third_person(&pay);
                    let n = self.noun(&super::effects::strip_controller(attackers), Num::One);
                    return format!(
                        "{a} can't attack unless their controller {pays} for each {{alt:{n} they control that's attacking|of those creatures}}"
                    );
                }
                let d = self.player_filter_object(defender);
                let pw = if *planeswalkers {
                    " or planeswalkers you control"
                } else {
                    ""
                };
                // "{X} for each of those creatures, where X is the number of enchantments
                // you control" (CR 107.3c): the definition ends the sentence; a tax for each
                // creature is also said of each one ("each creature with one or more
                // counters on it can't attack you unless its controller pays {X}, where X
                // is the number of counters on that creature").
                if let (None, [CostPart::DefinedX(v)]) = (&cost.mana, cost.parts.as_slice()) {
                    let v = self.value(v);
                    let each = self.noun_det(attackers, Det::Each);
                    return format!(
                        "{{alt:{a} can't attack {d}{pw} unless their controller pays {{X}} for each {{alt:creature they control that's attacking {d}|of those creatures}}|{each} can't attack {d}{pw} unless its controller pays {{X}}}}, where X is {v}"
                    );
                }
                let c = self.cost(cost);
                format!(
                    "{a} can't attack {d}{pw} unless their controller pays {c} for each {{alt:creature they control that's attacking {d}|of those creatures}}"
                )
            }
            Restriction::BlockCost { blockers, cost } => {
                let b = subj(self, blockers);
                // One creature: "~ can't block unless you pay {2}".
                if matches!(blockers, Filter::Source | Filter::AttachedToSource) {
                    let pay = self.cost_as_payment(cost);
                    if matches!(blockers, Filter::Source) {
                        return format!("{b} can't block unless you {pay}");
                    }
                    let pays = super::effects::third_person(&pay);
                    return format!("{b} can't block unless its controller {pays}");
                }
                let c = self.cost(cost);
                format!("{b} can't block unless their controller pays {c} for each blocking creature they control")
            }
            Restriction::BlockCostAgainst {
                blockers,
                attackers,
                cost,
            } => {
                let b = subj(self, blockers);
                let a = self.noun(attackers, Num::Many);
                if matches!(blockers, Filter::Source) {
                    let pay = self.cost_as_payment(cost);
                    return format!("{b} can't block {a} unless you {pay}");
                }
                let c = self.cost(cost);
                format!("{b} can't block {a} unless their controller pays {c} for each blocking creature they control")
            }
            Restriction::AttackOnlyWith {
                attackers,
                companion,
            } => {
                let a = subj(self, attackers);
                let c = self.noun(companion, Num::One);
                format!("{a} can't attack unless {c} also attacks")
            }
            Restriction::BlockOnlyWith {
                blockers,
                companion,
            } => {
                let b = subj(self, blockers);
                let c = self.noun(companion, Num::One);
                format!("{b} can't block unless {c} also blocks")
            }
            Restriction::PlayerMustAttack {
                players,
                defender,
                planeswalkers,
            } => {
                let p = self.player_filter_subject(players);
                let d = match defender {
                    Some(d) => {
                        let d = self.player_filter_object(d);
                        if *planeswalkers {
                            format!(" {d} or a planeswalker you control")
                        } else {
                            format!(" {d}")
                        }
                    }
                    None => String::new(),
                };
                // "Each opponent must attack ...": each of them is restricted.
                let p = if matches!(players, PlayerFilter::Opponent) {
                    format!("{{alt:{p}|each opponent}}")
                } else {
                    p
                };
                format!("{p} must attack{d} with at least one creature each combat if able")
            }
            Restriction::MinBlockersCounted { attacker, n } => {
                let a = subj(self, attacker);
                let v = self.value(n);
                format!("{a} can't be blocked except by X or more creatures, where X is {v}")
            }
            Restriction::BlockIgnoringEvasion {
                blocker,
                attackers,
                evasion,
            } => {
                let b = subj(self, blocker);
                match evasion {
                    crate::keywords::KeywordKind::Shadow
                    | crate::keywords::KeywordKind::Landwalk
                        if !matches!(attackers, Filter::Any) =>
                    {
                        self.gap("block some creatures ignoring shadow or landwalk")
                    }
                    crate::keywords::KeywordKind::Flying => {
                        let a = self.noun(attackers, Num::Many);
                        format!("{b} can block {a} as though it had reach")
                    }
                    crate::keywords::KeywordKind::Shadow => {
                        format!("{b} can block creatures with shadow as though they didn't have shadow")
                    }
                    crate::keywords::KeywordKind::Landwalk => format!(
                        "{b} can block creatures with landwalk abilities as though they didn't have those abilities"
                    ),
                    other => self.gap(format!("block ignoring {other:?}")),
                }
            }
            Restriction::CantAttackPlayerAgain(f) => {
                let a = subj(self, f);
                format!("{a} can't attack a player it has already attacked this turn")
            }
            Restriction::CantAttackPermanents { attackers, what } => {
                let a = subj(self, attackers);
                let one = self.noun(what, Num::One);
                let many = self.noun(what, Num::Many);
                format!("{a} can't attack {{alt:{}|{many}}}", with_article(&one))
            }
            Restriction::CantBeTargeted { what, by } => {
                let w = subj(self, what);
                let by = self.target_restriction(by);
                format!("{w} can't be the target of {by}")
            }
            Restriction::PlayerCantBeTargeted { who, by } => {
                let w = self.player_filter_object(who);
                let by = self.target_restriction(by);
                format!("{w} can't be the target of {by}")
            }
            Restriction::CantCast { who, what } => {
                let w = self.player_filter_subject(who);
                let s = self.spell_noun_plural(what);
                // "Spells with the chosen name can't be cast": by no player.
                if matches!(who, PlayerFilter::Any) {
                    return format!("{{alt:{w} can't cast {s}|{s} can't be cast}}");
                }
                format!("{w} can't cast {s}")
            }
            Restriction::CantActivate {
                who,
                sources,
                include_mana,
            } => {
                // "Activated abilities of sources with the chosen name can't be activated"
                // (a source of an ability can be any object, CR 113.7).
                if matches!(who, PlayerFilter::Any) && matches!(sources, Filter::ChosenName) {
                    let m = if *include_mana {
                        ""
                    } else {
                        " unless they're mana abilities"
                    };
                    return format!(
                        "activated abilities of sources with the chosen name can't be activated{m}"
                    );
                }
                // "Enchanted creature's activated abilities can't be activated."
                if matches!(who, PlayerFilter::Any) && !matches!(sources, Filter::Any) {
                    let s = match sources {
                        Filter::AttachedToSource => self.attached_noun(),
                        Filter::Source => self.me(),
                        other => self.noun_det(other, Det::Plural),
                    };
                    let m = if *include_mana {
                        ""
                    } else {
                        " unless they're mana abilities"
                    };
                    let poss = nouns::possessive(&s);
                    // "Enchanted creature can't attack or block, and its activated
                    // abilities can't be activated." (one line, one subject)
                    let poss = if matches!(sources, Filter::AttachedToSource | Filter::Source)
                        && !poss.contains('{')
                    {
                        format!("{{alt:{poss}|its}}")
                    } else if !poss.contains(['{', '|']) && !s.contains(['{', '|']) {
                        // "Activated abilities of artifacts can't be activated."
                        return format!(
                            "{{alt:{poss} activated abilities|activated abilities of {s}}} can't be activated{m}"
                        );
                    } else {
                        // "Activated abilities of artifacts and creatures" (a list with
                        // its own alternatives).
                        return format!("activated abilities of {s} can't be activated{m}");
                    };
                    return format!("{poss} activated abilities can't be activated{m}");
                }
                let w = self.player_filter_subject(who);
                let s = if matches!(sources, Filter::Any) {
                    "abilities".to_string()
                } else {
                    let n = self.noun(sources, Num::Many);
                    format!("abilities of {n}")
                };
                let m = if *include_mana {
                    ""
                } else {
                    " that aren't mana abilities"
                };
                format!("{w} can't activate {s}{m}")
            }
            // Only spells and abilities are countered (CR 701.6a).
            Restriction::CantBeCountered(Filter::Any) => {
                "spells and abilities can't be countered".into()
            }
            Restriction::CantBeCountered(f) => format!("{} can't be countered", subj(self, f)),
            Restriction::CantBeCopied(f) => format!("{} can't be copied", subj(self, f)),
            Restriction::CantCauseSacrifice { what, by, exile } => {
                let who = match by {
                    SacrificeCauses::OpponentsSpellsAndAbilities => {
                        "spells and abilities your opponents control"
                    }
                    SacrificeCauses::YourTriggeredAbilities => "triggered abilities you control",
                };
                let verb = if *exile {
                    "sacrifice or exile"
                } else {
                    "sacrifice"
                };
                let n = self.noun(what, Num::Many);
                format!("{who} can't cause you to {verb} {n}")
            }
            Restriction::CantPayToCastOrActivate {
                who,
                life,
                sacrifice,
                mana_abilities,
            } => {
                let w = self.player_filter_subject(who);
                let mut what = Vec::new();
                if *life {
                    what.push("pay life".to_string());
                }
                if let Some(f) = sacrifice {
                    what.push(format!("sacrifice {}", self.noun(f, Num::Many)));
                }
                let purpose = if *mana_abilities {
                    "to cast spells or activate abilities"
                } else {
                    "to cast spells or to activate abilities that aren't mana abilities"
                };
                format!("{w} can't {} {purpose}", what.join(" or "))
            }
            Restriction::CantEnterBattlefield(f) | Restriction::CantEnter(f) => {
                format!("{} can't enter the battlefield", subj(self, f))
            }
            Restriction::CantEnterFrom { what, zones } => {
                let zones: Vec<String> = zones
                    .iter()
                    .map(|z| match z {
                        ZoneKind::Library => "libraries".to_string(),
                        ZoneKind::Graveyard => "graveyards".to_string(),
                        ZoneKind::Hand => "hands".to_string(),
                        z => format!("{z:?}").to_lowercase(),
                    })
                    .collect();
                format!(
                    "{} in {} can't enter the battlefield",
                    subj(self, what),
                    join_list(&zones, "and")
                )
            }
            Restriction::DoesntUntap(f) => {
                let s = subj(self, f);
                let whose = if matches!(f, Filter::Source)
                    || super::values::split_controller(f).0 == Some(PlayerRel::You)
                {
                    "your"
                } else {
                    "its controller's"
                };
                format!("{s} doesn't untap during {whose} untap step")
            }
            Restriction::DoesntUntapDuringUntapStepOf { who, what } => {
                let s = subj(self, what);
                let w = self.player_filter_subject(who);
                format!("{s} don't untap during {w}'s untap steps")
            }
            Restriction::MaxUntaps { who, what, n } => {
                let w = self.player_filter_subject(who);
                let x = if *n == 1 {
                    self.noun(what, Num::One)
                } else {
                    self.noun(what, Num::Many)
                };
                let steps = if w == "you" {
                    "your untap step"
                } else {
                    "their untap steps"
                };
                format!(
                    "{w} can't untap more than {} {x} during {steps}",
                    number_word(*n as i32)
                )
            }
            Restriction::UntapDuringOthersUntapSteps(f) => {
                let s = subj(self, f);
                format!("untap {s} during each other player's untap step")
            }
            Restriction::CantGainLife(p) => {
                format!("{} can't gain life", self.player_filter_subject(p))
            }
            Restriction::CantLoseLife(p) => {
                format!("{} can't lose life", self.player_filter_subject(p))
            }
            Restriction::CantLoseGame(p) => {
                format!("{} can't lose the game", self.player_filter_subject(p))
            }
            Restriction::CantWinGame(p) => {
                format!("{} can't win the game", self.player_filter_subject(p))
            }
            Restriction::MaxDrawsPerTurn(p, n) => {
                if *n == 0 {
                    let w = self.player_filter_subject(p);
                    return format!("{w} can't draw cards");
                }
                let w = self.per_player_subject(p);
                let c = if *n == 1 {
                    "one card".to_string()
                } else {
                    format!("{} cards", number_word(*n as i32))
                };
                format!("{w} can't draw more than {c} each turn")
            }
            Restriction::MaxSpellsOfKindPerTurn { who, what, n } => {
                let w = self.per_player_subject(who);
                let s = self.spell_noun_plural(what);
                let s = s.trim_end_matches('s');
                let c = number_word(*n as i32);
                format!("{w} can't cast more than {c} {s} each turn")
            }
            Restriction::MaxSpellsPerTurn(p, n) => {
                let w = self.per_player_subject(p);
                let c = if *n == 1 {
                    "one spell".to_string()
                } else {
                    format!("{} spells", number_word(*n as i32))
                };
                format!("{w} can't cast more than {c} each turn")
            }
            Restriction::CantBeSacrificed(f) => {
                format!("{} can't be sacrificed", subj(self, f))
            }
            Restriction::CantBeRegenerated(f) => {
                format!("{} can't be regenerated {{opt:this turn}}", subj(self, f))
            }
            Restriction::DamageCantBePrevented => "damage can't be prevented".into(),
            Restriction::CombatDamageCantBePrevented(f) => {
                if matches!(f, Filter::Any) {
                    "combat damage can't be prevented".into()
                } else {
                    let n = self.noun(f, Num::Many);
                    format!("combat damage that would be dealt by {n} can't be prevented")
                }
            }
            Restriction::SourceDamageCantBePrevented(f) => {
                if matches!(f, Filter::Source) {
                    "damage that would be dealt by ~ can't be prevented".into()
                } else {
                    let n = self.noun(f, Num::Many);
                    format!("damage that would be dealt by {n} can't be prevented")
                }
            }
            Restriction::DamageToCantBePreventedOrRedirected(f) => {
                let n = self.noun(f, Num::One);
                format!("damage that would be dealt to {n} this turn can't be prevented or dealt instead to another permanent or player")
            }
            Restriction::SourceDamageToCantBePreventedOrRedirected { to, .. } => {
                let n = self.noun_det(to, Det::A);
                format!("if ~ would deal damage to {n}, that damage can't be prevented or dealt instead to another permanent or player")
            }
            Restriction::CantTransform(f) => format!("{} can't transform", subj(self, f)),
            // "As long as enchanted creature is face down, it can't be turned face up."
            Restriction::CantTurnFaceUp(Filter::And(v))
                if v.len() >= 2 && matches!(v.last(), Some(Filter::FaceDown)) =>
            {
                let rest = Filter::and(v[..v.len() - 1].to_vec());
                format!(
                    "as long as {} is face down, it can't be turned face up",
                    subj(self, &rest)
                )
            }
            Restriction::CantTurnFaceUp(f) => {
                format!("{} can't be turned face up", subj(self, f))
            }
            Restriction::CantSearch(p) => {
                format!("{} can't search libraries", self.player_filter_subject(p))
            }
            Restriction::SorcerySpeedOnly(p) => {
                let w = self.player_filter_subject(p);
                // "Each opponent can cast spells only ...": each of them is restricted.
                let w = if matches!(p, PlayerFilter::Opponent) {
                    format!("{{alt:{w}|each opponent}}")
                } else {
                    w
                };
                format!("{w} can cast spells only any time they could cast a sorcery")
            }
            Restriction::CantPlayLands(p) => {
                format!("{} can't play lands", self.player_filter_subject(p))
            }
            Restriction::CantPlayLandCards { who, what } => {
                let w = self.player_filter_subject(who);
                let n = self.noun(what, Num::Many);
                format!("{w} can't play {n}")
            }
            Restriction::MustTarget { chooser, what } => {
                let c = self.player_filter_object(chooser);
                let n = self.noun(what, Num::One);
                // The spell a player casts and the ability they activate are theirs (CR
                // 601.2a, 602.2a); the objects chosen are permanents.
                format!(
                    "while {c} is choosing targets as part of casting a spell {{opt:they control}} or activating an ability {{opt:they control}}, that player must choose at least one {n} {{opt:on the battlefield}} if able"
                )
            }
            Restriction::CantBe { what, action } => {
                let w = subj(self, what);
                let a = match action {
                    ObjectAction::Untapped => "can't become untapped",
                    ObjectAction::PhasedIn => "can't phase in",
                    ObjectAction::PhasedOut => "can't phase out",
                    ObjectAction::Equipped => "can't be equipped",
                    ObjectAction::EnchantedByOtherAuras => "can't be enchanted by other Auras",
                    ObjectAction::Suspected => "can't become suspected",
                    ObjectAction::BeamedUp => "can't be beamed up",
                    ObjectAction::Enchanted => "can't be enchanted",
                    ObjectAction::NewlyEnchanted => {
                        "can't be enchanted. This effect doesn't remove Auras already attached to {alt:it|them|those permanents}"
                    }
                    ObjectAction::ControlGainedByOthers => {
                        return format!(
                            "other players can't gain control of {}",
                            self.noun(what, Num::Many)
                        );
                    }
                };
                format!("{w} {a}")
            }
            Restriction::AttackTogether {
                attackers,
                triggers,
                ..
            } => {
                let t = self.noun_det(triggers, Det::A);
                let a = subj(self, attackers);
                format!("if {t} attacks, {a} attacks if able")
            }
            Restriction::MustAttackOtherThan { attackers, players } => {
                let a = subj(self, attackers);
                let p = self.player_filter_object(players);
                format!("{a} attacks a player other than {p} if able")
            }
            Restriction::AttackOnlyAlone(f) => format!("{} can only attack alone", subj(self, f)),
            Restriction::MaxAttackersAgainst { player, object, n } => {
                let d = match (player, object) {
                    (Some(p), _) => self.player_filter_object(p),
                    (None, Some(o)) => self.noun_det(o, Det::A),
                    (None, None) => "anything".into(),
                };
                let (n, noun) = if *n == 1 {
                    ("one".to_string(), "creature")
                } else {
                    (number_word(*n as i32), "creatures")
                };
                format!("no more than {n} {noun} can attack {d} each combat")
            }
            Restriction::MustBeBlockedBy { attacker, blocker } => {
                let a = subj(self, attacker);
                let b = self.noun_det(blocker, Det::A);
                format!("{a} must be blocked by {b} if able")
            }
            Restriction::BlockerCountRequirement { attacker, min, max } => {
                let a = subj(self, attacker);
                let n = match max {
                    Some(m) if m == min => format!("exactly {}", number_word(*m as i32)),
                    _ => format!("{} or more", number_word(*min as i32)),
                };
                let noun = if *min == 1 && *max == Some(1) {
                    "creature"
                } else {
                    "creatures"
                };
                format!("{a} must be blocked by {n} {noun} if able")
            }
            Restriction::MaxBlockersOf { who, n } => {
                let w = self.per_player_subject(who);
                let noun = if *n == 1 { "creature" } else { "creatures" };
                format!(
                    "{w} can't block with more than {} {noun}",
                    number_word(*n as i32)
                )
            }
            Restriction::Custom(name) => self.custom_restriction(name),
        }
    }

    /// The subject of a limit each player has of their own ("each opponent can't draw
    /// more than one card each turn", "each player can't cast more than one spell each
    /// turn"): counted per player, which "your opponents" or "players" leaves unsaid.
    fn per_player_subject(&mut self, pf: &PlayerFilter) -> String {
        match pf {
            PlayerFilter::Opponent => "each opponent".into(),
            PlayerFilter::Any => "each player".into(),
            other => self.player_filter_subject(other),
        }
    }

    /// "you", "your opponents", "each player" as the subject of a restriction.
    pub(crate) fn player_filter_subject(&mut self, pf: &PlayerFilter) -> String {
        match pf {
            PlayerFilter::You | PlayerFilter::Controller => "you".into(),
            PlayerFilter::Opponent => "your opponents".into(),
            PlayerFilter::Any => "players".into(),
            PlayerFilter::NotYou => "other players".into(),
            other => self.player_filter_object(other),
        }
    }

    /// A filter that names no object type, as spells and as sources ("black spells",
    /// "black sources"); `None` when it names a type.
    fn spells_and_sources(&mut self, f: &Filter) -> (Option<String>, Option<String>) {
        let saved = self.default_head;
        self.default_head = Some("spell");
        let sp = self.noun(f, Num::Many);
        self.default_head = Some("source");
        let so = self.noun(f, Num::Many);
        self.default_head = saved;
        if sp.ends_with("spells") && so.ends_with("sources") {
            return (Some(sp), Some(so));
        }
        // "artifact spells", "artifact sources".
        if let Filter::Type(t) = f {
            let t = t.word().to_lowercase();
            return (Some(format!("{t} spells")), Some(format!("{t} sources")));
        }
        (None, None)
    }

    fn target_restriction(&mut self, by: &TargetRestriction) -> String {
        match by {
            TargetRestriction::Opponents => "spells or abilities your opponents control".into(),
            TargetRestriction::Any => "spells or abilities".into(),
            TargetRestriction::SpellsOrActivatedAbilities => "spells or activated abilities".into(),
            // "abilities from artifact sources" (Artifact Ward).
            TargetRestriction::Sources(Filter::And(v))
                if v.iter().any(is_no_spell) && v.len() > 1 =>
            {
                let quality: Vec<Filter> = v.iter().filter(|x| !is_no_spell(x)).cloned().collect();
                match self.spells_and_sources(&Filter::and(quality)) {
                    (_, Some(so)) => format!("abilities from {so}"),
                    _ => self.gap("the sources of abilities that can't target"),
                }
            }
            TargetRestriction::Sources(f) => {
                let n = self.noun(f, Num::Many);
                if n.contains("spell") || n.contains("abilit") {
                    n
                } else {
                    // A quality alone ("black"): "black spells or abilities from black
                    // sources".
                    let (sp, so) = self.spells_and_sources(f);
                    match (sp, so) {
                        (Some(sp), Some(so)) => format!("{sp} or abilities from {so}"),
                        _ => format!("{n} spells or abilities from {n} sources"),
                    }
                }
            }
            // "abilities from artifact sources your opponents control".
            TargetRestriction::OpponentsSources(Filter::And(v))
                if v.iter().any(is_no_spell) && v.len() > 1 =>
            {
                let quality: Vec<Filter> = v.iter().filter(|x| !is_no_spell(x)).cloned().collect();
                match self.spells_and_sources(&Filter::and(quality)) {
                    (_, Some(so)) => format!("abilities from {so} your opponents control"),
                    _ => self.gap("the sources of abilities that can't target"),
                }
            }
            TargetRestriction::OpponentsSources(f) => {
                let n = self.noun(f, Num::Many);
                if n.contains("spell") || n.contains("abilit") {
                    format!("{n} your opponents control")
                } else {
                    let (sp, so) = self.spells_and_sources(f);
                    let (sp, so) = match (sp, so) {
                        (Some(sp), Some(so)) => (sp, so),
                        _ => (format!("{n} spells"), format!("{n} sources")),
                    };
                    format!(
                        "{sp} your opponents control or abilities from {so} your opponents control"
                    )
                }
            }
        }
    }

    /// The duration of a restriction created by a resolving effect: "this turn" is how
    /// cards say "until end of turn" for rule-modifying effects.
    pub(crate) fn restriction_duration(&mut self, d: &Duration) -> String {
        match d {
            Duration::EndOfTurn | Duration::ThisTurn => "this turn".into(),
            other => self.duration(other),
        }
    }

    /// A replacement or prevention effect.
    pub(crate) fn replacement(&mut self, def: &ReplacementDef, uses: Option<u32>) -> String {
        let s = self.in_event_scope(|r| r.replacement_inner(def, uses));
        if def.optional && !s.contains(" may ") {
            format!("optionally, {s}")
        } else {
            s
        }
    }

    fn replacement_inner(&mut self, def: &ReplacementDef, uses: Option<u32>) -> String {
        use ReplacementAction as A;
        use ReplacementEvent as E;
        let _ = uses;
        if let Some(s) = self.qualified_replacement(def) {
            return s;
        }
        if let Some(s) = self.unless_cycled_replacement(def) {
            return s;
        }
        if let Some(s) = self.one_off_replacement(def) {
            return s;
        }
        if let Some(s) = self.triggers_memory_replacement(def) {
            return s;
        }
        if let Some(s) = self.enter_only_if_done(def) {
            return s;
        }
        if let Some(s) = self.caused_life_gain(def) {
            return s;
        }
        if let Some(s) = self.first_tokens_as_copies(def) {
            return s;
        }
        match (&def.event, &def.action) {
            // --- Entering the battlefield (CR 614.1c).
            (E::EntersBattlefield(f), action) => {
                let subj = self.enters_subject(f);
                let it = "it";
                match action {
                    A::EnterTapped if subj != "~" && subj != "~it" => {
                        format!("{subj} enter tapped")
                    }
                    A::EnterTapped => format!("{subj} enters tapped"),
                    A::EnterUntapped if subj != "~" && subj != "~it" => {
                        format!("{subj} enter untapped")
                    }
                    A::EnterUntapped => format!("{subj} enters untapped"),
                    A::EnterAttacking => {
                        let n = self.noun_det(f, Det::A);
                        format!("if {n} would enter, instead it enters tapped and attacking")
                    }
                    // "Each other creature you control enters with a number of additional
                    // +1/+1 counters on it equal to ~'s toughness": counters in addition
                    // to those it would enter with (CR 614.1c).
                    A::EnterWithCounters(k, n)
                        if subj != "~"
                            && subj != "~it"
                            && !matches!(n, Value::Const(_))
                            && !matches!(f, Filter::Source) =>
                    {
                        let (c, w) = self.counted(n, &counter_name(k));
                        let one = format!(
                            "{subj} enters with {c} on {it}{}",
                            w.clone().unwrap_or_default()
                        );
                        let each = self.noun(f, Num::One);
                        let v = self.value(n);
                        let kind = counter_name(k);
                        format!(
                            "{{alt:{one}|each {each} enters with a number of additional {} on it equal to {v}}}",
                            plural(&kind)
                        )
                    }
                    A::EnterWithCounters(k, n) => {
                        let (c, w) = self.counted(n, &counter_name(k));
                        let one = format!(
                            "{subj} enters with {c} on {it}{}",
                            w.clone().unwrap_or_default()
                        );
                        // "~ enters with a +1/+1 counter on it for each land you control":
                        // one counter for each thing counted.
                        match w
                            .as_deref()
                            .and_then(|w| w.strip_prefix(", where X is the number of "))
                        {
                            Some(each) if c.starts_with("X ") && !one.contains('{') => {
                                let a = with_article(&counter_name(k));
                                format!(
                                    "{{alt:{one}|{subj} enters with {a} on {it} for each {each}}}"
                                )
                            }
                            _ => one,
                        }
                    }
                    // "~ escapes with a +1/+1 counter on it" (CR 702.138c).
                    A::AsEnters(e)
                        if matches!(e.as_ref(), Effect::If {
                        cond: Condition::CostPaid(c),
                        then,
                        otherwise,
                    } if c == "escape"
                        && matches!(otherwise.as_ref(), Effect::Noop)
                        && matches!(then.as_ref(), Effect::EnterWithCounters { .. })
                        && (subj == "~" || subj == "~it")) =>
                    {
                        let Effect::If { then, .. } = e.as_ref() else {
                            return self.gap("escapes with");
                        };
                        let Effect::EnterWithCounters { kind, n } = then.as_ref() else {
                            return self.gap("escapes with");
                        };
                        let (c, w) = self.counted(n, &counter_name(kind));
                        format!("~ escapes with {c} on {it}{}", w.unwrap_or_default())
                    }
                    A::AsEnters(e) => self.as_enters(&subj, e),
                    A::EnterAsCopy {
                        filter,
                        optional,
                        tapped,
                    } => {
                        // A copy of a permanent (CR 707.5): "any creature on the
                        // battlefield", "any creature on the battlefield with mana value 3
                        // or less", "a creature you control"; or of a card in another zone
                        // ("any land card in a graveyard", CR 707.2).
                        let noun = self.noun(filter, Num::One);
                        let elsewhere = filter
                            .zone()
                            .is_some_and(|z| z != crate::ability::ZoneKind::Battlefield);
                        let mut alts = vec![if elsewhere {
                            format!("any {noun}")
                        } else {
                            format!("any {noun} on the battlefield")
                        }];
                        if let Some((head, rest)) = noun.split_once(" with ") {
                            alts.push(format!("any {head} on the battlefield with {rest}"));
                        }
                        // "a creature card in a graveyard" (one is chosen either way).
                        if elsewhere {
                            alts.push(with_article(&noun));
                        }
                        if [
                            "you control",
                            "an opponent controls",
                            "your opponents control",
                        ]
                        .iter()
                        .any(|c| noun.contains(c))
                        {
                            alts.push(with_article(&noun));
                        }
                        let n = if alts.len() == 1 {
                            alts.remove(0)
                        } else {
                            format!("{{alt:{}}}", alts.join("|"))
                        };
                        let t = if *tapped { " tapped" } else { "" };
                        if *optional {
                            format!("you may have {subj} enter{t} as a copy of {n}")
                        } else {
                            format!("{subj} enters{t} as a copy of {n}")
                        }
                    }
                    // "~ enters under the control of an opponent of your choice": the player
                    // who would control it chooses (`replacement.rs`, CR 614.12a).
                    A::EnterUnderControl(PlayerRef::Each(f))
                        if matches!(f, PlayerFilter::Opponent | PlayerFilter::Any) =>
                    {
                        let who = if matches!(f, PlayerFilter::Opponent) {
                            "an opponent"
                        } else {
                            "a player"
                        };
                        format!("{subj} enters under the control of {who} of your choice")
                    }
                    A::EnterUnderControl(p) => {
                        let p = self.player(p, Case::Obj);
                        format!("{subj} enters under the control of {p}")
                    }
                    A::EnterTransformed => format!("{subj} enters transformed"),
                    A::MoveInstead(d) => {
                        let d = self.destination_phrase(d, false, false);
                        format!("if {subj} would enter, put it {d} instead")
                    }
                    A::Instead(e) => {
                        let e = self.effect(e);
                        format!("if {subj} would enter, {e} instead")
                    }
                    A::Also(e) => {
                        let e = self.effect(e);
                        format!("as {subj} enters, {e}")
                    }
                    A::Prevent => format!("{subj} can't enter the battlefield"),
                    other @ (A::AlsoFirst(_)
                    | A::PreventAmount(_)
                    | A::PreventPerSource(_)
                    | A::PreventPortion(_)
                    | A::Multiply(_)
                    | A::Add(_)
                    | A::PlusTokens { .. }
                    | A::TokensInstead { .. }
                    | A::TokensInsteadOf { .. }
                    | A::TokenCopiesInstead { .. }
                    | A::Subtract(_)
                    | A::Redirect(_)
                    | A::RedirectNext(..)
                    | A::Regenerate
                    | A::PreventAndThen(..)
                    | A::LifeFloor(_)
                    | A::ManaTypeInstead(_)
                    | A::ManaChange(_)
                    | A::RevealAndMoveInstead(_)
                    | A::Then(..)) => {
                        let then = self.replacement_then(other, "it");
                        format!("if {subj} would enter, {then}")
                    }
                }
            }
            (E::TurnedFaceUp, A::AsEnters(e)) => {
                let m = self.me();
                let e = self.effect(e);
                format!("as {m} is turned face up, {e}")
            }
            (E::Transforms, A::AsEnters(e)) => {
                let m = self.me();
                let e = self.effect(e);
                format!("as {m} transforms {{opt:into ~}}, {e}")
            }
            // --- Zone changes.
            (E::Dies(f), action) => {
                let subj = self.noun_det(f, Det::A);
                let then = self.replacement_then(action, "it");
                format!("if {subj} would die, {then}")
            }
            (E::ZoneChange { filter, from, to }, action) => {
                let dur = self.extra.event_duration.take();
                let dur_words = dur.as_deref().map(|d| format!(" {d}")).unwrap_or_default();
                // "If a card would be put into your graveyard": a card goes only to its
                // owner's graveyard (CR 400.3).
                let own_graveyard = match filter {
                    Filter::And(v)
                        if from.is_none()
                            && *to == Some(ZoneKind::Graveyard)
                            && v.iter()
                                .any(|x| matches!(x, Filter::OwnedBy(PlayerRel::You))) =>
                    {
                        let rest: Vec<Filter> = v
                            .iter()
                            .filter(|x| !matches!(x, Filter::OwnedBy(PlayerRel::You)))
                            .cloned()
                            .collect();
                        Some(self.noun_det(&Filter::and(rest), Det::A))
                    }
                    _ => None,
                };
                let subj = self.noun_det(filter, Det::A);
                let (subj, dur_words) = match own_graveyard {
                    Some(n) => (
                        format!(
                            "{{alt:{subj} would be put {{alt:into a graveyard|into its owner's graveyard}} {{opt:from anywhere}}{dur_words}|{n} would be put into your graveyard {{opt:from anywhere}}{dur_words}}}"
                        ),
                        None,
                    ),
                    None => (subj, Some(dur_words)),
                };
                if let Some(dw) = dur_words {
                    if !dw.is_empty() {
                        let where_ = match (from, to) {
                            (None, Some(ZoneKind::Graveyard)) => format!(
                                "be put {{alt:into a graveyard|into its owner's graveyard}} {{opt:from anywhere}}{dw}"
                            ),
                            (None, Some(t)) => format!(
                                "be put into {} {{opt:from anywhere}}{dw}",
                                self.zone_any(*t)
                            ),
                            _ => String::new(),
                        };
                        let then = self.replacement_then(action, "it");
                        return format!("if {subj} would {where_}, {then}");
                    }
                } else {
                    let then = self.replacement_then(action, "it");
                    return format!("if {subj}, {then}");
                }
                let where_ = match (from, to) {
                    (Some(ZoneKind::Battlefield), Some(ZoneKind::Graveyard)) => "die".to_string(),
                    (Some(f), Some(t)) => format!(
                        "be put into {} from {}",
                        self.zone_any(*t),
                        self.zone_src(*f)
                    ),
                    // A card is put into its owner's graveyard (CR 400.3); a zone change
                    // with no origin is one from anywhere.
                    (None, Some(ZoneKind::Graveyard)) => {
                        "be put {alt:into a graveyard|into its owner's graveyard} {opt:from anywhere}"
                            .to_string()
                    }
                    (None, Some(t)) => {
                        format!("be put into {} {{opt:from anywhere}}", self.zone_any(*t))
                    }
                    (Some(f), None) => format!("leave {}", self.zone_src(*f)),
                    (None, None) => "change zones".into(),
                };
                let then = match action {
                    // "If ~ would leave the battlefield, exile it instead of putting it
                    // anywhere else": wherever it would go, it's exiled (CR 614.1a).
                    A::MoveInstead(d)
                        if from.is_some()
                            && to.is_none()
                            && d.zone == ZoneKind::Exile
                            && d.with_counters.is_empty() =>
                    {
                        "exile it {alt:instead|instead of putting it anywhere else}".to_string()
                    }
                    // "reveal ~ and shuffle it into its owner's library instead": the
                    // object itself is revealed, named again in the instruction.
                    A::RevealAndMoveInstead(d) if matches!(filter, Filter::Source) => {
                        let me = self.me();
                        let t = self.replacement_then(&A::MoveInstead(d.clone()), "it");
                        format!("reveal {me} and {t}")
                    }
                    _ => self.replacement_then(action, "it"),
                };
                format!("if {subj} would {where_}, {then}")
            }
            (E::Destroy(f), action) => {
                let subj = self.noun_det(f, Det::A);
                match action {
                    // "If ~ would be destroyed, regenerate it." (CR 701.19a: the
                    // regeneration replaces the destruction).
                    A::Regenerate => {
                        format!(
                            "{{alt:if {subj} would be destroyed, regenerate it|regenerate {subj}}}"
                        )
                    }
                    other => {
                        let then = self.replacement_then(other, "it");
                        format!("if {subj} would be destroyed, {then}")
                    }
                }
            }
            // --- Damage (CR 615 prevention, 614.1a replacement).
            (
                E::Damage {
                    source,
                    to_players,
                    to_objects,
                    combat_only,
                },
                action,
            ) => {
                let s = self.damage_replacement(
                    source,
                    to_players,
                    to_objects,
                    *combat_only,
                    false,
                    action,
                );
                // "All combat damage that would be dealt to you by unblocked creatures is
                // dealt to ~ instead": the same redirection of each such damage event.
                if let (A::Redirect(sel), true, Some(PlayerFilter::You), None) =
                    (action, *combat_only, to_players, to_objects)
                {
                    let unblocked = matches!(source, Filter::And(v) if v.len() == 2
                        && v.iter().any(|x| matches!(x, Filter::Unblocked))
                        && v.iter().any(|x| matches!(x, Filter::Type(CardType::Creature))));
                    if unblocked {
                        let t = self.sel(sel, Case::Obj);
                        return format!("{{alt:{s}|all combat damage that would be dealt to you by unblocked creatures is dealt to {t} instead}}");
                    }
                }
                s
            }
            (
                E::NoncombatDamage {
                    source,
                    to_players,
                    to_objects,
                },
                action,
            ) => self.damage_replacement(source, to_players, to_objects, false, true, action),
            // --- Players.
            (E::Draw(p), action) => {
                // "If you would draw a card except the first one you draw in each of your
                // draw steps".
                let (p, except) = match p {
                    PlayerFilter::And(v)
                        if v.iter().any(|x| matches!(x, PlayerFilter::Not(f) if matches!(f.as_ref(), PlayerFilter::FirstDrawInDrawStep))) =>
                    {
                        let rest: Vec<PlayerFilter> = v
                            .iter()
                            .filter(|x| !matches!(x, PlayerFilter::Not(f) if matches!(f.as_ref(), PlayerFilter::FirstDrawInDrawStep)))
                            .cloned()
                            .collect();
                        let rest = match rest.as_slice() {
                            [one] => one.clone(),
                            _ => PlayerFilter::And(rest),
                        };
                        (rest, true)
                    }
                    other => (other.clone(), false),
                };
                let w = self.player_filter_subject(&p);
                let w = match w.as_str() {
                    "players" => "a player".into(),
                    "your opponents" if except => "an opponent".into(),
                    _ => w,
                };
                // The draw doesn't happen (CR 614.6): "that player skips that draw
                // instead", "that player skips that draw and you draw a card instead".
                let then = match action {
                    ReplacementAction::Instead(e)
                        if matches!(e.as_ref(), Effect::Noop) && w != "you" =>
                    {
                        "that player skips that draw instead".to_string()
                    }
                    ReplacementAction::Instead(_) if w != "you" => {
                        let t = self.replacement_then(action, "");
                        format!("{{opt:that player skips that draw and}} {t}")
                    }
                    // "If you would draw a card, you may skip that draw instead."
                    ReplacementAction::Instead(e) if matches!(e.as_ref(), Effect::Noop) => {
                        "skip that draw instead".to_string()
                    }
                    _ => self.replacement_then(action, ""),
                };
                // "If you would draw a card, you may put a study counter on ~ instead" /
                // "... you may instead choose land or nonland and ...": the player whose
                // draw it is chooses whether to apply it (CR 614.1, 616.1).
                let then = match then.strip_suffix(" instead") {
                    Some(body) if def.optional && w == "you" && !then.contains(" may ") => {
                        format!("{{alt:you may {then}|you may instead {body}}}")
                    }
                    _ => then,
                };
                let except = if !except {
                    String::new()
                } else if w == "you" {
                    " except the first one you draw in each of your draw steps".into()
                } else {
                    " except the first one they draw in each of their draw steps".into()
                };
                format!("if {w} would draw a card{except}, {then}")
            }
            // Keyword actions (CR 701): "If an opponent would mill one or more cards, they
            // mill twice that many cards instead.", "If you would proliferate, ...", "If a
            // creature you control would explore, ...".
            (E::Action { kind, who, objects }, action) => {
                use crate::ability::ReplaceableAction as K;
                let (verb, counted) = match kind {
                    K::Mill => ("mill", Some("one or more cards")),
                    K::Scry => ("scry", Some("a number of cards")),
                    K::Proliferate => ("proliferate", None),
                    K::Explore => ("explore", None),
                    K::Connive => ("connive", None),
                    K::Learn => ("learn", None),
                    K::Planeswalk => ("planeswalk", None),
                };
                let w = match objects {
                    Some(f) => self.noun_det(f, Det::A),
                    None => {
                        let w = self.player_filter_subject(who);
                        match w.as_str() {
                            "players" => "a player".into(),
                            "your opponents" => "an opponent".into(),
                            _ => w,
                        }
                    }
                };
                let they = if w == "you" { "you" } else { "they" };
                let then = match (action, counted) {
                    (A::Multiply(k), Some(_)) => {
                        let k = match k {
                            2 => "twice".to_string(),
                            3 => "three times".to_string(),
                            k => format!("{k} times"),
                        };
                        format!("{they} {verb} {k} that many cards instead")
                    }
                    (A::Add(v), Some(_)) => {
                        let v = self.value(v);
                        format!("{they} {verb} that many cards plus {v} instead")
                    }
                    (other, _) => self.replacement_then(other, ""),
                };
                let what = counted.map(|c| format!(" {c}")).unwrap_or_default();
                format!("if {w} would {verb}{what}, {then}")
            }
            (E::DrawCards { who, min }, action) => {
                let w = self.player_filter_subject(who);
                let then = self.replacement_then(action, "");
                format!(
                    "if {w} would draw {} or more cards, {then}",
                    number_word(*min as i32)
                )
            }
            (E::GainLife(p), action) => {
                let w = self.player_filter_subject(p);
                let w = if w == "players" { "a player".into() } else { w };
                let they = if w == "you" { "you" } else { "that player" };
                let then = match action {
                    A::Multiply(2) => format!("{they} gain twice that much life instead"),
                    A::Add(v) => {
                        let v = self.value(v);
                        format!("{they} gain that much life plus {v} instead")
                    }
                    A::Prevent if w == "you" => "you gain no life instead".into(),
                    A::Prevent => "{alt:they|that player} gain no life instead".into(),
                    other => self.replacement_then(other, ""),
                };
                format!("if {w} would gain life, {then}")
            }
            (E::LoseLife(p), action) => {
                let w = self.player_filter_subject(p);
                let w = if w == "players" { "a player".into() } else { w };
                let they = if w == "you" { "you" } else { "that player" };
                let then = match action {
                    A::Multiply(2) => format!("{they} lose twice that much life instead"),
                    A::Add(v) => {
                        let v = self.value(v);
                        format!("{they} lose that much life plus {v} instead")
                    }
                    other => self.replacement_then(other, ""),
                };
                format!("if {w} would lose life, {then}")
            }
            // "Damage doesn't cause you to lose life." (CR 120.3a)
            (E::LifeLossFromDamage(p), A::Prevent) => {
                let w = self.player_filter_subject(p);
                format!("damage doesn't cause {w} to lose life")
            }
            (E::LifeLossFromDamage(p), A::LifeFloor(v)) => {
                let w = self.player_filter_subject(p);
                let v = self.value(v);
                format!("damage that would reduce {} life total to less than {v} reduces it to {v} instead", nouns::possessive(&w))
            }
            // "Creatures your opponents control can't have +1/+1 counters put on them."
            (
                E::PutCounters {
                    on_objects: Some(f),
                    on_players: None,
                    kind,
                },
                A::Prevent,
            ) => {
                let k = match kind {
                    Some(k) => plural(&counter_name(k)),
                    None => "counters".into(),
                };
                // "~ can't have counters put on it." (Tatterkite)
                if matches!(f, Filter::Source) {
                    let m = self.me();
                    return format!("{m} can't have {k} put on it");
                }
                let subj = self.affected_subject(f);
                format!("{subj} can't have {k} put on them")
            }
            // "If you would get one or more {E}, you get that many plus one {E} instead."
            // (energy counters a player gets, CR 107.14, 122.1)
            (
                E::PutCounters {
                    on_objects: None,
                    on_players: Some(PlayerFilter::You),
                    kind: Some(k),
                },
                action @ (A::Multiply(2) | A::Add(Value::Const(1))),
            ) if k == "energy" => {
                let then = match action {
                    A::Multiply(2) => "twice that many {E}",
                    _ => "that many plus one {E}",
                };
                format!("if you would get one or more {{E}}, you get {then} instead")
            }
            (
                E::PutCounters {
                    on_objects,
                    on_players,
                    kind,
                },
                action,
            ) => {
                let k = match kind {
                    Some(k) => counter_name(k),
                    None => "counter".into(),
                };
                let mut on = Vec::new();
                if let Some(o) = on_objects {
                    on.push(self.noun_det(o, Det::A));
                }
                if let Some(p) = on_players {
                    on.push(self.player_filter_object(p));
                }
                let on = join_list(&on, "or");
                // Counters of any kind: "twice that many of each of those kinds of
                // counters".
                let many = if kind.is_none() {
                    "{alt:of each of those kinds of counters|counters}".to_string()
                } else {
                    plural(&k)
                };
                let then = match action {
                    A::Multiply(2) => {
                        format!("twice that many {many} are put on it instead")
                    }
                    A::Add(v) => {
                        let v = match v {
                            Value::Const(1) => "one".to_string(),
                            other => self.value(other),
                        };
                        format!("that many plus {v} {many} are put on it instead")
                    }
                    A::Prevent => "they aren't put on it instead".into(),
                    other => self.replacement_then(other, "it"),
                };
                format!("if one or more {} would be put on {on}, {then}", plural(&k))
            }
            // The event is any counters a matching player puts, on a permanent or on a
            // player (CR 122.6a).
            (E::PutCountersBy { by, kind }, action) => {
                let w = self.rel_subject(*by);
                let (k, each) = match kind {
                    Some(k) => (plural(&counter_name(k)), plural(&counter_name(k))),
                    None => (
                        "counters".to_string(),
                        "{alt:of each of those kinds of counters|counters}".to_string(),
                    ),
                };
                let they = if w == "you" {
                    "you".to_string()
                } else {
                    "they".to_string()
                };
                let on = "on {alt:that permanent or player|it}";
                let then = match action {
                    A::Multiply(2) => {
                        format!("{{opt:{they}}} put twice that many {each} {on} instead")
                    }
                    A::Multiply(3) => {
                        format!("{{opt:{they}}} put three times that many {each} {on} instead")
                    }
                    A::Add(v) => {
                        let v = match v {
                            Value::Const(1) => "one".to_string(),
                            other => self.value(other),
                        };
                        format!("{{opt:{they}}} put that many plus {v} {each} {on} instead")
                    }
                    // Half rounded down remains when half rounded up is taken away (see
                    // `r122_counters_put_by.rs`).
                    A::Subtract(Value::Div(a, 2, up))
                        if matches!(a.as_ref(), Value::EventAmount) =>
                    {
                        let r = if *up { "down" } else { "up" };
                        format!("{they} put half that many {each} {on} instead, rounded {r}")
                    }
                    other => self.replacement_then(other, "it"),
                };
                format!("if {w} would put one or more {k} on a permanent or player, {then}")
            }
            (E::CreateTokens(p), action) => {
                let w = self.player_filter_subject(p);
                let w = if w == "players" { "a player".into() } else { w };
                let poss = nouns::possessive(&w);
                match action {
                    // Current Oracle wording says what's created, older wording what an
                    // effect creates; tokens created under any player's control need no
                    // "under ... control".
                    A::Multiply(2) => {
                        let c = if w == "a player" {
                            String::new()
                        } else {
                            format!(" under {poss} control")
                        };
                        format!(
                            "if {{alt:one or more tokens would be created{c}, twice that many of those tokens are created|an effect would create one or more tokens{c}, it creates twice that many of those tokens}} instead"
                        )
                    }
                    A::PlusTokens { spec, count } => {
                        let (d, tail) = self.token_desc(spec);
                        let plus = match count {
                            // "those tokens plus a Food token".
                            Value::Const(1) => with_article(&format!("{d} token")),
                            Value::EventAmount => format!("that many {d} tokens"),
                            other => format!("{} {d} tokens", self.value(other)),
                        };
                        format!("if one or more tokens would be created under {poss} control, those tokens plus {plus}{tail} are created instead")
                    }
                    other => {
                        let then = self.replacement_then(other, "");
                        // Whoever's control a token is created under creates it (CR 111.2).
                        format!("if {{alt:{w} would create one or more tokens|one or more tokens would be created under {poss} control}}, {then}")
                    }
                }
            }
            (E::CreateTokensMatching { who, tokens }, action) => {
                let w = self.player_filter_subject(who);
                let t = self.noun(tokens, Num::Many);
                if let (
                    PlayerFilter::You,
                    Filter::Subtype(sub),
                    A::PlusTokens {
                        spec,
                        count: Value::EventAmount,
                    },
                ) = (who, tokens, action)
                {
                    // "If you would create a Food token, instead create a Food token and a
                    // Treasure token." (Bilbo, Fellow Conspirator).
                    let (d, tail) = self.token_desc(spec);
                    return format!(
                        "if you would create a {sub} token, instead create a {sub} token and {} token{tail}",
                        with_article(&d)
                    );
                }
                // "If you would create one or more Treasure tokens, instead create those
                // tokens plus an additional Treasure token." (Xorn)
                if let (
                    PlayerFilter::You,
                    A::PlusTokens {
                        spec,
                        count: Value::Const(1),
                    },
                ) = (who, action)
                {
                    let (d, tail) = self.token_desc(spec);
                    if t.trim_end_matches(" tokens") == d {
                        return format!(
                            "if you would create one or more {d} tokens, instead create those tokens plus an additional {d} token{tail}"
                        );
                    }
                }
                let then = match action {
                    A::Multiply(2) => {
                        "twice that many of those tokens are created instead".to_string()
                    }
                    other => self.replacement_then(other, ""),
                };
                format!(
                    "if one or more {t} would be created under {} control, {then}",
                    nouns::possessive(&w)
                )
            }
            (E::LoseGame(p), action) => {
                let w = self.player_filter_subject(p);
                let then = self.replacement_then(action, "");
                format!("if {w} would lose the game, {then}")
            }
            (E::SkipStep { step, whose }, A::Prevent) => {
                let s = match step {
                    StepKind::Untap => "untap step",
                    StepKind::Upkeep => "upkeep step",
                    StepKind::Draw => "draw step",
                    StepKind::Main => "main phase",
                    StepKind::Combat => "combat phase",
                    StepKind::End => "end step",
                    StepKind::Turn => "turn",
                };
                let p = self.rel_possessive(*whose, Num::One);
                if matches!(whose, PlayerRel::Any) {
                    // "Players skip their upkeep steps": each player skips their own.
                    format!("{{alt:skip {p} {s}|players skip their {s}s}}")
                } else {
                    format!("skip {p} {s}")
                }
            }
            (E::ProduceMana(f), action) => {
                // "If you tap a permanent for mana": only its controller can (CR 602.2).
                let n = match self.yours_tapped(f) {
                    Some(y) => {
                        let a = self.noun_det(f, Det::A);
                        format!("{{alt:{a} is tapped|you tap {y}}}")
                    }
                    None => format!("{} is tapped", self.noun_det(f, Det::A)),
                };
                // "If a land is tapped for two or more mana, it produces {C} instead of
                // any other type and amount."
                // The amount is part of the event: "tapped for two or more mana".
                if let A::ManaChange(c) = action {
                    let s = self.mana_change(c);
                    return format!("if {n} for {s}");
                }
                let then = match action {
                    A::Multiply(2) => "it produces twice as much of that mana instead".to_string(),
                    A::Multiply(3) => {
                        "it produces three times as much of that mana instead".to_string()
                    }
                    // CR 107.4c: {C} is one colorless mana.
                    A::ManaTypeInstead(crate::mana::ManaType::C) => {
                        "it produces {alt:{C}|colorless mana} instead of any other type".into()
                    }
                    A::ManaTypeInstead(t) => {
                        format!("it produces {} instead of any other type", mana_symbol(*t))
                    }
                    A::Also(e) => {
                        let e = self.effect(e);
                        format!("{e} in addition")
                    }
                    other => self.replacement_then(other, "it"),
                };
                format!("if {n} for mana, {then}")
            }
            (E::UntapDuringUntapStep(f), A::Prevent) => {
                let s = self.affected_subject(f);
                format!("{s} doesn't untap during its controller's untap step")
            }
            (E::Countered { what, by }, action) => self.countered_replacement(what, by, action),
            (E::CopySpell(who), action) => self.copy_spell_replacement(who, action),
            (E::DamageCausedByTargeting(f), A::Prevent) => {
                self.targeting_damage_prevention(f, &Duration::Permanent)
            }
            (E::Discard(p, f), action) => {
                let w = self.player_filter_subject(p);
                let n = self.noun_det(f, Det::A);
                let then = self.replacement_then(action, "it");
                format!("if {w} would discard {n}, {then}")
            }
            (E::Mill(p), action) => {
                let w = self.player_filter_subject(p);
                let then = self.replacement_then(action, "");
                format!("if {w} would mill one or more cards, {then}")
            }
            (E::Search(p), action) => {
                let w = self.player_filter_subject(p);
                let then = self.replacement_then(action, "");
                format!("if {w} would search a library, {then}")
            }
            // "If an effect would put one or more counters on a permanent you control, it
            // puts twice that many of those counters on that permanent instead."
            (
                E::PutCountersMatching {
                    on_objects,
                    on_players,
                    kind,
                    by,
                    effect_only,
                },
                action @ (A::Multiply(_) | A::Add(_)),
            ) => self.counters_matching_replacement(
                on_objects.as_ref(),
                on_players.as_ref(),
                kind.as_ref(),
                *by,
                *effect_only,
                action,
            ),
            (event, action) => match self.replacement_named(def) {
                Some(s) => s,
                None => self.gap(format!(
                    "replacement {:?} / {:?}",
                    std::mem::discriminant(event),
                    std::mem::discriminant(action)
                )),
            },
        }
    }

    /// The subject of an "enters" replacement: "~", "creatures your opponents control".
    fn enters_subject(&mut self, f: &Filter) -> String {
        match f {
            Filter::Source => self.me(),
            // "When you cast ~, ... ~ enters with ...": the spell that triggered it is the
            // object itself.
            Filter::In(s) if matches!(s.as_ref(), Sel::TriggerSpell) && self.trigger_is_self => {
                "~it".into()
            }
            // "Creatures and nonbasic lands your opponents control enter tapped.": the
            // controller said once for both kinds.
            Filter::And(v) if matches!(v.as_slice(), [Filter::Or(alts), Filter::ControlledBy(_)] if alts.len() == 2) =>
            {
                let old = self.noun_det(f, Det::Plural);
                let (Filter::Or(alts), ctl) = (&v[0], &v[1]) else {
                    return old;
                };
                let a = self.noun(&alts[0], Num::Many);
                let b = self.noun(&alts[1], Num::Many);
                let full_b = self.noun(&Filter::And(vec![alts[1].clone(), ctl.clone()]), Num::Many);
                match full_b.strip_prefix(&b) {
                    Some(c) if !c.is_empty() && !format!("{a}{b}{c}").contains('{') => {
                        format!("{{alt:{old}|{a} and {b}{c}}}")
                    }
                    _ => old,
                }
            }
            other => self.noun_det(other, Det::Plural),
        }
    }

    fn as_enters(&mut self, subj: &str, e: &Effect) -> String {
        // "~ enters with your choice of a reach counter or a vigilance counter on it."
        if let Effect::ChooseOne {
            who: PlayerRef::You,
            options,
        } = e
        {
            let one = |x: &Effect| match x {
                Effect::EnterWithCounters {
                    kind,
                    n: Value::Const(1),
                } => Some(kind.to_string()),
                _ => None,
            };
            let singles: Option<Vec<String>> = options.iter().map(|(_, x)| one(x)).collect();
            if let Some(kinds) = singles.filter(|k| k.len() >= 2) {
                let full: Vec<String> = kinds
                    .iter()
                    .map(|k| with_article(&counter_name(k)))
                    .collect();
                let short: Vec<String> = kinds.iter().map(|k| k.to_string()).collect();
                let short = with_article(&format!("{} counter", join_list(&short, "or")));
                return format!(
                    "{subj} enters with your choice of {{alt:{}|{short}}} on it",
                    join_list(&full, "or")
                );
            }
            // "your choice of two different counters on it from among menace, deathtouch,
            // and lifelink": every pair of different kinds.
            let pairs: Option<Vec<(String, String)>> = options
                .iter()
                .map(|(_, x)| match x {
                    Effect::Seq(v) if v.len() == 2 => {
                        Some((one(&v[0])?, one(&v[1])?)).filter(|(a, b)| a != b)
                    }
                    _ => None,
                })
                .collect();
            if let Some(pairs) = pairs {
                let mut kinds: Vec<String> = Vec::new();
                for (a, b) in &pairs {
                    for k in [a, b] {
                        if !kinds.contains(k) {
                            kinds.push(k.clone());
                        }
                    }
                }
                let n = kinds.len();
                let all_pairs = pairs.len() == n * (n - 1) / 2
                    && kinds.iter().enumerate().all(|(i, a)| {
                        kinds[i + 1..].iter().all(|b| {
                            pairs
                                .iter()
                                .any(|(x, y)| (x == a && y == b) || (x == b && y == a))
                        })
                    });
                if all_pairs && n >= 3 {
                    return format!(
                        "{subj} enters with your choice of two different counters on it from among {}",
                        join_list(&kinds, "and")
                    );
                }
            }
        }
        // "As ~ enters, remove all counters from all permanents. ~ enters with a +1/+1
        // counter on it for each counter removed this way": the number of counters there
        // were, remembered before they're removed.
        if let Effect::Seq(v) = e {
            if let [Effect::StoreValue {
                var,
                value: Value::CountersOn(s1, k1),
            }, rm @ Effect::RemoveCounters {
                what,
                kind,
                n: Value::CountersOn(s2, k2),
            }, Effect::EnterWithCounters {
                kind: entering,
                n: Value::Var(x),
            }] = v.as_slice()
            {
                let same = format!("{s1:?}") == format!("{what:?}")
                    && format!("{s1:?}") == format!("{s2:?}")
                    && k1 == kind
                    && k1 == k2;
                if same && x == var {
                    let r = self.effect(rm);
                    let removed = match kind {
                        Some(k) => plural(&counter_name(k)),
                        None => "counters".into(),
                    };
                    let me = self.me();
                    let c = plural(&counter_name(entering));
                    return format!(
                        "as {me} enters, {r}. {me} enters with X {c} on it, where X is the number of {removed} removed this way"
                    );
                }
            }
        }
        match e {
            // CR 702.138c: "~ escapes with [counters]" means "If this permanent escaped, it
            // enters with [those counters]" (it escaped if its escape cost was paid).
            Effect::If {
                cond: Condition::CostPaid(name),
                then,
                otherwise,
            } if name == "escape"
                && matches!(otherwise.as_ref(), Effect::Noop)
                && matches!(then.as_ref(), Effect::EnterWithCounters { .. }) =>
            {
                let Effect::EnterWithCounters { kind, n } = then.as_ref() else {
                    return self.gap("escapes with");
                };
                let (c, w) = self.counted(n, &counter_name(kind));
                format!("{subj} escapes with {c} on it{}", w.unwrap_or_default())
            }
            // CR 307.5a: "If you cast it any time a sorcery couldn't have been cast, the
            // controller of the permanent it becomes sacrifices it at the beginning of the
            // next cleanup step."
            Effect::If {
                cond: Condition::Custom(c),
                then,
                otherwise,
            } if c
                == crate::oracle::patterns::r307_sorcery_timing::CAST_BY_OWN_FLASH_AT_INSTANT_TIMING
                && matches!(otherwise.as_ref(), Effect::Noop)
                && matches!(then.as_ref(), Effect::OnEntry(x)
                    if matches!(x.as_ref(), Effect::AtNext { step: TriggerStep::Cleanup, effect }
                        if matches!(effect.as_ref(), Effect::SacrificeObjects { what: Sel::This }))) =>
            {
                "if you cast it any time a sorcery couldn't have been cast, the controller of \
                 the permanent it becomes sacrifices it at the beginning of the next cleanup step"
                    .into()
            }
            Effect::If {
                cond,
                then,
                otherwise,
            } if matches!(then.as_ref(), Effect::Noop)
                && !matches!(otherwise.as_ref(), Effect::Noop) =>
            {
                let t = self.as_enters_vp(otherwise);
                let c = self.condition(cond);
                format!("{subj} {t} unless {c}")
            }
            Effect::If {
                cond,
                then,
                otherwise,
            } if matches!(otherwise.as_ref(), Effect::Noop)
                && !matches!(cond, Condition::Not(_))
                && !mentions_entry_modification(then) =>
            {
                // "If it's neither day nor night, it becomes day as ~ enters."
                let c = self.condition(cond);
                let s = self.effect(then);
                format!("if {c}, {s} as {subj} enters")
            }
            Effect::If {
                cond,
                then,
                otherwise,
            } if matches!(otherwise.as_ref(), Effect::Noop) => {
                let t = self.as_enters_vp(then);
                match cond {
                    Condition::Not(inner) => {
                        let c = self.condition(inner);
                        format!("{subj} {t} unless {c}")
                    }
                    other => {
                        // "If this spell was kicked, it enters with ...": the condition
                        // comes first, so the object is named there.
                        let was_self = subj == "~";
                        if was_self {
                            self.self_salient = false;
                        }
                        let c = self.condition(other);
                        let subj = if was_self {
                            self.me()
                        } else {
                            subj.to_string()
                        };
                        format!("if {c}, {subj} {t}")
                    }
                }
            }
            Effect::EnterTapped | Effect::EnterWithCounters { .. } | Effect::EnterPrepared => {
                let t = self.as_enters_vp(e);
                format!("{subj} {t}")
            }
            Effect::Seq(v)
                if v.iter()
                    .filter(|x| matches!(x, Effect::EnterWithCounters { .. }))
                    .count()
                    > 1
                    && v.iter()
                        .all(|x| matches!(x, Effect::EnterWithCounters { .. })) =>
            {
                let t = self.as_enters_vp(e);
                format!("{subj} {t}")
            }
            Effect::Seq(v)
                if v.iter().all(|x| {
                    matches!(x, Effect::EnterTapped | Effect::EnterWithCounters { .. })
                }) =>
            {
                let parts: Vec<String> = v.iter().map(|x| self.as_enters_vp(x)).collect();
                format!("{subj} {}", join_list(&parts, "and"))
            }
            // "As ~ enters, exile an instant or sorcery card from your graveyard": the
            // entering object is never among the cards it exiles as it enters (Sutured
            // Ghoul's ruling), which the choice says (`Filter::Other`).
            Effect::Exile {
                what:
                    Sel::Choose {
                        chooser,
                        filter: Filter::And(v),
                        count,
                        up_to,
                        store,
                    },
                face_down,
                link,
            } if v.iter().any(|x| matches!(x, Filter::Other))
                && v.iter()
                    .any(|x| matches!(x, Filter::InZone(ZoneKind::Graveyard))) =>
            {
                let e2 = Effect::Exile {
                    what: Sel::Choose {
                        chooser: chooser.clone(),
                        filter: Filter::and(
                            v.iter()
                                .filter(|x| !matches!(x, Filter::Other))
                                .cloned()
                                .collect(),
                        ),
                        count: count.clone(),
                        up_to: *up_to,
                        store: *store,
                    },
                    face_down: *face_down,
                    link: *link,
                };
                let s = self.effect(&e2);
                let subj = if subj == "~" { "~it" } else { subj };
                format!("as {subj} enters, {s}")
            }
            other => {
                let s = self.effect(other);
                // "~ enters tapped. As it enters, choose a color.": the object itself is
                // named again by "it" when another ability on the line named it.
                let subj = if subj == "~" { "~it" } else { subj };
                format!("as {subj} enters, {s}")
            }
        }
    }

    /// "enters tapped", "enters with two +1/+1 counters on it".
    fn as_enters_vp(&mut self, e: &Effect) -> String {
        match e {
            Effect::EnterTapped => "enters tapped".into(),
            Effect::EnterPrepared => "enters prepared".into(),
            Effect::EnterWithCounters { kind, n } => {
                let (c, w) = self.counted(n, &counter_name(kind));
                format!("enters with {c} on it{}", w.unwrap_or_default())
            }
            // "it enters with two +1/+1 counters on it and with haste": the keywords it
            // has from the moment it enters.
            Effect::OnEntry(inner)
                if matches!(inner.as_ref(), Effect::Modify { what: Sel::This, mods, duration: Duration::Permanent }
                    if !mods.is_empty() && mods.iter().all(|m| matches!(m, Modification::AddKeyword(_) | Modification::AddAbility(_)))) =>
            {
                let Effect::Modify { mods, .. } = inner.as_ref() else {
                    return self.gap("enters with keywords");
                };
                // ... "and with "Whenever ~ deals damage, you gain that much life."".
                let k: Vec<String> = mods
                    .iter()
                    .filter_map(|m| match m {
                        Modification::AddKeyword(k) => Some(self.keyword_lower(k)),
                        Modification::AddAbility(a) => {
                            let s = self.nested_ability(a);
                            Some(format!("\"{s}\""))
                        }
                        _ => None,
                    })
                    .collect();
                format!("enters with {}", join_list(&k, "and"))
            }
            Effect::Seq(v) => {
                // "enters with two +1/+1 counters and a lifelink counter on it": the
                // counters it enters with, one list.
                let mut parts: Vec<String> = Vec::new();
                let mut counters: Vec<String> = Vec::new();
                for x in v {
                    if !counters.is_empty() && !matches!(x, Effect::EnterWithCounters { .. }) {
                        let c = join_list(&std::mem::take(&mut counters), "and");
                        parts.push(format!("enters with {c} on it"));
                    }
                    if let Effect::EnterWithCounters { kind, n } = x {
                        let (c, w) = self.counted(n, &counter_name(kind));
                        match w {
                            None => counters.push(c),
                            Some(w) => parts.push(format!("enters with {c} on it{w}")),
                        }
                        continue;
                    }
                    parts.push(self.as_enters_vp(x));
                }
                if !counters.is_empty() {
                    let c = join_list(&counters, "and");
                    parts.push(format!("enters with {c} on it"));
                }
                // "enters with two +1/+1 counters on it and with haste": one verb.
                for i in (1..parts.len()).rev() {
                    if parts[i].starts_with("enters with ") && parts[i - 1].starts_with("enters ") {
                        parts[i] = parts[i]["enters ".len()..].to_string();
                    }
                }
                join_list(&parts, "and")
            }
            other => {
                let s = self.effect(other);
                format!("enters and {s}")
            }
        }
    }

    /// "exile it instead", "prevent that damage", ...
    pub(crate) fn replacement_then(&mut self, a: &ReplacementAction, it: &str) -> String {
        use ReplacementAction as A;
        let it = if it.is_empty() { "it" } else { it };
        match a {
            A::MoveInstead(d) => {
                if d.zone == ZoneKind::Exile {
                    // "exile it with a void counter on it instead".
                    let mut w = String::new();
                    for (k, n) in &d.with_counters {
                        let (c, _) = self.counted(n, &counter_name(k));
                        w.push_str(&format!(" with {c} on it"));
                    }
                    return format!("exile {it}{w} instead");
                }
                if d.zone == ZoneKind::Library && d.position == LibraryPosition::Shuffled {
                    return format!("shuffle {it} into its owner's library instead");
                }
                let dest = self.destination_phrase(d, false, false);
                let verb = if d.zone == ZoneKind::Hand {
                    "return"
                } else {
                    "put"
                };
                format!("{verb} {it} {dest} instead")
            }
            // "reveal that card and put it on top of your library instead" (CR 701.20a).
            A::RevealAndMoveInstead(d) => {
                let then = self.replacement_then(&A::MoveInstead(d.clone()), it);
                format!("reveal {it} and {then}")
            }
            A::Instead(e) => {
                let e = self.effect(e);
                format!("{e} instead")
            }
            A::Also(e) => {
                let e = self.effect(e);
                format!("{e} as well")
            }
            A::AlsoFirst(e) => {
                let e = self.effect(e);
                format!("first {e}")
            }
            A::Then(inner, e) => {
                let first = self.replacement_then(inner, it);
                let then = match e.as_ref() {
                    Effect::Reflexive { body } => {
                        let b = self.effect(&body.effect);
                        format!("When you do, {b}")
                    }
                    other => capitalize(&self.effect(other)),
                };
                format!("{first}. {then}")
            }
            A::Prevent => "prevent that event".into(),
            A::PreventAmount(v) | A::PreventPortion(v) | A::PreventPerSource(v) => {
                let v = self.value(v);
                format!("prevent {v} of that damage")
            }
            A::Multiply(2) => "it's doubled instead".into(),
            A::Multiply(n) => format!("it's multiplied by {n} instead"),
            A::Add(v) => {
                let v = self.value(v);
                format!("that much plus {v} instead")
            }
            A::Subtract(v) => {
                let v = self.value(v);
                format!("that much minus {v} instead")
            }
            A::Regenerate => format!("regenerate {it}"),
            A::PlusTokens { spec, count } => {
                let (d, tail) = self.token_desc(spec);
                let c = match count {
                    Value::EventAmount => "that many".to_string(),
                    Value::Const(1) => with_article(&d),
                    other => self.value(other),
                };
                let tokens = if matches!(count, Value::Const(1)) {
                    format!("{c} token{tail}")
                } else {
                    format!("{c} {d} tokens{tail}")
                };
                format!("those tokens plus {tokens} are created instead")
            }
            A::TokensInstead { spec } => {
                let (d, tail) = self.token_desc(spec);
                format!("that many {d} tokens{tail} are created instead")
            }
            A::TokensInsteadOf { specs, each } => {
                if *each {
                    "instead create one of each".to_string()
                } else {
                    let list: Vec<String> = specs
                        .iter()
                        .map(|s| {
                            let (d, tail) = self.token_desc(s);
                            format!("that many {d} tokens{tail}")
                        })
                        .collect();
                    format!("instead create {}", list.join(" or "))
                }
            }
            A::TokenCopiesInstead { of, choose } => match (of, choose) {
                (Some(sel), _) => {
                    let o = self.sel(sel, Case::Obj);
                    format!("instead create that many tokens that are copies of {o}")
                }
                (None, Some(f)) => {
                    let n = self.noun(f, Num::One);
                    format!(
                        "instead choose {} and create that many tokens that are copies of that creature",
                        with_article(&n)
                    )
                }
                (None, None) => self.gap("token copies instead of nothing"),
            },
            A::Redirect(sel) => {
                let t = self.sel(sel, Case::Obj);
                // "it deals that damage to you instead" (Goblin Psychopath).
                format!("{{alt:that damage is dealt to {t}|it deals that damage to {t}}} instead")
            }
            A::RedirectNext(sel, v) => {
                let t = self.sel(sel, Case::Obj);
                let v = self.value(v);
                format!("{v} of that damage is dealt to {t} instead")
            }
            A::PreventAndThen(amount, e) => {
                let e = &crate::prevention::that_damage_as_event_amount(e);
                let p = match amount {
                    None => "prevent that damage".to_string(),
                    Some(v) => {
                        let v = self.value(v);
                        format!("prevent {v} of that damage")
                    }
                };
                let e = self.effect(e);
                format!("{p}. {e}")
            }
            A::LifeFloor(v) => {
                let v = self.value(v);
                format!("{it} loses life only down to {v}")
            }
            A::ManaTypeInstead(t) => format!("it produces {} instead", mana_symbol(*t)),
            A::ManaChange(c) => {
                let s = self.mana_change(c);
                s.split_once(", ").map_or(s.clone(), |(_, t)| t.to_string())
            }
            // Enters-the-battlefield replacements are worded with their event
            // (`as_enters`); here they have no event to go with.
            A::EnterTapped
            | A::EnterUntapped
            | A::EnterAttacking
            | A::EnterWithCounters(..)
            | A::AsEnters(_)
            | A::EnterAsCopy { .. }
            | A::EnterUnderControl(_)
            | A::EnterTransformed => self.gap("enters replacement without an enters event"),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn damage_replacement(
        &mut self,
        source: &Filter,
        to_players: &Option<PlayerFilter>,
        to_objects: &Option<Filter>,
        combat_only: bool,
        noncombat: bool,
        action: &ReplacementAction,
    ) -> String {
        use ReplacementAction as A;
        let kind = if combat_only {
            "combat damage"
        } else if noncombat {
            "noncombat damage"
        } else {
            "damage"
        };
        let mut to: Vec<String> = Vec::new();
        // "to you and creatures you control": you first.
        if let Some(PlayerFilter::You) = to_players {
            to.push("you".into());
        }
        // Damage to anything: no recipient phrase, or "to a permanent or player" (what
        // damage can be dealt to, CR 120.1 — a battle is a permanent).
        let anything = matches!(
            (to_objects, to_players),
            (Some(Filter::Any), Some(PlayerFilter::Any))
        );
        let (to_objects, to_players) = match (to_objects, to_players) {
            (Some(Filter::Any), Some(PlayerFilter::Any)) => (&None, &None),
            other => other,
        };
        // "to an opponent or a permanent an opponent controls": players, then objects.
        if let Some(p) = to_players
            .as_ref()
            .filter(|p| !matches!(p, PlayerFilter::You))
        {
            to.push(self.player_filter_object(p));
        }
        if let Some(o) = to_objects {
            to.push(match o {
                Filter::Source => self.me(),
                Filter::AttachedToSource => self.attached_noun(),
                other => self.noun_det(other, Det::A),
            });
        }
        let src = match source {
            Filter::Any => None,
            Filter::Source => Some(self.me()),
            other => {
                let saved = self.default_head;
                self.default_head = Some("source");
                let saved_noun = std::mem::replace(&mut self.damage_source_noun, true);
                let s = self.noun_det(other, Det::A);
                self.damage_source_noun = saved_noun;
                self.default_head = saved;
                Some(s)
            }
        };
        let to_s = if anything {
            " {opt:to a permanent or player}".to_string()
        } else if to.is_empty() {
            String::new()
        } else {
            // "to you and creatures you control" / "to you or a creature you control".
            format!(" to {}", join_list(&to, "{alt:or|and}"))
        };
        match action {
            A::Prevent => {
                let by = match &src {
                    Some(s) => format!(" by {s}"),
                    None => String::new(),
                };
                format!("prevent all {kind} that would be dealt{to_s}{by}")
            }
            // Damage is always dealt by a source (CR 120.1): "if a source would deal
            // damage to you" is "if damage would be dealt to you".
            A::PreventAmount(v) => {
                let v = self.value(v);
                match &src {
                    Some(s) => {
                        format!("if {s} would deal {kind}{to_s}, prevent {v} of that damage")
                    }
                    None => format!("if {{alt:{kind} would be dealt{to_s}|a source would deal {kind}{to_s}}}, prevent {v} of that damage"),
                }
            }
            A::PreventAndThen(amount, e) => {
                let e = self.effect(&crate::prevention::that_damage_as_event_amount(e));
                let p = match amount {
                    None => "prevent that damage".to_string(),
                    Some(v) => {
                        let v = self.value(v);
                        format!("prevent {v} of that damage")
                    }
                };
                match &src {
                    Some(s) => format!("if {s} would deal {kind}{to_s}, {p}. {e}"),
                    None => format!("if {{alt:{kind} would be dealt{to_s}|a source would deal {kind}{to_s}}}, {p}. {e}"),
                }
            }
            // "The next 1 damage that would be dealt to target creature this turn is dealt
            // to ~ instead."
            A::RedirectNext(sel, v) if src.is_none() => {
                let t = self.sel(sel, Case::Obj);
                let v = self.value(v);
                format!("the next {v} {kind} that would be dealt{to_s} is dealt to {t} instead")
            }
            // "All damage that would be dealt to you is dealt to ~ instead."
            A::Redirect(sel) if src.is_none() => {
                let t = self.sel(sel, Case::Obj);
                format!("all {kind} that would be dealt{to_s} is dealt to {t} instead")
            }
            other => {
                let src_named = src.clone();
                let s = src.unwrap_or_else(|| "a source".into());
                // "it deals double that damage to that player or permanent instead".
                let both = to_players.is_some() && to_objects.is_some();
                let to_that = if anything {
                    " {opt:to that permanent or player}"
                } else if both {
                    " {opt:to that player or permanent}"
                } else if to_players.is_some() {
                    " {opt:to that player}"
                } else {
                    ""
                };
                let then = match other {
                    A::Multiply(2) => format!("it deals double that damage{to_that} instead"),
                    A::Multiply(3) => format!("it deals triple that damage{to_that} instead"),
                    A::Add(v) => {
                        let v = self.value(v);
                        let to_that = if anything {
                            " {opt:to that permanent or player}"
                        } else {
                            to_that
                        };
                        format!("it deals that much damage plus {v}{to_that} instead")
                    }
                    // "it deals half that damage, rounded down, to that permanent or player
                    // instead": that much minus the other half.
                    A::Subtract(Value::Diff(a, b))
                        if matches!(a.as_ref(), Value::EventAmount)
                            && matches!(b.as_ref(), Value::Div(n, 2, _) if matches!(n.as_ref(), Value::EventAmount)) =>
                    {
                        let Value::Div(_, _, up) = b.as_ref() else {
                            return self.gap("half that damage");
                        };
                        // That much minus (that much minus half of it) is half of it.
                        let r = if *up { "up" } else { "down" };
                        let to_that = if anything {
                            " {opt:to that permanent or player}"
                        } else {
                            to_that
                        };
                        format!("it deals half that damage, rounded {r},{to_that} instead")
                    }
                    A::Subtract(v) => {
                        let v = self.value(v);
                        let to_that = if anything {
                            " {opt:to that permanent or player}"
                        } else {
                            to_that
                        };
                        format!("it deals that much damage minus {v}{to_that} instead")
                    }
                    // The same source deals the damage to another recipient (CR 614.9).
                    A::Redirect(sel) => {
                        let t = self.sel(sel, Case::Obj);
                        format!("{{alt:that damage is dealt to {t}|that source deals that damage to {t}}} instead")
                    }
                    A::RedirectNext(sel, v) => {
                        let t = self.sel(sel, Case::Obj);
                        let v = self.value(v);
                        format!("the next {v} of that damage is dealt to {t} instead")
                    }
                    other => self.replacement_then(other, "it"),
                };
                // Damage is always dealt by a source (CR 120.1): "if damage would be dealt
                // to ~" when what replaces it doesn't name the source.
                if src_named.is_none() && !then.starts_with("it ") {
                    return format!(
                        "if {{alt:{kind} would be dealt{to_s}|a source would deal {kind}{to_s}}}, {then}"
                    );
                }
                format!("if {s} would deal {kind}{to_s}, {then}")
            }
        }
    }

    fn zone_any(&self, z: ZoneKind) -> String {
        match z {
            ZoneKind::Exile => "exile".into(),
            ZoneKind::Battlefield => "the battlefield".into(),
            other => with_article(zone_word(other)),
        }
    }

    fn zone_src(&self, z: ZoneKind) -> String {
        match z {
            ZoneKind::Battlefield => "the battlefield".into(),
            ZoneKind::Exile => "exile".into(),
            ZoneKind::Stack => "the stack".into(),
            other => with_article(zone_word(other)),
        }
    }

    fn deck_condition(&mut self, dc: &crate::start::DeckCondition) -> String {
        use crate::start::DeckCondition as D;
        match dc {
            D::Each { each, must } => {
                let e = self.card_noun(each);
                // What the card must be beyond being one of `each`.
                let parts = |f: &Filter| match f {
                    Filter::And(v) => v.clone(),
                    other => vec![other.clone()],
                };
                let have = parts(each);
                let rest: Vec<Filter> = parts(must)
                    .into_iter()
                    .filter(|x| {
                        !matches!(x, Filter::Card)
                            && !have.iter().any(|h| format!("{h:?}") == format!("{x:?}"))
                    })
                    .collect();
                let m = match rest.as_slice() {
                    // "Your starting deck contains only cards with even mana values".
                    [Filter::Custom(n)] if n == crate::kw::companion::EVEN_MANA_VALUE => {
                        return format!(
                            "{{alt:your starting deck contains only {} with even mana values|each {e} in your starting deck has an even mana value}}",
                            plural(&e)
                        );
                    }
                    // "Your starting deck contains only cards with odd mana values and
                    // land cards": each nonland card has an odd mana value.
                    [Filter::Custom(n)] if n == crate::kw::companion::ODD_MANA_VALUE => {
                        let lands = matches!(each, Filter::Not(x) if matches!(x.as_ref(), Filter::Type(CardType::Land)));
                        let each_form = format!("each {e} in your starting deck has an odd mana value");
                        return if lands {
                            format!("{{alt:your starting deck contains only cards with odd mana values and land cards|{each_form}}}")
                        } else {
                            each_form
                        };
                    }
                    [Filter::Custom(n)] if n == crate::kw::companion::HAS_ACTIVATED_ABILITY => {
                        "has an activated ability".to_string()
                    }
                    // "has mana value 2 or less".
                    [Filter::ManaValue(c, v)] => {
                        let v = self.value(v);
                        format!("has mana value {}", super::nouns::cmp_phrase(*c, &v))
                    }
                    // "is a Cat, Elemental, Nightmare, Dinosaur, or Beast card".
                    _ => {
                        let n = self.card_noun(&Filter::and(rest.clone()));
                        format!("is {}", with_article(&n))
                    }
                };
                format!("each {e} in your starting deck {m}")
            }
            D::DifferentNames { each } => {
                let e = self.card_noun(each);
                format!("each {e} in your starting deck has a different name")
            }
            D::ShareACardType { each } => {
                let e = self.card_noun(each);
                format!("each {e} in your starting deck shares a card type")
            }
            D::MoreThanMinimumSize(n) => format!(
                "your starting deck contains at least {} cards more than the minimum deck size",
                number_word(*n as i32)
            ),
            D::NoRepeatedManaSymbol => "no card in your starting deck has more than one of the same mana symbol in its mana cost".into(),
        }
    }

    fn dice_static(&mut self, d: &crate::dice::DiceStatic) -> String {
        use crate::dice::DiceStatic as D;
        match d {
            D::ExtraDie { who } => {
                let w = self.rel_subject(*who);
                // "instead roll that many dice": you, told to.
                let w2 = if w == "you" {
                    "{opt:you}".to_string()
                } else {
                    w.clone()
                };
                format!("if {w} would roll one or more dice, instead {w2} roll that many dice plus one and ignore the lowest roll")
            }
            D::ExtraCoin { who } => {
                let w = self.rel_subject(*who);
                format!("if {w} would flip a coin, instead flip two coins and ignore one")
            }
            D::ExtraPlanarDie { who } => {
                let w = self.rel_subject(*who);
                format!("if {w} would roll one or more planar dice, instead roll that many planar dice plus one and ignore one")
            }
            D::ExchangeWithBasePT { who, sides } => self.exchange_die_static(*who, *sides),
            D::FirstFlipsWin { who } => {
                let w = self.rel_subject(*who);
                format!("the first time {w} flip one or more coins each turn, those coins come up heads and {w} win those flips")
            }
            // A die roll a player may modify (CR 706.2a): which rolls, at what cost, how
            // often.
            D::Modifier(m) => {
                let free = m.cost.mana.is_none() && m.cost.parts.is_empty();
                let pay = if free {
                    String::new()
                } else {
                    format!("{} to ", self.cost_as_payment(&m.cost))
                };
                let rolled = match m.whose {
                    PlayerRel::You => "you rolled",
                    PlayerRel::Any => "any player rolled",
                    _ => return self.gap("die modifier for another player's rolls"),
                };
                let once = if m.once_per_turn {
                    "once each turn, "
                } else {
                    ""
                };
                let die = match m.sides {
                    Some(s) => format!("a d{s}"),
                    None => "a die".to_string(),
                };
                match (m.natural, m.kind) {
                    // "If you roll a 3 on a six-sided die, you may reroll that die."
                    (Some(n), crate::dice::ModifierKind::Reroll)
                        if matches!(m.whose, PlayerRel::You) =>
                    {
                        format!("{once}if you roll a {n} on {die}, you may {pay}reroll that die")
                    }
                    (Some(_), _) => self.gap("die modifier for one natural result"),
                    (None, crate::dice::ModifierKind::Reroll) => {
                        let dice = match m.sides {
                            Some(s) => format!("d{s}s"),
                            None => "dice".to_string(),
                        };
                        format!("{once}you may {pay}reroll one or more {dice} {rolled}")
                    }
                    (None, crate::dice::ModifierKind::Add(n)) => {
                        let (verb, n) = if n >= 0 {
                            ("increase", n)
                        } else {
                            ("decrease", -n)
                        };
                        format!("{once}you may {pay}{verb} the result of {die} {rolled} by {n}")
                    }
                    // "After you roll a die, you may pay 1 life. If you do, increase or
                    // decrease the result by 1. Do this only once each turn."
                    (None, crate::dice::ModifierKind::AddOrSubtract(n)) => {
                        let roll = match m.whose {
                            PlayerRel::You => "you roll",
                            _ => "any player rolls",
                        };
                        let once = if m.once_per_turn {
                            ". Do this only once each turn"
                        } else {
                            ""
                        };
                        if free {
                            format!("after {roll} {die}, you may increase or decrease the result by {n}{once}")
                        } else {
                            let pay = self.cost_as_payment(&m.cost);
                            format!("after {roll} {die}, you may {pay}. If you do, increase or decrease the result by {n}{once}")
                        }
                    }
                }
            }
        }
    }

    #[allow(dead_code)]
    fn unused(&mut self) {
        let _ = split_controller;
        let _ = join_words;
        let _ = third_person;
    }
}

/// The sentence of a rule a spell or ability states about its own cost (see
/// `payment_rules.rs`).
pub(crate) fn cost_rule_text(r: &CostRule) -> String {
    match r {
        CostRule::XAtLeast(1) => "X can't be 0".into(),
        CostRule::XAtLeast(n) => format!("X can't be less than {n}"),
        CostRule::XOnlyColors { colors, distinct } => {
            let words: Vec<&str> = Color::ALL
                .iter()
                .filter(|c| colors.contains(**c))
                .map(|c| c.word())
                .collect();
            let mut s = if *colors == ColorSet::ALL {
                "spend only colored mana on X".to_string()
            } else {
                format!("spend only {} mana on X", words.join(" and/or "))
            };
            if *distinct {
                s.push_str(". No more than one mana of each color may be spent this way");
            }
            s
        }
        // (Rendered with its value where a renderer is at hand.)
        CostRule::XAtMost(_) => "X can't be greater than that value".into(),
        CostRule::XOneOf(..) => "X is that value".into(),
        CostRule::NoMana => "you can't spend mana to cast ~".into(),
        CostRule::OnlyManaFrom(_) => "spend only mana produced by permanents to cast ~".into(),
        CostRule::OnlyChosenColor => {
            "spend only mana of the chosen color to activate this ability".into()
        }
        // (Rendered with its filter where a renderer is at hand, `render/costs.rs`.)
        CostRule::TapRatherThanPayMana(_) => {
            "for each mana in this ability's activation cost, you may tap an untapped permanent rather than pay that mana".into()
        }
        CostRule::CastThisWay { rule, .. } => match &**rule {
            CostRule::XAtLeast(1) => "if you cast ~ this way, X can't be 0".into(),
            r => format!("{} if you cast ~ this way", cost_rule_text(r)),
        },
    }
}

/// Whether `e` modifies how the object enters anywhere ("enters tapped", "enters with ...
/// counters"), or is a choice of how it enters.
fn mentions_entry_modification(e: &Effect) -> bool {
    let d = format!("{e:?}");
    d.contains("Enter") || d.contains("Choose") || d.contains("Custom")
}

/// `InZone(z) or CastFrom(z)` (a card about to be cast from a zone, or a spell cast from
/// it) as `CastFrom(z)`.
fn cast_from_zone_only(f: &Filter) -> Filter {
    match f {
        Filter::Or(v) => match v.as_slice() {
            [Filter::InZone(a), Filter::CastFrom(b)] if a == b => Filter::CastFrom(*a),
            _ => Filter::Or(v.iter().map(cast_from_zone_only).collect()),
        },
        Filter::And(v) => Filter::And(v.iter().map(cast_from_zone_only).collect()),
        Filter::Not(x) => Filter::Not(Box::new(cast_from_zone_only(x))),
        other => other.clone(),
    }
}

impl Renderer<'_> {
    /// "[two or more ]mana, it produces {C} instead of any other type and amount" (after
    /// "if [a permanent] is tapped for ").
    pub(crate) fn mana_change(&mut self, c: &crate::ability::ManaChange) -> String {
        use crate::ability::ManaChangeTo;
        use crate::mana::ManaType;
        let amount = if c.min_amount >= 2 {
            format!("{} or more mana", number_word(c.min_amount as i32))
        } else {
            "mana".to_string()
        };
        let one = if c.amount == Some(1) { "one " } else { "" };
        let to = match c.to {
            ManaChangeTo::Type(ManaType::C) if c.amount == Some(1) => {
                "{alt:{C}|one colorless mana}".to_string()
            }
            ManaChangeTo::Type(ManaType::C) => "{alt:colorless mana|{C}}".to_string(),
            ManaChangeTo::Type(t) => mana_symbol(t),
            ManaChangeTo::ColorOfChoice => format!("{one}mana of a color of your choice"),
            ManaChangeTo::ChosenColor => format!("{one}mana of the chosen color"),
        };
        let colored = [
            ManaType::W,
            ManaType::U,
            ManaType::B,
            ManaType::R,
            ManaType::G,
        ];
        let of = match (&c.amount, &c.only) {
            (Some(_), _) => "any other type and amount".to_string(),
            (None, None) => "any other type".to_string(),
            (None, Some(v)) if v.as_slice() == colored => "any other color".to_string(),
            (None, Some(v)) => {
                let words: Vec<String> = v
                    .iter()
                    .map(|t| t.color().map_or("colorless", |c| c.word()).to_string())
                    .collect();
                format!("{} mana", join_list(&words, "or"))
            }
        };
        format!("{amount}, it produces {to} instead of {of}")
    }
}
