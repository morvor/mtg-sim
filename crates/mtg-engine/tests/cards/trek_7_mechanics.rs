//! cards7-trek: the Star Trek cards of card-support round 7 with assimilate (CR 701.72), beam
//! me up (702.196), station (702.184) or dilemmas (700.17), each card played. The others are
//! in `trek_7.rs`.

use super::structure_seed_common::supported;
use super::trek_7::{exile, mana, steal, BEAM};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const P1P1: &str = "+1/+1";

fn main_phase(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The subtypes of a permanent, in alphabetical order.
fn subtypes(t: &TestGame, id: ObjectId) -> Vec<String> {
    let mut v: Vec<String> = t
        .obj_now(id)
        .chars
        .subtypes
        .iter()
        .map(|s| s.to_string())
        .collect();
    v.sort();
    v
}

// --- Assimilation Assessor ------------------------------------------------------------

const ASSESSOR: &str = "Assimilation Assessor";

#[test]
fn the_assessor_exiles_a_graveyard_and_assimilates_a_creature_card_of_it() {
    cr!("701.72b", "607.2a", "205.1b", "508.1m");
    ruling!(
        "Assimilation Assessor",
        "if a Dryad Arbor (a Land Creature – Forest Dryad) is assimilated, it will be an Artifact Land Creature – Forest Borg."
    );
    supported(ASSESSOR);
    let mut t = main_phase(2);
    // A creature card exiled some other way isn't exiled with the Assessor.
    let other = t.exile(P1, "Hill Giant");
    let arbor = t.graveyard(P1, "Dryad Arbor");
    let shock = t.graveyard(P1, "Shock");
    let mine = t.graveyard(P0, "Grizzly Bears");
    t.answer_targets(P0, &[P1.into()]);
    t.enter(P0, ASSESSOR);
    t.resolve_all();
    let now = |t: &TestGame, c: ObjectId| t.g.current(c);
    assert_eq!(t.zone(now(&t, arbor)), Zone::Exile);
    assert_eq!(t.zone(now(&t, shock)), Zone::Exile);
    assert_eq!(t.zone(now(&t, mine)), Zone::Graveyard(P0));
    // It attacks on P0's next turn.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let assessor = t.named_on_battlefield(ASSESSOR)[0];
    t.attack(&[(assessor, P1.into())], &[]);
    let a = now(&t, arbor);
    assert_eq!(t.zone(a), Zone::Battlefield);
    let o = t.obj_now(a);
    assert_eq!((o.controller, o.owner), (P0, P1));
    for ty in [CardType::Artifact, CardType::Creature, CardType::Land] {
        assert!(o.chars.is(ty));
    }
    assert_eq!(subtypes(&t, a), ["Borg", "Forest"]);
    assert_eq!(t.counters(a, P1P1), 1);
    assert_eq!(t.pt(a), (2, 2));
    for c in [shock, other] {
        assert_eq!(t.zone(now(&t, c)), Zone::Exile);
    }
    // With no creature card left there's nothing to assimilate.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let n = t.g.permanents().count();
    t.attack(&[(assessor, P1.into())], &[]);
    assert_eq!(t.g.permanents().count(), n);
}

// --- Gift of Perfection ---------------------------------------------------------------

#[test]
fn gift_of_perfection_assimilates_one_card_among_all_opponents() {
    cr!("701.20a", "701.72b", "608.2d");
    ruling!(
        "Gift of Perfection",
        "The assimilated creature or creature card loses any other creature types it has, but it keeps any other supertypes, types, and subtypes it has."
    );
    supported("Gift of Perfection");
    let mut t = main_phase(3);
    let bears = t.library_top(P1, "Grizzly Bears");
    let shock = t.library_top(P1, "Shock");
    let giant = t.library_top(P2, "Hill Giant");
    let sizes = [t.library_size(P1), t.library_size(P2)];
    let gift = t.hand(P0, "Gift of Perfection");
    mana(&mut t, P0, "CCCCU");
    t.answer_choose(P0, &[giant.into()]);
    t.cast(P0, gift).go();
    t.resolve_all();
    let now = |t: &TestGame, c: ObjectId| t.g.current(c);
    let g = now(&t, giant);
    assert_eq!(t.zone(g), Zone::Battlefield);
    assert_eq!(t.obj_now(g).controller, P0);
    assert_eq!(subtypes(&t, g), ["Borg"]);
    assert_eq!(t.pt(g), (4, 4));
    // The others went to the bottom of their owner's library.
    assert_eq!(
        [t.library_size(P1), t.library_size(P2)],
        [sizes[0], sizes[1] - 1]
    );
    let n = t.library_size(P1);
    let mut bottom: Vec<_> = t.g.player(P1).library.clone();
    let top_first = bottom.iter().position(|c| *c == now(&t, shock)).unwrap();
    let ends = if top_first < 2 {
        bottom.drain(..2).collect::<Vec<_>>()
    } else {
        bottom.drain(n - 2..).collect()
    };
    assert!(ends.contains(&now(&t, bears)) && ends.contains(&now(&t, shock)));
    // They aren't the next cards P1 draws.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!t.in_hand(P1, "Shock") && !t.in_hand(P1, "Grizzly Bears"));
}

#[test]
fn gift_of_perfection_with_no_creature_card_or_grafdiggers_cage() {
    cr!("701.72b", "608.2d", "614.17d");
    interp!("unenterable-aura-not-chosen");
    // No creature card in P1's library: all its cards are revealed and put on the bottom.
    let mut t = main_phase(2);
    let size = t.library_size(P1);
    let n = t.g.permanents().count();
    let gift = t.hand(P0, "Gift of Perfection");
    mana(&mut t, P0, "CCCCU");
    t.cast(P0, gift).go();
    t.resolve_all();
    assert_eq!((t.library_size(P1), t.g.permanents().count()), (size, n));
    // Grafdigger's Cage: "Creature cards in graveyards and libraries can't enter the
    // battlefield." There's no card to assimilate: the Bears are one of "the other cards"
    // put on the bottom, and P1 draws the card that was below them.
    let mut t = main_phase(2);
    t.battlefield(P1, "Grafdigger's Cage");
    let below = t.library_top(P1, "Mind Stone");
    let bears = t.library_top(P1, "Grizzly Bears");
    let gift = t.hand(P0, "Gift of Perfection");
    mana(&mut t, P0, "CCCCU");
    let asked = t.asked().len();
    t.cast(P0, gift).go();
    t.resolve_all();
    let offered = |d: &Decision| matches!(d, Decision::ChooseEntities { .. });
    assert!(!t.offered_since(asked).iter().any(|(_, d)| offered(d)));
    assert_eq!(t.zone(t.g.current(bears)), Zone::Library(P1));
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(t.zone(t.g.current(below)), Zone::Hand(P1));
    assert_eq!(t.zone(t.g.current(bears)), Zone::Library(P1));
}

// --- The Best of Both Worlds ----------------------------------------------------------

const BOTH: &str = "The Best of Both Worlds";

#[test]
fn the_best_of_both_worlds_assimilates_boosts_and_returns() {
    cr!("701.72a", "701.72c", "715.2", "400.7", "115.1");
    ruling!(
        "The Best of Both Worlds",
        "The third chapter ability will exile the permanent assimilated by the first chapter ability, even if it's no longer a Borg, no longer a creature, or no longer under your control at that time."
    );
    ruling!(
        "The Best of Both Worlds",
        "The assimilated creature or creature card loses any other creature types it has"
    );
    supported(BOTH);
    let mut t = main_phase(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    // An artifact creature can't be the target.
    let memnite = t.battlefield(P1, "Memnite");
    t.answer_targets(P0, &[memnite.into()]);
    t.answer_targets(P0, &[bears.into()]);
    t.enter(P0, BOTH);
    t.resolve_all();
    t.clear_answers();
    assert_eq!(t.obj_now(memnite).controller, P1);
    assert_eq!(t.obj_now(bears).controller, P0);
    assert_eq!(subtypes(&t, bears), ["Borg"]);
    assert_eq!(t.pt(bears), (3, 3));
    // Chapter II: until end of turn, the artifact creatures P0 controls as it resolves.
    let mine = t.battlefield(P0, "Hill Giant");
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    assert_eq!(t.pt(bears), (5, 5));
    assert_eq!((t.pt(memnite), t.pt(mine)), ((1, 1), (3, 3)));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(bears), (3, 3));
    // Chapter III: no longer a Borg or a creature (Song of the Dryads: "Enchanted permanent
    // is a colorless Forest land"), nor under P0's control.
    let song = t.battlefield(P1, "Song of the Dryads");
    t.attach(song, bears.into());
    steal(&mut t, bears, P1);
    assert_eq!(subtypes(&t, bears), ["Forest"]);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    let back = t.g.current(bears);
    assert_ne!(back, bears);
    assert_eq!(t.zone(back), Zone::Battlefield);
    assert_eq!(t.obj_now(back).controller, P1);
    assert_eq!(subtypes(&t, back), ["Bear"]);
    assert_eq!((t.pt(back), t.counters(back, P1P1)), ((2, 2), 0));
    assert!(t.in_graveyard(P0, BOTH));
}

#[test]
fn the_best_of_both_worlds_returns_every_borg_it_assimilated() {
    cr!("701.72c", "707.10", "608.2c");
    ruling!(
        "The Best of Both Worlds",
        "its third chapter ability will exile all of the assimilated Borg and then return them all to the battlefield under their owners' control."
    );
    supported("Strionic Resonator");
    let mut t = main_phase(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P2, "Hill Giant");
    let resonator = t.battlefield(P0, "Strionic Resonator");
    t.answer_targets(P0, &[bears.into()]);
    t.enter(P0, BOTH);
    t.settle();
    let chapter = *t.g.stack.last().unwrap();
    mana(&mut t, P0, "CC");
    t.activate(P0, resonator, 0, &[chapter.into()]).unwrap();
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[giant.into()]);
    t.resolve_all();
    t.clear_answers();
    for c in [bears, giant] {
        assert_eq!(t.obj_now(c).controller, P0);
        assert_eq!(subtypes(&t, c), ["Borg"]);
    }
    // Another Borg isn't assimilated with this Saga.
    let queen = t.battlefield(P0, "The Borg Queen");
    for _ in 0..2 {
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        t.resolve_all();
    }
    for (c, owner) in [(bears, P1), (giant, P2)] {
        let back = t.g.current(c);
        assert_ne!(back, c);
        assert_eq!(t.obj_now(back).controller, owner);
    }
    assert!(t.on_battlefield(queen));
}

