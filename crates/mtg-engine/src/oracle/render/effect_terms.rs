//! Instructions and ability lines worded as a whole from the shape of their AST:
//! "Each player sacrifices an artifact, a creature, and a land of their choice" (one
//! permanent of each kind, `kw/choice_grammar.rs`), "Unattach all Equipment from target
//! creature" (CR 701.3d), "For each of those tokens, you may attach an Equipment you
//! control to it", "If it's paired with a creature, that creature also gets +2/+2"
//! (CR 702.95), "Choose target opponent who has more life than you do as you activate
//! this ability" (a target nothing else refers to, CR 115.1), "∞ — [ability]"
//! (CR 702.186b).

use super::nouns::Det;
use super::players::Case;
use super::*;
use crate::kw::choice_grammar::{OneOfEach, ONE_OF_EACH};

/// The kinds of a "one permanent of each kind" choice sequence that ends with sacrificing
/// the chosen permanents: `Seq[Store(v0, Choose ..), Store(v1, Union[v0, Choose ..]), ...,
/// SacrificeObjects(vN)]`.
fn one_of_each_sacrifice(e: &Effect) -> Option<Vec<Filter>> {
    let Effect::Seq(v) = e else {
        return None;
    };
    let (last, stores) = v.split_last()?;
    let Effect::SacrificeObjects { what: Sel::Var(sv) } = last else {
        return None;
    };
    let mut kinds = None;
    let mut prev: Option<Var> = None;
    for (i, s) in stores.iter().enumerate() {
        let Effect::Store { var, sel } = s else {
            return None;
        };
        let choose = match (sel, prev) {
            (c @ Sel::Choose { .. }, None) => c,
            (Sel::Union(u), Some(p)) => match u.as_slice() {
                [Sel::Var(a), c @ Sel::Choose { .. }] if *a == p => c,
                _ => return None,
            },
            _ => return None,
        };
        let Sel::Choose {
            chooser: PlayerRef::Iterated,
            filter: Filter::And(parts),
            count: Value::Const(1),
            up_to: false,
            store: None,
        } = choose
        else {
            return None;
        };
        let json = parts.iter().find_map(|p| match p {
            Filter::Custom(n) => n.strip_prefix(ONE_OF_EACH),
            _ => None,
        })?;
        let o: OneOfEach = serde_json::from_str(json).ok()?;
        // (Each pick knows all the kinds, to leave a permanent for each of the later ones, and
        // what was picked for the earlier ones.)
        let same = |k: &Vec<Filter>| format!("{k:?}") == format!("{:?}", o.kinds);
        if o.slot != i || o.picked != prev || !kinds.as_ref().is_none_or(same) {
            return None;
        }
        kinds = Some(o.kinds);
        prev = Some(*var);
    }
    let kinds = kinds?;
    (prev == Some(*sv) && kinds.len() == stores.len()).then_some(kinds)
}

