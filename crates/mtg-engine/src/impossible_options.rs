//! CR 608.2d: a player who chooses among the options an effect offers as it resolves
//! "can't choose an option that's illegal or impossible" (drawing from an empty library
//! isn't impossible, CR 121.3). For `Effect::ChooseOne` ("you and defending player each
//! discard a card or sacrifice a permanent", Eumidian Wastewaker: "If one of those players
//! can't discard a card (such as by having no cards in hand), that player must sacrifice a
//! permanent."), the options a player can't carry out at all aren't offered while another
//! option can be. A villainous choice is the exception (CR 701.55b; `kwa/villainous.rs`
//! asks its own question).
//!
//! An option counts as impossible only when its words are the instruction itself (not a word
//! such as "self" whose consequences follow it, which can always be chosen: Feed the
//! Machine's ruling) and every instruction in it is one this module
//! knows to be impossible now — discarding or sacrificing N with fewer than N that could be
//! discarded or sacrificed (Remorseless Punishment's ruling: "The player can’t choose to
//! discard two cards unless they have at least two cards in hand."), dealing damage to a
//! permanent to be chosen when there is none (Curse of the Pierced Heart's "a planeswalker
//! that player controls", whose words are what the instruction is done to), putting a counter on
//! what can't have it (614.17, "your choice of a +1/+1 counter or a flying counter") — besides bookkeeping
//! (`Store`, `Noop`). Anything else is treated as possible (register
//! `impossible-choice-options-not-offered`).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::*;

/// Whether `e` is known to be impossible to perform now (see the module docs).
fn impossible(g: &mut Game, e: &Effect, ctx: &Ctx) -> bool {
    match e {
        Effect::Seq(v) => {
            let mut any = false;
            for x in v {
                match x {
                    Effect::Store { .. } | Effect::StoreValue { .. } | Effect::Noop => {}
                    x if impossible(g, x, ctx) => any = true,
                    _ => return false,
                }
            }
            any
        }
        Effect::AsPlayer { who, effect } => match g.eval_player(who, ctx) {
            Some(p) => {
                let mut c = ctx.clone();
                c.controller = p;
                impossible(g, effect, &c)
            }
            None => false,
        },
        Effect::Discard { who, n, filter, .. } => {
            let n = g.eval_value(n, ctx);
            g.eval_players(who, ctx).into_iter().all(|p| {
                let hand = &g.player(p).hand;
                let able = hand
                    .iter()
                    .filter(|c| g.obj(**c).is_card() && g.matches(**c, filter, ctx))
                    .count();
                (able as i64) < n
            })
        }
        Effect::Sacrifice { who, filter, count } => {
            let n = g.eval_value(count, ctx);
            let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
            g.eval_players(who, ctx).into_iter().all(|p| {
                let mut pctx = ctx.clone();
                pctx.iter_player = Some(p);
                let able = g
                    .objects_matching(filter, &pctx)
                    .into_iter()
                    .filter(|o| {
                        g.obj(*o).controller == p && !g.sacrifice_forbidden(*o, cause.as_ref())
                    })
                    .count();
                (able as i64) < n
            })
        }
        // "~ deals 1 damage to that player or a planeswalker that player controls": to a
        // permanent to be chosen of which there is none.
        Effect::DealDamage {
            to: Sel::Choose { filter, .. },
            ..
        } => g.objects_matching(filter, ctx).is_empty(),
        // "... enters with your choice of a +1/+1 counter or a flying counter on it" (Tizerus
        // Charger) while an opponent controls Blightbeetle, as riot's rulings say of a creature
        // that can't have +1/+1 counters put on it ("it gains haste").
        Effect::EnterWithCounters { kind, .. } => ctx.source.is_some_and(|o| {
            crate::counter_rules::counters_prevented_entering(g, o, ctx.controller, kind)
        }),
        Effect::AddCounters { what, kind, .. } if !crate::simultaneous::has_choice(what) => {
            let on = g.eval_sel(what, ctx);
            !on.is_empty()
                && on.iter().all(|e| {
                    e.object()
                        .is_some_and(|o| crate::counter_rules::counters_prevented(g, o, kind))
                })
        }
        _ => false,
    }
}

/// Whether the option's words are the instruction itself ("discard a card", "sacrifice a
/// permanent"), not a word whose consequences the text gives afterward ("chooses self or
/// others. If that player chooses self, ...", Feed the Machine: "The targeted player may
/// choose “self” even if they can’t perform the resulting action."). Only such an option
/// is an impossible choice when its instruction can't be done.
fn names_its_instruction(label: &str) -> bool {
    let first = label.split_whitespace().next().unwrap_or("").to_lowercase();
    matches!(
        first.as_str(),
        "discard" | "discards" | "sacrifice" | "sacrifices"
    ) || label.starts_with("a planeswalker ")
        || label.ends_with(" counter")
        || label.ends_with(" counters")
}

