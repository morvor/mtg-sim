//! cards7-trek: further situations of the cards in `trek_7.rs` and `trek_7_mechanics.rs`,
//! played by the item's review: double-faced, split and adventurer cards, cards that can't
//! enter, several opponents, sources that left or changed controllers, copies.

use super::basic_effects_common::oracle_card;
use super::trek_7::{differently_named, mana, steal, BEAM};
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::keyword_impls::phase_out;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const P1P1: &str = "+1/+1";
/// A land card with an Adventure: {2}{R}, "Create a 0/1 black Wizard creature token ...".
const LINDBLUM: &str = "Lindblum, Industrial Regency // Mage Siege";

fn main_phase(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn on_field(t: &TestGame, name: &str) -> usize {
    t.named_on_battlefield(name).len()
}

fn zone(t: &TestGame, id: ObjectId) -> Zone {
    t.zone(t.g.current(id))
}

/// `id` moves to `to` and nothing else happens.
fn put(t: &mut TestGame, id: ObjectId, to: Zone) -> ObjectId {
    let id = t.g.current(id);
    t.g.move_object(id, to, MoveCause::Effect, Some(P0));
    t.settle();
    t.g.current(id)
}

/// P0 declares `attacker` as an attacker, attacking P1; what triggers waits.
fn declare(t: &mut TestGame, attacker: ObjectId) {
    let o = t.g.obj(attacker);
    let as_declared = vec![(std::sync::Arc::new(o.chars.clone()), o.controller)];
    t.g.emit(Event::AttackersDeclared {
        player: P0,
        attackers: vec![(attacker, P1.into())],
        as_declared,
    });
}

/// P0's next precombat main phase, a turn later.
fn next_turn(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
}

// --- Commander Spock ------------------------------------------------------------------

/// Spock enters with `x` differently named lands and `top` on top of the library, and P0
/// answers yes to all: where the card is once his ability has resolved, its name there,
/// whether it's tapped, and the change of the number of cards in P0's hand.
fn spock(x: usize, top: &str, setup: impl Fn(&mut TestGame)) -> (Zone, String, bool, i32) {
    let mut t = main_phase(2);
    differently_named(&mut t, P0, x);
    let c = t.library_top(P0, top);
    setup(&mut t);
    let hand = t.hand_size(P0) as i32;
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.enter(P0, "Commander Spock");
    t.settle();
    t.resolve();
    let o = t.obj_now(t.g.current(c));
    let change = t.hand_size(P0) as i32 - hand;
    (o.zone, o.name().to_string(), o.tapped, change)
}

#[test]
fn spock_judges_the_spell_an_adventurer_or_double_faced_card_would_be() {
    cr!("601.3e", "716.3a", "716.4", "712.6a", "712.8c", "712.11");
    let none = |_: &mut TestGame| {};
    let stack = |x, top, name: &str| {
        assert_eq!(
            spock(x, top, none),
            (Zone::Stack, name.into(), false, 0),
            "{top} with {x}"
        )
    };
    let drawn = |x, top| {
        let (zone, _, _, n) = spock(x, top, none);
        assert_eq!((zone, n), (Zone::Hand(P0), 1), "{top} with {x}");
    };
    // A land card whose Adventure has mana value 3. With two names it can't be cast, and is
    // put onto the battlefield tapped as the land card it is.
    stack(3, LINDBLUM, "Mage Siege");
    let (z, name, tapped, n) = spock(2, LINDBLUM, none);
    let land = "Lindblum, Industrial Regency";
    assert_eq!(
        (z, name.as_str(), tapped, n),
        (Zone::Battlefield, land, true, 0)
    );
    // Valki ({1}{B}) // Tibalt ({5}{B}{R}).
    stack(
        2,
        "Valki, God of Lies // Tibalt, Cosmic Impostor",
        "Valki, God of Lies",
    );
    // Kazandu Mammoth ({1}{G}{G}) // Kazandu Valley: a creature card, not a land card.
    stack(3, "Kazandu Mammoth // Kazandu Valley", "Kazandu Mammoth");
    drawn(2, "Kazandu Mammoth // Kazandu Valley");
    // Branchloft Pathway // Boulderloft Pathway: a land card, its front face up.
    let (z, name, tapped, _) = spock(0, "Branchloft Pathway // Boulderloft Pathway", none);
    assert_eq!(
        (z, name.as_str(), tapped),
        (Zone::Battlefield, "Branchloft Pathway", true)
    );
    // Bonecrusher Giant ({2}{R}) // Stomp ({1}{R}).
    stack(2, "Bonecrusher Giant // Stomp", "Stomp");
    drawn(1, "Bonecrusher Giant // Stomp");
}

#[test]
fn spock_with_effects_that_forbid_casting_or_entering() {
    cr!("601.3", "614.17d", "118.8");
    // Grafdigger's Cage: "Creature cards in graveyards and libraries can't enter the
    // battlefield. / Players can't cast spells from graveyards or libraries."
    let cage = |t: &mut TestGame| {
        t.battlefield(P1, "Grafdigger's Cage");
    };
    for card in ["Grizzly Bears", "Dryad Arbor"] {
        let (z, _, _, n) = spock(5, card, cage);
        assert_eq!((z, n), (Zone::Hand(P0), 1), "{card}");
    }
    let (z, _, tapped, _) = spock(5, "Forest", cage);
    assert_eq!((z, tapped), (Zone::Battlefield, true));
    // Thrill of Possibility: "As an additional cost to cast this spell, discard a card."
    let (z, _, _, n) = spock(2, "Thrill of Possibility", |_| {});
    assert_eq!((z, n), (Zone::Hand(P0), 1));
    let (z, _, _, n) = spock(2, "Thrill of Possibility", |t| {
        t.hand(P0, "Swamp");
    });
    assert_eq!((z, n), (Zone::Stack, -1));
}

#[test]
fn spock_works_for_the_player_who_controls_him() {
    cr!("109.5", "508.1m", "201.2b");
    // P1 attacks P0 with P0's Spock: P1's library and lands. Three Forests and a
    // Snow-Covered Forest are two names; a Divination has mana value 3.
    for (more, cast) in [(None, false), (Some("Island"), true)] {
        let mut t = main_phase(2);
        differently_named(&mut t, P0, 5);
        let spock = t.battlefield(P0, "Commander Spock");
        steal(&mut t, spock, P1);
        t.lands(P1, "Forest", 3);
        t.battlefield(P1, "Snow-Covered Forest");
        if let Some(land) = more {
            t.battlefield(P1, land);
        }
        t.advance_to(P1, Step::PrecombatMain);
        let theirs = t.library_top(P0, "Divination");
        let c = t.library_top(P1, "Divination");
        t.answer_yes(P1, true);
        t.attack(&[(spock, P0.into())], &[]);
        let to = if cast {
            Zone::Graveyard(P1)
        } else {
            Zone::Hand(P1)
        };
        assert_eq!(zone(&t, c), to);
        assert_eq!(zone(&t, theirs), Zone::Library(P0));
    }
}

// --- Chief Montgomery Scott -----------------------------------------------------------

#[test]
fn scott_counts_lands_before_the_creature_enters_and_gives_counters_like_any_effect() {
    cr!("608.2h", "614.12", "122.6", "614.17d", "712.6a");
    // Dryad Arbor isn't one of the lands P0 controls as it enters. Hardened Scales: "If one or
    // more +1/+1 counters would be put on a creature you control, that many plus one +1/+1
    // counters are put on it instead." Solemnity: "Counters can't be put on artifacts,
    // creatures, enchantments, or lands."
    for (card, other, n) in [
        ("Dryad Arbor", None, 2),
        ("Grizzly Bears", Some("Hardened Scales"), 3),
        ("Grizzly Bears", Some("Solemnity"), 0),
        ("Kazandu Mammoth // Kazandu Valley", None, 2),
    ] {
        let mut t = main_phase(2);
        let scott = t.battlefield(P0, "Chief Montgomery Scott");
        differently_named(&mut t, P0, 2);
        if let Some(o) = other {
            t.battlefield(P0, o);
        }
        let c = t.hand(P0, card);
        mana(&mut t, P0, "CCCCCC");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[c.into()]);
        t.activate(P0, scott, 0, &[]).unwrap();
        t.resolve_all();
        let c = t.g.current(c);
        assert!(t.on_battlefield(c));
        assert_eq!(t.counters(c, P1P1), n, "{card} {other:?}");
    }
}

