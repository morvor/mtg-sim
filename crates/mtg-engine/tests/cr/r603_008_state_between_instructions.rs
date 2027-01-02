//! CR 603.8: "These abilities trigger as soon as the game state matches the condition." The
//! game state between two instructions of a spell or ability, followed "in the order written"
//! (608.2c), is a game state too; so are those between two modes, between a payment and "If
//! you do", between the steps of a keyword action ("exile them, then meld them") and between
//! the steps of casting a spell. A state trigger whose condition holds only there triggers all
//! the same, and goes on the stack the next time a player would receive priority.
//!
//! Found by wizards-answers-1's review: the engine looked at the state between the sentences
//! of one effect, but in none of the other places. (The states before and after the return of
//! what was exiled "until" something leaves: `r610_003_state_before_the_return.rs`. Between two
//! checks of state-based actions: `r603_008_state_triggers_between_checks.rs`.)

use crate::r601_audit_common::choose_option;
use crate::r603_audit_common::*;
use mtg_engine::decision::Action;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

/// Sublime Epiphany: "Return target nonland permanent to its owner's hand." and "Create a token
/// that's a copy of target creature you control." Emperor Crocodile ("When you control no other
/// creatures, sacrifice this creature.") is alone after the first and not after the second.
#[test]
fn emperor_crocodile_triggers_between_two_modes() {
    cr!("603.8", "608.2c");
    ruling!(
        "Emperor Crocodile",
        "even if it’s only for a brief moment during the resolution of another spell or ability"
    );
    ruling!(
        "Sublime Epiphany",
        "If you choose more than one mode, you perform the modes in the order specified."
    );
    for name in ["Emperor Crocodile", "Sublime Epiphany", "Grizzly Bears"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let crocodile = t.battlefield(P0, "Emperor Crocodile");
    t.settle();
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 0);
    t.lands(P0, "Island", 6);
    let card = t.hand(P0, "Sublime Epiphany");
    t.cast(P0, card)
        .modes(&[2, 3])
        .targets(&[obj(bears)])
        .targets(&[obj(crocodile)])
        .go();
    t.resolve();
    assert_eq!(t.zone(bears), Zone::Hand(P0));
    assert_eq!(t.named_on_battlefield("Emperor Crocodile").len(), 2);
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(crocodile), Zone::Graveyard(P0));
}

/// Drake Haven: "Whenever you cycle or discard a card, you may pay {1}. If you do, create a 2/2
/// blue Drake creature token with flying." The mana comes from Ashnod's Altar ("Sacrifice a
/// creature: Add {C}{C}."), which takes the last creature.
#[test]
fn porphyry_nodes_triggers_between_a_payment_and_what_is_done_if_it_was_paid() {
    cr!("603.8", "118.12", "608.2g");
    for name in ["Porphyry Nodes", "Drake Haven", "Ashnod's Altar"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let nodes = t.battlefield(P0, "Porphyry Nodes");
    t.battlefield(P0, "Drake Haven");
    t.battlefield(P0, "Ashnod's Altar");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let card = t.hand(P0, "Forest");
    t.g.discard(P0, card, None);
    t.settle();
    assert_eq!(triggers_of(&t, "Drake Haven"), 1);
    assert_eq!(triggers_of(&t, "Porphyry Nodes"), 0);
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    assert_eq!(t.named_on_battlefield("Drake Token").len(), 1);
    assert_eq!(triggers_of(&t, "Porphyry Nodes"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(nodes), Zone::Graveyard(P0));
}

/// Gisela, the Broken Blade: "... exile them, then meld them into Brisela, Voice of Nightmares."
/// She and Bruna are P0's only creatures besides Emperor Crocodile.
#[test]
fn emperor_crocodile_triggers_between_the_exile_and_the_melding() {
    cr!("603.8", "608.2c", "701.42a");
    supported("Gisela, the Broken Blade");
    supported("Emperor Crocodile");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bruna, the Fading Light");
    t.battlefield(P0, "Gisela, the Broken Blade");
    let crocodile = t.battlefield(P0, "Emperor Crocodile");
    t.settle();
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 0);
    t.advance_to(P0, Step::End);
    t.resolve();
    let brisela = t.named_on_battlefield("Brisela, Voice of Nightmares");
    assert_eq!(brisela.len(), 1, "{}", t.dump_log());
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(crocodile), Zone::Graveyard(P0));
}

