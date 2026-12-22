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

#[test]
fn counter_target_spell_if_it_would_destroy_a_creature_you_control() {
    cr!("701.6a", "701.8a");
    let def = compiled(
        "Ward Stone",
        "Artifact",
        "{T}: Counter target spell if it would destroy a creature you control.",
    );
    let mut t = TestGame::new(2);
    let stone = t.custom(P0, def, Zone::Battlefield);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    // Doom Blade would destroy the Bears: countered.
    t.lands(P1, "Swamp", 2);
    let blade = t.hand(P1, "Doom Blade");
    let spell = t.cast(P1, blade).target(bears).go();
    t.activate(P0, stone, 0, &[Entity::Object(spell)]).unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(bears));
    assert!(t.in_graveyard(P1, "Doom Blade"));
    // Shock would only deal it damage: not countered.
    t.g.objects[stone.0 as usize].tapped = false;
    t.lands(P1, "Mountain", 1);
    let shock = t.hand(P1, "Shock");
    let spell = t.cast(P1, shock).target(bears).go();
    t.activate(P0, stone, 0, &[Entity::Object(spell)]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
}

#[test]
fn simultaneously_sacrifice_a_creature_and_return_a_creature_card() {
    cr!("701.21a", "608.2b");
    let def = compiled(
        "Soul Swapper",
        "Artifact",
        "{T}: Choose target creature a player controls and target creature card in that player's graveyard. If both targets are still legal as this ability resolves, that player simultaneously sacrifices the creature and returns the creature card to the battlefield.",
    );
    let mut t = TestGame::new(2);
    let swapper = t.custom(P0, def, Zone::Battlefield);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.graveyard(P1, "Hill Giant");
    t.activate(
        P0,
        swapper,
        0,
        &[Entity::Object(bears), Entity::Object(giant)],
    )
    .unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    let g = t.named_on_battlefield("Hill Giant");
    assert_eq!(g.len(), 1);
    assert_eq!(t.g.obj(g[0]).controller, P1);
}

#[test]
fn a_creature_becomes_the_target_of_an_ability_of_an_artifact_you_control() {
    cr!("115.1", "603.2");
    let def = compiled(
        "Watcher",
        "Enchantment",
        "Whenever a creature becomes the target of an ability of an artifact you control, you gain 2 life.",
    );
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let bears = t.battlefield(P1, "Grizzly Bears");
    // Icy Manipulator: "{1}, {T}: Tap target artifact, creature, or land."
    let icy = t.battlefield(P0, "Icy Manipulator");
    t.lands(P0, "Forest", 2);
    t.activate(P0, icy, 0, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    // A spell targeting it doesn't.
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(bears).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
}

#[test]
fn you_own_a_card_named_this_in_three_zones() {
    cr!("104.2b", "108.3");
    let text = "At the beginning of your upkeep, you win the game if you own a card named Triad Sigil in your hand, in your graveyard, and on the battlefield.";
    let def = compiled("Triad Sigil", "Enchantment", text);
    let setup = |in_graveyard: bool| {
        let mut t = TestGame::new(2);
        t.custom(P0, def.clone(), Zone::Battlefield);
        t.custom(P0, def.clone(), Zone::Hand(P0));
        if in_graveyard {
            t.custom(P0, def.clone(), Zone::Graveyard(P0));
        }
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        t
    };
    assert_eq!(setup(true).g.result, Some(GameResult::Win(vec![P0])));
    assert!(setup(false).g.result.is_none());
}

#[test]
fn if_it_doesnt_have_another_quoted_ability_it_gains_it() {
    cr!("113.10");
    let def = compiled(
        "Blessing Rod",
        "Artifact",
        "{T}: Put a +1/+1 counter on target creature. If it doesn't have \"At the beginning of your end step, you gain 1 life,\" it gains that ability.",
    );
    let mut t = TestGame::new(2);
    let rod = t.custom(P0, def, Zone::Battlefield);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let granted = |t: &TestGame| {
        t.obj_now(bears)
            .chars
            .abilities
            .iter()
            .filter(|a| {
                a.text
                    .starts_with("At the beginning of your end step, you gain 1 life")
            })
            .count()
    };
    for n in 1..=2 {
        t.g.objects[rod.0 as usize].tapped = false;
        t.activate(P0, rod, 0, &[Entity::Object(bears)]).unwrap();
        t.resolve_all();
        assert_eq!(t.counters(bears, "+1/+1"), n);
        assert_eq!(granted(&t), 1, "gained once");
    }
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
}

#[test]
fn if_it_wasnt_put_onto_the_battlefield_with_this_ability_on_another_trigger() {
    cr!("603.4");
    let def = compiled(
        "Open Gate",
        "Enchantment",
        "Whenever another creature you control enters, if it wasn't put onto the battlefield with this ability, you may put a creature card from your hand onto the battlefield.",
    );
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let ogre = t.hand(P0, "Gray Ogre");
    let bears = t.hand(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(ogre)]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.enter(P0, "Hill Giant");
    t.resolve_all();
    // The Ogre it put there doesn't trigger it.
    assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 1);
    assert!(t.in_hand(P0, "Grizzly Bears"));
}

