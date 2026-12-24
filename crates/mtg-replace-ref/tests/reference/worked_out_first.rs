//! Applying a replacement effect doesn't carry out what it says, it settles what will be
//! done: how every permanent of a step enters is worked out with every other object still
//! where it is, then what the effects have players do is done together, then the permanents
//! enter (README reading 12).

use crate::cards_enter::{forest, heart_of_yavimaya, land_equilibrium};
use crate::cards_enter_reveal::{grumgully, plus_one};
use crate::cards_zones::containment_priest;
use crate::common::*;
use crate::cr614::{breeding_pool, devour};
use crate::enter_choices::{elder, ghoul};
use crate::simultaneous::{moved, rescuer_sphinx};

fn all(n: usize) -> Answer {
    Answer::Indices((0..n).collect())
}

#[test]
fn thromok_devouring_corpsejack_menace_gets_twice_the_counters() {
    cr!("614.12", "614.13", "616.1f", "614.4");
    ruling!(
        "Corpsejack Menace",
        "If a creature you control would enter the battlefield with a number of +1/+1 counters on it, it enters with twice that many instead."
    );
    ruling!(
        "Thromok the Insatiable",
        "If it devours two creatures, it will enter with two +1/+1 counters for each of them, for a total of four +1/+1 counters."
    );
    let mut s = S::new(2);
    s.add(
        10,
        P0,
        Zone::Stack,
        creature_chars("Thromok the Insatiable", 0, 0),
    );
    // Devour X, for the two creatures there are.
    s.eff(devour(1, 10, 2));
    s.creature(20, P0, "Corpsejack Menace", 4, 4);
    s.eff(Effect::static_ability(
        2,
        20,
        P0,
        Pattern::PutCounters {
            on: RecipientFilter::object(you_creature()),
            counter: Some("+1/+1".into()),
            effect_only: false,
            by: None,
        },
        Action::ModifyCount {
            multiply: 2,
            divide: 1,
            add: 0,
        },
    ));
    s.creature(21, P0, "Bear", 2, 2);
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![all(2)]);
    let out = s.run();
    assert_eq!(plus_one(&out, 10), 8);
    assert_eq!(moved(&out), vec![vec![20, 21], vec![10]]);
}

#[test]
fn rescuer_sphinx_returning_metallic_mimic_gets_its_counter() {
    cr!("614.12", "614.13", "616.1e", "616.1f");
    ruling!(
        "Metallic Mimic",
        "Metallic Mimic's second ability starts applying immediately."
    );
    // "Each other creature you control of the chosen type [Sphinx] enters with an additional
    // +1/+1 counter on it."
    for first in [1, 2] {
        let mut s = S::new(2);
        rescuer_sphinx(&mut s, 1, 10);
        s.obj(10).chars.subtypes = vec!["Sphinx".into()];
        s.creature(20, P0, "Metallic Mimic", 2, 1);
        s.eff(Effect::static_ability(
            2,
            20,
            P0,
            Pattern::enters(ObjFilter {
                subtypes: vec!["Sphinx".into()],
                ..you_creature().other()
            }),
            Action::EnterWithCounters {
                counter: "+1/+1".into(),
                amount: 1,
            },
        ));
        s.step(vec![Event::resolve_permanent(10, P0)]);
        s.script(vec![pick_effect(first), pick_object(20)]);
        let out = s.run();
        assert_eq!(zone_of(&out, 20), Zone::Hand);
        assert_eq!(plus_one(&out, 10), 2, "first {first}");
    }
}

