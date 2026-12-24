//! Constructs compiled from abilities that used to be hand-written (`crate::cards`, work
//! item compile-manual-grammar): a poison counter limit ("instead you get one poison
//! counter and you can't get additional poison counters this turn"), counter
//! replacements limited to a keyword's triggered abilities ("If a modular triggered
//! ability would put ..."), and the other phrases below.

use super::*;

impl Renderer<'_> {
    /// The replacement effect, if it's one this module words.
    pub(crate) fn one_off_replacement(&mut self, def: &ReplacementDef) -> Option<String> {
        use ReplacementAction as A;
        use ReplacementEvent as E;
        match (&def.event, &def.action) {
            // "If you would get one or more poison counters, instead you get one poison
            // counter and you can't get additional poison counters this turn."
            (
                E::PutCounters {
                    on_objects: None,
                    on_players: Some(PlayerFilter::You),
                    kind: Some(k),
                },
                A::Then(first, then),
            ) if k == crate::types::counters::POISON
                && matches!(first.as_ref(), A::Subtract(Value::Diff(a, b))
                    if matches!((a.as_ref(), b.as_ref()), (Value::EventAmount, Value::Const(1))))
                && matches!(then.as_ref(), Effect::AddPlayerEffect {
                    who: PlayerRef::You,
                    effect: PlayerModification::Custom(c),
                    duration: Duration::EndOfTurn,
                } if c == crate::multiplayer::two_headed::CANT_GET_POISON) =>
            {
                Some("if you would get one or more poison counters, instead you get one poison counter and you can't get additional poison counters this turn".into())
            }
            // "If a modular triggered ability would put one or more +1/+1 counters on a
            // creature you control, that many plus one +1/+1 counters are put on it
            // instead."
            (
                E::Where {
                    event,
                    cond: Condition::Custom(c),
                },
                _,
            ) if c.starts_with(
                crate::oracle::patterns::keyword_trigger_counters::KEYWORD_TRIGGER_RESOLVING,
            ) =>
            {
                let k = &c[crate::oracle::patterns::keyword_trigger_counters::KEYWORD_TRIGGER_RESOLVING
                    .len()..];
                let inner = ReplacementDef {
                    event: event.as_ref().clone(),
                    ..def.clone()
                };
                let s = self.replacement(&inner, None);
                let r = s.strip_prefix("if one or more ")?;
                let (kind, rest) = r.split_once(" counters would be put on ")?;
                let kw = with_article(&k.to_lowercase());
                Some(format!(
                    "if {kw} triggered ability would put one or more {kind} counters on {rest}"
                ))
            }
            _ => None,
        }
    }

    /// The condition, if it's one this module words.
    pub(crate) fn one_off_condition(&mut self, c: &Condition) -> Option<String> {
        if let Some(s) = self.cards7_condition(c) {
            return Some(s);
        }
        match c {
            // CR 706.5.
            Condition::Custom(n) if n == crate::dice::ROLLED_DOUBLES => {
                Some("you rolled doubles".into())
            }
            // "as long as they all share a color" (Common Cause).
            Condition::Compare(
                Value::DistinctAmong(Among::SharedColors, s),
                Cmp::Ge,
                Value::Const(1),
            ) => {
                let n = match s.as_ref() {
                    Sel::All(f) => self.noun(f, Num::Many),
                    other => self.sel(other, players::Case::Subj),
                };
                Some(format!("{{alt:they|{n}}} all share a color"))
            }
            _ => None,
        }
    }

    /// The instruction, if it's one this module words.
    pub(crate) fn one_off_effect(&mut self, e: &Effect) -> Option<String> {
        if let Some(s) = self.die_result_table(e) {
            return Some(s);
        }
        match e {
            // "Exile ~ or up to one target creature." (Kaya, Ghost Assassin)
            Effect::If {
                cond: Condition::SelNonEmpty(Sel::Target(t)),
                then,
                otherwise,
            } => {
                let Effect::ChooseOne {
                    who: PlayerRef::You,
                    options,
                } = then.as_ref()
                else {
                    return None;
                };
                let [(_, a), (_, b)] = options.as_slice() else {
                    return None;
                };
                let exiles = |e: &Effect, s: &Sel| matches!(e, Effect::Exile { what, .. } if format!("{what:?}") == format!("{s:?}"));
                if !exiles(a, &Sel::This)
                    || !exiles(b, &Sel::Target(*t))
                    || !exiles(otherwise, &Sel::This)
                    || format!("{a:?}") != format!("{:?}", otherwise.as_ref())
                {
                    return None;
                }
                let me = self.me();
                let target = self.target_mention(*t, players::Case::Obj);
                Some(format!("exile {me} or {target}"))
            }
            // "Each player turns face up all cards they own exiled with ~, then puts all
            // permanent cards among them onto the battlefield." (Pyxis of Pandemonium)
            Effect::Seq(v) if matches!(v.first(), Some(Effect::TurnFaceUp { .. })) => {
                let [Effect::TurnFaceUp {
                    what: Sel::All(Filter::And(up)),
                }, put] = v.as_slice()
                else {
                    return None;
                };
                let exiled_with = |f: &[Filter]| {
                    f.iter()
                        .any(|x| matches!(x, Filter::In(s) if matches!(s.as_ref(), Sel::Linked)))
                        && f.iter()
                            .any(|x| matches!(x, Filter::InZone(ZoneKind::Exile)))
                };
                if !exiled_with(up) || !up.iter().any(|x| matches!(x, Filter::Card)) {
                    return None;
                }
                let Effect::Move {
                    what: Sel::All(Filter::And(moved)),
                    to,
                } = put
                else {
                    return None;
                };
                if to.zone != ZoneKind::Battlefield || to.tapped || !exiled_with(moved) {
                    return None;
                }
                let kinds: Vec<Filter> = moved
                    .iter()
                    .filter(|x| {
                        !matches!(x, Filter::Card | Filter::InZone(ZoneKind::Exile))
                            && !matches!(x, Filter::In(s) if matches!(s.as_ref(), Sel::Linked))
                    })
                    .cloned()
                    .collect();
                let kind = match kinds.as_slice() {
                    [Filter::PermanentCard] => "permanent".to_string(),
                    _ => return None,
                };
                let me = self.me();
                Some(format!(
                    "each player turns face up all cards they own exiled with {me}, then puts all {kind} cards among them onto the battlefield"
                ))
            }
            // "~'s owner shuffles it into their library. If that player does, they reveal
            // cards from the top of that library until a card named ~ is revealed. The
            // player puts that card onto the battlefield and all other cards revealed this
            // way into their graveyard." (Mirror-Mad Phantasm)
            Effect::AsPlayer {
                who: PlayerRef::OwnerOf(of),
                effect,
            } if matches!(of.as_ref(), Sel::This) => {
                let Effect::Seq(v) = effect.as_ref() else {
                    return None;
                };
                let [Effect::ShuffleIntoLibrary {
                    what: Sel::This, ..
                }, Effect::If {
                    cond: Condition::PrevHappened,
                    then,
                    otherwise,
                }] = v.as_slice()
                else {
                    return None;
                };
                if !matches!(otherwise.as_ref(), Effect::Noop) {
                    return None;
                }
                let Effect::RevealUntil {
                    who: PlayerRef::You,
                    filter,
                    found_to,
                    rest_to,
                } = then.as_ref()
                else {
                    return None;
                };
                let found = match found_to.zone {
                    ZoneKind::Battlefield if !found_to.tapped => "onto the battlefield",
                    ZoneKind::Hand => "into their hand",
                    _ => return None,
                };
                let rest = match rest_to.zone {
                    ZoneKind::Graveyard => "into their graveyard",
                    _ => return None,
                };
                let f = match filter {
                    Filter::And(v) => Filter::and(
                        v.iter()
                            .filter(|x| !matches!(x, Filter::Card))
                            .cloned()
                            .collect(),
                    ),
                    f => f.clone(),
                };
                let n = self.noun_det(&Filter::and(vec![f, Filter::Card]), nouns::Det::A);
                let me = self.me();
                Some(format!(
                    "{me}'s owner shuffles it into their library. If that player does, they reveal cards from the top of that library until {n} is revealed. The player puts that card {found} and all other cards revealed this way {rest}"
                ))
            }
            // "target opponent may choose that for each 1 damage that would be dealt to you
            // until your next upkeep, you remove an echo counter from ~ instead" (Soul Echo).
            Effect::May { who, effect } => {
                let Effect::AddReplacement {
                    def,
                    duration,
                    uses: None,
                } = effect.as_ref()
                else {
                    return None;
                };
                let (
                    ReplacementEvent::Damage {
                        source: Filter::Any,
                        to_players: Some(PlayerFilter::You),
                        to_objects: None,
                        combat_only: false,
                    },
                    ReplacementAction::Instead(inner),
                ) = (&def.event, &def.action)
                else {
                    return None;
                };
                let Effect::RemoveCounters {
                    what: Sel::This,
                    kind: Some(k),
                    n: Value::EventAmount,
                } = inner.as_ref()
                else {
                    return None;
                };
                let d = match duration {
                    Duration::UntilYourNextStep(TriggerStep::Upkeep) => "until your next upkeep",
                    Duration::EndOfTurn => "this turn",
                    _ => return None,
                };
                let w = self.player(who, players::Case::Subj);
                let c = with_article(&counter_name(k));
                let me = self.me();
                Some(format!(
                    "{w} may choose that for each 1 damage that would be dealt to you {d}, you remove {c} from {me} instead"
                ))
            }
            // "Destroy two target nonblack creatures unless either one is a color the
            // other isn't. They can't be regenerated." (Dead Ringers)
            Effect::If {
                cond: Condition::And(conds),
                then,
                otherwise,
            } if matches!(otherwise.as_ref(), Effect::Noop)
                && matches!(conds.as_slice(), [
                    Condition::Compare(Value::CountSel(c), Cmp::Ge, Value::Const(2)),
                    Condition::Compare(
                        Value::DistinctAmong(Among::Colors, a),
                        Cmp::Eq,
                        Value::DistinctAmong(Among::SharedColors, b),
                    ),
                ] if format!("{a:?}") == format!("{b:?}") && format!("{c:?}") == format!("{a:?}")) =>
            {
                let t = self.effect(then);
                let unless = " unless either one is a color the other isn't";
                Some(match t.split_once(". ") {
                    Some((first, rest)) => format!("{first}{unless}. {rest}"),
                    None => format!("{t}{unless}"),
                })
            }
            // "Prevent all combat damage that would be dealt this turn. If ~'s additional
            // cost was paid, this effect doesn't affect combat damage that would be dealt
            // by red creatures." (Undergrowth)
            Effect::If {
                cond,
                then,
                otherwise,
            } => {
                let (
                    Effect::AddReplacement {
                        def: t,
                        duration: dt,
                        uses: ut,
                    },
                    Effect::AddReplacement {
                        def: o,
                        duration: dur,
                        uses: uo,
                    },
                ) = (then.as_ref(), otherwise.as_ref())
                else {
                    return None;
                };
                let (
                    ReplacementEvent::Damage {
                        source: ts,
                        to_players: tp,
                        to_objects: tob,
                        combat_only: tc,
                    },
                    ReplacementEvent::Damage {
                        source: os,
                        to_players: op,
                        to_objects: oob,
                        combat_only: oc,
                    },
                ) = (&t.event, &o.event)
                else {
                    return None;
                };
                let Filter::And(parts) = ts else { return None };
                let [first, Filter::Not(except)] = parts.as_slice() else {
                    return None;
                };
                let same = |a: &dyn std::fmt::Debug, b: &dyn std::fmt::Debug| {
                    format!("{a:?}") == format!("{b:?}")
                };
                if !same(first, os)
                    || !same(tp, op)
                    || !same(tob, oob)
                    || tc != oc
                    || !same(&t.action, &o.action)
                    || !same(dt, dur)
                    || ut != uo
                {
                    return None;
                }
                let shield = self.effect(otherwise);
                let c = self.condition(cond);
                let by = self.noun(except, Num::Many);
                let combat = if *tc { "combat " } else { "" };
                Some(format!(
                    "{shield}. If {c}, this effect doesn't affect {combat}damage that would be dealt by {by}"
                ))
            }
            // "Then they put all cards exiled with ~ on the bottom of their library in a
            // random order." (Possibility Storm): the cards go to their owners' libraries
            // (CR 400.3) whoever puts them, so the text may name the player or not.
            Effect::Move {
                what: what @ Sel::All(Filter::And(fs)),
                to,
            } if to.zone == ZoneKind::Library
                && to.position == LibraryPosition::BottomRandom
                && fs
                    .iter()
                    .any(|x| matches!(x, Filter::In(s) if matches!(s.as_ref(), Sel::Linked)))
                && fs
                    .iter()
                    .any(|x| matches!(x, Filter::InZone(ZoneKind::Exile))) =>
            {
                let put = self.move_effect(what, to);
                Some(format!("{{opt:{{alt:they|that player}}}} {put}"))
            }
            // "each other creature you control gets +1/+1 if it has flying, +1/+1 if it has
            // first strike, and so on for ..." (Akroma, Vision of Ixidor).
            Effect::Modify {
                what,
                mods,
                duration,
            } => {
                let [Modification::ModifyPT(p, t)] = mods.as_slice() else {
                    return None;
                };
                let (kinds, n) = keyword_sum(p)?;
                let (kinds_t, m) = keyword_sum(t)?;
                if kinds != kinds_t || kinds.len() < 3 {
                    return None;
                }
                let one = Effect::Modify {
                    what: what.clone(),
                    mods: vec![Modification::ModifyPT(Value::Const(n), Value::Const(m))],
                    duration: duration.clone(),
                };
                let base = self.effect(&one);
                let bonus = format!("+{n}/+{m}");
                let words: Vec<String> = kinds.iter().map(|k| self.keyword_kind_word(*k)).collect();
                let list = format!(
                    "{bonus} if it has {}, {bonus} if it has {}, and so on for {}",
                    words[0],
                    words[1],
                    join_list(&words[2..], "and")
                );
                base.contains(&bonus)
                    .then(|| base.replacen(&bonus, &list, 1))
            }
            _ => None,
        }
    }

    /// The static ability's effect, if it's one this module words.
    pub(crate) fn one_off_static(&mut self, e: &StaticEffect) -> Option<String> {
        let StaticEffect::Continuous { affected, mods } = e else {
            return None;
        };
        // "Each noncreature, non-Equipment artifact is an Equipment with equip {X} and
        // "Equipped creature gets +X/+0", where X is that artifact's mana value."
        if let [Modification::AddSubtypes(types), Modification::AddKeywordX(k, Value::ManaValueOf(of)), Modification::AddAbility(a)] =
            mods.as_slice()
        {
            if !matches!(of.as_ref(), Sel::Var(v) if *v == vars::AFFECTED) || types.len() != 1 {
                return None;
            }
            let x_is = Value::ManaValueOf(Box::new(Sel::This));
            let quoted = with_x_for(a, &x_is)?;
            let each = self.noun(affected, Num::One);
            let t = with_article(&types[0]);
            let kw = self.keyword_lower(k);
            let q = self.nested_ability(&quoted);
            let head = each.rsplit(' ').next().unwrap_or("permanent").to_string();
            return Some(format!(
                "each {each} is {t} with {kw} and \"{q}\", where X is {{alt:that {head}'s|its}} mana value"
            ));
        }
        // "Enchanted creature gets -X/-Y. If that creature is attacking, X is ...
        // Otherwise, X is ... Y is equal to X or to enchanted creature's toughness minus
        // 1, whichever is smaller." (Snowblind)
        if let [Modification::ModifyPT(Value::Mul(m1, x), Value::Mul(m2, y))] = mods.as_slice() {
            let (Value::Const(-1), Value::Const(-1)) = (m1.as_ref(), m2.as_ref()) else {
                return None;
            };
            let Value::If(c, x1, x2) = x.as_ref() else {
                return None;
            };
            let Value::Max(min, zero) = y.as_ref() else {
                return None;
            };
            let (Value::Min(x_again, other), Value::Const(0)) = (min.as_ref(), zero.as_ref())
            else {
                return None;
            };
            if format!("{x_again:?}") != format!("{x:?}") {
                return None;
            }
            let Condition::SelMatches(Sel::Var(v), Filter::Attacking) = c.as_ref() else {
                return None;
            };
            if *v != vars::AFFECTED {
                return None;
            }
            let subj = self.affected_subject(affected);
            let x1 = self.value(x1);
            let x2 = self.value(x2);
            let other = self.value(other);
            let other = match other.strip_prefix("its ") {
                Some(r) => format!("{{alt:{subj}'s|its}} {r}"),
                None => other,
            };
            return Some(format!(
                "{subj} gets -X/-Y. If that creature is attacking, X is {x1}. Otherwise, X is {x2}. Y is equal to X or to {other}, whichever is smaller"
            ));
        }
        None
    }
}

