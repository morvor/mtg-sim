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
        match c {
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
        match e {
            // "Destroy two target nonblack creatures unless either one is a color the
            // other isn't. They can't be regenerated." (Dead Ringers)
            Effect::If {
                cond:
                    Condition::Compare(
                        Value::DistinctAmong(Among::Colors, a),
                        Cmp::Eq,
                        Value::DistinctAmong(Among::SharedColors, b),
                    ),
                then,
                otherwise,
            } if matches!(otherwise.as_ref(), Effect::Noop)
                && format!("{a:?}") == format!("{b:?}") =>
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
