//! Notes on cards of Mystery Booster Commander Edition and Reality Fracture (item
//! rulings-notes-4): which abilities are mana abilities, activated and triggered.

use crate::r_notes1_common::*;
use crate::r_p107_common::act;
use crate::r_s01_common::supported;
use crate::r_s02_common::can_activate;
use crate::r_s05_common::{enter, move_to, tokens_with_subtype};
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s07_common::cast_methods;
use crate::r_s13_common::add;
use crate::r_s25_common::{abilities_from, cast_new};
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// What is in P0's mana pool, emptied afterwards.
fn take(t: &mut TestGame) -> u32 {
    let n = mana_left(t, P0);
    only_mana(t, P0, "");
    n
}

// --- Autumn Willow ---------------------------------------------------------------------------------

const WILLOW: &str = "Autumn Willow, Harmony";

/// Autumn Willow under P0's control with her Forest Dryad, which has been there for a turn.
fn willow() -> (TestGame, ObjectId, ObjectId) {
    supported(WILLOW);
    let mut t = TestGame::new(2);
    let willow = enter(&mut t, P0, WILLOW);
    t.resolve_all();
    let dryad = tokens_with_subtype(&t, P0, "Dryad")[0];
    assert!(!can_activate(&mut t, P0, dryad), "summoning sick");
    t.g.objects[dryad.0 as usize].summoning_sick = false;
    (t, willow, dryad)
}

#[test]
fn autumn_willows_mana_is_there_at_once() {
    cr!("605.1b", "605.3b", "605.4a", "106.12", "106.12a", "605.3a");
    release_note!("Autumn Willow, Harmony", "0fb9561b");
    let (mut t, willow, dryad) = willow();
    t.activate(P0, dryad, 0, &[]).unwrap();
    assert_eq!((mana_left(&t, P0), t.stack_len()), (2, 0));
    t.settle();
    assert_eq!((take(&mut t), t.stack_len()), (2, 0));
    assert_eq!(waiting(&t, willow), 0);
    // In the middle of paying for a spell it's as good: {1}{G} from the Dryad alone.
    t.g.untap(dryad);
    let bears = t.hand(P0, "Grizzly Bears");
    assert!(!cast_methods(&mut t, P0, bears).is_empty());
    t.cast(P0, bears).go();
    assert!(tapped(&t, dryad));
    assert_eq!((mana_left(&t, P0), t.stack_len()), (0, 1));
    t.resolve_all();
    assert!(t.on_battlefield(bears));
    // {1}{G}{G} isn't, {1}{G}{G} with a Forest is.
    t.g.untap(dryad);
    let knight = t.hand(P0, "Centaur Courser");
    let small = t.hand(P0, "Trained Armodon");
    for c in [knight, small] {
        assert!(cast_methods(&mut t, P0, c).is_empty());
    }
    t.battlefield(P0, "Forest");
    t.cast(P0, small).go();
    assert_eq!(mana_left(&t, P0), 0);
}