#[test]
fn what_an_effect_counts_counts_what_will_be_sacrificed() {
    cr!("614.12", "614.13", "616.1f");
    // "As long as you control two or more creatures, creatures you control enter with a
    // +1/+1 counter": Thunder-Thrash Elder devours one of P0's two creatures.
    for first in [1, 2] {
        let mut s = S::new(2);
        elder(&mut s, 1, 10, Zone::Stack);
        s.bf(20, P0, chars("Banner", &[Enchantment]));
        s.eff(
            Effect::static_ability(
                2,
                20,
                P0,
                Pattern::enters(you_creature()),
                Action::EnterWithCounters {
                    counter: "+1/+1".into(),
                    amount: 1,
                },
            )
            .when(Condition::YouControl {
                filter: ObjFilter::typed(Creature),
                at_least: 2,
            }),
        );
        s.creature(21, P0, "Bear", 2, 2);
        s.creature(22, P0, "Bear", 2, 2);
        s.step(vec![Event::resolve_permanent(10, P0)]);
        s.script(vec![pick_effect(first), all(1)]);
        let out = s.run();
        assert_eq!(zone_of(&out, 21), Zone::Graveyard);
        assert_eq!(plus_one(&out, 10), 4, "first {first}");
    }
}

#[test]
fn mycoloth_and_sutured_ghoul_entering_together() {
    cr!("614.12a", "614.12b", "614.13", "614.13a");
    ruling!(
        "Mycoloth",
        "All creatures devoured this way are sacrificed at the same time."
    );
    // "At the time you're deciding what to exile for the Ghoul, the things you want to devour
    // for Mycoloth are still on the battlefield, and thus aren't legal choices" (Cranial
    // Insertion, December 8, 2014). Everything chosen moves together, then both enter.
    for mycoloth_first in [true, false] {
        let mut s = S::new(2);
        s.add(10, P0, Zone::Library, creature_chars("Mycoloth", 4, 4));
        s.eff(devour(1, 10, 2));
        ghoul(&mut s, 2, 11, Zone::Library);
        s.creature(20, P0, "Bear", 2, 2);
        s.add(30, P0, Zone::Graveyard, creature_chars("Elf", 1, 1));
        let mut step = vec![
            Event::enter(10, Zone::Library, P0),
            Event::enter(11, Zone::Library, P0),
        ];
        if !mycoloth_first {
            step.reverse();
        }
        s.step(step);
        s.script(vec![all(1), all(1)]);
        let out = s.run();
        let offered: Vec<_> = out.decisions.iter().map(|d| d.options.clone()).collect();
        let mut expected = vec![vec![OptionValue::Object(20)], vec![OptionValue::Object(30)]];
        if !mycoloth_first {
            expected.reverse();
        }
        assert_eq!(offered, expected);
        assert_eq!(moved(&out), vec![vec![20, 30], vec![10, 11]]);
        assert_eq!(zone_of(&out, 20), Zone::Graveyard);
        assert_eq!(plus_one(&out, 10), 2);
    }
}

/// Thief of Blood: "As this creature enters, remove all counters from all permanents. This
/// creature enters with a +1/+1 counter on it for each counter removed this way."
fn thief_of_blood(s: &mut S, eff: EffectId, id: ObjectId) {
    s.add(
        id,
        P0,
        Zone::Graveyard,
        creature_chars("Thief of Blood", 1, 1),
    );
    s.eff(Effect::self_ability(
        eff,
        id,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterRemoveCounters {
            filter: ObjFilter::any(),
            counters_each: ("+1/+1".into(), 1),
        },
    ));
}

#[test]
fn thieves_of_blood_entering_together_dont_share_the_counters() {
    cr!("614.12", "614.12b", "614.13");
    ruling!(
        "Thief of Blood",
        "you can apply the replacement effect of any of them. That one will enter with additional +1/+1 counters due to its own ability and the others will not."
    );
    ruling!(
        "Thief of Blood",
        "loyalty counters are removed from planeswalkers"
    );
    for order in [[10, 11], [11, 10]] {
        let mut s = S::new(2);
        thief_of_blood(&mut s, 1, 10);
        thief_of_blood(&mut s, 2, 11);
        s.creature(20, P0, "Bear", 2, 2);
        s.obj(20).counters.insert("+1/+1".into(), 2);
        s.obj(20).counters.insert("flying".into(), 1);
        s.bf(21, P1, chars("Planeswalker", &[Planeswalker]));
        s.obj(21).counters.insert("loyalty".into(), 4);
        s.player(P1).counters.insert("experience".into(), 3);
        // The Bear can still be devoured, and Grumgully's counter is an additional one.
        elder(&mut s, 3, 12, Zone::Graveyard);
        s.step(
            [order[0], order[1], 12]
                .map(|o| Event::enter(o, Zone::Graveyard, P0))
                .to_vec(),
        );
        s.script(vec![all(1)]);
        let out = s.run();
        assert_eq!(plus_one(&out, order[0]), 7);
        assert_eq!(plus_one(&out, order[1]), 0);
        assert_eq!(plus_one(&out, 12), 3);
        assert_eq!(out.state.obj(21).unwrap().counters.get("loyalty"), Some(&0));
        assert_eq!(out.state.player(P1).unwrap().counters["experience"], 3);
        // Three kinds removed, once each, with the Bear's sacrifice; then all three enter.
        assert_eq!(out.groups.len(), 2);
        assert_eq!(out.groups[0].len(), 4);
        assert_eq!(moved(&out), vec![vec![20], vec![10, 11, 12]]);
    }
}

