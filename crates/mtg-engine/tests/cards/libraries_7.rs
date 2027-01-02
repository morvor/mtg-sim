//! cards7-libraries: libraries, casting and permissions (`oracle/patterns/libraries_7.rs`),
//! each card played.

use super::structure_seed_common::{declare, supported};
use mtg_engine::cases;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::plot::plotted_turn;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::zones::{can_see_in_library, may_look};
use mtg_engine::*;

const P1P1: &str = "+1/+1";

pub fn rich(t: &mut TestGame, p: PlayerId) {
    for l in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        t.lands(p, l, 3);
    }
}

/// Casts `name` from `p`'s hand with plenty of mana, leaving it on the stack.
pub fn casts(t: &mut TestGame, p: PlayerId, name: &str, target: Option<Entity>) -> ObjectId {
    rich(t, p);
    let c = t.hand(p, name);
    let mut cast = t.cast(p, c);
    if let Some(e) = target {
        cast = cast.target(e);
    }
    cast.go()
}

/// Puts a card `p` owns outside the game.
pub fn outside(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    t.custom(p, (*card(name)).clone(), Zone::Outside(p))
}

/// How many times `p` shuffled their library this turn.
pub fn shuffles(t: &TestGame, p: PlayerId) -> usize {
    t.g.turn_events
        .iter()
        .filter(|e| matches!(e, Event::Shuffled { player } if *player == p))
        .count()
}

/// The cards with this name in a zone.
pub fn find_all(t: &TestGame, name: &str, zone: Zone) -> Vec<ObjectId> {
    t.g.objects
        .iter()
        .filter(|o| o.zone == zone && o.next.is_none())
        .filter(|o| o.card.as_ref().is_some_and(|c| c.name == name))
        .map(|o| o.id)
        .collect()
}

pub fn activate(t: &mut TestGame, p: PlayerId, source: ObjectId, targets: &[Entity]) -> bool {
    let ok = t.activate(p, source, 0, targets).is_ok();
    t.clear_answers();
    ok
}

/// How many decisions `p` was asked that `f` picks out.
pub fn asked(t: &TestGame, p: PlayerId, f: impl Fn(&Decision) -> bool) -> usize {
    t.asked().iter().filter(|(q, d)| *q == p && f(d)).count()
}

// --- Case of the Lost Witness ---------------------------------------------------------

#[test]
fn case_of_the_lost_witness_shuffles_four_fblthps_in_and_draws() {
    cr!("701.24a", "121.1");
    supported("Case of the Lost Witness");
    let mut t = TestGame::new(2);
    let before = t.library_size(P0);
    t.enter(P0, "Case of the Lost Witness");
    t.resolve_all();
    assert_eq!(t.library_size(P0), before + 3, "four in, one drawn");
    assert_eq!(t.hand_size(P0), 1);
    let named = |z| find_all(&t, "Fblthp, the Lost", z).len();
    assert_eq!(named(Zone::Library(P0)) + named(Zone::Hand(P0)), 4);
}

#[test]
fn case_of_the_lost_witness_solved_plays_from_the_top_of_your_library() {
    cr!("720.3a", "720.3b", "720.3c", "305.1", "601.3");
    release_note!("Case of the Lost Witness", "bacd099a");
    release_note!("Case of the Lost Witness", "097857ed");
    let mut t = TestGame::new(2);
    let case = t.battlefield(P0, "Case of the Lost Witness");
    let top = t.library_top(P0, "Grizzly Bears");
    assert!(!can_see_in_library(&t.g, P0, top), "not solved");
    // A Homunculus that isn't legendary doesn't solve it.
    t.battlefield(P0, "Doorkeeper");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!cases::is_solved(&t.g, case));
    let fblthp = t.battlefield(P0, "Fblthp, the Lost");
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(cases::is_solved(&t.g, case));
    // It stays solved without the Homunculus.
    t.g.move_object(fblthp, Zone::Exile, MoveCause::Effect, None);
    t.settle();
    assert!(cases::is_solved(&t.g, case));
    // Any time, even on another player's turn; that player can't look.
    t.advance_to(P1, Step::Draw);
    let top = t.library_top(P0, "Forest");
    assert!(can_see_in_library(&t.g, P0, top));
    assert!(!can_see_in_library(&t.g, P1, top));
    // The timing rules apply: no land on another player's turn, or with a spell on the
    // stack.
    assert!(t.play_land(P0, top).is_err());
    t.advance_to(P0, Step::PrecombatMain);
    rich(&mut t, P0);
    let forest = t.library_top(P0, "Forest");
    let bolt = casts(&mut t, P0, "Lightning Bolt", Some(P1.into()));
    assert!(t.play_land(P0, forest).is_err());
    t.resolve_all();
    assert!(t.zone(bolt) != Zone::Stack);
    t.play_land(P0, forest).unwrap();
    assert!(t.on_battlefield(forest));
    // Spells, for their costs.
    let bears = t.library_top(P0, "Grizzly Bears");
    let untapped = |t: &TestGame| {
        t.g.permanents()
            .filter(|o| o.controller == P0 && o.is(types::CardType::Land) && !o.tapped)
            .count()
    };
    let lands = untapped(&t);
    t.cast(P0, bears).go();
    assert_eq!(untapped(&t), lands - 2, "its cost is paid");
    t.resolve_all();
    assert!(t.on_battlefield(bears));
    let mut t = TestGame::new(2);
    let bears = t.library_top(P0, "Grizzly Bears");
    t.battlefield(P0, "Case of the Lost Witness");
    rich(&mut t, P0);
    assert!(t.cast(P0, bears).try_go().is_err(), "not solved");
}

// --- Daniels, Temporal Agent ----------------------------------------------------------

#[test]
fn daniels_returns_a_creature_card_and_goes_to_the_bottom_for_life() {
    cr!("602.1a", "118.3", "113.6m");
    supported("Daniels, Temporal Agent");
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P0, "Grizzly Bears");
    let ring = t.graveyard(P0, "Sol Ring");
    t.answer_targets(P0, &[bears.into()]);
    let daniels = t.enter(P0, "Daniels, Temporal Agent");
    t.resolve_all();
    assert!(t.in_hand(P0, "Grizzly Bears"));
    assert!(!t.in_hand(P0, "Sol Ring"));
    assert_eq!(t.zone(ring), Zone::Graveyard(P0));
    // Its second ability doesn't function on the battlefield, only from the graveyard.
    t.lands(P0, "Swamp", 2);
    assert!(!activate(&mut t, P0, daniels, &[]));
    let mut t = TestGame::new(2);
    let daniels = t.graveyard(P0, "Daniels, Temporal Agent");
    assert!(!activate(&mut t, P0, daniels, &[]), "no mana");
    t.lands(P0, "Swamp", 2);
    assert!(activate(&mut t, P0, daniels, &[]));
    // Putting it on the bottom is a cost.
    assert_eq!(t.life(P0), 20);
    let library = &t.g.player(P0).library;
    assert_eq!(library[0], t.g.current(daniels), "the bottom card");
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
}

#[test]
fn another_players_daniels_isnt_yours_to_bury() {
    cr!("602.2");
    let mut t = TestGame::new(2);
    let daniels = t.graveyard(P1, "Daniels, Temporal Agent");
    t.lands(P0, "Swamp", 2);
    assert!(!activate(&mut t, P0, daniels, &[]));
}

// --- Niv-Mizzet, Ghost Counsel --------------------------------------------------------

#[test]
fn niv_mizzet_ghost_counsel_pays_the_life_gained_to_draw_as_many() {
    cr!("118.12", "119.4", "119.9");
    supported("Niv-Mizzet, Ghost Counsel");
    let mut t = TestGame::new(3);
    let niv = t.battlefield(P0, "Niv-Mizzet, Ghost Counsel");
    assert!(t.obj_now(niv).has_keyword(KeywordKind::Flying));
    // {T}: each opponent loses 1 life and you gain 1 life; then pay 1 and draw one.
    t.answer_yes(P0, true);
    t.activate(P0, niv, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 19, 19]);
    assert_eq!(t.hand_size(P0), 1);
    // Gaining 3: that much is 3. Declining draws nothing.
    t.answer_yes(P0, true);
    t.enter(P0, "Arashin Cleric");
    t.resolve_all();
    assert_eq!((t.life(P0), t.hand_size(P0)), (20, 4));
    t.answer_yes(P0, false);
    t.enter(P0, "Arashin Cleric");
    t.resolve_all();
    assert_eq!((t.life(P0), t.hand_size(P0)), (23, 4));
    // An opponent gaining life is nothing to it.
    t.enter(P1, "Arashin Cleric");
    t.resolve_all();
    assert_eq!((t.life(P0), t.hand_size(P0)), (23, 4));
}