// --- Borg Cube ------------------------------------------------------------------------

const CUBE: &str = "Borg Cube";

#[test]
fn borg_cube_has_affinity_for_artifact_creatures() {
    cr!("702.41a", "601.2f");
    ruling!(
        "Borg Cube",
        "Affinity for artifact creatures means \"This spell costs {1} less to cast for each artifact creature you control.\""
    );
    supported(CUBE);
    // {5}{W}{B} with two artifact creatures; a noncreature artifact, a nonartifact creature
    // and an opponent's artifact creature don't count.
    let setup = || {
        let mut t = main_phase(2);
        t.battlefield(P0, "Memnite");
        t.battlefield(P0, "Ornithopter");
        t.battlefield(P0, "Mind Stone");
        t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P1, "Memnite");
        for id in t.g.permanents().map(|o| o.id).collect::<Vec<_>>() {
            t.g.objects[id.0 as usize].tapped = true;
        }
        let cube = t.hand(P0, CUBE);
        (t, cube)
    };
    let (mut t, cube) = setup();
    mana(&mut t, P0, "CCWB");
    assert!(t.cast(P0, cube).try_go().is_err());
    let (mut t, cube) = setup();
    mana(&mut t, P0, "CCCWB");
    t.cast(P0, cube).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield(CUBE).len(), 1);
}