/// The same for the pair that melds as it attacks.
#[test]
fn emperor_crocodile_triggers_between_the_exile_and_the_melding_of_attackers() {
    cr!("603.8", "608.2c", "701.42a");
    ruling!(
        "Mishra, Claimed by Gix",
        "When two cards are exiled and melded, they each leave the battlefield, then return together as one new object"
    );
    supported("Mishra, Claimed by Gix");
    supported("Emperor Crocodile");
    let mut t = TestGame::new(2);
    let mishra = t.battlefield(P0, "Mishra, Claimed by Gix");
    let engine = t.battlefield(P0, "Phyrexian Dragon Engine");
    let crocodile = t.battlefield(P0, "Emperor Crocodile");
    t.settle();
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 0);
    t.answer(
        P0,
        DecisionKind::Attackers,
        mtg_engine::decision::Answer::Attackers(vec![
            (mishra, Entity::Player(P1)),
            (engine, Entity::Player(P1)),
        ]),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    t.settle();
    assert_eq!(triggers_of(&t, "Mishra, Claimed by Gix"), 1);
    t.resolve();
    let melded = t.named_on_battlefield("Mishra, Lost to Phyrexia");
    assert_eq!(melded.len(), 1, "{}", t.dump_log());
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(crocodile), Zone::Graveyard(P0));
}

/// Relentless Advance ("Amass Zombies 3.") without an Army: a 0/0 token, then three counters on
/// it. Endangered Armodon: "When you control a creature with toughness 2 or less, sacrifice
/// this creature."
#[test]
fn endangered_armodon_triggers_on_the_army_before_it_gets_its_counters() {
    cr!("603.8", "701.47a");
    ruling!(
        "Relentless Advance",
        "the Zombie Army token you create enters the battlefield as a 0/0 creature before receiving counters"
    );
    supported("Endangered Armodon");
    supported("Relentless Advance");
    let mut t = TestGame::new(2);
    let armodon = t.battlefield(P0, "Endangered Armodon");
    t.lands(P0, "Island", 4);
    let card = t.hand(P0, "Relentless Advance");
    t.settle();
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 0);
    t.cast(P0, card).go();
    t.resolve();
    let army = t.named_on_battlefield("Zombie Army Token");
    assert_eq!(army.len(), 1, "{}", t.dump_log());
    assert_eq!(t.pt(army[0]), (3, 3));
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(armodon), Zone::Graveyard(P0));
}

/// With an Army already there, amassing puts the counters on it and nothing else.
#[test]
fn endangered_armodon_doesnt_trigger_when_an_army_large_enough_gets_the_counters() {
    cr!("603.8", "701.47a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 8);
    for _ in 0..2 {
        let card = t.hand(P0, "Relentless Advance");
        if !t.named_on_battlefield("Zombie Army Token").is_empty() {
            t.battlefield(P0, "Endangered Armodon");
        }
        t.settle();
        t.cast(P0, card).go();
        t.resolve();
    }
    let army = t.named_on_battlefield("Zombie Army Token");
    assert_eq!(t.pt(army[0]), (6, 6));
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 0, "{}", t.dump_log());
}

/// Earthbending Lesson ("Earthbend 4."): the land becomes a 0/0 creature, then it gets four
/// counters.
#[test]
fn endangered_armodon_triggers_on_the_earthbent_land_before_it_gets_its_counters() {
    cr!("603.8", "701.66a");
    supported("Endangered Armodon");
    supported("Earthbending Lesson");
    let mut t = TestGame::new(2);
    let armodon = t.battlefield(P0, "Endangered Armodon");
    t.lands(P0, "Forest", 4);
    let land = t.battlefield(P0, "Mountain");
    let card = t.hand(P0, "Earthbending Lesson");
    t.settle();
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 0);
    t.cast(P0, card).target(land).go();
    t.resolve();
    assert_eq!(t.pt(land), (4, 4));
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(armodon), Zone::Graveyard(P0));
    assert!(t.on_battlefield(land));
}