#[test]
fn niv_mizzet_ghost_counsel_triggers_once_for_each_lifelinker() {
    cr!("702.15e", "119.9");
    ruling!(
        "Niv-Mizzet, Ghost Counsel",
        "Niv-Mizzet's triggered ability will trigger once for each of those creatures."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Niv-Mizzet, Ghost Counsel");
    let hawk = t.battlefield(P0, "Healer's Hawk");
    let child = t.battlefield(P0, "Child of Night");
    // Pay for one of the two (2 or 1 life), not for the other.
    t.answer_yes(P0, true);
    t.answer_yes(P0, false);
    declare(&mut t, &[(hawk, P1.into()), (child, P1.into())]);
    t.advance_to_step(Step::CombatDamage);
    t.settle();
    assert_eq!(t.life(P0), 23);
    assert_eq!(t.stack_len(), 2);
    let before = t.hand_size(P0) as i32;
    t.resolve_all();
    let drawn = t.hand_size(P0) as i32 - before;
    assert!(drawn == 1 || drawn == 2, "{drawn}");
    assert_eq!(t.life(P0), 23 - drawn, "as many cards as life paid");
}

#[test]
fn niv_mizzet_ghost_counsel_cant_pay_life_you_dont_have() {
    cr!("119.4", "118.3");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Niv-Mizzet, Ghost Counsel");
    t.enter(P0, "Arashin Cleric");
    t.settle();
    t.resolve(); // the Cleric's ability: Niv-Mizzet's is on the stack now
    t.g.players[0].life = 2;
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!((t.life(P0), t.hand_size(P0)), (2, 0));
}

// --- Shai-Hulud -----------------------------------------------------------------------

#[test]
fn shai_hulud_finds_a_land_for_each_player_who_lost_something() {
    cr!("701.8a", "701.23h", "701.24a", "608.2f", "608.2h");
    interp!("for-each-player-who-lost-something-one-search");
    supported("Shai-Hulud");
    let mut t = TestGame::new(4);
    // P0 and P1 lose two each, P2 one, P3 (whose permanent is indestructible) none.
    let mine = [
        t.battlefield(P0, "Sol Ring"),
        t.battlefield(P0, "Rest in Peace"),
    ];
    t.battlefield(P1, "Sol Ring");
    t.battlefield(P1, "Ornithopter");
    // Controlled by P2, owned by P1.
    let stolen = t.battlefield(P1, "Sol Ring");
    t.g.objects[stolen.0 as usize].base_controller = P2;
    t.g.dirty = true;
    t.g.recompute();
    let safe = t.battlefield(P3, "Darksteel Ingot");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let wanted = [
        t.library_top(P0, "Forest"),
        t.library_top(P0, "Conduit Pylons"),
        t.library_top(P0, "Desert of the True"),
    ];
    let extra = t.library_top(P0, "Plains");
    t.library_top(P0, "Steam Vents");
    t.answer_choose_moved(P0, &wanted.map(Entity::Object));
    let worm = t.enter(P0, "Shai-Hulud");
    t.settle();
    let shuffled = shuffles(&t, P0);
    t.resolve();
    assert_eq!(shuffles(&t, P0), shuffled + 1, "one search, one shuffle");
    assert!(mine.iter().all(|o| !t.on_battlefield(*o)));
    assert!(t.on_battlefield(safe) && t.on_battlefield(bears) && t.on_battlefield(worm));
    for l in wanted {
        assert!(t.on_battlefield(l), "{}", t.dump_log());
        assert!(t.obj_now(l).tapped);
        assert_eq!(t.obj_now(l).controller, P0);
    }
    assert_eq!(
        t.zone(extra),
        Zone::Library(P0),
        "three players, three cards"
    );
    assert!(t.obj_now(worm).has_keyword(KeywordKind::Trample));
    assert!(t.obj_now(worm).has_keyword(KeywordKind::Indestructible));
}

#[test]
fn shai_hulud_finds_nothing_when_nothing_was_destroyed() {
    cr!("702.12b", "609.3", "701.24a");
    interp!("for-each-player-who-lost-something-one-search");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Darksteel Ingot");
    let forest = t.library_top(P0, "Forest");
    t.enter(P0, "Shai-Hulud");
    t.settle();
    let shuffled = shuffles(&t, P0);
    t.resolve_all();
    assert_eq!(shuffles(&t, P0), shuffled + 1, "then shuffle");
    assert!(matches!(t.zone(forest), Zone::Library(_)));
    assert!(t.named_on_battlefield("Forest").is_empty());
}

#[test]
fn shai_hulud_doesnt_search_when_nothing_was_destroyed() {
    cr!("608.2c", "701.23h", "701.24a");
    interp!("for-each-player-who-lost-something-one-search");
    // Ob Nixilis, Unshackled: "Whenever an opponent searches their library, that player
    // sacrifices a creature of their choice and loses 10 life."
    for (theirs, life) in [("Darksteel Ingot", 20), ("Sol Ring", 10)] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, theirs);
        t.battlefield(P1, "Ob Nixilis, Unshackled");
        t.enter(P0, "Shai-Hulud");
        t.settle();
        let shuffled = shuffles(&t, P0);
        t.resolve_all();
        assert_eq!(shuffles(&t, P0), shuffled + 1, "then shuffle");
        assert_eq!(t.life(P0), life, "{theirs}");
    }
}

// --- Unification ----------------------------------------------------------------------

#[test]
fn unification_chapter_one_draws_for_the_owner_then_shuffles_the_creature_in() {
    cr!("715.2b", "701.24a", "608.2c");
    supported("Unification");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let before = t.library_size(P1);
    let shuffled = shuffles(&t, P1);
    t.answer_targets(P0, &[bears.into()]);
    t.enter(P0, "Unification");
    t.resolve_all();
    assert_eq!(shuffles(&t, P1), shuffled + 1);
    assert_eq!(t.hand_size(P1), 2);
    assert_eq!(t.hand_size(P0), 0);
    assert_eq!(t.library_size(P1), before - 2 + 1);
    assert_eq!(t.zone(bears), Zone::Library(P1));
    assert!(
        !t.in_hand(P1, "Grizzly Bears"),
        "drawn before it's shuffled in"
    );
}

#[test]
fn unification_chapter_one_looks_at_the_owner_not_the_controller() {
    cr!("108.3", "400.3");
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.objects[bears.0 as usize].base_controller = P2;
    t.g.dirty = true;
    t.g.recompute();
    t.answer_targets(P0, &[bears.into()]);
    t.enter(P0, "Unification");
    t.resolve_all();
    assert_eq!([P1, P2].map(|p| t.hand_size(p)), [2, 0]);
    assert_eq!(t.zone(bears), Zone::Library(P1));
}

#[test]
fn unification_without_a_target_draws_nothing() {
    cr!("115.6", "608.2b");
    ruling!(
        "Unification",
        "If you don't choose a target for the first chapter ability, that ability will have no effect. No one will draw any cards."
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[]);
    t.enter(P0, "Unification");
    t.resolve_all();
    assert_eq!([P0, P1].map(|p| t.hand_size(p)), [0, 0]);
    assert!(t.on_battlefield(bears));
}

#[test]
fn unification_chapter_two_puts_a_spacecraft_and_chapter_three_draws() {
    cr!("715.2b", "715.4", "110.2a");
    let play = |from_hand: bool| {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.answer_targets(P0, &[]);
        let saga = t.enter(P0, "Unification");
        t.resolve_all();
        let frigate = if from_hand {
            t.hand(P0, "Lumen-Class Frigate")
        } else {
            t.graveyard(P0, "Lumen-Class Frigate")
        };
        let bears = t.hand(P0, "Grizzly Bears");
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[frigate.into()]);
        t.resolve_all();
        assert!(t.on_battlefield(frigate), "{}", t.dump_log());
        assert_eq!(t.zone(bears), Zone::Hand(P0));
        t.clear_answers();
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        let before = [P0, P1].map(|p| t.hand_size(p));
        t.answer_targets(P0, &[P1.into()]);
        t.resolve_all();
        let after = [P0, P1].map(|p| t.hand_size(p));
        assert_eq!([after[0] - before[0], after[1] - before[1]], [2, 2]);
        assert!(!t.on_battlefield(saga));
    };
    play(true);
    play(false);
}

// --- Starfleet Communicator -----------------------------------------------------------

