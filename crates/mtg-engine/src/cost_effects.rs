//! Whether an action performed as a cost ([`CostPart::Effect`]) can be performed in full
//! (CR 118.3: a player can't pay a cost without the necessary resources, and a cost that
//! includes an event that can't happen can't be paid, CR 614.17b-style):
//!
//! * "Exile the top four cards of your library" needs four cards in that library, "Exile
//!   the top card of your graveyard" a card in that graveyard;
//! * "Unattach ~" (CR 701.3d) needs ~ to be attached to something, and "Unattach an
//!   Equipment from ~" an Equipment attached to ~;
//! * "Put ~ on the bottom of its owner's library" needs ~ where the ability functions.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::Zone;
use crate::types::*;

/// Whether the cost action `e` can be performed in full; `None` if this module doesn't
/// judge it.
pub fn payable(g: &Game, e: &Effect, ctx: &Ctx) -> Option<bool> {
    match e {
        Effect::Move {
            what: Sel::TopOfLibrary(who, n),
            ..
        } => {
            let n = g.eval_value(n, ctx).max(0) as usize;
            Some(
                g.eval_players(who, ctx)
                    .into_iter()
                    .all(|p| g.player(p).library.len() >= n),
            )
        }
        // "Gain control of a land you don't control" (as a cost): enough such permanents.
        Effect::GainControl {
            what:
                Sel::Choose {
                    filter,
                    count,
                    up_to: false,
                    ..
                },
            ..
        } => {
            let n = g.eval_value(count, ctx).max(0) as usize;
            Some(g.objects_matching(filter, ctx).len() >= n)
        }
        Effect::Move {
            what: Sel::TopOfGraveyard(who),
            ..
        } => Some(
            g.eval_players(who, ctx)
                .into_iter()
                .all(|p| !g.player(p).graveyard.is_empty()),
        ),
        Effect::Move {
            what: Sel::This, ..
        } => Some(ctx.source.is_some_and(|s| g.is_live(s))),
        Effect::Unattach { what: Sel::This } => {
            Some(ctx.source.is_some_and(|s| can_be_unattached(g, s)))
        }
        // "Unattach Heartseeker" in an ability Heartseeker grants (`granted_by`).
        Effect::Unattach { what: Sel::All(f) } => {
            let objs = g.objects_matching(f, ctx);
            Some(!objs.is_empty() && objs.iter().all(|o| can_be_unattached(g, *o)))
        }
        // "Tap Fishing Pole": an untapped permanent (CR 701.26a).
        Effect::Tap {
            what: what @ (Sel::This | Sel::All(_)),
        } => {
            let objs = match what {
                Sel::This => ctx.source.into_iter().collect(),
                Sel::All(f) => g.objects_matching(f, ctx),
                _ => Vec::new(),
            };
            Some(
                !objs.is_empty()
                    && objs.iter().all(|o| {
                        g.is_live(*o)
                            && g.obj(*o).zone == crate::object::Zone::Battlefield
                            && !g.obj(*o).tapped
                    }),
            )
        }
        Effect::Unattach {
            what: Sel::Choose { filter, count, .. },
        } => Some(g.objects_matching(filter, ctx).len() as i64 >= g.eval_value(count, ctx)),
        // "Put a -1/-1 counter on a creature you control" (an "unless" action, Tourach's
        // Chant): a creature to put it on.
        Effect::AddCounters {
            what:
                Sel::Choose {
                    filter,
                    count,
                    up_to: false,
                    ..
                },
            kind,
            ..
        } => Some(
            g.objects_matching(filter, ctx)
                .into_iter()
                .filter(|o| !crate::counter_rules::counters_prevented(g, *o, kind))
                .count() as i64
                >= g.eval_value(count, ctx),
        ),
        // "Sacrifice that artifact" (an "unless" action, CR 118.12a): a player can
        // sacrifice only permanents they control (CR 701.21a).
        Effect::SacrificeObjects { what } => {
            let objs = g.eval_sel_objects(what, ctx);
            let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
            Some(
                !objs.is_empty()
                    && objs.iter().all(|o| {
                        g.is_live(*o)
                            && g.obj(*o).zone == crate::object::Zone::Battlefield
                            && g.obj(*o).controller == ctx.controller
                            && !g.sacrifice_forbidden(*o, cause.as_ref())
                    }),
            )
        }
        // "You may pay {1} and exile it": the object must still be there to be exiled — a
        // card a dies trigger is about can be found in the graveyard (CR 400.7, 603.10a),
        // as the exile itself finds it (`Game::resolve_sel`).
        Effect::Exile {
            what: what @ (Sel::This | Sel::TriggerObject | Sel::TriggerLki | Sel::Target(_)),
            ..
        } => {
            let follow = matches!(what, Sel::This | Sel::TriggerLki);
            let objs: Vec<_> = g
                .eval_sel(what, ctx)
                .into_iter()
                .map(|e| {
                    if follow {
                        g.follow_zone_change_trigger_object(e, ctx)
                    } else {
                        e
                    }
                })
                .filter_map(|e| e.object())
                .collect();
            Some(!objs.is_empty() && objs.iter().all(|o| g.is_live(*o)))
        }
        // "Return a basic land card from your graveyard to your hand", "exile a creature
        // card from your graveyard": as many objects as it names must be there, and
        // together if they must be ("two cards from a single graveyard", Jötun Grunt).
        Effect::Move {
            what:
                Sel::Choose {
                    filter,
                    count,
                    up_to: false,
                    ..
                },
            ..
        }
        | Effect::Exile {
            what:
                Sel::Choose {
                    filter,
                    count,
                    up_to: false,
                    ..
                },
            ..
        } => {
            let n = g.eval_value(count, ctx).max(0) as usize;
            let cands = g.objects_matching(filter, ctx);
            Some(crate::target_groups::can_choose_together(
                g, filter, &cands, n, ctx,
            ))
        }
        // "choose a creature you control" as a cost (`additional_cost_choices`): an object
        // to choose.
        Effect::Store {
            sel:
                Sel::Choose {
                    filter,
                    count,
                    up_to: false,
                    ..
                },
            ..
        } => Some(g.objects_matching(filter, ctx).len() as i64 >= g.eval_value(count, ctx)),
        // Each action of a sequence that this module judges.
        Effect::Seq(v) => {
            let judged: Vec<bool> = v.iter().filter_map(|e| payable(g, e, ctx)).collect();
            (!judged.is_empty()).then(|| judged.iter().all(|b| *b))
        }
        _ => None,
    }
}