// --- Jean-Luc, Mon Capitaine ----------------------------------------------------------

#[test]
fn jean_luc_and_faeries_that_enter_in_other_ways() {
    cr!("614.12", "616.1c", "702.26b", "701.72b");
    let faeries = |t: &TestGame, name: &str| -> Vec<u32> {
        let v = t.named_on_battlefield(name);
        v.iter().map(|f| t.counters(*f, P1P1)).collect()
    };
    let start = || {
        let mut t = main_phase(2);
        t.battlefield(P0, "Jean-Luc, Mon Capitaine");
        t
    };
    // Two of him (Mirror Gallery: 'The "legend rule" doesn't apply.'): Human and Officer for
    // each.
    let mut t = start();
    t.battlefield(P0, "Mirror Gallery");
    t.battlefield(P0, "Jean-Luc, Mon Capitaine");
    t.enter(P0, "Cloud Sprite");
    assert_eq!(faeries(&t, "Cloud Sprite"), [4]);
    // A Clone that enters as a Cloud Sprite.
    let mut t = start();
    let sprite = t.battlefield(P1, "Cloud Sprite");
    t.answer_choose(P0, &[sprite.into()]);
    let clone = t.enter(P0, "Clone");
    assert_eq!(t.obj_now(clone).name(), "Cloud Sprite");
    assert_eq!(t.counters(clone, P1P1), 2);
    // Bitterblossom's token; Bitterblossom itself is a Faerie you control, but no creature,
    // so its type isn't counted. ("Faeries you control" isn't only creatures.)
    let mut t = start();
    t.enter(P0, "Bitterblossom");
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(faeries(&t, "Bitterblossom"), [2]);
    assert_eq!(faeries(&t, "Faerie Rogue Token"), [2]);
    // A phased-out creature isn't there.
    let mut t = start();
    let elves = t.battlefield(P0, "Llanowar Elves");
    phase_out(&mut t.g, vec![elves]);
    t.g.recompute();
    t.enter(P0, "Cloud Sprite");
    assert_eq!(faeries(&t, "Cloud Sprite"), [2]);
    // An assimilated Cloud Sprite is a Borg, no Faerie, and has only the assimilate counter.
    let mut t = start();
    t.graveyard(P1, "Cloud Sprite");
    let assessor = t.enter(P0, "Assimilation Assessor");
    t.resolve_all();
    declare(&mut t, assessor);
    t.resolve_all();
    assert_eq!(faeries(&t, "Cloud Sprite"), [1]);
}

// --- Sarek, Federation Ambassador -----------------------------------------------------

#[test]
fn sarek_counts_the_cards_drawn_not_those_he_said() {
    cr!("614.11", "121.2b", "608.2c", "603.2b");
    // Vulcan and Advisor; Elf, Druid, Bear, Goblin, Warrior, Merfolk, Cat and Wurm: two
    // cards. Woodland Changeling is a Borg too.
    let sarek = |setup: &dyn Fn(&mut TestGame)| {
        let mut t = main_phase(2);
        let sarek = t.battlefield(P0, "Sarek, Federation Ambassador");
        for c in [
            "Llanowar Elves",
            "Grizzly Bears",
            "Goblin Piker",
            "Merfolk of the Pearl Trident",
            "Savannah Lions",
            "Craw Wurm",
            "Woodland Changeling",
        ] {
            t.battlefield(P0, c);
        }
        setup(&mut t);
        let hand = t.hand_size(P0);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.resolve_all();
        let drawn = t.hand_size(P0) - hand;
        // Not on P1's turn.
        t.advance_to(P1, Step::BeginningOfCombat);
        assert_eq!(t.stack_len(), 0);
        (drawn, t.counters(sarek, P1P1))
    };
    assert_eq!(sarek(&|_| {}), (2, 0));
    // Thought Reflection: "If you would draw a card, draw two cards instead."
    let reflection = |t: &mut TestGame| {
        t.battlefield(P0, "Thought Reflection");
    };
    assert_eq!(sarek(&reflection), (4, 2));
    // Spirit of the Labyrinth: "Each player can't draw more than one card each turn."
    let spirit = |t: &mut TestGame| {
        t.battlefield(P1, "Spirit of the Labyrinth");
    };
    assert_eq!(sarek(&spirit), (1, 0));
}

// --- Ensign Pavel Chekov --------------------------------------------------------------

#[test]
fn chekov_with_opponents_who_have_no_land_card_and_cards_with_other_parts() {
    cr!("608.2d", "716.3", "716.3d", "716.4", "305.2");
    let mut t = main_phase(4);
    differently_named(&mut t, P0, 2);
    // P1's top cards: a land creature card and a land card, of which P0 chooses one; P2's: no
    // land card; P3's: a land card with an Adventure.
    let arbor = t.library_top(P1, "Dryad Arbor");
    let forest = t.library_top(P1, "Forest");
    let bears = t.library_top(P2, "Grizzly Bears");
    t.library_top(P2, "Shock");
    let lindblum = t.library_top(P3, LINDBLUM);
    t.library_top(P3, "Hill Giant");
    // Land cards exiled before weren't exiled this way.
    let (island, swamp) = (t.exile(P1, "Island"), t.exile(P2, "Swamp"));
    t.answer_choose_moved(P0, &[arbor.into()]);
    t.enter(P0, "Ensign Pavel Chekov");
    t.resolve_all();
    let now = |t: &TestGame, c| t.g.current(c);
    for c in [arbor, forest, bears, lindblum] {
        assert_eq!(zone(&t, c), Zone::Exile);
    }
    mana(&mut t, P0, "GG");
    let (b, f, a) = (now(&t, bears), now(&t, forest), now(&t, arbor));
    assert!(t.cast(P0, b).try_go().is_err());
    for land in [f, island, swamp] {
        assert!(t.play_land(P0, land).is_err());
    }
    // "Play" includes casting Mage Siege, and P0 may play Lindblum once it's on an adventure.
    mana(&mut t, P0, "CCR");
    let l = now(&t, lindblum);
    t.cast(P0, l).method(CastMethod::Half(1)).go();
    t.resolve_all();
    assert_eq!(on_field(&t, "Wizard Token"), 1);
    let l = now(&t, lindblum);
    t.play_land(P0, l).unwrap();
    assert_eq!(t.obj_now(t.g.current(l)).controller, P0);
    // One land a turn.
    assert!(t.play_land(P0, a).is_err());
    next_turn(&mut t);
    t.play_land(P0, a).unwrap();
}