#[test]
fn what_is_done_as_a_permanent_enters_isnt_done_if_it_doesnt_enter() {
    cr!("614.6", "614.12", "614.13", "616.1f");
    // README reading 12. Thunder-Thrash Elder, put onto the battlefield under Containment
    // Priest, would devour a Bear, and is exiled instead of entering.
    for first in [1, 2] {
        let mut s = S::new(2);
        elder(&mut s, 1, 10, Zone::Graveyard);
        containment_priest(&mut s, 2, 20, P1, Zone::Battlefield);
        s.creature(21, P0, "Bear", 2, 2);
        s.step(vec![Event::enter(10, Zone::Graveyard, P0)]);
        s.script(vec![pick_effect(first), all(1)]);
        let out = s.run();
        assert_eq!(zone_of(&out, 10), Zone::Exile);
        assert_eq!(zone_of(&out, 21), Zone::Battlefield, "first {first}");
        assert_eq!(moved(&out), vec![vec![10]]);
    }
    // What isn't used can be used for a permanent worked out later: P0, at 2 life, chooses to
    // pay for the first Breeding Pool, which is exiled, and can pay for the second. The same
    // goes for a creature to devour, and for counters to remove.
    let exile = |eff, id| {
        Effect::resolved(
            eff,
            None,
            P1,
            Pattern::enters(ObjFilter::is(id)),
            Action::ChangeDestination {
                to: Zone::Exile,
                counters: Default::default(),
            },
        )
    };
    let enter = |s: &mut S, zone: Zone| {
        s.step(vec![Event::enter(10, zone, P0), Event::enter(11, zone, P0)]);
    };
    let mut s = S::new(2);
    s.player(P0).life = 2;
    breeding_pool(&mut s, 1, 10, P0, Zone::Hand);
    breeding_pool(&mut s, 2, 11, P0, Zone::Hand);
    s.eff(exile(3, 10));
    enter(&mut s, Zone::Hand);
    s.script(vec![pick_effect(1), yes(), yes()]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    assert!(!out.state.obj(11).unwrap().tapped);
    assert_eq!(life(&out, P0), 0);

    let mut s = S::new(2);
    elder(&mut s, 1, 10, Zone::Hand);
    elder(&mut s, 2, 11, Zone::Hand);
    s.creature(21, P0, "Bear", 2, 2);
    s.eff(exile(3, 10));
    enter(&mut s, Zone::Hand);
    s.script(vec![pick_effect(1), all(1), all(1)]);
    assert_eq!(plus_one(&s.run(), 11), 3);

    let mut s = S::new(2);
    thief_of_blood(&mut s, 1, 10);
    thief_of_blood(&mut s, 2, 11);
    s.creature(21, P0, "Bear", 2, 2);
    s.obj(21).counters.insert("+1/+1".into(), 2);
    s.eff(exile(3, 10));
    enter(&mut s, Zone::Graveyard);
    s.script(vec![pick_effect(1)]);
    assert_eq!(plus_one(&s.run(), 11), 2);
}

#[test]
fn what_is_done_instead_of_entering_is_done_wherever_the_permanent_goes() {
    cr!("614.1a", "614.6", "616.1f");
    // Heart of Yavimaya: "sacrifice a Forest instead. If you do, put this land onto the
    // battlefield", which another effect then has exiled instead.
    let mut s = S::new(2);
    heart_of_yavimaya(&mut s, 1, 10, P0, Zone::Hand);
    forest(&mut s, 21, P0);
    s.eff(Effect::resolved(
        2,
        None,
        P1,
        Pattern::enters(ObjFilter::typed(Land)),
        Action::ChangeDestination {
            to: Zone::Exile,
            counters: Default::default(),
        },
    ));
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![pick_effect(1)]);
    let out = s.run();
    assert_eq!(moved(&out), vec![vec![21], vec![10]]);
    assert_eq!(zone_of(&out, 10), Zone::Exile);
}