impl Renderer<'_> {
    /// The instruction, if this module words it.
    pub(crate) fn effect_terms(&mut self, e: &Effect) -> Option<String> {
        // "Then exile all other Nightmare tokens you control" (after creating a token):
        // other than the tokens just created (`patterns/other_than_created.rs`), worded
        // as "other".
        let not_created = |f: &Filter| {
            matches!(f, Filter::Not(n) if matches!(n.as_ref(),
                Filter::In(s) if matches!(s.as_ref(), Sel::Var(v) if *v == vars::CREATED)))
        };
        let other = |v: &[Filter]| -> Option<Sel> {
            v.iter().any(not_created).then(|| {
                Sel::All(Filter::And(
                    v.iter()
                        .map(|f| {
                            if not_created(f) {
                                Filter::Other
                            } else {
                                f.clone()
                            }
                        })
                        .collect(),
                ))
            })
        };
        match e {
            Effect::Exile {
                what: Sel::All(Filter::And(v)),
                face_down,
                link,
            } if other(v).is_some() => {
                return Some(self.effect(&Effect::Exile {
                    what: other(v)?,
                    face_down: *face_down,
                    link: *link,
                }));
            }
            Effect::Destroy {
                what: Sel::All(Filter::And(v)),
                no_regen,
            } if other(v).is_some() => {
                return Some(self.effect(&Effect::Destroy {
                    what: other(v)?,
                    no_regen: *no_regen,
                }));
            }
            Effect::SacrificeObjects {
                what: Sel::All(Filter::And(v)),
            } if other(v).is_some() => {
                return Some(self.effect(&Effect::SacrificeObjects { what: other(v)? }));
            }
            Effect::AddCounters {
                what: Sel::All(Filter::And(v)),
                kind,
                n,
            } if other(v).is_some() => {
                return Some(self.effect(&Effect::AddCounters {
                    what: other(v)?,
                    kind: kind.clone(),
                    n: n.clone(),
                }));
            }
            _ => {}
        }
        match e {
            // "For each color, return up to one target creature card of that color from
            // your graveyard to your hand": five targets, one of each color (CR 105.1).
            Effect::Move {
                what: Sel::Union(v),
                to,
            } if to.zone == ZoneKind::Hand && self.one_target_of_each_color(v).is_some() => {
                let rest = self.one_target_of_each_color(v)?;
                let parts: Vec<Filter> = match &rest {
                    Filter::And(f) => f.clone(),
                    other => vec![other.clone()],
                };
                let from_your_graveyard = parts
                    .iter()
                    .any(|x| matches!(x, Filter::InZone(ZoneKind::Graveyard)))
                    && parts
                        .iter()
                        .any(|x| matches!(x, Filter::OwnedBy(PlayerRel::You)));
                if !from_your_graveyard {
                    return None;
                }
                let kind = Filter::and(
                    parts
                        .into_iter()
                        .filter(|x| !matches!(x, Filter::InZone(_) | Filter::OwnedBy(_)))
                        .collect(),
                );
                let n = self.noun(&kind, Num::One);
                for t in v {
                    if let Sel::Target(i) = t {
                        if let Some(x) = self.introduced.get_mut(*i as usize) {
                            *x = true;
                        }
                    }
                }
                Some(format!(
                    "for each color, return up to one target {n} of that color from your graveyard to your hand"
                ))
            }
            // "Target player sacrifices an artifact and a land of their choice."
            Effect::AsPlayer { who, effect } => {
                let Effect::ForEachPlayer {
                    who: PlayerRef::You,
                    effect: inner,
                } = effect.as_ref()
                else {
                    return None;
                };
                let kinds = one_of_each_sacrifice(inner)?;
                let w = self.player(who, Case::Subj);
                Some(self.sacrifice_one_of_each(&w, &kinds))
            }
            // "Each player's life total becomes the number of creatures they control."
            Effect::ForEachPlayer {
                who: PlayerRef::EachPlayer,
                effect: inner,
            } if matches!(
                inner.as_ref(),
                Effect::SetLife {
                    who: PlayerRef::Iterated,
                    n: Value::Count(_)
                }
            ) =>
            {
                let Effect::SetLife {
                    n: Value::Count(f), ..
                } = inner.as_ref()
                else {
                    return None;
                };
                let n = self.noun(f, Num::Many);
                Some(format!(
                    "each player's life total becomes the number of {n}"
                ))
            }
            // "Each player sacrifices an artifact, a creature, ... of their choice."
            Effect::ForEachPlayer { who, effect } => {
                let kinds = one_of_each_sacrifice(effect)?;
                let w = self.player(who, Case::Subj);
                Some(self.sacrifice_one_of_each(&w, &kinds))
            }
            // "For each of those tokens, you may attach an Equipment you control to it."
            Effect::ForEach {
                sel: sel @ Sel::Var(vars::CREATED),
                var,
                effect,
            } => {
                self.var_defs.push((*var, sel.clone(), false));
                let saved = self.for_each_subject.replace("it".into());
                let t = self.effect(effect);
                self.for_each_subject = saved;
                Some(format!(
                    "{{opt:for each of {{alt:them|those tokens}},}} {t}"
                ))
            }
            // "Unattach all Equipment from target creature."
            Effect::ForEach { sel, var, effect } => {
                let Effect::Unattach {
                    what: Sel::All(Filter::And(parts)),
                } = effect.as_ref()
                else {
                    return None;
                };
                let affected =
                    |p: &Filter| matches!(p, Filter::Custom(n) if n == "attached_to_affected");
                if !parts.iter().any(affected) {
                    return None;
                }
                let rest = Filter::and(parts.iter().filter(|p| !affected(p)).cloned().collect());
                let _ = var;
                let n = self.noun(&rest, Num::Many);
                let from = self.sel(sel, Case::Obj);
                Some(format!("unattach all {n} from {from}"))
            }
            // "If it's paired with a creature, that creature also gets +2/+2 until end of
            // turn."
            Effect::Modify {
                what: Sel::All(Filter::Custom(n)),
                mods,
                duration,
            } if n == crate::kw::soulbond::PAIRED_WITH_TARGET => {
                let other = Effect::Modify {
                    what: Sel::All(Filter::And(vec![Filter::Custom(n.clone())])),
                    mods: mods.clone(),
                    duration: duration.clone(),
                };
                let s = self.effect(&other);
                Some(format!("if it's paired with a creature, {s}"))
            }
            // "At the beginning of the next end step, exile that token unless ~ is your
            // Ring-bearer": an instruction done if a condition is false.
            Effect::If {
                cond: Condition::Not(c),
                then,
                otherwise,
            } if matches!(otherwise.as_ref(), Effect::Noop)
                && matches!(
                    c.as_ref(),
                    Condition::SelMatches(Sel::This, Filter::Custom(_))
                ) =>
            {
                let neg = self.condition(&Condition::Not(c.clone()));
                let pos = self.condition(c);
                let x = self.effect(then);
                Some(format!("{{alt:if {neg}, {x}|{x} unless {pos}}}"))
            }
            // "If the top card of target player's graveyard is a creature card, put that
            // card on top of that player's library."
            Effect::Seq(v) if v.len() == 2 => {
                let [Effect::Store {
                    var,
                    sel: Sel::All(Filter::And(f)),
                }, Effect::If {
                    cond: Condition::Compare(Value::Count(Filter::And(g)), Cmp::Ge, Value::Const(1)),
                    then,
                    otherwise,
                }] = v.as_slice()
                else {
                    return None;
                };
                let top = |x: &Filter| matches!(x, Filter::Custom(n) if n == crate::kw::hand_graveyard_actions::TOP_OF_GRAVEYARD);
                if !f.iter().any(top) || !matches!(otherwise.as_ref(), Effect::Noop) {
                    return None;
                }
                let Effect::Move {
                    what: Sel::Var(w),
                    to,
                } = then.as_ref()
                else {
                    return None;
                };
                let key = |x: &Filter| format!("{x:?}");
                // The condition's quality: what the stored card's filter doesn't say.
                let extra: Vec<Filter> = g
                    .iter()
                    .filter(|x| !f.iter().any(|y| key(y) == key(x)))
                    .cloned()
                    .collect();
                if w != var
                    || !f.iter().all(|y| g.iter().any(|x| key(x) == key(y)))
                    || extra.is_empty()
                {
                    return None;
                }
                let owner = f.iter().find_map(|x| match x {
                    Filter::OwnedBy(r) => Some(*r),
                    _ => None,
                })?;
                let p = self.rel_possessive(owner, Num::One);
                let mut q = extra;
                q.push(Filter::Card);
                let n = self.noun_det(&Filter::and(q), Det::A);
                let d = self.destination_phrase(to, false, false);
                Some(format!(
                    "if the top card of {p} graveyard is {n}, put that card {d}"
                ))
            }
            // "You may draw an additional card if ~ is enchanted": the choice and the
            // condition, either way round.
            Effect::May { who, effect } => {
                let Effect::If {
                    cond,
                    then,
                    otherwise,
                } = effect.as_ref()
                else {
                    return None;
                };
                if !matches!(otherwise.as_ref(), Effect::Noop)
                    || !matches!(cond, Condition::SelMatches(Sel::This, _))
                {
                    return None;
                }
                let c = self.condition(cond);
                let m = self.effect(&Effect::May {
                    who: who.clone(),
                    effect: then.clone(),
                });
                Some(format!("{{alt:if {c}, {m}|{m} if {c}}}"))
            }
            _ => None,
        }
    }

    fn sacrifice_one_of_each(&mut self, who: &str, kinds: &[Filter]) -> String {
        let saved = std::mem::replace(&mut self.default_head, Some("permanent"));
        let items: Vec<String> = kinds.iter().map(|k| self.noun_det(k, Det::A)).collect();
        self.default_head = saved;
        let items = join_list(&items, "and");
        // "Sacrifice a creature, an artifact, and a land."
        if who == "you" {
            return format!("sacrifice {items}");
        }
        format!("{who} sacrifices {items} {{opt:of their choice}}")
    }

    /// "Choose target opponent who ... as you activate this ability." before the
    /// instructions, for each target they never refer to: the target is chosen and does
    /// nothing else (CR 115.1, 601.2c).
    pub(crate) fn choose_unmentioned_targets(&mut self, s: String) -> String {
        let missing: Vec<usize> = (0..self.targets.len())
            .filter(|i| !self.introduced[*i])
            .collect();
        if missing.is_empty() {
            return s;
        }
        let mut pre = Vec::new();
        let mut s = s;
        for i in missing {
            let chooser = self.targets[i].chosen_by.take();
            let t = self.target_mention(i as u8, Case::Obj);
            let verb = match &chooser {
                Some(p) => {
                    let w = self.player(p, Case::Subj);
                    format!("{w} chooses")
                }
                None => "choose".to_string(),
            };
            // "That player chooses target player ... The first player may ...": the
            // chooser is the first of the two players named.
            if matches!(chooser, Some(PlayerRef::TriggerPlayer)) {
                s = s.replacen(
                    "{alt:that player|they|the player}",
                    "{alt:that player|they|the player|the first player}",
                    1,
                );
            }
            self.targets[i].chosen_by = chooser;
            pre.push((verb, t));
        }
        // "Choose target player and another target player."
        if pre.len() > 1 && pre.iter().all(|(v, _)| v == "choose") {
            let ts: Vec<String> = pre.iter().map(|(_, t)| t.clone()).collect();
            let apart: Vec<String> = pre.iter().map(|(v, t)| format!("{v} {t}.")).collect();
            return format!(
                "{{alt:choose {}.|{}}} {s}",
                join_list(&ts, "and"),
                apart.join(" ")
            );
        }
        let pre: Vec<String> = pre.iter().map(|(v, t)| format!("{v} {t}.")).collect();
        format!("{} {s}", pre.join(" "))
    }

    /// A player quality worded as the comparison with another player: "who has more life
    /// than you do", "who controls more lands than they do and is their opponent".
    pub(crate) fn player_quality_terms(&mut self, pf: &PlayerFilter) -> Option<String> {
        match pf {
            PlayerFilter::Life(Cmp::Gt, v) => {
                let Value::LifeTotal(p) = v.as_ref() else {
                    return None;
                };
                let w = self.player(p, Case::Subj);
                Some(format!("who has more life than {w}"))
            }
            PlayerFilter::HandSize(Cmp::Ge, v) => {
                let Value::Sum(parts) = v.as_ref() else {
                    return None;
                };
                let [Value::HandSize(p), Value::Const(k)] = parts.as_slice() else {
                    return None;
                };
                let w = self.player(p, Case::Subj);
                Some(format!(
                    "who has at least {} more cards in hand than {w}",
                    number_word(*k)
                ))
            }
            PlayerFilter::HandSize(Cmp::Gt, v) => {
                let Value::HandSize(p) = v.as_ref() else {
                    return None;
                };
                let w = self.player(p, Case::Subj);
                Some(format!("who has more cards in hand than {w}"))
            }
            PlayerFilter::Controls(f, Cmp::Gt, v) => {
                let Value::Count(g) = v.as_ref() else {
                    return None;
                };
                let Filter::And(gv) = g else {
                    return None;
                };
                let p = gv.iter().find_map(|x| match x {
                    Filter::ControlledBy(r) => Some(Err(*r)),
                    Filter::ControlledByPlayer(r) => Some(Ok(r.as_ref().clone())),
                    _ => None,
                })?;
                let rest: Vec<Filter> = gv
                    .iter()
                    .filter(|x| {
                        !matches!(x, Filter::ControlledBy(_) | Filter::ControlledByPlayer(_))
                    })
                    .cloned()
                    .collect();
                if format!("{:?}", Filter::and(rest)) != format!("{:?}", f.as_ref()) {
                    return None;
                }
                let n = self.noun(f, Num::Many);
                let w = match p {
                    Ok(p) => self.player(&p, Case::Subj),
                    Err(r) => self.rel_subject(r),
                };
                Some(format!("who controls more {n} than {w}"))
            }
            // "who has more life than you do as you activate this ability".
            PlayerFilter::AsChosen(x) => {
                let q = self.player_quality_terms(x)?;
                Some(format!("{q} do as you activate this ability"))
            }
            // "who controls more lands than they do and is their opponent".
            PlayerFilter::And(v) => {
                let [PlayerFilter::OpponentOf(r), q] = v.as_slice() else {
                    return None;
                };
                let q = format!("{} do", self.player_quality_terms(q)?);
                let p = self.player(r, Case::Poss);
                Some(format!("{q} and {{opt:that player}} is {p} opponent"))
            }
            _ => None,
        }
    }

    /// "∞ — [ability]": as long as the permanent is harnessed, it has the ability
    /// (CR 702.186b).
    pub(crate) fn infinity_static(&mut self, s: &StaticAbility) -> Option<String> {
        let Some(Condition::SelMatches(Sel::This, Filter::Custom(n))) = &s.condition else {
            return None;
        };
        if n != crate::kwa::harness::HARNESSED {
            return None;
        }
        let StaticEffect::Continuous {
            affected: Filter::Source,
            mods,
        } = &s.effect
        else {
            return None;
        };
        let [Modification::AddAbility(a)] = mods.as_slice() else {
            return None;
        };
        let line = self.ability(a);
        Some(format!("∞ — {line}"))
    }
}

