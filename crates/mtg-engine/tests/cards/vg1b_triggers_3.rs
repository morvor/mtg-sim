//! Structure-coverage tests (item `verified-gap-1`, half B), triggered abilities, part 3:
//! cast triggers, beginning-of-combat attachments, combat damage and dies triggers,
//! targeted triggers and library searches. Each row names its card, its setup and its own
//! expected outcome.

use super::vg1b_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn whenever_you_cast_a_spell_with_mana_value_4_or_greater_damage_each_opponent() {
    cr!("603.2", "601.2i", "202.3");
    // "Whenever you cast a spell with mana value 4 or greater, ~ deals N damage to each
    // opponent."
    rows(
        &[("Angry Rabble", 1), ("Enraged Flamecaster", 2)],
        |r| r.0,
        |&(name, n)| {
            supported(name);
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            cast_resolve(&mut t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.life(P1), 20, "mana value 2");
            cast_resolve(&mut t, P0, "Hill Giant", &[]);
            assert_eq!(t.life(P1), 20 - n, "mana value 4");
            assert_eq!(t.life(P0), 20);
        },
    );
}

#[test]
fn beginning_of_combat_attach_up_to_one_equipment_to_this() {
    cr!("603.2b", "115.1", "701.3a", "301.5a");
    // "At the beginning of combat on your turn, attach up to one target Equipment you
    // control to ~."
    rows(
        &["Captain America, First Avenger", "Sokka, Swordmaster"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let base = t.pt(c);
            let eq = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Bonesplitter");
            go_to(&mut t, Step::BeginningOfCombat);
            t.answer_targets(P0, &[obj(eq)]);
            t.resolve_all();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert!(ch.contains(&obj(eq)) && !ch.contains(&obj(theirs)));
            assert_eq!(t.obj_now(eq).attached_to, Some(Entity::Object(c)));
            assert_eq!(t.pt(c), (base.0 + 2, base.1), "Bonesplitter: +2/+0");
        },
    );
}

#[test]
fn whenever_this_deals_combat_damage_to_a_player_you_may_fetch_a_basic_land() {
    cr!("510.3a", "603.5", "701.23a", "701.24a");
    // "Whenever ~ deals combat damage to a player, you may search your library for a basic
    // land card, put it onto the battlefield tapped, then shuffle."
    rows(
        &["Centaur Rootcaster", "Atalan Jackal"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            t.library_top(P0, "Forest");
            t.library_top(P0, "Bayou");
            let lib = t.library_size(P0);
            t.answer_yes(P0, true);
            t.attack(&[(c, Entity::Player(P1))], &[]);
            t.resolve_all();
            let f = t.named_on_battlefield("Forest");
            assert_eq!(f.len(), 1);
            assert!(t.obj_now(f[0]).tapped, "tapped");
            assert!(t.named_on_battlefield("Bayou").is_empty(), "not basic");
            assert_eq!(t.library_size(P0), lib - 1);
            assert!(shuffled(&t, P0));
        },
    );
}

#[test]
fn whenever_equipped_creature_attacks_you_may_fetch_a_basic_land() {
    cr!("508.1m", "603.5", "701.23a", "301.5a");
    // Sword of the Animist: "Whenever equipped creature attacks, you may search your
    // library for a basic land card, put it onto the battlefield tapped, then shuffle."
    supported("Sword of the Animist");
    let mut t = TestGame::new(2);
    let sword = t.battlefield(P0, "Sword of the Animist");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let other = t.battlefield(P0, "Grizzly Bears");
    t.g.attach(sword, Entity::Object(bears));
    t.library_top(P0, "Forest");
    t.answer_yes(P0, true);
    t.attack(&[(other, Entity::Player(P1))], &[]);
    assert!(
        t.named_on_battlefield("Forest").is_empty(),
        "the equipped creature didn't attack"
    );
    t.advance_to(P0, Step::Upkeep);
    t.set_step(P0, Step::PrecombatMain);
    t.attack(&[(bears, Entity::Player(P1))], &[]);
    let f = t.named_on_battlefield("Forest");
    assert_eq!(f.len(), 1);
    assert!(t.obj_now(f[0]).tapped);
    assert_eq!(t.life(P1), 20 - 2 - 3, "the unequipped Bears, then the 3/3");
}

#[test]
fn whenever_this_becomes_the_target_of_a_spell_or_ability_mill() {
    cr!("603.2", "115.1", "701.17a");
    // "Whenever ~ becomes the target of a spell or ability, mill N cards."
    rows(
        &[("Cephalid Illusionist", 3), ("Cephalid Aristocrat", 2)],
        |r| r.0,
        |&(name, n)| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            cast_resolve(&mut t, P1, "Giant Growth", &[obj(c)]);
            assert_eq!(t.graveyard_size(P0), n, "an opponent's spell targets it");
            assert_eq!(t.graveyard_size(P1), 1, "the Giant Growth");
            cast_resolve(&mut t, P0, "Giant Growth", &[obj(c)]);
            assert_eq!(t.graveyard_size(P0), 2 * n + 1);
        },
    );
}

