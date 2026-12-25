//! Noted mana (CR 607.2e, `src/noted_mana.rs`): Jeweled Amulet notes the type of mana
//! spent to activate it and adds one mana of that type; Ice Cauldron notes the type and
//! amount.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::mana::ManaType;
use mtg_engine::noted_mana::to_be_noted;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

fn pool(t: &TestGame, p: PlayerId) -> Vec<ManaType> {
    t.g.player(p).mana_pool.mana.iter().map(|m| m.ty).collect()
}

#[test]
fn jeweled_amulet_stores_mana_of_the_type_spent_to_charge_it() {
    cr!("607.2e");
    let mut t = TestGame::new(2);
    let amulet = t.battlefield(P0, "Jeweled Amulet");
    t.lands(P0, "Forest", 1);
    t.activate(P0, amulet, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(amulet, "charge"), 1);
    // A second charge isn't allowed while it has a charge counter.
    t.g.untap(amulet);
    assert!(t.activate(P0, amulet, 0, &[]).is_err());
    t.activate(P0, amulet, 1, &[]).unwrap();
    assert_eq!(t.counters(amulet, "charge"), 0);
    assert_eq!(pool(&t, P0), vec![ManaType::G]);
}

#[test]
fn jeweled_amulet_uses_the_last_noted_type_and_colorless_can_be_noted() {
    cr!("607.2e");
    ruling!(
        "Jeweled Amulet",
        "The types of mana are white, blue, black, red, green, and colorless."
    );
    let mut t = TestGame::new(2);
    let amulet = t.battlefield(P0, "Jeweled Amulet");
    t.lands(P0, "Island", 1);
    t.activate(P0, amulet, 0, &[]).unwrap();
    t.resolve_all();
    t.g.untap(amulet);
    t.activate(P0, amulet, 1, &[]).unwrap();
    assert_eq!(pool(&t, P0), vec![ManaType::U]);
    t.g.players[P0.idx()].mana_pool.mana.clear();
    t.g.untap(amulet);
    t.lands(P0, "Wastes", 1);
    t.activate(P0, amulet, 0, &[]).unwrap();
    t.resolve_all();
    t.g.untap(amulet);
    t.activate(P0, amulet, 1, &[]).unwrap();
    assert_eq!(pool(&t, P0), vec![ManaType::C]);
}

#[test]
fn jeweled_amulet_with_no_type_noted_adds_no_mana() {
    cr!("607.5a");
    ruling!("Jeweled Amulet", "the second ability will produce no mana");
    let mut t = TestGame::new(2);
    let amulet = t.battlefield(P0, "Jeweled Amulet");
    t.g.add_counters(Entity::Object(amulet), "charge", 1, None);
    t.activate(P0, amulet, 1, &[]).unwrap();
    assert_eq!(t.counters(amulet, "charge"), 0);
    assert!(pool(&t, P0).is_empty());
}

#[test]
fn a_new_object_has_no_note() {
    cr!("400.7", "607.5a");
    let mut t = TestGame::new(2);
    let amulet = t.battlefield(P0, "Jeweled Amulet");
    t.lands(P0, "Forest", 1);
    t.activate(P0, amulet, 0, &[]).unwrap();
    t.resolve_all();
    // It's flickered: the new object keeps no note, even with a charge counter.
    let ex = t.g.exile_object(amulet, None).unwrap();
    let new =
        t.g.move_object(ex, Zone::Battlefield, MoveCause::Effect, Some(P0))
            .unwrap();
    t.g.add_counters(Entity::Object(new), "charge", 1, None);
    t.g.untap(new);
    t.activate(P0, new, 1, &[]).unwrap();
    assert!(pool(&t, P0).is_empty());
}

#[test]
fn the_type_that_paid_the_activation_cost_is_chosen_as_its_paid() {
    cr!("601.2f", "601.2h", "602.2b", "607.2e");
    interp!("jeweled-amulet-several-types");
    use ManaType::{G, U};
    for (picked, noted) in [(None, U), (Some(1), G)] {
        let mut t = TestGame::new(2);
        // "Activated abilities cost {2} more to activate unless they're mana abilities."
        t.battlefield(P1, "Suppression Field");
        let amulet = t.battlefield(P0, "Jeweled Amulet");
        t.lands(P0, "Forest", 1);
        t.lands(P0, "Island", 2);
        // Types are offered in WUBRGC order, {U} then {G}: which of them paid the {1}, the
        // others paying the increase.
        if let Some(i) = picked {
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
        }
        t.activate(P0, amulet, 0, &[]).unwrap();
        let asked = |t: &TestGame| {
            let options = t.asked().into_iter().filter_map(|(p, d)| match d {
                Decision::ChooseOption { options, .. } => Some((p, options)),
                _ => None,
            });
            options.collect::<Vec<_>>()
        };
        // Chosen with the ability still on the stack, and not again as it resolves.
        assert_eq!(t.g.stack.len(), 1);
        let once = vec![(P0, vec!["U".to_string(), "G".to_string()])];
        assert_eq!(asked(&t), once);
        t.resolve_all();
        assert_eq!(asked(&t), once);
        t.g.untap(amulet);
        t.activate(P0, amulet, 1, &[]).unwrap();
        assert_eq!(pool(&t, P0), vec![noted]);
    }
}

