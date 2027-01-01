//! CR 614.17b, 118.3: "If an event can't happen, a player can't choose to pay a cost that
//! includes that event." Counters that can't be removed (Fear of Sleep Paralysis: "Stun counters
//! can't be removed from permanents your opponents control.") don't pay for costs that remove
//! counters, and the automatic mana payment doesn't count on them either.

use crate::r105_util::card_from_text;
use mtg_engine::card::{card, CardDef};
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::mana::{ManaCost, SpendContext};
use mtg_engine::mana_abilities::{pay_mana, plan_payment};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const FEAR: &str = "Fear of Sleep Paralysis";

fn supported(name: &str) {
    let c = card(name);
    assert!(c.is_fully_supported(), "{name}: {:?}", c.unsupported_text());
}

fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn put(t: &mut TestGame, on: ObjectId, kind: &str, n: u32) {
    if n > 0 {
        t.g.add_counters(e(on), kind, n, None);
    }
}

/// Whether activating an ability of `source` that isn't a mana ability is among P0's legal
/// actions.
fn listed(t: &mut TestGame, source: ObjectId) -> bool {
    t.g.turn.priority = Some(P0);
    let of_it = |a: &Action| matches!(a, Action::Activate { source: s, .. } if *s == source);
    t.g.legal_actions(P0).iter().any(of_it)
}

/// Whether casting `card` is among P0's legal actions.
fn castable(t: &mut TestGame, card: ObjectId) -> bool {
    t.g.turn.priority = Some(P0);
    let method = CastMethod::Normal;
    (t.g.legal_actions(P0)).contains(&Action::Cast { card, method })
}

/// How often at most P0 was offered to pay a repeatable additional cost.
fn most_offered(t: &TestGame) -> Option<u32> {
    t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::OptionalCost {
            repeatable: true,
            max,
            ..
        } => max,
        _ => None,
    })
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

/// "[Kind] counters can't be removed from permanents your opponents control."
fn seal(kind: &str) -> CardDef {
    let text = format!("{kind} counters can't be removed from permanents your opponents control.");
    card_from_text("Seal of Counters", "{2}", "Enchantment", None, &text)
}

#[test]
fn counters_that_cant_be_removed_dont_pay_for_an_ability() {
    cr!("614.17b", "118.3", "602.2b");
    supported(FEAR);
    // Soul Diviner: "{T}, Remove a counter from an artifact, creature, land, or planeswalker you
    // control: Draw a card." The others: "{1}, Remove three counters from among creatures you
    // control: Draw a card." and "{3}, Remove three counters from among creatures you control:
    // Mill three cards, ..."
    for (name, lands, need) in [
        ("Soul Diviner", 0, 1),
        ("Lieutenant Commander Data", 1, 3),
        ("Tayam, Luminous Enigma", 3, 3),
    ] {
        supported(name);
        // Three stun counters on the Bears, and +1/+1 counters on them or on a Hill Giant.
        // (Whose Fear of Sleep Paralysis, the +1/+1 counters, whether P0 can pay.)
        for (whose, others, can_pay) in [
            (P1, need - 1, false),
            (P1, need, true),
            (P0, need - 1, true),
        ] {
            for on_the_bears in [false, true] {
                let case = format!("{name}, {whose:?}, {others}, {on_the_bears}");
                let mut t = TestGame::new(2);
                t.battlefield(whose, FEAR);
                t.lands(P0, "Wastes", lands);
                let source = t.battlefield(P0, name);
                let bears = t.battlefield(P0, "Grizzly Bears");
                let giant = t.battlefield(P0, "Hill Giant");
                let other = if on_the_bears { bears } else { giant };
                put(&mut t, bears, "stun", 3);
                put(&mut t, other, "+1/+1", others);
                // P0 would rather use the stun counters (the second kind, where both are there).
                for _ in 0..need {
                    t.answer_choose(P0, &[e(bears)]);
                    t.answer(P0, DecisionKind::Option, Answer::Index(1));
                }
                assert_eq!(listed(&mut t, source), can_pay, "{case}");
                let paid = t.activate(P0, source, 0, &[]).is_ok();
                assert_eq!(paid, can_pay, "{case}");
                let left = [t.counters(bears, "stun"), t.counters(other, "+1/+1")];
                if whose == P1 {
                    assert_eq!(left, [3, if paid { 0 } else { others }], "{case}");
                } else {
                    assert_eq!(left[0] + left[1], 3 + others - need, "{case}");
                }
            }
        }
    }
}

