//! CR 605.3a, 601.2g–h, 118.3: a mana ability whose cost doesn't tap or sacrifice its
//! permanent (Ashnod's Altar's "Sacrifice a creature: Add {C}{C}.") can be activated again
//! while a cost is being paid, as long as its cost can be paid. The automatic payment
//! (`automatic-mana-payment`) plans such an ability once per activation the payment needs,
//! and what all the planned activations sacrifice between them must be distinct objects.

use crate::r105_util::card_from_text;
use mtg_engine::decision::Action;
use mtg_engine::mana::{ManaCost, ManaType, SpendContext};
use mtg_engine::mana_abilities::{pay_mana, plan_payment};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::time::{Duration, Instant};

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Whether casting `card` is among `p`'s legal actions.
fn offered(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    let card = t.g.current(card);
    t.g.legal_actions(p).contains(&Action::Cast {
        card,
        method: CastMethod::Normal,
    })
}

fn on_stack(t: &TestGame, name: &str) -> bool {
    t.g.stack
        .iter()
        .any(|id| t.g.obj(*id).chars.name.as_str() == name)
}

/// Whether P0 can pay `cost`: a payment is planned exactly when the cost is paid.
fn pays(t: &TestGame, cost: &str) -> bool {
    let cost = ManaCost::parse(cost).unwrap();
    let spend = SpendContext::default();
    let planned = plan_payment(&t.g, P0, &cost, &spend, None).is_some();
    let paid = pay_mana(&mut t.g.clone(), P0, &cost, &spend, None).is_some();
    assert_eq!(planned, paid);
    planned
}

