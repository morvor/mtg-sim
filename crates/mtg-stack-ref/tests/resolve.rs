//! Resolving with illegal targets (CR 608.2b–c), permanent and Aura spells (608.3),
//! countering (701.6), untargeted effects (115.10).

mod common;
use common::*;
use mtg_data::{cr, cr_example, ruling};

#[test]
fn sorins_thirst_with_an_illegal_target_doesnt_resolve() {
    cr!("608.2b");
    cr_example!("608.2b", "Sorin’s Thirst is a black instant");
    ruling!(
        "Sorin's Thirst",
        "the spell doesn’t resolve. You won’t gain 2 life."
    );
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let id = cast(
        &mut g,
        P0,
        cards::sorins_thirst(),
        Announcement::targets(ts(&[o(bear)])),
    );
    g.obj_mut(bear)
        .chars
        .protection
        .push(Quality::Color(Color::Black));
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
    assert_eq!(g.players[P0].life, 20);
    // The spell is put into its owner's graveyard.
    assert!(!g.obj(id).exists);
    assert_eq!(g.objects.last().unwrap().zone, Zone::Graveyard);
    // A legal target: damage and life.
    let bear2 = g.add_permanent(P1, cards::grizzly_bears());
    let id = cast(
        &mut g,
        P0,
        cards::sorins_thirst(),
        Announcement::targets(ts(&[o(bear2)])),
    );
    let ev = g.resolve(id);
    assert_eq!(damage_to(&ev, o(bear2)), 2);
    assert_eq!(g.players[P0].life, 22);
}

#[test]
fn a_target_that_changed_zones_is_illegal_even_if_it_came_back() {
    cr!("608.2b", "400.7");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let id = cast(
        &mut g,
        P0,
        cards::psionic_blast(),
        Announcement::targets(ts(&[o(bear)])),
    );
    let in_hand = g.move_to(bear, Zone::Hand).unwrap();
    let back = g.move_to(in_hand, Zone::Battlefield).unwrap();
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
    // No part of the effect happens: not even the 2 damage to you.
    assert_eq!(g.players[P0].life, 20);
    assert_eq!(g.obj(back).damage, 0);
    let id = cast(
        &mut g,
        P0,
        cards::psionic_blast(),
        Announcement::targets(ts(&[o(back)])),
    );
    let ev = g.resolve(id);
    assert_eq!(damage_to(&ev, o(back)), 4);
    assert_eq!(damage_to(&ev, p(P0)), 2);
}

#[test]
fn plague_spores_one_permanent_legal_for_one_instance_only() {
    cr!("608.2b");
    cr_example!("608.2b", "Plague Spores reads");
    let mut g = Game::new(2);
    let arbor = g.add_permanent(P1, cards::dryad_arbor());
    let id = cast(
        &mut g,
        P0,
        cards::plague_spores(),
        Announcement::targets(vec![vec![o(arbor)], vec![o(arbor)]]),
    );
    g.obj_mut(arbor).chars.colors = vec![Color::Black];
    assert_eq!(g.legal_now(id), vec![vec![false], vec![true]]);
    let ev = g.resolve(id);
    assert!(resolved(&ev, id));
    assert!(ev.contains(&Event::Destroyed(arbor)));
}