#[test]
fn autumn_willow_wants_a_land_creatures_own_tap_ability() {
    cr!("106.12", "106.12a", "605.1a", "605.5a");
    release_note!("Autumn Willow, Harmony", "9dbff884");
    const ASHAYA: &str = "Ashaya, Soul of the Wild";
    // The Dryad is tapped to activate another permanent's mana ability.
    for name in ["Holdout Settlement", "Jaspera Sentinel"] {
        let (mut t, _, dryad) = willow();
        let other = t.battlefield(P0, name);
        t.answer_choose(P0, &[e(dryad)]);
        activate_containing(&mut t, P0, other, "untapped creature you control").unwrap();
        assert!(tapped(&t, dryad) && tapped(&t, other), "{name}");
        assert_eq!(take(&mut t), 1, "{name}");
    }
    // With Ashaya, the creature cards are Forest lands too. An ability that taps creatures, or
    // sacrifices one, without {T} isn't tapping for mana, though its source is a land creature
    // and land creatures are tapped.
    let (mut t, _, dryad) = willow();
    t.battlefield(P0, ASHAYA);
    let druid = t.battlefield(P0, "Heritage Druid");
    let elf = t.battlefield(P0, "Llanowar Elves");
    let elf2 = t.battlefield(P0, "Llanowar Elves");
    t.answer_choose(P0, &[e(druid), e(elf), e(elf2)]);
    activate_containing(&mut t, P0, druid, "Tap three untapped Elves").unwrap();
    assert!([druid, elf, elf2].iter().all(|c| tapped(&t, *c)));
    assert_eq!(take(&mut t), 3);
    let cantor = t.battlefield(P0, "Wild Cantor");
    activate_containing(&mut t, P0, cantor, "Sacrifice").unwrap();
    assert_eq!(take(&mut t), 1);
    // Jaspera Sentinel's has {T}, and the Sentinel is a land creature now: once, not twice.
    let sentinel = t.battlefield(P0, "Jaspera Sentinel");
    t.answer_choose(P0, &[e(dryad)]);
    activate_containing(&mut t, P0, sentinel, "untapped creature you control").unwrap();
    assert!(tapped(&t, dryad));
    assert_eq!(take(&mut t), 2);
    // Once for an ability that adds two mana, and for one whose source is sacrificed for it.
    let myr = t.battlefield(P0, "Palladium Myr");
    activate_containing(&mut t, P0, myr, "Add {C}{C}").unwrap();
    assert_eq!(take(&mut t), 3);
    let thrull = t.battlefield(P0, "Basal Thrull");
    activate_containing(&mut t, P0, thrull, "Sacrifice").unwrap();
    assert!(!t.on_battlefield(thrull));
    assert_eq!(take(&mut t), 3);
    // An ability with a target isn't a mana ability.
    let shaman = t.battlefield(P0, "Deathrite Shaman");
    let land = t.graveyard(P1, "Wastes");
    act(&mut t, P0, shaman, "land card", &[e(land)]).unwrap();
    assert_eq!((mana_left(&t, P0), t.stack_len()), (0, 1));
    t.resolve_all();
    assert_eq!(take(&mut t), 1);
    // No mana, no trigger: Viridian Joiner with no power.
    let joiner = t.battlefield(P0, "Viridian Joiner");
    attach_new(&mut t, P1, "Weakness", e(joiner));
    assert_eq!(t.pt(joiner).0, -1);
    activate_containing(&mut t, P0, joiner, "Add an amount").unwrap();
    assert_eq!((take(&mut t), t.stack_len()), (0, 0));
}

#[test]
fn autumn_willow_and_other_things_about_mana() {
    cr!("106.12a", "106.12b", "605.4a", "603.2");
    let (mut t, first, dryad) = willow();
    // A granted ability with {T}; a land that is no creature; another player's land creature.
    t.battlefield(P0, "Cryptolith Rite");
    activate_containing(&mut t, P0, dryad, "any color").unwrap();
    assert_eq!(take(&mut t), 2);
    let forest = t.battlefield(P0, "Forest");
    t.activate(P0, forest, 0, &[]).unwrap();
    assert_eq!(take(&mut t), 1);
    let theirs = t.battlefield(P1, "Dryad Arbor");
    t.activate(P1, theirs, 0, &[]).unwrap();
    assert_eq!((mana_left(&t, P0), mana_left(&t, P1)), (0, 1));
    // Mana Reflection doubles what the Dryad produces, not what Autumn Willow adds.
    t.battlefield(P0, "Mana Reflection");
    t.g.untap(dryad);
    t.activate(P0, dryad, 0, &[]).unwrap();
    assert_eq!(take(&mut t), 3);
    // Two of her (one isn't legendary any more) add one each; without her there's nothing.
    let second = t.battlefield(P0, WILLOW);
    t.g.untap(dryad);
    t.activate(P0, dryad, 0, &[]).unwrap();
    assert_eq!(take(&mut t), 4);
    move_to(&mut t, first, Zone::Exile);
    move_to(&mut t, second, Zone::Exile);
    t.g.untap(dryad);
    t.activate(P0, dryad, 0, &[]).unwrap();
    assert_eq!(take(&mut t), 2);
}

// --- Rikala, Homarid King --------------------------------------------------------------------------

const RIKALA: &str = "Rikala, Homarid King";