#[test]
fn borg_cube_exiles_a_creature_then_assimilates_it() {
    cr!("701.72b", "607.2a", "608.2c", "115.1");
    let mut t = main_phase(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    // As it enters there's no card exiled with it: it exiles up to one target creature.
    t.answer_targets(P0, &[bears.into()]);
    let cube = t.enter(P0, CUBE);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(bears)), Zone::Exile);
    // Charged, it attacks and assimilates the Bears; the target (still chosen) is unharmed.
    t.g.objects[cube.0 as usize]
        .counters
        .insert("charge".into(), 12);
    t.g.recompute();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.answer_targets(P0, &[giant.into()]);
    t.attack(&[(cube, P1.into())], &[]);
    let b = t.g.current(bears);
    assert_eq!(t.zone(b), Zone::Battlefield);
    assert_eq!(t.obj_now(b).controller, P0);
    assert_eq!(
        (subtypes(&t, b), t.pt(b)),
        (vec!["Borg".to_string()], (3, 3))
    );
    assert!(t.on_battlefield(giant));
    // The next attack has nothing to assimilate, so it exiles the Giant.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.answer_targets(P0, &[giant.into()]);
    t.attack(&[(cube, P1.into())], &[]);
    assert_eq!(t.zone(t.g.current(giant)), Zone::Exile);
    // "Up to one": no target.
    let mut t = main_phase(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[]);
    t.enter(P0, CUBE);
    t.resolve_all();
    assert!(t.on_battlefield(bears));
}

/// P0's Borg Cube, able to attack, with P1's `card` exiled with it, and P1's `more` and Hill
/// Giant.
fn charged_cube(card: &str, more: &str) -> (TestGame, ObjectId, ObjectId, ObjectId) {
    let mut t = main_phase(2);
    let c = t.battlefield(P1, card);
    t.answer_targets(P0, &[c.into()]);
    let cube = t.enter(P0, CUBE);
    t.resolve_all();
    let o = &mut t.g.objects[cube.0 as usize];
    o.counters.insert("charge".into(), 12);
    o.summoning_sick = false;
    t.battlefield(P1, more);
    let giant = t.battlefield(P1, "Hill Giant");
    t.g.recompute();
    (t, cube, c, giant)
}

#[test]
fn borg_cube_exiles_its_target_only_if_it_cant_assimilate() {
    cr!("118.12", "614.17d", "701.72b", "607.2a");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // Containment Priest: "If a nontoken creature would enter and it wasn't cast, exile it
    // instead." The Bears are assimilated all the same, so the target isn't exiled.
    let (mut t, cube, bears, giant) = charged_cube("Grizzly Bears", "Containment Priest");
    let exiled = t.g.current(bears);
    t.answer_targets(P0, &[giant.into()]);
    t.attack(&[(cube, P1.into())], &[]);
    let again = t.g.current(exiled);
    assert_eq!(t.zone(again), Zone::Exile);
    assert_ne!(again, exiled);
    assert!(t.on_battlefield(giant));
    // The Priest exiled them, not the Cube: there's nothing to assimilate the next time.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.answer_targets(P0, &[giant.into()]);
    t.attack(&[(cube, P1.into())], &[]);
    assert_eq!(t.zone(t.g.current(giant)), Zone::Exile);
    assert_eq!(t.g.current(again), again);
    // Worms of the Earth: "Lands can't enter the battlefield." You can't assimilate a Dryad
    // Arbor.
    let (mut t, cube, arbor, giant) = charged_cube("Dryad Arbor", "Worms of the Earth");
    let exiled = t.g.current(arbor);
    t.answer_targets(P0, &[giant.into()]);
    t.attack(&[(cube, P1.into())], &[]);
    assert_eq!(t.g.current(arbor), exiled);
    assert_eq!(t.zone(t.g.current(giant)), Zone::Exile);
}

#[test]
fn borg_cube_doesnt_assimilate_a_card_that_left_exile() {
    // Another card exiled with the Cube remains a choice only while it's a creature card in
    // exile: one that left exile can't be assimilated, so the Cube exiles its target.
    cr!("607.2a", "400.7");
    let mut t = main_phase(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[bears.into()]);
    let cube = t.enter(P0, CUBE);
    t.resolve_all();
    let b = t.g.current(bears);
    t.g.move_object(
        b,
        Zone::Graveyard(P1),
        mtg_engine::events::MoveCause::Effect,
        None,
    );
    let b = t.g.current(b);
    exile(&mut t, b);
    t.g.objects[cube.0 as usize]
        .counters
        .insert("charge".into(), 12);
    t.g.recompute();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.answer_targets(P0, &[giant.into()]);
    t.attack(&[(cube, P1.into())], &[]);
    assert_eq!(t.zone(t.g.current(giant)), Zone::Exile);
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 0);
}

/// Taps `creature` for the station ability of `ship`.
fn station(t: &mut TestGame, ship: ObjectId, creature: ObjectId) {
    t.answer_choose(P0, &[creature.into()]);
    t.activate(P0, ship, 0, &[]).unwrap();
}