#[test]
fn electrolyze_partly_illegal_deals_only_the_legal_share() {
    cr!("608.2b", "601.2d");
    ruling!(
        "Electrolyze",
        "the remaining target is dealt 1 damage, not 2. You'll still draw a card."
    );
    ruling!("Electrolyze", "If all chosen targets are illegal as Electrolyze tries to resolve, it won't resolve and none of its effects will happen.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    let ann = || Announcement::targets(ts(&[o(bear), o(elves)])).division(vec![vec![1, 1]]);
    let id = cast(&mut g, P0, cards::electrolyze(), ann());
    let elves2 = g.move_to(elves, Zone::Hand).unwrap();
    let ev = g.resolve(id);
    assert_eq!(damage_to(&ev, o(bear)), 1);
    assert_eq!(damage_to(&ev, o(elves)), 0);
    assert_eq!(g.players[P0].cards_drawn, 1);
    // Every target illegal: no damage, no card.
    let elves3 = g.move_to(elves2, Zone::Battlefield).unwrap();
    let ann = Announcement::targets(ts(&[o(bear), o(elves3)])).division(vec![vec![1, 1]]);
    let id = cast(&mut g, P0, cards::electrolyze(), ann);
    g.move_to(bear, Zone::Hand);
    g.move_to(elves3, Zone::Hand);
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
    assert_eq!(g.players[P0].cards_drawn, 1);
}

#[test]
fn arc_lightning_keeps_the_original_division() {
    cr!("608.2b", "601.2d");
    ruling!("Arc Lightning", "the original division of damage still applies but no damage is dealt to the illegal targets. If all targets are illegal, Arc Lightning doesn’t resolve.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    let ann = Announcement::targets(ts(&[o(bear), o(elves), p(P1)])).division(vec![vec![1, 1, 1]]);
    let id = cast(&mut g, P0, cards::arc_lightning(), ann);
    // The elves become illegal but stay on the battlefield.
    g.obj_mut(elves).chars.shroud = true;
    let ev = g.resolve(id);
    assert_eq!(damage_to(&ev, o(bear)), 1);
    assert_eq!(damage_to(&ev, o(elves)), 0);
    assert_eq!(g.obj(elves).damage, 0);
    assert_eq!(damage_to(&ev, p(P1)), 1);
    assert_eq!(g.players[P1].life, 19);
}

#[test]
fn fiery_justice_life_gain_happens_with_every_damage_target_illegal() {
    cr!("608.2b");
    ruling!("Fiery Justice", "If each target for the damage-dealing effect becomes illegal while the target for the life-gaining effect remains legal, that player gains 5 life even though no damage is dealt.");
    ruling!("Fiery Justice", "If all targets become illegal, including the target opponent for the life-gaining effect, Fiery Justice doesn't resolve.");
    ruling!(
        "Fiery Justice",
        "the original division of damage still applies, but no damage is dealt to illegal targets."
    );
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    let ann = || {
        Announcement::targets(vec![vec![o(bear), o(elves)], vec![p(P1)]])
            .division(vec![vec![3, 2], vec![]])
    };
    let id = cast(&mut g, P0, cards::fiery_justice(), ann());
    g.obj_mut(elves).chars.shroud = true;
    let ev = g.resolve(id);
    assert_eq!(damage_to(&ev, o(bear)), 3);
    assert_eq!(damage_to(&ev, o(elves)), 0);
    assert_eq!(g.players[P1].life, 25);
    // Every damage target illegal, the opponent still legal.
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    let bear2 = g.add_permanent(P1, cards::grizzly_bears());
    let ann = Announcement::targets(vec![vec![o(bear2), o(elves)], vec![p(P1)]])
        .division(vec![vec![3, 2], vec![]]);
    let id = cast(&mut g, P0, cards::fiery_justice(), ann);
    g.move_to(elves, Zone::Graveyard);
    g.move_to(bear2, Zone::Graveyard);
    let ev = g.resolve(id);
    assert!(resolved(&ev, id));
    assert_eq!(g.players[P1].life, 30);
    // Every target illegal: the opponent gained hexproof.
    let bear3 = g.add_permanent(P1, cards::grizzly_bears());
    let ann =
        Announcement::targets(vec![vec![o(bear3)], vec![p(P1)]]).division(vec![vec![5], vec![]]);
    let id = cast(&mut g, P0, cards::fiery_justice(), ann);
    g.move_to(bear3, Zone::Graveyard);
    g.players[P1].hexproof = true;
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
}

#[test]
fn abzan_charm_loses_the_illegal_targets_counter() {
    cr!("608.2b", "601.2d");
    ruling!("Abzan Charm", "the +1/+1 counter that would have been put on that creature is lost. It can't be put on the remaining legal target.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let elves = g.add_permanent(P0, cards::llanowar_elves());
    let ann = Announcement::targets(ts(&[o(bear), o(elves)]))
        .modes(&[2])
        .division(vec![vec![1, 1]]);
    let id = cast(&mut g, P0, cards::abzan_charm(), ann);
    g.obj_mut(elves).chars.shroud = true;
    let ev = g.resolve(id);
    assert_eq!(g.obj(bear).counters, 1);
    assert_eq!(g.obj(elves).counters, 0);
    assert!(!ev.contains(&Event::Counters { obj: elves, n: 1 }));
}

#[test]
fn fireball_divides_evenly_among_the_targets_legal_on_resolution() {
    cr!("608.2b");
    ruling!("Fireball", "Fireball's damage is divided as Fireball resolves, not as it's cast, because there are no choices involved. The division involves only targets that are still legal as Fireball resolves.");
    ruling!("Fireball", "If those creatures are all still legal targets as Fireball resolves, it deals 1 damage to each of them.");
    ruling!("Fireball", "if the number of legal targets at the time Fireball resolves is greater than X, none of them will be dealt any damage.");
    let mut g = Game::new(2);
    let cs: Vec<ObjId> = (0..3)
        .map(|_| g.add_permanent(P1, cards::grizzly_bears()))
        .collect();
    let all: Vec<TargetRef> = cs.iter().map(|c| o(*c)).collect();
    let id = cast(
        &mut g,
        P0,
        cards::fireball(),
        Announcement::targets(ts(&all)).x(5),
    );
    let ev = g.resolve(id);
    for c in &cs {
        assert_eq!(damage_to(&ev, o(*c)), 1);
    }
    // One of three leaves: 5 divided between two, rounded down.
    let id = cast(
        &mut g,
        P0,
        cards::fireball(),
        Announcement::targets(ts(&all)).x(5),
    );
    g.move_to(cs[2], Zone::Graveyard);
    let ev = g.resolve(id);
    assert_eq!(damage_to(&ev, o(cs[0])), 2);
    // More legal targets than X: no damage.
    let more: Vec<TargetRef> = (0..3)
        .map(|_| o(g.add_permanent(P1, cards::llanowar_elves())))
        .collect();
    let id = cast(
        &mut g,
        P0,
        cards::fireball(),
        Announcement::targets(ts(&more)).x(2),
    );
    let ev = g.resolve(id);
    assert!(resolved(&ev, id));
    assert!(!ev.iter().any(|e| matches!(e, Event::Damage { .. })));
}

#[test]
fn hex_destroys_the_creatures_still_legal() {
    cr!("608.2b");
    ruling!("Hex", "If some of the creatures become illegal targets before the spell resolves, Hex will still destroy the rest of them.");
    let mut g = Game::new(2);
    let cs: Vec<ObjId> = (0..6)
        .map(|_| g.add_permanent(P1, cards::grizzly_bears()))
        .collect();
    let id = cast(
        &mut g,
        P0,
        cards::hex(),
        Announcement::targets(ts(&cs.iter().map(|c| o(*c)).collect::<Vec<_>>())),
    );
    g.obj_mut(cs[0]).chars.shroud = true;
    let ev = g.resolve(id);
    assert!(!ev.contains(&Event::Destroyed(cs[0])));
    for c in &cs[1..] {
        assert!(ev.contains(&Event::Destroyed(*c)));
    }
}

#[test]
fn swords_to_plowshares_uses_the_power_it_last_had() {
    cr!("608.2b", "608.2h");
    ruling!("Swords to Plowshares", "Use the power of the creature from when it was last on the battlefield to determine how much life is gained.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    g.obj_mut(bear).pt_mod = (3, 3);
    let id = cast(
        &mut g,
        P0,
        cards::swords_to_plowshares(),
        Announcement::targets(ts(&[o(bear)])),
    );
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::Exiled(bear)));
    assert_eq!(g.players[P1].life, 25);
    // An illegal target: nothing, not even the life.
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    let id = cast(
        &mut g,
        P0,
        cards::swords_to_plowshares(),
        Announcement::targets(ts(&[o(elves)])),
    );
    g.obj_mut(elves)
        .chars
        .protection
        .push(Quality::Color(Color::White));
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
    assert_eq!(g.players[P1].life, 25);
}

#[test]
fn a_negative_or_zero_amount_does_nothing() {
    cr!("107.1b", "119.9", "120.8");
    let mut g = Game::new(2);
    // Swords to Plowshares on a creature with power -2: its controller gains no life (zero is
    // used), and gaining 0 life is no life gain event.
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    g.obj_mut(bear).pt_mod = (-4, 0);
    let id = cast(
        &mut g,
        P0,
        cards::swords_to_plowshares(),
        Announcement::targets(ts(&[o(bear)])),
    );
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::Exiled(bear)));
    assert_eq!(g.players[P1].life, 20);
    assert!(!ev.iter().any(|e| matches!(e, Event::LifeGained { .. })));
    // Fling sacrificing a 0-power Ornithopter deals no damage at all.
    let thopter = g.add_permanent(P0, cards::ornithopter());
    g.move_to(thopter, Zone::Graveyard);
    let id = cast(
        &mut g,
        P0,
        cards::fling(),
        Announcement::targets(ts(&[p(P1)])).sacrificed(thopter),
    );
    let ev = g.resolve(id);
    assert!(resolved(&ev, id));
    assert!(!ev.iter().any(|e| matches!(e, Event::Damage { .. })));
    // A creature with power -1 sacrificed: no damage, and no life gained by the target.
    let elves = g.add_permanent(P0, cards::llanowar_elves());
    g.obj_mut(elves).pt_mod = (-2, 0);
    g.move_to(elves, Zone::Graveyard);
    let id = cast(
        &mut g,
        P0,
        cards::fling(),
        Announcement::targets(ts(&[p(P1)])).sacrificed(elves),
    );
    let ev = g.resolve(id);
    assert!(!ev.iter().any(|e| matches!(e, Event::Damage { .. })));
    assert_eq!(g.players[P1].life, 20);
}

