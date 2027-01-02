//! CR 608.2c: "that much damage" and "that much life" after an instruction with a number of its
//! own ("sacrifice any number of creatures") is that number, in an ability whose event has no
//! amount ("whenever chaos ensues").

use crate::r506_common::custom_card;
use crate::r703_common::supported;
use crate::r900_common::*;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::oracle::{self, CompileContext};
use mtg_engine::planechase::{self, PlanarFace};
use mtg_engine::testing::*;
use mtg_engine::types::{counters, TypeLine};
use mtg_engine::*;

/// A game on `plane`, where P0 controls three Memnites.
fn on_plane(plane: &str) -> (TestGame, Vec<ObjectId>) {
    let mut t = planechase_game(2, false);
    add_planar_deck(&mut t, P0, &[plane]);
    planechase::set_starting_plane(&mut t.g);
    let memnites = (0..3).map(|_| t.battlefield(P0, "Memnite")).collect();
    (t, memnites)
}

#[test]
fn kharasha_foothills_deals_as_much_damage_as_creatures_were_sacrificed() {
    cr!("608.2c", "311.7");
    ruling!(
        "Kharasha Foothills",
        "You choose the target of the chaos ability as you put that ability on the stack. You don't sacrifice any creatures until that ability resolves."
    );
    // "Whenever chaos ensues, you may sacrifice any number of creatures. If you do, Kharasha
    // Foothills deals that much damage to target creature." (Its other ability isn't compiled.)
    for n in [None, Some(2), Some(3)] {
        let (mut t, memnites) = on_plane("Kharasha Foothills");
        let ancients = t.battlefield(P1, "Indomitable Ancients");
        t.answer_targets(P0, &[Entity::Object(ancients)]);
        t.answer_yes(P0, n.is_some());
        let sacrificed = n.unwrap_or(0);
        let chosen = memnites[..sacrificed].iter().map(|m| Entity::Object(*m));
        t.answer_choose(P0, &chosen.collect::<Vec<_>>());
        roll_effect(&mut t, P0, PlanarFace::Chaos);
        assert_eq!(t.stack_len(), 1);
        assert_eq!(t.named_on_battlefield("Memnite").len(), 3);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Memnite").len(), 3 - sacrificed);
        assert_eq!(t.obj_now(ancients).damage, sacrificed as u32, "{n:?}");
    }
}

#[test]
fn that_much_life_is_as_much_as_permanents_were_sacrificed() {
    cr!("608.2c", "311.7");
    supported("Asmoranomardicadaistinaculdacar's Kitchen");
    // "Whenever Chaos ensues, you may sacrifice any number of artifacts or creatures. Draw that
    // many cards and lose that much life."
    let (mut t, memnites) = on_plane("Asmoranomardicadaistinaculdacar's Kitchen");
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[memnites[0], memnites[1]].map(Entity::Object));
    roll_effect(&mut t, P0, PlanarFace::Chaos);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Memnite").len(), 1);
    assert_eq!(t.hand_size(P0), hand + 2);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn that_much_is_the_events_amount_if_it_has_one() {
    cr!("608.2c");
    // A custom card with compiled text: 3 life was gained, and two cards are exiled.
    let text = "Whenever you gain life, you may exile two cards from your graveyard. If you do, this creature deals that much damage to target opponent.";
    let mut t = TestGame::new(2);
    let penitent = custom_card("Penitent", "Creature — Human", Some((1, 1)), text);
    t.custom(P0, penitent, Zone::Battlefield);
    let cards = ["Shock", "Forest"].map(|n| t.graveyard(P0, n));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &cards.map(Entity::Object));
    t.g.gain_life(P0, 3);
    t.settle();
    t.resolve_all();
    assert!(!t.in_graveyard(P0, "Shock") && !t.in_graveyard(P0, "Forest"));
    assert_eq!(t.life(P1), 17);
}