/// Goes to P0's next upkeep; Rikala's ability is on the stack.
fn upkeep(t: &mut TestGame, rikala: ObjectId) {
    if t.g.turn.active == P0 {
        t.advance_to(P1, Step::Upkeep);
    }
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(t, rikala), 1);
}

#[test]
fn rikalas_island_mana_is_there_at_once() {
    cr!("605.1b", "605.3b", "605.4a", "106.12a");
    release_note!("Rikala, Homarid King", "f4dc5236");
    supported(RIKALA);
    let mut t = TestGame::new(2);
    let rikala = t.battlefield(P0, RIKALA);
    let island = t.battlefield(P0, "Island");
    for (n, want) in [(2, 1), (1, 2)] {
        add(&mut t, rikala, "tide", n);
        t.g.untap(island);
        t.activate(P0, island, 0, &[]).unwrap();
        assert_eq!((mana_left(&t, P0), t.stack_len()), (want, 0));
        t.settle();
        assert_eq!((take(&mut t), t.stack_len()), (want, 0));
    }
    // As a spell is paid for: {U}{U} from one Island.
    t.g.untap(island);
    let cancel = t.hand(P0, "Counterspell");
    let theirs = cast_rich(&mut t, P1, "Shock", &[P0.into()]);
    t.cast(P0, cancel).target(e(theirs)).go();
    assert!(tapped(&t, island));
    assert_eq!(mana_left(&t, P0), 0);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    // An Island that is tapped for green mana is still an Island; a Forest isn't; nor is P1's
    // Island P0's to tap.
    let trop = t.battlefield(P0, "Tropical Island");
    activate_containing(&mut t, P0, trop, "{G}").unwrap();
    assert_eq!(take(&mut t), 2);
    let forest = t.battlefield(P0, "Forest");
    t.activate(P0, forest, 0, &[]).unwrap();
    assert_eq!(take(&mut t), 1);
    let theirs = t.battlefield(P1, "Island");
    only_mana(&mut t, P1, "");
    t.activate(P1, theirs, 0, &[]).unwrap();
    assert_eq!((mana_left(&t, P0), mana_left(&t, P1)), (0, 1));
}

#[test]
fn the_tide_turns_only_as_rikalas_first_ability_resolves() {
    cr!("608.2c", "701.34a");
    release_note!("Rikala, Homarid King", "07aaff7e");
    let mut t = TestGame::new(2);
    let rikala = t.battlefield(P0, RIKALA);
    let bears = t.battlefield(P0, "Grizzly Bears");
    add(&mut t, rikala, "tide", 3);
    // The fourth, in the main phase: it stays, and counts.
    t.answer_choose(P0, &[e(rikala)]);
    cast_rich(&mut t, P0, "Steady Progress", &[]);
    t.resolve_all();
    assert_eq!(t.counters(rikala, "tide"), 4);
    assert_eq!((t.pt(rikala), t.pt(bears)), ((4, 4), (6, 2)));
    t.advance_to(P1, Step::End);
    t.settle();
    assert_eq!(t.counters(rikala, "tide"), 4);
    // The fifth is put there, and then all go.
    upkeep(&mut t, rikala);
    assert_eq!(t.counters(rikala, "tide"), 4);
    t.resolve_all();
    assert_eq!(t.counters(rikala, "tide"), 0);
    assert_eq!((t.pt(rikala), t.pt(bears)), ((0, 4), (2, 2)));

    // (Counters before, another permanent, proliferated in response, counters afterwards.)
    for (before, other, respond, after) in [
        (2, None, false, 3),
        (2, None, true, 0),
        (2, Some("Doubling Season"), false, 0),
        (1, Some("Doubling Season"), false, 3),
        // No counter is put on Rikala, and there are four.
        (4, Some("Solemnity"), false, 0),
        (3, Some("Solemnity"), false, 3),
    ] {
        let case = format!("{before} {other:?} {respond}");
        let mut t = TestGame::new(2);
        let rikala = t.battlefield(P0, RIKALA);
        add(&mut t, rikala, "tide", before);
        upkeep(&mut t, rikala);
        if let Some(name) = other {
            t.battlefield(P0, name);
        }
        if respond {
            t.answer_choose(P0, &[e(rikala)]);
            cast_rich(&mut t, P0, "Steady Progress", &[]);
            t.resolve();
            assert_eq!(t.counters(rikala, "tide"), before + 1);
        }
        t.resolve_all();
        assert_eq!(t.counters(rikala, "tide"), after, "{case}");
    }
}