#[test]
fn a_type_is_asked_for_only_when_several_were_spent() {
    cr!("601.2h", "607.2e");
    interp!("jeweled-amulet-several-types");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Suppression Field");
    let amulet = t.battlefield(P0, "Jeweled Amulet");
    t.lands(P0, "Forest", 3);
    t.activate(P0, amulet, 0, &[]).unwrap();
    t.resolve_all();
    let options = t.asked();
    let mut options = options.iter().map(|(_, d)| d);
    assert!(!options.any(|d| matches!(d, Decision::ChooseOption { .. })));
    t.g.untap(amulet);
    t.activate(P0, amulet, 1, &[]).unwrap();
    assert_eq!(pool(&t, P0), vec![ManaType::G]);
}

#[test]
fn ice_cauldron_charged_for_no_mana_adds_none() {
    cr!("607.2e");
    ruling!(
        "Ice Cauldron",
        "X can be zero. This places a zero mana counter on the Cauldron."
    );
    ruling!(
        "Ice Cauldron",
        "Produces mana of the last type used to put a counter on itself, not via any other charge counters."
    );
    // The note of no mana replaces the note of the charge before.
    let mut t = TestGame::new(2);
    let cauldron = t.battlefield(P0, "Ice Cauldron");
    for x in [2, 0] {
        let mana = &mut t.g.players[P0.idx()].mana_pool;
        mana.mana.clear();
        mana.add_type(ManaType::G, x);
        t.answer(P0, DecisionKind::X, Answer::Number(x as i64));
        t.activate(P0, cauldron, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.counters(cauldron, "charge"), 1);
        t.g.untap(cauldron);
        t.activate(P0, cauldron, 1, &[]).unwrap();
        assert_eq!(pool(&t, P0), vec![ManaType::G; x as usize]);
        t.g.untap(cauldron);
    }
}

#[test]
fn a_copy_of_the_ability_notes_no_mana() {
    cr!("707.10", "607.2e");
    use ManaType::{C, G, R, U};
    // Mana isn't an object, so a copy doesn't look at what was spent on the original: it leaves
    // Jeweled Amulet's last noted type as it was, and notes an amount of zero for Ice Cauldron.
    for (name, answer, adds) in [("Jeweled Amulet", 1, vec![U]), ("Ice Cauldron", 0, vec![])] {
        let mut t = TestGame::new(2);
        let artifact = t.battlefield(P0, name);
        let charge = |t: &mut TestGame, mana: &[(ManaType, u32)]| {
            t.g.players[P0.idx()].mana_pool.mana.clear();
            for (ty, n) in mana {
                t.g.players[P0.idx()].mana_pool.add_type(*ty, *n);
            }
            if name == "Ice Cauldron" {
                t.answer(P0, DecisionKind::X, Answer::Number(1));
            }
            t.g.untap(artifact);
            t.activate(P0, artifact, 0, &[]).unwrap();
        };
        charge(&mut t, &[(U, 1)]);
        t.resolve_all();
        t.g.untap(artifact);
        t.activate(P0, artifact, 1, &[]).unwrap();
        assert_eq!(pool(&t, P0), vec![U]);
        // Charged again: {G} paid the activation cost and {R}{R} Suppression Field's increase
        // (the options are R and G: the Amulet's is what paid the cost, the Cauldron's each
        // mana that didn't).
        t.battlefield(P1, "Suppression Field");
        t.battlefield(P0, "Rings of Brighthearth");
        for _ in 0..2 {
            t.answer(P0, DecisionKind::Option, Answer::Index(answer));
        }
        charge(&mut t, &[(G, 1), (R, 2)]);
        // P0 pays {2} to copy it.
        t.g.players[P0.idx()].mana_pool.add_type(C, 2);
        t.answer_yes(P0, true);
        t.settle();
        t.resolve();
        let [original, copy] = t.g.stack[..] else {
            panic!("the ability and its copy: {:?}", t.g.stack);
        };
        assert_eq!(to_be_noted(&t.g, original), Some(vec![G]), "{name}");
        assert_eq!(to_be_noted(&t.g, copy), Some(vec![]), "{name}");
        // Only the copy resolves.
        let stifle = t.hand(P1, "Stifle");
        t.lands(P1, "Island", 1);
        t.cast(P1, stifle).target(original).go();
        t.resolve_all();
        assert_eq!(t.counters(artifact, "charge"), 1);
        t.g.untap(artifact);
        t.activate(P0, artifact, 1, &[]).unwrap();
        assert_eq!(pool(&t, P0), adds, "{name}");
    }
}
