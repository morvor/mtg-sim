//! CR 118.3, 601.2b, 601.2f, 601.2h: which of a spell's optional additional costs its
//! player is asked about, and how many times a repeatable one could be paid: "A player
//! can't pay a cost without having the necessary resources to pay it fully", so only those
//! that could be paid with the rest of the total cost.

use mtg_engine::card::card;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// A cost offered once (`Once`), or any number of times up to a greatest one, if there is one.
#[derive(Debug, PartialEq)]
enum Offer {
    Once,
    UpTo(Option<u32>),
}
use Offer::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(c.is_fully_supported(), "{name}: {:?}", c.unsupported_text());
}

/// The optional costs offered so far whose name contains `name`.
fn offers(t: &TestGame, name: &str) -> Vec<Offer> {
    t.asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::OptionalCost {
                name: n,
                repeatable,
                max,
                ..
            } if n.contains(name) => Some(if repeatable { UpTo(max) } else { Once }),
            _ => None,
        })
        .collect()
}

fn pay(t: &mut TestGame, answers: &[Answer]) {
    for a in answers {
        t.answer(P0, DecisionKind::OptionalCost, a.clone());
    }
}

fn untapped_lands(t: &TestGame) -> usize {
    let ids = t.g.battlefield.iter().map(|id| t.g.obj(*id));
    ids.filter(|o| o.controller == P0 && o.is(CardType::Land) && !o.tapped)
        .count()
}

#[test]
fn a_kicker_is_offered_only_if_it_can_be_paid_with_the_mana_cost() {
    cr!("118.3", "601.2b", "601.2h", "702.33a");
    supported("Zuko's Conviction");
    // {B}, kicker {4}: four lands pay for either, but not for both.
    for (lands, offered) in [(4, vec![]), (5, vec![Once])] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", lands);
        let bears = t.graveyard(P0, "Grizzly Bears");
        let spell = t.hand(P0, "Zuko's Conviction");
        pay(&mut t, &[Answer::Bool(true)]);
        t.cast(P0, spell).target(bears).go();
        assert_eq!(offers(&t, "kicker"), offered, "{lands} lands");
        t.resolve_all();
        let (to, left) = match lands {
            4 => (Zone::Hand(P0), 3),
            _ => (Zone::Battlefield, 0),
        };
        assert_eq!(t.zone(t.g.current(bears)), to, "{lands} lands");
        assert_eq!(untapped_lands(&t), left);
    }
}

#[test]
fn replicate_is_offered_only_as_often_as_it_can_be_paid() {
    cr!("118.3", "601.2b", "601.2h", "702.56a");
    supported("Psionic Ritual");
    // "Replicate—Tap an untapped Horror you control.": (untapped Horrors, tapped ones).
    for (untapped, tapped) in [(0, 1), (1, 1), (2, 0)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 6);
        for i in 0..untapped + tapped {
            let horror = t.battlefield(P0, "Abyssal Horror");
            t.g.objects[horror.0 as usize].tapped = i >= untapped;
        }
        // Neither another creature nor an opponent's Horror pays for it.
        t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P1, "Abyssal Horror");
        let bolt = t.graveyard(P0, "Lightning Bolt");
        let spell = t.hand(P0, "Psionic Ritual");
        pay(&mut t, &[Answer::Number(untapped as i64)]);
        t.cast(P0, spell).target(bolt).go();
        let expected = match untapped {
            0 => vec![],
            n => vec![UpTo(Some(n as u32))],
        };
        assert_eq!(offers(&t, "replicate"), expected);
        // The replicate trigger copies it that many times.
        t.settle();
        assert_eq!(t.stack_len(), if untapped > 0 { 2 } else { 1 });
        t.resolve();
        if untapped > 0 {
            assert_eq!(t.stack_len(), 1 + untapped);
        }
    }
}