impl Renderer<'_> {
    /// The selection, if it's one this module words.
    pub(crate) fn one_off_sel(&mut self, s: &Sel, case: players::Case) -> Option<String> {
        // "the other exiled cards" (Tawnos's Coffin,
        // `oracle/patterns/exile_with_auras_noted_counters.rs`): the cards an exile moved
        // other than "that card", still in exile.
        if let Sel::All(Filter::And(v)) = s {
            use crate::oracle::patterns::exile_with_auras_noted_counters::OTHER_EXILED;
            if let [Filter::In(var), Filter::InZone(ZoneKind::Exile)] = v.as_slice() {
                if matches!(var.as_ref(), Sel::Var(x) if *x == OTHER_EXILED) {
                    return Some(match case {
                        players::Case::Poss => "the other exiled cards'".into(),
                        _ => "the other exiled cards".into(),
                    });
                }
            }
        }
        // "equipped creature or a creature you control named Vecna" (Hand of Vecna): one
        // object chosen from a specific one and a kind.
        if let Sel::Choose {
            chooser: PlayerRef::You,
            filter: Filter::Or(v),
            count: Value::Const(1),
            up_to: false,
            store: None,
        } = s
        {
            if let [Filter::In(one), kind] = v.as_slice() {
                if matches!(one.as_ref(), Sel::AttachedTo | Sel::This) {
                    let a = self.sel(one, players::Case::Subj);
                    let b = self.noun_det(kind, nouns::Det::A);
                    let both = format!("{a} or {b}");
                    return Some(match case {
                        players::Case::Poss => format!("{both}'s"),
                        _ => both,
                    });
                }
            }
        }
        None
    }
}

