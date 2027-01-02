//! CR 702.26 Phasing: the phasing event in the untap step, phasing out (directly and
//! indirectly) and in, and phased-out permanents whose controller left the game.
//!
//! While phased out, a permanent stays on the battlefield (CR 702.26d) but is treated as
//! though it doesn't exist (CR 702.26b): [`Game::permanents`] skips it, its abilities
//! don't function, and it can't be targeted, attack, or block. What needs information about
//! it meanwhile (an ability of it that was on the stack) uses its last known information, as
//! for a permanent that left the battlefield (CR 113.7a, 608.2h; [`as_it_last_existed`]).

use crate::events::Event;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::ComputedValues;
use crate::types::*;

/// CR 502.1, 702.26a: during the active player's untap step, before they untap, their
/// phased-in permanents with phasing phase out and, simultaneously, the permanents that
/// phased out under their control phase in (those that phased out indirectly phase in
/// with the permanent they're attached to, CR 702.26g). A skipped untap step has no
/// phasing event (CR 702.26m).
pub fn untap_step(g: &mut Game, active: PlayerId) {
    let out: Vec<ObjectId> = g
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = g.obj(*id);
            !o.phased_out && o.controller == active && o.has_keyword(KeywordKind::Phasing)
        })
        .collect();
    let back: Vec<ObjectId> = g
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = g.obj(*id);
            o.phased_out
                && (o.phased_out_under.unwrap_or(o.controller) == active
                    || o.phased_out_under
                        .is_some_and(|q| departed_turn_begun(g, q)))
                && !o.phased_out_indirectly
                && !crate::until::held_phased_out(g, *id)
        })
        .collect();
    phase_out(g, out);
    // All at once (CR 502.1): each `phase_in` checks "can't phase in" against the statics
    // as they were before this untap step (nothing here recomputes them), so a Disciple
    // of Caelus Nin phasing in along with the others doesn't keep them out.
    for id in back {
        phase_in(g, id);
    }
}

/// Whether `q` has left the game and their next turn after leaving would have begun (CR
/// 800.4k-m): what phased out under their control phases in during the next untap step,
/// whoever's it is (CR 702.26n: "the next untap step after that player's next turn would
/// have begun"). Outside Grand Melee the player whose turn begins then is found as it
/// begins ([`turns_would_have_begun`]); in Grand Melee, where several turns go on at once,
/// another marker's turn may begin first (`multiplayer::grand_melee`).
fn departed_turn_begun(g: &Game, q: PlayerId) -> bool {
    !g.player(q).in_game()
        && g.multiplayer
            .departed
            .get(&q)
            .is_some_and(|d| d.next_turn_would_have_begun)
}

/// Everything attached to the objects, recursively (Auras on Equipment, ...), that phases
/// out with them: one that "can't phase out" stays (and so does what's attached to it;
/// it's then attached to a phased-out permanent, CR 704.5m).
fn attached_closure(g: &Game, objs: &[ObjectId]) -> Vec<ObjectId> {
    let mut out: Vec<ObjectId> = Vec::new();
    let mut todo: Vec<ObjectId> = objs.to_vec();
    while let Some(o) = todo.pop() {
        for a in g.attachments_of(Entity::Object(o)) {
            if crate::prohibitions::object_cant(g, a, crate::ability::ObjectAction::PhasedOut) {
                continue;
            }
            if !out.contains(&a) {
                out.push(a);
                todo.push(a);
            }
        }
    }
    out
}

/// Whether `id` is a phased-out permanent: treated as though it doesn't exist, it can't be
/// affected by anything (CR 702.26b) — an instruction naming it without targeting it ("it
/// fights", "exchange control of ~", "deals 3 damage to that creature") does nothing to it,
/// and a continuous effect of a resolving spell or ability that changes characteristics or
/// control doesn't include it in the set of objects it affects, even when it names it
/// specifically (CR 702.26e).
pub fn is_phased_out(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    o.zone == crate::object::Zone::Battlefield && o.phased_out
}