/// Whether `p` may choose to do what an effect says they may: not when it's known to be
/// impossible (CR 608.2d). ("If the permanent is tapped as the ability resolves, the opponent
/// can't choose to tap it [...] if it's no longer on the battlefield as the ability resolves,
/// they can't choose to tap it", Charismatic Conqueror's ruling.) What's impossible is having a
/// card cast that can't be cast now (a copy there is none of, a card another effect forbids to
/// cast, one with no legal target: CR 608.2g), and what [`nothing_to_do`] knows. For "each
/// player may", what those who accept do is what's offered.
pub fn can_be_done(g: &mut Game, p: PlayerId, e: &Effect, ctx: &Ctx) -> bool {
    match e {
        Effect::CastCard { what, free, .. } if !crate::simultaneous::has_choice(what) => g
            .resolve_objects(what, &mut ctx.clone())
            .into_iter()
            .any(|o| crate::casting::could_cast_during_resolution(g, p, o, *free)),
        Effect::Custom(n) if n == crate::scry_rules::OPT_IN => {
            let Some(step) = crate::prompts::offered_to_each(g, ctx) else {
                return true;
            };
            let mut ctx = ctx.clone();
            ctx.iter_player = Some(p);
            crate::draw_rules::can_choose(g, &step, &ctx) && !nothing_to_do(g, &step, &ctx)
        }
        _ => !nothing_to_do(g, e, ctx),
    }
}

/// The objects `sel` names, unless they're still to be chosen or what it names isn't known.
/// (Something can be done to "each creature you control" though there are none: Tempt with Glory.)
fn named(g: &mut Game, sel: &Sel, ctx: &Ctx) -> Option<Vec<ObjectId>> {
    match sel {
        Sel::Var(v) if !ctx.vars.contains_key(v) => None,
        Sel::This
        | Sel::Target(_)
        | Sel::Var(_)
        | Sel::TriggerObject
        | Sel::TriggerSpell
        | Sel::AttachedTo
        | Sel::All(Filter::In(_)) => Some(g.resolve_objects(sel, &mut ctx.clone())),
        _ => None,
    }
}

/// The permanents among [`named`] that are still there.
fn permanents(g: &mut Game, sel: &Sel, ctx: &Ctx) -> Option<Vec<ObjectId>> {
    let mut v = named(g, sel, ctx)?;
    v.retain(|o| g.is_live(*o) && g.obj(*o).on_battlefield() && !g.obj(*o).phased_out);
    Some(v)
}