#[test]
fn chekovs_permission_belongs_to_the_player_whose_ability_resolved() {
    cr!("109.5", "113.7a", "712.6a", "712.9");
    // P1 gains control of Chekov with his ability on the stack. Kazandu Mammoth // Kazandu
    // Valley isn't a land card; Branchloft Pathway // Boulderloft Pathway is, and P0 plays it
    // with either face up.
    let mut t = main_phase(2);
    differently_named(&mut t, P0, 3);
    let mammoth = t.library_top(P1, "Kazandu Mammoth // Kazandu Valley");
    let pathway = t.library_top(P1, "Branchloft Pathway // Boulderloft Pathway");
    let chekov = t.enter(P0, "Ensign Pavel Chekov");
    t.settle();
    steal(&mut t, chekov, P1);
    t.resolve_all();
    let (m, p) = (t.g.current(mammoth), t.g.current(pathway));
    assert_eq!((t.zone(m), t.zone(p)), (Zone::Exile, Zone::Exile));
    assert!(t.play_land(P0, m).is_err());
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.play_land(P0, p).unwrap();
    let o = t.obj_now(t.g.current(p));
    assert_eq!((o.name(), o.controller), ("Boulderloft Pathway", P0));
    // No lands: X is 0, and nothing is exiled. No library: nothing to exile.
    let mut t = main_phase(3);
    let forest = t.library_top(P1, "Forest");
    t.enter(P0, "Ensign Pavel Chekov");
    t.resolve_all();
    assert_eq!(zone(&t, forest), Zone::Library(P1));
    differently_named(&mut t, P0, 3);
    t.g.players[P1.idx()].library.clear();
    t.g.players[P2.idx()].library.clear();
    let island = t.library_top(P2, "Island");
    let again = t.named_on_battlefield("Ensign Pavel Chekov")[0];
    let hand = put(&mut t, again, Zone::Hand(P0));
    put(&mut t, hand, Zone::Battlefield);
    t.resolve_all();
    let island = t.g.current(island);
    t.play_land(P0, island).unwrap();
    assert!(!t.has_lost(P1) && !t.has_lost(P2));
}

// --- Seven of Nine, Unassimilated -----------------------------------------------------

#[test]
fn seven_of_nines_trigger_and_base_power_in_other_hands() {
    cr!("505.1a", "613.7", "707.2", "113.7a", "400.7");
    const SEVEN: &str = "Seven of Nine, Unassimilated";
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::Upkeep);
    let seven = t.battlefield(P0, SEVEN);
    differently_named(&mut t, P0, 7);
    let hand = t.hand_size(P0);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    // Not at the beginning of the second main phase.
    t.advance_to(P0, Step::PostcombatMain);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    // Diminish ("Target creature has base power and toughness 1/1 until end of turn.") between
    // two activations: the latest applies.
    mana(&mut t, P0, "CCCCCCUCCCCCCU");
    t.activate(P0, seven, 0, &[]).unwrap();
    t.activate(P0, seven, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(t.pt(seven), (7, 9));
    let diminish = t.hand(P0, "Diminish");
    mana(&mut t, P0, "U");
    t.cast(P0, diminish).target(seven).go();
    t.resolve();
    assert_eq!(t.pt(seven), (1, 1));
    t.resolve();
    assert_eq!(t.pt(seven), (7, 9));
    // Another player's, she's still 7/9, and P1, without lands, can't activate the ability. A
    // copy is a 0/4.
    steal(&mut t, seven, P1);
    assert_eq!(t.pt(seven), (7, 9));
    mana(&mut t, P1, "CCCCCCU");
    assert!(t.activate(P1, seven, 0, &[]).is_err());
    t.answer_choose(P0, &[seven.into()]);
    let clone = t.enter(P0, "Clone");
    assert_eq!((t.obj_now(clone).name(), t.pt(clone)), (SEVEN, (0, 4)));
    // The ability resolves once she has left and come back: a new object.
    mana(&mut t, P0, "CCCCCCU");
    t.activate(P0, clone, 0, &[]).unwrap();
    let hand = put(&mut t, clone, Zone::Hand(P0));
    t.answer_choose(P0, &[seven.into()]);
    let back = put(&mut t, hand, Zone::Battlefield);
    t.resolve_all();
    assert_eq!((t.obj_now(back).name(), t.pt(back)), (SEVEN, (0, 4)));
}

// --- Infinite Diversity ---------------------------------------------------------------

#[test]
fn infinite_diversity_copies_split_and_double_faced_cards() {
    cr!("707.12", "709.3a", "712.6a", "608.2b");
    let cast = |t: &mut TestGame, target: &str| {
        let c = t.graveyard(P0, target);
        let d = t.hand(P0, "Infinite Diversity");
        mana(t, P0, "CCCCCCCRR");
        t.cast(P0, d).target(c).go();
        (c, d)
    };
    // Elf and Druid: two copies of Fire // Ice, one cast as each half.
    let mut t = main_phase(2);
    t.battlefield(P0, "Llanowar Elves");
    cast(&mut t, "Fire // Ice");
    for half in [0, 1] {
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(half));
    }
    t.settle();
    t.resolve();
    let spells: Vec<_> = t.g.stack.iter().map(|s| t.g.obj(*s).name()).collect();
    assert_eq!(spells, ["Fire", "Ice"]);
    // Bala Ged Recovery ("Return target card from your graveyard to your hand.") // Bala Ged
    // Sanctuary.
    let mut t = main_phase(2);
    t.battlefield(P0, "Grizzly Bears");
    let giant = t.graveyard(P0, "Hill Giant");
    cast(&mut t, "Bala Ged Recovery // Bala Ged Sanctuary");
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[giant.into()]);
    t.resolve_all();
    assert_eq!(zone(&t, giant), Zone::Hand(P0));
    // The target gone, it doesn't resolve: no copies, and it isn't exiled.
    let mut t = main_phase(2);
    t.battlefield(P0, "Grizzly Bears");
    let (shock, diversity) = cast(&mut t, "Shock");
    put(&mut t, shock, Zone::Hand(P0));
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    assert_eq!(zone(&t, diversity), Zone::Graveyard(P0));
}

// --- The Promise of Kahless -----------------------------------------------------------

#[test]
fn the_promise_of_kahless_with_changelings_kindred_artifacts_and_replaced_sacrifices() {
    cr!("701.21a", "118.12", "702.73a", "308.2", "614.17d");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    let cast = |t: &mut TestGame, sacrifice: ObjectId| {
        let c = t.hand(P0, "The Promise of Kahless");
        mana(t, P0, "CCCCB");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[sacrifice.into()]);
        t.cast(P0, c).go();
        t.resolve_all();
    };
    // Obsidian Battle-Axe, a "Kindred Artifact — Warrior Equipment", can be sacrificed, but
    // isn't a creature card to return. Woodland Changeling is one.
    let mut t = main_phase(2);
    let axe = t.battlefield(P0, "Obsidian Battle-Axe");
    let other_axe = t.graveyard(P0, "Obsidian Battle-Axe");
    let changeling = t.graveyard(P0, "Woodland Changeling");
    cast(&mut t, axe);
    assert_eq!(zone(&t, axe), Zone::Graveyard(P0));
    assert_eq!(zone(&t, other_axe), Zone::Graveyard(P0));
    assert_eq!(zone(&t, changeling), Zone::Battlefield);
    // A Warrior another player owns goes to that player's graveyard. With Leyline of the Void
    // ("If a card would be put into an opponent's graveyard from anywhere, exile it instead.")
    // P0's is exiled, and was sacrificed all the same.
    for (owner, leyline, to) in [
        (P1, false, Zone::Graveyard(P1)),
        (P0, true, Zone::Exile),
        (P0, false, Zone::Graveyard(P0)),
    ] {
        let mut t = main_phase(2);
        let piker = t.battlefield(owner, "Goblin Piker");
        if owner != P0 {
            steal(&mut t, piker, P0);
        }
        if leyline {
            t.battlefield(P1, "Leyline of the Void");
        }
        let warrior = t.graveyard(P0, "Elvish Warrior");
        cast(&mut t, piker);
        assert_eq!(zone(&t, piker), to);
        assert_eq!(zone(&t, warrior), Zone::Battlefield);
    }
    // Assault Suit: "Equipped creature ... can't be sacrificed." Grafdigger's Cage: the cards
    // can't enter.
    for (card, sacrificed) in [("Assault Suit", false), ("Grafdigger's Cage", true)] {
        let mut t = main_phase(2);
        let piker = t.battlefield(P0, "Goblin Piker");
        let artifact = t.battlefield(P0, card);
        if !sacrificed {
            t.attach(artifact, piker.into());
        }
        let warrior = t.graveyard(P0, "Elvish Warrior");
        cast(&mut t, piker);
        assert_eq!(t.on_battlefield(piker), !sacrificed, "{card}");
        assert_eq!(zone(&t, warrior), Zone::Graveyard(P0), "{card}");
    }
}

