//! CR 603.2, 603.4, 603.10, 608.2c: the steps of a keyword action, and the instructions of a
//! procedure or a villainous choice, are performed one after another: an ability triggers as
//! each step's event occurs, and a condition in it is checked then, before the next step
//! changes the game.

use crate::r105_util::card_from_text;
use crate::r703_common::supported;
use mtg_engine::decision::Answer;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn option(t: &mut TestGame, p: PlayerId, i: usize) {
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

#[test]
fn a_villainous_choices_actions_are_done_before_the_next_player_faces_it() {
    cr!("603.2", "608.2c", "701.55a", "701.55d");
    supported("The Dalek Emperor");
    // "At the beginning of combat on your turn, each opponent faces a villainous choice — That
    // player sacrifices a creature of their choice, or you create a 3/3 black Dalek artifact
    // creature token with menace.": P1 chooses first, then P2. One of them has "Whenever
    // another creature enters, you gain 1 life."
    for (warden_of, gained) in [(P2, 1), (P1, 0)] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "The Dalek Emperor");
        let warden = t.battlefield(warden_of, "Soul Warden");
        for p in [P1, P2] {
            option(&mut t, p, (p != warden_of) as usize);
        }
        t.advance_to(P0, Step::BeginningOfCombat);
        t.resolve_all();
        assert!(!t.on_battlefield(warden));
        assert_eq!(t.named_on_battlefield("Dalek Token").len(), 1);
        // The Dalek P1 chose to give entered while P2 still had the Soul Warden.
        assert_eq!(t.life(warden_of), 20 + gained, "{warden_of}");
    }
}

#[test]
fn a_card_is_drawn_before_one_is_discarded() {
    cr!("603.4", "608.2c", "701.50a", "701.70a");
    ruling!(
        "Starving Revenant",
        "Each of these abilities checks your graveyard at the moment it would trigger"
    );
    supported("Starving Revenant");
    // "Whenever you draw a card, if there are eight or more permanent cards in your graveyard,
    // target opponent loses 1 life and you gain 1 life.": the card discarded after the draw is
    // the eighth, or the ninth.
    for name in ["Red Room Recruit", "Patient Instructor"] {
        supported(name);
        for (cards, life) in [(7, 20), (8, 21)] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Starving Revenant");
            for _ in 0..cards {
                t.graveyard(P0, "Grizzly Bears");
            }
            let bears = t.hand(P0, "Grizzly Bears");
            t.library_top(P0, "Shock");
            t.enter(P0, name);
            t.answer_choose(P0, &[Entity::Object(bears)]);
            t.resolve_all();
            assert_eq!(t.graveyard_size(P0), cards + 1, "{name}");
            assert!(t.in_hand(P0, "Shock"));
            assert_eq!([P0, P1].map(|p| t.life(p)), [life, 40 - life], "{name}");
        }
    }
}

