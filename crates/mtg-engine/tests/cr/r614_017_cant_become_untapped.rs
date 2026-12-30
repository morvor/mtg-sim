//! CR 614.17: a permanent that "can't become untapped" (Frozen in Ice, Blossombind). Its
//! untapping is an event that can't happen, so nothing replaces it (614.17c: a stun counter,
//! Freyalise's Winds, Bewitching Leechcraft), a cost that includes it can't be paid (614.17b),
//! and it isn't one of the permanents that untap in an untap step, which effects limit (Smoke)
//! or ask about (Rubinia Soulsinger). "Doesn't untap during its controller's untap step"
//! (Claustrophobia) says only what happens in that step. Found by the review of item
//! rulings-notes-1, beside the cases of Frozen in Ice's notes
//! (`tests/rulings/r_notes1_statics.rs`).

use crate::r603_audit_common::supported;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

const ICE: &str = "Frozen in Ice";
const BLOSSOMBIND: &str = "Blossombind";

fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// `aura`, controlled by `p`, is attached to `id`.
fn enchant(t: &mut TestGame, p: PlayerId, aura: &str, id: ObjectId) {
    supported(aura);
    let aura = t.battlefield(p, aura);
    assert!(t.g.attach(aura, e(id)));
    t.g.recompute();
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// A tapped permanent of `p`'s that has been there since before this turn.
fn tapped_new(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    t.g.tap(id);
    t.settle();
    id
}

/// From P1's end step to P0's upkeep: P0's untap step. What P0 was asked.
fn untap_step(t: &mut TestGame) -> Vec<Decision> {
    t.set_step(P1, Step::End);
    let from = t.asked().len();
    t.advance_to(P0, Step::Upkeep);
    (t.asked()[from..].iter())
        .filter(|(p, d)| *p == P0 && !matches!(d, Decision::Priority { .. }))
        .map(|(_, d)| d.clone())
        .collect()
}

#[test]
fn a_stun_counter_stays_on_what_cant_become_untapped() {
    cr!("614.17c", "122.1d", "502.3");
    ruling!(
        "Seedborn Muse",
        "But some other abilities are not written this way and can still prevent a card from untapping."
    );
    supported("Seedborn Muse");
    // In its controller's untap step; in another player's, with Seedborn Muse ("Untap all
    // permanents you control during each other player's untap step."). Under Claustrophobia
    // ("Enchanted creature doesn't untap during its controller's untap step.") it would untap in
    // the other player's.
    for (aura, own, others) in [
        (Some(ICE), 1, 1),
        (Some(BLOSSOMBIND), 1, 1),
        (Some("Claustrophobia"), 1, 0),
        (None, 0, 0),
    ] {
        for muse in [false, true] {
            let mut t = TestGame::new(2);
            let giant = tapped_new(&mut t, P0, "Hill Giant");
            t.g.add_counters(e(giant), counters::STUN, 1, None);
            if let Some(aura) = aura {
                enchant(&mut t, P1, aura, giant);
            }
            if muse {
                t.battlefield(P0, "Seedborn Muse");
                t.set_step(P0, Step::End);
                t.advance_to(P1, Step::Upkeep);
            } else {
                assert!(untap_step(&mut t).is_empty());
            }
            let left = if muse { others } else { own };
            assert_eq!(t.counters(giant, counters::STUN), left, "{aura:?} {muse}");
            assert!(tapped(&t, giant), "{aura:?} {muse}");
        }
    }
}

#[test]
fn what_would_replace_an_untapping_that_cant_happen_does_nothing() {
    cr!("614.17c", "614.1a", "502.3");
    ruling!(
        "Freyalise's Winds",
        "During your untap step, first you determine which of your permanents will untap, then you untap them."
    );
    // Freyalise's Winds: "If a permanent with a wind counter on it would untap during its
    // controller's untap step, remove all wind counters from it instead."
    supported("Freyalise's Winds");
    for aura in [Some(ICE), Some("Claustrophobia"), None] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Freyalise's Winds");
        let giant = t.battlefield(P0, "Hill Giant");
        t.g.obj_mut(giant).tapped = true;
        t.g.add_counters(e(giant), "wind", 2, None);
        if let Some(aura) = aura {
            enchant(&mut t, P1, aura, giant);
        }
        untap_step(&mut t);
        let left = if aura.is_some() { 2 } else { 0 };
        assert_eq!(t.counters(giant, "wind"), left, "{aura:?}");
        assert!(tapped(&t, giant));
    }
    // Bewitching Leechcraft: "Enchanted creature has 'If this creature would untap during your
    // untap step, remove a +1/+1 counter from it instead. If you do, untap it.'"
    for bound in [true, false] {
        let mut t = TestGame::new(2);
        let giant = tapped_new(&mut t, P0, "Hill Giant");
        t.g.add_counters(e(giant), counters::PLUS1, 2, None);
        enchant(&mut t, P1, "Bewitching Leechcraft", giant);
        if bound {
            enchant(&mut t, P1, BLOSSOMBIND, giant);
        }
        untap_step(&mut t);
        assert_eq!(tapped(&t, giant), bound);
        assert_eq!(
            t.counters(giant, counters::PLUS1),
            if bound { 2 } else { 1 }
        );
    }
}