#[test]
fn starfleet_communicator_is_copied_as_its_cast() {
    cr!("707.10", "707.10f", "608.3f");
    supported("Starfleet Communicator");
    let mut t = TestGame::new(2);
    casts(&mut t, P0, "Starfleet Communicator", None);
    t.resolve_all();
    let all = t.named_on_battlefield("Starfleet Communicator");
    assert_eq!(all.len(), 2);
    assert_eq!(all.iter().filter(|o| t.g.obj(**o).is_token()).count(), 1);
    // One put onto the battlefield without being cast isn't copied.
    t.enter(P0, "Starfleet Communicator");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Starfleet Communicator").len(), 3);
}

/// Three creatures of P0's, the first two with a Communicator each, attacking with the
/// first; three lands in hand.
fn communicators(t: &mut TestGame) -> ([ObjectId; 3], [ObjectId; 2]) {
    let c = [
        t.battlefield(P0, "Grizzly Bears"),
        t.battlefield(P0, "Hill Giant"),
        t.battlefield(P0, "Glory Seeker"),
    ];
    let e = [
        t.battlefield(P0, "Starfleet Communicator"),
        t.battlefield(P0, "Starfleet Communicator"),
    ];
    t.lands(P0, "Forest", 6);
    for i in 0..2 {
        assert!(activate(t, P0, e[i], &[c[i].into()]));
        t.resolve_all();
    }
    (c, e)
}

#[test]
fn starfleet_communicators_x_is_the_other_creatures_with_one() {
    cr!("608.2h", "702.6a", "107.3i");
    let mut t = TestGame::new(2);
    let (c, _) = communicators(&mut t);
    let extra = t.battlefield(P0, "Starfleet Communicator");
    // Two on the same other creature count once; the attacker's own doesn't count.
    assert!(activate(&mut t, P0, extra, &[c[1].into()]));
    t.resolve_all();
    let lands = [t.hand(P0, "Plains"), t.hand(P0, "Island")];
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[lands[1].into()]);
    declare(&mut t, &[(c[0], P1.into())]);
    t.advance_to_step(Step::DeclareAttackers);
    let before = t.hand_size(P0);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    let up_to = t.asked().into_iter().rev().find_map(|(p, d)| match d {
        Decision::ChooseEntities { max, .. } if p == P0 => Some(max),
        _ => None,
    });
    assert_eq!(up_to, Some(1), "up to X");
    assert!(t.on_battlefield(lands[1]) && !t.on_battlefield(lands[0]));
    assert!(t.obj_now(lands[1]).tapped);
    assert_eq!(t.hand_size(P0), before + 1 - 1);
}

#[test]
fn starfleet_communicators_x_is_worked_out_as_the_ability_resolves() {
    cr!("608.2h");
    ruling!(
        "Starfleet Communicator",
        "The value of X in the granted ability is calculated only once, as the ability resolves."
    );
    let mut t = TestGame::new(2);
    let (c, e) = communicators(&mut t);
    let land = t.hand(P0, "Plains");
    declare(&mut t, &[(c[0], P1.into())]);
    t.advance_to_step(Step::DeclareAttackers);
    t.settle();
    // Another one is attached to the third creature with the ability on the stack: X is 2.
    let late = t.battlefield(P0, "Starfleet Communicator");
    t.g.objects[late.0 as usize].attached_to = Some(c[2].into());
    t.g.dirty = true;
    t.g.recompute();
    let before = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[land.into()]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), before + 2 - 1);
    assert!(t.on_battlefield(land));
    // With no other Communicator there, X is 0.
    let mut t = TestGame::new(2);
    let (c, _) = communicators(&mut t);
    let land = t.hand(P0, "Plains");
    declare(&mut t, &[(c[0], P1.into())]);
    t.advance_to_step(Step::DeclareAttackers);
    t.settle();
    casts(&mut t, P1, "Lightning Bolt", Some(c[1].into()));
    let before = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[land.into()]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), before);
    assert!(!t.on_battlefield(land));
    let _ = e;
}

// --- The Holodeck ---------------------------------------------------------------------

#[test]
fn the_holodeck_plays_one_permanent_card_from_outside_the_game_or_your_graveyard() {
    cr!("400.11", "400.11b", "601.3", "110.4a");
    ruling!(
        "The Holodeck",
        "In a tournament event, a card you play from outside the game must come from your sideboard."
    );
    ruling!(
        "The Holodeck",
        "You pay all costs and follow all timing rules for cards played this way."
    );
    supported("The Holodeck");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Holodeck");
    let bears = outside(&mut t, P0, "Grizzly Bears");
    let giant = t.graveyard(P0, "Hill Giant");
    let bolt = outside(&mut t, P0, "Lightning Bolt");
    let theirs = outside(&mut t, P1, "Glory Seeker");
    let buried = t.graveyard(P1, "Glory Seeker");
    assert!(t.cast(P0, bears).try_go().is_err(), "its cost must be paid");
    rich(&mut t, P0);
    t.clear_answers();
    // Not a permanent card; not yours.
    assert!(t.cast(P0, bolt).target(P1).try_go().is_err());
    t.clear_answers();
    assert!(t.cast(P0, theirs).try_go().is_err());
    assert!(t.cast(P0, buried).try_go().is_err());
    // Another player's Holodeck gives you nothing.
    assert!(t.cast(P1, theirs).try_go().is_err());
    t.cast(P0, bears).go();
    t.resolve_all();
    assert!(t.on_battlefield(bears));
    // Once: the graveyard is the same permission.
    assert!(t.cast(P0, giant).try_go().is_err());
    t.advance_to(P1, Step::PrecombatMain);
    assert!(t.cast(P0, giant).try_go().is_err(), "not your turn");
    t.advance_to(P0, Step::PrecombatMain);
    t.cast(P0, giant).go();
    t.resolve_all();
    assert!(t.on_battlefield(giant));
}

#[test]
fn the_holodeck_plays_lands_and_keeps_to_your_turns_and_timing() {
    cr!("305.1", "305.2", "117.1a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Holodeck");
    let forest = outside(&mut t, P0, "Forest");
    let wolf = outside(&mut t, P0, "Briarpack Alpha"); // flash
    rich(&mut t, P0);
    t.set_step(P0, Step::Upkeep);
    assert!(t.play_land(P0, forest).is_err(), "only in a main phase");
    t.set_step(P0, Step::PrecombatMain);
    t.play_land(P0, forest).unwrap();
    assert!(t.on_battlefield(forest));
    // That was the use of this turn, and the land play.
    assert!(t.cast(P0, wolf).try_go().is_err());
    let plains = t.hand(P0, "Plains");
    assert!(t.play_land(P0, plains).is_err());
    // A flash creature: in your upkeep, but not on another player's turn.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(t.cast(P0, wolf).try_go().is_err());
    t.advance_to(P0, Step::Upkeep);
    t.cast(P0, wolf).go();
    t.resolve_all();
    assert!(t.on_battlefield(wolf));
}

// --- Q, Stacking the Deck -------------------------------------------------------------

/// Q enters with a land and then `name` on top of the library; the card, in exile.
pub fn q_exiles(t: &mut TestGame, name: &str) -> ObjectId {
    // Shuffling is random: a library of this nonland card and lands.
    let all: Vec<ObjectId> = std::mem::take(&mut t.g.players[0].library);
    for o in all {
        t.g.objects[o.0 as usize].zone = Zone::Nowhere;
    }
    for _ in 0..4 {
        t.library_top(P0, "Forest");
    }
    let c = t.library_top(P0, name);
    t.enter(P0, "Q, Stacking the Deck");
    t.resolve_all();
    let c = t.g.current(c);
    assert_eq!(t.zone(c), Zone::Exile);
    c
}

