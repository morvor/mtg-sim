//! Costs paid as an effect is applied: in full or not at all (CR 118.3; README reading 4),
//! unlike instructions, which are followed as far as possible (CR 609.3).

use crate::cards_enter::*;
use crate::common::*;
use crate::cr614::devour;
use crate::mimeoplasm::mimeoplasm;
use crate::that_many::{dralnu, hit};

fn sacrifice(filter: ObjFilter, count: u32) -> Template {
    Template::Sacrifice {
        player: PlayerExpr::You,
        filter,
        count: Some(count),
    }
}

fn discard() -> Template {
    Template::Discard {
        player: PlayerExpr::You,
        filter: ObjFilter::any(),
        count: 1,
    }
}

fn pay_life(n: u32) -> Template {
    Template::PayLife {
        player: PlayerExpr::You,
        amount: AmountExpr::Fixed(n),
    }
}

fn sacrifice_that_many() -> Template {
    Template::SacrificeThatMany {
        player: PlayerExpr::You,
        filter: ObjFilter::any(),
    }
}

fn untapped_lands() -> ObjFilter {
    ObjFilter::typed(Land).tapped(false)
}

/// Land 10 enters: "If this would enter, [cost] instead. If you do, put it onto the
/// battlefield. If you don't, put it into its owner's graveyard."
fn costly(s: &mut S, optional: bool, cost: Vec<Template>) {
    s.add(10, P0, Zone::Hand, chars("Costly Land", &[Land]));
    s.eff(if_you_do(1, 10, P0, optional, cost));
    s.step(vec![Event::play_land(10, P0)]);
}

/// "[This permanent] can't be sacrificed."
fn cant_be_sacrificed(s: &mut S, id: ObjectId) {
    s.restrict(Restriction {
        id: 100 + id,
        name: "can't be sacrificed".into(),
        source: Some(id),
        controller: P0,
        origin: Origin::Static {
            self_only: false,
            zones: vec![Zone::Battlefield],
        },
        pattern: Pattern::ZoneChange {
            object: ObjFilter::is(id),
            from: vec![Zone::Battlefield],
            to: vec![],
            causes: vec![Cause::Sacrifice],
            by: None,
            object_in_from_zone: false,
        },
    });
}

/// The objects that changed zones, in order.
fn moved(out: &Outcome) -> Vec<ObjectId> {
    zone_changes(out).iter().map(|z| z.object).collect()
}

fn objects(ids: &[ObjectId]) -> Vec<OptionValue> {
    ids.iter().map(|o| OptionValue::Object(*o)).collect()
}

#[test]
fn a_land_that_cant_be_sacrificed_doesnt_pay() {
    cr!("614.17b", "118.3", "101.2");
    // Lotus Vale with two or three untapped lands, one of which can't be sacrificed.
    for lands in [2, 3] {
        let mut s = S::new(2);
        lotus_vale(&mut s, 1, 10);
        for id in 20..20 + lands {
            forest(&mut s, id, P0);
        }
        cant_be_sacrificed(&mut s, 20);
        s.step(vec![Event::play_land(10, P0)]);
        let out = s.run();
        assert!(out.decisions.is_empty());
        if lands == 2 {
            assert_eq!(moved(&out), vec![10]);
            assert_eq!(zone_of(&out, 10), Zone::Graveyard);
        } else {
            assert_eq!(moved(&out), vec![21, 22, 10]);
            assert_eq!(zone_of(&out, 10), Zone::Battlefield);
        }
    }
}

#[test]
fn a_creature_that_cant_be_sacrificed_isnt_chosen() {
    cr!("614.17b", "608.2d", "609.3");
    ruling!(
        "Assault Suit",
        "You also can't sacrifice it to pay a cost that requires you to sacrifice a creature."
    );
    ruling!(
        "Assault Suit",
        "you must sacrifice one of them. You can't try to sacrifice the equipped creature, fail, and therefore ignore the effect."
    );
    let creature = || ObjFilter::typed(Creature);
    for others in [0, 1] {
        let board = || {
            let mut s = S::new(2);
            for id in 20..=20 + others {
                s.creature(id, P0, "Bear", 2, 2);
            }
            cant_be_sacrificed(&mut s, 20);
            s
        };
        // An optional cost: offered only with another creature.
        let mut s = board();
        costly(&mut s, true, vec![sacrifice(creature(), 1)]);
        let out = s.run();
        assert_eq!(out.decisions.len(), others as usize);
        assert_eq!(moved(&out), [vec![10], vec![21, 10]][others as usize]);
        // An instruction: the other creature, if there is one.
        let mut s = board();
        s.step(vec![Event::Sacrifice {
            player: P0,
            filter: creature(),
            count: Some(1),
        }]);
        let out = s.run();
        assert!(out.decisions.is_empty());
        assert_eq!(moved(&out), [vec![], vec![21]][others as usize]);
        // Devour 1: only the other can be chosen.
        let mut s = board();
        s.add(10, P0, Zone::Stack, creature_chars("Devourer", 1, 1));
        s.eff(devour(1, 10, 1));
        s.step(vec![Event::resolve_permanent(10, P0)]);
        s.script(vec![Answer::Indices(vec![0])]);
        let out = s.run();
        assert_eq!(moved(&out), [vec![10], vec![21, 10]][others as usize]);
        let counters = &out.state.obj(10).unwrap().counters;
        assert_eq!(counters.get("+1/+1").copied().unwrap_or(0), others);
    }
}