#[test]
fn what_cant_become_untapped_isnt_one_of_the_permanents_that_untap() {
    cr!("502.3", "614.17");
    interp!("questions-only-for-a-choice");
    // Smoke: "Players can't untap more than one creature during their untap steps."
    supported("Smoke");
    for others in [1, 2] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Smoke");
        let frozen = tapped_new(&mut t, P0, "Hill Giant");
        enchant(&mut t, P1, ICE, frozen);
        let rest: Vec<ObjectId> = (0..others)
            .map(|_| tapped_new(&mut t, P0, "Grizzly Bears"))
            .collect();
        let land = tapped_new(&mut t, P0, "Forest");
        let last = *rest.last().unwrap();
        if others == 2 {
            t.answer_choose(P0, &[e(last)]);
        }
        let asked = untap_step(&mut t);
        // The frozen creature doesn't use up the one untapping, nor is it offered.
        let offered: Vec<Vec<Entity>> = (asked.iter())
            .map(|d| match d {
                Decision::ChooseEntities { candidates, .. } => candidates.clone(),
                d => panic!("{d:?}"),
            })
            .collect();
        let want: Vec<Vec<Entity>> = match others {
            1 => vec![],
            _ => vec![rest.iter().map(|x| e(*x)).collect()],
        };
        assert_eq!(offered, want);
        assert!(tapped(&t, frozen));
        assert!(!tapped(&t, last) && !tapped(&t, land));
        assert_eq!(tapped(&t, rest[0]), others == 2);
    }
    // Rubinia Soulsinger: "You may choose not to untap Rubinia Soulsinger during your untap step."
    supported("Rubinia Soulsinger");
    for bound in [true, false] {
        let mut t = TestGame::new(2);
        let rubinia = tapped_new(&mut t, P0, "Rubinia Soulsinger");
        if bound {
            enchant(&mut t, P1, BLOSSOMBIND, rubinia);
        }
        t.answer_yes(P0, true);
        assert_eq!(untap_step(&mut t).len(), usize::from(!bound));
        assert_eq!(tapped(&t, rubinia), bound);
    }
}