#[test]
fn x_counters_are_removed_from_one_that_has_that_many_to_remove() {
    // Moxite Refinery: "{2}, {T}, Remove X counters from an artifact or creature you control:
    // Choose one ... Put X charge counters on target artifact."
    cr!("614.17b", "118.3", "107.3a", "602.2b");
    supported(FEAR);
    supported("Moxite Refinery");
    for (x, can_pay) in [(2, true), (3, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, FEAR);
        t.lands(P0, "Wastes", 2);
        let refinery = t.battlefield(P0, "Moxite Refinery");
        let axe = t.battlefield(P0, "Bonesplitter");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        put(&mut t, bears, "stun", 3);
        put(&mut t, giant, "stun", 1);
        put(&mut t, giant, "+1/+1", 2);
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
        t.answer_choose(P0, &[e(bears)]);
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        let paid = t.activate(P0, refinery, 0, &[e(axe)]).is_ok();
        assert_eq!(paid, can_pay, "{x}");
        let greatest = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::ChooseX { max, .. } => Some(max),
            _ => None,
        });
        assert_eq!(greatest, Some(2), "not the three stun counters");
        assert_eq!(t.counters(bears, "stun"), 3);
        assert_eq!(t.counters(giant, "stun"), 1);
        assert_eq!(t.counters(giant, "+1/+1"), if paid { 0 } else { 2 });
        t.resolve_all();
        assert_eq!(t.counters(axe, "charge"), if paid { 2 } else { 0 });
    }
}

#[test]
fn of_two_costs_that_remove_counters_neither_is_paid_with_one_that_stays() {
    // Hierophant Bio-Titan, {10}{G}{G}: "you may remove any number of +1/+1 counters from among
    // creatures you control. This spell costs {2} less to cast for each counter removed this
    // way.", cast "by removing a counter from a creature you control in addition to paying their
    // other costs" (Falco Spara, Pactweaver).
    cr!("614.17b", "118.3", "601.2b", "601.2h");
    supported(FEAR);
    supported("Hierophant Bio-Titan");
    supported("Falco Spara, Pactweaver");
    // (+1/+1 counters, a Fear of Sleep Paralysis of P1's, the most +1/+1 counters offered for the
    // first cost), with a stun counter and eight lands.
    for (counters, fear, most) in [(2, false, Some(2)), (2, true, None), (3, true, Some(2))] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 8);
        if fear {
            t.battlefield(P1, FEAR);
        }
        let falco = t.battlefield(P0, "Falco Spara, Pactweaver");
        t.g.objects[falco.0 as usize].counters.clear();
        let bears = t.battlefield(P0, "Grizzly Bears");
        put(&mut t, bears, "stun", 1);
        put(&mut t, bears, "+1/+1", counters);
        let titan = t.library_top(P0, "Hierophant Bio-Titan");
        assert_eq!(castable(&mut t, titan), most.is_some());
        let Some(most) = most else { continue };
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(most));
        t.cast(P0, titan).go();
        assert_eq!(most_offered(&t), Some(most as u32));
        assert_eq!(t.counters(bears, "stun"), u32::from(fear));
        assert_eq!(t.counters(bears, "+1/+1"), 0);
    }
}

