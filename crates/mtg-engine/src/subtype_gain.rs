//! Subtypes that a resolving spell or ability gives an object that can't have them as the
//! effect begins (CR 205.3d, 611.2c; register
//! `subtype-gained-only-if-it-corresponds-as-the-effect-begins`, decided by the user Nov 19).
//!
//! CR 205.3d: "An object can't gain a subtype that doesn't correspond to one of that
//! object's types." A continuous effect from a resolving spell or ability that makes an
//! object a [subtype] "in addition to its other types" gives it only the subtypes that
//! correspond to one of its types as the effect begins (its types with the effect applied:
//! the card types the effect itself, or an earlier effect, gives it count). The others are
//! never gained by that effect, for its whole duration, even if the object gets that card
//! type later (a noncreature Vehicle crewed). Shadow Puppeteers (2023-09-01): "Since it's
//! not a creature, it won't gain the Dragon subtype, and it won't have base power and
//! toughness 4/4." The effect's other parts (its color) apply.
//!
//! The same for what a resolving spell or ability says a permanent it puts onto the
//! battlefield "is" (CR 611.2e: "That creature is a black Zombie in addition to its other
//! colors and types", Rise from the Grave): that effect begins as the permanent enters, so the
//! types it has then count (decided by the user Dec 24). Ghouls' Night Out (2021-09-24): "If
//! any creature cards put onto the battlefield this way become permanents that aren't creatures
//! because of another effect, those permanents won't be Zombies, but they will gain decayed."
//! They're its types with its own static abilities and all others that apply to it (a Theros
//! God is a creature with enough devotion), with the counters it enters with and the permanents
//! that enter with it: they're looked at once the whole move has been made
//! ([`lock_as_entered`]).
//!
//! The effect's base power and toughness aren't set aside: CR 208.3a "If an effect would be
//! created that sets the base power and/or toughness of a noncreature permanent, or
//! otherwise modifies its power and/or toughness, that effect is created even though it
//! doesn't do anything unless that permanent becomes a creature." (register
//! `base-pt-set-on-a-noncreature-applies-once-it-is-a-creature`).
//!
//! An object that could have the subtype as the effect began keeps following 205.3d
//! continuously (layer 4 in `layers.rs`): Terror of Towashi (2023-04-14) "If the creature
//! stops being a creature after the ability has resolved, it will also stop being a
//! Phyrexian until it becomes a creature again, if applicable." Static abilities and
//! characteristic-defining abilities aren't affected: only effects a resolving spell or
//! ability creates. (A copy effect's exceptions are handled as the copy applies, see
//! `layers.rs`, `drop_ungainable_subtypes`.)

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::{Affected, ContinuousEffect, Game};
use crate::object::Characteristics;
use crate::types::*;

/// Whether `m` is a part of an effect this module may set aside for an object.
fn lockable(m: &Modification) -> bool {
    matches!(
        m,
        Modification::AddSubtypes(_) | Modification::AllCreatureTypes
    )
}

/// The parts of `mods` an object with characteristics `c` (as the effect begins) can't
/// gain: `mods` with those parts removed or narrowed, or `None` if it can gain them all.
fn gainable_mods(mods: &[Modification], c: &Characteristics) -> Option<Vec<Modification>> {
    let types = c.card_types;
    let creature_types = types.contains(CardType::Creature) || types.contains(CardType::Kindred);
    let mut changed = false;
    let mut out = Vec::with_capacity(mods.len());
    for m in mods {
        match m {
            Modification::AddSubtypes(ss) => {
                let keep: Vec<Subtype> = ss
                    .iter()
                    .filter(|s| crate::layers::subtype_still_valid(s, types))
                    .cloned()
                    .collect();
                if keep.len() != ss.len() {
                    changed = true;
                    if !keep.is_empty() {
                        out.push(Modification::AddSubtypes(keep));
                    }
                } else {
                    out.push(m.clone());
                }
            }
            Modification::AllCreatureTypes if !creature_types => changed = true,
            _ => out.push(m.clone()),
        }
    }
    changed.then_some(out)
}

/// [`lock_ungainable_parts`] for the effects that say what permanents are as they enter (CR
/// 611.2e), once everything that enters at the same time has.
pub(crate) fn lock_as_entered(g: &mut Game) {
    let entered = std::mem::take(&mut g.zones.entered_as);
    if entered.is_empty() {
        return;
    }
    drop_unless(g, &entered);
    lock_ungainable_parts(g, |e| entered.iter().any(|(id, _)| *id == e.id));
}