#[test]
fn ashnods_altar_is_activated_once_per_creature_to_pay_four() {
    cr!("605.3a", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    let mut t = main_phase();
    t.battlefield(P0, "Ashnod's Altar");
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Grizzly Bears");
    let tome = t.hand(P0, "Jayemdae Tome");
    assert!(offered(&mut t, P0, tome));
    t.cast(P0, tome).go();
    assert!(on_stack(&t, "Jayemdae Tome"));
    assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

#[test]
fn two_creatures_pay_for_four_activations_of_two_altars_at_most_two() {
    cr!("605.3a", "118.3", "601.2h");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Ashnod's Altar ({C}{C}) and Phyrexian Altar (one mana of any color) both sacrifice a
    // creature: with two creatures, two activations between them, so {4} and not {5}.
    let mut t = main_phase();
    t.battlefield(P0, "Ashnod's Altar");
    t.battlefield(P0, "Phyrexian Altar");
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Grizzly Bears");
    let golem = t.hand(P0, "Precursor Golem");
    let tome = t.hand(P0, "Jayemdae Tome");
    assert!(!offered(&mut t, P0, golem));
    assert!(offered(&mut t, P0, tome));
    t.cast(P0, tome).go();
    assert!(on_stack(&t, "Jayemdae Tome"));
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
}

#[test]
fn diamond_kaleidoscope_sacrifices_both_prisms_for_inspired_ultimatum() {
    cr!("605.3a", "601.2g");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    let mut t = main_phase();
    let dk = t.battlefield(P0, "Diamond Kaleidoscope");
    // Two Prisms, made with its first ability ("{3}, {T}: Create a 0/1 colorless Prism
    // artifact creature token."), untapped again for the second.
    for _ in 0..2 {
        t.g.players[P0.idx()].mana_pool.add_type(ManaType::C, 3);
        t.activate(P0, dk, 0, &[]).expect("make a Prism");
        t.resolve_all();
        t.g.untap(dk);
    }
    assert_eq!(t.named_on_battlefield("Prism Token").len(), 2);
    for land in ["Plains", "Plains", "Island", "Island", "Mountain"] {
        t.battlefield(P0, land);
    }
    // {U}{U}{R}{R}{R}{W}{W}: the lands pay five, each Prism one of the {R}s.
    let iu = t.hand(P0, "Inspired Ultimatum");
    assert!(offered(&mut t, P0, iu));
    t.cast(P0, iu)
        .targets(&[Entity::Player(P0), Entity::Player(P1)])
        .go();
    assert!(on_stack(&t, "Inspired Ultimatum"));
    assert!(t.named_on_battlefield("Prism Token").is_empty());
}

#[test]
fn skirk_prospector_pays_three_red_and_is_sacrificed_last() {
    cr!("605.3a", "601.2g", "400.7");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    ruling!(
        "Skirk Prospector",
        "if you’d like to sacrifice multiple Goblins including Skirk Prospector for mana, be sure to sacrifice Skirk Prospector last"
    );
    let mut t = main_phase();
    let sp = t.battlefield(P0, "Skirk Prospector");
    t.battlefield(P0, "Raging Goblin");
    t.battlefield(P0, "Raging Goblin");
    let ball = t.hand(P0, "Ball Lightning");
    assert!(offered(&mut t, P0, ball));
    // Each time the player would rather sacrifice Skirk Prospector itself: until its last
    // activation it isn't among the choices (sacrificed first, its ability couldn't be
    // activated again, CR 400.7).
    for _ in 0..3 {
        t.answer_choose(P0, &[Entity::Object(sp)]);
    }
    t.cast(P0, ball).go();
    assert!(on_stack(&t, "Ball Lightning"));
    assert!(t.named_on_battlefield("Raging Goblin").is_empty());
    assert!(!t.on_battlefield(sp));
    // Its first two sacrifices were offered without it.
    let offers: Vec<Vec<Entity>> = t
        .offered()
        .into_iter()
        .filter_map(|(_, d)| match d {
            mtg_engine::decision::Decision::ChooseEntities {
                candidates, prompt, ..
            } if prompt.contains("sacrifice") => Some(candidates),
            _ => None,
        })
        .collect();
    assert!(offers.len() >= 2, "{offers:?}");
    for c in &offers[..2] {
        assert!(!c.contains(&Entity::Object(sp)), "{c:?}");
    }
}

#[test]
fn krark_clan_ironworks_sacrifices_itself_last_to_pay_four() {
    cr!("605.3a", "601.2g");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    let mut t = main_phase();
    let kci = t.battlefield(P0, "Krark-Clan Ironworks");
    let other = t.battlefield(P0, "Ornithopter");
    let tome = t.hand(P0, "Jayemdae Tome");
    assert!(offered(&mut t, P0, tome));
    t.answer_choose(P0, &[Entity::Object(kci)]);
    t.cast(P0, tome).go();
    assert!(on_stack(&t, "Jayemdae Tome"));
    assert!(!t.on_battlefield(kci) && !t.on_battlefield(other));
}

#[test]
fn a_blood_pet_cant_both_sacrifice_itself_and_be_sacrificed_to_ashnods_altar() {
    cr!("118.3", "400.7", "601.2h");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Blood Pet ("Sacrifice this creature: Add {B}.") is the only creature: either it
    // sacrifices itself ({B}) or it's sacrificed to Ashnod's Altar ({C}{C}), not both.
    let mut t = main_phase();
    t.battlefield(P0, "Ashnod's Altar");
    let pet = t.battlefield(P0, "Blood Pet");
    let powerstone = t.hand(P0, "Worn Powerstone");
    assert!(!offered(&mut t, P0, powerstone));
    // With a land too, the Altar's {C}{C} and the land pay {3}.
    t.battlefield(P0, "Wastes");
    assert!(offered(&mut t, P0, powerstone));
    t.cast(P0, powerstone).go();
    assert!(on_stack(&t, "Worn Powerstone"));
    assert!(!t.on_battlefield(pet));
}

#[test]
fn counters_and_life_bound_the_activations() {
    cr!("605.3a", "118.3", "118.3b");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Workhorse ("This creature enters with four +1/+1 counters on it."; "Remove a +1/+1
    // counter from this creature: Add {C}."): one activation per counter, {4} and not {5}.
    let mut t = main_phase();
    let horse = t.enter(P0, "Workhorse");
    assert_eq!(t.counters(horse, "+1/+1"), 4);
    let golem = t.hand(P0, "Precursor Golem");
    let tome = t.hand(P0, "Jayemdae Tome");
    assert!(!offered(&mut t, P0, golem));
    assert!(offered(&mut t, P0, tome));
    t.cast(P0, tome).go();
    assert!(on_stack(&t, "Jayemdae Tome"));
    assert_eq!(t.counters(horse, "+1/+1"), 0);
    // Treasonous Ogre ("Pay 3 life: Add {R}."): {R}{R}{R} with 10 life, not with 8.
    let mut t = main_phase();
    t.battlefield(P0, "Treasonous Ogre");
    let ball = t.hand(P0, "Ball Lightning");
    t.g.players[P0.idx()].life = 8;
    assert!(!offered(&mut t, P0, ball));
    t.g.players[P0.idx()].life = 10;
    assert!(offered(&mut t, P0, ball));
    t.cast(P0, ball).go();
    assert!(on_stack(&t, "Ball Lightning"));
    assert_eq!(t.life(P0), 1);
}

#[test]
fn what_each_activation_sacrifices_is_matched_to_a_different_object() {
    cr!("118.3", "400.7", "601.2h");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Two Ashnod's Altars, a Grizzly Bears and Molt Tender ("{T}, Exile a card from your
    // graveyard: Add one mana of any color."), with a card in the graveyard: Molt Tender is
    // tapped for one mana (exiling the card), then sacrificed to an Altar for {C}{C}, and
    // the Bears to an Altar for {C}{C}: {5}. Never {6}: each creature pays one cost, and
    // Molt Tender, sacrificed first, couldn't have been tapped for mana (CR 400.7).
    let mut t = main_phase();
    t.battlefield(P0, "Ashnod's Altar");
    t.battlefield(P0, "Ashnod's Altar");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let tender = t.battlefield(P0, "Molt Tender");
    t.graveyard(P0, "Island");
    let wurmcoil = t.hand(P0, "Wurmcoil Engine");
    let golem = t.hand(P0, "Precursor Golem");
    assert!(!offered(&mut t, P0, wurmcoil));
    assert!(offered(&mut t, P0, golem));
    t.cast(P0, golem).go();
    assert!(on_stack(&t, "Precursor Golem"));
    assert!(!t.on_battlefield(bears) && !t.on_battlefield(tender));
    assert!(t.in_exile("Island"));
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

#[test]
fn a_permanent_is_used_before_another_ability_sacrifices_it() {
    cr!("118.3", "400.7", "601.2g");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Priest of Yawgmoth ("{T}, Sacrifice an artifact: Add an amount of {B} equal to the
    // sacrificed artifact's mana value.") is a creature, and Ashnod's Altar an artifact, so
    // either could sacrifice the other. For {2}{B}{B}{B} the Priest sacrifices Celestial Prism
    // (mana value 3) and then the Altar the Priest. (Until the review of item
    // engine-fixes-dec23 the plan took the first of them there was, the Altar, to go first.)
    for reverse in [false, true] {
        let mut t = main_phase();
        let mut cards = ["Ashnod's Altar", "Priest of Yawgmoth", "Celestial Prism"];
        if reverse {
            cards.reverse();
        }
        for c in cards {
            t.battlefield(P0, c);
        }
        let harvester = t.hand(P0, "Greater Harvester");
        assert!(offered(&mut t, P0, harvester));
        t.cast(P0, harvester).go();
        assert!(on_stack(&t, "Greater Harvester"));
        let left = |name| t.named_on_battlefield(name).len();
        assert_eq!(cards.map(left).iter().sum::<usize>(), 1);
        assert_eq!(left("Ashnod's Altar"), 1);
    }
    // Phyrexian Altar ("Sacrifice a creature: Add one mana of any color.") sacrifices a
    // Memnite for {G}, and then the Priest the Altar (mana value 3) for {B}{B}{B}.
    for reverse in [false, true] {
        let mut t = main_phase();
        let mut cards = ["Phyrexian Altar", "Priest of Yawgmoth", "Memnite"];
        if reverse {
            cards.reverse();
        }
        for c in cards {
            t.battlefield(P0, c);
        }
        assert!(pays(&t, "{G}{B}{B}{B}") && pays(&t, "{G}{G}"));
        assert!(!pays(&t, "{G}{G}{B}") && !pays(&t, "{G}{B}{B}{B}{B}"));
    }
}

#[test]
fn a_permanent_is_used_before_its_own_ability_sacrifices_it() {
    cr!("118.3", "400.7", "601.2g", "605.3a");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Rain of Filth: "Until end of turn, lands you control gain "Sacrifice this land: Add
    // {B}."" Each spell needs all the mana the lands can make so.
    // Ancient Tomb: "{T}: Add {C}{C}. This land deals 2 damage to you."
    // Phyrexian Tower: "{T}, Sacrifice a creature: Add {B}{B}."
    // Twilight Mire: "{B/G}, {T}: Add {B}{B}, {B}{G}, or {G}{G}.", which only the {B} of the
    // Tomb's sacrifice can pay for; Rumbling Baloth ({2}{G}{G}) takes the Tomb's {C}{C} too.
    for (permanents, spell) in [
        (&["Ancient Tomb"][..], "Phyrexian Rager"),
        (&["Phyrexian Tower", "Memnite"], "Phyrexian Rager"),
        (&["Ancient Tomb", "Twilight Mire"], "Rumbling Baloth"),
    ] {
        let mut t = main_phase();
        let on: Vec<ObjectId> = permanents.iter().map(|n| t.battlefield(P0, n)).collect();
        let rain = t.hand(P0, "Rain of Filth");
        t.g.players[0].mana_pool.add_type(ManaType::B, 1);
        t.cast(P0, rain).go();
        t.resolve();
        let card = t.hand(P0, spell);
        assert!(offered(&mut t, P0, card), "{spell} with {permanents:?}");
        let cast = t.cast_with(P0, card, &[]);
        assert!(cast.is_ok(), "{spell} with {permanents:?}: {cast:?}");
        assert!(!t.on_battlefield(on[0]));
    }
    // Its own sacrifice can't pay the {B/G} of the Mire, which is tapped for the rest.
    let mut t = main_phase();
    t.battlefield(P0, "Twilight Mire");
    let rain = t.hand(P0, "Rain of Filth");
    t.g.players[0].mana_pool.add_type(ManaType::B, 1);
    t.cast(P0, rain).go();
    t.resolve();
    assert!(pays(&t, "{1}{B}"));
    assert!(!pays(&t, "{G}"));
}

#[test]
fn which_permanent_makes_the_mana_matters_to_a_cost_that_takes_others() {
    cr!("118.3", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // Llanowar Dead and Leaden Myr both have "{T}: Add {B}.", but Heritage Druid's ability ("Tap
    // three untapped Elves you control: Add {G}{G}{G}.") needs Llanowar Dead, with the Druid
    // itself and Elvish Warrior.
    for (first, second) in [
        ("Llanowar Dead", "Leaden Myr"),
        ("Leaden Myr", "Llanowar Dead"),
    ] {
        let mut t = main_phase();
        for c in [first, second, "Heritage Druid", "Elvish Warrior"] {
            t.battlefield(P0, c);
        }
        assert!(pays(&t, "{G}{G}{G}{B}") && pays(&t, "{B}{G}{G}{G}"));
        assert!(pays(&t, "{B}{B}") && !pays(&t, "{B}{B}{G}{G}{G}"));
    }
    // Ashnod's Altar can sacrifice Leaden Myr once it's tapped for {B}, but not Blood Pet once
    // it's sacrificed for {B} itself.
    for (first, second) in [("Blood Pet", "Leaden Myr"), ("Leaden Myr", "Blood Pet")] {
        let mut t = main_phase();
        for c in [first, second, "Ashnod's Altar"] {
            t.battlefield(P0, c);
        }
        assert!(pays(&t, "{B}{C}{C}{C}{C}") && pays(&t, "{C}{C}{C}{C}{B}"));
        assert!(pays(&t, "{B}{B}{C}{C}") && !pays(&t, "{B}{B}{C}{C}{C}{C}"));
    }
}

/// How much mana the objects there are let mana abilities make bounds the search for a payment:
/// a cost near the most mana there is, or just above it, isn't tried with every order of its
/// sources. (Until the review of item engine-fixes-dec23 the search for these never ended.)
#[test]
fn a_payment_near_the_most_mana_there_is_is_found_fast() {
    cr!("118.3", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    let start = Instant::now();
    // Nine lands, all Swamps: each is tapped for mana, Lake of the Dead ("{T}, Sacrifice a Swamp:
    // Add {B}{B}{B}{B}.") sacrifices one of them and Squandered Resources ("Sacrifice a land: Add
    // one mana of any type the sacrificed land could produce.") the other eight. (Peat Bog's own
    // ability makes {B}{B}, but with one counter left it sacrifices the Bog.)
    let mut t = main_phase();
    for (land, counter) in [("Peat Bog", "depletion"), ("Gemstone Mine", "mining")] {
        let land = t.battlefield(P0, land);
        t.g.add_counters(Entity::Object(land), counter, 1, None);
    }
    for c in [
        "Urborg, Tomb of Yawgmoth",
        "Lake of the Dead",
        "Squandered Resources",
    ] {
        t.battlefield(P0, c);
    }
    t.lands(P0, "Swamp", 5);
    for n in 0..=16 {
        let cost = format!("{{{n}}}{}", "{B}".repeat(6));
        assert_eq!(pays(&t, &cost), 6 + n <= 8 + 4 + 8, "{cost}");
    }
    // Each of ten Llanowar Elves makes {G}, or is one of the three Elves Heritage Druid's ability
    // taps for {G}{G}{G}, as the Druid can be.
    let mut t = main_phase();
    t.battlefield(P0, "Heritage Druid");
    for _ in 0..10 {
        t.battlefield(P0, "Llanowar Elves");
    }
    for n in [11, 12] {
        assert_eq!(pays(&t, &"{G}".repeat(n)), n == 11, "{n}");
    }
    // Ashnod's Altar ("Sacrifice a creature: Add {C}{C}.") and Phyrexian Altar ("Sacrifice a
    // creature: Add one mana of any color.") sacrifice a creature each time, once it's tapped for
    // mana: fourteen Llanowar Elves, and eight different creatures that make nine {G} and a {C}
    // (Nantuko Elder: "{T}: Add {C}{G}.").
    let altars = |creatures: &[&str]| {
        let mut t = main_phase();
        t.battlefield(P0, "Ashnod's Altar");
        t.battlefield(P0, "Phyrexian Altar");
        for c in creatures {
            t.battlefield(P0, c);
        }
        t
    };
    let different = [
        "Birds of Paradise",
        "Druid of the Anima",
        "Fyndhorn Elder",
        "Ignoble Hierarch",
        "Llanowar Elves",
        "Nantuko Elder",
        "Noble Hierarch",
        "Rattleclaw Mystic",
    ];
    for (t, green, colorless) in [
        (altars(&["Llanowar Elves"; 14]), 14 + 7, 2 * 7),
        (altars(&different), 9 + 4, 1 + 2 * 4),
    ] {
        let cost = |c| "{G}".repeat(green) + &"{C}".repeat(c);
        assert!(pays(&t, &cost(colorless)));
        assert!(!pays(&t, &cost(colorless + 2)));
    }
    // Mana Reflection doubles Phyrexian Tower's {B}{B} ("{T}, Sacrifice a creature: Add {B}{B}."),
    // for which it sacrifices the Memnite, and Blood Pet itself for {B}.
    let mut t = main_phase();
    for c in ["Blood Pet", "Memnite", "Mana Reflection", "Phyrexian Tower"] {
        t.battlefield(P0, c);
    }
    assert!(pays(&t, &"{B}".repeat(5)) && !pays(&t, &"{B}".repeat(6)));
    let time = start.elapsed();
    assert!(time < Duration::from_secs(60), "{time:?}");
}

/// With many permanents alike whose mana abilities tap, sacrifice or exile others, it doesn't matter
/// which of them is used for what, so not every way is tried. (Until the review of item
/// engine-fixes-dec24-2 the search for each of these didn't end in minutes.)
#[test]
fn a_payment_with_many_permanents_alike_is_found_fast() {
    cr!("118.3", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    let start = Instant::now();
    let dryads = [("Loam Dryad", 5), ("Jaspera Sentinel", 5), ("Blood Pet", 6)];
    let with = |c| [&dryads[..], &[(c, 1)]].concat();
    for (board, spell, castable) in [
        // Birchlore Rangers ("Tap two untapped Elves you control: Add one mana of any color.") are
        // tapped two at a time, and then each is sacrificed to an Altar: seven make ten mana.
        (
            vec![("Birchlore Rangers", 7), ("Phyrexian Altar", 5)],
            "Progenitus",
            true,
        ),
        (
            vec![("Birchlore Rangers", 6), ("Phyrexian Altar", 5)],
            "Progenitus",
            false,
        ),
        // Loam Dryad and Jaspera Sentinel: "{T}, Tap an untapped creature you control: Add one mana
        // of any color."
        (with("Phyrexian Altar"), "Progenitus", true),
        (with("Food Chain"), "Progenitus", true),
        // Nine Elves make four mana, and one Thornvault Forager ("{T}, Forage: Add two mana in any
        // combination of colors.") two with the three cards there are in the graveyard.
        (
            vec![("Birchlore Rangers", 9), ("Thornvault Forager", 6)],
            "Cruel Ultimatum",
            false,
        ),
    ] {
        let mut t = main_phase();
        for (c, n) in &board {
            for _ in 0..*n {
                t.battlefield(P0, c);
            }
        }
        for _ in 0..3 {
            t.graveyard(P0, "Wastes");
        }
        let card = t.hand(P0, spell);
        assert_eq!(offered(&mut t, P0, card), castable, "{board:?}");
        if castable {
            t.cast(P0, card).go();
            assert!(on_stack(&t, spell), "{board:?}");
        }
    }
    let time = start.elapsed();
    assert!(time < Duration::from_secs(60), "{time:?}");
}

#[test]
fn a_filters_cost_and_the_rest_of_the_payment_dont_sacrifice_the_same_creature() {
    cr!("118.3", "605.3a", "601.2g");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Celestial Prism ("{2}, {T}: Add one mana of any color.") with Ashnod's Altar to pay
    // its {2} and Phyrexian Altar ("Sacrifice a creature: Add one mana of any color.") for
    // the rest: Yore-Tiller Nephilim ({W}{U}{B}{R}) takes four creatures, one for the
    // Prism's cost and three for the Phyrexian Altar's mana, so three don't pay for it.
    let mut t = main_phase();
    t.battlefield(P0, "Ashnod's Altar");
    t.battlefield(P0, "Phyrexian Altar");
    t.battlefield(P0, "Celestial Prism");
    for _ in 0..3 {
        t.battlefield(P0, "Grizzly Bears");
    }
    let nephilim = t.hand(P0, "Yore-Tiller Nephilim");
    assert!(!offered(&mut t, P0, nephilim));
    t.battlefield(P0, "Grizzly Bears");
    assert!(offered(&mut t, P0, nephilim));
    t.cast(P0, nephilim).go();
    assert!(on_stack(&t, "Yore-Tiller Nephilim"));
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

/// Several permanents alike make more mana than one if their ability says how often it may be
/// activated, or takes another creature than its own: two creatures give two such altars (no card
/// of the pool has either) {B}{B}, and not {B}{B}{B}.
#[test]
fn permanents_alike_are_all_planned_with_where_each_adds_mana() {
    cr!("602.5b", "605.3a", "601.2g");
    interp!("repeatable-mana-abilities-planned-per-activation");
    let altar = |types: &str, text: &str| {
        let pt = types.contains("Creature").then_some((1, 1));
        card_from_text("Altar of Limits", "{3}", types, pt, text)
    };
    let once = "Sacrifice a creature: Add {B}. Activate only once each turn.";
    let another = "Sacrifice another creature: Add {B}.";
    for (types, text, altars, bears, most) in [
        ("Artifact", once, 1, 2, 1),
        ("Artifact", once, 2, 1, 1),
        ("Artifact", once, 2, 2, 2),
        ("Artifact Creature — Construct", another, 1, 1, 1),
        ("Artifact Creature — Construct", another, 2, 1, 2),
        ("Artifact Creature — Construct", another, 3, 0, 2),
    ] {
        let mut t = main_phase();
        for _ in 0..altars {
            t.custom(P0, altar(types, text), Zone::Battlefield);
        }
        for _ in 0..bears {
            t.battlefield(P0, "Grizzly Bears");
        }
        for n in 1..=3 {
            let cost = "{B}".repeat(n);
            assert_eq!(pays(&t, &cost), n <= most, "{text} {altars} {bears} {n}");
        }
    }
}

/// The life left is spent where it makes the most mana: at 3 life two Horizon Canopies ("{T}, Pay 1
/// life: Add {G} or {W}.") and Untaidake ("{T}, Pay 2 life: Add {C}{C}. Spend this mana only to cast
/// legendary spells.") make three mana for a legendary spell, not the two Canopies' and none with
/// the last life. (Under Platinum Angel, a player at 0 life goes on playing.)
#[test]
fn mana_abilities_that_cost_life_are_planned_as_far_as_the_life_goes() {
    cr!("119.4", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    for (life, spell, castable) in [
        (3, "Helm of Kaldra", true),
        (3, "Sword of Kaldra", false),
        (4, "Sword of Kaldra", true),
        (2, "Helm of Kaldra", false),
    ] {
        let mut t = main_phase();
        for name in ["Horizon Canopy", "Horizon Canopy", "Platinum Angel"] {
            t.battlefield(P0, name);
        }
        t.battlefield(P0, "Untaidake, the Cloud Keeper");
        t.g.players[0].life = life;
        let card = t.hand(P0, spell);
        assert_eq!(
            offered(&mut t, P0, card),
            castable,
            "{spell} at {life} life"
        );
        if castable {
            t.cast(P0, card).go();
            assert!(on_stack(&t, spell));
            assert_eq!(t.life(P0), 0, "{spell} at {life} life");
        }
    }
}

/// What pays the cost of another mana ability is activated for that too: Savannah Lions ({W}) with
/// Celestial Prism ("{2}, {T}: Add one mana of any color.") takes two activations of Skirk
/// Prospector ("Sacrifice a Goblin: Add {R}."), two of Skirge Familiar ("Discard a card: Add {B}.").
#[test]
fn a_mana_ability_that_costs_more_than_it_makes_is_paid_for_with_several_activations() {
    cr!("605.3a", "601.2g");
    interp!("repeatable-mana-abilities-planned-per-activation");
    for others in [0, 1] {
        for source in ["Skirk Prospector", "Skirge Familiar"] {
            let mut t = main_phase();
            t.battlefield(P0, source);
            t.battlefield(P0, "Celestial Prism");
            let discards = source == "Skirge Familiar";
            for _ in 0..others {
                match discards {
                    true => t.hand(P0, "Goblin Piker"),
                    false => t.battlefield(P0, "Goblin Piker"),
                };
            }
            if discards {
                t.hand(P0, "Goblin Piker");
            }
            let lions = t.hand(P0, "Savannah Lions");
            assert_eq!(offered(&mut t, P0, lions), others == 1, "{source}");
            if others == 1 {
                t.cast(P0, lions).go();
                assert!(on_stack(&t, "Savannah Lions"));
                assert!(t.named_on_battlefield("Goblin Piker").is_empty());
                assert_eq!(t.hand_size(P0), 0, "{source}");
            }
        }
    }
}

/// What's tapped for another permanent's mana ability isn't tapped for its own. So Springleaf Drum
/// ("{T}, Tap an untapped creature you control: Add one mana of any color.") doesn't tap a Basal
/// Thrull ("{T}, Sacrifice this creature: Add {B}{B}.") whose own mana is needed, and Loam Dryads
/// (as the Drum) are tapped by one each where they'd make less themselves. (Crystal Vein: "{T}: Add
/// {C}." and "{T}, Sacrifice this land: Add {C}{C}.")
#[test]
fn a_permanent_is_tapped_for_anothers_mana_ability_only_where_that_pays() {
    cr!("118.3", "601.2g", "605.3a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    let (thrull, dryad) = ("Basal Thrull", "Loam Dryad");
    // (The most those make, and how many Drums are tapped and creatures left when that's paid.)
    for (creature, creatures, drums, veins, most, tapped, left) in [
        (thrull, 2, 2, 0, 4, 0, 0),
        (thrull, 3, 3, 0, 6, 0, 0),
        (thrull, 2, 2, 1, 6, 0, 0),
        (dryad, 3, 3, 0, 3, 3, 3),
        (dryad, 2, 1, 0, 1, 1, 2),
    ] {
        for n in 1..=most + 1 {
            let mut t = main_phase();
            let all = [("Springleaf Drum", drums), (creature, creatures)];
            for (name, n) in all.into_iter().chain([("Crystal Vein", veins)]) {
                for _ in 0..n {
                    t.battlefield(P0, name);
                }
            }
            let cost = format!("{{{n}}}");
            let spell = card_from_text("Test Relic", &cost, "Artifact", None, "");
            let spell = t.custom(P0, spell, Zone::Hand(P0));
            let what = format!("{creatures} of {creature}, {drums} Drums, {veins} Vein, {n} mana");
            assert_eq!(offered(&mut t, P0, spell), n <= most, "{what}");
            if n > most {
                continue;
            }
            t.cast(P0, spell).go();
            assert!(on_stack(&t, "Test Relic"), "{what}");
            if n == most {
                let drums = t.named_on_battlefield("Springleaf Drum");
                let used = drums.iter().filter(|d| t.g.obj(**d).tapped).count();
                let left_now = t.named_on_battlefield(creature).len();
                assert_eq!((used, left_now), (tapped, left), "{what}");
            }
        }
    }
}

#[test]
fn phyrexian_altar_pays_each_colored_symbol_with_another_creature() {
    cr!("605.3a", "601.2g");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Phyrexian Altar ("Sacrifice a creature: Add one mana of any color.") and three
    // creatures pay {R}{R}{R}; with two, they don't.
    let mut t = main_phase();
    t.battlefield(P0, "Phyrexian Altar");
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Grizzly Bears");
    let ball = t.hand(P0, "Ball Lightning");
    assert!(!offered(&mut t, P0, ball));
    t.battlefield(P0, "Grizzly Bears");
    assert!(offered(&mut t, P0, ball));
    t.cast(P0, ball).go();
    assert!(on_stack(&t, "Ball Lightning"));
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
}
