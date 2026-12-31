//! CR 603.8 with 610.3 and 610.4: what's exiled (or phased out) "until" a permanent leaves
//! the battlefield comes back "immediately after" it left, as a second event. The game state
//! after the first event is a game state, and a state trigger whose condition holds only
//! there triggers; what comes back doesn't undo that. ("Nothing happens between the two
//! events, including state-based actions", say the rulings of Hostage Taker and others: a state
//! trigger needs a state, not something that happens.) The state right after the return is one
//! too, whatever happens next to what came back.
//!
//! Daniel Kitachewsky, Rules NetRep, Mar 26, 2014,
//! <https://apps.magicjudges.org/forum/topic/9153/>, asked whether there is such a moment:
//! "Yes, there is such a moment. ... destroying Banisher Priest will trigger Porphyry Nodes."
//! 603.8 and 610.3 read today as they did then.
//!
//! The same for a spell's last instruction: the state it makes is one before the spell is put
//! into its owner's graveyard (608.2n).

use crate::r603_audit_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0's Porphyry Nodes ("When there are no creatures on the battlefield, sacrifice this
/// enchantment."), and `priests` Banisher Priests of P0's, the only creatures on the
/// battlefield, each holding a Grizzly Bears of P1's.
fn priests_and_nodes(priests: usize) -> (TestGame, ObjectId) {
    for name in ["Porphyry Nodes", "Banisher Priest", "Grizzly Bears"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let bears: Vec<ObjectId> = (0..priests)
        .map(|_| t.battlefield(P1, "Grizzly Bears"))
        .collect();
    let nodes = t.battlefield(P0, "Porphyry Nodes");
    for b in bears {
        t.lands(P0, "Plains", 3);
        let priest = t.hand(P0, "Banisher Priest");
        t.cast(P0, priest).go();
        t.resolve();
        t.answer_targets(P0, &[Entity::Object(b)]);
        t.resolve_all();
        assert_eq!(t.zone(b), Zone::Exile);
    }
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
    assert_eq!(triggers_of(&t, "Porphyry Nodes"), 0);
    (t, nodes)
}

/// Once the Priests are gone: the Bears are back, and Porphyry Nodes has triggered once and
/// is sacrificed, though there are creatures as its ability resolves.
fn nodes_triggered(mut t: TestGame, nodes: ObjectId, bears: usize) {
    assert!(t.named_on_battlefield("Banisher Priest").is_empty());
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), bears);
    assert_eq!(triggers_of(&t, "Porphyry Nodes"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(nodes), Zone::Graveyard(P0));
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn porphyry_nodes_triggers_as_murder_destroys_the_last_creature_which_held_another() {
    cr!("603.8", "610.3");
    ruling!(
        "Porphyry Nodes",
        "If all creatures on the battlefield leave and immediately return"
    );
    supported("Murder");
    let (mut t, nodes) = priests_and_nodes(1);
    let priest = t.named_on_battlefield("Banisher Priest")[0];
    t.lands(P1, "Swamp", 3);
    let murder = t.hand(P1, "Murder");
    t.cast(P1, murder).target(priest).go();
    t.resolve();
    nodes_triggered(t, nodes, 1);
}

#[test]
fn porphyry_nodes_triggers_as_lethal_damage_destroys_the_last_creature_which_held_another() {
    cr!("603.8", "610.3", "704.5g");
    supported("Lightning Bolt");
    let (mut t, nodes) = priests_and_nodes(1);
    let priest = t.named_on_battlefield("Banisher Priest")[0];
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    t.cast(P1, bolt).target(priest).go();
    t.resolve();
    nodes_triggered(t, nodes, 1);
}

#[test]
fn porphyry_nodes_triggers_once_as_day_of_judgment_destroys_two_banisher_priests() {
    cr!("603.8", "610.3", "610.3d");
    supported("Day of Judgment");
    let (mut t, nodes) = priests_and_nodes(2);
    t.lands(P0, "Plains", 4);
    let judgment = t.hand(P0, "Day of Judgment");
    t.cast(P0, judgment).go();
    t.resolve();
    nodes_triggered(t, nodes, 2);
}

#[test]
fn porphyry_nodes_triggers_as_the_last_creature_which_held_another_is_sacrificed_for_mana() {
    cr!("603.8", "610.3");
    supported("Ashnod's Altar");
    let (mut t, nodes) = priests_and_nodes(1);
    // "Sacrifice a creature: Add {C}{C}."
    let altar = t.battlefield(P0, "Ashnod's Altar");
    t.activate(P0, altar, 0, &[]).expect("a mana ability");
    t.g.settle();
    nodes_triggered(t, nodes, 1);
}

/// The same for a spell's additional cost, the last thing done as it's cast: Village Rites, "As
/// an additional cost to cast this spell, sacrifice a creature."
#[test]
fn porphyry_nodes_triggers_as_the_last_creature_which_held_another_is_sacrificed_for_a_spell() {
    cr!("603.8", "610.3", "601.2h");
    supported("Village Rites");
    let (mut t, nodes) = priests_and_nodes(1);
    let priest = t.named_on_battlefield("Banisher Priest")[0];
    t.lands(P0, "Swamp", 1);
    let rites = t.hand(P0, "Village Rites");
    t.cast(P0, rites).go();
    assert_eq!(t.zone(priest), Zone::Graveyard(P0));
    t.settle();
    nodes_triggered(t, nodes, 1);
}

/// The held card doesn't come back (it's gone from exile): the state goes on, and the ability
/// still triggers only once (603.8: "doesn't trigger again until the ability has resolved").
#[test]
fn porphyry_nodes_triggers_once_when_nothing_comes_back() {
    cr!("603.8", "610.3");
    supported("Murder");
    let (mut t, nodes) = priests_and_nodes(1);
    let priest = t.named_on_battlefield("Banisher Priest")[0];
    // Pull from Eternity: "Put target face-up exiled card into its owner's graveyard."
    supported("Pull from Eternity");
    let held = t.g.exile[0];
    t.lands(P1, "Plains", 1);
    let pull = t.hand(P1, "Pull from Eternity");
    t.cast(P1, pull).target(held).go();
    t.resolve_all();
    t.lands(P1, "Swamp", 3);
    let murder = t.hand(P1, "Murder");
    t.cast(P1, murder).target(priest).go();
    t.resolve();
    nodes_triggered(t, nodes, 0);
}

/// No state-based action is performed between the two events, but a state trigger triggers. P0's
/// Hostage Taker holds P0's Hill Giant. Scion of the Wild ("power and toughness are each equal
/// to the number of creatures you control"), 3/3 with 2 damage marked on it, is 2/2 until the
/// Giant is back. Endangered Armodon: "When you control a creature with toughness 2 or less,
/// sacrifice this creature."
#[test]
fn endangered_armodon_triggers_in_the_state_that_state_based_actions_dont_see() {
    cr!("603.8", "610.3", "704.3");
    ruling!(
        "Hostage Taker",
        "Nothing happens between the two events, including state-based actions."
    );
    for name in ["Hostage Taker", "Scion of the Wild", "Endangered Armodon"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let scion = t.battlefield(P0, "Scion of the Wild");
    let armodon = t.battlefield(P0, "Endangered Armodon");
    t.answer_targets(P0, &[Entity::Object(giant)]);
    let taker = t.enter(P0, "Hostage Taker");
    t.resolve_all();
    assert_eq!(t.zone(giant), Zone::Exile);
    t.lands(P1, "Mountain", 1);
    let shock = t.hand(P1, "Shock");
    t.cast(P1, shock).target(scion).go();
    t.resolve_all();
    assert_eq!((t.pt(scion), t.obj_now(scion).damage), ((3, 3), 2));
    assert!(t.on_battlefield(armodon));
    t.lands(P1, "Swamp", 3);
    let murder = t.hand(P1, "Murder");
    t.cast(P1, murder).target(taker).go();
    t.resolve();
    assert_eq!(t.zone(taker), Zone::Graveyard(P0));
    assert!(t.on_battlefield(giant));
    assert!(t.on_battlefield(scion), "{}", t.dump_log());
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(armodon), Zone::Graveyard(P0));
}

/// The state after the return, before the spell's next mode: Austere Command destroys Banishing
/// Light ("Destroy all enchantments.") and then the Llanowar Elves it held ("Destroy all
/// creatures with mana value 3 or less.").
#[test]
fn endangered_armodon_triggers_on_the_returned_creature_that_the_next_mode_destroys() {
    cr!("603.8", "608.2c", "610.3");
    ruling!(
        "Austere Command",
        "the exiled card returns to the battlefield immediately after that permanent leaves the battlefield during Austere Command's resolution, and it may be destroyed by a later mode."
    );
    for name in ["Austere Command", "Banishing Light", "Endangered Armodon"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.answer_targets(P1, &[Entity::Object(elves)]);
    let light = t.enter(P1, "Banishing Light");
    t.resolve_all();
    assert_eq!(t.zone(elves), Zone::Exile);
    let armodon = t.battlefield(P0, "Endangered Armodon");
    t.settle();
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 0);
    t.lands(P0, "Plains", 6);
    let command = t.hand(P0, "Austere Command");
    t.cast(P0, command).modes(&[1, 2]).go();
    t.resolve();
    assert_eq!(t.zone(light), Zone::Graveyard(P1));
    assert!(t.in_graveyard(P0, "Llanowar Elves"));
    assert!(t.on_battlefield(armodon));
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 1, "{}", t.dump_log());
}