#[test]
fn fling_deals_the_sacrificed_creatures_power() {
    cr!("608.2h");
    ruling!("Fling", "Use the sacrificed creature's power as it last existed on the battlefield to determine how much damage Fling deals.");
    let mut g = Game::new(2);
    // A Grizzly Bears pumped to 5/5 is sacrificed: the card in the graveyard is a 2/2.
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    g.obj_mut(bear).pt_mod = (3, 3);
    let card = g.move_to(bear, Zone::Graveyard).unwrap();
    assert_eq!(g.obj(card).power(), 2);
    let id = cast(
        &mut g,
        P0,
        cards::fling(),
        Announcement::targets(ts(&[p(P1)])).sacrificed(bear),
    );
    let ev = g.resolve(id);
    assert_eq!(damage_to(&ev, p(P1)), 5);
    assert_eq!(g.players[P1].life, 15);
}

#[test]
fn orims_thunder_needs_the_artifacts_information() {
    cr!("608.2b");
    ruling!("Orim's Thunder", "Orim's Thunder won't be able to determine the artifact or enchantment's mana value. No damage will be dealt to the target creature, even if it remained a legal target.");
    ruling!("Orim's Thunder", "If only the creature has become an illegal target, the artifact or enchantment will still be destroyed.");
    ruling!(
        "Orim's Thunder",
        "(If both targets become illegal, Orim's Thunder won't resolve at all.)"
    );
    ruling!(
        "Orim's Thunder",
        "it's the source of damage dealt to the target creature, not the artifact or enchantment."
    );
    let mut g = Game::new(2);
    let kicked = |a: ObjId, c: ObjId| Announcement::targets(vec![vec![o(a)], vec![o(c)]]).kicks(1);
    // Legal: the creature is dealt the artifact's mana value, by Orim's Thunder.
    let stone = g.add_permanent(P1, cards::mind_stone());
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let id = cast(&mut g, P0, cards::orims_thunder(), kicked(stone, bear));
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::Destroyed(stone)));
    assert!(ev.contains(&Event::Damage {
        source: id,
        to: o(bear),
        amount: 2
    }));
    // The artifact illegal: no damage.
    let stone = g.add_permanent(P1, cards::mind_stone());
    let id = cast(&mut g, P0, cards::orims_thunder(), kicked(stone, bear));
    g.move_to(stone, Zone::Hand);
    let ev = g.resolve(id);
    assert!(resolved(&ev, id));
    assert_eq!(damage_to(&ev, o(bear)), 0);
    // The creature illegal: the artifact is still destroyed.
    let stone = g.add_permanent(P1, cards::mind_stone());
    let id = cast(&mut g, P0, cards::orims_thunder(), kicked(stone, bear));
    let bear2 = g.move_to(bear, Zone::Hand).unwrap();
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::Destroyed(stone)));
    // Both illegal.
    let stone = g.add_permanent(P1, cards::mind_stone());
    let bear = g.move_to(bear2, Zone::Battlefield).unwrap();
    let id = cast(&mut g, P0, cards::orims_thunder(), kicked(stone, bear));
    g.move_to(stone, Zone::Hand);
    g.move_to(bear, Zone::Hand);
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
}