#[test]
fn a_multikicker_is_offered_up_to_the_most_times_its_mana_can_be_paid() {
    cr!("118.3", "601.2b", "601.2h", "702.33c");
    supported("Everflowing Chalice");
    supported("Joraga Warcaller");
    // Everflowing Chalice: {0}, multikicker {2}.
    for (lands, most) in [(1, 0), (2, 1), (5, 2), (6, 3)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Wastes", lands);
        let spell = t.hand(P0, "Everflowing Chalice");
        pay(&mut t, &[Answer::Number(most as i64)]);
        t.cast(P0, spell).go();
        let expected = match most {
            0 => vec![],
            n => vec![UpTo(Some(n))],
        };
        assert_eq!(offers(&t, "multikicker"), expected, "{lands} lands");
        t.resolve_all();
        let chalice = t.named_on_battlefield("Everflowing Chalice")[0];
        assert_eq!(t.counters(chalice, "charge"), most);
        assert_eq!(untapped_lands(&t), lands - 2 * most as usize);
    }
    // Joraga Warcaller: {G}, multikicker {1}{G}. Green mana for each of them.
    for (forests, wastes, most) in [(1, 9, 0), (4, 0, 1), (5, 0, 2), (3, 9, 2), (7, 2, 4)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", forests);
        t.lands(P0, "Wastes", wastes);
        let spell = t.hand(P0, "Joraga Warcaller");
        pay(&mut t, &[Answer::Number(most as i64)]);
        t.cast(P0, spell).go();
        let expected = match most {
            0 => vec![],
            n => vec![UpTo(Some(n))],
        };
        assert_eq!(offers(&t, "multikicker"), expected, "{forests} + {wastes}");
        t.resolve_all();
        let elf = t.named_on_battlefield("Joraga Warcaller")[0];
        assert_eq!(t.counters(elf, counters::PLUS1), most);
    }
}

#[test]
fn a_repeatable_cost_of_no_mana_has_no_limit() {
    cr!("118.5", "601.2b", "702.56a");
    supported("Djinn Illuminatus");
    // "Each instant and sorcery spell you cast has replicate. The replicate cost is equal
    // to its mana cost.": Slaughter Pact's is {0}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Djinn Illuminatus");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let spell = t.hand(P0, "Slaughter Pact");
    pay(&mut t, &[Answer::Number(3)]);
    t.cast(P0, spell).target(bears).go();
    assert_eq!(offers(&t, "replicate"), vec![UpTo(None)]);
}

#[test]
fn a_repeatable_sacrifice_that_makes_the_spell_cheaper_is_offered() {
    cr!("118.3", "601.2b", "601.2f", "601.2h");
    ruling!(
        "Torgaar, Famine Incarnate",
        "You can sacrifice any number of creatures, even if they won't reduce Torgaar's cost any further."
    );
    supported("Torgaar, Famine Incarnate");
    // {6}{B}{B}, {2} less for each creature sacrificed: with two Swamps, three creatures
    // must be; with eight, none, but as many as there are can be.
    for (lands, creatures, paid, castable) in [
        (2, 5, 3, true),
        (2, 5, 5, true),
        (2, 5, 2, false),
        (8, 1, 1, true),
        (8, 0, 0, true),
    ] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", lands);
        for _ in 0..creatures {
            t.battlefield(P0, "Grizzly Bears");
        }
        t.battlefield(P1, "Grizzly Bears");
        let spell = t.hand(P0, "Torgaar, Famine Incarnate");
        pay(&mut t, &[Answer::Number(paid as i64)]);
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), castable);
        let expected = match creatures {
            0 => vec![],
            n => vec![UpTo(Some(n))],
        };
        assert_eq!(offers(&t, "sacrifice"), expected, "{lands} {creatures}");
        let left = t.g.battlefield.iter();
        let bears = left.filter(|id| t.g.obj(**id).chars.name == "Grizzly Bears");
        let sacrificed = if castable { paid } else { 0 };
        assert_eq!(bears.count(), 1 + creatures as usize - sacrificed);
    }
}