// --- Assimilation Assessor ------------------------------------------------------------

const ASSESSOR: &str = "Assimilation Assessor";

/// P0's Assessor, with the cards of P1's graveyard (`cards`) exiled with it.
fn assessor(cards: &[&str]) -> (TestGame, ObjectId, Vec<ObjectId>) {
    let mut t = main_phase(2);
    let ids: Vec<_> = cards.iter().map(|c| t.graveyard(P1, c)).collect();
    t.answer_targets(P0, &[P1.into()]);
    let a = t.enter(P0, ASSESSOR);
    t.resolve_all();
    let ids = ids.into_iter().map(|c| t.g.current(c)).collect();
    (t, a, ids)
}

/// The Assessor attacks and its ability resolves, P0 choosing `card` if it's offered.
fn assimilate(t: &mut TestGame, a: ObjectId, card: ObjectId) {
    t.answer_choose(P0, &[card.into()]);
    declare(t, a);
    t.resolve_all();
}

#[test]
fn each_assessor_assimilates_the_cards_it_exiled_itself() {
    cr!("607.2a", "400.7", "113.7a", "109.5");
    // Two of them, each with the graveyard of another opponent.
    let mut t = main_phase(3);
    let giant = t.graveyard(P1, "Hill Giant");
    let wurm = t.graveyard(P2, "Craw Wurm");
    let mut assessors = vec![];
    for p in [P1, P2] {
        t.answer_targets(P0, &[p.into()]);
        assessors.push(t.enter(P0, ASSESSOR));
        t.resolve_all();
    }
    declare(&mut t, assessors[1]);
    t.resolve_all();
    assert_eq!(zone(&t, giant), Zone::Exile);
    assert_eq!(zone(&t, wurm), Zone::Battlefield);
    // Gone before its ability resolves: it assimilates the card.
    let (mut t, a, c) = assessor(&["Hill Giant"]);
    declare(&mut t, a);
    t.settle();
    t.g.destroy(a, None);
    t.resolve_all();
    assert_eq!(zone(&t, c[0]), Zone::Battlefield);
    // Exiled and returned, it's another object, which exiled an empty graveyard.
    let (mut t, a, c) = assessor(&["Hill Giant"]);
    put(&mut t, a, Zone::Exile);
    let a = put(&mut t, a, Zone::Battlefield);
    t.resolve_all();
    declare(&mut t, a);
    t.resolve_all();
    assert_eq!(zone(&t, c[0]), Zone::Exile);
    // P1 gained control of it: the creature is P1's.
    let (mut t, a, c) = assessor(&["Hill Giant"]);
    steal(&mut t, a, P1);
    t.advance_to(P1, Step::PrecombatMain);
    t.attack(&[(a, P0.into())], &[]);
    let giant = t.g.current(c[0]);
    assert_eq!(
        (t.zone(giant), t.obj_now(giant).controller),
        (Zone::Battlefield, P1)
    );
}

#[test]
fn what_an_assimilated_card_enters_as() {
    cr!("701.72b", "712.11", "707.2", "704.5j", "702.73a");
    // Delver of Secrets // Insectile Aberration, and a changeling: only Borgs.
    for card in [
        "Delver of Secrets // Insectile Aberration",
        "Woodland Changeling",
    ] {
        let (mut t, a, c) = assessor(&[card, "Shock"]);
        assimilate(&mut t, a, c[0]);
        let o = t.obj_now(t.g.current(c[0]));
        assert!(o.chars.is(CardType::Artifact) && o.chars.is(CardType::Creature));
        assert_eq!(
            o.chars.subtypes.iter().collect::<Vec<_>>(),
            ["Borg"],
            "{card}"
        );
        assert_eq!(Some(o.name()), card.split(" // ").next());
        assert_eq!(zone(&t, c[1]), Zone::Exile);
    }
    // A Clone entering as a Hill Giant is still a Borg artifact creature with the counter.
    let (mut t, a, c) = assessor(&["Clone"]);
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_choose(P0, &[c[0].into()]);
    t.answer_choose(P0, &[giant.into()]);
    declare(&mut t, a);
    t.resolve_all();
    let clone = t.g.current(c[0]);
    let o = t.obj_now(clone);
    assert_eq!((o.name(), t.pt(clone)), ("Hill Giant", (4, 4)));
    assert!(o.chars.is(CardType::Artifact));
    assert_eq!(o.chars.subtypes.iter().collect::<Vec<_>>(), ["Borg"]);
    // Isamaru is still legendary: P0 keeps one of two.
    let (mut t, a, c) = assessor(&["Isamaru, Hound of Konda"]);
    t.battlefield(P0, "Isamaru, Hound of Konda");
    assimilate(&mut t, a, c[0]);
    assert_eq!(on_field(&t, "Isamaru, Hound of Konda"), 1);
}

#[test]
fn a_card_that_cant_enter_isnt_chosen_to_be_assimilated() {
    cr!("701.72b", "614.17d", "608.2d");
    interp!("unenterable-aura-not-chosen");
    interp!("chosen-card-that-cant-enter-as-what-it-would-be");
    // Worms of the Earth: "Lands can't enter the battlefield." P0 wants the Dryad Arbor.
    let (mut t, a, c) = assessor(&["Dryad Arbor", "Hill Giant"]);
    t.battlefield(P1, "Worms of the Earth");
    assimilate(&mut t, a, c[0]);
    assert_eq!(t.g.current(c[0]), c[0]);
    assert_eq!(zone(&t, c[1]), Zone::Battlefield);
    // Gift of Perfection: P1's Dryad Arbor and P2's Hill Giant; and a Clone that would enter
    // as a Dryad Arbor, which goes to the bottom with the other cards.
    let gift = |t: &mut TestGame| {
        let gift = t.hand(P0, "Gift of Perfection");
        mana(t, P0, "CCCCU");
        t.cast(P0, gift).go();
        t.resolve_all();
    };
    let mut t = main_phase(3);
    t.battlefield(P1, "Worms of the Earth");
    let arbor = t.library_top(P1, "Dryad Arbor");
    let giant = t.library_top(P2, "Hill Giant");
    t.answer_choose(P0, &[arbor.into()]);
    gift(&mut t);
    assert_eq!(zone(&t, arbor), Zone::Library(P1));
    assert_eq!(zone(&t, giant), Zone::Battlefield);
    let mut t = main_phase(2);
    t.battlefield(P1, "Worms of the Earth");
    let arbor = t.battlefield(P1, "Dryad Arbor");
    let below = t.library_top(P1, "Mind Stone");
    let clone = t.library_top(P1, "Clone");
    t.library_top(P1, "Shock");
    t.answer_choose(P0, &[clone.into()]);
    t.answer_choose(P0, &[arbor.into()]);
    gift(&mut t);
    assert_eq!(zone(&t, clone), Zone::Library(P1));
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(zone(&t, below), Zone::Hand(P1));
    assert_eq!(zone(&t, clone), Zone::Library(P1));
}