/// Gives the phased-out permanents the characteristics they had as they phased out: "the
/// phased-out permanent isn't there anymore" as far as the game is concerned, so what needs
/// information about one uses its last known information (CR 113.7a, 608.2h; register
/// `phased-out-source-still-acts`): Spikeshot Elder, 2/2 under Glorious Anthem as it phased
/// out, deals 2. So does what needs its controller: with Control Magic, which phased out with
/// it, on it, that's still the player who stole it. (`left_battlefield` has what was attached
/// to it, and how it fought.) Called as the characteristics have been computed; those it has
/// now stay in `phased_out_now`, for what mentions phased-out permanents ([`chars_now`]).
pub fn as_it_last_existed(g: &mut Game) {
    for i in 0..g.battlefield.len() {
        let o = &mut g.objects[g.battlefield[i].0 as usize];
        if !o.phased_out {
            continue;
        }
        let Some(last) = o.before_phasing_out.as_deref() else {
            continue;
        };
        let last = last.clone();
        o.phased_out_now = Some(Box::new(ComputedValues {
            controller: std::mem::replace(&mut o.controller, last.controller),
            chars: std::mem::replace(&mut o.chars, last.chars),
            copiable: std::mem::replace(&mut o.copiable, last.copiable),
            copiable_changes: std::mem::replace(&mut o.copiable_changes, last.copiable_changes),
            base_pt: std::mem::replace(&mut o.base_pt, last.base_pt),
        }));
    }
}

/// The characteristics a permanent has now, phased out or not (Time and Tide's "all
/// phased-out creatures"): a land that was a creature only until end of turn as it phased
/// out isn't a phased-out creature the turn after.
pub fn chars_now(g: &Game, id: ObjectId) -> &crate::object::Characteristics {
    let o = g.obj(id);
    o.phased_out_now.as_deref().map_or(&o.chars, |n| &n.chars)
}

/// `p` has left the game, and the effects that gave them control of permanents have ended (CR
/// 800.4a): a permanent that phased out under their control and isn't theirs any more is its
/// controller's now.
pub fn controller_left(g: &mut Game, p: PlayerId) {
    for i in 0..g.battlefield.len() {
        let o = &mut g.objects[g.battlefield[i].0 as usize];
        let now = o.phased_out_now.as_deref().map(|n| n.controller);
        if let (Some(last), Some(now)) = (o.before_phasing_out.as_deref_mut(), now) {
            if last.controller == p {
                last.controller = now;
                o.controller = now;
            }
        }
    }
}

/// CR 702.26b: a phased-out permanent is treated as though it doesn't exist, so no effect
/// moves it off the battlefield (an effect that remembers it — "exile it at the beginning
/// of the next end step" — finds nothing while it's phased out). The rules still exile it
/// when the player controlling it leaves the game (CR 702.26n, 800.4a, 800.4c); its owner
/// leaving the game removes it without a move (CR 702.26k).
pub fn move_forbidden(g: &Game, mv: &crate::replacement::MoveEv) -> bool {
    let o = g.obj(mv.obj);
    o.zone == crate::object::Zone::Battlefield
        && o.phased_out
        && mv.cause != crate::events::MoveCause::PlayerLeft
}

/// Phases permanents out (CR 702.26b), removing them from combat. Auras, Equipment, and
/// Fortifications attached to them phase out at the same time, indirectly (CR 702.26g);
/// one that would phase out both directly and indirectly just phases out indirectly
/// (CR 702.26h).
pub fn phase_out(g: &mut Game, objs: Vec<ObjectId>) {
    let objs: Vec<ObjectId> = objs
        .into_iter()
        .filter(|o| g.is_live(*o) && !g.obj(*o).phased_out)
        // "can't phase out" (directly; CR 702.26).
        .filter(|o| {
            !crate::prohibitions::object_cant(g, *o, crate::ability::ObjectAction::PhasedOut)
        })
        .collect();
    let indirect = attached_closure(g, &objs);
    let direct: Vec<ObjectId> = objs
        .iter()
        .copied()
        .filter(|o| !indirect.contains(o))
        .collect();
    // Its last known information is what it was with everything still there (Glorious Anthem
    // phasing out with it, and the Equipment attached to it, included), as for permanents
    // leaving the battlefield together.
    if g.dirty {
        g.recompute();
    }
    let last: Vec<_> = direct
        .iter()
        .chain(indirect.iter())
        .map(|id| (*id, g.battlefield_status(*id)))
        .collect();
    let mut phased: Vec<ObjectId> = Vec::new();
    for (id, status) in last {
        if g.obj(id).phased_out {
            continue;
        }
        let under = g.obj(id).controller;
        let o = &mut g.objects[id.0 as usize];
        o.phased_out = true;
        o.phased_out_indirectly = indirect.contains(&id);
        o.phased_out_under = Some(under);
        o.left_battlefield = Some(Box::new(status));
        o.before_phasing_out = Some(Box::new(ComputedValues {
            controller: under,
            chars: o.chars.clone(),
            copiable: o.copiable.clone(),
            copiable_changes: o.copiable_changes.clone(),
            base_pt: o.base_pt,
        }));
        phased.push(id);
    }
    for id in &phased {
        crate::combat::remove_from_combat(g, *id);
        crate::kw::cipher::phased_out(g, *id);
    }
    // "Phases out" abilities of everything that phased out look back in time (CR 603.10b).
    for id in phased {
        g.emit(Event::PhasedOut { obj: id });
    }
    g.dirty = true;
}

