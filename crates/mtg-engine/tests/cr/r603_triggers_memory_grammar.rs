//! The constructs compiled for the formerly hand-written trigger, history and linked-memory
//! abilities (work item compile-manual-triggers-memory), on neutral wordings (custom cards,
//! not the cards the wordings come from): other costs, objects, numbers, counter kinds and
//! players than the printed cards use. Each checks that the text compiles and how it
//! behaves in a game.

use super::r600_common::compile_def;
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The compiled definition of a custom card with `text`, none of it unsupported.
fn compiled(name: &str, type_line: &str, text: &str) -> mtg_engine::card::CardDef {
    let def = compile_def(name, type_line, "{1}", text);
    assert!(
        !def.faces[0]
            .chars
            .abilities
            .iter()
            .any(|a| matches!(a.kind, AbilityKind::Unsupported(_))),
        "{text}: {:?}",
        def.faces[0].chars.abilities
    );
    def
}

#[test]
fn discard_the_last_card_you_drew_this_turn_as_another_cost() {
    cr!("118.3", "121.2");
    let def = compiled(
        "Last Draw Altar",
        "Artifact",
        "{1}, Discard the last card you drew this turn: You gain 3 life.",
    );
    let mut t = TestGame::new(2);
    let altar = t.custom(P0, def, Zone::Battlefield);
    t.lands(P0, "Plains", 1);
    t.library_top(P0, "Gray Ogre");
    t.library_top(P0, "Grizzly Bears");
    t.g.draw_cards(P0, 2);
    t.g.flush_events();
    t.activate(P0, altar, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Gray Ogre"));
    assert!(t.in_hand(P0, "Grizzly Bears"));
    assert_eq!(t.life(P0), 23);
}

#[test]
fn an_opponent_choosing_to_put_cards_on_the_bottom_while_scrying() {
    cr!("701.22a", "603.2");
    let def = compiled(
        "Scry Watcher",
        "Enchantment",
        "Whenever an opponent chooses to put one or more cards on the bottom of their library while scrying, you gain 2 life.",
    );
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let a = t.library_top(P1, "Island");
    t.answer(P1, DecisionKind::Scry, Answer::Split(vec![], vec![a]));
    mtg_engine::library::scry(&mut t.g, P1, 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    // Your own scry doesn't.
    let b = t.library_top(P0, "Island");
    t.answer(P0, DecisionKind::Scry, Answer::Split(vec![], vec![b]));
    mtg_engine::library::scry(&mut t.g, P0, 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
}

#[test]
fn for_each_spell_or_ability_that_caused_a_player_to_guess() {
    cr!("603.2");
    let def = compiled(
        "Guess Counter",
        "Enchantment",
        "At the beginning of each end step, you gain 3 life for each spell or ability that caused one or more players to guess this turn.",
    );
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    // Liar's Pendulum: "{2}, {T}: Choose a card name. Target opponent guesses whether a
    // card with that name is in your hand. ..."
    let pendulum = t.battlefield(P0, "Liar's Pendulum");
    t.lands(P0, "Island", 2);
    t.activate(P0, pendulum, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.life(P0), 23);
}

#[test]
fn a_mana_ability_of_a_land_you_control_resolves() {
    cr!("605.3b", "603.2");
    let def = compiled(
        "Mana Echo",
        "Enchantment",
        "Whenever a mana ability of a land you control resolves, you gain 1 life.",
    );
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let land = t.battlefield(P0, "Forest");
    t.activate(P0, land, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
}

#[test]
fn when_its_power_becomes_a_number_this_way() {
    cr!("603.12");
    let def = compiled(
        "Pump Golem",
        "Artifact Creature — Golem",
        "{1}: This creature gets +2/+0 until end of turn. When its power becomes 4 this way, you draw a card.",
    );
    let mut t = TestGame::new(2);
    let golem = t.custom(P0, def, Zone::Battlefield);
    t.g.objects[golem.0 as usize].base.power = Some(0);
    t.g.objects[golem.0 as usize].base.toughness = Some(1);
    t.g.recompute();
    t.lands(P0, "Plains", 3);
    let hand = t.hand_size(P0);
    for _ in 0..3 {
        t.activate(P0, golem, 0, &[]).unwrap();
        t.resolve_all();
    }
    // 2, 4 (draw), 6.
    assert_eq!(t.pt(golem).0, 6);
    assert_eq!(t.hand_size(P0), hand + 1);
}

#[test]
fn until_a_player_casts_an_artifact_spell() {
    cr!("611.2a", "601.2i");
    let def = compiled(
        "Silencer",
        "Artifact",
        "{T}: Target creature loses all abilities until a player casts an artifact spell.",
    );
    let mut t = TestGame::new(2);
    let silencer = t.custom(P0, def, Zone::Battlefield);
    let angel = t.battlefield(P1, "Serra Angel");
    t.activate(P0, silencer, 0, &[Entity::Object(angel)])
        .unwrap();
    t.resolve_all();
    assert!(t.obj_now(angel).chars.abilities.is_empty());
    // A creature spell doesn't end it; an artifact spell does.
    t.lands(P0, "Forest", 2);
    let bear = t.hand(P0, "Grizzly Bears");
    t.cast(P0, bear).go();
    t.resolve_all();
    assert!(t.obj_now(angel).chars.abilities.is_empty());
    let thopter = t.hand(P0, "Ornithopter");
    t.cast(P0, thopter).go();
    assert!(!t.obj_now(angel).chars.abilities.is_empty());
}

#[test]
fn a_state_trigger_for_each_creature_with_n_counters() {
    cr!("603.8");
    let def = compiled(
        "Age Reaper",
        "Enchantment",
        "Whenever a creature has three or more age counters on it, destroy it.",
    );
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Hill Giant");
    let c = t.battlefield(P1, "Craw Wurm");
    t.g.add_counters(Entity::Object(a), "age", 3, None);
    t.g.add_counters(Entity::Object(b), "age", 4, None);
    t.g.add_counters(Entity::Object(c), "age", 2, None);
    t.resolve_all();
    assert!(!t.on_battlefield(a));
    assert!(!t.on_battlefield(b));
    assert!(t.on_battlefield(c));
}

#[test]
fn each_opponent_reveals_each_card_they_draw() {
    cr!("701.20a", "121.1");
    let def = compiled(
        "Glass Hands",
        "Enchantment",
        "Each opponent reveals each card they draw.",
    );
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    t.library_top(P1, "Shock");
    t.g.draw_cards(P1, 1);
    assert!(t.dump_log().contains("reveals Shock"));
    t.library_top(P0, "Lightning Bolt");
    t.g.draw_cards(P0, 1);
    assert!(!t.dump_log().contains("reveals Lightning Bolt"));
}

#[test]
fn return_it_during_your_next_untap_step_from_another_ability() {
    cr!("502.3");
    let def = compiled(
        "Fleeting Vault",
        "Artifact",
        "{T}: Add {C}{C}. During your next untap step, as you untap your permanents, return this artifact to its owner's hand.",
    );
    let mut t = TestGame::new(2);
    let vault = t.custom(P0, def, Zone::Battlefield);
    t.activate(P0, vault, 0, &[]).unwrap();
    t.advance_to(P1, Step::Upkeep);
    assert!(t.on_battlefield(vault));
    t.advance_to(P0, Step::Upkeep);
    assert!(!t.on_battlefield(vault));
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn untap_replacement_with_another_counter_kind() {
    cr!("502.3", "614.1a");
    let def = compiled(
        "Charged Idol",
        "Artifact",
        "If this artifact would untap during your untap step, remove a charge counter from it instead. If you do, untap it.",
    );
    let mut t = TestGame::new(2);
    let idol = t.custom(P0, def, Zone::Battlefield);
    t.g.add_counters(Entity::Object(idol), "charge", 1, None);
    t.g.objects[idol.0 as usize].tapped = true;
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(!t.obj_now(idol).tapped);
    assert_eq!(t.counters(idol, "charge"), 0);
    // No counter left: it stays tapped.
    t.g.objects[idol.0 as usize].tapped = true;
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(t.obj_now(idol).tapped);
}