#[test]
fn borg_cubes_station_and_station_symbol() {
    cr!("702.184a", "722.2c", "613.4b", "302.6", "205.3g");
    ruling!(
        "Borg Cube",
        "Tap another untapped creature you control: Put a number of charge counters on this permanent equal to the tapped creature's power. Activate only as a sorcery."
    );
    ruling!("Borg Cube", "Each station symbol represents an ability.");
    ruling!(
        "Borg Cube",
        "it's not a creature unless it has the appropriate number of charge counters on it. That card also doesn't have that power and toughness in any zone other than the battlefield."
    );
    ruling!(
        "Borg Cube",
        "it has [abilities] and is a creature with base power and toughness [P/T] in addition to its other types."
    );
    ruling!(
        "Borg Cube",
        "you can still activate its station ability. Adding more charge counters won't give it additional abilities"
    );
    ruling!(
        "Borg Cube",
        "it will be able to attack if it's been under your control continuously since the turn began."
    );
    ruling!(
        "Borg Cube",
        "Spacecraft is an artifact type with no special meaning. It doesn't grant the artifact any intrinsic abilities."
    );
    let mut t = main_phase(2);
    let in_hand = t.hand(P0, CUBE);
    assert_eq!(t.g.obj(in_hand).chars.power, None);
    let cube = t.battlefield(P0, CUBE);
    let thopter = t.battlefield(P0, "Memnite");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let wurms: Vec<_> = (0..3).map(|_| t.battlefield(P0, "Craw Wurm")).collect();
    let flying = |t: &TestGame, id: ObjectId| t.obj_now(id).has_keyword(KeywordKind::Flying);
    assert!(!t.obj_now(cube).chars.is(CardType::Creature));
    assert_eq!(subtypes(&t, cube), ["Spacecraft"]);
    station(&mut t, cube, wurms[0]);
    t.resolve_all();
    assert_eq!(t.counters(cube, "charge"), 6);
    assert!(!t.obj_now(cube).chars.is(CardType::Creature) && !flying(&t, thopter));
    station(&mut t, cube, wurms[1]);
    t.resolve_all();
    assert_eq!(t.counters(cube, "charge"), 12);
    // An artifact creature itself, it flies too; not the Bears.
    assert!(t.obj_now(cube).chars.is(CardType::Creature));
    assert!(t.obj_now(cube).chars.is(CardType::Artifact));
    assert_eq!(t.pt(cube), (6, 6));
    assert!(flying(&t, cube) && flying(&t, thopter) && !flying(&t, bears));
    // More counters.
    station(&mut t, cube, wurms[2]);
    t.resolve_all();
    assert_eq!((t.counters(cube, "charge"), t.pt(cube)), (18, (6, 6)));
    // Under P0's control since the turn began, it attacks the turn it became a creature.
    t.answer_targets(P0, &[]);
    t.attack(&[(cube, P1.into())], &[]);
    assert_eq!(t.life(P1), 20 - 6);
    // A Spacecraft with no text has no abilities.
    let hull = super::basic_effects_common::oracle_card("Empty Hull", "Artifact — Spacecraft", "");
    let hull = t.custom(P0, hull, Zone::Battlefield);
    t.g.recompute();
    assert!(t.obj_now(hull).chars.abilities.is_empty());
}

#[test]
fn borg_cubes_charge_counters_and_tapped_creatures_power() {
    cr!("702.184a", "608.2h", "701.34a", "613.4b");
    ruling!(
        "Borg Cube",
        "if a permanent with station gets charge counters due to some other effect (such as proliferate) or loses charge counters somehow, its abilities change accordingly."
    );
    ruling!(
        "Borg Cube",
        "If that creature isn't on the battlefield at that time, use its power as it last existed on the battlefield."
    );
    ruling!(
        "Borg Cube",
        "it won't use any power and toughness values printed in its text box. Instead, it will use whatever base power and toughness was set by the effect that made it a creature."
    );
    let mut t = main_phase(2);
    let cube = t.battlefield(P0, CUBE);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let giant = t.battlefield(P0, "Hill Giant");
    station(&mut t, cube, wurm);
    t.g.objects[wurm.0 as usize]
        .counters
        .insert("+1/+1".into(), 2);
    t.g.recompute();
    t.resolve_all();
    assert_eq!(t.counters(cube, "charge"), 8);
    // The Giant leaves before the ability resolves: its last power is 3.
    station(&mut t, cube, giant);
    t.g.destroy(giant, None);
    t.resolve_all();
    assert_eq!(t.counters(cube, "charge"), 11);
    let creature = |t: &TestGame| t.obj_now(cube).chars.is(CardType::Creature);
    assert!(!creature(&t));
    // Steady Progress: "Proliferate. / Draw a card."
    let progress = t.hand(P0, "Steady Progress");
    mana(&mut t, P0, "CCU");
    t.answer_choose(P0, &[cube.into()]);
    t.cast(P0, progress).go();
    t.resolve_all();
    assert_eq!(t.counters(cube, "charge"), 12);
    assert!(creature(&t));
    t.g.objects[cube.0 as usize]
        .counters
        .insert("charge".into(), 11);
    t.g.recompute();
    assert!(!creature(&t));
    // March of the Machines makes it 7/7, its mana value, not 6/6.
    t.battlefield(P0, "March of the Machines");
    assert!(creature(&t));
    assert_eq!(t.pt(cube), (7, 7));
}

// --- Scotty, Miracle Worker -----------------------------------------------------------

const SCOTTY: &str = "Scotty, Miracle Worker";