/// "If you do" and "When you do" after assimilating a card (no printed card has them): with
/// Containment Priest ("If a nontoken creature would enter and it wasn't cast, exile it
/// instead.") the card was assimilated for the first, not for the second.
#[test]
fn if_you_do_and_when_you_do_after_a_replaced_assimilation() {
    cr!("701.72b", "118.12", "603.12", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    for (words, priest, drawn) in [
        ("If you do", false, 1),
        ("If you do", true, 1),
        ("When you do", false, 1),
        ("When you do", true, 0),
    ] {
        let mut t = main_phase(2);
        if priest {
            t.battlefield(P1, "Containment Priest");
        }
        let bears = t.graveyard(P1, "Grizzly Bears");
        let text = format!(
            "{{T}}: Assimilate target creature card from an opponent's graveyard. {words}, draw \
             a card."
        );
        let probe = oracle_card("Borg Probe", "Artifact", &text);
        let probe = t.custom(P0, probe, Zone::Battlefield);
        let hand = t.hand_size(P0);
        t.activate(P0, probe, 0, &[bears.into()]).unwrap();
        t.resolve_all();
        let to = if priest {
            Zone::Exile
        } else {
            Zone::Battlefield
        };
        assert_eq!(zone(&t, bears), to);
        assert_eq!(t.hand_size(P0) - hand, drawn, "{words}, {priest}");
    }
}

// --- Gift of Perfection ---------------------------------------------------------------

#[test]
fn gift_of_perfection_with_three_opponents() {
    cr!("701.20a", "701.72b", "608.2d");
    let mut t = main_phase(4);
    // P1 reveals two cards, P2 (no creature card) the whole library, P3 two cards.
    let (below, giant, shock) = (
        t.library_top(P1, "Mind Stone"),
        t.library_top(P1, "Hill Giant"),
        t.library_top(P1, "Shock"),
    );
    // (Below a Craw Wurm, a creature card P3 doesn't reveal; and P0 reveals nothing.)
    t.library_top(P3, "Grizzly Bears");
    t.library_top(P0, "Grizzly Bears");
    let (wurm, forest) = (t.library_top(P3, "Craw Wurm"), t.library_top(P3, "Forest"));
    let sizes = [P1, P2, P3].map(|p| t.library_size(p));
    let gift = t.hand(P0, "Gift of Perfection");
    mana(&mut t, P0, "CCCCU");
    t.answer_choose(P0, &[wurm.into()]);
    let asked = t.asked().len();
    t.cast(P0, gift).go();
    t.resolve_all();
    // The creature cards revealed, one of which must be chosen.
    let choices: Vec<_> = (t.asked()[asked..].iter())
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } => Some((*p, candidates.clone(), *min, *max)),
            _ => None,
        })
        .collect();
    assert_eq!(choices.len(), 1);
    let (p, mut among, min, max) = choices.into_iter().next().unwrap();
    among.sort_by_key(|e| e.object());
    let mut revealed = vec![Entity::from(giant), Entity::from(wurm)];
    revealed.sort_by_key(|e| e.object());
    assert_eq!((p, among, min, max), (P0, revealed, 1, 1));
    let w = t.g.current(wurm);
    assert_eq!(
        (t.zone(w), t.obj_now(w).controller),
        (Zone::Battlefield, P0)
    );
    let now = [P1, P2, P3].map(|p| t.library_size(p));
    assert_eq!(now, [sizes[0], sizes[1], sizes[2] - 1]);
    // The Hill Giant wasn't chosen: it goes to the bottom of P1's library with the Shock.
    let lib = t.g.player(P1).library.clone();
    let at = |c: ObjectId| lib.iter().position(|o| *o == t.g.current(c)).unwrap();
    let mut order = [at(giant), at(shock)];
    order.sort();
    assert!(order == [0, 1] || order == [lib.len() - 2, lib.len() - 1]);
    assert_eq!(zone(&t, forest), Zone::Library(P3));
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(zone(&t, below), Zone::Hand(P1));
}

// --- The Best of Both Worlds ----------------------------------------------------------

const BOTH: &str = "The Best of Both Worlds";

/// P0's Saga enters and assimilates `target`.
fn both_worlds(t: &mut TestGame, target: ObjectId) -> ObjectId {
    t.answer_targets(P0, &[target.into()]);
    let saga = t.enter(P0, BOTH);
    t.resolve_all();
    assert_eq!(t.obj_now(target).controller, P0);
    saga
}

/// The next chapter of P0's Sagas.
fn chapter(t: &mut TestGame) {
    next_turn(t);
    t.resolve_all();
}