/// The state after the return, before the next check of state-based actions: Llanowar Elves come
/// back as Lightning Bolt has killed Banisher Priest, and die in the next check because of Night
/// of Souls' Betrayal ("All creatures get -1/-1.").
#[test]
fn endangered_armodon_triggers_on_the_returned_creature_that_the_next_check_buries() {
    cr!("603.8", "610.3", "704.3", "704.5f");
    for name in ["Banisher Priest", "Night of Souls' Betrayal"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.answer_targets(P1, &[Entity::Object(elves)]);
    let priest = t.enter(P1, "Banisher Priest");
    t.resolve_all();
    assert_eq!(t.zone(elves), Zone::Exile);
    t.battlefield(P1, "Night of Souls' Betrayal");
    let armodon = t.battlefield(P0, "Endangered Armodon");
    t.settle();
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 0);
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(priest).go();
    t.resolve();
    assert_eq!(t.zone(priest), Zone::Graveyard(P1));
    assert!(t.in_graveyard(P0, "Llanowar Elves"));
    assert!(t.on_battlefield(armodon));
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 1, "{}", t.dump_log());
}

/// CR 610.4: what a permanent phased out until it leaves phases in immediately after. P0's
/// Oubliette, a creature by Opalescence, is the only other creature P0 controls besides
/// Emperor Crocodile, and holds P0's Grizzly Bears.
#[test]
fn emperor_crocodile_triggers_before_the_creature_oubliette_held_phases_in() {
    cr!("603.8", "610.4");
    ruling!(
        "Emperor Crocodile",
        "even if it’s only for a brief moment during the resolution of another spell or ability"
    );
    ruling!(
        "Oubliette",
        "it phases in immediately after Oubliette leaves the battlefield"
    );
    for name in ["Emperor Crocodile", "Oubliette", "Opalescence", "Murder"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let crocodile = t.battlefield(P0, "Emperor Crocodile");
    // "Each other non-Aura enchantment is a creature in addition to its other types ..."
    t.battlefield(P1, "Opalescence");
    t.lands(P0, "Swamp", 3);
    let card = t.hand(P0, "Oubliette");
    t.cast(P0, card).go();
    t.resolve();
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.resolve_all();
    let oubliette = t.g.current(card);
    assert!(t.obj_now(oubliette).is(CardType::Creature));
    assert!(t.obj_now(bears).phased_out);
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 0);
    t.lands(P1, "Swamp", 3);
    let murder = t.hand(P1, "Murder");
    t.cast(P1, murder).target(oubliette).go();
    t.resolve();
    assert_eq!(t.zone(oubliette), Zone::Graveyard(P0));
    assert!(!t.obj_now(bears).phased_out);
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(crocodile), Zone::Graveyard(P0));
    assert!(t.on_battlefield(bears));
}