#[test]
fn q_stacking_the_deck_copies_the_exiled_card_from_exile() {
    cr!("701.24a", "707.12", "113.6b", "602.5", "608.2g", "704.5e");
    ruling!(
        "Q, Stacking the Deck",
        "You cast the copy while the activated ability of the exiled card is resolving and still on the stack. You can't wait to cast it later in the turn."
    );
    ruling!(
        "Q, Stacking the Deck",
        "If you don't want to cast the copy, you can choose not to; the copy ceases to exist the next time state-based actions are performed."
    );
    supported("Q, Stacking the Deck");
    let mut t = TestGame::new(2);
    let shuffled = shuffles(&t, P0);
    let bolt = q_exiles(&mut t, "Lightning Bolt");
    assert_eq!(shuffles(&t, P0), shuffled + 1);
    t.lands(P0, "Mountain", 1);
    assert!(!activate(&mut t, P0, bolt, &[]), "no card to exile");
    let fodder = t.hand(P0, "Grizzly Bears");
    // Only its owner, and only on their turn.
    t.hand(P1, "Grizzly Bears");
    assert!(!activate(&mut t, P1, bolt, &[]));
    t.set_step(P1, Step::PrecombatMain);
    assert!(!activate(&mut t, P0, bolt, &[]));
    t.set_step(P0, Step::Upkeep);
    // At instant speed, during your turn: the copy is cast for its cost.
    assert!(activate(&mut t, P0, bolt, &[]));
    assert_eq!(t.zone(fodder), Zone::Exile);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[P1.into()]);
    t.resolve();
    assert_eq!(t.stack_len(), 1, "cast as the ability resolves");
    assert_eq!(t.zone(bolt), Zone::Exile, "the card stays");
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    let tapped =
        t.g.permanents()
            .filter(|o| o.is(types::CardType::Land) && o.tapped)
            .count();
    assert_eq!(tapped, 1, "its mana cost is paid");
    // Again, declined: the copy is gone, and can't be cast later.
    t.hand(P0, "Grizzly Bears");
    assert!(activate(&mut t, P0, bolt, &[]));
    t.answer_yes(P0, false);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert_eq!(t.stack_len(), 0);
    assert_eq!(find_all(&t, "Lightning Bolt", Zone::Exile), vec![bolt]);
}

#[test]
fn q_stacking_the_deck_the_copy_has_to_be_paid_for() {
    cr!("601.2h", "118.3", "608.2g");
    interp!("ruling-contradicting-oracle-gives-way");
    let mut t = TestGame::new(2);
    let bears = q_exiles(&mut t, "Grizzly Bears");
    t.hand(P0, "Hill Giant");
    assert!(activate(&mut t, P0, bears, &[]));
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(
        t.named_on_battlefield("Grizzly Bears").is_empty(),
        "no mana"
    );
    // A permanent spell's copy becomes a token; X is whatever is paid for.
    t.lands(P0, "Forest", 2);
    t.hand(P0, "Hill Giant");
    assert!(activate(&mut t, P0, bears, &[]));
    t.answer_yes(P0, true);
    t.resolve_all();
    let made = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(made.len(), 1);
    assert!(t.g.obj(made[0]).is_token());
    let mut t = TestGame::new(2);
    let blaze = q_exiles(&mut t, "Blaze");
    t.lands(P0, "Mountain", 4);
    t.hand(P0, "Hill Giant");
    assert!(activate(&mut t, P0, blaze, &[]));
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::X, Answer::Number(3));
    t.answer_targets(P0, &[P1.into()]);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
}

/// Without mana the copy can still be cast if it needs none: its total cost is {0}, or an
/// alternative cost without mana is paid, which a spell cast "without paying its mana cost"
/// couldn't have (CR 118.9a).
#[test]
fn q_stacking_the_deck_a_copy_that_needs_no_mana() {
    cr!("601.2b", "601.2h", "118.5", "118.9", "608.3f", "707.12");
    interp!("ruling-contradicting-oracle-gives-way");
    let mut t = TestGame::new(2);
    let ornithopter = q_exiles(&mut t, "Ornithopter");
    t.hand(P0, "Hill Giant");
    assert!(activate(&mut t, P0, ornithopter, &[]));
    t.answer_yes(P0, true);
    t.resolve_all();
    let made = t.named_on_battlefield("Ornithopter");
    assert_eq!(made.len(), 1);
    assert!(t.g.obj(made[0]).is_token());
    assert_eq!(t.zone(ornithopter), Zone::Exile);
    // "You may sacrifice two Mountains rather than pay this spell's mana cost."
    supported("Fireblast");
    for (mountains, life) in [(2, 16), (1, 20)] {
        let mut t = TestGame::new(2);
        let fireblast = q_exiles(&mut t, "Fireblast");
        for land in t.lands(P0, "Mountain", mountains) {
            t.g.objects[land.0 as usize].tapped = true;
        }
        t.hand(P0, "Hill Giant");
        assert!(activate(&mut t, P0, fireblast, &[]));
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(1)); // the alternative cost
        t.answer_targets(P0, &[P1.into()]);
        t.resolve_all();
        assert_eq!(t.life(P1), life, "{mountains}");
        let left = t.named_on_battlefield("Mountain").len();
        assert_eq!(left, mountains % 2, "{mountains}");
    }
}

/// Ward of Bones' "can't cast creature spells" (its ruling of 2008-08-01 has the words of its old
/// text, "can't play creature cards") stops the copy of a creature card from being cast.
#[test]
fn ward_of_bones_stops_a_copy_of_a_creature_card_from_being_cast() {
    cr!("112.1b", "601.3", "707.12");
    supported("Ward of Bones");
    for (creatures, made) in [(0, 0), (1, 1)] {
        let mut t = TestGame::new(2);
        let bears = q_exiles(&mut t, "Grizzly Bears");
        t.battlefield(P1, "Ward of Bones");
        // (P0 controls Q.)
        for _ in 0..creatures {
            t.battlefield(P1, "Hill Giant");
        }
        t.lands(P0, "Forest", 2);
        t.hand(P0, "Hill Giant");
        assert!(activate(&mut t, P0, bears, &[]));
        t.answer_yes(P0, true);
        t.resolve_all();
        let there = t.named_on_battlefield("Grizzly Bears").len();
        assert_eq!(there, made, "{creatures}");
    }
}

// --- Dack Fayden, Helping Hand --------------------------------------------------------

#[test]
fn dack_gives_each_opponent_a_goaded_creature() {
    cr!("701.15a", "701.15b", "701.20a", "608.2f", "701.24a");
    supported("Dack Fayden, Helping Hand");
    let mut t = TestGame::new(3);
    let third = t.library_top(P0, "Glory Seeker");
    let bears = t.library_top(P0, "Grizzly Bears");
    let ring = t.library_top(P0, "Sol Ring");
    let giant = t.library_top(P0, "Hill Giant");
    // For the first permanent P2, so P1 is left for the other.
    t.answer_choose(P0, &[P2.into()]);
    let shuffled = shuffles(&t, P0);
    t.enter(P0, "Dack Fayden, Helping Hand");
    t.resolve_all();
    assert_eq!(shuffles(&t, P0), shuffled + 1);
    assert_eq!(t.zone(ring), Zone::Library(P0));
    assert_eq!(t.zone(third), Zone::Library(P0));
    let ctl = [giant, bears].map(|c| t.obj_now(c).controller);
    assert!(ctl == [P2, P1] || ctl == [P1, P2], "{ctl:?}");
    for c in [giant, bears] {
        assert_eq!(t.g.goaders(t.g.current(c)), vec![P0]);
    }
    // For the rest of the game, whoever's turn it is.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::End);
    t.advance_to(P1, Step::BeginningOfCombat);
    let p1s = if ctl[0] == P1 { giant } else { bears };
    let p1s = t.g.current(p1s);
    assert_eq!(t.g.goaders(p1s), vec![P0]);
    declare(&mut t, &[(p1s, P0.into())]);
    t.advance_to_step(Step::DeclareAttackers);
    let at = t.g.combat.as_ref().and_then(|c| c.attack_target(p1s));
    assert_eq!(at, Some(P2.into()), "it attacks another player");
}

#[test]
fn dack_with_too_few_creatures_leaves_an_opponent_without_one() {
    cr!("609.3", "608.2d");
    let mut t = TestGame::new(4);
    let all: Vec<ObjectId> = t.g.players[0].library.clone();
    for o in all {
        t.g.objects[o.0 as usize].zone = Zone::Nowhere;
    }
    t.g.players[0].library.clear();
    t.library_top(P0, "Sol Ring");
    let bears = t.library_top(P0, "Grizzly Bears");
    t.answer_choose(P0, &[P3.into()]);
    t.enter(P0, "Dack Fayden, Helping Hand");
    t.resolve_all();
    assert_eq!(t.obj_now(bears).controller, P3);
    assert_eq!(t.library_size(P0), 1);
}

// --- Alexander, Ship's Fool -----------------------------------------------------------

