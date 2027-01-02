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
//! that player controls", whose words are what the instruction is done to), exiling a card or
//! permanent for a time when there is none to choose or the chosen target is illegal (Cloak and
//! Dagger, Entwined's "a nonland card from their hand or the chosen creature"), tapping a tapped
//! permanent, untapping one that's untapped or "can't become untapped" (Pestermite's "tap or
//! untap"; Frozen in Ice), putting a counter on what can't have it (Jinxed Choker's "put a
//! charge counter on this artifact or remove one from it" under Solemnity; with none to remove
//! the compiled effect offers no choice) or can't have that kind (Reluctant Role Model's "a
//! flying, lifelink, or +1/+1 counter" and Blightbeetle), moving one from what has none or onto
//! what can't have it (`draw_rules::can_put_counters`), exiling, moving or destroying what has
//! left the zone it was in (`draw_rules::something_to_move`), transforming, attaching or
//! changing such an object or one that can't change that way (`draw_rules::something_to_change`),
//! destroying, countering or copying what can't be (`draw_rules::something_it_can_affect`),
//! turning a face-up creature face up (Experimental Lab), returning one of no cards or unlocking
//! one of no locked doors (Ghostly Dancers) — besides bookkeeping (`Store`, `Noop`). Anything else
//! is treated as possible (register `impossible-choice-options-not-offered`).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::Entity;

/// Whether `e` is known to be impossible to perform now (see the module docs).
pub(crate) fn impossible(g: &Game, e: &Effect, ctx: &Ctx) -> bool {
    // "Put a charge counter on this artifact or remove one from it".
    if crate::draw_rules::can_put_counters(g, e, ctx) == Some(false) {
        return true;
    }
    // "Return it to its owner's hand", "transform it" of what has left.
    if crate::draw_rules::something_there(g, e, ctx) == Some(false) {
        return true;
    }
    match e {
        Effect::Seq(v) => {
            let mut any = false;
            // ("Exile it and put three time counters on it": of what's gone, "it" is then nothing.)
            let mut ctx = std::borrow::Cow::Borrowed(ctx);
            for x in v {
                match x {
                    Effect::Store { var, sel } if any && !matches!(sel, Sel::Choose { .. }) => {
                        let found = g.eval_sel(sel, &ctx);
                        ctx.to_mut().vars.insert(*var, found);
                    }
                    Effect::Store { .. } | Effect::StoreValue { .. } | Effect::Noop => {}
                    // "Put up to three lore counters on it": how many.
                    Effect::Choose {
                        kind: ChoiceKind::Number { .. },
                        ..
                    } => {}
                    Effect::Custom(n)
                        if n == crate::kw::hand_graveyard_actions::RECORD_THAT_MANY => {}
                    x if impossible(g, x, &ctx) => {
                        any = true;
                        if crate::draw_rules::something_to_move(g, x, &ctx).is_some() {
                            crate::draw_rules::it_after(ctx.to_mut(), true);
                        }
                    }
                    _ => return false,
                }
            }
            any
        }
        // "Move any number of counters from ~ onto other creatures".
        Effect::CountersFromAmong { to: Some(_), .. } => !crate::draw_rules::can_choose(g, e, ctx),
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
        // "Exile a nonland card from their hand or the chosen creature until ~ leaves the
        // battlefield": nothing to choose, or an illegal target (CR 608.2b).
        Effect::ExileUntil { what, .. } => match what {
            Sel::Choose { filter, .. } => g.objects_matching(filter, ctx).is_empty(),
            Sel::Target(_) => g.eval_sel(what, ctx).is_empty(),
            _ => false,
        },
        // "Tap or untap target permanent" (CR 701.26a–b).
        Effect::Tap { .. } | Effect::Untap { .. } => {
            crate::draw_rules::can_tap_or_untap(g, e, ctx) == Some(false)
        }
        // "Return an enchantment card from your graveyard to your hand or unlock a locked door
        // of a Room you control": no such card; no such door.
        Effect::Move {
            what:
                Sel::Choose {
                    filter,
                    up_to: false,
                    ..
                },
            ..
        }
        | Effect::TurnFaceUp {
            what: Sel::Choose { filter, .. },
        } => g.objects_matching(filter, ctx).is_empty(),
        // "Turn that creature face up or put a +1/+1 counter on it": a face-up creature.
        Effect::TurnFaceUp { what } => (g.eval_sel(what, ctx).into_iter())
            .all(|x| !matches!(x, Entity::Object(o) if g.is_live(o) && g.obj(o).face_down)),
        Effect::Custom(name) => {
            crate::kw::custom_effect_possible(g, name, ctx).is_some_and(|able| !able)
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
        "discard"
            | "discards"
            | "sacrifice"
            | "sacrifices"
            | "tap"
            | "untap"
            | "turn"
            | "return"
            | "unlock"
            | "put"
            | "exile"
    ) || label.starts_with("a planeswalker ")
        || label.starts_with("the chosen ")
        || (first == "a" && label.contains(" card from "))
        // "Put a flying, lifelink, or +1/+1 counter on it".
        || label.ends_with(" counter")
        || label.ends_with(" counters")
}

/// Whether the option `label` of an `Effect::ChooseOne`, which does `e`, is known to be
/// impossible now (see the module docs).
pub(crate) fn is_impossible(g: &Game, label: &str, e: &Effect, ctx: &Ctx) -> bool {
    names_its_instruction(label) && impossible(g, e, ctx)
}

/// The indices of the options of an `Effect::ChooseOne` its chooser may choose now: those
/// not known to be impossible (nor, besides, to put onto the battlefield what can't enter it:
/// Illuna, Apex of Wishes's "Put that card onto the battlefield or into your hand" of an Aura
/// with nothing to enchant), or all of them if every one is (CR 608.2d; then the chosen
/// one does as much as it can, CR 609.3). If nothing has to be chosen ("you may ..."), the
/// choice isn't offered then (`draw_rules::can_choose`).
pub fn choosable(g: &mut Game, options: &[(String, Effect)], ctx: &Ctx) -> Vec<usize> {
    let ok: Vec<usize> = (0..options.len())
        .filter(|i| {
            let (label, e) = &options[*i];
            !is_impossible(g, label, e, ctx) && !crate::draw_rules::nothing_can_enter(g, e, ctx)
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

/// "That player untaps a land they control" (Hokori, Dust Drinker; Rising Waters), "untap a
/// creature you control" (White Plume Adventurer): a permanent a player chooses as it's
/// untapped must be one that can be: a tapped one (CR 701.26b: "Only tapped permanents can be
/// untapped."), and not one that "can't become untapped". One chosen as it's tapped (`tap`)
/// must be untapped (CR 701.26a). With none, nothing happens. Any other selection is returned
/// unchanged.
pub(crate) fn turnable_choice<'a>(
    g: &Game,
    what: &'a Sel,
    tap: bool,
    ctx: &Ctx,
) -> std::borrow::Cow<'a, Sel> {
    let Sel::Choose {
        chooser,
        filter,
        count,
        up_to,
        store,
    } = what
    else {
        return std::borrow::Cow::Borrowed(what);
    };
    let mut able = g.objects_matching(filter, ctx);
    able.retain(|&o| crate::draw_rules::could_turn(g, o, tap));
    std::borrow::Cow::Owned(Sel::Choose {
        chooser: chooser.clone(),
        filter: Filter::and(vec![filter.clone(), Filter::Objects(able)]),
        count: count.clone(),
        up_to: *up_to,
        store: *store,
    })
}
