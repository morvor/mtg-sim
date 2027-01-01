//! A permanent "leaves the battlefield" when it's moved to another zone, or, if it's phased in,
//! when it leaves the game because its owner does (glossary, "Leaves the Battlefield"; CR
//! 603.6c). One that leaves the game phased out (CR 702.26k) doesn't, so what lasts "until it
//! leaves the battlefield" goes on for the rest of the game: a card it exiled stays in exile
//! (`tests/rulings/rulesguru_rg12a_permanents.rs`), and here a continuous effect, a permanent it
//! phased out (CR 610.4), and effects that begin only afterwards (CR 610.3b). A phased-out
//! permanent exiled because the player who controlled it, but didn't own it, left the game (CR
//! 800.4a) was moved to another zone.

use crate::r614_audit_common::*;
use mtg_engine::keyword_impls::phase_out;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether `land` is a Forest.
fn is_forest(t: &mut TestGame, land: ObjectId) -> bool {
    t.g.recompute();
    t.obj_now(land).chars.has_subtype("Forest")
}

/// A full turn of each player still in the game goes by, in which things enter and leave.
fn a_round_later(t: &mut TestGame) {
    for p in [P1, P2] {
        t.library_top(p, "Wastes");
        t.advance_to(p, Step::PrecombatMain);
        let bears = t.enter(p, "Grizzly Bears");
        t.g.destroy(bears, None);
        t.settle();
    }
}

/// Gaea's Liege: "{T}: Target land becomes a Forest until this creature leaves the
/// battlefield."
#[test]
fn a_continuous_effect_until_it_leaves_goes_on() {
    cr!("400.11", "611.2a", "702.26k", "800.4a");
    interp!("exiled-until-a-phased-out-permanent-leaves-the-game");
    supported("Gaea's Liege");
    for phased in [false, true] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Forest"); // (Gaea's Liege is a 1/1.)
        let liege = t.battlefield(P0, "Gaea's Liege");
        let island = t.battlefield(P1, "Island");
        t.activate(P0, liege, 0, &[obj(island)]).unwrap();
        t.resolve_all();
        assert!(is_forest(&mut t, island));
        if phased {
            phase_out(&mut t.g, vec![liege]);
            t.settle();
            assert!(is_forest(&mut t, island));
        }
        t.g.player_loses(P0);
        t.settle();
        assert_eq!(t.g.obj(liege).zone, Zone::Nowhere);
        assert_eq!(is_forest(&mut t, island), phased);
        a_round_later(&mut t);
        assert_eq!(is_forest(&mut t, island), phased);
    }
}

/// Oubliette: "When this enchantment enters, target creature phases out until this enchantment
/// leaves the battlefield. Tap that creature as it phases in this way."
#[test]
fn a_permanent_phased_out_until_it_leaves_stays_phased_out() {
    cr!("400.11", "610.4", "610.4a", "702.26k", "800.4a");
    interp!("exiled-until-a-phased-out-permanent-leaves-the-game");
    supported("Oubliette");
    supported("Time and Tide");
    for phased in [false, true] {
        let mut t = TestGame::new(3);
        let ogre = t.battlefield(P1, "Gray Ogre");
        t.answer_targets(P0, &[obj(ogre)]);
        let oubliette = t.enter(P0, "Oubliette");
        t.resolve_all();
        assert!(t.obj_now(ogre).phased_out);
        if phased {
            phase_out(&mut t.g, vec![oubliette]);
            t.settle();
        }
        t.g.player_loses(P0);
        t.settle();
        assert_eq!(t.g.obj(oubliette).zone, Zone::Nowhere);
        assert_eq!(t.obj_now(ogre).phased_out, phased);
        assert_eq!(t.obj_now(ogre).tapped, !phased);
        // Not in its controller's untap step either; another effect can phase it in.
        a_round_later(&mut t);
        assert_eq!(t.obj_now(ogre).phased_out, phased);
        cast_resolve(&mut t, P2, "Time and Tide", &[]);
        assert!(!t.obj_now(ogre).phased_out);
    }
}