#[test]
fn a_target_moved_by_an_earlier_part_isnt_affected_by_later_parts() {
    // Orim's Thunder kicked, with one artifact creature as both targets: the instructions are
    // followed in order, so it is destroyed first; "target creature" is then a card in a
    // graveyard (a new object), which can't be dealt the damage.
    cr!("608.2c", "400.7");
    let mut g = Game::new(2);
    let skite = g.add_permanent(P1, cards::spellskite());
    let id = cast(
        &mut g,
        P0,
        cards::orims_thunder(),
        Announcement::targets(vec![vec![o(skite)], vec![o(skite)]]).kicks(1),
    );
    let ev = g.resolve(id);
    assert!(resolved(&ev, id));
    assert!(ev.contains(&Event::Destroyed(skite)));
    assert!(
        !ev.iter().any(|e| matches!(e, Event::Damage { .. })),
        "no damage to a creature that is gone: {ev:?}"
    );
    assert_eq!(g.obj(skite).damage, 0);
    // "Return target creature to its owner's hand. Target creature gets +2/+2 until end of
    // turn." with one creature for both: the creature in the hand isn't pumped.
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let bounce_and_pump = (
        Characteristics::new("Bounce and Pump", &[CardType::Instant], &[Color::Blue]),
        SpellDef {
            name: "Bounce and Pump".into(),
            slots: vec![
                TargetSlot::one(Filter::Permanent(Pred::Type(CardType::Creature))),
                TargetSlot::one(Filter::Permanent(Pred::Type(CardType::Creature))),
            ],
            instrs: vec![
                Instr::ReturnToHand { slot: 0 },
                Instr::Pump {
                    slot: 1,
                    power: 2,
                    toughness: 2,
                },
            ],
            ..Default::default()
        },
    );
    let id = cast(
        &mut g,
        P0,
        bounce_and_pump,
        Announcement::targets(vec![vec![o(bear)], vec![o(bear)]]),
    );
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::ReturnedToHand(bear)));
    assert!(!ev.iter().any(|e| matches!(e, Event::Pumped { .. })));
}