#[test]
fn counters_removed_to_make_the_spell_cheaper_are_no_more_than_there_are() {
    cr!("118.3", "601.2b", "601.2f", "601.2h");
    ruling!(
        "Hierophant Bio-Titan",
        "You can remove any number of counters, even if they won't reduce its cost any further."
    );
    supported("Hierophant Bio-Titan");
    // {10}{G}{G}, {2} less for each +1/+1 counter removed from among creatures you control.
    // Listed as castable only if removing all there are would make it affordable.
    for (lands, on, removed, listed, castable) in [
        (12, [0, 0], 0, true, true),
        (11, [0, 0], 0, false, false),
        (10, [1, 0], 1, true, true),
        (10, [1, 0], 0, true, false),
        (9, [1, 0], 1, false, false),
        (6, [2, 1], 3, true, true),
        (6, [2, 1], 2, true, false),
        (5, [2, 1], 3, false, false),
        (2, [4, 3], 7, true, true),
        (1, [4, 3], 7, false, false),
        (12, [1, 1], 1, true, true),
    ] {
        let what = format!("{lands} lands, {on:?} counters, {removed} removed");
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", lands);
        let mine = on.map(|n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            t.g.add_counters(Entity::Object(c), "+1/+1", n, None);
            c
        });
        // Not another kind of counter, a noncreature's or an opponent's.
        t.g.add_counters(Entity::Object(mine[0]), "charge", 3, None);
        let rock = t.battlefield(P0, "Sol Ring");
        t.g.tap(rock);
        let theirs = t.battlefield(P1, "Grizzly Bears");
        for o in [rock, theirs] {
            t.g.add_counters(Entity::Object(o), "+1/+1", 5, None);
        }
        let spell = t.hand(P0, "Hierophant Bio-Titan");
        t.g.turn.priority = Some(P0);
        let actions = t.g.legal_actions(P0);
        let cast = |a: &Action| matches!(a, Action::Cast { card, .. } if *card == spell);
        assert_eq!(actions.iter().any(cast), listed, "{what}");
        pay(&mut t, &[Answer::Number(removed as i64)]);
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), castable, "{what}");
        if listed {
            let all = on[0] + on[1];
            let expected = if all == 0 {
                vec![]
            } else {
                vec![UpTo(Some(all))]
            };
            assert_eq!(offers(&t, "counters"), expected, "{what}");
        }
        let left: u32 = mine.iter().map(|c| t.counters(*c, "+1/+1")).sum();
        let gone = if castable { removed } else { 0 };
        assert_eq!(left, on[0] + on[1] - gone, "{what}");
        assert_eq!(
            (t.counters(rock, "+1/+1"), t.counters(theirs, "+1/+1")),
            (5, 5)
        );
    }
}

#[test]
fn a_creature_the_spell_needs_for_another_cost_can_t_pay_an_optional_one_too() {
    cr!("118.3", "601.2b", "601.2h", "702.153a");
    supported("Silverquill, the Disputant");
    supported("Altar's Reap");
    // Silverquill gives Altar's Reap ("As an additional cost to cast this spell, sacrifice a
    // creature.") casualty 1: two creatures pay both, one doesn't.
    for (others, offered) in [(0, vec![]), (1, vec![Once])] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", 2);
        t.battlefield(P0, "Silverquill, the Disputant");
        for _ in 0..others {
            t.battlefield(P0, "Grizzly Bears");
        }
        let spell = t.hand(P0, "Altar's Reap");
        pay(&mut t, &[Answer::Bool(true)]);
        t.cast(P0, spell).go();
        assert_eq!(offers(&t, "casualty"), offered, "{others} other creatures");
    }
}

#[test]
fn a_kicker_a_cost_reduction_for_the_targets_pays_for_is_offered() {
    cr!("118.3", "601.2b", "601.2c", "601.2f", "702.33a");
    for s in [
        "Killian, Ink Duelist",
        "Hinata, Dawn-Crowned",
        "Burst Lightning",
    ] {
        supported(s);
    }
    // Burst Lightning: {R}, kicker {4}. Its target is chosen after the kicker is announced:
    // Killian makes it cost {2} less if it targets a creature, Hinata {1} less for each target.
    for (helper, lands, offered) in [
        ("Killian, Ink Duelist", 2, false),
        ("Killian, Ink Duelist", 3, true),
        ("Hinata, Dawn-Crowned", 3, false),
        ("Hinata, Dawn-Crowned", 4, true),
        ("Grizzly Bears", 4, false),
        ("Grizzly Bears", 5, true),
    ] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", lands);
        t.battlefield(P0, helper);
        let giant = t.battlefield(P1, "Craw Wurm");
        let spell = t.hand(P0, "Burst Lightning");
        pay(&mut t, &[Answer::Bool(true)]);
        t.cast(P0, spell).target(giant).go();
        let expected = if offered { vec![Once] } else { vec![] };
        assert_eq!(offers(&t, "kicker"), expected, "{helper}, {lands} lands");
        t.resolve_all();
        assert_eq!(t.g.obj(giant).damage, if offered { 4 } else { 2 });
    }
}