/// Scotty, a Grizzly Bears of P0's, and `card` in P0's graveyard, never cast.
fn scotty(card: &str) -> (TestGame, ObjectId, ObjectId) {
    let mut t = main_phase(2);
    t.battlefield(P0, SCOTTY);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let c = t.graveyard(P0, card);
    (t, c, bears)
}

#[test]
fn scotty_gives_cards_in_your_graveyard_beam_me_up() {
    cr!("702.196a", "118.9", "601.2f", "202.3");
    ruling!(
        "Scotty, Miracle Worker",
        "\"Beam me up [cost]\" means \"You may cast this card from your graveyard by paying [cost] and returning a creature you control to its owner's hand rather than paying its mana cost\""
    );
    ruling!(
        "Scotty, Miracle Worker",
        "You can cast a spell using beam me up even if it was somehow put into your graveyard without having been cast."
    );
    ruling!(
        "Scotty, Miracle Worker",
        "Scotty can't be returned to your hand to pay the beam me up cost of spells cast with the beam me up ability granted by his ability. He can be returned to your hand to pay the beam me up cost of spells that are cast using their own beam me up abilities."
    );
    supported(SCOTTY);
    // Divination ({2}{U}) for its mana cost and the Bears.
    let (mut t, c, bears) = scotty("Divination");
    mana(&mut t, P0, "CU");
    assert!(t.cast(P0, c).method(BEAM).try_go().is_err());
    let (mut t, c2, bears2) = scotty("Divination");
    let _ = (c, bears);
    let hand = t.hand_size(P0);
    mana(&mut t, P0, "CCU");
    t.cast(P0, c2).method(BEAM).go();
    assert_eq!(t.zone(t.g.current(bears2)), Zone::Hand(P0));
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1 + 2);
    assert!(t.in_exile("Divination"));
    // Scotty can't be returned for it.
    let mut t = main_phase(2);
    let s = t.battlefield(P0, SCOTTY);
    let c = t.graveyard(P0, "Divination");
    mana(&mut t, P0, "CCU");
    assert!(t.cast(P0, c).method(BEAM).try_go().is_err());
    // For Open Communications's own beam me up {2}{U}, he can; {U} is the granted cost, for
    // which he can't.
    let open = t.graveyard(P0, "Open Communications");
    t.answer_choose(P0, &[s.into()]);
    t.cast(P0, open).method(BEAM).go();
    assert_eq!(t.zone(t.g.current(s)), Zone::Hand(P0));
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0);
    // An opponent's Scotty gives P0's cards nothing, nor P0's Scotty P1's.
    let mut t = main_phase(2);
    t.battlefield(P1, SCOTTY);
    t.battlefield(P0, "Grizzly Bears");
    let c = t.graveyard(P0, "Shock");
    mana(&mut t, P0, "R");
    let r = t.cast(P0, c).method(BEAM).targets(&[P1.into()]).try_go();
    assert!(r.is_err());
}

#[test]
fn scottys_spells_are_exiled_even_if_countered() {
    cr!("702.196a", "701.6a", "611.3b");
    interp!("cast-from-graveyard-grant-ends-with-its-source");
    ruling!(
        "Scotty, Miracle Worker",
        "A spell cast using beam me up will always be exiled afterward, whether it resolves, is countered, or leaves the stack in some other way."
    );
    let (mut t, c, _) = scotty("Shock");
    mana(&mut t, P0, "R");
    let spell = t.cast(P0, c).method(BEAM).targets(&[P1.into()]).go();
    let counter = t.hand(P1, "Counterspell");
    mana(&mut t, P1, "UU");
    t.g.turn.priority = Some(P1);
    t.cast(P1, counter).target(spell).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    assert!(t.in_exile("Shock") && !t.in_graveyard(P0, "Shock"));
    // Scotty's static ability no longer gives the spell beam me up once Scotty left.
    let (mut t, c, _) = scotty("Shock");
    mana(&mut t, P0, "R");
    t.cast(P0, c).method(BEAM).targets(&[P1.into()]).go();
    let s = t.named_on_battlefield(SCOTTY)[0];
    t.g.destroy(s, None);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    assert!(t.in_graveyard(P0, "Shock") && !t.in_exile("Shock"));
}

#[test]
fn scottys_beam_me_up_works_in_your_main_phase_and_keeps_timing_rules() {
    cr!("702.196a", "307.1", "117.1a", "117.3b", "505.1");
    ruling!(
        "Scotty, Miracle Worker",
        "you can cast a sorcery using beam me up only when you could normally cast a sorcery."
    );
    ruling!(
        "Scotty, Miracle Worker",
        "If a card with beam me up is put into your graveyard during your turn, you can cast it if it's legal to do so before any other player can take any actions."
    );
    let cast = |t: &mut TestGame, c: ObjectId| {
        mana(t, P0, "CCCRU");
        let tg: Vec<Entity> = if t.g.obj(c).name() == "Shock" {
            vec![P1.into()]
        } else {
            vec![]
        };
        let r = t.cast(P0, c).method(BEAM).targets(&tg).try_go();
        t.clear_answers();
        r.is_ok()
    };
    // Not in P0's upkeep or combat, nor on P1's turn; in the postcombat main phase too.
    for (p, step, ok) in [
        (P0, Step::Upkeep, false),
        (P0, Step::BeginningOfCombat, false),
        (P0, Step::PostcombatMain, true),
        (P1, Step::PrecombatMain, false),
    ] {
        let (mut t, c, _) = scotty("Shock");
        t.set_step(p, step);
        t.g.turn.priority = Some(P0);
        assert_eq!(cast(&mut t, c), ok, "{p:?} {step:?}");
    }
    // With a spell on the stack: an instant card, not a sorcery card.
    for (card, ok) in [("Shock", true), ("Divination", false)] {
        let (mut t, c, _) = scotty(card);
        let first = t.hand(P0, "Lightning Bolt");
        mana(&mut t, P0, "R");
        t.cast(P0, first).targets(&[P1.into()]).go();
        assert_eq!(cast(&mut t, c), ok, "{card}");
    }
    // A Shock cast from the hand resolves; P0 has priority first, and casts it again.
    let (mut t, _, _) = scotty("Forest");
    let shock = t.hand(P0, "Shock");
    mana(&mut t, P0, "R");
    t.cast(P0, shock).targets(&[P1.into()]).go();
    t.resolve();
    assert_eq!(t.g.turn.priority, Some(P0));
    let again = t.g.current(shock);
    assert!(cast(&mut t, again));
    t.resolve_all();
    assert_eq!(t.life(P1), 20 - 4);
}

