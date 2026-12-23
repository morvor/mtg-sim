//! Delayed triggered abilities about a batch of simultaneous events (CR 603.2c, 603.7):
//! "Until your next turn, whenever either of those creatures deals combat damage, you draw
//! a card." triggers once for each of those creatures that deals combat damage, however
//! many objects and players it deals damage to at once (Tamiyo, Field Researcher's
//! rulings). Printed "one or more" abilities are detected in `triggers.rs`; this is the
//! same grouping for delayed triggered abilities ([`TriggerCond::Batched`] inside their
//! duration).

use crate::ability::*;
use crate::events::Event;
use crate::game::{Game, PendingTrigger};
use crate::object::EventInfo;
use crate::types::*;

/// The batched condition of a delayed trigger, under its duration, with its intervening
/// "if" (CR 603.4: "Whenever that creature deals combat damage this turn, if this spell was
/// kicked, ...", `TriggerCond::Where` around the batch), if it has one.
fn batched(t: &TriggerCond) -> Option<(&TriggerCond, BatchPer, Option<&Condition>)> {
    match t {
        TriggerCond::ThisTurn(i)
        | TriggerCond::UntilYourNextTurn(i)
        | TriggerCond::ThisCombat(i)
        | TriggerCond::ForAsLongAs(i, _) => batched(i),
        TriggerCond::Batched { trigger, per } => Some((trigger, *per, None)),
        TriggerCond::Where { trigger, cond } => match &**trigger {
            TriggerCond::Batched { trigger, per } => Some((trigger, *per, Some(cond))),
            _ => None,
        },
        _ => None,
    }
}

/// Whether `ev` is a zone change that `trigger` looks back in time at (CR 603.10a).
fn looked_back(trigger: &TriggerCond, ev: &Event) -> bool {
    matches!(
        ev,
        Event::ZoneChange {
            lookback: Some(_),
            ..
        }
    ) && crate::triggers::looks_back(trigger, ev)
}