#[test]
fn cryptic_command_counts_targets_across_both_modes() {
    cr!("608.2b", "700.2c");
    ruling!("Cryptic Command", "if you choose the second and fourth modes, and the permanent is an illegal target when Cryptic Command tries to resolve, you won’t draw a card.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let id = cast(
        &mut g,
        P0,
        cards::cryptic_command(),
        Announcement::targets(ts(&[o(bear)])).modes(&[1, 3]),
    );
    g.move_to(bear, Zone::Graveyard);
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
    assert_eq!(g.players[P0].cards_drawn, 0);
    // No targeted mode: it resolves and taps the opponents' creatures, hexproof or not
    // (115.10a: affected, not targeted).
    let scout = g.add_permanent(P1, cards::gladecover_scout());
    let mine = g.add_permanent(P0, cards::grizzly_bears());
    let id = cast(
        &mut g,
        P0,
        cards::cryptic_command(),
        Announcement::default().modes(&[2, 3]),
    );
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::Tapped(scout)));
    assert!(!ev.contains(&Event::Tapped(mine)));
    assert_eq!(g.players[P0].cards_drawn, 1);
}

#[test]
fn only_untapped_permanents_are_tapped_and_only_tapped_ones_untapped() {
    cr!("701.26a", "701.26b");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    g.obj_mut(elves).tapped = true;
    // Cryptic Command taps the untapped bear; the tapped elves aren't tapped again.
    let id = cast(
        &mut g,
        P0,
        cards::cryptic_command(),
        Announcement::default().modes(&[2, 3]),
    );
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::Tapped(bear)));
    assert!(!ev.contains(&Event::Tapped(elves)));
    // Emerald Charm's "untap target permanent" on an untapped permanent does nothing.
    let stone = g.add_permanent(P1, cards::mind_stone());
    let id = cast(
        &mut g,
        P0,
        cards::emerald_charm(),
        Announcement::targets(ts(&[o(stone)])).modes(&[0]),
    );
    let ev = g.resolve(id);
    assert!(resolved(&ev, id));
    assert!(!ev.contains(&Event::Untapped(stone)));
    let id = cast(
        &mut g,
        P0,
        cards::emerald_charm(),
        Announcement::targets(ts(&[o(bear)])).modes(&[0]),
    );
    assert!(g.resolve(id).contains(&Event::Untapped(bear)));
    assert!(!g.obj(bear).tapped);
}

