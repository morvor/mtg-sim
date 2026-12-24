//! Processes of several steps performed by several players (CR 608.2e, 608.2f; register
//! `processes-of-several-players-one-after-another`, work item ruling-conflicts-14).
//!
//! An instruction performed for each of several objects, each object's controller
//! performing a process of several steps ("For each of those creatures, its controller
//! reveals cards from the top of their library until they reveal a creature card, puts that
//! card onto the battlefield, then ..."), is performed one object after another, the
//! players taken in APNAP order, as Divergent Transformations' rulings say. An "each player"
//! instruction's steps are each performed by all the players at once (CR 608.2e), as
//! Collision of Realms' and Indomitable Creativity's rulings say.
//!
//! Soul Warden ("Whenever another creature enters, you gain 1 life.") shows which: it sees
//! a creature that enters at the same time as it or after it (CR 603.6a), but not one that
//! entered before it.

use crate::r_s01_common::{custom_card, supported};
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// The life `p` has gained (each player starts at 20).
fn gained(t: &TestGame, p: PlayerId) -> i32 {
    t.life(p) - 20
}

/// Each player's Hill Giant is exiled by `spell` (an instant), cast by `caster` on the turn
/// of `active`; P0 reveals Soul Warden and P1 Grizzly Bears. Returns the life P0 gained.
fn replace_both_hill_giants(spell: &str, active: PlayerId, caster: PlayerId) -> i32 {
    let mut t = TestGame::new(2);
    t.set_step(active, Step::PrecombatMain);
    let mine = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Hill Giant");
    t.library_top(P0, "Soul Warden");
    t.library_top(P1, "Grizzly Bears");
    t.lands(caster, "Island", 3);
    t.lands(caster, "Mountain", 4);
    let s = t.hand(caster, spell);
    // P1's creature is the first target: the order the targets were chosen in doesn't
    // decide which player goes first.
    t.cast(caster, s)
        .targets(&[Entity::Object(theirs), Entity::Object(mine)])
        .go();
    t.resolve();
    t.resolve_all();
    assert_eq!(t.zone(mine), Zone::Exile, "{}", t.dump_log());
    assert_eq!(t.zone(theirs), Zone::Exile);
    assert_eq!(t.named_on_battlefield("Soul Warden").len(), 1);
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    gained(&t, P0)
}

#[test]
fn divergent_transformations_two_players_creatures_enter_one_after_the_other_in_turn_order() {
    cr!("608.2f", "101.4", "603.6a");
    interp!("processes-of-several-players-one-after-another");
    ruling!(
        "Divergent Transformations",
        "If two players' creatures are exiled this way, start with the player whose turn it is. If that player controlled a creature exiled this way, that player follows the process on Divergent Transformations to replace it. If not, proceed to the next player in turn order."
    );
    ruling!(
        "Divergent Transformations",
        "The two creatures that are put onto the battlefield are put onto the battlefield sequentially. Triggered abilities of the second won't see the first enter the battlefield."
    );
    supported("Divergent Transformations");
    supported("Soul Warden");
    // On P0's turn P0's Soul Warden enters first and sees P1's Grizzly Bears enter after it;
    // on P1's turn the Bears enter first, so Soul Warden, entering second, doesn't see them.
    // (Entering at the same time, Soul Warden would see the Bears on either turn.) The
    // player whose turn it is goes first whoever casts the instant, and whichever creature
    // was the first target (P1's).
    for (active, caster, gained) in [(P0, P1, 1), (P1, P0, 0), (P0, P0, 1), (P1, P1, 0)] {
        assert_eq!(
            replace_both_hill_giants("Divergent Transformations", active, caster),
            gained,
            "{active:?}'s turn, cast by {caster:?}"
        );
    }
}

#[test]
fn chaos_mutation_two_players_creatures_enter_one_after_the_other_in_turn_order() {
    cr!("608.2f", "101.4", "603.6a");
    interp!("processes-of-several-players-one-after-another");
    supported("Chaos Mutation");
    supported("Soul Warden");
    // "For each creature exiled this way, its controller reveals cards from the top of their
    // library until they reveal a creature card, puts that card onto the battlefield, then
    // puts the rest on the bottom of their library in a random order.": read as Divergent
    // Transformations' rulings read its "for each" (one player at a time, starting with the
    // player whose turn it is, whoever casts the instant), though each player has only one
    // process here.
    for (active, caster, gained) in [(P0, P1, 1), (P1, P0, 0), (P0, P0, 1), (P1, P1, 0)] {
        assert_eq!(
            replace_both_hill_giants("Chaos Mutation", active, caster),
            gained,
            "{active:?}'s turn, cast by {caster:?}"
        );
    }
}