#[test]
fn when_an_exiled_card_enters_under_your_control_this_way_on_another_card() {
    cr!("603.7", "610.3c");
    let mut def = compiled(
        "Hoarder",
        "Creature — Bird",
        "When this creature enters, exile another target creature until this creature leaves the battlefield. When an exiled card enters under your control this way, you gain 3 life.",
    );
    def.faces[0].chars.power = Some(1);
    def.faces[0].chars.toughness = Some(1);
    // Exiles `target`, then the Hoarder leaves: P0's life total after.
    let run = |owner: PlayerId| {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(owner, "Grizzly Bears");
        t.answer_targets(P0, &[Entity::Object(bears)]);
        let hoarder = t.custom(P0, def.clone(), Zone::Nowhere);
        let hoarder =
            t.g.move_object(
                hoarder,
                Zone::Battlefield,
                mtg_engine::events::MoveCause::Effect,
                Some(P0),
            )
            .unwrap();
        t.resolve_all();
        assert!(t.in_exile("Grizzly Bears"), "{}", t.dump_log());
        t.g.destroy(hoarder, None);
        t.resolve_all();
        let back = t.named_on_battlefield("Grizzly Bears");
        assert_eq!(back.len(), 1);
        assert_eq!(t.g.obj(back[0]).controller, owner);
        t.life(P0)
    };
    // An opponent's creature returns under its owner's control: nothing.
    assert_eq!(run(P1), 20);
    // Your own creature returns under your control: you gain 3 life.
    assert_eq!(run(P0), 23);
}

#[test]
fn a_player_draws_a_card_with_the_chosen_name() {
    cr!("121.1", "603.2");
    let def = compiled(
        "Name Watcher",
        "Enchantment",
        "Whenever a player draws a card with the chosen name, you gain 2 life.",
    );
    let mut t = TestGame::new(2);
    let w = t.custom(P0, def, Zone::Battlefield);
    t.g.objects[w.0 as usize].choices.card_name = Some("Shock".into());
    t.g.recompute();
    t.library_top(P1, "Shock");
    t.g.draw_cards(P1, 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    t.library_top(P0, "Shock");
    t.g.draw_cards(P0, 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 24);
    t.library_top(P1, "Lightning Bolt");
    t.g.draw_cards(P1, 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 24);
}

#[test]
fn the_controller_of_the_last_instant_spell_that_dealt_damage_to_you() {
    cr!("120.3a");
    let def = compiled(
        "Retort",
        "Instant",
        "Retort deals 2 damage to the controller of the last instant spell that dealt damage to you this turn.",
    );
    let mut t = TestGame::new(3);
    for (p, name) in [(P1, "Shock"), (P2, "Lightning Bolt")] {
        t.lands(p, "Mountain", 1);
        let c = t.hand(p, name);
        t.cast_with(p, c, &[Entity::Player(P0)]).unwrap();
        t.resolve_all();
    }
    // A sorcery after them doesn't count.
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let spike = t.hand(P1, "Lava Spike");
    t.cast_with(P1, spike, &[Entity::Player(P0)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 12);
    t.lands(P0, "Island", 1);
    let r = t.custom(P0, def, Zone::Hand(P0));
    t.g.turn.priority = Some(P0);
    t.cast_with(P0, r, &[]).unwrap();
    t.resolve_all();
    // P2's Lightning Bolt was the last instant.
    assert_eq!(t.life(P2), 18);
    assert_eq!(t.life(P1), 20);
}