/// "If it's a creature, it's a Zombie in addition to its other creature types." (Lim-Dûl the
/// Necromancer): such an effect isn't created for a permanent that isn't one as it enters. The
/// permanent is looked at without it ("If it's a noncreature artifact, it's a 3/3 ... creature").
fn drop_unless(g: &mut Game, entered: &[(u32, Option<Filter>)]) {
    let mut said: Vec<(u32, Vec<Modification>, &Filter)> = Vec::new();
    for e in &mut g.effects {
        if let Some((_, Some(f))) = entered.iter().find(|(id, _)| *id == e.id) {
            said.push((e.id, std::mem::take(&mut e.mods), f));
        }
    }
    if said.is_empty() {
        return;
    }
    g.dirty = true;
    g.recompute();
    for (id, mods, f) in said {
        let Some(i) = g.effects.iter().position(|e| e.id == id) else {
            continue;
        };
        let e = &g.effects[i];
        let ctx = Ctx::new(e.source, e.controller);
        let is = |o: &ObjectId| g.is_live(*o) && g.matches(*o, f, &ctx);
        if matches!(&e.affected, Affected::Objects(v) if v.iter().any(is)) {
            g.effects[i].mods = mods;
        } else {
            g.effects.remove(i);
        }
    }
    g.dirty = true;
}

/// The objects of the continuous effects `new` picks (just created by a resolving spell or
/// ability) lose the parts of them they can't gain as the effects begin (see the module
/// docs): an effect is split so that each such object gets it without those parts.
pub fn lock_ungainable_parts(g: &mut Game, new: impl Fn(&ContinuousEffect) -> bool) {
    let locks = |e: &ContinuousEffect| {
        new(e)
            && e.layer1.is_none()
            && matches!(e.affected, Affected::Objects(_))
            && e.mods.iter().any(lockable)
    };
    if !g.effects.iter().any(locks) {
        return;
    }
    // The objects' characteristics as the effects begin: with them applied (their own
    // card types count) and nothing later.
    g.recompute();
    let mut split: Vec<ContinuousEffect> = Vec::new();
    let mut emptied: Vec<u32> = Vec::new();
    let mut changed = false;
    for i in 0..g.effects.len() {
        if !locks(&g.effects[i]) {
            continue;
        }
        let Affected::Objects(objs) = &g.effects[i].affected else {
            continue;
        };
        let narrowed: Vec<(ObjectId, Option<Vec<Modification>>)> = objs
            .iter()
            .map(|o| {
                let n = if g.is_live(*o) {
                    gainable_mods(&g.effects[i].mods, &g.obj(*o).chars)
                } else {
                    None
                };
                (*o, n)
            })
            .collect();
        if narrowed.iter().all(|(_, n)| n.is_none()) {
            continue;
        }
        changed = true;
        let e = g.effects[i].clone();
        let keep: Vec<_> = narrowed
            .iter()
            .filter(|(_, n)| n.is_none())
            .map(|(o, _)| *o)
            .collect();
        for (o, n) in narrowed {
            let Some(mods) = n else { continue };
            if mods.is_empty() {
                continue;
            }
            let mut part = e.clone();
            part.id = g.new_effect_id();
            part.affected = Affected::Objects(vec![o]);
            part.mods = mods;
            split.push(part);
        }
        if keep.is_empty() {
            emptied.push(e.id);
        }
        g.effects[i].affected = Affected::Objects(keep);
    }
    if !changed {
        return;
    }
    // Effects left with no object are dropped.
    g.effects.retain(|e| !emptied.contains(&e.id));
    g.effects.extend(split);
    g.dirty = true;
}

#[cfg(test)]
mod tests {
    use crate::ability::{Destination, Modification, ZoneKind};
    use crate::eval::Ctx;
    use crate::testing::*;

    /// What enters in several steps of one event ([`crate::zones::at_the_same_time`]) is looked
    /// at once all of it has: Erebos, God of the Dead, returned as a Zombie, is a creature thanks
    /// to the devotion of what's put there in the next step, not to what comes later.
    #[test]
    fn what_enters_in_several_steps_is_looked_at_after_the_last_one() {
        for together in [true, false] {
            let mut t = TestGame::new(2);
            let erebos = t.graveyard(P0, "Erebos, God of the Dead");
            // {B}{B}{B}{B}, with Erebos's {B} the devotion of five.
            let obliterator = t.graveyard(P0, "Phyrexian Obliterator");
            let mut ctx = Ctx::new(None, P0);
            let there = Destination::zone(ZoneKind::Battlefield);
            let mut as_a_zombie = there.clone();
            as_a_zombie.with_mods = vec![Modification::AddSubtypes(vec!["Zombie".into()])];
            let mut later = Vec::new();
            let g = &mut t.g;
            crate::zones::at_the_same_time(g, |g| {
                g.move_to_destination(vec![erebos], &as_a_zombie, &mut ctx);
                if together {
                    g.move_to_destination(vec![obliterator], &there, &mut ctx);
                } else {
                    later.push(obliterator);
                }
            });
            assert!(g.zones.entered_as.is_empty());
            g.move_to_destination(later, &there, &mut ctx);
            t.settle();
            let erebos = t.obj_now(erebos);
            assert!(erebos.is_creature(), "together: {together}");
            assert_eq!(erebos.chars.has_subtype("Zombie"), together);
        }
    }
}
