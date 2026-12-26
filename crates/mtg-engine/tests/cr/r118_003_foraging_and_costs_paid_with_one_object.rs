//! CR 118.3, 601.2h: what foraging (CR 701.61a) may be paid with, as a cost and for mana, and
//! one creature tapped for one part of a cost and then sacrificed for another.

use crate::r601_audit_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// A Food that makes no mana, and is a creature.
const FOOD: &str = "Gingerbrute";

/// `n` cards in P0's graveyard.
fn graveyard(t: &mut TestGame, n: usize) {
    for _ in 0..n {
        t.graveyard(P0, "Wastes");
    }
}

/// Yasharn, Implacable Earth: "Players can't pay life or sacrifice nonland permanents to cast
/// spells or activate abilities." Feed the Cycle ({1}{B}, "forage or pay {B}") with two Swamps.
#[test]
fn a_food_isnt_sacrificed_to_forage_where_it_cant_be_for_a_cost() {
    cr!("701.61a", "118.3", "601.2b");
    ruling!(
        "Yasharn, Implacable Earth",
        "that spell or ability can’t be cast or activated"
    );
    ruling!(
        "Feed the Cycle",
        "If you don't have enough cards in your graveyard or a Food on the battlefield, you can't choose to forage."
    );
    for (yasharn, food, cards, castable) in [
        (false, true, 0, true),
        (true, true, 0, false),
        (true, true, 2, false),
        (true, true, 3, true),
        (true, false, 3, true),
        (false, false, 2, false),
    ] {
        let mut t = main_phase();
        if yasharn {
            t.battlefield(P1, "Yasharn, Implacable Earth");
        }
        let food = food.then(|| t.battlefield(P0, FOOD));
        graveyard(&mut t, cards);
        t.lands(P0, "Swamp", 2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let feed = t.hand(P0, "Feed the Cycle");
        let case = format!("{yasharn} {food:?} {cards}");
        let can = can_cast(&mut t, P0, feed, CastMethod::Normal);
        assert_eq!(can, castable, "{case}");
        if can {
            t.cast(P0, feed).target(bears).go();
            if let (true, Some(f)) = (yasharn, food) {
                assert!(t.on_battlefield(f), "{case}");
                assert_eq!(t.graveyard_size(P0), 0, "{case}");
            }
        }
    }
    // An ability's cost: Camellia, the Seedmiser's "{2}, Forage: ...".
    for (yasharn, activatable) in [(false, true), (true, false)] {
        let mut t = main_phase();
        if yasharn {
            t.battlefield(P1, "Yasharn, Implacable Earth");
        }
        let camellia = t.battlefield(P0, "Camellia, the Seedmiser");
        let food = t.battlefield(P0, FOOD);
        t.lands(P0, "Swamp", 2);
        let done = t.activate(P0, camellia, 0, &[]).is_ok();
        assert_eq!(done, activatable);
        assert_eq!(t.on_battlefield(food), yasharn);
    }
}

/// Thornvault Forager: "{T}, Forage: Add two mana in any combination of colors." pays for
/// Grizzly Bears ({1}{G}) with three cards or a Food, and isn't used where lands do.
#[test]
fn foraging_for_mana_pays_for_a_spell() {
    cr!("701.61a", "605.3a", "601.2g");
    ruling!(
        "Thornvault Forager",
        "If you don't have enough cards in your graveyard or a Food on the battlefield, you can't choose to forage."
    );
    interp!("automatic-mana-payment");
    for (food, cards, yasharn, castable) in [
        (false, 0, false, false),
        (false, 2, false, false),
        (false, 3, false, true),
        (true, 0, false, true),
        (true, 0, true, false),
        (true, 3, true, true),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Thornvault Forager");
        if yasharn {
            t.battlefield(P1, "Yasharn, Implacable Earth");
        }
        let food = food.then(|| t.battlefield(P0, FOOD));
        graveyard(&mut t, cards);
        let bears = t.hand(P0, "Grizzly Bears");
        let case = format!("{food:?} {cards} {yasharn}");
        let can = can_cast(&mut t, P0, bears, CastMethod::Normal);
        assert_eq!(can, castable, "{case}");
        if can {
            t.cast(P0, bears).go();
            let foraged = (cards == 3 && t.graveyard_size(P0) == 0)
                ^ food.is_some_and(|f| !t.on_battlefield(f));
            assert!(foraged, "{case}");
        }
    }
    let mut t = main_phase();
    let forager = t.battlefield(P0, "Thornvault Forager");
    let food = t.battlefield(P0, FOOD);
    graveyard(&mut t, 3);
    t.lands(P0, "Forest", 2);
    let bears = t.hand(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    assert!(!is_tapped(&t, forager) && t.on_battlefield(food));
    assert_eq!(t.graveyard_size(P0), 3);
}

/// Feed the Cycle ({1}{B}, "forage or pay {B}") paid with Thornvault Forager: what is foraged
/// for mana isn't there to forage again.
#[test]
fn what_is_foraged_for_mana_isnt_foraged_for_the_spell_too() {
    cr!("701.61a", "118.3", "601.2g", "601.2h");
    ruling!(
        "Feed the Cycle",
        "You can't sacrifice a Food to pay multiple costs."
    );
    for (food, cards, swamps, castable) in [
        // The mana takes one, the spell the other.
        (true, 3, 0, true),
        (false, 6, 0, true),
        (false, 3, 0, false),
        (true, 0, 0, false),
        (true, 2, 0, false),
        // The Forager's {G} and {B}, and foraging; or its two mana and {B}, for "pay {B}".
        (false, 3, 1, true),
        (true, 0, 1, true),
        (false, 2, 1, false),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Thornvault Forager");
        if food {
            t.battlefield(P0, FOOD);
        }
        graveyard(&mut t, cards);
        t.lands(P0, "Swamp", swamps);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let feed = t.hand(P0, "Feed the Cycle");
        let case = format!("{food} {cards} {swamps}");
        let can = can_cast(&mut t, P0, feed, CastMethod::Normal);
        assert_eq!(can, castable, "{case}");
        if can {
            t.cast(P0, feed).target(bears).go();
            assert!(matches!(t.zone(feed), Zone::Stack), "{case}");
        }
    }
}

/// Nor is what the cost its mana is for needs: the creature card in the graveyard that Stitched
/// Drake's cost exiles ({1}{U}{U}, "As an additional cost to cast this spell, exile a creature
/// card from your graveyard."), for which a Food is sacrificed instead, or the Food that
/// sacrifices itself (Gingerbrute's "{2}, {T}, Sacrifice this creature: You gain 3 life.").
#[test]
fn what_the_cost_needs_isnt_foraged_for_its_mana() {
    cr!("701.61a", "118.3", "601.2g", "601.2h", "602.2b");
    ruling!(
        "Gingerbrute",
        "you can't sacrifice a Food token to activate its own ability and also to activate"
    );
    for (others, food, castable) in [(2, false, false), (3, false, true), (2, true, true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Thornvault Forager");
        t.lands(P0, "Island", 1);
        if food {
            t.battlefield(P0, FOOD);
        }
        let bears = t.graveyard(P0, "Grizzly Bears");
        graveyard(&mut t, others);
        let drake = t.hand(P0, "Stitched Drake");
        let can = can_cast(&mut t, P0, drake, CastMethod::Normal);
        assert_eq!(can, castable, "{others} {food}");
        if can {
            t.cast(P0, drake).go();
            assert_eq!(t.zone(bears), Zone::Exile, "{others} {food}");
            let left = if food { others + 1 } else { 0 };
            assert_eq!(t.graveyard_size(P0), left, "{others} {food}");
        }
    }
    for others in [2, 3] {
        let mut t = main_phase();
        t.battlefield(P0, "Thornvault Forager");
        let food = t.battlefield(P0, FOOD);
        graveyard(&mut t, others);
        let done = t.activate(P0, food, 1, &[]).is_ok();
        assert_eq!(done, others == 3);
        assert_eq!(t.on_battlefield(food), !done);
    }
}

/// Nor is a Food tapped for convoke, which is tapped as the total cost is paid, after the mana
/// abilities are activated: Stoke the Flames ({2}{R}{R}) with a Wastes.
#[test]
fn a_food_tapped_for_convoke_isnt_foraged_for_mana() {
    cr!("601.2g", "601.2h", "701.61a", "702.51a");
    for cards in [2, 3] {
        let mut t = main_phase();
        t.battlefield(P0, "Thornvault Forager");
        let food = t.battlefield(P0, FOOD);
        t.lands(P0, "Wastes", 1);
        graveyard(&mut t, cards);
        let stoke = t.hand(P0, "Stoke the Flames");
        t.answer_choose(P0, &[Entity::Object(food)]);
        let cast = t.cast(P0, stoke).target(P1).try_go();
        assert_eq!(cast.is_ok(), cards == 3);
        if cards == 3 {
            assert!(is_tapped(&t, food) && t.on_battlefield(food));
            assert_eq!(t.graveyard_size(P0), 0);
        }
    }
}

/// A card cast from the graveyard isn't there to be foraged with for it: Osteomancer Adept's
/// "you may cast creature spells from your graveyard by foraging in addition to paying their
/// other costs", and a Thornvault Forager whose mana pays those.
#[test]
fn the_card_cast_from_the_graveyard_isnt_foraged_with() {
    cr!("601.2a", "601.2b", "601.2g", "701.61a");
    ruling!(
        "Osteomancer Adept",
        "If you don't have enough cards in your graveyard or a Food on the battlefield, you can't choose to forage."
    );
    for (creature, forager, others) in [("Ornithopter", false, 3), ("Grizzly Bears", true, 6)] {
        for cards in [others - 1, others] {
            let mut t = main_phase();
            let adept = t.battlefield(P0, "Osteomancer Adept");
            t.activate(P0, adept, 0, &[]).expect("activated");
            t.resolve_all();
            if forager {
                t.battlefield(P0, "Thornvault Forager");
            }
            let card = t.graveyard(P0, creature);
            graveyard(&mut t, cards);
            t.recompute();
            let mut ways = options(&mut t, P0, card).into_iter().map(|o| o.method);
            let way = ways.find(|m| can_cast(&mut t, P0, card, m.clone()));
            assert_eq!(way.is_some(), cards == others, "{creature}, {cards}");
            if let Some(way) = way {
                t.cast(P0, card).method(way).go();
                assert_eq!(t.graveyard_size(P0), 0, "{creature}");
            }
        }
    }
}

/// Springleaf Drum ("{T}, Tap an untapped creature you control: Add one mana of any color.")
/// and Village Rites ({B}, "sacrifice a creature"): one creature, tapped for the mana before
/// it's sacrificed for the spell.
#[test]
fn a_creature_tapped_for_mana_is_sacrificed_for_the_spell() {
    cr!("118.3", "601.2g", "601.2h");
    ruling!(
        "Springleaf Drum",
        "You can tap a creature that hasn't been under your control since your most recent turn began to activate Springleaf Drum's ability."
    );
    for (creatures, tapped, castable) in [(1, false, true), (1, true, false), (2, true, false)] {
        let mut t = main_phase();
        t.battlefield(P0, "Springleaf Drum");
        for _ in 0..creatures {
            let c = t.battlefield_sick(P0, "Grizzly Bears");
            t.g.obj_mut(c).tapped = tapped;
        }
        let rites = t.hand(P0, "Village Rites");
        let can = can_cast(&mut t, P0, rites, CastMethod::Normal);
        assert_eq!(can, castable, "{creatures} {tapped}");
        if can {
            t.cast(P0, rites).go();
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }
    }
}

/// The same between two mana abilities: Birchlore Rangers ("Tap two untapped Elves you
/// control: Add one mana of any color.") and Phyrexian Altar ("Sacrifice a creature: Add one
/// mana of any color.") make three mana with two Elves, for Blood Vassal ({2}{B}).
#[test]
fn creatures_tapped_for_mana_are_sacrificed_for_mana() {
    cr!("118.3", "601.2g", "605.3a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    ruling!(
        "Birchlore Rangers",
        "You may tap any untapped permanents you control with the appropriate creature type (including this creature)"
    );
    for (elves, tapped, castable) in [(2, false, true), (2, true, false), (1, false, false)] {
        let mut t = main_phase();
        t.battlefield(P0, "Phyrexian Altar");
        let rangers = t.battlefield(P0, "Birchlore Rangers");
        t.g.obj_mut(rangers).tapped = tapped;
        for _ in 1..elves {
            t.battlefield(P0, "Elvish Visionary");
        }
        let vassal = t.hand(P0, "Blood Vassal");
        let can = can_cast(&mut t, P0, vassal, CastMethod::Normal);
        assert_eq!(can, castable, "{elves} {tapped}");
        if can {
            t.cast(P0, vassal).go();
            assert_eq!(t.graveyard_size(P0), 2);
        }
    }
}

/// What sacrifices it may be its own mana ability: Blood Pet ("Sacrifice this creature: Add
/// {B}.") and Blood Vassal ("... Add {B}{B}."), tapped for Springleaf Drum first, make two and
/// three mana with it.
#[test]
fn a_creature_tapped_for_mana_is_sacrificed_for_its_own_mana() {
    cr!("118.3", "601.2g", "605.3a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    for (creature, spell, tapped, castable) in [
        ("Blood Pet", "Night's Whisper", false, true),
        ("Blood Pet", "Night's Whisper", true, false),
        ("Blood Vassal", "Mindstab Thrull", false, true),
        ("Blood Vassal", "Sengir Autocrat", false, false),
    ] {
        let mut t = main_phase();
        let drum = t.battlefield(P0, "Springleaf Drum");
        let creature = t.battlefield(P0, creature);
        t.g.obj_mut(creature).tapped = tapped;
        let card = t.hand(P0, spell);
        let can = can_cast(&mut t, P0, card, CastMethod::Normal);
        assert_eq!(can, castable, "{spell} {tapped}");
        if can {
            t.cast(P0, card).go();
            assert!(is_tapped(&t, drum), "{spell}");
            assert_eq!(t.zone(creature), Zone::Graveyard(P0), "{spell}");
        }
    }
    // One of the two Elves that Birchlore Rangers ("Tap two untapped Elves you control: Add one
    // mana of any color.") tap first, with Maskwood Nexus ("Creatures you control are every
    // creature type."), though it came before them.
    let mut t = main_phase();
    let [pet, _, rangers] =
        ["Blood Pet", "Maskwood Nexus", "Birchlore Rangers"].map(|c| t.battlefield(P0, c));
    let whisper = t.hand(P0, "Night's Whisper");
    assert!(can_cast(&mut t, P0, whisper, CastMethod::Normal));
    t.cast(P0, whisper).go();
    assert!(is_tapped(&t, rangers));
    assert_eq!(t.zone(pet), Zone::Graveyard(P0));
    // Tapped first too for a land whose mana deals damage (Holdout Settlement: "{T}, Tap an
    // untapped creature you control: Add one mana of any color.", with Overabundance).
    let mut t = main_phase();
    let [pet, _, settlement] =
        ["Blood Pet", "Overabundance", "Holdout Settlement"].map(|c| t.battlefield(P0, c));
    let necropotence = t.hand(P0, "Necropotence");
    assert!(can_cast(&mut t, P0, necropotence, CastMethod::Normal));
    t.cast(P0, necropotence).go();
    assert!(is_tapped(&t, settlement));
    assert_eq!(t.zone(pet), Zone::Graveyard(P0));
    assert_eq!(t.life(P0), 19);
}

/// The permanents asked for as `t`'s costs were paid: those offered each time.
fn offered_for_costs(t: &TestGame) -> Vec<Vec<Entity>> {
    let of = |(p, d): (PlayerId, Decision)| match d {
        Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates),
        _ => None,
    };
    t.offered().into_iter().filter_map(of).collect()
}

/// Two parts of one spell's cost: Fling ({1}{R}, "sacrifice a creature") with the conspire
/// Wort, the Raidmother gives it, two creatures to tap and one of them to sacrifice, each asked
/// for once. So too where Omniscience has it cast without paying its mana cost.
#[test]
fn a_creature_tapped_to_conspire_is_sacrificed_for_the_spell() {
    cr!("118.3", "118.9d", "601.2h", "702.78a");
    ruling!(
        "Fling",
        "Use the sacrificed creature's power as it last existed on the battlefield"
    );
    for method in [CastMethod::Normal, CastMethod::Free] {
        let mut t = main_phase();
        let wort = t.battlefield(P0, "Wort, the Raidmother");
        let piker = t.battlefield(P0, "Goblin Piker");
        if method == CastMethod::Free {
            t.battlefield(P0, "Omniscience");
        } else {
            t.lands(P0, "Mountain", 2);
        }
        let fling = t.hand(P0, "Fling");
        let both = [Entity::Object(wort), Entity::Object(piker)];
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer_choose(P0, &both);
        t.answer_choose(P0, &[Entity::Object(piker)]);
        t.cast(P0, fling).target(P1).method(method.clone()).go();
        assert!(is_tapped(&t, wort), "{method:?}");
        assert_eq!(t.zone(piker), Zone::Graveyard(P0), "{method:?}");
        assert_eq!(offered_for_costs(&t), [both, both], "{method:?}");
        t.resolve_all();
        // Goblin Piker's 2 power, twice.
        assert_eq!(t.life(P1), 16, "{method:?}");
    }
}

/// Two additional costs announced in the other order: casualty's sacrifice (Rob the Archives:
/// "Casualty 1", "Exile the top two cards of your library.") and then conspire's tapping. The
/// spell is copied for each.
#[test]
fn a_creature_tapped_to_conspire_is_sacrificed_for_casualty() {
    cr!("118.3", "601.2b", "601.2h", "702.78a", "702.153a");
    ruling!(
        "Rob the Archives",
        "As an additional cost to cast this spell, you may sacrifice a creature with power N or greater."
    );
    let mut t = main_phase();
    let wort = t.battlefield(P0, "Wort, the Raidmother");
    let piker = t.battlefield(P0, "Goblin Piker");
    t.lands(P0, "Mountain", 2);
    let spell = t.hand(P0, "Rob the Archives");
    for _ in 0..2 {
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    }
    let both = [Entity::Object(wort), Entity::Object(piker)];
    t.answer_choose(P0, &both);
    t.answer_choose(P0, &[Entity::Object(piker)]);
    t.cast(P0, spell).go();
    assert!(is_tapped(&t, wort));
    assert_eq!(t.zone(piker), Zone::Graveyard(P0));
    assert_eq!(offered_for_costs(&t), [both, both]);
    t.resolve_all();
    assert_eq!(t.g.exile.len(), 6);
}

/// The same with a Mountain and Phyrexian Altar ("Sacrifice a creature: Add one mana of any
/// color."): three creatures are enough, one sacrificed for the mana, and two tapped to
/// conspire, one of which is sacrificed for Fling. Two aren't. So too with the default choices.
#[test]
fn a_creature_tapped_to_conspire_is_sacrificed_beside_one_sacrificed_for_mana() {
    cr!("118.3", "601.2b", "601.2g", "601.2h", "702.78a");
    let red = ["Wort, the Raidmother", "Goblin Piker"];
    let boards = [
        vec![red[0], red[1], "Grizzly Bears"],
        vec!["Grizzly Bears", red[0], red[1]],
        vec![red[0], "Grizzly Bears", red[1]],
        red.to_vec(),
    ];
    for (creatures, by_default) in boards.iter().flat_map(|b| [(b, false), (b, true)]) {
        let mut t = main_phase();
        let ids: Vec<ObjectId> = creatures.iter().map(|c| t.battlefield(P0, c)).collect();
        let of = |name: &str| creatures.iter().position(|c| *c == name).map(|i| ids[i]);
        let [wort, piker] = red.map(|c| of(c).expect("both are there"));
        t.battlefield(P0, "Phyrexian Altar");
        t.lands(P0, "Mountain", 1);
        let fling = t.hand(P0, "Fling");
        let bears = of("Grizzly Bears");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        // What Phyrexian Altar takes, then what conspire and Fling do.
        if let Some(bears) = bears.filter(|_| !by_default) {
            t.answer_choose(P0, &[Entity::Object(bears)]);
        }
        if !by_default {
            t.answer_choose(P0, &[Entity::Object(wort), Entity::Object(piker)]);
            t.answer_choose(P0, &[Entity::Object(piker)]);
        }
        t.cast(P0, fling).target(P1).go();
        let asked = t.asked();
        let conspires = asked
            .iter()
            .any(|(_, d)| matches!(d, Decision::OptionalCost { .. }));
        let Some(bears) = bears else {
            assert!(!conspires);
            continue;
        };
        assert!(conspires, "{creatures:?}");
        assert_eq!(t.zone(bears), Zone::Graveyard(P0), "{creatures:?}");
        let left: Vec<ObjectId> = [wort, piker]
            .into_iter()
            .filter(|c| t.on_battlefield(*c))
            .collect();
        assert_eq!(left.len(), 1, "{creatures:?}");
        assert!(is_tapped(&t, left[0]), "{creatures:?}");
        if !by_default {
            assert_eq!(left, [wort], "{creatures:?}");
            t.resolve_all();
            assert_eq!(t.life(P1), 16, "{creatures:?}");
        }
    }
}

/// A cost listed before conspire's: Vicious Offering's kicker sacrifices one of the two black
/// creatures tapped to conspire (Raiding Schemes: "Each noncreature spell you cast has
/// conspire."), since the parts of a cost are paid in any order. So too beside a third creature,
/// sacrificed to Phyrexian Altar.
#[test]
fn a_creature_tapped_to_conspire_is_sacrificed_to_kick_the_spell() {
    cr!("118.3", "601.2b", "601.2h", "702.33a", "702.78a");
    ruling!(
        "Vicious Offering",
        "If you copy a kicked spell on the stack, the copy is also kicked."
    );
    for (altar, by_default) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Raiding Schemes");
        let corpses = [(); 2].map(|_| t.battlefield(P0, "Walking Corpse"));
        let wurm = t.battlefield(P1, "Impervious Greatwurm");
        t.lands(P0, "Swamp", if altar { 1 } else { 2 });
        for _ in 0..2 {
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        }
        let both = corpses.map(Entity::Object);
        if altar {
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Phyrexian Altar");
            if !by_default {
                t.answer_choose(P0, &[Entity::Object(bears)]);
            }
        }
        if !by_default {
            t.answer_choose(P0, &both);
            t.answer_choose(P0, &both[1..]);
        }
        let case = format!("{altar} {by_default}");
        let offering = t.hand(P0, "Vicious Offering");
        t.cast(P0, offering).target(wurm).go();
        let left: Vec<ObjectId> = corpses
            .into_iter()
            .filter(|c| t.on_battlefield(*c))
            .collect();
        assert_eq!(left.len(), 1, "{case}");
        assert!(is_tapped(&t, left[0]), "{case}");
        t.resolve_all();
        // -5/-5, twice.
        assert_eq!(t.pt(wurm), (6, 6), "{case}");
    }
}

/// Songcrafter Mage gives Vicious Offering ({1}{B}) harmonize for its mana cost: with one Swamp,
/// the Mage is tapped for the {1} and then sacrificed to kick the spell.
#[test]
fn a_creature_tapped_to_harmonize_is_sacrificed_to_kick_the_spell() {
    cr!("118.3", "601.2b", "601.2h", "702.33a", "702.180a");
    ruling!(
        "Songcrafter Mage",
        "tapping up to one untapped creature you control rather than paying the spell’s mana cost"
    );
    let mut t = main_phase();
    let offering = t.graveyard(P0, "Vicious Offering");
    let wurm = t.battlefield(P1, "Impervious Greatwurm");
    t.answer_targets(P0, &[Entity::Object(offering)]);
    let mage = t.enter(P0, "Songcrafter Mage");
    t.resolve_all();
    let swamp = t.lands(P0, "Swamp", 1)[0];
    let harmonize = CastMethod::Keyword(KeywordKind::Harmonize);
    assert!(can_cast(&mut t, P0, offering, harmonize.clone()));
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.cast(P0, offering).method(harmonize).target(wurm).go();
    assert!(is_tapped(&t, swamp));
    assert_eq!(t.zone(mage), Zone::Graveyard(P0));
    t.resolve_all();
    assert_eq!(t.pt(wurm), (11, 11));
}