#[test]
fn scottys_beam_me_up_cost_is_increased_and_reduced_and_only_for_instants_and_sorceries() {
    cr!("702.196a", "601.2f", "202.3");
    ruling!(
        "Scotty, Miracle Worker",
        "start with the mana cost or alternative cost (such as a beam me up cost) you're paying, add any cost increases, then apply any cost reductions. The mana value of the spell is determined only by its mana cost"
    );
    // Thalia, Guardian of Thraben: "Noncreature spells cost {1} more to cast."
    let (mut t, c, _) = scotty("Shock");
    t.battlefield(P1, "Thalia, Guardian of Thraben");
    mana(&mut t, P0, "R");
    let r = t.cast(P0, c).method(BEAM).targets(&[P1.into()]).try_go();
    assert!(r.is_err());
    let (mut t, c, _) = scotty("Shock");
    t.battlefield(P1, "Thalia, Guardian of Thraben");
    mana(&mut t, P0, "CR");
    let s = t.cast(P0, c).method(BEAM).targets(&[P1.into()]).go();
    assert_eq!(t.g.obj(s).chars.mana_value(), 1);
    // Goblin Electromancer: "Instant and sorcery spells you cast cost {1} less to cast."
    let (mut t, c, bears) = scotty("Divination");
    t.battlefield(P0, "Goblin Electromancer");
    mana(&mut t, P0, "CU");
    t.answer_choose(P0, &[bears.into()]);
    let s = t.cast(P0, c).method(BEAM).go();
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0);
    assert_eq!(t.g.obj(s).chars.mana_value(), 3);
    // Both, for {R}: {1} more, then {1} less.
    let (mut t, c, bears) = scotty("Shock");
    t.battlefield(P1, "Thalia, Guardian of Thraben");
    t.battlefield(P0, "Goblin Electromancer");
    mana(&mut t, P0, "R");
    t.answer_choose(P0, &[bears.into()]);
    let r = t.cast(P0, c).method(BEAM).targets(&[P1.into()]).try_go();
    assert!(r.is_ok());
    // A creature card has beam me up, but wouldn't be an instant or sorcery spell; nor is a
    // land card castable.
    for card in ["Hill Giant", "Forest"] {
        let (mut t, c, _) = scotty(card);
        mana(&mut t, P0, "CCCR");
        assert!(t.cast(P0, c).method(BEAM).try_go().is_err(), "{card}");
    }
}

#[test]
fn scottys_beam_me_up_casts_a_half_an_adventure_or_an_omen_for_its_own_mana_cost() {
    cr!("702.196a", "709.3a", "716.3a", "716.3d", "721.3a");
    // Fire // Ice: Ice ({1}{U}) alone, for {1}{U}. It taps the Hill Giant and draws a card.
    let (mut t, c, bears) = scotty("Fire // Ice");
    let giant = t.battlefield(P1, "Hill Giant");
    mana(&mut t, P0, "CU");
    t.answer_choose(P0, &[bears.into()]);
    let ice = t.cast(P0, c).method(BEAM).target(giant).go();
    assert_eq!(t.g.obj(ice).name(), "Ice");
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert!(t.obj_now(giant).tapped && t.hand_size(P0) == hand + 1);
    assert!(t.in_exile("Fire // Ice"));
    // Bonecrusher Giant // Stomp: the card is a creature card, Stomp ({1}{R}) an instant.
    // Exiled by either effect, it's on an adventure: the Giant can be cast.
    let (mut t, c, bears) = scotty("Bonecrusher Giant // Stomp");
    mana(&mut t, P0, "CCR");
    t.answer_choose(P0, &[bears.into()]);
    let stomp = t.cast(P0, c).method(BEAM).targets(&[P1.into()]).go();
    assert_eq!(t.g.obj(stomp).name(), "Stomp");
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 1);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    let c = t.g.current(c);
    assert_eq!(t.zone(c), Zone::Exile);
    mana(&mut t, P0, "CR");
    t.cast(P0, c).go();
    t.resolve_all();
    assert!(t.on_battlefield(t.g.current(c)));
    // Lindblum // Mage Siege ({2}{R}): a land card with an instant Adventure; the land can be
    // played afterwards.
    let (mut t, c, bears) = scotty("Lindblum, Industrial Regency // Mage Siege");
    mana(&mut t, P0, "CCR");
    t.answer_choose(P0, &[bears.into()]);
    let siege = t.cast(P0, c).method(BEAM).go();
    assert_eq!(t.g.obj(siege).name(), "Mage Siege");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Wizard Token").len(), 1);
    let c = t.g.current(c);
    t.play_land(P0, c).unwrap();
    assert!(t.on_battlefield(t.g.current(c)));
    // Riling Dawnbreaker // Signaling Roar ({1}{W}): a creature card with a sorcery Omen, which
    // is exiled instead of being shuffled into the library.
    let (mut t, c, bears) = scotty("Riling Dawnbreaker // Signaling Roar");
    mana(&mut t, P0, "CW");
    t.answer_choose(P0, &[bears.into()]);
    let roar = t.cast(P0, c).method(BEAM).go();
    assert_eq!(t.g.obj(roar).name(), "Signaling Roar");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Soldier Token").len(), 1);
    assert_eq!(t.zone(t.g.current(c)), Zone::Exile);
}