#[test]
fn a_card_discarded_to_connive_is_in_the_graveyard_as_the_counter_is_put() {
    cr!("603.4", "608.2c", "701.50a");
    // "Whenever one or more +1/+1 counters are put on a creature you control, if this card is
    // in your graveyard, you may put this card on top of your library."
    supported("Moss-Pit Skeleton");
    let mut t = TestGame::new(2);
    let skeleton = t.hand(P0, "Moss-Pit Skeleton");
    let recruit = t.enter(P0, "Red Room Recruit");
    t.answer_choose(P0, &[Entity::Object(skeleton)]);
    t.resolve();
    assert_eq!(t.counters(recruit, "+1/+1"), 1);
    assert_eq!(t.zone(skeleton), Zone::Graveyard(P0));
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn a_creature_that_explores_gets_its_counter_before_the_card_goes_to_the_graveyard() {
    cr!("603.4", "608.2c", "701.44a");
    ruling!(
        "Moss-Pit Skeleton",
        "Moss-Pit Skeleton's last ability triggers only if it's already in your graveyard as +1/+1 counters are put onto a creature you control."
    );
    supported("Moss-Pit Skeleton");
    supported("River Herald Scout");
    for there_already in [false, true] {
        let mut t = TestGame::new(2);
        let skeleton = if there_already {
            t.graveyard(P0, "Moss-Pit Skeleton");
            t.library_top(P0, "Grizzly Bears")
        } else {
            t.library_top(P0, "Moss-Pit Skeleton")
        };
        let scout = t.enter(P0, "River Herald Scout");
        // Put the revealed card into the graveyard.
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(t.counters(scout, "+1/+1"), 1);
        assert_eq!(t.zone(t.g.current(skeleton)), Zone::Graveyard(P0));
        assert_eq!(t.stack_len(), there_already as usize);
    }
}

#[test]
fn a_creature_that_explores_again_does_so_after_the_first_time() {
    cr!("603.4", "608.2c", "701.44a");
    supported("Jadelight Spelunker");
    // "When this creature enters, it explores X times.": Moss-Pit Skeleton is put into the
    // graveyard the first time, and is there as the second time's counter is put. The creature
    // has power 3 as the second card is put into the graveyard, not as the first one is.
    let power = "Whenever a card is put into your graveyard from anywhere, if you control a creature with power 3 or greater, you gain 1 life.";
    for (first, text) in [("Moss-Pit Skeleton", ""), ("Shock", power)] {
        let mut t = TestGame::new(2);
        observer(&mut t, P0, "Enchantment", text);
        t.library_top(P0, "Shock");
        let first = t.library_top(P0, first);
        t.lands(P0, "Forest", 3);
        let card = t.hand(P0, "Jadelight Spelunker");
        let spell = t.cast(P0, card).x(2).go();
        t.resolve();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(t.pt(t.g.current(spell)), (3, 3));
        assert_eq!(t.zone(first), Zone::Graveyard(P0));
        assert_eq!((t.graveyard_size(P0), t.stack_len()), (2, 1), "{text}");
    }
}

#[test]
fn a_card_is_manifested_before_the_other_goes_to_the_graveyard() {
    cr!("603.4", "608.2c", "701.62a");
    ruling!(
        "Moss-Pit Skeleton",
        "Moss-Pit Skeleton's last ability triggers only if it's already in your graveyard as +1/+1 counters are put onto a creature you control."
    );
    // "Each other creature you control enters with an additional +1/+1 counter on it."
    supported("Renata, Called to the Hunt");
    supported("Unsettling Twins");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Renata, Called to the Hunt");
    let skeleton = t.library_top(P0, "Moss-Pit Skeleton");
    let bears = t.library_top(P0, "Grizzly Bears");
    t.enter(P0, "Unsettling Twins");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.resolve();
    let bears = t.g.current(bears);
    assert!(t.on_battlefield(bears));
    assert_eq!(t.counters(bears, "+1/+1"), 1);
    assert_eq!(t.zone(t.g.current(skeleton)), Zone::Graveyard(P0));
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn an_assimilated_creature_gets_its_counter_before_it_becomes_a_borg() {
    cr!("603.4", "608.2c", "701.72a");
    supported("Captain Marvel, Apex Avenger");
    supported("The Best of Both Worlds");
    // "Whenever you put one or more counters on another creature, if it's not a Kree, you may
    // put the same number and kind of counters on Captain Marvel."
    for (name, kree) in [("Kree Commandos", true), ("Grizzly Bears", false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Captain Marvel, Apex Avenger");
        let c = t.battlefield(P1, name);
        // "I — Assimilate target nonartifact creature an opponent controls."
        t.enter(P0, "The Best of Both Worlds");
        t.answer_targets(P0, &[Entity::Object(c)]);
        t.resolve();
        assert!(t.obj_now(c).chars.has_subtype("Borg"));
        assert!(!t.obj_now(c).chars.has_subtype("Kree"));
        assert_eq!((t.obj_now(c).controller, t.counters(c, "+1/+1")), (P0, 1));
        assert_eq!(t.stack_len(), !kree as usize, "{name}");
    }
}

#[test]
fn players_whose_coins_come_up_tails_sacrifice_at_the_same_time() {
    cr!("603.10a", "608.2e", "705.2");
    supported("Goblin Assassin");
    supported("Blood Artist");
    // "Each player flips a coin. Each player whose coin comes up tails sacrifices a creature of
    // their choice.": "Whenever this creature or another creature dies, target player loses 1
    // life and you gain 1 life." sees both die.
    let mut t = TestGame::new(2);
    let artist = t.battlefield(P0, "Blood Artist");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.dice.loaded_coins.extend([false, false]);
    t.enter(P0, "Goblin Assassin");
    t.answer_choose(P0, &[Entity::Object(artist)]);
    for _ in 0..2 {
        t.answer_targets(P0, &[Entity::Player(P1)]);
    }
    t.resolve_all();
    assert_eq!([artist, bears].map(|c| t.on_battlefield(c)), [false; 2]);
    assert_eq!([P0, P1].map(|p| t.life(p)), [22, 18]);
}

/// `p` controls a permanent with this text, which sees each of the steps.
fn observer(t: &mut TestGame, p: PlayerId, type_line: &str, text: &str) -> ObjectId {
    let pt = type_line.contains("Creature").then_some((1, 1));
    let def = card_from_text("Observer", "", type_line, pt, text);
    t.custom(p, def, Zone::Battlefield)
}

fn face_down(t: &TestGame) -> usize {
    t.g.permanents().filter(|o| o.face_down).count()
}

/// P0 casts a sorcery with this text, which resolves.
fn sorcery(t: &mut TestGame, text: &str) {
    let def = card_from_text("Sorcery", "{0}", "Sorcery", None, text);
    let card = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, card).go();
    t.resolve();
}

#[test]
fn creatures_connive_one_after_another() {
    cr!("603.4", "608.2c", "701.50a", "701.50c");
    supported("Change of Plans");
    // "Each of X target creatures you control connive.": P0 discards the card drawn, so the
    // hand is empty as each counter is put, and only the first creature has power 4 as the card
    // is discarded for the second.
    let counters = "Whenever one or more +1/+1 counters are put on a creature you control, if you have no cards in hand, you gain 1 life.";
    let discards = "Whenever you discard a card, if you control a creature with power 4 or greater, you gain 1 life.";
    for (text, triggers) in [(counters, 2), (discards, 1)] {
        let mut t = TestGame::new(2);
        observer(&mut t, P0, "Enchantment", text);
        let giants = [(); 2].map(|_| t.battlefield(P0, "Hill Giant"));
        for _ in 0..2 {
            t.library_top(P0, "Shock");
        }
        t.lands(P0, "Island", 4);
        let spell = t.hand(P0, "Change of Plans");
        let targets = giants.map(Entity::from);
        t.cast(P0, spell).x(2).targets(&targets).go();
        t.resolve();
        assert_eq!(giants.map(|c| t.pt(c)), [(4, 4); 2]);
        assert_eq!((t.hand_size(P0), t.stack_len()), (0, triggers), "{text}");
    }
}

#[test]
fn several_cards_are_manifested_or_cloaked_one_at_a_time() {
    cr!("603.4", "701.40e", "701.58e");
    supported("Hide in Plain Sight");
    // Two creatures, then three.
    let text = "Whenever another creature you control enters, if you control three or more creatures, you gain 1 life.";
    let mut t = TestGame::new(2);
    observer(&mut t, P0, "Creature — Human", text);
    sorcery(&mut t, "Manifest the top two cards of your library.");
    assert_eq!(face_down(&t), 2);
    assert_eq!(t.stack_len(), 1);
    // "Look at the top five cards of your library, cloak two of them, ..."
    let mut t = TestGame::new(2);
    observer(&mut t, P0, "Creature — Human", text);
    let two = [(); 2].map(|_| t.library_top(P0, "Shock"));
    t.lands(P0, "Forest", 4);
    let spell = t.hand(P0, "Hide in Plain Sight");
    t.answer_choose(P0, &two.map(Entity::from));
    t.cast(P0, spell).go();
    t.resolve();
    assert_eq!(face_down(&t), 2);
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn dread_is_manifested_one_time_after_another() {
    cr!("603.4", "701.40e", "701.62a");
    supported("Valgavoth's Onslaught");
    // "Manifest dread X times, ...": one creature as the first card goes to the graveyard, two
    // as the second one and the spell do.
    let mut t = TestGame::new(2);
    let text = "Whenever a card is put into your graveyard from anywhere, if you control one or fewer creatures, you gain 1 life.";
    observer(&mut t, P0, "Enchantment", text);
    t.lands(P0, "Forest", 5);
    let spell = t.hand(P0, "Valgavoth's Onslaught");
    t.cast(P0, spell).x(2).go();
    t.resolve();
    assert_eq!((face_down(&t), t.graveyard_size(P0)), (2, 3));
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn a_card_is_discarded_before_one_is_drawn_to_learn() {
    cr!("603.4", "608.2c", "701.48a");
    // The only card in hand is discarded, then one is drawn.
    let mut t = TestGame::new(2);
    let text = "Whenever you discard a card, if you have no cards in hand, you gain 1 life.";
    observer(&mut t, P0, "Enchantment", text);
    t.hand(P0, "Grizzly Bears");
    option(&mut t, P0, 1);
    sorcery(&mut t, "Learn.");
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!((t.hand_size(P0), t.stack_len()), (1, 1));
}

#[test]
fn a_card_is_discarded_before_a_soldier_is_recruited() {
    cr!("603.4", "608.2c", "701.70a");
    supported("The Mountain-king's Return");
    let mut t = TestGame::new(2);
    let text = "Whenever you discard a card, if you control no creatures, you gain 1 life.";
    observer(&mut t, P0, "Enchantment", text);
    // "I — Recruit."
    t.enter(P0, "The Mountain-king's Return");
    let bears = t.hand(P0, "Grizzly Bears");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.resolve();
    assert_eq!(t.named_on_battlefield("Human Soldier Token").len(), 1);
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn a_jace_token_enters_before_it_gets_its_loyalty() {
    cr!("603.4", "608.2c", "701.71a");
    supported("Protege's Awakening");
    let mut t = TestGame::new(2);
    let text =
        "Whenever a planeswalker you control enters, if it has no counters on it, you gain 1 life.";
    observer(&mut t, P0, "Enchantment", text);
    t.lands(P0, "Island", 4);
    let spell = t.hand(P0, "Protege's Awakening");
    t.cast(P0, spell).go();
    t.resolve();
    let jace = t.named_on_battlefield("Jace Token")[0];
    assert_eq!(t.counters(jace, "loyalty"), 6);
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn a_cost_of_a_spell_cast_for_one_player_is_paid_one_instruction_after_another() {
    cr!("601.2h", "603.2", "608.2g");
    interp!("a-costs-instructions-are-separate-events");
    supported("The Ur-Sphinx");
    supported("Ruthless Disposal");
    // "For each player, you may cast a card that player milled this way without paying its mana
    // cost.": "As an additional cost to cast this spell, discard a card and sacrifice a
    // creature.": Archfiend of Ifnir ("Whenever you cycle or discard another card, ...") is
    // there as the card is discarded, though it's the creature sacrificed next.
    let mut t = TestGame::new(2);
    let sphinx = t.battlefield(P0, "The Ur-Sphinx");
    let archfiend = t.battlefield(P0, "Archfiend of Ifnir");
    let theirs = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P1, c));
    let disposal = t.library_top(P0, "Ruthless Disposal");
    t.library_top(P1, "Forest");
    let attack = Answer::Attackers(vec![(sphinx, P1.into())]);
    t.answer(P0, DecisionKind::Attackers, attack);
    t.advance_to(P0, Step::DeclareAttackers);
    let plains = t.hand(P0, "Plains");
    t.answer_choose_moved(P0, &[disposal.into()]);
    t.answer_targets(P0, &theirs.map(Entity::from));
    t.answer_choose(P0, &[plains.into()]);
    t.answer_choose(P0, &[archfiend.into()]);
    t.resolve();
    assert_eq!(t.zone(disposal), Zone::Stack);
    assert_eq!(
        [plains, archfiend].map(|c| t.zone(c)),
        [Zone::Graveyard(P0); 2]
    );
    assert_eq!(t.stack_len(), 2);
}

#[test]
fn a_player_does_what_they_were_chosen_for_before_the_next_is_chosen() {
    cr!("603.4", "608.2c");
    supported("Gluntch, the Bestower");
    // "Choose a second player to draw a card. Then choose a third player to create two Treasure
    // tokens."
    let mut t = TestGame::new(3);
    let text = "Whenever an opponent draws a card, if you control no artifacts, you gain 1 life.";
    observer(&mut t, P0, "Enchantment", text);
    t.battlefield(P0, "Gluntch, the Bestower");
    for p in [P1, P2, P0] {
        t.answer_choose(P0, &[Entity::Player(p)]);
    }
    t.advance_to(P0, Step::End);
    t.resolve();
    assert_eq!(t.hand_size(P2), 1);
    assert_eq!(t.named_on_battlefield("Treasure Token").len(), 2);
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn each_flip_of_a_repeated_flip_is_won_before_life_is_gained_for_it() {
    cr!("603.4", "608.2c", "705.2");
    supported("Game of Chaos");
    // P0 wins with 20 life, then with 21.
    let mut t = TestGame::new(2);
    let text = "Whenever you win a coin flip, if you have 20 or less life, draw a card.";
    observer(&mut t, P0, "Enchantment", text);
    t.g.dice.loaded_coins.extend([true, true]);
    t.lands(P0, "Mountain", 3);
    let spell = t.hand(P0, "Game of Chaos");
    t.answer_yes(P0, true);
    t.answer_yes(P0, false);
    t.cast(P0, spell).target(P1).go();
    t.resolve();
    assert_eq!([P0, P1].map(|p| t.life(p)), [23, 17]);
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn tokens_are_created_before_they_fight() {
    cr!("603.4", "608.2c", "701.14a");
    supported("Ezuri's Predation");
    // The 4/4 Beast enters as P1 has 20 life; then the 2/1 with lifelink fights it.
    let mut t = TestGame::new(2);
    let text = "Whenever a creature enters, if you have 20 or less life, draw a card.";
    observer(&mut t, P1, "Enchantment", text);
    let child = t.battlefield(P1, "Child of Night");
    t.lands(P0, "Forest", 8);
    let spell = t.hand(P0, "Ezuri's Predation");
    t.cast(P0, spell).go();
    t.resolve();
    assert!(!t.on_battlefield(child));
    assert_eq!((t.life(P1), t.stack_len()), (22, 1));
}

#[test]
fn creatures_are_tapped_before_the_plains_are_destroyed() {
    cr!("603.2", "608.2c", "608.2e");
    supported("Raiding Party");
    // City of Brass ("Whenever this land becomes tapped, it deals 1 damage to you.") is a white
    // creature and a Plains: P1 taps it to save Plains, but chooses none, so it's destroyed.
    let mut t = TestGame::new(2);
    let city = t.battlefield(P1, "City of Brass");
    t.battlefield(P1, "Prismatic Omen");
    t.battlefield(P1, "Living Plane");
    let white = Color::ALL.iter().position(|c| *c == Color::White).unwrap();
    option(&mut t, P1, white);
    t.enter(P1, "Painter's Servant");
    let party = t.battlefield(P0, "Raiding Party");
    let orc = t.battlefield(P0, "Orcish Artillery");
    t.answer_choose(P0, &[orc.into()]);
    t.activate(P0, party, 0, &[]).unwrap();
    t.answer_choose(P0, &[]);
    t.answer_choose(P1, &[city.into()]);
    t.answer_choose(P1, &[]);
    t.resolve();
    assert_eq!(t.zone(city), Zone::Graveyard(P1));
    t.resolve_all();
    assert_eq!(t.life(P1), 19);
}

#[test]
fn a_card_is_exiled_then_damage_dealt_for_one_target_before_the_next() {
    cr!("603.4", "608.2c", "608.2f");
    supported("Soulfire Eruption");
    // "For each of them, exile the top card of your library, then Soulfire Eruption deals damage
    // equal to that card's mana value to that permanent or player.": 2 to P0, then 4 to P1.
    let exiled = "Whenever one or more cards are put into exile from your library, if you have 20 or more life, draw a card.";
    let library = TestGame::new(2).library_size(P0) + 1;
    let damaged =
        |condition: &str| format!("Whenever you're dealt damage, if {condition}, draw a card.");
    let texts = [
        exiled.to_string(),
        damaged(&format!("you have {library} or more cards in your library")),
        damaged("an opponent has more life than you"),
    ];
    for text in &texts {
        let mut t = TestGame::new(2);
        observer(&mut t, P0, "Enchantment", text);
        t.library_top(P0, "Hill Giant");
        t.library_top(P0, "Grizzly Bears");
        t.lands(P0, "Mountain", 9);
        let spell = t.hand(P0, "Soulfire Eruption");
        t.cast(P0, spell).targets(&[P0.into(), P1.into()]).go();
        t.resolve();
        assert_eq!([P0, P1].map(|p| t.life(p)), [18, 16]);
        assert_eq!(t.stack_len(), 1, "{text}");
    }
}

#[test]
fn counters_are_put_on_what_players_keep_before_they_sacrifice_the_rest() {
    cr!("603.2", "608.2c", "608.2e");
    supported("Promise of Loyalty");
    supported("Stalwart Successor");
    // "Each player puts a vow counter on a creature they control and sacrifices the rest.":
    // Stalwart Successor ("Whenever one or more counters are put on a creature you control, if
    // it's the first time counters have been put on that creature this turn, put a +1/+1
    // counter on that creature.") is one of the rest.
    let mut t = TestGame::new(2);
    let successor = t.battlefield(P0, "Stalwart Successor");
    let kept = [P0, P1].map(|p| t.battlefield(p, "Grizzly Bears"));
    t.lands(P0, "Plains", 5);
    let spell = t.hand(P0, "Promise of Loyalty");
    t.answer_choose(P0, &[kept[0].into()]);
    t.cast(P0, spell).go();
    t.resolve_all();
    assert!(!t.on_battlefield(successor));
    assert_eq!(kept.map(|c| t.counters(c, "vow")), [1, 1]);
    assert_eq!(kept.map(|c| t.counters(c, "+1/+1")), [1, 0]);
}