#[test]
fn alexander_deals_the_greatest_mana_value_to_a_random_opponent() {
    cr!("701.20a", "202.3", "202.3e");
    ruling!(
        "Alexander, Ship's Fool",
        "Except in some very unusual cases, the card each player reveals is the one they'll draw."
    );
    ruling!(
        "Alexander, Ship's Fool",
        "If a card in a library has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
    );
    supported("Alexander, Ship's Fool");
    let mut hit = [false; 2];
    for seed in 0..24 {
        let config = game::GameConfig {
            seed,
            ..Default::default()
        };
        let mut t = TestGame::with_config(3, config);
        let alex = t.battlefield_sick(P0, "Alexander, Ship's Fool");
        assert!(t.obj_now(alex).has_keyword(KeywordKind::Vigilance));
        let giant = t.library_top(P0, "Hill Giant"); // 4
        let blaze = t.library_top(P1, "Blaze"); // 1
        t.library_top(P2, "Grizzly Bears"); // 2
        t.activate(P0, alex, 0, &[]).unwrap(); // haste
        t.resolve_all();
        assert_eq!(t.zone(giant), Zone::Hand(P0));
        assert_eq!(t.zone(blaze), Zone::Hand(P1));
        assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), [1, 1, 1]);
        let lost = [P1, P2].map(|p| 20 - t.life(p));
        assert!(lost == [4, 0] || lost == [0, 4], "{lost:?}");
        assert_eq!(t.life(P0), 20);
        hit[usize::from(lost[1] == 4)] = true;
    }
    assert_eq!(hit, [true, true], "at random");
    // X is 0 in a library.
    let mut t = TestGame::new(2);
    let alex = t.battlefield(P0, "Alexander, Ship's Fool");
    t.library_top(P0, "Blaze");
    t.library_top(P1, "Forest");
    t.activate(P0, alex, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 19);
}

// --- Jhoira, Weatherlight Corsair -----------------------------------------------------

#[test]
fn jhoira_corsair_takes_a_historic_permanent_and_loses_its_mana_value() {
    cr!("700.6", "701.20a", "110.2a", "202.3");
    supported("Jhoira, Weatherlight Corsair");
    let mut t = TestGame::new(3);
    let ring = t.library_top(P1, "Hexplate Golem");
    let bears = t.library_top(P1, "Grizzly Bears");
    let bolt = t.library_top(P1, "Lightning Bolt");
    let size = t.library_size(P1);
    t.answer_targets(P0, &[P1.into()]);
    let jhoira = t.enter(P0, "Jhoira, Weatherlight Corsair");
    t.resolve_all();
    assert!(t.on_battlefield(ring));
    assert_eq!(t.obj_now(ring).controller, P0);
    assert_eq!(t.obj_now(ring).owner, P1);
    assert_eq!(t.life(P0), 20 - 7);
    assert_eq!(t.life(P1), 20);
    // The rest on the bottom, in some order.
    assert_eq!(t.library_size(P1), size - 1);
    let mut bottom = t.g.player(P1).library[..2].to_vec();
    bottom.sort();
    let mut want = [bears, bolt].map(|c| t.g.current(c)).to_vec();
    want.sort();
    assert_eq!(bottom, want);
    // Attacking: again. A legendary land has mana value 0.
    let mine = t.library_top(P2, "Karakas");
    t.g.objects[jhoira.0 as usize].summoning_sick = false;
    t.answer_targets(P0, &[P2.into()]);
    declare(&mut t, &[(jhoira, P1.into())]);
    t.advance_to_step(Step::DeclareAttackers);
    t.resolve_all();
    assert_eq!(t.obj_now(mine).controller, P0);
    assert_eq!(t.life(P0), 13);
}

#[test]
fn jhoira_corsair_with_no_historic_permanent_card_loses_nothing() {
    cr!("609.3", "701.20a");
    let mut t = TestGame::new(2);
    // An instant that's legendary is historic, but not a permanent card.
    let instant = t.library_top(P1, "Urza's Ruinous Blast");
    let size = t.library_size(P1);
    t.answer_targets(P0, &[P1.into()]);
    t.enter(P0, "Jhoira, Weatherlight Corsair");
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.library_size(P1), size);
    assert!(matches!(t.zone(instant), Zone::Library(_)));
}

// --- Itazura, Lingering Wick ----------------------------------------------------------

/// Itazura's trigger on P0's upkeep with these cards on top, and P1's and P2's numbers.
pub fn itazura(t: &mut TestGame, cards: [&str; 3], numbers: [i64; 2]) -> [ObjectId; 3] {
    t.battlefield(P0, "Itazura, Lingering Wick");
    let c = cards.map(|n| t.library_top(P0, n));
    t.advance_to(P2, Step::End);
    t.answer(P1, DecisionKind::Number, Answer::Number(numbers[0]));
    t.answer(P2, DecisionKind::Number, Answer::Number(numbers[1]));
    t.advance_to(P0, Step::Upkeep);
    c
}

#[test]
fn itazura_damages_the_highest_bidder_who_may_cast_one() {
    cr!("608.2g", "101.4", "406.3");
    release_note!("Itazura, Lingering Wick", "73a80803");
    release_note!("Itazura, Lingering Wick", "1b91cca8");
    supported("Itazura, Lingering Wick");
    let mut t = TestGame::new(3);
    let [bears, bolt, forest] = itazura(
        &mut t,
        ["Grizzly Bears", "Lightning Bolt", "Forest"],
        [3, 5],
    );
    // P2 bid the most: 5 damage, and a spell (Lightning Bolt at P0) without paying.
    t.answer_choose_moved(P2, &[bolt.into()]);
    t.answer_targets(P2, &[P0.into()]);
    t.answer_choose(P0, &[P2.into()]);
    t.answer_choose_moved(P0, &[bears.into()]);
    t.settle();
    t.g.resolve_top();
    t.g.settle();
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 20, 15]);
    assert_eq!(t.stack_len(), 1, "cast as the ability resolves");
    // The cards were exiled face up.
    let was_down = |c: ObjectId| {
        let c = t.g.obj(c).next.unwrap_or(c);
        t.g.obj(c).face_down
    };
    assert!(![bears, bolt, forest].into_iter().any(was_down));
    assert_eq!(t.zone(bears), Zone::Hand(P0));
    assert_eq!(t.zone(forest), Zone::Exile, "left in exile");
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
    assert_eq!(t.zone(bolt), Zone::Graveyard(P0));
}

#[test]
fn itazura_ties_are_broken_by_its_controller_and_casting_is_optional() {
    cr!("608.2d", "115.10a");
    let mut t = TestGame::new(3);
    // The opponent chosen isn't a target.
    t.battlefield(P2, "Leyline of Sanctity");
    let [a, b, c] = itazura(&mut t, ["Grizzly Bears", "Forest", "Hill Giant"], [2, 2]);
    t.answer_choose(P0, &[P2.into()]);
    t.answer_choose(P2, &[]);
    t.answer_choose_moved(P0, &[b.into()]);
    t.resolve_all();
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 20, 18]);
    // A land can be put into your hand (it isn't a spell to cast).
    assert_eq!(t.zone(b), Zone::Hand(P0));
    assert_eq!([a, c].map(|x| t.zone(x)), [Zone::Exile; 2]);
}

#[test]
fn itazura_the_free_spell_has_x_zero_and_its_additional_costs() {
    cr!("107.3b", "118.8", "601.2f");
    release_note!("Itazura, Lingering Wick", "dc6e284e");
    release_note!("Itazura, Lingering Wick", "ff6f5ca9");
    let mut t = TestGame::new(3);
    rich(&mut t, P2);
    let [blaze, ..] = itazura(&mut t, ["Blaze", "Forest", "Forest"], [0, 1]);
    t.answer_choose_moved(P2, &[blaze.into()]);
    t.answer(P2, DecisionKind::X, Answer::Number(3));
    t.answer_targets(P2, &[P0.into()]);
    t.resolve_all();
    assert_eq!([P0, P2].map(|p| t.life(p)), [20, 19], "X is 0");
    assert_eq!(t.zone(blaze), Zone::Graveyard(P0));
    // Altar's Reap: without a creature to sacrifice it can't be cast; with one, it's
    // sacrificed.
    for creature in [false, true] {
        let mut t = TestGame::new(3);
        let fodder = creature.then(|| t.battlefield(P2, "Grizzly Bears"));
        let [reap, ..] = itazura(&mut t, ["Altar's Reap", "Forest", "Forest"], [0, 1]);
        t.answer_choose_moved(P2, &[reap.into()]);
        let hand = t.hand_size(P2);
        t.resolve_all();
        assert_eq!(t.hand_size(P2) - hand, if creature { 2 } else { 0 });
        if let Some(f) = fodder {
            assert_eq!(t.zone(f), Zone::Graveyard(P2));
        }
    }
}

// --- Vulcan Mind-Meld -----------------------------------------------------------------