// --- The Caretaker --------------------------------------------------------------------

const CARETAKER: &str = "The Caretaker";

/// P0 casts Boros Charm for 4 damage to P1.
fn charm(t: &mut TestGame) -> ObjectId {
    let c = t.hand(P0, "Boros Charm");
    mana(t, P0, "RW");
    t.cast(P0, c).modes(&[0]).targets(&[P1.into()]).go()
}

/// The Caretaker of P0's, and P1's library: Forest, then `card`.
fn caretaker(card: &str) -> (TestGame, ObjectId, ObjectId) {
    let mut t = main_phase(2);
    t.battlefield(P0, CARETAKER);
    let c = t.library_top(P1, card);
    let forest = t.library_top(P1, "Forest");
    (t, c, forest)
}

#[test]
fn the_caretaker_casts_an_opponents_card_if_you_faced_a_dilemma() {
    cr!("700.17", "603.4", "603.2b", "608.2g", "118.9");
    ruling!(
        "The Caretaker",
        "As long as you choose one or more modes for a spell or ability, you've faced a dilemma. It doesn't matter if that spell or ability goes on to resolve or not."
    );
    ruling!(
        "The Caretaker",
        "You choose whether to cast the nonland card as The Caretaker's last ability resolves. You can't wait to cast it later in the turn. Timing restrictions based on the card's types are ignored."
    );
    ruling!(
        "The Caretaker",
        "A spell or ability is modal if it has two or more options in a bulleted list and instructions for a player to choose a number of those options"
    );
    supported(CARETAKER);
    let (mut t, bears, forest) = caretaker("Grizzly Bears");
    // The modal spell is countered: a dilemma all the same.
    let spell = charm(&mut t);
    assert!(t.g.counter(spell, None));
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    let b = t.g.current(bears);
    assert_eq!(t.zone(b), Zone::Battlefield);
    assert_eq!((t.obj_now(b).controller, t.obj_now(b).owner), (P0, P1));
    assert_eq!(t.zone(t.g.current(forest)), Zone::Exile);
    // Declined: it stays in exile, and can't be cast later.
    let (mut t, bears, _) = caretaker("Grizzly Bears");
    charm(&mut t);
    t.answer_yes(P0, false);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let b = t.g.current(bears);
    assert_eq!(t.zone(b), Zone::Exile);
    mana(&mut t, P0, "GG");
    assert!(t.cast(P0, b).try_go().is_err());
}

#[test]
fn choosing_no_modes_isnt_facing_a_dilemma() {
    cr!("700.17", "603.4", "700.2");
    ruling!(
        "The Caretaker",
        "If a player chooses no modes for a spell or ability, the player did not face a dilemma."
    );
    // Sawblade Slinger: "When this creature enters, choose up to one — / • Destroy target
    // artifact an opponent controls. / • This creature fights target Zombie an opponent
    // controls." With no artifact or Zombie; none chosen; the first one.
    for (artifact, modes, dilemma) in [
        (false, None, false),
        (true, Some(vec![]), false),
        (true, Some(vec![0]), true),
    ] {
        let mut t = main_phase(2);
        t.battlefield(P0, CARETAKER);
        if artifact {
            t.battlefield(P1, "Sol Ring");
        }
        if let Some(m) = &modes {
            t.answer(P0, DecisionKind::Modes, Answer::Indices(m.clone()));
        }
        t.enter(P0, "Sawblade Slinger");
        t.resolve_all();
        assert_eq!(t.in_graveyard(P1, "Sol Ring"), dilemma, "{modes:?}");
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(dilemma), "{modes:?}");
    }
}

#[test]
fn the_caretaker_needs_a_dilemma_faced_before_the_end_step() {
    cr!("603.4", "700.17", "700.2");
    ruling!(
        "The Caretaker",
        "Casting a modal spell or activating a modal ability during your end step won't cause the ability to trigger."
    );
    ruling!(
        "The Caretaker",
        "Modal spells and cards with modal abilities printed prior to the Khans of Tarkir release didn't use bulleted lists for the modes; these cards have received errata in the Oracle card reference."
    );
    // No dilemma: no trigger; and one faced during the end step is too late.
    let (mut t, bears, _) = caretaker("Grizzly Bears");
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    charm(&mut t);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(bears)), Zone::Library(P1));
    // An opponent's dilemma isn't P0's.
    let (mut t, _, _) = caretaker("Grizzly Bears");
    let c = t.hand(P1, "Boros Charm");
    mana(&mut t, P1, "RW");
    t.g.turn.priority = Some(P1);
    t.cast(P1, c).modes(&[0]).targets(&[P0.into()]).go();
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    // Each end step: P0's dilemma on P1's turn. Healing Salve, printed before Khans of
    // Tarkir, is modal by its Oracle text.
    let (mut t, bears, _) = caretaker("Grizzly Bears");
    t.advance_to(P1, Step::PrecombatMain);
    let salve = t.hand(P0, "Healing Salve");
    mana(&mut t, P0, "W");
    t.g.turn.priority = Some(P0);
    t.cast(P0, salve).modes(&[0]).targets(&[P0.into()]).go();
    t.answer_yes(P0, true);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert_eq!(t.life(P0), 20 + 3);
    assert_eq!(t.zone(t.g.current(bears)), Zone::Battlefield);
}