// --- Thomil, the Destroyer -------------------------------------------------------------------------

const THOMIL: &str = "Thomil, the Destroyer";

#[test]
fn thomils_mana_comes_from_an_ability_on_the_stack() {
    cr!("605.1a", "606.3", "608.2d");
    release_note!("Thomil, the Destroyer", "5fe75d21");
    supported(THOMIL);
    // (A creature to sacrifice, one that can't be, P0 wants to, P1 counters the ability.)
    for (creature, stuck, yes, countered) in [
        (true, false, true, false),
        (true, false, false, false),
        (true, false, true, true),
        (false, false, true, false),
        (false, true, true, false),
    ] {
        let case = format!("{creature} {stuck} {yes} {countered}");
        let mut t = TestGame::new(2);
        let thomil = t.battlefield(P0, THOMIL);
        let bears = creature.then(|| t.battlefield(P0, "Grizzly Bears"));
        if stuck {
            let giant = t.battlefield(P0, "Hill Giant");
            attach_new(&mut t, P0, "Assault Suit", e(giant));
        }
        // It can't pay for a spell.
        let ritual = t.hand(P0, "Hypnotic Specter");
        assert!(cast_methods(&mut t, P0, ritual).is_empty(), "{case}");
        activate_containing(&mut t, P0, thomil, "add {B}{B}{B}").unwrap();
        assert_eq!((mana_left(&t, P0), t.stack_len()), (0, 1), "{case}");
        assert!(bears.is_none_or(|b| t.on_battlefield(b)), "{case}");
        if countered {
            let ability = abilities_from(&t, thomil)[0];
            cast_rich(&mut t, P1, "Stifle", &[e(ability)]);
            t.resolve();
            assert_eq!(t.stack_len(), 0);
        }
        let from = t.asked().len();
        t.answer_yes(P0, yes);
        t.resolve_all();
        let mana = creature && yes && !countered;
        assert_eq!(mana_left(&t, P0), if mana { 3 } else { 0 }, "{case}");
        if let Some(b) = bears {
            assert_eq!(t.on_battlefield(b), !mana, "{case}");
        } else {
            assert!(yes_no(&t, P0, from).is_empty(), "nothing to sacrifice");
        }
        assert_eq!(
            t.named_on_battlefield("Hill Giant").len(),
            usize::from(stuck)
        );
        // The mana is there for a spell, in this phase.
        assert_eq!(!cast_methods(&mut t, P0, ritual).is_empty(), mana, "{case}");
        // A loyalty ability is activated once a turn, whatever it did.
        assert!(!can_activate(&mut t, P0, thomil), "{case}");
    }
}

// --- Sublime Epiphany ------------------------------------------------------------------------------

const EPIPHANY: &str = "Sublime Epiphany";

/// The modes P1 could choose since `from`.
fn modes_offered(t: &TestGame, from: usize) -> Vec<usize> {
    (t.offered_since(from).iter())
        .find_map(|(p, d)| match d {
            Decision::ChooseModes { available, .. } if *p == P1 => Some(available.clone()),
            _ => None,
        })
        .expect("the modes")
}

/// P1 casts Sublime Epiphany for its second mode, targeting the ability of `source` on the
/// stack, and it resolves.
fn epiphany(t: &mut TestGame, source: ObjectId) {
    let waiting = abilities_from(t, source);
    assert_eq!(waiting.len(), 1, "one ability on the stack");
    rich(t, P1);
    let card = t.hand(P1, EPIPHANY);
    t.cast(P1, card).modes(&[1]).target(e(waiting[0])).go();
    t.resolve();
    only_mana(t, P1, "");
    assert!(abilities_from(t, source).is_empty());
}