#[test]
fn an_instruction_to_sacrifice_two_lands_takes_the_only_one() {
    cr!("609.3", "101.3", "614.6");
    // No "if you do": "sacrifice two untapped lands" is followed as far as possible, as a
    // step's instruction, as what replaces an event, and as what is done before entering.
    let mut s = S::new(2);
    forest(&mut s, 20, P0);
    s.step(vec![Event::Sacrifice {
        player: P0,
        filter: untapped_lands(),
        count: Some(2),
    }]);
    let out = s.run();
    assert_eq!(moved(&out), vec![20]);
    assert_eq!(out.ignored.len(), 1);

    let events = vec![sacrifice(untapped_lands(), 2)];
    for (action, gone) in [
        (
            Action::ReplaceWith {
                events: events.clone(),
            },
            vec![20],
        ),
        (Action::Before { events }, vec![20, 10]),
    ] {
        let mut s = S::new(2);
        s.add(10, P0, Zone::Hand, chars("Costly Land", &[Land]));
        forest(&mut s, 20, P0);
        s.eff(Effect::self_ability(
            1,
            10,
            P0,
            Pattern::enters(ObjFilter::this()),
            action,
        ));
        s.step(vec![Event::play_land(10, P0)]);
        let out = s.run();
        assert_eq!(moved(&out), gone);
        assert_eq!(out.ignored.len(), 1);
    }
}

#[test]
fn a_cost_of_several_parts_is_paid_in_full_or_not_at_all() {
    cr!("118.3", "118.12", "119.4");
    // "Sacrifice a land, discard a card and pay 2 life instead. If you do, ...".
    for optional in [false, true] {
        for (land, card, life_total) in [
            (true, true, 2),
            (false, true, 20),
            (true, false, 20),
            (true, true, 1),
        ] {
            let mut s = S::new(2);
            s.player(P0).life = life_total;
            let cost = vec![sacrifice(untapped_lands(), 1), discard(), pay_life(2)];
            costly(&mut s, optional, cost);
            if land {
                forest(&mut s, 20, P0);
            }
            if card {
                s.add(21, P0, Zone::Hand, chars("Card", &[Sorcery]));
            }
            let out = s.run();
            if land && card && life_total >= 2 {
                assert_eq!(moved(&out), vec![20, 21, 10]);
                assert_eq!(zone_of(&out, 10), Zone::Battlefield);
                assert_eq!(life(&out, P0), life_total - 2);
                assert_eq!(out.decisions.len(), usize::from(optional));
            } else {
                assert_eq!(moved(&out), vec![10]);
                assert_eq!(zone_of(&out, 10), Zone::Graveyard);
                assert_eq!(life(&out, P0), life_total);
                assert!(out.decisions.is_empty());
            }
        }
    }
    // Two payments of life are one cost too.
    for (life_total, left) in [(3, 3), (4, 0)] {
        let mut s = S::new(2);
        s.player(P0).life = life_total;
        costly(&mut s, false, vec![pay_life(2), pay_life(2)]);
        assert_eq!(life(&s.run(), P0), left);
    }
}