/// Whether nothing `e` says can be done now (CR 608.2d): what it's about has left, or can't have
/// it done to it. Instructions this doesn't know can be done.
fn nothing_to_do(g: &mut Game, e: &Effect, ctx: &Ctx) -> bool {
    let nobody = |g: &mut Game, sel: &Sel, able: &dyn Fn(&Game, ObjectId) -> bool| {
        permanents(g, sel, ctx).is_some_and(|v| !v.into_iter().any(|o| able(g, o)))
    };
    match e {
        Effect::Seq(v) => nothing_in_sequence(g, v, ctx),
        Effect::OneMove(inner) => nothing_to_do(g, inner, ctx),
        Effect::Custom(n) if n == crate::dice::REROLL_STORED => !crate::dice::has_stored(g, ctx),
        Effect::AsPlayer { who, effect } => match g.eval_player(who, ctx) {
            Some(p) => {
                let mut c = ctx.clone();
                c.controller = p;
                nothing_to_do(g, effect, &c)
            }
            None => false,
        },
        Effect::Fight { a, b } => [a, b].into_iter().any(|s| match s {
            // (Two creatures fight: the one something else names, Grothama, All-Devouring.)
            Sel::All(_) => g.resolve_objects(s, &mut ctx.clone()).is_empty(),
            s => nobody(g, s, &|g, o| g.obj(o).chars.is_creature()),
        }),
        Effect::Destroy { what, .. } => nobody(g, what, &|g, o| {
            !g.obj(o).chars.has_keyword(KeywordKind::Indestructible)
        }),
        Effect::Tap { what } => nobody(g, what, &|g, o| !g.obj(o).tapped),
        Effect::Untap { what } => nobody(g, what, &crate::draw_rules::could_untap),
        Effect::Transform { what } => nobody(g, what, &crate::transform_rules::can_transform),
        Effect::Modify { what, .. }
        | Effect::BecomeCopy { what, .. }
        | Effect::BecomeCopyExcept { what, .. } => {
            // (A permanent that's entering becomes a copy as it does, Cursed Mirror.)
            let here = |g: &Game, o: ObjectId| g.is_live(o) || !g.obj(o).on_battlefield();
            match what {
                Sel::This if ctx.source.is_some_and(|s| here(g, s)) => false,
                _ => nobody(g, what, &|_, _| true),
            }
        }
        Effect::AddRestriction {
            restriction: Restriction::AssignsNoCombatDamage(Filter::In(what)),
            ..
        } => nobody(g, what, &|_, _| true),
        Effect::PutEventCounters { to, .. } => {
            let kinds = ctx.event.as_ref().map(|e| &e.counters);
            nobody(g, to, &|g, o| {
                kinds.is_some_and(|k| {
                    (k.iter()).any(|(k, _)| !crate::counter_rules::counters_prevented(g, o, k))
                })
            })
        }
        Effect::AddCounters { what, kind, .. } => {
            let players = match named(g, what, ctx) {
                Some(_) => g.eval_sel(what, ctx).iter().any(|e| e.object().is_none()),
                None => true,
            };
            !players
                && !g
                    .eval_sel(what, ctx)
                    .iter()
                    .filter_map(|e| e.object())
                    .any(|o| g.is_live(o) && !crate::counter_rules::counters_prevented(g, o, kind))
        }
        // (An object's counters aren't moved onto itself, CR 122.5.)
        Effect::MoveCounters { from, to, kind, .. } => {
            let has = |g: &Game, o: ObjectId| match kind {
                Some(k) => g.obj(o).counter(k) > 0,
                None => g.obj(o).counters.values().any(|n| *n > 0),
            };
            let from = permanents(g, from, ctx);
            let to = permanents(g, to, ctx);
            from.as_ref().is_some_and(|v| !v.iter().any(|o| has(g, *o)))
                || to.as_ref().is_some_and(|v| v.is_empty())
                || matches!((&from, &to), (Some(a), Some(b)) if a.len() == 1 && a == b)
        }
        Effect::Attach { what, to } => {
            let Some(what) = permanents(g, what, ctx) else {
                return false;
            };
            if named(g, to, ctx).is_none() {
                return what.is_empty();
            }
            let to = g.eval_sel(to, ctx);
            let there = |g: &Game, e: &Entity| match e {
                Entity::Object(o) => g.is_live(*o) && g.obj(*o).on_battlefield(),
                Entity::Player(p) => g.player(*p).in_game(),
            };
            !what.iter().any(|o| {
                to.iter().any(|t| {
                    there(g, t)
                        && g.obj(*o).attached_to != Some(*t)
                        && crate::attach::can_attach(g, *o, *t)
                })
            })
        }
        Effect::GainControl { what, who, .. } => match g.eval_player(who, ctx) {
            Some(p) => {
                !g.player(p).in_game()
                    || nobody(g, what, &|g, o| {
                        !crate::prohibitions::control_gain_prohibited(g, o, g.obj(o).controller, p)
                    })
            }
            None => true,
        },
        Effect::ExchangeControl { a, b } => {
            named(g, a, ctx).is_some()
                && named(g, b, ctx).is_some()
                && !crate::control_change::can_exchange(g, a, b, ctx)
        }
        Effect::ExchangeLifeTotals { a, b } => {
            match (g.eval_player(a, ctx), g.eval_player(b, ctx)) {
                (Some(a), Some(b)) => !crate::life_totals::can_exchange_life_totals(g, a, b),
                _ => true,
            }
        }
        Effect::LoseLife { who, .. } => {
            let who = g.eval_players(who, ctx);
            !who.into_iter()
                .any(|p| g.player(p).in_game() && !g.cant_lose_life(p))
        }
        // (Damage is dealt to creatures, planeswalkers, battles and players, CR 120.1.)
        Effect::DealDamage { to, .. } if named(g, to, ctx).is_some() => {
            let to = g.eval_sel(to, ctx);
            !to.into_iter()
                .any(|e| e.object().is_none_or(|o| g.is_live(o)) && g.valid_damage_recipient(e))
        }
        Effect::KeywordAction {
            action: KeywordAction::Suspect,
            what,
            ..
        } => nobody(g, what, &crate::kwa::suspect_detain::could_suspect),
        Effect::KeywordActionEx(s) if s.action == KeywordAction::Suspect => {
            nobody(g, &s.what, &|g, o| match s.undo {
                true => g.obj(o).suspected,
                false => crate::kwa::suspect_detain::could_suspect(g, o),
            })
        }
        Effect::Move { what, to } if to.zone == ZoneKind::Battlefield => {
            nothing_enters(g, what, to, ctx)
        }
        _ => false,
    }
}