/// An earlier paragraph's instruction, without its leading condition.
fn paragraph_instruction(a: &Ability) -> Option<Effect> {
    let AbilityKind::Spell(s) = &a.kind else {
        return None;
    };
    if !s.body.targets.is_empty() || s.body.modal.is_some() {
        return None;
    }
    Some(crate::oracle::patterns::all_of_the_above::without_leading_condition(&s.body.effect))
}

impl Renderer<'_> {
    /// "If X is 4 or more, do all of the above." (Multiple Choice): a spell ability whose
    /// instruction is, under a condition, those of the face's earlier spell abilities in
    /// order.
    pub(crate) fn all_of_the_above(&mut self, earlier: &[Ability], a: &Ability) -> Option<String> {
        let AbilityKind::Spell(s) = &a.kind else {
            return None;
        };
        let Effect::If {
            cond,
            then,
            otherwise,
        } = &s.body.effect
        else {
            return None;
        };
        let Effect::Seq(v) = then.as_ref() else {
            return None;
        };
        if !matches!(otherwise.as_ref(), Effect::Noop)
            || earlier.is_empty()
            || v.len() != earlier.len()
        {
            return None;
        }
        for (e, a) in v.iter().zip(earlier) {
            if format!("{e:?}") != format!("{:?}", paragraph_instruction(a)?) {
                return None;
            }
        }
        let c = self.condition(cond);
        Some(format!("If {c}, do all of the above."))
    }
}