#[test]
fn the_caretaker_has_vigilance_and_ward() {
    cr!("702.20b", "702.21a");
    let mut t = main_phase(2);
    let c = t.battlefield(P0, CARETAKER);
    t.attack(&[(c, P1.into())], &[]);
    assert!(!t.obj_now(c).tapped);
    assert_eq!(t.life(P1), 20 - 5);
    let bolt = t.hand(P1, "Lightning Bolt");
    mana(&mut t, P1, "R");
    t.g.turn.priority = Some(P1);
    t.cast(P1, bolt).target(c).go();
    t.resolve_all();
    // Ward {2} unpaid: countered.
    assert_eq!(t.obj_now(c).damage, 0);
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
}

// --- Captain Benjamin Sisko -----------------------------------------------------------

const SISKO: &str = "Captain Benjamin Sisko";

#[test]
fn sisko_creates_an_officer_for_each_dilemma() {
    cr!("700.17", "111.1", "603.2b");
    ruling!(
        "Captain Benjamin Sisko",
        "If a player chooses more than one mode for a spell or ability, that player still faced only one dilemma."
    );
    supported(SISKO);
    let officers = |t: &TestGame| t.named_on_battlefield("Officer Token").len();
    let mut t = main_phase(2);
    t.battlefield(P0, SISKO);
    charm(&mut t);
    t.resolve_all();
    // Kolaghan's Command: "Choose two —": one dilemma.
    let command = t.hand(P0, "Kolaghan's Command");
    mana(&mut t, P0, "CBR");
    t.cast(P0, command)
        .modes(&[1, 3])
        .target(P1)
        .target(P1)
        .go();
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(officers(&t), 2);
    let token = t.named_on_battlefield("Officer Token")[0];
    assert_eq!(t.pt(token), (1, 1));
    assert_eq!(subtypes(&t, token), ["Officer"]);
    assert_eq!(t.obj_now(token).chars.colors, ColorSet::single(Color::Red));
    // Only at the beginning of P0's end step, and for that turn's dilemmas.
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert_eq!(officers(&t), 2);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(officers(&t), 2);
}

#[test]
fn siskos_last_ability_casts_spells_by_the_number_of_officers() {
    cr!("608.2g", "601.3e", "202.3e", "302.6");
    ruling!(
        "Captain Benjamin Sisko",
        "You choose whether to cast spells from among the exiled cards as Captain Sisko's last ability resolves. You can't wait to cast them later in the turn. Timing restrictions based on the cards' types are ignored."
    );
    // Officers: Sisko and Worf, Son of Mogh. Mana value 2 or less.
    let setup = |sick: bool| {
        let mut t = main_phase(2);
        let s = if sick {
            t.battlefield_sick(P0, SISKO)
        } else {
            t.battlefield(P0, SISKO)
        };
        t.battlefield(P0, "Worf, Son of Mogh");
        mana(&mut t, P0, "CCWUBRG");
        (t, s)
    };
    let (mut t, s) = setup(false);
    let deep = t.library_top(P0, "Shock");
    let forest = t.library_top(P0, "Forest");
    let divination = t.library_top(P0, "Divination");
    let bears = t.library_top(P0, "Grizzly Bears");
    let blaze = t.library_top(P0, "Blaze");
    let memnite = t.library_top(P0, "Memnite");
    t.activate(P0, s, 0, &[]).unwrap();
    assert!(t.obj_now(s).tapped);
    t.answer_choose_moved(P0, &[bears.into(), memnite.into()]);
    t.resolve_all();
    // The Shock isn't among them; Divination and the Forest weren't offered.
    let offered = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseEntities { candidates, .. } => Some(candidates.len()),
        _ => None,
    });
    assert_eq!(offered, Some(3));
    let zone = |t: &TestGame, c: ObjectId| t.zone(t.g.current(c));
    assert_eq!(zone(&t, bears), Zone::Battlefield);
    assert_eq!(zone(&t, memnite), Zone::Battlefield);
    // Mana value 3, a land, and one not cast: exiled. The sixth card stays.
    for c in [divination, forest, blaze] {
        assert_eq!(zone(&t, c), Zone::Exile);
    }
    assert_eq!(zone(&t, deep), Zone::Library(P0));
    // The Blaze can't be cast later.
    mana(&mut t, P0, "CR");
    let b = t.g.current(blaze);
    assert!(t.cast(P0, b).x(1).targets(&[P1.into()]).try_go().is_err());
    // {T} in the cost: not the turn it came under P0's control (CR 302.6).
    let (mut t, s) = setup(true);
    assert!(t.activate(P0, s, 0, &[]).is_err());
}

#[test]
fn a_dilemma_trigger_resolves_before_the_modal_spell_even_if_its_countered() {
    cr!("700.17", "603.3b", "701.6a");
    ruling!(
        "Melkotian Adjudicator",
        "An ability that triggers whenever a player faces a dilemma will resolve before the spell or ability that caused it to trigger. It resolves even if that spell or ability is countered or otherwise leaves the stack without resolving."
    );
    // "Whenever you face a dilemma, put a +1/+1 counter on this creature."
    let mut t = main_phase(2);
    let adjudicator = t.battlefield(P0, "Melkotian Adjudicator");
    let spell = charm(&mut t);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    assert_eq!((t.counters(adjudicator, P1P1), t.life(P1)), (1, 20));
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    // Countered with the trigger still on the stack.
    let spell2 = charm(&mut t);
    assert_ne!(spell, spell2);
    t.settle();
    assert!(t.g.counter(spell2, None));
    t.resolve_all();
    assert_eq!((t.counters(adjudicator, P1P1), t.life(P1)), (2, 16));
}