/// Phases a permanent in (CR 702.26c) along with everything that phased out indirectly
/// with it. An Aura, Equipment, or Fortification that phased out directly phases in
/// attached to what it was attached to; if that's gone, it phases in unattached, and
/// state-based actions deal with it (CR 702.26i). Phasing in doesn't cause attach or
/// zone-change triggers (CR 702.26d, 702.26j).
pub fn phase_in(g: &mut Game, id: ObjectId) {
    if !g.obj(id).phased_out {
        return;
    }
    // "can't phase in".
    if crate::prohibitions::object_cant(g, id, crate::ability::ObjectAction::PhasedIn) {
        return;
    }
    crate::until::phased_in_otherwise(g, id);
    let mut todo = vec![id];
    let mut all: Vec<ObjectId> = Vec::new();
    while let Some(o) = todo.pop() {
        all.push(o);
        for a in g.battlefield.clone() {
            let ob = g.obj(a);
            if ob.phased_out
                && ob.phased_out_indirectly
                && ob.attached_to == Some(Entity::Object(o))
                && !all.contains(&a)
            {
                todo.push(a);
            }
        }
    }
    for o in &all {
        let ob = &mut g.objects[o.0 as usize];
        ob.phased_out = false;
        ob.phased_out_indirectly = false;
        ob.phased_out_under = None;
        ob.left_battlefield = None;
        ob.before_phasing_out = None;
        // (Until the characteristics are computed again. Its controller stays the one it
        // phased out under, so that control changes, CR 702.26f, only if another player has
        // it then: phasing doesn't change it, CR 702.26d.)
        if let Some(now) = ob.phased_out_now.take() {
            ob.chars = now.chars;
            ob.copiable = now.copiable;
            ob.copiable_changes = now.copiable_changes;
            ob.base_pt = now.base_pt;
        }
    }
    // CR 702.26i-j: one whose object left its zone, or whose player left the game, while it
    // was phased out phases in unattached, which triggers nothing. (What phased out
    // indirectly is attached to a permanent phasing in.)
    if crate::attach::is_orphan(g, id) {
        g.unattach_quietly(id);
    }
    // A permanent that phases in prepared gets a new copy of its prepare spell (CR 723.3c).
    for o in &all {
        crate::designations::phased_in(g, *o);
    }
    g.emit(Event::PhasedIn { obj: id });
    g.dirty = true;
}

/// CR 702.26n: a permanent that phased out under the control of a player who has left
/// the game phases in during the next untap step after that player's next turn would
/// have begun. Called as the turn of `next` begins with the players who left the game
/// whose next turns would have begun before it or with it (normal turns in the turn order,
/// extra turns, their team's turn; `multiplayer::departed_turns_beginning`): their
/// phased-out permanents phase in during `next`'s untap step.
pub fn turns_would_have_begun(g: &mut Game, departed: &[PlayerId], next: PlayerId) {
    if departed.is_empty() {
        return;
    }
    for id in g.battlefield.clone() {
        let o = &mut g.objects[id.0 as usize];
        if o.phased_out && o.phased_out_under.is_some_and(|p| departed.contains(&p)) {
            o.phased_out_under = Some(next);
        }
    }
}