/// The granted static ability `a` with `x` (its own measure of the X its grantor defined)
/// written back as X, if it uses `x` in a P/T change.
fn with_x_for(a: &Ability, x: &Value) -> Option<Ability> {
    let AbilityKind::Static(s) = &a.kind else {
        return None;
    };
    let StaticEffect::Continuous { affected, mods } = &s.effect else {
        return None;
    };
    let key = format!("{x:?}");
    let back = |v: &Value| {
        if format!("{v:?}") == key {
            Value::X
        } else {
            v.clone()
        }
    };
    let mut found = false;
    let mods: Vec<Modification> = mods
        .iter()
        .map(|m| match m {
            Modification::ModifyPT(p, t) => {
                let (p2, t2) = (back(p), back(t));
                found |= matches!(p2, Value::X) || matches!(t2, Value::X);
                Modification::ModifyPT(p2, t2)
            }
            other => other.clone(),
        })
        .collect();
    if !found {
        return None;
    }
    let mut s2 = s.clone();
    s2.effect = StaticEffect::Continuous {
        affected: affected.clone(),
        mods,
    };
    Some(AbilityDef::new(AbilityKind::Static(s2), a.text.clone()))
}

/// `n` times the number of listed keywords the affected object has: the keywords and `n`.
fn keyword_sum(v: &Value) -> Option<(Vec<crate::keywords::KeywordKind>, i32)> {
    let (n, sum) = match v {
        Value::Mul(k, s) => match k.as_ref() {
            Value::Const(n) => (*n, s.as_ref()),
            _ => return None,
        },
        s => (1, s),
    };
    let Value::Sum(terms) = sum else { return None };
    let kinds = terms
        .iter()
        .map(|t| match t {
            Value::If(c, one, zero)
                if matches!(
                    (one.as_ref(), zero.as_ref()),
                    (Value::Const(1), Value::Const(0))
                ) =>
            {
                match c.as_ref() {
                    Condition::SelMatches(Sel::Var(x), Filter::HasKeyword(k))
                        if *x == vars::AFFECTED =>
                    {
                        Some(*k)
                    }
                    _ => None,
                }
            }
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    Some((kinds, n))
}

impl Renderer<'_> {
    /// "Roll two six-sided dice. For each result of 1, ~ gets +1/+1 until end of turn. For
    /// each other result, it gains the indicated ability until end of turn. [...]\n• 2 —
    /// menace ..." (Celebr-8000): a roll whose table gives one row its own instruction and
    /// every other row the same instruction with an ability of its own.
    fn die_result_table(&mut self, e: &Effect) -> Option<String> {
        let (roll, rest): (&crate::dice::DieRoll, &[Effect]) = match e {
            Effect::Seq(v) => match v.first()? {
                Effect::RollDice(r) => (r, &v[1..]),
                _ => return None,
            },
            _ => return None,
        };
        let [first, others @ ..] = roll.table.as_slice() else {
            return None;
        };
        if others.is_empty() || first.hi != Some(first.lo) {
            return None;
        }
        let mut bullets = Vec::new();
        for row in others {
            let Effect::Modify {
                what: Sel::This,
                mods,
                duration: Duration::EndOfTurn,
            } = &row.effect
            else {
                return None;
            };
            let [Modification::AddKeyword(k)] = mods.as_slice() else {
                return None;
            };
            if row.hi != Some(row.lo) {
                return None;
            }
            let k = self.keyword_lower(k);
            bullets.push(format!("\n• {} — {k}", row.lo));
        }
        let mut plain = roll.clone();
        plain.table.clear();
        let r = self.effect(&Effect::RollDice(Box::new(plain)));
        let own = self.effect(&first.effect);
        let mut s = format!(
            "{r}. For each result of {}, {own}. For each other result, it gains the indicated ability until end of turn",
            first.lo
        );
        if !rest.is_empty() {
            let more = self.effect(&Effect::Seq(rest.to_vec()));
            s.push_str(&format!(". {more}"));
        }
        for b in bullets {
            s.push_str(&b);
        }
        Some(s)
    }
}

impl Renderer<'_> {
    /// "[triggered ability]. This ability triggers only if ~ is on the battlefield or if ~
    /// is in your graveyard and [condition]." (Quakebringer): the same triggered ability
    /// on the battlefield and, under a condition of the trigger event, in the graveyard.
    pub(crate) fn battlefield_or_graveyard_group(
        &mut self,
        abilities: &[Ability],
    ) -> Option<(usize, String)> {
        let [a, b, ..] = abilities else { return None };
        let (AbilityKind::Triggered(t), AbilityKind::Triggered(g)) = (&a.kind, &b.kind) else {
            return None;
        };
        let TriggerCond::Where { trigger, cond } = &g.trigger else {
            return None;
        };
        if t.zone != FunctionZone::Battlefield
            || g.zone != FunctionZone::Graveyard
            || format!("{:?}", t.trigger) != format!("{trigger:?}")
            || format!("{:?}", t.body) != format!("{:?}", g.body)
            || t.intervening_if.is_some()
            || g.intervening_if.is_some()
        {
            return None;
        }
        let line = self.ability(a);
        let c = self.condition(cond);
        let line = line.trim_end_matches('.');
        let me = self.me();
        Some((
            2,
            format!("{line}. This ability triggers only if {me} is on the battlefield or if {me} is in your graveyard and {c}."),
        ))
    }
}