/// Learn: "You may discard a card. If you do, draw a card." The card discarded is the only one
/// in the hand. Veiled Crocodile: "When a player has no cards in hand, if this permanent is an
/// enchantment, it becomes a 4/4 Crocodile creature."
#[test]
fn veiled_crocodile_triggers_between_the_discard_and_the_draw_of_learning() {
    cr!("603.8", "701.48a");
    ruling!(
        "Veiled Crocodile",
        "It can trigger even if a player's hand is empty momentarily during the middle of the resolution of a spell or ability."
    );
    supported("Veiled Crocodile");
    supported("Cram Session");
    let mut t = TestGame::new(2);
    let crocodile = t.battlefield(P0, "Veiled Crocodile");
    t.hand(P1, "Grizzly Bears");
    let last = t.hand(P0, "Grizzly Bears");
    t.lands(P0, "Swamp", 2);
    let card = t.hand(P0, "Cram Session");
    t.settle();
    t.cast(P0, card).go();
    assert_eq!(triggers_of(&t, "Veiled Crocodile"), 0);
    choose_option(&mut t, P0, 1);
    t.resolve();
    assert_eq!(t.zone(last), Zone::Graveyard(P0), "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(triggers_of(&t, "Veiled Crocodile"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert!(t.obj_now(crocodile).is(CardType::Creature));
}

/// Daze ("You may return an Island you control to its owner's hand rather than pay this spell's
/// mana cost."), the only card in P0's hand: on the stack, it leaves the hand empty until its
/// cost puts the Island there.
#[test]
fn veiled_crocodile_triggers_as_the_last_card_in_hand_is_being_cast() {
    cr!("603.8", "601.2a", "601.2h");
    supported("Veiled Crocodile");
    supported("Daze");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Veiled Crocodile");
    let island = t.battlefield(P0, "Island");
    t.hand(P1, "Grizzly Bears");
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let daze = t.hand(P0, "Daze");
    t.settle();
    let spell = t.cast(P1, bolt).target(Entity::Player(P0)).go();
    assert_eq!(triggers_of(&t, "Veiled Crocodile"), 0);
    t.g.recompute();
    t.g.turn.priority = Some(P0);
    let method = (t.g.legal_actions(P0).into_iter())
        .find_map(|a| match a {
            Action::Cast { card, method, .. } if card == daze => Some(method),
            _ => None,
        })
        .expect("Daze can be cast for its alternative cost");
    assert!(matches!(method, CastMethod::Alternative(_)));
    t.cast(P0, daze).method(method).target(spell).go();
    t.settle();
    assert_eq!(t.zone(island), Zone::Hand(P0));
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(triggers_of(&t, "Veiled Crocodile"), 1, "{}", t.dump_log());
}

/// Tishana's Tidebinder: "... counter up to one target activated or triggered ability. If an
/// ability of an artifact, creature, or planeswalker is countered this way, that permanent
/// loses all abilities for as long as this creature remains on the battlefield." Endangered
/// Armodon's own ability, countered, triggers again before the Armodon loses it.
///
/// So Matt Tabak of Wizards, Feb 15, 2026 ("I would think so",
/// <https://bsky.app/profile/wotcmatt.bsky.social/post/3mew6reqoyc2g>), and Jess Dunks of
/// Wizards the next day ("this seems right to me",
/// <https://bsky.app/profile/wotcjess.bsky.social/post/3meyx4ruma22d>).
#[test]
fn a_countered_state_trigger_triggers_again_before_tishanas_tidebinder_takes_it_away() {
    cr!("603.8", "608.2c");
    interp!("state-trigger-never-put-on-the-stack-triggers-again");
    for name in ["Endangered Armodon", "Tishana's Tidebinder"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let armodon = t.battlefield(P0, "Endangered Armodon");
    t.battlefield(P0, "Grizzly Bears");
    t.settle();
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 1);
    let ability = *t.g.stack.last().unwrap();
    t.answer_targets(P0, &[obj(ability)]);
    let tidebinder = t.enter(P0, "Tishana's Tidebinder");
    t.resolve();
    assert!(!t.g.is_live(ability) && t.on_battlefield(tidebinder));
    assert!(t.obj_now(armodon).chars.abilities.is_empty());
    assert_eq!(triggers_of(&t, "Endangered Armodon"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(armodon), Zone::Graveyard(P0));
}