#[test]
fn the_best_of_both_worlds_returns_only_what_it_assimilated_and_is_still_there() {
    cr!("701.72c", "400.7", "702.26b", "111.8", "113.7a");
    // The creature left and came back: another object, which stays.
    let mut t = main_phase(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    both_worlds(&mut t, bears);
    put(&mut t, bears, Zone::Exile);
    let back = put(&mut t, bears, Zone::Battlefield);
    chapter(&mut t);
    chapter(&mut t);
    assert_eq!(t.g.current(back), back);
    assert_eq!(on_field(&t, BOTH), 0);
    // Phased out as chapter III resolves: P0's still.
    let mut t = main_phase(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    both_worlds(&mut t, bears);
    chapter(&mut t);
    next_turn(&mut t);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    phase_out(&mut t.g, vec![bears]);
    t.g.recompute();
    t.resolve_all();
    assert_eq!(t.g.current(bears), bears);
    assert_eq!(t.obj_now(bears).controller, P0);
    // A token is exiled and doesn't come back.
    let mut t = main_phase(2);
    let alarm = t.hand(P0, "Raise the Alarm");
    mana(&mut t, P0, "CW");
    t.cast(P0, alarm).go();
    t.resolve_all();
    let soldier = t.named_on_battlefield("Soldier Token")[0];
    steal(&mut t, soldier, P1);
    both_worlds(&mut t, soldier);
    chapter(&mut t);
    chapter(&mut t);
    assert_eq!(on_field(&t, "Soldier Token"), 1);
    // The Saga left with chapter III on the stack.
    let mut t = main_phase(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let saga = both_worlds(&mut t, bears);
    chapter(&mut t);
    next_turn(&mut t);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    put(&mut t, saga, Zone::Graveyard(P0));
    t.resolve_all();
    let back = t.g.current(bears);
    assert_ne!(back, bears);
    assert_eq!(t.obj_now(back).controller, P1);
}

#[test]
fn the_promise_of_kahless_doesnt_return_a_card_of_the_merged_permanent_sacrificed() {
    cr!("731.3c");
    // Goblin Bushwhacker (a Goblin Warrior) with Gemrazer under it is sacrificed: neither of
    // its cards is an "other" one. Bramblewood Paragon (an Elf Warrior) returns.
    let mut t = main_phase(2);
    let goblin = t.battlefield(P0, "Goblin Bushwhacker");
    let gemrazer = t.hand(P0, "Gemrazer");
    mana(&mut t, P0, "CGG");
    let mutate = CastMethod::Keyword(KeywordKind::Mutate);
    t.cast(P0, gemrazer).method(mutate).target(goblin).go();
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.resolve_all();
    t.graveyard(P0, "Bramblewood Paragon");
    let promise = t.hand(P0, "The Promise of Kahless");
    mana(&mut t, P0, "CCCCB");
    t.g.turn.priority = Some(P0);
    t.answer_yes(P0, true).answer_choose(P0, &[goblin.into()]);
    t.cast(P0, promise).go();
    t.resolve_all();
    assert_eq!(on_field(&t, "Bramblewood Paragon"), 1);
    assert_eq!(on_field(&t, "Goblin Bushwhacker"), 0);
    assert!(t.in_graveyard(P0, "Goblin Bushwhacker") && t.in_graveyard(P0, "Gemrazer"));
}

#[test]
fn each_best_of_both_worlds_returns_its_own_borg() {
    cr!("701.72c", "607.5", "707.2", "400.7");
    // A Copy Enchantment that's a copy of the Saga; the original leaves.
    let mut t = main_phase(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let saga = both_worlds(&mut t, bears);
    t.answer_choose(P0, &[saga.into()]);
    t.answer_targets(P0, &[giant.into()]);
    t.enter(P0, "Copy Enchantment");
    t.resolve_all();
    assert_eq!(on_field(&t, BOTH), 2);
    put(&mut t, saga, Zone::Graveyard(P0));
    chapter(&mut t);
    chapter(&mut t);
    assert_eq!(
        (t.g.current(bears), t.obj_now(bears).controller),
        (bears, P0)
    );
    assert_ne!(t.g.current(giant), giant);
    assert_eq!(t.obj_now(t.g.current(giant)).controller, P1);
    // The Saga itself left and came back: it assimilates and returns the Giant only.
    let mut t = main_phase(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let saga = both_worlds(&mut t, bears);
    put(&mut t, saga, Zone::Exile);
    t.answer_targets(P0, &[giant.into()]);
    put(&mut t, saga, Zone::Battlefield);
    t.resolve_all();
    chapter(&mut t);
    chapter(&mut t);
    assert_eq!(
        (t.g.current(bears), t.obj_now(bears).controller),
        (bears, P0)
    );
    assert_eq!(t.obj_now(t.g.current(giant)).controller, P1);
    // A third player's, by the time of chapter III: the Borg goes back to its owner.
    let mut t = main_phase(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let saga = both_worlds(&mut t, bears);
    chapter(&mut t);
    steal(&mut t, saga, P2);
    t.advance_to(P2, Step::PrecombatMain);
    t.resolve_all();
    let back = t.g.current(bears);
    assert_ne!(back, bears);
    assert_eq!(t.obj_now(back).controller, P1);
}

#[test]
fn the_best_of_both_worlds_returns_each_card_of_a_merged_permanent() {
    cr!("701.72c", "731.3", "731.3c");
    let mut t = main_phase(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let gemrazer = t.hand(P1, "Gemrazer");
    t.set_step(P1, Step::PrecombatMain);
    mana(&mut t, P1, "CGG");
    let mutate = CastMethod::Keyword(KeywordKind::Mutate);
    t.cast(P1, gemrazer).method(mutate).target(bears).go();
    t.resolve_all();
    assert_eq!(
        (on_field(&t, "Gemrazer"), on_field(&t, "Grizzly Bears")),
        (1, 0)
    );
    t.advance_to(P0, Step::PrecombatMain);
    let merged = t.named_on_battlefield("Gemrazer")[0];
    both_worlds(&mut t, merged);
    chapter(&mut t);
    chapter(&mut t);
    for card in ["Gemrazer", "Grizzly Bears"] {
        let c = t.named_on_battlefield(card);
        assert_eq!(c.len(), 1, "{card}");
        assert_eq!(
            (t.obj_now(c[0]).controller, t.counters(c[0], P1P1)),
            (P1, 0)
        );
    }
}

// --- Borg Cube ------------------------------------------------------------------------

#[test]
fn borg_cubes_and_the_creatures_each_exiled() {
    cr!("607.2a", "607.5", "111.7", "608.2b");
    const CUBE: &str = "Borg Cube";
    let cube = |t: &mut TestGame, target: ObjectId| {
        t.answer_targets(P0, &[target.into()]);
        let cube = t.enter(P0, CUBE);
        t.resolve_all();
        assert!(!t.on_battlefield(target));
        cube
    };
    // Copy Artifact as a copy of the Cube has no card of the Cube's: it exiles the Wurm.
    let mut t = main_phase(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let first = cube(&mut t, giant);
    t.answer_choose(P0, &[first.into()]);
    t.answer_targets(P0, &[wurm.into()]);
    let copy = t.enter(P0, "Copy Artifact");
    t.resolve_all();
    assert_eq!(t.obj_now(copy).name(), CUBE);
    assert_eq!(
        (zone(&t, giant), zone(&t, wurm)),
        (Zone::Exile, Zone::Exile)
    );
    declare(&mut t, copy);
    t.resolve_all();
    assert_eq!(
        (zone(&t, giant), zone(&t, wurm)),
        (Zone::Exile, Zone::Battlefield)
    );
    // P0's own creature comes back under P0's control. An illegal target: the ability doesn't
    // resolve, though the Giant could be assimilated.
    let mut t = main_phase(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let first = cube(&mut t, giant);
    declare(&mut t, first);
    t.answer_targets(P0, &[wurm.into()]);
    t.settle();
    t.g.destroy(wurm, None);
    t.resolve_all();
    assert_eq!(zone(&t, giant), Zone::Exile);
    t.answer_targets(P0, &[]);
    declare(&mut t, first);
    t.resolve_all();
    let giant = t.g.current(giant);
    assert_eq!((t.obj_now(giant).controller, t.pt(giant)), (P0, (4, 4)));
    // A token exiled with it is no card: the next time it exiles another creature.
    let mut t = main_phase(2);
    let alarm = t.hand(P0, "Raise the Alarm");
    mana(&mut t, P0, "CW");
    t.cast(P0, alarm).go();
    t.resolve_all();
    let soldiers = t.named_on_battlefield("Soldier Token");
    let first = cube(&mut t, soldiers[0]);
    t.answer_targets(P0, &[soldiers[1].into()]);
    declare(&mut t, first);
    t.resolve_all();
    assert_eq!(on_field(&t, "Soldier Token"), 0);
}

// --- Scotty, Miracle Worker -----------------------------------------------------------

const SCOTTY: &str = "Scotty, Miracle Worker";

/// `card` in P0's graveyard with P0's Scotty and Grizzly Bears, and mana (`pool`).
fn scotty(card: &str, pool: &str) -> (TestGame, ObjectId, ObjectId) {
    let mut t = main_phase(2);
    t.battlefield(P0, SCOTTY);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let c = t.graveyard(P0, card);
    mana(&mut t, P0, pool);
    (t, c, bears)
}

#[test]
fn beam_me_up_with_unusual_costs() {
    cr!("702.196a", "118.6", "107.3a", "118.8", "400.3");
    // Ancestral Vision has no mana cost: neither has its beam me up cost, which can't be paid.
    let (mut t, c, _) = scotty("Ancestral Vision", "CCCUU");
    let r = t.cast(P0, c).method(BEAM).targets(&[P0.into()]).try_go();
    assert!(r.is_err());
    // Blaze ({X}{R}) with X = 3.
    let (mut t, c, _) = scotty("Blaze", "CCCR");
    t.cast(P0, c).method(BEAM).x(3).targets(&[P1.into()]).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    // Village Rites: a creature sacrificed and another one returned; Scotty is no choice for
    // the return.
    let (mut t, c, bears) = scotty("Village Rites", "B");
    t.cast(P0, c).method(BEAM).go();
    assert_eq!(zone(&t, bears), Zone::Hand(P0));
    assert_eq!(on_field(&t, SCOTTY), 0);
    // A creature P0 controls but doesn't own goes to its owner's hand.
    let mut t = main_phase(2);
    t.battlefield(P0, SCOTTY);
    let bears = t.battlefield(P1, "Grizzly Bears");
    steal(&mut t, bears, P0);
    let c = t.graveyard(P0, "Shock");
    mana(&mut t, P0, "R");
    t.cast(P0, c).method(BEAM).targets(&[P1.into()]).go();
    assert_eq!(zone(&t, bears), Zone::Hand(P1));
}

#[test]
fn beam_me_up_casts_a_face_of_a_modal_double_faced_card_thats_an_instant_or_sorcery() {
    cr!("702.196a", "712.8b", "712.8c");
    // Selfless Glyphweaver {2}{W} (a creature) // Deadly Vanity {5}{B}{B}{B} (a sorcery):
    // castable for the sorcery's mana cost only.
    let card = "Selfless Glyphweaver // Deadly Vanity";
    let (mut t, c, bears) = scotty(card, "CCCCCBBB");
    let spell = t.cast(P0, c).method(BEAM).go();
    assert_eq!(t.obj(spell).chars.name, "Deadly Vanity");
    assert_eq!(zone(&t, bears), Zone::Hand(P0));
    t.resolve_all();
    assert_eq!(zone(&t, c), Zone::Exile);
    let (mut t, c, _) = scotty(card, "CCW");
    assert!(t.cast(P0, c).method(BEAM).try_go().is_err());
    // Delver of Secrets // Insectile Aberration (a creature on both sides) isn't castable.
    let (mut t, c, _) = scotty("Delver of Secrets // Insectile Aberration", "U");
    assert!(t.cast(P0, c).method(BEAM).try_go().is_err());
}

#[test]
fn scotty_for_another_scotty_or_another_player_or_without_abilities() {
    cr!("702.196a", "702.196b", "109.5", "613.1f", "613.7", "614.6");
    let shock =
        |t: &mut TestGame, c: ObjectId| t.cast(P0, c).method(BEAM).targets(&[P1.into()]).try_go();
    // Each of two Scottys gives a beam me up for which only he can't be returned.
    let mut t = main_phase(2);
    t.battlefield(P0, "Mirror Gallery");
    let scottys = [SCOTTY; 2].map(|s| t.battlefield(P0, s));
    let c = t.graveyard(P0, "Shock");
    mana(&mut t, P0, "R");
    t.answer_choose(P0, &[scottys[0].into()]);
    assert!(shock(&mut t, c).is_ok());
    assert_eq!(on_field(&t, SCOTTY), 1);
    // P1's Scotty under P0's control.
    let mut t = main_phase(2);
    let s = t.battlefield(P1, SCOTTY);
    steal(&mut t, s, P0);
    t.battlefield(P0, "Grizzly Bears");
    let c = t.graveyard(P0, "Shock");
    mana(&mut t, P0, "R");
    assert!(shock(&mut t, c).is_ok());
    // Yixlid Jailer ("Cards in graveyards lose all abilities.", the later timestamp) and
    // Humility ("All creatures lose all abilities ...").
    for card in ["Yixlid Jailer", "Humility"] {
        let (mut t, c, _) = scotty("Shock", "R");
        t.battlefield(P1, card);
        assert!(shock(&mut t, c).is_err(), "{card}");
    }
    // Remand: "... put it into its owner's hand instead of into that player's graveyard":
    // the spell is exiled instead.
    let (mut t, c, _) = scotty("Shock", "R");
    let spell = shock(&mut t, c).unwrap();
    let remand = t.hand(P1, "Remand");
    mana(&mut t, P1, "CU");
    t.g.turn.priority = Some(P1);
    t.cast(P1, remand).target(spell).go();
    t.resolve_all();
    assert_eq!((zone(&t, c), t.life(P1)), (Zone::Exile, 20));
}

// --- The Caretaker --------------------------------------------------------------------

const CARETAKER: &str = "The Caretaker";

/// P0 has faced a dilemma, and `top` (first card on top) is on P1's library: the zones of
/// these cards once the abilities of P0's Caretakers have resolved, P1 being their target
/// and P0 casting what it can (a spell's target being the creature named `target`).
fn caretaker(
    n: usize,
    top: &[&str],
    target: Option<&str>,
    setup: impl Fn(&mut TestGame),
) -> (TestGame, Vec<Zone>) {
    let mut t = main_phase(n);
    t.battlefield(P0, CARETAKER);
    let v: Vec<_> = top.iter().rev().map(|c| t.library_top(P1, c)).collect();
    setup(&mut t);
    let charm = t.hand(P0, "Boros Charm");
    mana(&mut t, P0, "RW");
    t.cast(P0, charm).modes(&[0]).targets(&[P1.into()]).go();
    t.resolve_all();
    for _ in 0..on_field(&t, CARETAKER) {
        t.answer_targets(P0, &[P1.into()]);
        t.answer_yes(P0, true);
    }
    if let Some(name) = target {
        let c = t.named_on_battlefield(name)[0];
        t.answer_targets(P0, &[c.into()]);
    }
    t.advance_to(P0, Step::End);
    t.settle();
    t.resolve_all();
    let zones = v.iter().rev().map(|c| zone(&t, *c)).collect();
    (t, zones)
}

#[test]
fn the_caretaker_exiles_down_to_a_nonland_card() {
    cr!("701.13a", "716.4", "712.6a", "118.8", "608.2g");
    use Zone::{Battlefield, Exile};
    let none = |_: &mut TestGame| {};
    // Land cards on the way: one with an Adventure, a double-faced one. Then a creature card
    // whose other face is a land.
    let (_, z) = caretaker(
        2,
        &[LINDBLUM, "Forest", "Grizzly Bears", "Shock"],
        None,
        none,
    );
    assert_eq!(z, [Exile, Exile, Battlefield, Zone::Library(P1)]);
    let pathway = "Branchloft Pathway // Boulderloft Pathway";
    let (_, z) = caretaker(
        2,
        &[pathway, "Kazandu Mammoth // Kazandu Valley"],
        None,
        none,
    );
    assert_eq!(z, [Exile, Battlefield]);
    // Only land cards: the whole library, and nothing to cast.
    let lands = |t: &mut TestGame| {
        t.g.players[P1.idx()].library.clear();
        t.library_top(P1, "Forest");
        t.library_top(P1, "Island");
    };
    let (t, _) = caretaker(2, &[], None, lands);
    assert_eq!((t.library_size(P1), on_field(&t, "Forest")), (0, 0));
    assert!(!t.has_lost(P1));
    // Counterspell has no target. Bone Splinters ("As an additional cost to cast this spell,
    // sacrifice a creature.") takes P0's only creature, The Caretaker.
    let (_, z) = caretaker(2, &["Counterspell"], None, none);
    assert_eq!(z, [Exile]);
    let (t, z) = caretaker(2, &["Bone Splinters"], Some("Hill Giant"), |t| {
        t.battlefield(P1, "Hill Giant");
    });
    assert_eq!(z, [Zone::Graveyard(P1)]);
    assert_eq!(
        (on_field(&t, CARETAKER), on_field(&t, "Hill Giant")),
        (0, 0)
    );
}

#[test]
fn two_caretakers_and_a_third_player() {
    cr!("603.2b", "115.1d");
    // Each of two Caretakers exiles its own nonland card.
    let (t, z) = caretaker(2, &["Hill Giant", "Craw Wurm", "Shock"], None, |t| {
        t.battlefield(P0, "Mirror Gallery");
        t.battlefield(P0, CARETAKER);
    });
    assert_eq!(z[..2], [Zone::Battlefield, Zone::Battlefield]);
    assert_eq!(z[2], Zone::Library(P1));
    let giant = t.named_on_battlefield("Hill Giant")[0];
    assert_eq!(
        (t.obj_now(giant).controller, t.obj_now(giant).owner),
        (P0, P1)
    );
    // "Target opponent": P1 of two.
    let sizes = [P1, P2].map(|p| TestGame::new(3).library_size(p));
    let (t, z) = caretaker(3, &["Hill Giant"], None, |_| {});
    assert_eq!(z, [Zone::Battlefield]);
    assert_eq!([P1, P2].map(|p| t.library_size(p)), sizes);
}

// --- Captain Benjamin Sisko -----------------------------------------------------------

const SISKO: &str = "Captain Benjamin Sisko";

/// Sisko's last ability, with `officers` Officers (Sisko one of them) and `top` as the top
/// cards of the library (first card on top); P0 casts those of `pick` that are offered.
fn sisko(
    officers: usize,
    top: [&str; 5],
    pick: &[usize],
    before: impl Fn(&mut TestGame, ObjectId),
) -> (TestGame, Vec<ObjectId>) {
    let mut t = main_phase(2);
    let sisko = t.battlefield(P0, SISKO);
    for _ in 1..officers {
        t.battlefield(P0, "Tactical Officer");
    }
    let mut cards: Vec<_> = top.iter().rev().map(|c| t.library_top(P0, c)).collect();
    cards.reverse();
    mana(&mut t, P0, "CCWUBRG");
    let picked: Vec<Entity> = pick.iter().map(|i| cards[*i].into()).collect();
    t.answer_choose_moved(P0, &picked);
    t.activate(P0, sisko, 0, &[]).unwrap();
    before(&mut t, sisko);
    t.resolve();
    (t, cards)
}

#[test]
fn sisko_judges_the_spells_and_counts_the_officers_once() {
    cr!("601.3e", "709.3a", "716.3a", "118.6a", "202.3a", "608.2h");
    let none = |_: &mut TestGame, _: ObjectId| {};
    let on_stack = |t: &TestGame| -> Vec<String> {
        let names = t.g.stack.iter().map(|s| t.g.obj(*s).name().to_string());
        names.collect()
    };
    let rest = |first: &'static str| [first, "Divination", "Forest", "Craw Wurm", "Hill Giant"];
    // Fire // Ice and Bonecrusher Giant // Stomp: a spell of mana value 2.
    for (card, officers, cast) in [
        ("Fire // Ice", 2, true),
        ("Fire // Ice", 1, false),
        ("Bonecrusher Giant // Stomp", 2, true),
        ("Bonecrusher Giant // Stomp", 1, false),
        // Mage Siege's mana value is 3, whatever the land card's.
        (LINDBLUM, 3, true),
        (LINDBLUM, 2, false),
        // No mana cost: mana value 0.
        ("Ancestral Vision", 1, true),
        ("Blaze", 1, true),
    ] {
        let (t, c) = sisko(officers, rest(card), &[0], none);
        assert_eq!(
            on_stack(&t).len(),
            usize::from(cast),
            "{card} with {officers}"
        );
        assert_eq!(
            zone(&t, c[0]) == Zone::Exile,
            !cast,
            "{card} with {officers}"
        );
    }
    let (t, _) = sisko(2, rest("Bonecrusher Giant // Stomp"), &[0], none);
    assert_eq!(on_stack(&t), ["Stomp"]);
    // Village Rites takes one of the two Officers: a Grizzly Bears (mana value 2) can still be
    // cast after it.
    let cards = [
        "Village Rites",
        "Grizzly Bears",
        "Forest",
        "Forest",
        "Forest",
    ];
    let (t, _) = sisko(2, cards, &[0, 1], none);
    let mut spells = on_stack(&t);
    spells.sort();
    assert_eq!(spells, ["Grizzly Bears", "Village Rites"]);
    let officers = on_field(&t, SISKO) + on_field(&t, "Tactical Officer");
    assert_eq!(officers, 1);
    // Sisko gone before it resolves: one Officer fewer, so no Grizzly Bears.
    let cards = ["Memnite", "Grizzly Bears", "Forest", "Forest", "Forest"];
    for (pick, cast) in [(0, true), (1, false)] {
        let (t, c) = sisko(2, cards, &[pick], |t, sisko| {
            put(t, sisko, Zone::Graveyard(P0));
        });
        assert_eq!(on_stack(&t).len(), usize::from(cast), "{pick}");
        assert_eq!(zone(&t, c[pick]) == Zone::Exile, !cast, "{pick}");
    }
}

#[test]
fn sisko_counts_your_dilemmas_faced_before_he_was_there() {
    cr!("700.17", "700.2", "603.2b");
    // Boros Charm, then an ability of Umezawa's Jitte ("Choose one —"), then Sisko.
    let mut t = main_phase(2);
    let charm = t.hand(P0, "Boros Charm");
    mana(&mut t, P0, "RW");
    t.cast(P0, charm).modes(&[0]).targets(&[P1.into()]).go();
    t.resolve_all();
    let jitte = t.battlefield(P0, "Umezawa's Jitte");
    t.g.objects[jitte.0 as usize]
        .counters
        .insert("charge".into(), 1);
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![2]));
    t.activate(P0, jitte, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (22, 16));
    // A dilemma P1 faces isn't one of yours.
    let theirs = t.hand(P1, "Boros Charm");
    mana(&mut t, P1, "RW");
    t.cast(P1, theirs).modes(&[0]).targets(&[P0.into()]).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 18);
    t.battlefield(P0, SISKO);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(on_field(&t, "Officer Token"), 2);
}

// --- The Beacon of Kahless and Starfleet Academy --------------------------------------

#[test]
fn mana_of_one_chosen_color_for_opponents_attacked_or_creature_types() {
    cr!("605.1a", "106.4", "601.2g", "702.73a");
    const BEACON: &str = "The Beacon of Kahless";
    // No opponent attacked: it can be activated and adds nothing.
    let mut t = main_phase(3);
    let beacon = t.battlefield(P0, BEACON);
    t.activate(P0, beacon, 1, &[]).unwrap();
    assert!(t.obj_now(beacon).tapped);
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0);
    // Two opponents attacked: Blood Knight ({R}{R}) can be paid for with it, not Lightning
    // Helix ({R}{W}).
    for (card, paid) in [("Blood Knight", true), ("Lightning Helix", false)] {
        let mut t = main_phase(3);
        let beacon = t.battlefield(P0, BEACON);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        t.attack(&[(bears, P1.into()), (giant, P2.into())], &[]);
        t.advance_to(P0, Step::PostcombatMain);
        let c = t.hand(P0, card);
        let targets: &[Entity] = if paid { &[] } else { &[P1.into()] };
        assert_eq!(
            t.cast(P0, c).targets(targets).try_go().is_ok(),
            paid,
            "{card}"
        );
        assert_eq!(t.obj_now(beacon).tapped, paid);
    }
    // Starfleet Academy with only a changeling, which is a Borg: no mana.
    let mut t = main_phase(2);
    let academy = t.battlefield(P0, "Starfleet Academy");
    t.battlefield(P0, "Woodland Changeling");
    mana(&mut t, P0, "CCCCC");
    t.activate(P0, academy, 1, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::C), 0);
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0);
}

#[test]
fn the_beacon_doesnt_count_an_opponent_only_attacked_by_a_creature_that_entered_attacking() {
    cr!("508.6", "508.4");
    // Ilharg, the Raze-Boar attacks P1 and puts a Craw Wurm onto the battlefield attacking P2.
    let mut t = main_phase(3);
    let beacon = t.battlefield(P0, "The Beacon of Kahless");
    let ilharg = t.battlefield(P0, "Ilharg, the Raze-Boar");
    let wurm = t.hand(P0, "Craw Wurm");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[wurm.into()]);
    t.answer_choose(P0, &[P2.into()]);
    t.attack(&[(ilharg, P1.into())], &[]);
    assert_eq!((t.life(P1), t.life(P2)), (14, 14));
    t.advance_to(P0, Step::PostcombatMain);
    t.activate(P0, beacon, 1, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 1);
}

/// "... for each opponent you attacked this turn", "... equal to the number of opponents you
/// attacked this turn" on other cards, one of them older than the battlefront abilities: an
/// opponent who left the game since counts too.
#[test]
fn own_the_day_and_militant_angel_count_an_opponent_who_lost_after_being_attacked() {
    cr!("508.6", "800.4a", "601.2f");
    ruling!(
        "Own the Day",
        "if you attack three opponents and one of them loses the game as a result, then you cast Own the Day during your second main phase, it will cost {3} less to cast."
    );
    let mut t = main_phase(4);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.players[P1.idx()].life = 3;
    t.attack(
        &[(wurm, P1.into()), (giant, P2.into()), (bears, P3.into())],
        &[],
    );
    assert!(t.has_lost(P1));
    t.advance_to(P0, Step::PostcombatMain);
    // Own the Day costs {4}{R}{R}.
    let day = t.hand(P0, "Own the Day");
    mana(&mut t, P0, "RR");
    assert!(t.cast(P0, day).try_go().is_err());
    mana(&mut t, P0, "C");
    t.cast(P0, day).go();
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0);
    assert!(!t.obj_now(wurm).tapped);
    t.enter(P0, "Militant Angel");
    t.resolve_all();
    assert_eq!(on_field(&t, "Knight Token"), 3);
}