#[test]
fn a_cost_that_untaps_what_cant_become_untapped_cant_be_paid() {
    cr!("614.17b", "118.3", "107.6");
    ruling!(
        "Blossombind",
        "If the cost of an ability or an additional cost of a spell requires untapping or putting counters on a creature enchanted with Blossombind, that cost can't be paid."
    );
    // The untap symbol: Puresight Merrow ("{W/U}, {Q}: Look at the top card of your library.
    // ..."), and Pili-Pala's mana ability ("{2}, {Q}: Add one mana of any color.").
    for (name, lands) in [("Puresight Merrow", 1), ("Pili-Pala", 2)] {
        supported(name);
        for bound in [true, false] {
            let mut t = TestGame::new(2);
            let id = tapped_new(&mut t, P0, name);
            t.lands(P0, "Island", lands);
            t.library_top(P0, "Forest");
            if bound {
                enchant(&mut t, P1, BLOSSOMBIND, id);
            }
            assert_eq!(t.activate(P0, id, 0, &[]).is_err(), bound, "{name}");
            assert_eq!(tapped(&t, id), bound, "{name}");
        }
    }
    // Pili-Pala's mana doesn't pay for a green spell either.
    for bound in [true, false] {
        let mut t = TestGame::new(2);
        let pala = tapped_new(&mut t, P0, "Pili-Pala");
        t.lands(P0, "Island", 2);
        if bound {
            enchant(&mut t, P1, BLOSSOMBIND, pala);
        }
        let elves = t.hand(P0, "Llanowar Elves");
        assert_eq!(crate::r300_common::can_cast(&mut t, P0, elves), !bound);
    }
    // Crackleburr: "{U/R}{U/R}, {Q}, Untap two tapped blue creatures you control: Return target
    // creature to its owner's hand."
    supported("Crackleburr");
    let mut t = TestGame::new(2);
    let burr = tapped_new(&mut t, P0, "Crackleburr");
    let blue: Vec<ObjectId> = (0..3)
        .map(|_| tapped_new(&mut t, P0, "Coral Merfolk"))
        .collect();
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Island", 2);
    enchant(&mut t, P1, ICE, blue[0]);
    enchant(&mut t, P1, BLOSSOMBIND, blue[1]);
    assert!(t.activate(P0, burr, 1, &[e(bears)]).is_err());
    t.clear_answers();
    let more = tapped_new(&mut t, P0, "Coral Merfolk");
    t.activate(P0, burr, 1, &[e(bears)]).unwrap();
    let still: Vec<bool> = (blue.iter().chain([&more, &burr]))
        .map(|c| tapped(&t, *c))
        .collect();
    assert_eq!(still, [true, true, false, false, false]);
    // Benthic Explorers: "{T}, Untap a tapped land an opponent controls: Add one mana of any type
    // that land could produce." Dryad Arbor is a land creature.
    supported("Benthic Explorers");
    for bound in [true, false] {
        let mut t = TestGame::new(2);
        let explorers = t.battlefield(P0, "Benthic Explorers");
        let arbor = tapped_new(&mut t, P1, "Dryad Arbor");
        if bound {
            enchant(&mut t, P0, BLOSSOMBIND, arbor);
        }
        assert_eq!(t.activate(P0, explorers, 0, &[]).is_err(), bound);
        assert_eq!(tapped(&t, arbor), bound);
        if bound {
            // Another tapped land can be untapped.
            let island = tapped_new(&mut t, P1, "Island");
            t.activate(P0, explorers, 0, &[]).unwrap();
            assert!(tapped(&t, arbor) && !tapped(&t, island));
        }
        assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    }
}

#[test]
fn what_doesnt_untap_in_the_untap_step_can_become_untapped_otherwise() {
    cr!("614.17", "502.3", "701.26b");
    ruling!(
        "Claustrophobia",
        "The enchanted creature can still be untapped in other ways."
    );
    // For Halo Fountain's cost, by Kiora's Follower ("{T}: Untap another target permanent."), and
    // with a stun counter, which the Follower's ability has removed instead.
    supported("Claustrophobia");
    supported("Halo Fountain");
    supported("Kiora's Follower");
    for (aura, can) in [("Claustrophobia", true), (ICE, false), (BLOSSOMBIND, false)] {
        let mut t = TestGame::new(2);
        let giant = tapped_new(&mut t, P0, "Hill Giant");
        enchant(&mut t, P1, aura, giant);
        let fountain = t.battlefield(P0, "Halo Fountain");
        t.lands(P0, "Plains", 1);
        assert_eq!(t.activate(P0, fountain, 0, &[]).is_ok(), can, "{aura}");
        assert_eq!(tapped(&t, giant), !can, "{aura}");
        for stunned in [false, true] {
            let mut t = TestGame::new(2);
            let giant = tapped_new(&mut t, P0, "Hill Giant");
            if stunned {
                t.g.add_counters(e(giant), counters::STUN, 1, None);
            }
            enchant(&mut t, P1, aura, giant);
            let follower = t.battlefield(P0, "Kiora's Follower");
            t.activate(P0, follower, 0, &[e(giant)]).unwrap();
            t.resolve_all();
            assert_eq!(tapped(&t, giant), stunned || !can, "{aura} {stunned}");
            assert_eq!(
                t.counters(giant, counters::STUN),
                u32::from(stunned && !can),
                "{aura}"
            );
            untap_step(&mut t);
            assert_eq!(tapped(&t, giant), stunned || !can, "{aura} {stunned}");
        }
    }
}