#[test]
fn a_repeatable_cost_counts_creatures_that_can_convoke_the_spell() {
    cr!("118.3", "601.2b", "601.2h", "702.33c", "702.51a");
    supported("Chief Engineer");
    // "Artifact spells you cast have convoke.": Chief Engineer, three Bears and a land pay
    // for it twice ({4}), but not three times ({6}).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Chief Engineer");
    for _ in 0..3 {
        t.battlefield(P0, "Grizzly Bears");
    }
    t.lands(P0, "Wastes", 1);
    let spell = t.hand(P0, "Everflowing Chalice");
    pay(&mut t, &[Answer::Number(3)]);
    assert!(t.cast(P0, spell).try_go().is_err());
    assert_eq!(offers(&t, "multikicker"), vec![UpTo(Some(2))]);
    pay(&mut t, &[Answer::Number(2)]);
    t.cast(P0, spell).go();
    let mine = t.g.permanents().filter(|o| o.controller == P0);
    assert_eq!(mine.filter(|o| o.tapped).count(), 4);
    t.resolve_all();
    let chalice = t.named_on_battlefield("Everflowing Chalice")[0];
    assert_eq!(t.counters(chalice, "charge"), 2);
}

#[test]
fn any_amount_of_mana_is_offered_up_to_what_the_spell_leaves() {
    cr!("118.3", "601.2b", "601.2h");
    supported("Chorus of the Conclave");
    // "As an additional cost to cast creature spells, you may pay any amount of mana.":
    // Grizzly Bears ({1}{G}).
    for (lands, most) in [(2, 0), (3, 1), (6, 4)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", lands);
        t.battlefield(P0, "Chorus of the Conclave");
        let spell = t.hand(P0, "Grizzly Bears");
        pay(&mut t, &[Answer::Number(most as i64)]);
        t.cast(P0, spell).go();
        let expected = match most {
            0 => vec![],
            n => vec![UpTo(Some(n))],
        };
        assert_eq!(offers(&t, "any amount of mana"), expected, "{lands} lands");
        t.resolve_all();
        let bears = t.named_on_battlefield("Grizzly Bears")[0];
        assert_eq!(t.counters(bears, counters::PLUS1), most);
    }
}

#[test]
fn a_cost_that_leaves_the_spell_too_few_targets_isnt_offered() {
    cr!("601.2b", "601.2c", "700.2a", "702.33a", "702.42a", "702.174a");
    for s in [
        "Blood Beckoning",
        "Peerless Recycling",
        "Comet Storm",
        "Betrayal of Flesh",
    ] {
        supported(s);
    }
    // "Return target creature card from your graveyard to your hand. If this spell was
    // kicked, instead return two target creature cards ...", and the same with a gift. One
    // card to target is enough only for the spell without its additional cost.
    for (name, cost, land) in [
        ("Blood Beckoning", "kicker", "Swamp"),
        ("Peerless Recycling", "gift", "Forest"),
    ] {
        for (cards, offered) in [(1, vec![]), (2, vec![Once])] {
            let mut t = TestGame::new(2);
            t.lands(P0, land, 4);
            let bears = (0..cards).map(|_| t.graveyard(P0, "Grizzly Bears"));
            let bears: Vec<_> = bears.collect();
            t.graveyard(P1, "Grizzly Bears");
            let spell = t.hand(P0, name);
            pay(&mut t, &[Answer::Bool(true)]);
            let targets: Vec<_> = bears.iter().map(|b| Entity::Object(*b)).collect();
            t.cast(P0, spell).targets(&targets).go();
            assert_eq!(offers(&t, cost), offered, "{name}, {cards} cards");
            t.resolve_all();
            assert!(bears.iter().all(|b| t.zone(*b) == Zone::Hand(P0)));
        }
    }
    // "Multikicker {1}. Choose any target, then choose another target for each time this
    // spell was kicked." Two players and two creatures.
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 9);
    let a = t.battlefield(P1, "Craw Wurm");
    let b = t.battlefield(P0, "Craw Wurm");
    let spell = t.hand(P0, "Comet Storm");
    pay(&mut t, &[Answer::Number(3)]);
    let any = [Entity::Object(a), Entity::Object(b)];
    let targets = [any[0], any[1], Entity::Player(P0), Entity::Player(P1)];
    t.cast(P0, spell).x(2).targets(&targets).go();
    assert_eq!(offers(&t, "multikicker"), vec![UpTo(Some(3))]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (18, 18));
    assert_eq!((t.g.obj(a).damage, t.g.obj(b).damage), (2, 2));
    // Entwined, both of Betrayal of Flesh's modes need their targets: "Destroy target
    // creature. / Return target creature card from your graveyard to the battlefield."
    for (card_in_graveyard, offered) in [(false, vec![]), (true, vec![Once])] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", 9);
        let wurm = t.battlefield(P1, "Craw Wurm");
        if card_in_graveyard {
            t.graveyard(P0, "Grizzly Bears");
        }
        let spell = t.hand(P0, "Betrayal of Flesh");
        pay(&mut t, &[Answer::Bool(true)]);
        t.cast(P0, spell).modes(&[0]).target(wurm).go();
        assert_eq!(offers(&t, "entwine"), offered);
        t.resolve_all();
        assert!(!t.on_battlefield(wurm));
        let back = t.named_on_battlefield("Grizzly Bears").len();
        assert_eq!(back, card_in_graveyard as usize);
    }
}