#[test]
fn collision_of_realms_the_players_creature_cards_enter_at_the_same_time() {
    cr!("608.2e", "101.4", "603.6a");
    interp!("processes-of-several-players-one-after-another");
    ruling!(
        "Collision of Realms",
        "Then all players who shuffled nontoken creatures into their library this way reveal cards. Then all creature cards revealed this way enter the battlefield at the same time."
    );
    supported("Collision of Realms");
    supported("Soul Warden");
    // "Each player who shuffled a nontoken creature into their library this way reveals cards
    // from the top of their library until they reveal a creature card, then puts that card
    // onto the battlefield and the rest on the bottom of their library in a random order."
    // On P0's turn P0 shuffles Grizzly Bears and P1 Soul Warden (each the only creature card
    // in its library): P1's Soul Warden sees P0's Bears enter with it. (One player after
    // the other, P0 first, it wouldn't.)
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Soul Warden");
    t.lands(P0, "Mountain", 7);
    let s = t.hand(P0, "Collision of Realms");
    t.cast(P0, s).go();
    t.resolve();
    t.resolve_all();
    let back = |name: &str, p: PlayerId| {
        t.named_on_battlefield(name)
            .into_iter()
            .filter(|o| t.obj(*o).controller == p)
            .count()
    };
    assert_eq!((back("Grizzly Bears", P0), back("Soul Warden", P1)), (1, 1));
    assert_eq!(gained(&t, P1), 1, "{}", t.dump_log());
}

#[test]
fn collision_of_realms_a_clone_cant_copy_a_creature_entering_with_it() {
    cr!("608.2e", "614.12a");
    interp!("dig-chosen-then-rest-separate-moves");
    ruling!(
        "Collision of Realms",
        "Then all creature cards revealed this way enter the battlefield at the same time."
    );
    supported("Clone");
    // P0's Grizzly Bears and P1's Clone (alive with a +1/+1 counter) are the only creature
    // cards in the libraries they're shuffled into. The Bears aren't on the battlefield yet
    // when the choice for Clone is made, though P0 performs the instruction first.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let clone = t.battlefield(P1, "Clone");
    t.g.add_counters(Entity::Object(clone), counters::PLUS1, 1, None);
    t.lands(P0, "Mountain", 7);
    let s = t.hand(P0, "Collision of Realms");
    t.cast(P0, s).go();
    t.resolve_all();
    let copying = |t: &TestGame| {
        let asked = t.asked();
        let to_copy = asked.iter().filter(|(p, d)| {
            *p == P1
                && matches!(d, Decision::ChooseEntities { prompt, .. } if prompt.contains("copy"))
        });
        to_copy.count()
    };
    assert_eq!(copying(&t), 0, "{}", t.dump_log());
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_ne!(t.zone(bears), Zone::Library(P0));
    assert!(t.in_graveyard(P1, "Clone"));
    // The same Clone entering later may copy the Bears.
    t.enter(P1, "Clone");
    assert_eq!(copying(&t), 1);
}

#[test]
fn indomitable_creativity_the_exiled_cards_enter_at_the_same_time() {
    cr!("608.2e", "101.4", "603.6a");
    interp!("processes-of-several-players-one-after-another");
    ruling!(
        "Indomitable Creativity",
        "All of the exiled cards are put onto the battlefield at the same time."
    );
    supported("Indomitable Creativity");
    supported("Soul Warden");
    // "For each permanent destroyed this way, its controller reveals cards from the top of
    // their library until an artifact or creature card is revealed and exiles that card.
    // Those players put the exiled cards onto the battlefield, then shuffle.": the reveals
    // are one per object, but the cards are put onto the battlefield by a separate
    // instruction for those players, together. Whoever's Soul Warden it is, it sees the other
    // player's Bears (with one player after the other, it wouldn't in one of the two games).
    for (warden, bears) in [(P1, P0), (P0, P1)] {
        let mut t = TestGame::new(2);
        let mine = t.battlefield(P0, "Hill Giant");
        let theirs = t.battlefield(P1, "Hill Giant");
        t.library_top(bears, "Grizzly Bears");
        t.library_top(warden, "Soul Warden");
        t.lands(P0, "Mountain", 5);
        let s = t.hand(P0, "Indomitable Creativity");
        t.cast(P0, s)
            .x(2)
            .targets(&[Entity::Object(mine), Entity::Object(theirs)])
            .go();
        t.resolve();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
        assert_eq!(t.named_on_battlefield("Soul Warden").len(), 1);
        assert_eq!(gained(&t, warden), 1, "{warden}: {}", t.dump_log());
    }
}

#[test]
fn each_player_reveal_until_steps_are_performed_by_all_the_players_at_once() {
    cr!("608.2e", "101.4", "603.6a");
    interp!("processes-of-several-players-one-after-another");
    supported("Soul Warden");
    // Chaos Is My Plaything's second sentence (a scheme), as an "each player" instruction of
    // several steps: each step is performed by all the players before the next (CR 608.2e),
    // so the revealed creature cards enter together and P1's Soul Warden sees P0's Bears.
    let probe = custom_card(
        "Each Player Reveals Probe",
        "Sorcery",
        "{R}",
        None,
        "Each player reveals cards from the top of their library until they reveal a creature card, puts it onto the battlefield, and puts the rest on the bottom of their library in a random order.",
    );
    let mut t = TestGame::new(2);
    t.library_top(P0, "Grizzly Bears");
    t.library_top(P1, "Soul Warden");
    t.lands(P0, "Mountain", 1);
    let s = t.custom(P0, probe, Zone::Hand(P0));
    t.cast(P0, s).go();
    t.resolve();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(t.named_on_battlefield("Soul Warden").len(), 1);
    assert_eq!(gained(&t, P1), 1, "{}", t.dump_log());
}