/// [`nothing_to_do`] for one instruction after the other: no part of it can be done, or the
/// first, which the rest follows from, puts onto the battlefield what can't enter ("you may put
/// it onto the battlefield and return ~ to its owner's hand", Unexpected Results, whose ruling
/// has the return happen "only if you put that land card onto the battlefield").
fn nothing_in_sequence(g: &mut Game, v: &[Effect], ctx: &Ctx) -> bool {
    let mut ctx = ctx.clone();
    let mut none = false;
    for x in v {
        match x {
            Effect::Store { var, sel } => match named(g, sel, &ctx) {
                Some(_) => {
                    let found = g.eval_sel(sel, &ctx);
                    ctx.vars.insert(*var, found);
                }
                None => {
                    let Sel::Choose { filter, .. } = sel else {
                        return none;
                    };
                    // (What can be done to none of those it may be is impossible.)
                    let any = g.objects_matching(filter, &ctx);
                    let several = |x: &Effect| {
                        matches!(
                            x,
                            Effect::Attach { .. }
                                | Effect::MoveCounters { .. }
                                | Effect::ExchangeControl { .. }
                        )
                    };
                    if !any.is_empty() && v.iter().any(several) {
                        return none;
                    }
                    none |= any.is_empty();
                    let any = any.into_iter().map(Entity::Object).collect();
                    ctx.vars.insert(*var, any);
                }
            },
            Effect::StoreValue { .. } | Effect::Noop => {}
            // What's done "if you do".
            Effect::If {
                cond: Condition::PrevHappened | Condition::PrevChosen,
                otherwise,
                ..
            } if none && matches!(**otherwise, Effect::Noop) => {}
            x if nothing_to_do(g, x, &ctx) => {
                if matches!(x, Effect::Move { .. }) {
                    return true;
                }
                none = true;
            }
            _ => return false,
        }
    }
    none
}

/// Whether none of what an instruction puts onto the battlefield could enter: it isn't there, or
/// something says it can't, or it's an Aura without anything it could enchant (CR 303.4g,
/// 303.4i).
fn nothing_enters(g: &mut Game, what: &Sel, to: &Destination, ctx: &Ctx) -> bool {
    if to.face_down {
        return false;
    }
    let cards = match what {
        Sel::Choose { filter, .. } => g.objects_matching(filter, ctx),
        what => match named(g, what, ctx) {
            Some(v) => v,
            None => return false,
        },
    };
    let controller = to.controller.as_ref();
    let controller = controller.and_then(|c| g.eval_player(c, ctx));
    let host = match &to.attached_to {
        Some(s) if named(g, s, ctx).is_none() => return cards.is_empty(),
        Some(s) => Some(g.eval_sel(s, ctx).first().copied()),
        None => None,
    };
    !cards.into_iter().any(|c| {
        // ("That card", which the same effect exiled.)
        let c = g.current(c);
        g.is_live(c)
            && !g.obj(c).on_battlefield()
            && crate::attach::could_enter_attached(g, c, controller, host)
    })
}

/// The indices of the options of an `Effect::ChooseOne` its chooser may choose now: those
/// not known to be impossible, or all of them if every one is (CR 608.2d; then the chosen
/// one does as much as it can, CR 609.3).
pub fn choosable(g: &mut Game, options: &[(String, Effect)], ctx: &Ctx) -> Vec<usize> {
    let ok: Vec<usize> = (0..options.len())
        .filter(|i| {
            let (label, e) = &options[*i];
            !(names_its_instruction(label) && impossible(g, e, ctx))
        })
        .collect();
    if ok.is_empty() {
        (0..options.len()).collect()
    } else {
        ok
    }
}

/// "Destroy the creature with the least power. [...] If two or more creatures are tied for
/// least power, you choose one of them." (Drop of Honey, Porphyry Nodes): when a player
/// chooses as the destruction is performed which permanents it destroys (`Sel::Choose`),
/// only permanents that can be destroyed may be chosen: not one with indestructible
/// (CR 702.12b). With none, nothing is destroyed (their rulings: "If one of the creatures
/// with the least power has indestructible, you must destroy one without indestructible. If
/// all creatures with the least power have indestructible, you don't destroy any
/// creature."; interpretation `chosen-permanents-to-destroy-can-be-destroyed`). Any other
/// selection is returned unchanged.
pub fn destroyable_choice(what: &Sel) -> std::borrow::Cow<'_, Sel> {
    match what {
        Sel::Choose {
            chooser,
            filter,
            count,
            up_to,
            store,
        } => std::borrow::Cow::Owned(Sel::Choose {
            chooser: chooser.clone(),
            filter: Filter::and(vec![
                filter.clone(),
                Filter::not(Filter::HasKeyword(
                    crate::keywords::KeywordKind::Indestructible,
                )),
            ]),
            count: count.clone(),
            up_to: *up_to,
            store: store.clone(),
        }),
        _ => std::borrow::Cow::Borrowed(what),
    }
}