#[test]
fn a_cost_the_lands_pay_only_instead_of_the_mana_cost_isnt_offered() {
    cr!("118.3", "601.2b", "601.2h", "702.33a", "702.42a");
    // The lands pay the mana cost, and the optional cost, but not both. With `more` lands
    // they pay both.
    let lands: &[(&str, &str, &[(&str, usize)], &[(&str, usize)])] = &[
        // {2}{U}, kicker {1}{B}.
        (
            "Probe",
            "kicker",
            &[("Island", 1), ("Swamp", 1), ("Wastes", 1)],
            &[("Wastes", 2)],
        ),
        // {2}{U}, kicker {1}{B}.
        (
            "Phyrexian Espionage",
            "kicker",
            &[("Island", 1), ("Swamp", 1), ("Wastes", 1)],
            &[("Wastes", 2)],
        ),
        // {2}{R}, kicker {B}.
        (
            "Warhost's Frenzy",
            "kicker",
            &[("Mountain", 1), ("Swamp", 1), ("Wastes", 1)],
            &[("Wastes", 1)],
        ),
        // {5}{U}{U}, entwine {2}.
        (
            "Temporal Cascade",
            "entwine",
            &[("Island", 2), ("Wastes", 5)],
            &[("Wastes", 2)],
        ),
    ];
    for (name, cost, enough_for_one, more) in lands {
        supported(name);
        for both in [false, true] {
            let mut t = TestGame::new(2);
            for (land, n) in *enough_for_one {
                t.lands(P0, land, *n);
            }
            if both {
                for (land, n) in *more {
                    t.lands(P0, land, *n);
                }
            }
            let spell = t.hand(P0, name);
            pay(&mut t, &[Answer::Bool(true)]);
            t.cast(P0, spell).go();
            let expected = if both { vec![Once] } else { vec![] };
            assert_eq!(offers(&t, cost), expected, "{name}, both: {both}");
            assert_eq!(untapped_lands(&t), 0, "{name}");
        }
    }
}

/// The modes P0 was offered last (by index), and the fewest and most of them.
fn modes(t: &TestGame) -> (Vec<usize>, u32, u32) {
    let offer = |(_, d)| match d {
        Decision::ChooseModes {
            available,
            min,
            max,
            ..
        } => Some((available, min, max)),
        _ => None,
    };
    t.asked().into_iter().filter_map(offer).next_back().unwrap()
}