impl Renderer<'_> {
    /// The quality five targets share when they are up to one of each of the five colors
    /// (white, blue, black, red, green, in that order), all different: "for each color, ...
    /// up to one target creature card of that color".
    fn one_target_of_each_color(&self, v: &[Sel]) -> Option<Filter> {
        const ORDER: [Color; 5] = [
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ];
        if v.len() != 5 {
            return None;
        }
        let mut rest: Option<String> = None;
        let mut shared = None;
        let mut earlier = Vec::new();
        for (k, s) in v.iter().enumerate() {
            let Sel::Target(i) = s else {
                return None;
            };
            let t = self.targets.get(*i as usize)?;
            if !matches!((&t.min, &t.max), (Value::Const(0), Value::Const(1))) {
                return None;
            }
            // One word "target": no two of them are the same card (CR 115.3).
            if t.distinct_from != earlier {
                return None;
            }
            earlier.push(*i);
            let TargetKind::Object(Filter::And(f)) = &t.what else {
                return None;
            };
            if !f
                .iter()
                .any(|x| matches!(x, Filter::Color(c) if *c == ORDER[k]))
            {
                return None;
            }
            let others = Filter::and(
                f.iter()
                    .filter(|x| !matches!(x, Filter::Color(_)))
                    .cloned()
                    .collect(),
            );
            let d = format!("{others:?}");
            if rest.as_ref().is_some_and(|r| *r != d) {
                return None;
            }
            rest = Some(d);
            shared = Some(others);
        }
        shared
    }
}