#[test]
fn an_object_pays_for_one_part_of_a_cost() {
    cr!("118.3", "118.12", "701.21a");
    // "Sacrifice N creatures and a land instead. If you do, ...". 20 and 21 are land
    // creatures, 22 and 23 creatures.
    let run = |creatures: u32, there: &[ObjectId], answers: Option<Vec<Answer>>| {
        let mut s = S::new(2);
        let cost = vec![
            sacrifice(ObjFilter::typed(Creature), creatures),
            sacrifice(ObjFilter::typed(Land), 1),
        ];
        costly(&mut s, false, cost);
        for id in there {
            s.creature(*id, P0, "Dryad", 1, 1);
            if *id < 22 {
                s.obj(*id).chars.types.push(Land);
            }
        }
        if let Some(a) = answers {
            s.script(a);
        }
        s.run()
    };
    // One land creature can't be both.
    let out = run(1, &[20], None);
    assert_eq!(moved(&out), vec![10]);
    assert_eq!(zone_of(&out, 10), Zone::Graveyard);
    // With one other creature, that one is the creature: no choice.
    let out = run(1, &[20, 22], None);
    assert!(out.decisions.is_empty());
    assert_eq!(moved(&out), vec![22, 20, 10]);
    // Two creatures: any of the four, but not both land creatures.
    let there = [20, 21, 22, 23];
    let out = run(2, &there, None);
    assert_eq!(out.decisions[0].options, objects(&there));
    assert!(!out.decisions[0].defaulted);
    assert_eq!(moved(&out), vec![20, 22, 21, 10]);
    let out = run(2, &there, Some(vec![Answer::Indices(vec![0, 1])]));
    assert!(out.decisions[0].defaulted);
    assert_eq!(moved(&out), vec![20, 22, 21, 10]);
    let out = run(2, &there, Some(vec![Answer::Indices(vec![1, 3])]));
    assert!(!out.decisions[0].defaulted);
    assert_eq!(moved(&out), vec![21, 23, 20, 10]);
    let out = run(2, &there, Some(vec![Answer::Indices(vec![2, 3]), pick(1)]));
    assert_eq!(moved(&out), vec![22, 23, 21, 10]);
}

#[test]
fn that_many_permanents_dont_include_one_that_cant_be_sacrificed() {
    cr!("608.2d", "609.3", "614.17b");
    // Dralnu, who can't be sacrificed, and two or three other permanents; 3 damage: "sacrifice
    // that many permanents instead" is an instruction, followed as far as possible.
    for relics in [2, 3] {
        let mut s = dralnu(relics);
        cant_be_sacrificed(&mut s, 10);
        s.step(vec![hit(20, 3, true)]);
        let out = s.run();
        assert!(out.decisions.is_empty());
        assert!(damage_dealt(&out).is_empty());
        assert_eq!(moved(&out), (100..100 + relics).collect::<Vec<_>>());
        assert_eq!(out.ignored.len(), usize::from(relics < 3));
    }
}

#[test]
fn that_many_permanents_as_a_cost() {
    cr!("118.3", "118.12", "614.17b");
    // A made-up creature that would enter with two counters: "sacrifice that many permanents
    // instead. If you do, ...". One of the permanents can't be sacrificed.
    for (optional, others) in [(false, 1), (false, 2), (true, 1), (true, 2)] {
        let mut s = S::new(2);
        s.bf(20, P0, chars("Suited", &[Artifact]));
        cant_be_sacrificed(&mut s, 20);
        for id in 21..21 + others {
            s.bf(id, P0, chars("Relic", &[Artifact]));
        }
        s.add(10, P0, Zone::Stack, creature_chars("Hydra", 0, 0));
        s.eff(if_you_do(1, 10, P0, optional, vec![sacrifice_that_many()]));
        let mut ev = Event::resolve_permanent(10, P0);
        if let Event::ZoneChange(z) = &mut ev {
            z.enter.counters.insert("+1/+1".into(), 2);
        }
        s.step(vec![ev]);
        let out = s.run();
        let paid = others == 2;
        assert_eq!(moved(&out), [vec![10], vec![21, 22, 10]][usize::from(paid)]);
        assert_eq!(
            zone_of(&out, 10),
            [Zone::Graveyard, Zone::Battlefield][usize::from(paid)]
        );
        assert_eq!(out.decisions.len(), usize::from(optional && paid));
        assert_eq!(out.ignored.len(), usize::from(!optional && !paid));
    }
}

#[test]
fn that_many_permanents_for_the_damage_prevented() {
    cr!("615.5", "609.3");
    // "Prevent 2 of that damage. If damage is prevented this way, sacrifice that many
    // permanents": two of the three for 5 damage.
    let mut s = S::new(2);
    s.creature(10, P1, "Source", 5, 5);
    for id in [20, 21, 22] {
        s.bf(id, P0, chars("Relic", &[Artifact]));
    }
    s.eff(Effect::resolved(
        1,
        None,
        P0,
        Pattern::damage(ObjFilter::any(), RecipientFilter::player(PlayerRel::You)),
        Action::Prevent {
            amount: PreventAmount::Up(2),
            then: vec![sacrifice_that_many()],
        },
    ));
    s.step(vec![Event::damage(10, Target::Player(P0), 5)]);
    let out = s.run();
    assert_eq!(life(&out, P0), 17);
    assert_eq!(moved(&out).len(), 2);
}