#[test]
fn the_creature_whose_counters_pay_isnt_sacrificed_for_mana_first() {
    // Tayam, Luminous Enigma's {3} and three counters, with a Wastes and Ashnod's Altar
    // ("Sacrifice a creature: Add {C}{C}."): the creature to sacrifice is the one whose stun
    // counters can't be removed, whichever came first.
    cr!("614.17b", "118.3", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    supported(FEAR);
    for stunned_first in [true, false] {
        for fear in [true, false] {
            let mut t = TestGame::new(2);
            if fear {
                t.battlefield(P1, FEAR);
            }
            t.battlefield(P0, "Ashnod's Altar");
            t.lands(P0, "Wastes", 1);
            let [a, b] = [0; 2].map(|_| t.battlefield(P0, "Grizzly Bears"));
            let (stunned, strong) = if stunned_first { (a, b) } else { (b, a) };
            put(&mut t, stunned, "stun", 3);
            put(&mut t, strong, "+1/+1", 3);
            let tayam = t.battlefield(P0, "Tayam, Luminous Enigma");
            assert!(listed(&mut t, tayam));
            t.activate(P0, tayam, 0, &[]).unwrap();
            if fear {
                assert!(t.on_battlefield(strong), "{stunned_first}");
                assert_eq!(t.counters(strong, "+1/+1"), 0);
            }
            let there = [stunned, strong, tayam].map(|c| t.on_battlefield(c));
            assert_eq!(there.iter().filter(|x| !**x).count(), 1, "one sacrificed");
        }
    }
    // Without the other creature's counters there's nothing to pay with.
    let mut t = TestGame::new(2);
    t.battlefield(P1, FEAR);
    t.lands(P0, "Wastes", 3);
    let bears = t.battlefield(P0, "Grizzly Bears");
    put(&mut t, bears, "stun", 3);
    let tayam = t.battlefield(P0, "Tayam, Luminous Enigma");
    assert!(!listed(&mut t, tayam));
}

#[test]
fn an_abilitys_own_counters_that_stay_dont_pay_for_it() {
    // "Remove a +1/+1 counter from this creature: It deals 1 damage to any target."
    // (Triskelion); "Remove a +1/+1 counter from this creature: Add {C}." (Workhorse), a mana
    // ability; and "any number of +1/+1 counters from among creatures you control" (Hierophant
    // Bio-Titan), none of which can be removed.
    cr!("614.17b", "118.3", "605.3b", "601.2b");
    for sealed in [false, true] {
        let mut t = TestGame::new(2);
        if sealed {
            t.custom(P1, seal("+1/+1"), Zone::Battlefield);
        }
        let trike = t.battlefield(P0, "Triskelion");
        let horse = t.battlefield(P0, "Workhorse");
        for c in [trike, horse] {
            t.g.objects[c.0 as usize].counters.clear();
            put(&mut t, c, "+1/+1", 4);
        }
        assert_eq!(listed(&mut t, trike), !sealed);
        let shot = t.activate(P0, trike, 0, &[Entity::Player(P1)]);
        assert_eq!(shot.is_ok(), !sealed);
        t.resolve_all();
        assert_eq!(t.life(P1), if sealed { 20 } else { 19 });
        assert_eq!(pays(&t, "{4}"), !sealed);
        assert!(!pays(&t, "{5}"));
        assert_eq!(t.activate(P0, horse, 0, &[]).is_ok(), !sealed);
        let left = if sealed { [4, 4] } else { [3, 3] };
        assert_eq!([trike, horse].map(|c| t.counters(c, "+1/+1")), left);
        // {10}{G}{G} with ten lands: for one counter at least. With twelve, none has to be
        // removed, and no removing is offered that can't be done.
        for lands in [10, 12] {
            let mut t = TestGame::new(2);
            if sealed {
                t.custom(P1, seal("+1/+1"), Zone::Battlefield);
            }
            t.lands(P0, "Forest", lands);
            let bears = t.battlefield(P0, "Grizzly Bears");
            put(&mut t, bears, "+1/+1", 3);
            let titan = t.hand(P0, "Hierophant Bio-Titan");
            assert_eq!(castable(&mut t, titan), lands == 12 || !sealed);
            if lands == 12 {
                t.answer(P0, DecisionKind::OptionalCost, Answer::Number(3));
                t.cast(P0, titan).go();
                assert_eq!(most_offered(&t), (!sealed).then_some(3));
                assert_eq!(t.counters(bears, "+1/+1"), if sealed { 3 } else { 0 });
            }
        }
    }
}

#[test]
fn storage_counters_that_stay_make_no_mana() {
    // Mage-Ring Network: "{T}, Remove any number of storage counters from this land: Add {C} for
    // each storage counter removed this way." Dreadship Reef: "{1}, Remove X storage counters from
    // this land: Add X mana in any combination of {U} and/or {B}."
    cr!("614.17b", "118.3", "605.3b", "107.3a");
    interp!("automatic-mana-payment");
    for (name, others, cost) in [
        ("Mage-Ring Network", 0, "{3}"),
        ("Dreadship Reef", 1, "{U}{B}"),
    ] {
        supported(name);
        for sealed in [false, true] {
            let mut t = TestGame::new(2);
            if sealed {
                t.custom(P1, seal("storage"), Zone::Battlefield);
            }
            t.lands(P0, "Wastes", others);
            let land = t.battlefield(P0, name);
            put(&mut t, land, "storage", 3);
            assert_eq!(pays(&t, cost), !sealed, "{name}");
            // Its other abilities go on working.
            assert!(pays(&t, "{1}"));
            t.answer(P0, DecisionKind::X, Answer::Number(3));
            let paid = t.activate(P0, land, 2, &[]).is_ok();
            let made = t.g.player(P0).mana_pool.total() >= 3;
            assert_eq!(paid && made, !sealed, "{name}");
            assert_eq!(t.counters(land, "storage"), if sealed { 3 } else { 0 });
        }
    }
}

#[test]
fn a_cost_paid_on_resolution_isnt_offered_for_counters_that_stay() {
    // "At the beginning of your upkeep, sacrifice Chisei unless you remove a counter from a
    // permanent you control."
    cr!("614.17b", "118.3", "118.12a");
    supported(FEAR);
    let chisei = "Chisei, Heart of Oceans";
    supported(chisei);
    for (others, kept) in [(0, false), (1, true)] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, FEAR);
        let spirit = t.battlefield(P0, chisei);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        put(&mut t, bears, "stun", 2);
        put(&mut t, giant, "+1/+1", others);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(bears)]);
        let from = t.asked().len();
        t.resolve_all();
        let asked = t.asked()[from..]
            .iter()
            .any(|(_, d)| matches!(d, Decision::YesNo { .. }));
        assert_eq!(asked, kept);
        assert_eq!(t.on_battlefield(spirit), kept);
        assert_eq!(
            (t.counters(bears, "stun"), t.counters(giant, "+1/+1")),
            (2, 0)
        );
    }
}