#[test]
fn countering_a_spell() {
    cr!("701.6a");
    let mut g = Game::new(2);
    let bolt = cast(
        &mut g,
        P1,
        cards::lightning_bolt(),
        Announcement::targets(ts(&[p(P0)])),
    );
    let cancel = cast(
        &mut g,
        P0,
        cards::cancel(),
        Announcement::targets(ts(&[o(bolt)])),
    );
    let ev = g.resolve(cancel);
    assert!(ev.contains(&Event::Countered(bolt)));
    assert!(!g.obj(bolt).exists);
    assert!(g.stack.is_empty());
    // The countered spell is in its owner's graveyard; none of its effects happened.
    assert!(g
        .objects
        .iter()
        .any(|x| x.exists && x.previous == Some(bolt) && x.zone == Zone::Graveyard));
    assert_eq!(g.players[P0].life, 20);
    // Counter mode of Cryptic Command plus draw: the spell left the stack, Cryptic doesn't resolve.
    let bolt = cast(
        &mut g,
        P1,
        cards::lightning_bolt(),
        Announcement::targets(ts(&[p(P0)])),
    );
    let cc = cast(
        &mut g,
        P0,
        cards::cryptic_command(),
        Announcement::targets(ts(&[o(bolt)])).modes(&[0, 3]),
    );
    g.resolve(bolt);
    let ev = g.resolve(cc);
    assert!(ev.contains(&Event::DidNotResolve(cc)));
}

#[test]
fn horses_of_the_bruinen_up_to_two() {
    cr!("608.2b", "115.6");
    ruling!("Horses of the Bruinen", "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. The Ring won't tempt you.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let id = cast(
        &mut g,
        P0,
        cards::horses_of_the_bruinen(),
        Announcement::targets(ts(&[o(bear)])),
    );
    g.move_to(bear, Zone::Graveyard);
    let ev = g.resolve(id);
    assert!(!ev.contains(&Event::Note("the Ring tempts you".into())));
    // Zero targets: untargeted, it resolves and the Ring tempts you.
    let id = cast(
        &mut g,
        P0,
        cards::horses_of_the_bruinen(),
        Announcement::targets(vec![vec![]]),
    );
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::Note("the Ring tempts you".into())));
}

#[test]
fn a_card_that_left_the_graveyard_is_an_illegal_target() {
    cr!("608.2b", "115.2");
    let mut g = Game::new(2);
    let a = g.add(P0, Zone::Graveyard, cards::grizzly_bears());
    let b = g.add(P0, Zone::Graveyard, cards::forest());
    let id = cast(
        &mut g,
        P0,
        cards::regenesis(),
        Announcement::targets(ts(&[o(a), o(b)])),
    );
    g.move_to(a, Zone::Exile);
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::ReturnedToHand(b)));
    assert!(!ev.contains(&Event::ReturnedToHand(a)));
}

#[test]
fn a_dependent_target_that_changed_controller_is_illegal() {
    cr!("608.2b");
    ruling!("Blatant Thievery", "If a permanent changes controller after being targeted but before this spell resolves, you won't gain control of that permanent.");
    let mut g = Game::new(3);
    let b1 = g.add_permanent(P1, cards::grizzly_bears());
    let b2 = g.add_permanent(P2, cards::runeclaw_bear());
    let id = cast(
        &mut g,
        P0,
        cards::blatant_thievery(),
        Announcement::targets(vec![vec![o(b1)], vec![o(b2)]]),
    );
    g.obj_mut(b1).controller = P2;
    g.resolve(id);
    assert_eq!(g.obj(b1).controller, P2);
    assert_eq!(g.obj(b2).controller, P0);
}