#[test]
fn land_equilibrium_counts_a_forest_that_will_be_sacrificed() {
    cr!("616.1", "616.1f");
    // README reading 12: P0 controls a land and P1 a Forest. Whichever effect is applied
    // first, and whether or not another land (12) enters with Heart of Yavimaya, both apply.
    for with_another in [false, true] {
        for first in [1, 2] {
            let mut s = S::new(2);
            land_equilibrium(&mut s, 1, 20, P0);
            forest(&mut s, 23, P0);
            heart_of_yavimaya(&mut s, 2, 10, P1, Zone::Hand);
            forest(&mut s, 21, P1);
            let mut step = vec![Event::enter(10, Zone::Hand, P1)];
            if with_another {
                s.add(12, P1, Zone::Hand, chars("Other Land", &[Land]));
                step.push(Event::enter(12, Zone::Hand, P1));
            }
            s.step(step);
            s.script(vec![pick_effect(first)]);
            let out = s.run();
            assert_eq!(moved(&out)[0], vec![21]);
            assert_eq!(
                moved(&out)[1],
                if with_another { vec![10, 12] } else { vec![10] }
            );
            let times = out.applied().iter().filter(|e| **e == 1).count();
            assert_eq!(times, 1 + usize::from(with_another), "first {first}");
        }
    }
}

#[test]
fn a_copy_of_a_copy_that_is_devoured_has_its_abilities() {
    cr!("707.2", "614.12", "614.13");
    // Clone copies 21, which is a copy of 30 (its abilities are 30's), while the Elder
    // entering with it devours 21.
    let mut s = S::new(2);
    elder(&mut s, 1, 10, Zone::Hand);
    s.add(11, P0, Zone::Hand, creature_chars("Clone", 0, 0));
    s.eff(Effect::self_ability(
        2,
        11,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopy {
            of: ObjFilter::is(21),
            optional: false,
            add_types: vec![],
            tapped: false,
        },
    ));
    s.creature(21, P0, "Bear", 2, 2);
    s.obj(21).abilities_from = Some(30);
    s.step(vec![
        Event::enter(10, Zone::Hand, P0),
        Event::enter(11, Zone::Hand, P0),
    ]);
    s.script(vec![all(1)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 21), Zone::Graveyard);
    let clone = out.state.obj(11).unwrap();
    assert_eq!(clone.chars.name, "Bear");
    assert_eq!(clone.abilities_from, Some(30));
}

#[test]
fn an_effect_that_enters_tapped_and_has_something_done() {
    cr!("614.1c", "616.1");
    // One effect: "This creature enters tapped with a sacrifice of any number of creatures".
    let mut s = S::new(2);
    s.add(10, P0, Zone::Stack, creature_chars("Glutton", 1, 1));
    let sacrifice = devour(1, 10, 1).action;
    s.eff(Effect::self_ability(
        1,
        10,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::All {
            actions: vec![sacrifice, Action::EnterTapped { tapped: true }],
        },
    ));
    s.creature(21, P0, "Bear", 2, 2);
    grumgully(&mut s, 2, 22, P0, Zone::Battlefield);
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![pick_effect(1), all(2)]);
    let out = s.run();
    assert!(out.state.obj(10).unwrap().tapped);
    assert_eq!(plus_one(&out, 10), 3);
}