/// After a cost paid as an effect resolved ("you may pay {1} and discard a card. If you do,
/// ... the discarded card's mana value"): the cards it discarded are "the discarded
/// cards" for the instructions after it, as a discard instruction's would be.
pub fn note_paid(g: &mut Game, cost: &crate::ability::Cost, ctx: &mut Ctx) {
    let Some(paid) = g.last_paid.take() else {
        return;
    };
    // "you may pay {2} and sacrifice an Aura ... When you sacrifice an Aura this way, ...
    // a copy of that Aura" (Three Dog, Galaxy News DJ): as they last existed.
    if !paid.sacrificed.is_empty() {
        let sacrificed = paid
            .sacrificed
            .iter()
            .map(|o| crate::types::Entity::Object(*o))
            .collect();
        ctx.set_var(crate::ability::vars::SACRIFICED, sacrificed);
    }
    // "You may tap an untapped creature you control. When you do, ... the tapped
    // creature's power" (Nihiloor): the permanents it tapped.
    if !paid.tapped.is_empty() {
        let tapped = paid
            .tapped
            .iter()
            .map(|o| crate::types::Entity::Object(*o))
            .collect();
        ctx.set_var(crate::ability::vars::TAPPED, tapped);
    }
    let discards = cost
        .parts
        .iter()
        .any(|p| matches!(p, crate::ability::CostPart::Discard { .. }));
    if !discards {
        return;
    }
    let discarded: Vec<crate::types::Entity> = paid
        .objects
        .iter()
        .filter(|o| {
            !paid.sacrificed.contains(o) && !paid.exiled.contains(o) && !paid.tapped.contains(o)
        })
        .map(|o| crate::types::Entity::Object(g.current(*o)))
        .collect();
    // "sacrifice ~ unless you discard a card. When you discard a card this way, destroy
    // target nonland permanent ... with mana value less than or equal to the mana value of
    // the discarded card" (Argentum Masticore): the discarded cards are what "the
    // discarded card" and "it" refer to in what follows.
    ctx.set_var(crate::ability::vars::IT, discarded.clone());
    ctx.set_var(crate::discard_rules::DISCARDED, discarded);
}

/// The cost action `e` as it's performed to pay a cost: "put a counter on a [permanent]
/// you control" can be performed only on a permanent that can have that counter put on
/// it (CR 118.3; Tatterkite, Solemnity), so the others can't be chosen. `None`: `e` as is.
pub fn as_paid(g: &Game, e: &Effect, ctx: &Ctx) -> Option<Effect> {
    let Effect::AddCounters {
        what:
            Sel::Choose {
                chooser,
                filter,
                count,
                up_to,
                store,
            },
        kind,
        n,
    } = e
    else {
        return None;
    };
    let ok: Vec<_> = g
        .objects_matching(filter, ctx)
        .into_iter()
        .filter(|o| !crate::counter_rules::counters_prevented(g, *o, kind))
        .collect();
    Some(Effect::AddCounters {
        what: Sel::Choose {
            chooser: chooser.clone(),
            filter: Filter::and(vec![filter.clone(), Filter::Objects(ok)]),
            count: count.clone(),
            up_to: *up_to,
            store: store.clone(),
        },
        kind: kind.clone(),
        n: n.clone(),
    })
}

/// Before the cost action `e` is performed: if it has an opponent chosen first ("An opponent
/// gains 1 life", Wall of Shards), notes for that choice those with whom the rest can be done, so
/// a player who can't gain life isn't offered (CR 118.3, 119.7).
pub fn note_able_opponents(g: &Game, e: &Effect, ctx: &mut Ctx) {
    let Effect::Seq(v) = e else { return };
    let [Effect::Choose {
        kind: ChoiceKind::Opponent,
        ..
    }, rest @ ..] = &v[..]
    else {
        return;
    };
    let mut with = ctx.clone();
    let mut able = |q: &PlayerId| {
        with.chosen_player = Some(*q);
        rest.iter()
            .all(|x| crate::life_totals::cost_life_gain_possible(g, x, &with))
    };
    let mut left = g.opponents(ctx.controller);
    left.retain(&mut able);
    let left = left.into_iter().map(Entity::Player).collect();
    ctx.vars.insert(crate::draw_rules::PLAYERS_LEFT, left);
}

/// Whether `o` is attached to something still there: an Equipment stays attached to a
/// creature that a mana ability sacrificed until state-based actions are checked (CR
/// 704.5n), but it can only be attached to, and unattached from, something on the
/// battlefield (CR 301.5c, 701.3d).
fn can_be_unattached(g: &Game, o: ObjectId) -> bool {
    g.is_live(o)
        && match g.obj(o).attached_to {
            Some(Entity::Object(on)) => g.is_live(on) && g.is_in_zone(on, Zone::Battlefield),
            Some(Entity::Player(_)) => true,
            None => false,
        }
}