#[test]
fn vulcan_mind_meld_each_player_plays_what_they_exiled() {
    cr!("406.3", "406.3a", "601.3", "609.4b", "305.1");
    ruling!(
        "Vulcan Mind-Meld",
        "Players pay all costs and follow all timing rules for cards played this way."
    );
    supported("Vulcan Mind-Meld");
    let mut t = TestGame::new(3);
    let mine = t.library_top(P0, "Grizzly Bears");
    let kept = t.library_top(P1, "Glory Seeker");
    let forest = t.library_top(P1, "Forest");
    let bolt = t.library_top(P1, "Lightning Bolt");
    casts(&mut t, P0, "Vulcan Mind-Meld", Some(P1.into()));
    t.resolve_all();
    let [mine, forest, bolt] = [mine, forest, bolt].map(|c| t.g.current(c));
    for c in [mine, forest, bolt] {
        assert_eq!(t.zone(c), Zone::Exile);
        assert!(t.g.obj(c).face_down);
    }
    assert_eq!(t.zone(kept), Zone::Library(P1), "only the top two");
    // Each player looks at (and plays) only what they exiled.
    let sees = |t: &TestGame, c| [P0, P1, P2].map(|p| may_look(&t.g, p, c));
    assert_eq!(sees(&t, mine), [false, true, false]);
    assert_eq!(sees(&t, forest), [true, false, false]);
    assert_eq!(sees(&t, bolt), [true, false, false]);
    assert!(t.cast(P0, mine).try_go().is_err());
    // P0: the land at the usual time, as the land play of the turn, and the Bolt for its
    // cost with mana of any type.
    t.set_step(P0, Step::Upkeep);
    assert!(t.play_land(P0, forest).is_err());
    t.set_step(P0, Step::PrecombatMain);
    t.play_land(P0, forest).unwrap();
    assert_eq!(t.obj_now(forest).controller, P0);
    // P1's turn: the creature spell of P0's, with Mountains.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(t.cast(P1, mine).try_go().is_err(), "it isn't free");
    t.lands(P1, "Mountain", 2);
    t.cast(P1, mine).go();
    t.resolve_all();
    assert_eq!(t.obj_now(mine).controller, P1);
    assert_eq!(t.obj_now(mine).owner, P0);
}

#[test]
fn vulcan_mind_meld_mana_of_any_type_casts_the_spells() {
    cr!("609.4b", "118.3");
    let mut t = TestGame::new(2);
    let bolt = t.library_top(P1, "Lightning Bolt");
    let giant = t.library_top(P1, "Hill Giant");
    t.lands(P0, "Island", 1);
    let meld = t.hand(P0, "Vulcan Mind-Meld");
    t.cast(P0, meld).target(P1).go();
    t.resolve_all();
    let [bolt, giant] = [bolt, giant].map(|c| t.g.current(c));
    assert!(t.cast(P0, bolt).target(P1).try_go().is_err(), "no mana");
    t.clear_answers();
    t.lands(P0, "Forest", 1);
    t.set_step(P0, Step::Upkeep);
    assert!(t.cast(P0, giant).try_go().is_err(), "timing rules");
    t.cast(P0, bolt).target(P1).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert_eq!(t.zone(bolt), Zone::Graveyard(P1));
}

// --- Mohiam, Imperial Truthsayer ------------------------------------------------------

#[test]
fn mohiam_looks_at_the_top_card_and_may_bury_it() {
    cr!("701.20e");
    supported("Mohiam, Imperial Truthsayer");
    for bury in [true, false] {
        let mut t = TestGame::new(2);
        let mohiam = t.battlefield(P0, "Mohiam, Imperial Truthsayer");
        let bears = t.library_top(P1, "Grizzly Bears");
        t.answer_yes(P0, bury);
        t.activate(P0, mohiam, 0, &[P1.into()]).unwrap();
        t.resolve_all();
        let want = if bury {
            Zone::Graveyard(P1)
        } else {
            Zone::Library(P1)
        };
        assert_eq!(t.zone(bears), want);
    }
}

#[test]
fn mohiam_plots_the_top_cards_of_two_players_who_lose_their_mana_values() {
    cr!("603.12", "702.170c", "702.170d", "115.1", "202.3");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Mohiam, Imperial Truthsayer");
    let below = [P1, P2].map(|p| t.library_top(p, "Grizzly Bears"));
    let golem = t.library_top(P1, "Hill Giant");
    let forest = t.library_top(P2, "Forest");
    let next = t.library_top(P0, "Grizzly Bears");
    t.lands(P0, "Swamp", 2);
    t.set_step(P0, Step::PrecombatMain);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::End);
    t.settle();
    t.g.resolve_top();
    // Paid: a second ability, with the targets.
    t.answer_targets(P0, &[P1.into(), P2.into()]);
    t.resolve_all();
    let [golem, forest] = [golem, forest].map(|c| t.g.current(c));
    assert_eq!(
        [golem, forest].map(|c| t.zone(c)),
        [Zone::Exile; 2],
        "{}",
        t.dump_log()
    );
    assert_eq!(t.zone(next), Zone::Library(P0));
    assert_eq!(
        below.map(|c| t.zone(c)),
        [Zone::Library(P1), Zone::Library(P2)],
        "one card each"
    );
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 16, 20]);
    assert!(plotted_turn(&t.g, golem).is_some());
    assert!(plotted_turn(&t.g, forest).is_none(), "a land isn't plotted");
    // Its owner casts it on a later turn, as a sorcery, without paying.
    assert!(t.cast(P1, golem).try_go().is_err());
    t.advance_to(P1, Step::PrecombatMain);
    assert!(t.cast(P0, golem).try_go().is_err(), "not its owner");
    t.cast(P1, golem)
        .method(object::CastMethod::Keyword(KeywordKind::Plot))
        .go();
    t.resolve_all();
    assert_eq!(t.obj_now(golem).controller, P1);
}

#[test]
fn mohiam_unpaid_does_nothing() {
    cr!("118.12", "603.12");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mohiam, Imperial Truthsayer");
    let c = [
        t.library_top(P0, "Hill Giant"),
        t.library_top(P1, "Hill Giant"),
    ];
    t.set_step(P0, Step::PrecombatMain);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(c.map(|x| t.zone(x)), [Zone::Library(P0), Zone::Library(P1)]);
}

// --- The Ur-Sphinx --------------------------------------------------------------------

#[test]
fn the_ur_sphinx_makes_other_sphinx_spells_cheaper_from_the_command_zone_too() {
    cr!("207.2c", "113.6b", "601.2f");
    supported("The Ur-Sphinx");
    for zone in ["battlefield", "command", "graveyard"] {
        let mut t = TestGame::new(2);
        match zone {
            "battlefield" => t.battlefield(P0, "The Ur-Sphinx"),
            "command" => t.command(P0, "The Ur-Sphinx"),
            _ => t.graveyard(P0, "The Ur-Sphinx"),
        };
        t.lands(P0, "Island", 6);
        let goliath = t.hand(P0, "Goliath Sphinx"); // {5}{U}{U}
        let golem = t.hand(P0, "Hexplate Golem"); // {7}
        assert!(t.cast(P0, golem).try_go().is_err(), "not a Sphinx");
        let ok = t.cast(P0, goliath).try_go().is_ok();
        assert_eq!(ok, zone != "graveyard", "{zone}");
    }
}

#[test]
fn the_ur_sphinx_casts_a_card_from_each_player() {
    cr!("508.3a", "701.17a", "608.2g", "107.3b");
    ruling!(
        "The Ur-Sphinx",
        "You cast the spells while The Ur-Sphinx's last ability is resolving and still on the stack. You can't wait to cast them later in the turn. Timing restrictions based on the cards' types are ignored."
    );
    interp!("one-card-each-player-milled-cast-one-at-a-time");
    let mut t = TestGame::new(3);
    let ur = t.battlefield(P0, "The Ur-Sphinx");
    let goliath = t.battlefield(P0, "Goliath Sphinx");
    // Two Sphinxes: two cards each.
    let deep = t.library_top(P0, "Divination");
    let mine = [t.library_top(P0, "Forest"), t.library_top(P0, "Hill Giant")];
    let theirs = [
        t.library_top(P1, "Grizzly Bears"),
        t.library_top(P1, "Glory Seeker"),
    ];
    let blaze = t.library_top(P2, "Blaze");
    let last = t.library_top(P2, "Island");
    t.answer_choose_moved(P0, &[blaze.into()]);
    t.answer(P0, DecisionKind::X, Answer::Number(5));
    t.answer_targets(P0, &[P2.into()]);
    t.answer_choose_moved(P0, &[theirs[0].into()]);
    t.answer_choose_moved(P0, &[mine[1].into()]);
    declare(&mut t, &[(ur, P1.into()), (goliath, P1.into())]);
    t.advance_to_step(Step::DeclareAttackers);
    t.settle();
    assert_eq!(t.stack_len(), 1, "one trigger");
    t.g.resolve_top();
    t.g.settle();
    assert_eq!(t.stack_len(), 3, "{}", t.dump_log());
    assert_eq!(t.zone(deep), Zone::Library(P0));
    assert_eq!(
        t.zone(theirs[1]),
        Zone::Graveyard(P1),
        "one of each player's"
    );
    assert_eq!(t.zone(last), Zone::Graveyard(P2));
    assert_eq!(t.zone(mine[0]), Zone::Graveyard(P0));
    t.resolve_all();
    assert_eq!(t.life(P2), 20, "X is 0");
    assert_eq!(t.obj_now(theirs[0]).controller, P0);
    assert!(t.on_battlefield(mine[1]));
}