#[test]
fn shifting_loyalties_exchanges_only_with_both_targets_legal() {
    cr!("608.2b", "701.12a", "701.12b");
    ruling!("Shifting Loyalties", "If one of the target permanents is an illegal target when Shifting Loyalties resolves, the exchange won’t happen. If both permanents are illegal targets (perhaps because they no longer share a card type), Shifting Loyalties won’t resolve.");
    ruling!("Shifting Loyalties", "If the same player controls both permanents when Shifting Loyalties resolves, nothing happens.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let thopter = g.add_permanent(P1, cards::ornithopter());
    let ann = || Announcement::targets(ts(&[o(bear), o(thopter)]));
    // Both legal: exchanged.
    let id = cast(&mut g, P0, cards::shifting_loyalties(), ann());
    g.resolve(id);
    assert_eq!(
        (g.obj(bear).controller, g.obj(thopter).controller),
        (P1, P0)
    );
    // One illegal: no exchange.
    let id = cast(&mut g, P0, cards::shifting_loyalties(), ann());
    g.obj_mut(bear).chars.shroud = true;
    let ev = g.resolve(id);
    assert!(resolved(&ev, id));
    assert_eq!(
        (g.obj(bear).controller, g.obj(thopter).controller),
        (P1, P0)
    );
    g.obj_mut(bear).chars.shroud = false;
    // They no longer share a card type: both illegal, it doesn't resolve.
    let id = cast(&mut g, P0, cards::shifting_loyalties(), ann());
    g.obj_mut(thopter).chars.types = vec![CardType::Artifact];
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
    // Same controller: nothing happens.
    g.obj_mut(thopter).chars.types = vec![CardType::Artifact, CardType::Creature];
    let id = cast(&mut g, P0, cards::shifting_loyalties(), ann());
    g.obj_mut(thopter).controller = P1;
    let ev = g.resolve(id);
    assert!(resolved(&ev, id));
    assert!(!ev.iter().any(|e| matches!(e, Event::ControlChanged { .. })));
}

#[test]
fn targets_now_controlled_by_one_player_are_both_illegal() {
    // Reading: a requirement among targets is checked again on resolution, and both
    // targets of a failing pair are illegal (as Shifting Loyalties' "no longer share a
    // card type").
    cr!("608.2b");
    let mut g = Game::new(3);
    let a = g.add_permanent(P1, cards::grizzly_bears());
    let b = g.add_permanent(P2, cards::runeclaw_bear());
    let c = g.add_permanent(P0, cards::llanowar_elves());
    let id = cast(
        &mut g,
        P0,
        cards::chaos_mutation(),
        Announcement::targets(ts(&[o(a), o(b), o(c)])),
    );
    g.obj_mut(b).controller = P1;
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::Exiled(c)));
    assert!(!ev.contains(&Event::Exiled(a)) && !ev.contains(&Event::Exiled(b)));
}

#[test]
fn an_aura_spell_with_an_illegal_target_goes_to_the_graveyard() {
    cr!("115.1b", "303.4a", "608.3b", "608.3c", "702.5a");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let stone = g.add_permanent(P1, cards::mind_stone());
    // "Enchant creature" restricts what it can target.
    assert!(!legal(
        &mut g,
        P0,
        cards::pacifism(),
        Announcement::targets(ts(&[o(stone)]))
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::pacifism(),
        Announcement::targets(ts(&[p(P1)]))
    ));
    let id = cast(
        &mut g,
        P0,
        cards::pacifism(),
        Announcement::targets(ts(&[o(bear)])),
    );
    let ev = g.resolve(id);
    let aura = ev
        .iter()
        .find_map(|e| match e {
            Event::EnteredBattlefield { obj, .. } => Some(*obj),
            _ => None,
        })
        .expect("Pacifism entered the battlefield");
    assert_eq!(g.obj(aura).attached_to, Some(o(bear)));
    assert_eq!(g.obj(aura).controller, P0);
    // The creature gains protection from white: Pacifism doesn't resolve.
    let id = cast(
        &mut g,
        P0,
        cards::pacifism(),
        Announcement::targets(ts(&[o(bear)])),
    );
    g.obj_mut(bear)
        .chars
        .protection
        .push(Quality::Color(Color::White));
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
    assert_eq!(g.objects.last().unwrap().zone, Zone::Graveyard);
}