#[test]
fn that_much_in_an_ability_creatures_gain_is_the_amount_of_its_own_event() {
    cr!("608.2c");
    // A custom card with compiled text. Two artifacts are sacrificed: 2 damage. The ability
    // the creatures gain has an event with an amount: Hill Giant's 3 damage.
    let text = "When this creature enters, you may sacrifice any number of artifacts. If you do, this creature deals that much damage to target opponent. Creatures you control gain \"Whenever this creature deals damage, you gain that much life\" until end of turn.";
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let memnites = [(); 2].map(|()| t.battlefield(P0, "Memnite"));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &memnites.map(Entity::Object));
    let arsonist = custom_card("Arsonist", "Creature — Human", Some((1, 1)), text);
    let arsonist = t.custom(P0, arsonist, Zone::Graveyard(P0));
    t.g.move_object(arsonist, Zone::Battlefield, MoveCause::Effect, Some(P0));
    t.resolve();
    assert_eq!((t.life(P0), t.life(P1)), (20, 18));
    t.g.deal_damage(giant, Entity::Player(P1), 3, false);
    t.settle();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (23, 15));
}

#[test]
fn that_much_in_an_emblem_is_the_amount_of_the_emblems_event() {
    cr!("114.4");
    supported("Professor Dellian Fel");
    // "−6: You get an emblem with "Whenever you gain life, target opponent loses that much
    // life."": the activated ability has no event, the emblem's ability has one.
    let mut t = TestGame::new(2);
    let fel = t.battlefield(P0, "Professor Dellian Fel");
    let loyalty = &mut t.g.objects[fel.0 as usize].counters;
    loyalty.insert(counters::LOYALTY.into(), 6);
    t.g.recompute();
    t.activate(P0, fel, 3, &[]).unwrap();
    t.resolve();
    t.g.gain_life(P0, 3);
    t.settle();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (23, 17));
}

/// Whether the compiler reads all of `text`, on a card of the type `type_line`.
fn understood(type_line: &str, text: &str) -> bool {
    let tl = TypeLine::parse(type_line);
    let ctx = CompileContext {
        card_name: "Probe",
        full_name: "Probe",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    oracle::compile(text, &ctx).unsupported.is_empty()
}

#[test]
fn that_much_with_no_number_before_it_isnt_understood() {
    cr!("608.2c");
    // "That much" mustn't be read as the amount of an event that has none, or of no event at
    // all (it would be 0).
    for trigger in [
        "When ~ enters",
        "Whenever ~ attacks",
        "Whenever ~ enters or attacks",
        "Whenever ~ enters or deals combat damage to a player",
        "When ~ dies",
        "Whenever ~ becomes tapped",
        "Whenever ~ blocks",
        "Whenever you cast a creature spell",
        // (Which card of the turn it is, or whether the flip was won, isn't an amount.)
        "Whenever you draw a card",
        "Whenever you flip a coin",
        "Whenever chaos ensues",
        "At the beginning of your upkeep",
    ] {
        let read = |effect: &str| understood("Creature — Test", &format!("{trigger}, {effect}"));
        assert!(read("~ deals 2 damage to any target."), "{trigger}");
        assert!(
            !read("~ deals that much damage to any target."),
            "{trigger}"
        );
        let reflexive = "you may tap ~. When you do, ~ deals that much damage to any target.";
        assert!(!read(reflexive), "{trigger}");
    }
    // (Imminent Doom's condition names one: the mana value.)
    let doom = "Whenever you cast a spell with mana value equal to the number of doom counters on ~, ~ deals that much damage to any target.";
    assert!(understood("Enchantment", doom));
    for (damage, read) in [("2", true), ("that much", false)] {
        let text = format!("Tap target creature. ~ deals {damage} damage to any target.");
        assert_eq!(understood("Sorcery", &text), read, "{text}");
        let text = format!("{{T}}: Draw a card. ~ deals {damage} damage to any target.");
        assert_eq!(understood("Artifact", &text), read, "{text}");
    }
}