/// The spells are cast one after the other in the order P0 likes, so P0's Twincast can copy the
/// Lightning Bolt P1 milled, cast before it.
#[test]
fn the_ur_sphinx_casts_a_spell_that_targets_the_one_cast_before() {
    cr!("608.2g", "601.2c", "707.10");
    interp!("one-card-each-player-milled-cast-one-at-a-time");
    let mut t = TestGame::new(2);
    let ur = t.battlefield(P0, "The Ur-Sphinx");
    let twincast = t.library_top(P0, "Twincast");
    let bolt = t.library_top(P1, "Lightning Bolt");
    t.answer_choose_moved(P0, &[bolt.into()]);
    t.answer_targets(P0, &[P1.into()]);
    t.answer_choose_moved(P0, &[twincast.into()]);
    declare(&mut t, &[(ur, P1.into())]);
    t.advance_to_step(Step::DeclareAttackers);
    t.settle();
    t.g.resolve_top();
    t.g.settle();
    let on_stack: Vec<String> = (t.g.stack.iter())
        .map(|s| t.obj(*s).chars.name.to_string())
        .collect();
    assert_eq!(on_stack, ["Lightning Bolt", "Twincast"]);
    t.resolve_all();
    assert_eq!(t.life(P1), 20 - 3 - 3);
}

#[test]
fn a_sphinx_entering_attacking_doesnt_trigger_the_ur_sphinx() {
    cr!("508.4", "508.3a");
    ruling!(
        "The Ur-Sphinx",
        "If a Sphinx you control enters attacking, it won't cause the Ur-Sphinx's last ability to trigger."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Ur-Sphinx");
    let boar = t.battlefield(P0, "Ilharg, the Raze-Boar");
    let sphinx = t.hand(P0, "Goliath Sphinx");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[sphinx.into()]);
    declare(&mut t, &[(boar, P1.into())]);
    t.advance_to_step(Step::DeclareAttackers);
    t.resolve_all();
    let sphinx = t.g.current(sphinx);
    let at = t.g.combat.as_ref().and_then(|c| c.attack_target(sphinx));
    assert_eq!(at, Some(P1.into()));
    assert_eq!([P0, P1].map(|p| t.graveyard_size(p)), [0, 0]);
}

// --- Kuroki, Thief of Talents ---------------------------------------------------------

/// Kuroki's end step trigger, targeting P1, who draws or not.
pub fn kuroki(t: &mut TestGame, draws: bool) -> ObjectId {
    let k = t.battlefield(P0, "Kuroki, Thief of Talents");
    t.set_step(P0, Step::PostcombatMain);
    t.advance_to(P0, Step::End);
    t.answer_targets(P0, &[P1.into()]);
    t.answer_yes(P1, draws);
    k
}

#[test]
fn kuroki_casts_a_spell_from_the_hand_of_an_opponent_who_draws_four() {
    cr!("608.2g", "118.9", "701.20e");
    release_note!("Kuroki, Thief of Talents", "c5fae4f3");
    ruling!(
        "Q, Stacking the Deck",
        "If you cast a spell \"without paying its mana cost,\" you can't pay any alternative costs. You can, however, pay additional costs, such as kicker costs."
    );
    supported("Kuroki, Thief of Talents");
    let mut t = TestGame::new(3);
    let bolt = t.hand(P1, "Burst Lightning");
    let forest = t.hand(P1, "Forest");
    let mine = t.hand(P0, "Grizzly Bears");
    let third = t.hand(P2, "Grizzly Bears");
    t.lands(P0, "Mountain", 4);
    let k = kuroki(&mut t, true);
    assert!(t.obj_now(k).has_keyword(KeywordKind::Menace));
    t.answer_choose(P0, &[bolt.into()]);
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true)); // kicked, for {4}
    t.answer_targets(P0, &[P2.into()]);
    t.settle();
    t.g.resolve_top();
    t.g.settle();
    assert_eq!(t.hand_size(P1), 2 + 4 - 1);
    assert_eq!(t.stack_len(), 1, "cast as the ability resolves");
    let offered: Vec<Entity> = t
        .offered()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(offered.contains(&bolt.into()));
    for other in [forest, mine, third] {
        assert!(
            !offered.contains(&other.into()),
            "a spell from P1's hand only"
        );
    }
    t.resolve_all();
    assert_eq!(t.life(P2), 16, "kicked");
    assert_eq!(t.zone(bolt), Zone::Graveyard(P1));
    assert_eq!(t.zone(mine), Zone::Hand(P0));
    assert_eq!(t.counters(k, P1P1), 0);
}

#[test]
fn kuroki_grows_only_if_the_opponent_declines() {
    cr!("608.2c", "608.2d");
    release_note!("Kuroki, Thief of Talents", "1127c956");
    let mut t = TestGame::new(2);
    let k = kuroki(&mut t, false);
    let bears = t.hand(P1, "Grizzly Bears");
    t.answer_choose(P0, &[bears.into()]);
    t.resolve_all();
    assert_eq!(t.counters(k, P1P1), 2);
    assert_eq!(t.hand_size(P1), 1);
    assert_eq!(t.zone(bears), Zone::Hand(P1));
    // Drawn, and you cast nothing: no counters.
    let mut t = TestGame::new(2);
    let k = kuroki(&mut t, true);
    t.hand(P1, "Grizzly Bears");
    t.answer_choose(P0, &[]);
    t.resolve_all();
    assert_eq!(t.counters(k, P1P1), 0);
    assert_eq!(t.hand_size(P1), 5);
}

#[test]
fn kurokis_opponent_may_draw_more_cards_than_they_have() {
    cr!("121.4", "704.5b", "800.4a");
    release_note!("Kuroki, Thief of Talents", "cb872883");
    let mut t = TestGame::new(3);
    let giant = t.hand(P1, "Hill Giant");
    let keep = t.g.players[1].library.split_off(0);
    for (i, o) in keep.into_iter().enumerate() {
        if i < 3 {
            t.g.players[1].library.push(o);
        } else {
            t.g.objects[o.0 as usize].zone = Zone::Nowhere;
        }
    }
    let k = kuroki(&mut t, true);
    t.answer_choose(P0, &[giant.into()]);
    t.settle();
    t.g.resolve_top();
    assert_eq!(
        t.stack_len(),
        1,
        "cast before state-based actions are checked"
    );
    assert!(!t.has_lost(P1));
    t.g.settle();
    assert!(t.has_lost(P1));
    assert_eq!(t.stack_len(), 0, "the spell they own leaves with them");
    assert_eq!(t.counters(k, P1P1), 0);
}

// --- Cmdr. Troi, Outgoing Empath ------------------------------------------------------

/// Troi's ability on P1's turn, targeting P1, who casts `cast` (if any) at `at`. Resolved,
/// with what was cast and copied on the stack.
pub fn troi(t: &mut TestGame, cast: Option<ObjectId>, at: &[Entity], new: &[Entity]) {
    let troi = t.battlefield(P0, "Cmdr. Troi, Outgoing Empath");
    assert!(t.obj_now(troi).has_keyword(KeywordKind::Vigilance));
    t.set_step(P1, Step::Upkeep);
    t.answer_choose(
        P1,
        &cast.map(Entity::Object).into_iter().collect::<Vec<_>>(),
    );
    for e in at {
        t.answer_targets(P1, &[*e]);
    }
    t.activate(P0, troi, 0, &[P1.into()]).unwrap();
    for e in new {
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[*e]);
    }
    t.settle();
    t.g.resolve_top();
    t.g.settle();
}