#[test]
fn sublime_epiphany_counters_no_mana_ability_but_others_that_give_mana() {
    cr!("605.1a", "605.1b", "605.3b", "605.4a", "605.5a", "606.2", "700.2a");
    release_note!("Sublime Epiphany", "2f1f5809");
    supported(EPIPHANY);
    // Mana abilities, activated and triggered: they are over before anyone could counter them,
    // and with nothing else there the mode can't be chosen.
    let mut t = TestGame::new(2);
    let forest = t.battlefield(P0, "Forest");
    attach_new(&mut t, P0, "Wild Growth", e(forest));
    let bird = t.battlefield(P0, "Birds of Paradise");
    t.activate(P0, forest, 0, &[]).unwrap();
    t.activate(P0, bird, 0, &[]).unwrap();
    t.settle();
    assert_eq!((mana_left(&t, P0), t.stack_len()), (3, 0));
    rich(&mut t, P1);
    let card = t.hand(P1, EPIPHANY);
    let from = t.asked().len();
    let spell = t.cast(P1, card).modes(&[4]).target(P1).go();
    assert!(!modes_offered(&t, from).contains(&1));
    move_to(&mut t, spell, Zone::Exile);

    // An activated ability with a target, a loyalty ability, one that draws a card, one that
    // mills one: each on the stack, and countered; no mana.
    type Setup = fn(&mut TestGame) -> ObjectId;
    let cases: [(&str, Setup); 5] = [
        ("Deathrite Shaman", |t| {
            let land = t.graveyard(P1, "Wastes");
            let id = t.battlefield(P0, "Deathrite Shaman");
            act(t, P0, id, "land card", &[e(land)]).unwrap();
            id
        }),
        ("Chandra, Torch of Defiance", |t| {
            let id = t.battlefield(P0, "Chandra, Torch of Defiance");
            activate_containing(t, P0, id, "Add {R}{R}").unwrap();
            id
        }),
        ("Chromatic Sphere", |t| {
            let id = t.battlefield(P0, "Chromatic Sphere");
            only_mana(t, P0, "C");
            activate_containing(t, P0, id, "Draw a card").unwrap();
            id
        }),
        ("Millikin", |t| {
            let id = t.battlefield(P0, "Millikin");
            activate_containing(t, P0, id, "Mill").unwrap();
            id
        }),
        // A triggered ability that gives mana, but not for mana.
        ("Priest of Gix", |t| enter(t, P0, "Priest of Gix")),
    ];
    for (name, setup) in cases {
        for countered in [true, false] {
            let mut t = TestGame::new(2);
            let hand = t.hand_size(P0);
            let source = setup(&mut t);
            assert_eq!(mana_left(&t, P0), 0, "{name}");
            if countered {
                epiphany(&mut t, source);
            }
            t.resolve_all();
            let mana = mana_left(&t, P0);
            assert_eq!(mana > 0, !countered, "{name}");
            let drawn = usize::from(name == "Chromatic Sphere" && !countered);
            assert_eq!(t.hand_size(P0), hand + drawn, "{name}");
        }
    }
    // Chromatic Star's mana comes from a mana ability; its card from another ability.
    let mut t = TestGame::new(2);
    let star = t.battlefield(P0, "Chromatic Star");
    only_mana(&mut t, P0, "C");
    t.activate(P0, star, 0, &[]).unwrap();
    t.settle();
    assert_eq!(mana_left(&t, P0), 1);
    let hand = t.hand_size(P0);
    epiphany(&mut t, star);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand);
    // Triggered by a mana ability, but giving no mana.
    let mut t = TestGame::new(2);
    let barbs = t.battlefield(P0, "Manabarbs");
    let forest = t.battlefield(P0, "Forest");
    t.activate(P0, forest, 0, &[]).unwrap();
    t.settle();
    assert_eq!(mana_left(&t, P0), 1);
    epiphany(&mut t, barbs);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    // A spell isn't an ability.
    cast_new(&mut t, P0, "Shock", &[P1.into()]);
    rich(&mut t, P1);
    let card = t.hand(P1, EPIPHANY);
    let from = t.asked().len();
    t.cast(P1, card).modes(&[4]).target(P1).go();
    let offered = modes_offered(&t, from);
    assert!(offered.contains(&0) && !offered.contains(&1));
}