#[test]
fn a_mode_whose_cost_cant_be_paid_isnt_offered() {
    cr!("118.3", "601.2b", "601.2h", "700.2h", "702.172a", "702.183a");
    ruling!(
        "Unfortunate Accident",
        "You must choose at least one of the listed modes and pay its associated additional cost in order to cast a spell with spree."
    );
    // (The spell, the lands, the modes offered and how many of them: none if it can't be
    // cast.)
    let (ice, avarice, accident) = ("Ice Magic", "Insatiable Avarice", "Unfortunate Accident");
    #[rustfmt::skip]
    let cases: &[(&str, &[(&str, usize)], &[usize], u32)] = &[
        // {1}{U}, tiered: {0}, {2} or {5}{U}.
        (ice, &[("Island", 1)], &[], 0),
        (ice, &[("Island", 2)], &[0], 1),
        (ice, &[("Island", 3)], &[0], 1),
        (ice, &[("Island", 4)], &[0, 1], 1),
        (ice, &[("Island", 7)], &[0, 1], 1),
        (ice, &[("Island", 8)], &[0, 1, 2], 1),
        (ice, &[("Island", 1), ("Wastes", 7)], &[0, 1], 1),
        // {B}, spree: {2}, {B}{B}.
        (avarice, &[("Swamp", 2)], &[], 0),
        (avarice, &[("Swamp", 1), ("Wastes", 2)], &[0], 1),
        (avarice, &[("Swamp", 3)], &[0, 1], 1),
        (avarice, &[("Swamp", 4)], &[0, 1], 1),
        (avarice, &[("Swamp", 5)], &[0, 1], 2),
        (avarice, &[("Swamp", 2), ("Wastes", 3)], &[0], 1),
        // {B}, spree: {2}{B}, {1}.
        (accident, &[("Swamp", 1)], &[], 0),
        (accident, &[("Swamp", 3)], &[1], 1),
        (accident, &[("Swamp", 4)], &[0, 1], 1),
        (accident, &[("Swamp", 5)], &[0, 1], 2),
    ];
    for (name, lands, offered, most) in cases {
        supported(name);
        let what = format!("{name}, {lands:?}");
        let mut t = TestGame::new(2);
        for (land, n) in lands.iter() {
            t.lands(P0, land, *n);
        }
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.library_top(P0, "Forest");
        let spell = t.hand(P0, name);
        assert_eq!(castable(&mut t, spell), !offered.is_empty(), "{what}");
        if offered.is_empty() {
            assert!(t.cast(P0, spell).target(bears).try_go().is_err(), "{what}");
            continue;
        }
        // The last mode offered can be paid for.
        let last = *offered.last().unwrap();
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![last]));
        t.answer(P0, DecisionKind::Targets, Answer::Default);
        t.cast(P0, spell).go();
        assert_eq!(modes(&t), (offered.to_vec(), 1, *most), "{what}");
        let chosen = &t.g.obj(t.g.current(spell)).stack.as_ref().unwrap().chosen;
        assert_eq!(chosen.len(), 1, "{what}");
        assert_eq!(chosen[0].mode, Some(last), "{what}");
    }
    // Without an answer, a mode that can be paid for is chosen.
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let spell = t.hand(P0, accident);
    t.cast(P0, spell).go();
    t.resolve_all();
    assert!(t.on_battlefield(bears));
    assert_eq!(untapped_lands(&t), 0);
}

#[test]
fn escalate_is_offered_for_as_many_modes_as_can_be_paid_for() {
    cr!("118.3", "601.2b", "601.2h", "702.120a");
    // Borrowed Malevolence {B}: "Escalate {2}", two modes.
    supported("Borrowed Malevolence");
    for (lands, most) in [(1, 1), (2, 1), (3, 2)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", lands);
        let giant = t.battlefield(P1, "Hill Giant");
        let spell = t.hand(P0, "Borrowed Malevolence");
        let all: Vec<usize> = (0..most as usize).collect();
        let targets = vec![Entity::Object(giant); most as usize];
        t.cast(P0, spell).modes(&all).targets(&targets).go();
        assert_eq!(modes(&t), (vec![0, 1], 1, most), "{lands} lands");
        assert_eq!(untapped_lands(&t), if lands == 2 { 1 } else { 0 });
    }
    // Collective Effort {1}{W}{W}: "Escalate—Tap an untapped creature you control.", three
    // modes: neither a tapped creature nor an opponent's pays for it.
    supported("Collective Effort");
    for (untapped, most) in [(0, 1), (1, 2), (2, 3), (3, 3)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Plains", 3);
        let mut mine = Vec::new();
        for i in 0..=untapped {
            let bear = t.battlefield(P0, "Grizzly Bears");
            t.g.objects[bear.0 as usize].tapped = i == untapped;
            mine.push(bear);
        }
        let wurm = t.battlefield(P1, "Craw Wurm");
        let anthem = t.battlefield(P1, "Glorious Anthem");
        let spell = t.hand(P0, "Collective Effort");
        let all: Vec<usize> = (0..most as usize).collect();
        let targets = [Entity::Object(wurm), Entity::Object(anthem), P0.into()];
        t.cast(P0, spell)
            .modes(&all)
            .targets(&targets[..most as usize])
            .go();
        assert_eq!(modes(&t), (vec![0, 1, 2], 1, most), "{untapped} untapped");
        let left = mine.iter().filter(|b| !t.g.obj(**b).tapped).count();
        assert_eq!(left, untapped + 1 - most as usize);
    }
}