impl Renderer<'_> {
    /// "{2}, {T}, Choose flying, first strike, trample, or shadow: Until end of turn,
    /// target creature with the chosen ability loses it and another target creature gains
    /// it." (Phyrexian Splicer): an activated ability whose modes are the same instruction
    /// about different keywords, the keyword chosen as it's activated.
    pub(crate) fn chosen_keyword_modes(&mut self, a: &Ability) -> Option<String> {
        let AbilityKind::Activated(act) = &a.kind else {
            return None;
        };
        let m = act.body.modal.as_ref()?;
        if m.modes.len() < 2
            || m.allow_repeat
            || m.optional
            || m.min.as_const() != Some(1)
            || m.max.as_const() != Some(1)
            || !act.body.targets.is_empty()
        {
            return None;
        }
        // Each mode's keyword: the one it grants.
        let mut words = Vec::new();
        let mut generic: Option<String> = None;
        for mode in &m.modes {
            let k = granted_keyword(&mode.effect)?;
            let w = self.keyword_kind_word(k);
            let text = self.with_targets(&mode.targets, |r| r.effect_sentences(&mode.effect));
            let g = text
                .replace(&format!("with {w}"), "with the chosen ability")
                .replace(&format!("loses {w}"), "loses it")
                .replace(&format!("gains {w}"), "gains it");
            // Only modes whose instruction is about a creature "with the chosen ability":
            // plain modes granting different keywords are said mode by mode.
            if g.contains(&w) || !g.contains("with the chosen ability") {
                return None;
            }
            match &generic {
                Some(x) if *x != g => return None,
                Some(_) => {}
                None => generic = Some(g),
            }
            words.push(w);
        }
        let cost = self.cost(&act.cost);
        let list = join_list(&words, "or");
        Some(format!("{cost}, Choose {list}: {}", generic?))
    }
}

/// The keyword an instruction grants ("... gains flying until end of turn").
fn granted_keyword(e: &Effect) -> Option<crate::keywords::KeywordKind> {
    match e {
        Effect::Modify { mods, .. } => mods.iter().find_map(|m| match m {
            Modification::AddKeyword(k) => Some(k.kind),
            _ => None,
        }),
        Effect::Seq(v) => v.iter().rev().find_map(granted_keyword),
        _ => None,
    }
}