/// P1's abilities of P0's permanents wait on the stack as P0 leaves the game: what they do
/// "until it leaves the battlefield" doesn't begin if it has left, and begins, for good, if it
/// left the game phased out.
#[test]
fn an_ability_resolving_afterwards_starts_what_lasts_until_it_leaves() {
    cr!("113.7a", "610.3a", "610.3b", "702.26k", "800.4a");
    interp!("exiled-until-a-phased-out-permanent-leaves-the-game");
    supported("Gaea's Liege");
    supported("Banisher Priest");
    supported("Reanimate");
    for phased in [false, true] {
        let mut t = TestGame::new(3);
        t.set_step(P1, Step::PrecombatMain);
        let bears = t.battlefield(P2, "Grizzly Bears");
        let island = t.battlefield(P2, "Island");
        // P1 controls P0's creatures.
        t.battlefield(P1, "Forest");
        let priest = t.graveyard(P0, "Banisher Priest");
        cast(&mut t, P1, "Reanimate", &[obj(priest)]);
        t.answer_targets(P1, &[obj(bears)]); // (for the Priest's ability)
        t.resolve();
        t.settle();
        let priest = t.g.current(priest);
        let liege = t.battlefield(P0, "Gaea's Liege");
        t.g.obj_mut(liege).base_controller = P1;
        t.g.recompute();
        t.g.obj_mut(liege).summoning_sick = false;
        t.activate(P1, liege, 0, &[obj(island)]).unwrap();
        assert_eq!(t.stack_len(), 2);
        if phased {
            phase_out(&mut t.g, vec![priest, liege]);
            t.settle();
        }
        t.g.player_loses(P0);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        t.resolve_all();
        let then = if phased {
            Zone::Exile
        } else {
            Zone::Battlefield
        };
        assert_eq!(t.zone(bears), then);
        assert_eq!(is_forest(&mut t, island), phased);
        a_round_later(&mut t);
        assert_eq!(t.zone(bears), then);
        assert_eq!(is_forest(&mut t, island), phased);
    }
}

/// P0 put P1's Banisher Priest onto the battlefield under P0's control, and it exiled P2's
/// creature. As P0 leaves the game, the Priest is exiled, phased out or not: P2's creature
/// returns, and Super Shredder's "Whenever another permanent leaves the battlefield" triggers
/// (not if the Priest left the game phased out with its owner).
#[test]
fn one_exiled_as_its_controller_leaves_the_game_has_left_the_battlefield() {
    cr!("603.6c", "610.3", "610.3c", "702.26k", "702.26n", "800.4a");
    interp!("phased-out-permanent-exiled-as-its-controller-leaves");
    for card in ["Banisher Priest", "Reanimate", "Super Shredder"] {
        supported(card);
    }
    for phased in [false, true] {
        for leaves in [P0, P1] {
            let mut t = TestGame::new(4);
            t.set_step(P0, Step::PrecombatMain);
            let shredder = t.battlefield(P3, "Super Shredder");
            let bears = t.battlefield(P2, "Grizzly Bears");
            let card = t.graveyard(P1, "Banisher Priest");
            // (No land of P0's, which would leave too.)
            t.g.players[0].mana_pool.add_type(ManaType::B, 1);
            let reanimate = t.hand(P0, "Reanimate");
            t.cast(P0, reanimate).target(card).go();
            t.answer_targets(P0, &[obj(bears)]); // (for the Priest's ability)
            t.resolve_all();
            let priest = t.g.current(card);
            assert_eq!(t.obj_now(priest).controller, P0);
            assert_eq!(t.zone(bears), Zone::Exile);
            let seen = plus_counters(&t, shredder);
            if phased {
                phase_out(&mut t.g, vec![priest]);
                t.settle();
                assert_eq!(t.zone(bears), Zone::Exile);
            }
            t.g.player_loses(leaves);
            let what = format!("phased out {phased}, {leaves:?} leaves");
            let (gone, back) = match leaves {
                P0 => (Zone::Exile, true),
                _ => (Zone::Nowhere, !phased),
            };
            t.settle();
            assert_eq!(t.zone(priest), gone, "{what}");
            let then = if back { Zone::Battlefield } else { Zone::Exile };
            assert_eq!(t.zone(bears), then, "{what}");
            if back {
                assert_eq!(t.obj_now(bears).controller, P2);
            }
            t.resolve_all();
            let left = plus_counters(&t, shredder) - seen;
            assert_eq!(left, u32::from(back), "{what}");
        }
    }
}