#[test]
fn troi_copies_the_spell_the_active_opponent_casts() {
    cr!("707.10", "707.10c", "608.2g", "602.2b");
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "The copy will have the same targets as the spell it's copying unless you choose new ones."
    );
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "The copy you create resolves before the spell the target opponent cast."
    );
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "The target player casts the spell while Cmdr. Troi's activated ability is resolving and still on the stack."
    );
    supported("Cmdr. Troi, Outgoing Empath");
    // The same target, and a new one.
    for new in [false, true] {
        let mut t = TestGame::new(2);
        let bolt = t.hand(P1, "Lightning Bolt");
        let to: &[Entity] = if new { &[Entity::Player(P1)] } else { &[] };
        let hand = t.hand_size(P0);
        troi(&mut t, Some(bolt), &[P0.into()], to);
        assert_eq!(t.stack_len(), 2);
        let copy = *t.g.stack.last().unwrap();
        assert_eq!(t.g.obj(copy).controller, P0);
        // The copy resolves first.
        t.g.resolve_top();
        t.g.settle();
        let want = if new { [20, 17] } else { [17, 20] };
        assert_eq!([P0, P1].map(|p| t.life(p)), want);
        t.resolve_all();
        assert_eq!(t.life(P0) + t.life(P1), 34);
        assert_eq!(t.hand_size(P0), hand, "no card drawn");
    }
}

#[test]
fn troi_draws_you_a_card_if_they_dont_cast() {
    cr!("608.2c", "601.2c");
    let mut t = TestGame::new(3);
    t.hand(P1, "Lightning Bolt");
    troi(&mut t, None, &[], &[]);
    assert_eq!(t.stack_len(), 0);
    assert_eq!([P0, P1].map(|p| t.hand_size(p)), [1, 1]);
    // Only the opponent whose turn it is can be the target.
    let mut t = TestGame::new(3);
    let troi = t.battlefield(P0, "Cmdr. Troi, Outgoing Empath");
    t.set_step(P0, Step::Upkeep);
    assert!(!activate(&mut t, P0, troi, &[P1.into()]));
    t.set_step(P2, Step::Upkeep);
    t.activate(P0, troi, 0, &[P1.into()]).ok();
    let target =
        t.g.stack
            .last()
            .map(|s| t.g.obj(*s).stack.as_ref().unwrap().chosen.clone());
    assert!(
        format!("{target:?}").contains("Player(PlayerId(2))"),
        "{target:?}"
    );
}

#[test]
fn trois_copy_isnt_cast_and_survives_the_original() {
    cr!("707.10", "701.6a");
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "The copy you create is created on the stack, so it's not \"cast.\""
    );
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "It resolves even if the original spell is countered or otherwise leaves the stack without resolving."
    );
    let mut t = TestGame::new(2);
    // "Whenever you cast an instant or sorcery spell, ~ deals 2 damage to each opponent."
    t.battlefield(P0, "Guttersnipe");
    t.battlefield(P1, "Guttersnipe");
    let divination = t.hand(P1, "Divination");
    troi(&mut t, Some(divination), &[], &[]);
    t.resolve(); // P1's Guttersnipe
    assert_eq!([P0, P1].map(|p| t.life(p)), [18, 20]);
    assert_eq!(t.stack_len(), 2);
    // The original (a sorcery, cast in an upkeep) is countered with the copy above it.
    let original = t.g.stack[0];
    casts(&mut t, P1, "Counterspell", Some(original.into()));
    t.settle();
    let before = [P0, P1].map(|p| t.hand_size(p));
    t.resolve_all();
    let after = [P0, P1].map(|p| t.hand_size(p));
    assert_eq!([after[0] - before[0], after[1] - before[1]], [2, 0]);
}

#[test]
fn trois_copy_has_the_choices_made_for_the_original() {
    cr!("707.10", "707.2", "107.3b", "118.8", "700.2g");
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "The copy you create on the stack will inherit the value of X from the original spell"
    );
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "If you copy a modal spell this way (that is, it says \"Choose one —\" or the like), the copy will have the same mode."
    );
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "A player who casts a spell \"without paying its mana cost\" can't pay any alternative costs."
    );
    ruling!(
        "Cmdr. Troi, Outgoing Empath",
        "effects based on any additional costs that were paid for the original spell are copied as though the same costs were paid for the copy too."
    );
    // X is 0 for both.
    let mut t = TestGame::new(2);
    rich(&mut t, P1);
    let blaze = t.hand(P1, "Blaze");
    t.answer(P1, DecisionKind::X, Answer::Number(4));
    troi(&mut t, Some(blaze), &[P0.into()], &[]);
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert_eq!([P0, P1].map(|p| t.life(p)), [20, 20]);
    // The mode: "Draw two cards, then discard two cards." for both.
    let mut t = TestGame::new(2);
    let charm = t.hand(P1, "Izzet Charm");
    t.answer(P1, DecisionKind::Modes, Answer::Indices(vec![2]));
    let library = t.library_size(P0);
    troi(&mut t, Some(charm), &[], &[]);
    t.resolve_all();
    assert_eq!(
        asked(&t, P0, |d| matches!(d, Decision::ChooseModes { .. })),
        0
    );
    assert_eq!(t.library_size(P0), library - 2);
    // Kicked: both deal 4.
    let mut t = TestGame::new(2);
    t.lands(P1, "Mountain", 4);
    let burst = t.hand(P1, "Burst Lightning");
    t.answer(P1, DecisionKind::OptionalCost, Answer::Bool(true));
    troi(&mut t, Some(burst), &[P0.into()], &[P1.into()]);
    t.resolve_all();
    assert_eq!([P0, P1].map(|p| t.life(p)), [16, 16]);
}

// --- Brazen Bluff ---------------------------------------------------------------------

/// P1's Divination on the stack and P0's Brazen Bluff aimed at it. The Divination.
pub fn bluff(t: &mut TestGame, exiles: bool) -> ObjectId {
    t.set_step(P1, Step::PrecombatMain);
    let spell = casts(t, P1, "Divination", None);
    casts(t, P0, "Brazen Bluff", Some(spell.into()));
    t.answer_yes(P1, exiles);
    spell
}

#[test]
fn brazen_bluff_exiles_the_spell_or_lets_you_cast_one() {
    cr!("608.2c", "608.2d", "608.2g");
    ruling!(
        "Brazen Bluff",
        "If the opponent chooses not to exile the spell they control, the noncreature spell you cast from your hand is cast while Brazen Bluff is resolving and still on the stack."
    );
    supported("Brazen Bluff");
    // Exiled: you cast nothing.
    let mut t = TestGame::new(3);
    let ring = t.hand(P0, "Sol Ring");
    let spell = bluff(&mut t, true);
    t.answer_choose(P0, &[ring.into()]);
    t.resolve();
    assert_eq!(t.zone(spell), Zone::Exile);
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.zone(ring), Zone::Hand(P0));
    // Not exiled: a noncreature spell, a sorcery included, on an opponent's turn.
    let mut t = TestGame::new(3);
    let blast = t.hand(P0, "Lava Axe");
    let bears = t.hand(P0, "Ornithopter");
    let spell = bluff(&mut t, false);
    t.answer_choose(P0, &[blast.into()]);
    t.answer_targets(P0, &[P2.into()]);
    t.resolve();
    assert_eq!(t.stack_len(), 2);
    let offered = t.offered().into_iter().any(|(p, d)| {
        p == P0
            && matches!(d, Decision::ChooseEntities { ref candidates, .. }
                if candidates.contains(&bears.into()))
    });
    assert!(!offered, "not a creature card");
    t.resolve_all();
    assert_eq!(t.life(P2), 15);
    assert_eq!(t.zone(spell), Zone::Graveyard(P1));
    // Declined.
    let mut t = TestGame::new(2);
    let ring = t.hand(P0, "Sol Ring");
    bluff(&mut t, false);
    t.answer_choose(P0, &[]);
    t.resolve_all();
    assert_eq!(t.zone(ring), Zone::Hand(P0));
}

#[test]
fn brazen_bluff_with_an_illegal_target_does_nothing() {
    cr!("608.2b", "601.2c");
    ruling!(
        "Brazen Bluff",
        "If the target spell is an illegal target as Brazen Bluff tries to resolve, it won't resolve and none of its effects will happen. You won't get to cast a spell from your hand."
    );
    let mut t = TestGame::new(2);
    let ring = t.hand(P0, "Sol Ring");
    let spell = bluff(&mut t, false);
    casts(&mut t, P1, "Counterspell", Some(spell.into()));
    t.resolve();
    t.answer_choose(P0, &[ring.into()]);
    t.resolve_all();
    assert_eq!(t.zone(ring), Zone::Hand(P0));
    // A creature spell, or your own spell, can't be the target.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let bears = casts(&mut t, P1, "Grizzly Bears", None);
    rich(&mut t, P0);
    let b = t.hand(P0, "Brazen Bluff");
    assert!(t.cast(P0, b).target(bears).try_go().is_err());
    t.clear_answers();
    t.resolve_all();
    let own = casts(&mut t, P0, "Lightning Bolt", Some(P1.into()));
    assert!(t.cast(P0, b).target(own).try_go().is_err());
}