#[test]
fn when_this_dies_exile_the_top_card_you_may_play_it_until_your_next_turn_ends() {
    cr!("603.6c", "701.13a", "611.2a");
    ruling!(
        "Clockwork Percussionist",
        "You pay all costs and follow all timing rules for cards played this way"
    );
    // "When ~ dies, exile the top card of your library. You may play it until the end of
    // your next turn."
    rows(
        &["Clockwork Percussionist", "Sizzling Changeling"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let top = t.library_top(P0, "Grizzly Bears");
            kill(&mut t, c);
            assert_eq!(t.zone(top), Zone::Exile);
            let id = t.g.current(top);
            assert!(
                t.cast(P0, id).try_go().is_err(),
                "its mana cost must be paid"
            );
            t.clear_answers();
            t.lands(P0, "Forest", 2);
            t.cast(P0, id).go();
            t.resolve_all();
            assert_eq!(
                t.named_on_battlefield("Grizzly Bears").len(),
                1,
                "cast from exile"
            );
        },
    );
}

#[test]
fn when_this_enters_search_for_an_equipment_card() {
    cr!("603.6a", "701.23a", "701.20a", "701.24a");
    // "When ~ enters, search your library for an Equipment card, reveal it, put it into
    // your hand, then shuffle."
    rows(
        &["Fighter Class", "Cloud, Midgar Mercenary"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let eq = t.library_top(P0, "Bonesplitter");
            t.library_top(P0, "Sol Ring");
            t.answer_choose(P0, &[obj(eq)]);
            etb(&mut t, P0, name);
            assert_eq!(last_offered(&t), vec![obj(eq)], "only the Equipment card");
            assert!(t.in_hand(P0, "Bonesplitter"));
            assert!(!t.in_hand(P0, "Sol Ring"), "not an Equipment");
            assert_eq!(t.hand_size(P0), 1);
            assert!(shuffled(&t, P0));
        },
    );
}

#[test]
fn when_this_enters_reveal_the_top_card_artifacts_to_hand_rest_to_graveyard() {
    cr!("603.6a", "701.20a");
    // Neurok Familiar: "When ~ enters, reveal the top card of your library. If it's an
    // artifact card, put it into your hand. Otherwise, put it into your graveyard."
    supported("Neurok Familiar");
    let mut t = TestGame::new(2);
    t.library_top(P0, "Sol Ring");
    etb(&mut t, P0, "Neurok Familiar");
    assert!(t.in_hand(P0, "Sol Ring"));
    t.library_top(P0, "Grizzly Bears");
    etb(&mut t, P0, "Neurok Familiar");
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!(t.hand_size(P0), 1);
    // Chromescale Drake: "... reveal the top three cards of your library. Put all artifact
    // cards revealed this way into your hand and the rest into your graveyard."
    supported("Chromescale Drake");
    let mut t = TestGame::new(2);
    t.library_top(P0, "Sol Ring");
    t.library_top(P0, "Grizzly Bears");
    t.library_top(P0, "Ornithopter");
    t.library_top(P0, "Forest");
    etb(&mut t, P0, "Chromescale Drake");
    assert!(t.in_hand(P0, "Ornithopter"));
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert!(t.in_graveyard(P0, "Forest"));
    assert!(!t.in_hand(P0, "Sol Ring"), "only the top three");
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn upkeep_return_this_from_graveyard_if_you_have_more_cards_in_hand() {
    cr!("603.4", "603.2b", "603.5");
    // "At the beginning of your upkeep, if you have more cards in hand than each opponent,
    // you may return ~ from your graveyard to your hand."
    rows(
        &["Death of a Thousand Stings", "Exile into Darkness"],
        |r| *r,
        |&name| {
            supported(name);
            // Three cards in hand against two (P1 draws one in its turn): it returns.
            let mut t = TestGame::new(2);
            let c = t.graveyard(P0, name);
            for _ in 0..3 {
                t.hand(P0, "Grizzly Bears");
            }
            t.hand(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Hand(P0));
            // Two cards against two: it doesn't trigger.
            let mut t = TestGame::new(2);
            let c = t.graveyard(P0, name);
            t.hand(P0, "Grizzly Bears");
            t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.advance_to(P0, Step::Upkeep);
            t.settle();
            assert_eq!(waiting(&t), 0, "intervening if");
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        },
    );
}