/// The delayed triggered abilities a batch of simultaneous events triggers. Those that
/// trigger only once are removed (CR 603.7b). `entering_off` says, for each event, whether
/// it's a permanent entering that causes no ability to trigger (Torpor Orb): such an event
/// triggers only an ability whose trigger event is the card leaving the zone it came from
/// (`ability-triggered-cause-is-the-event`). The other "don't cause abilities to trigger"
/// statics (creatures dying, Hushbringer) apply as they do to a delayed ability matched
/// event by event (`detect_triggers`), with no source: a delayed triggered ability isn't an
/// ability of a permanent (`delayed-abilities-arent-abilities-of-permanents`).
pub fn triggered_by_batch(
    g: &mut Game,
    batch: &[Event],
    entering_off: &[bool],
) -> Vec<PendingTrigger> {
    let mut out = Vec::new();
    for d in g.delayed_triggers.clone() {
        let Some((trigger, per, intervening)) = batched(&d.trigger) else {
            continue;
        };
        let mut base = d.ctx.clone();
        base.source = d.source;
        base.controller = d.performer.unwrap_or(d.controller);
        let events: Vec<&Event> = batch
            .iter()
            .zip(entering_off)
            .filter(|(ev, off)| !**off || g.matched_leaving_as_it_entered(trigger, &base, ev))
            .filter(|(ev, _)| {
                crate::triggers::on_sacrifice(trigger)
                    || !crate::kw::torpor::suppressed_for(
                        g,
                        ev,
                        None,
                        d.controller,
                        crate::triggers::looks_back(trigger, ev),
                        g.matched_leaving_as_it_entered(trigger, &base, ev),
                    )
            })
            .map(|(ev, _)| ev)
            .collect();
        // An event that looks back in time is matched against the game immediately before
        // the batch (CR 603.10, `Game::looking_back_at`), as for a single event.
        let mut infos: Vec<EventInfo> = Vec::new();
        for ev in events {
            if looked_back(trigger, ev) {
                infos
                    .extend(g.looking_back_at(&base, |g, c| g.trigger_matches_ctx(trigger, c, ev)));
            } else {
                infos.extend(g.trigger_matches_ctx(trigger, &base, ev));
            }
        }
        if infos.is_empty() {
            continue;
        }
        let key = |i: &EventInfo| match per {
            BatchPer::Batch => None,
            BatchPer::Player | BatchPer::AnyPlayer => i.player.map(Entity::Player),
            BatchPer::Recipient => i
                .object
                .map(Entity::Object)
                .or(i.player.map(Entity::Player)),
            BatchPer::Object => i.object.map(Entity::Object),
            BatchPer::Other => i.other.map(Entity::Object),
            BatchPer::OtherController => i.other.map(|o| Entity::Player(g.obj(o).controller)),
            BatchPer::ObjectController => g.event_object_controller(i).map(Entity::Player),
            BatchPer::AttackingPlayer => i.attacking_player.map(Entity::Player),
        };
        let mut groups: Vec<(Option<Entity>, Vec<EventInfo>)> = Vec::new();
        for info in infos {
            let k = key(&info);
            match groups.iter().position(|(x, _)| *x == k) {
                Some(i) => groups[i].1.push(info),
                None => groups.push((k, vec![info])),
            }
        }
        // Each group that triggers it, with what it's grouped by.
        let mut ready: Vec<(Option<Entity>, EventInfo)> = Vec::new();
        for (k, grp) in groups {
            let mut info = grp[0].clone();
            // The opponent the group is for (`that-opponent-fixed-as-it-triggers`).
            let grouped_by = match per {
                BatchPer::OtherController => grp[0].other.map(|o| g.obj(o).controller),
                BatchPer::ObjectController => g.event_object_controller(&grp[0]),
                _ => None,
            };
            if let Some(p) = grouped_by {
                info.player = Some(p);
            }
            info.amount = grp.iter().map(|i| i.amount).sum();
            if grp.iter().all(|i| i.amount == 0) {
                info.amount = grp.len() as i32;
            }
            info.objects = Vec::new();
            info.players = Vec::new();
            for p in grp.iter().filter_map(|i| i.player) {
                if !info.players.contains(&p) {
                    info.players.push(p);
                }
            }
            for i in &grp {
                for o in i.object.or(i.other).into_iter() {
                    if !info.objects.contains(&o) {
                        info.objects.push(o);
                    }
                }
            }
            // Each object as its own event was matched (CR 603.10, 801.7a).
            info.seen_in_new_zone = crate::triggers::seen_in_new_zones(&grp);
            // An intervening "if" is checked for each group it would trigger for (CR 603.4:
            // "The ability triggers only if it is; otherwise it does nothing."), against the
            // game immediately before the events when it looks back in time (CR 603.10,
            // `Game::eval_intervening`). (It's checked again as it resolves: the body's "if".)
            if let Some(c) = intervening {
                let mut ctx = base.clone();
                ctx.event = Some(info.clone());
                let looking_back = batch.iter().any(|ev| looked_back(trigger, ev));
                if !g.eval_intervening(c, &ctx, looking_back) {
                    continue;
                }
            }
            ready.push((k, info));
        }
        // One that triggers only once isn't triggered by a group outside its controller's range
        // of influence (CR 801.7), nor used up by it: it waits for the next one, as one matched
        // event by event does. (For the others, the batch's triggered abilities outside the range
        // are left out together, `check_batch_triggers`.)
        if d.once {
            let gr: &Game = g;
            ready.retain(|(_, info)| {
                crate::multiplayer::range::trigger_in_range(
                    gr,
                    &gr.delayed_pending(&d, info.clone()),
                )
            });
        }
        // "One or more opponents each ...": once, for the first group that meets the
        // intervening "if".
        if per == BatchPer::AnyPlayer {
            ready.truncate(1);
        }
        // One that triggers only once (CR 603.7b: "If its trigger event occurs more than once
        // simultaneously and the ability doesn't have a stated duration, the controller of the
        // delayed triggered ability chooses which event causes the ability to trigger."): of
        // the groups that meet its intervening "if", the one its controller chooses, as for
        // one matched event by event (`Game::fire_once_delayed`).
        if d.once && ready.len() > 1 {
            let labels = ready
                .iter()
                .map(|(k, _)| match k {
                    Some(Entity::Object(o)) => g.describe(*o),
                    Some(Entity::Player(p)) => format!("{p}"),
                    None => "event".to_string(),
                })
                .collect();
            let pick = g.ask_option(
                d.controller,
                d.source,
                "Choose the event that causes the delayed trigger",
                labels,
            );
            let chosen = ready.swap_remove(pick.min(ready.len() - 1));
            ready = vec![chosen];
        }
        if d.once && !ready.is_empty() {
            g.delayed_triggers.retain(|x| x.id != d.id);
        }
        for (_, info) in ready {
            g.trigger_order += 1;
            out.push(g.delayed_pending(&d, info));
        }
    }
    out
}