/// P0's effect on a creature 10 of P1's that would enter; P0 may have left the game.
fn p0s_effect_on_p1s_creature(left: bool, action: Action) -> Outcome {
    let mut s = S::new(3);
    s.player(P0).left_game = left;
    s.bf(20, P1, chars("Relic", &[Artifact]));
    s.add(10, P1, Zone::Stack, creature_chars("Bear", 2, 2));
    let enters = Pattern::enters(ObjFilter::typed(Creature));
    s.eff(Effect::resolved(1, None, P0, enters, action));
    s.step(vec![Event::resolve_permanent(10, P1)]);
    s.run()
}

#[test]
fn no_part_of_a_cost_for_a_player_who_has_left_is_paid() {
    cr!("800.4f", "118.3", "118.12");
    let by = |player: PlayerExpr| {
        [
            Template::Sacrifice {
                player,
                filter: ObjFilter::any(),
                count: Some(1),
            },
            Template::PayLife {
                player,
                amount: AmountExpr::Fixed(2),
            },
        ]
    };
    let [p1_sacrifices, p1_pays] = by(PlayerExpr::EventPlayer);
    let [_, you_pay] = by(PlayerExpr::You);
    let if_paid = |optional, cost| Action::IfYouDo {
        optional,
        cost,
        otherwise_to: Zone::Graveyard,
    };
    for left in [false, true] {
        // "That player sacrifices a permanent and you pay 2 life": P1's part isn't paid either.
        let cost = vec![p1_sacrifices.clone(), you_pay.clone()];
        let out = p0s_effect_on_p1s_creature(left, if_paid(false, cost));
        assert!(out.decisions.is_empty());
        assert_eq!(life(&out, P0), if left { 20 } else { 18 });
        assert_eq!(zone_of(&out, 20) == Zone::Battlefield, left);
        assert_eq!(zone_of(&out, 10) == Zone::Battlefield, !left);
        assert_eq!(out.ignored.len(), usize::from(left));
        assert!(out.ignored.iter().all(|i| i.reason.contains("800.4f")));

        // A mandatory cost only P1 pays is paid, whether or not the effect's controller left.
        let cost = vec![p1_sacrifices.clone(), p1_pays.clone()];
        let out = p0s_effect_on_p1s_creature(left, if_paid(false, cost.clone()));
        assert_eq!(life(&out, P1), 18);
        assert_eq!(moved(&out), vec![20, 10]);
        assert_eq!(zone_of(&out, 10), Zone::Battlefield);

        // An optional one is P0's choice, which nobody makes for them.
        let out = p0s_effect_on_p1s_creature(left, if_paid(true, cost));
        assert_eq!(out.decisions.len(), usize::from(!left));
        assert_eq!(life(&out, P1), if left { 20 } else { 18 });

        // "You may pay 2 life. If you don't, it enters tapped."
        let cost = vec![you_pay.clone()];
        let out = p0s_effect_on_p1s_creature(left, Action::EnterOptionalCost { cost });
        assert_eq!(out.decisions.len(), usize::from(!left));
        assert_eq!(life(&out, P0), if left { 20 } else { 18 });
        assert_eq!(out.state.obj(10).unwrap().tapped, left);
    }
}

#[test]
fn a_card_that_cant_be_exiled_isnt_exiled_for_the_mimeoplasm() {
    cr!("614.17b", "118.3", "118.12");
    // Creature cards 20 and 21, and maybe 23, in graveyards; 20 can't be exiled.
    for third in [false, true] {
        let mut s = mimeoplasm();
        if third {
            s.add(23, P0, Zone::Graveyard, creature_chars("Wall", 0, 7));
        }
        s.restrict(Restriction {
            id: 100,
            name: "can't be exiled".into(),
            source: None,
            controller: P0,
            origin: Origin::Resolved,
            pattern: Pattern::ZoneChange {
                object: ObjFilter::is(20),
                from: vec![],
                to: vec![Zone::Exile],
                causes: vec![],
                by: None,
                object_in_from_zone: false,
            },
        });
        let out = s.run();
        assert_eq!(zone_of(&out, 20), Zone::Graveyard);
        assert_eq!(
            zone_of(&out, 21),
            [Zone::Graveyard, Zone::Exile][usize::from(third)]
        );
        // Not offered with only one other card; else to exile them, and which to copy.
        assert_eq!(out.decisions.len(), [0, 2][usize::from(third)]);
    }
}