#[test]
fn an_aura_that_enchants_a_player() {
    cr!("702.5d", "608.3b", "608.3c");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    assert!(!legal(
        &mut g,
        P0,
        cards::curse_of_the_pierced_heart(),
        Announcement::targets(ts(&[o(bear)]))
    ));
    let id = cast(
        &mut g,
        P0,
        cards::curse_of_the_pierced_heart(),
        Announcement::targets(ts(&[p(P1)])),
    );
    let ev = g.resolve(id);
    assert!(ev.iter().any(|e| matches!(
        e,
        Event::EnteredBattlefield { attached_to: Some(t), .. } if *t == p(P1)
    )));
    // The player gains hexproof before it resolves: it doesn't resolve.
    let id = cast(
        &mut g,
        P0,
        cards::curse_of_the_pierced_heart(),
        Announcement::targets(ts(&[p(P1)])),
    );
    g.players[P1].hexproof = true;
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
}

#[test]
fn an_ability_uses_its_sources_last_known_information() {
    cr!("608.2b", "113.7a", "702.16b");
    let mut g = Game::new(2);
    let pyro = g.add_permanent(P0, cards::prodigal_pyromancer());
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let id = g
        .activate(
            pyro,
            cards::pyromancer_ability(),
            Announcement::targets(ts(&[o(bear)])),
        )
        .unwrap();
    // The source leaves: the ability still resolves, and the creature deals the damage.
    g.move_to(pyro, Zone::Graveyard);
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::Damage {
        source: pyro,
        to: o(bear),
        amount: 1
    }));
    // With the source gone, the target gains protection from red: its last known
    // information (red) makes the target illegal.
    let pyro = g.add_permanent(P0, cards::prodigal_pyromancer());
    let id = g
        .activate(
            pyro,
            cards::pyromancer_ability(),
            Announcement::targets(ts(&[o(bear)])),
        )
        .unwrap();
    g.move_to(pyro, Zone::Graveyard);
    g.obj_mut(bear)
        .chars
        .protection
        .push(Quality::Color(Color::Red));
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
}

#[test]
fn hexproof_gained_against_the_spells_controller_after_a_control_change() {
    cr!("608.2b", "702.11b");
    let mut g = Game::new(2);
    let scout = g.add_permanent(P0, cards::gladecover_scout());
    let id = cast(
        &mut g,
        P0,
        cards::shock(),
        Announcement::targets(ts(&[o(scout)])),
    );
    g.obj_mut(scout).controller = P1;
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::DidNotResolve(id)));
}

#[test]
fn an_untargeted_ability_affects_creatures_it_couldnt_target() {
    cr!("115.10", "115.10a", "608.2h");
    ruling!("Odric, Lunarch Marshal", "The set of creatures affected by Odric's ability and how they are affected is determined as the ability resolves.");
    let mut g = Game::new(2);
    let odric = g.add_permanent(P0, cards::odric());
    // A creature P0 controls has hexproof (the trigger's condition for that keyword).
    g.add_permanent(P0, cards::gladecover_scout());
    let id = g
        .trigger(odric, P0, cards::odric_trigger(), Announcement::default())
        .unwrap();
    // A shroud creature that arrives before it resolves is affected too.
    let swallower = g.add_permanent(P0, cards::simic_sky_swallower());
    let theirs = g.add_permanent(P1, cards::grizzly_bears());
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::GainedKeyword {
        obj: swallower,
        keyword: "hexproof".into()
    }));
    assert!(ev.contains(&Event::GainedKeyword {
        obj: odric,
        keyword: "hexproof".into()
    }));
    assert!(!ev
        .iter()
        .any(|e| matches!(e, Event::GainedKeyword { obj, .. } if *obj == theirs)));
}

#[test]
fn hexproof_a_creature_gained_stops_opponents_from_targeting_it() {
    cr!("702.11b");
    let mut g = Game::new(2);
    let odric = g.add_permanent(P0, cards::odric());
    // A creature P0 controls has hexproof, so Odric's trigger grants it.
    g.add_permanent(P0, cards::gladecover_scout());
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let shock = || Announcement::targets(ts(&[o(bear)]));
    assert!(legal(&mut g, P1, cards::shock(), shock()));
    let id = g
        .trigger(odric, P0, cards::odric_trigger(), Announcement::default())
        .unwrap();
    g.resolve(id);
    assert!(!legal(&mut g, P1, cards::shock(), shock()));
    assert!(legal(&mut g, P0, cards::shock(), shock()));
}