/// Whether P0 is offered casting `card`, from wherever it is.
fn castable(t: &mut TestGame, card: ObjectId) -> bool {
    t.g.turn.priority = Some(P0);
    let actions = t.g.legal_actions(P0);
    let casts = |a: &Action| matches!(a, Action::Cast { card: c, .. } if *c == card);
    actions.iter().any(casts)
}

#[test]
fn a_spell_that_costs_less_for_its_targets_can_be_cast_if_some_make_it_payable() {
    cr!("601.2c", "601.2f", "601.3", "118.3");
    ruling!(
        "Hinata, Dawn-Crowned",
        "count the number of players or objects that are targets of a spell as it is cast"
    );
    supported("Hinata, Dawn-Crowned");
    supported("Arc Lightning");
    // Arc Lightning, {2}{R}: "3 damage divided as you choose among one, two, or three
    // targets". Hinata makes it cost {1} less for each: with a Mountain, two are needed.
    for (helper, lands, can) in [
        ("Hinata, Dawn-Crowned", 1, true),
        ("Hinata, Dawn-Crowned", 0, false),
        ("Craw Wurm", 1, false),
        ("Craw Wurm", 3, true),
    ] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", lands);
        t.battlefield(P0, helper);
        let giant = t.battlefield(P1, "Craw Wurm");
        let spell = t.hand(P0, "Arc Lightning");
        assert_eq!(castable(&mut t, spell), can, "{helper}, {lands} lands");
        let targets = [Entity::Object(giant), Entity::Player(P1)];
        assert_eq!(t.cast(P0, spell).targets(&targets).try_go().is_ok(), can);
        t.resolve_all();
        let dealt = t.g.obj(giant).damage as i32 + 20 - t.life(P1);
        let want = if can { (3, 0) } else { (0, lands) };
        assert_eq!((dealt, untapped_lands(&t)), want, "{helper}, {lands} lands");
    }
    // With that Mountain, one target isn't enough.
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 1);
    t.battlefield(P0, "Hinata, Dawn-Crowned");
    let spell = t.hand(P0, "Arc Lightning");
    assert!(t.cast(P0, spell).target(P1).try_go().is_err());
}

#[test]
fn a_spell_that_costs_more_without_some_target_can_be_cast_with_it() {
    cr!("601.2c", "601.2f", "601.3", "118.3");
    supported("Mavinda, Students' Advocate");
    supported("Giant Growth");
    // "You may cast target instant or sorcery card from your graveyard this turn. If that
    // spell doesn't target a creature you control, it costs {8} more to cast this way."
    let mut t = TestGame::new(2);
    let mavinda = t.battlefield(P0, "Mavinda, Students' Advocate");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let growth = t.graveyard(P0, "Giant Growth");
    t.activate(P0, mavinda, 0, &[Entity::Object(growth)])
        .unwrap();
    t.resolve_all();
    let growth = t.g.current(growth);
    assert!(!castable(&mut t, growth), "no mana");
    t.lands(P0, "Forest", 1);
    assert!(castable(&mut t, growth), "targeting Mavinda");
    assert!(
        t.cast(P0, growth).target(bears).try_go().is_err(),
        "{{8}} more"
    );
    t.clear_answers();
    t.cast(P0, growth).target(mavinda).go();
    t.resolve_all();
    assert_eq!(t.g.obj(mavinda).power(), 5);
}