/// An Aura with bestow on the Priest is a creature as soon as the Priest has left (702.103f),
/// so there's no moment without a creature.
#[test]
fn porphyry_nodes_doesnt_trigger_when_a_bestowed_aura_was_on_the_priest() {
    cr!("603.8", "610.3", "701.3d", "702.103f");
    supported("Nyxborn Rollicker");
    supported("Murder");
    let (mut t, nodes) = priests_and_nodes(1);
    let priest = t.named_on_battlefield("Banisher Priest")[0];
    t.lands(P0, "Mountain", 2);
    let card = t.hand(P0, "Nyxborn Rollicker");
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Bestow))
        .target(priest)
        .go();
    t.resolve_all();
    t.lands(P1, "Swamp", 3);
    let murder = t.hand(P1, "Murder");
    t.cast(P1, murder).target(priest).go();
    t.resolve();
    assert_eq!(t.zone(priest), Zone::Graveyard(P0));
    assert!(t.obj_now(card).is(CardType::Creature));
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(triggers_of(&t, "Porphyry Nodes"), 0, "{}", t.dump_log());
    assert!(t.on_battlefield(nodes));
}

/// CR 608.2n: Purify the Grave ("Exile target card from a graveyard.") exiles the only card in
/// its controller's graveyard, and only then, "as the final part" of its resolution, is put
/// there itself. Immortal Coil: "When there are no cards in your graveyard, you lose the
/// game."
#[test]
fn immortal_coil_triggers_before_the_spell_that_emptied_the_graveyard_is_put_there() {
    cr!("603.8", "608.2n");
    for name in ["Immortal Coil", "Purify the Grave", "Grizzly Bears"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.battlefield(P0, "Immortal Coil");
    t.lands(P0, "Plains", 1);
    let purify = t.hand(P0, "Purify the Grave");
    t.cast(P0, purify).target(bears).go();
    t.resolve();
    assert_eq!(t.zone(purify), Zone::Graveyard(P0));
    assert_eq!(triggers_of(&t, "Immortal Coil"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert!(t.has_lost(P0));
}
