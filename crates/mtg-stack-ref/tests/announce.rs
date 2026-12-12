//! Legal targets and announcing them: CR 115, 601.2c–d, 603.3d, 700.2, 702.11, 702.16b,
//! 702.18a, 702.21a.

mod common;
use common::*;
use mtg_data::{cr, cr_example, ruling};

#[test]
fn any_target_means_creatures_players_planeswalkers_and_battles() {
    cr!("115.4", "115.2");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let pw = g.add_permanent(
        P1,
        Characteristics::new("Planeswalker", &[CardType::Planeswalker], &[]),
    );
    let battle = g.add_permanent(P1, Characteristics::new("Battle", &[CardType::Battle], &[]));
    let stone = g.add_permanent(P1, cards::mind_stone());
    let forest = g.add_permanent(P1, cards::forest());
    let in_yard = g.add(P1, Zone::Graveyard, cards::grizzly_bears());
    let other_spell = cast(
        &mut g,
        P1,
        cards::shock(),
        Announcement::targets(ts(&[p(P0)])),
    );
    let (c, d) = cards::lightning_bolt();
    let cands = g.spell_candidates(P0, c, d, &[], 0);
    assert_eq!(cands.len(), 1);
    let mut got = cands[0].clone();
    got.sort();
    let mut want = vec![p(P0), p(P1), o(bear), o(pw), o(battle)];
    want.sort();
    assert_eq!(got, want);
    for not in [stone, forest, in_yard, other_spell] {
        assert!(!legal(
            &mut g,
            P0,
            cards::lightning_bolt(),
            Announcement::targets(ts(&[o(not)]))
        ));
    }
}

#[test]
fn a_spell_cant_target_itself() {
    cr!("115.5");
    let mut g = Game::new(2);
    let bolt = cast(
        &mut g,
        P1,
        cards::lightning_bolt(),
        Announcement::targets(ts(&[p(P0)])),
    );
    let (c, d) = cards::cancel();
    let cands = g.spell_candidates(P0, c, d, &[], 0);
    // The Cancel being cast is on the stack too, but isn't among its own candidates.
    assert_eq!(cands, vec![vec![o(bolt)]]);
}

#[test]
fn one_instance_of_target_takes_different_targets_several_instances_may_repeat() {
    cr!("115.3", "601.2c");
    cr_example!("601.2c", "Tap two target creatures");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    // "Tap two target creatures": one instance, two different targets.
    let tap_two = (
        Characteristics::new("Tap Two", &[CardType::Instant], &[Color::Blue]),
        SpellDef {
            name: "Tap Two".into(),
            slots: vec![TargetSlot::range(
                Filter::Permanent(Pred::Type(CardType::Creature)),
                2,
                Some(2),
            )],
            ..Default::default()
        },
    );
    assert!(!legal(
        &mut g,
        P0,
        tap_two.clone(),
        Announcement::targets(ts(&[o(bear), o(bear)]))
    ));
    assert!(legal(
        &mut g,
        P0,
        tap_two,
        Announcement::targets(ts(&[o(bear), o(elves)]))
    ));
    // "Destroy target artifact and target land": one artifact land for both instances.
    let seat = g.add_permanent(
        P1,
        Characteristics::new(
            "Seat of the Synod",
            &[CardType::Artifact, CardType::Land],
            &[],
        ),
    );
    let destroy_two = (
        Characteristics::new("Destroy Two", &[CardType::Sorcery], &[Color::Red]),
        SpellDef {
            name: "Destroy Two".into(),
            slots: vec![
                TargetSlot::one(Filter::Permanent(Pred::Type(CardType::Artifact))),
                TargetSlot::one(Filter::Permanent(Pred::Type(CardType::Land))),
            ],
            instrs: vec![Instr::Destroy { slots: vec![0, 1] }],
            ..Default::default()
        },
    );
    let id = cast(
        &mut g,
        P0,
        destroy_two,
        Announcement::targets(vec![vec![o(seat)], vec![o(seat)]]),
    );
    assert!(g.resolve(id).contains(&Event::Destroyed(seat)));
}

#[test]
fn decimate_an_artifact_creature_for_two_instances_but_every_instance_needs_a_target() {
    cr!("115.3", "601.2c");
    ruling!(
        "Decimate",
        "it may be chosen as the target for more than one instance of the word"
    );
    let mut g = Game::new(2);
    let thopter = g.add_permanent(P1, cards::ornithopter());
    let forest = g.add_permanent(P1, cards::forest());
    let (c, d) = cards::decimate();
    // No enchantment: Decimate can't be cast.
    assert!(!g.can_cast(P0, c.clone(), d.clone(), &[], 0));
    let pac = g.add_permanent(P1, cards::pacifism().0);
    assert!(g.can_cast(P0, c, d, &[], 0));
    let ann = Announcement::targets(vec![
        vec![o(thopter)],
        vec![o(thopter)],
        vec![o(pac)],
        vec![o(forest)],
    ]);
    let id = cast(&mut g, P0, cards::decimate(), ann);
    let ev = g.resolve(id);
    for x in [thopter, pac, forest] {
        assert!(ev.contains(&Event::Destroyed(x)));
    }
}

#[test]
fn hex_needs_six_different_creatures() {
    cr!("115.3", "601.2c");
    ruling!(
        "Hex",
        "You must target six different creatures. If you can't, you can't cast Hex."
    );
    let mut g = Game::new(2);
    let mut cs: Vec<ObjId> = (0..5)
        .map(|_| g.add_permanent(P1, cards::grizzly_bears()))
        .collect();
    let (c, d) = cards::hex();
    assert!(!g.can_cast(P0, c.clone(), d.clone(), &[], 0));
    let mut ann: Vec<TargetRef> = cs.iter().map(|x| o(*x)).collect();
    ann.push(o(cs[0]));
    assert!(!legal(
        &mut g,
        P0,
        cards::hex(),
        Announcement::targets(ts(&ann))
    ));
    cs.push(g.add_permanent(P0, cards::llanowar_elves()));
    assert!(g.can_cast(P0, c, d, &[], 0));
}

#[test]
fn seeds_of_strength_may_target_one_creature_three_times() {
    cr!("115.3", "601.2c");
    ruling!(
        "Seeds of Strength",
        "You may choose the same creature as a target multiple times"
    );
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let id = cast(
        &mut g,
        P0,
        cards::seeds_of_strength(),
        Announcement::targets(vec![vec![o(bear)], vec![o(bear)], vec![o(bear)]]),
    );
    g.resolve(id);
    assert_eq!(g.obj(bear).pt_mod, (3, 3));
}

#[test]
fn another_target_must_differ_from_the_first() {
    cr!("115.4", "601.2c");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    assert!(!legal(
        &mut g,
        P0,
        cards::arc_trail(),
        Announcement::targets(vec![vec![o(bear)], vec![o(bear)]])
    ));
    assert!(legal(
        &mut g,
        P0,
        cards::arc_trail(),
        Announcement::targets(vec![vec![o(bear)], vec![p(P1)]])
    ));
    // Not a noncreature artifact.
    let stone = g.add_permanent(P1, cards::mind_stone());
    assert!(!legal(
        &mut g,
        P0,
        cards::arc_trail(),
        Announcement::targets(vec![vec![o(bear)], vec![o(stone)]])
    ));
}

#[test]
fn kicker_adds_a_target_only_when_kicked() {
    cr!("601.2c");
    ruling!(
        "Rushing River",
        "You choose a second target only if you choose to pay the Kicker cost."
    );
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    // Unkicked: one target instance.
    assert!(legal(
        &mut g,
        P0,
        cards::rushing_river(),
        Announcement::targets(ts(&[o(bear)]))
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::rushing_river(),
        Announcement::targets(vec![vec![o(bear)], vec![o(elves)]])
    ));
    // Kicked: two, and "another" target.
    let kicked = |t: Vec<Vec<TargetRef>>| Announcement::targets(t).kicks(1);
    assert!(!legal(
        &mut g,
        P0,
        cards::rushing_river(),
        kicked(ts(&[o(bear)]))
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::rushing_river(),
        kicked(vec![vec![o(bear)], vec![o(bear)]])
    ));
    let id = cast(
        &mut g,
        P0,
        cards::rushing_river(),
        kicked(vec![vec![o(bear)], vec![o(elves)]]),
    );
    let ev = g.resolve(id);
    assert!(
        ev.contains(&Event::ReturnedToHand(bear)) && ev.contains(&Event::ReturnedToHand(elves))
    );
}

#[test]
fn comet_storm_has_one_more_target_than_kicks_all_different() {
    cr!("601.2c", "115.3");
    ruling!("Comet Storm", "The number of targets you choose for Comet Storm is one more than the number of times it's kicked.");
    ruling!("Comet Storm", "Each target you choose must be different.");
    ruling!(
        "Comet Storm",
        "if you want Comet Storm to deal 4 damage to each of three different targets"
    );
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let a = |t: &[TargetRef], k| Announcement::targets(ts(t)).x(4).kicks(k);
    assert!(!legal(
        &mut g,
        P0,
        cards::comet_storm(),
        a(&[o(bear), p(P1)], 2)
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::comet_storm(),
        a(&[o(bear), p(P1), o(bear)], 2)
    ));
    let id = cast(
        &mut g,
        P0,
        cards::comet_storm(),
        a(&[o(bear), p(P1), p(P0)], 2),
    );
    let ev = g.resolve(id);
    for t in [o(bear), p(P1), p(P0)] {
        assert_eq!(damage_to(&ev, t), 4);
    }
}

#[test]
fn divided_damage_is_announced_with_at_least_one_to_each_target() {
    cr!("601.2d");
    ruling!("Electrolyze", "You divide the damage as you cast Electrolyze, not as it resolves. Each target must be assigned at least 1 damage.");
    ruling!("Arc Lightning", "You choose how many targets Arc Lightning has and how the damage is divided as you cast the spell. Each target must receive at least 1 damage.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let ann = |t: &[TargetRef], d: &[i32]| Announcement::targets(ts(t)).division(vec![d.to_vec()]);
    assert!(legal(
        &mut g,
        P0,
        cards::electrolyze(),
        ann(&[o(bear)], &[2])
    ));
    assert!(legal(
        &mut g,
        P0,
        cards::electrolyze(),
        ann(&[o(bear), p(P1)], &[1, 1])
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::electrolyze(),
        ann(&[o(bear), p(P1)], &[2, 0])
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::electrolyze(),
        ann(&[o(bear)], &[1])
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::arc_lightning(),
        ann(&[o(bear), p(P1), p(P0)], &[1, 1, 2])
    ));
    assert!(legal(
        &mut g,
        P0,
        cards::arc_lightning(),
        ann(&[o(bear), p(P1), p(P0)], &[1, 1, 1])
    ));
}

#[test]
fn fire_covenant_with_x_zero_has_no_targets() {
    cr!("601.2d", "115.6");
    ruling!(
        "Fire Covenant",
        "If X is 0, the number of targets must also be 0."
    );
    ruling!(
        "Fire Covenant",
        "You must distribute at least 1 damage to each target."
    );
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    let ann = |t: &[TargetRef], d: Vec<Vec<i32>>, x| Announcement::targets(ts(t)).division(d).x(x);
    assert!(!legal(
        &mut g,
        P0,
        cards::fire_covenant(),
        ann(&[o(bear)], vec![vec![0]], 0)
    ));
    assert!(legal(
        &mut g,
        P0,
        cards::fire_covenant(),
        ann(&[], vec![], 0)
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::fire_covenant(),
        ann(&[o(bear), o(elves)], vec![vec![1, 0]], 1)
    ));
    assert!(legal(
        &mut g,
        P0,
        cards::fire_covenant(),
        ann(&[o(bear), o(elves)], vec![vec![2, 1]], 3)
    ));
}

#[test]
fn fiery_justice_needs_a_target_opponent_and_may_also_damage_them() {
    cr!("601.2c", "601.2d", "115.3", "702.11c", "608.2c");
    ruling!("Fiery Justice", "You choose how many targets Fiery Justice has and how the damage is divided as you cast it.");
    ruling!("Fiery Justice", "The target opponent for the life-gaining effect may also be a target for the damage-dealing effect.");
    let mut g = Game::new(2);
    let ann = Announcement::targets(vec![vec![p(P1)], vec![p(P1)]]).division(vec![vec![5], vec![]]);
    let id = cast(&mut g, P0, cards::fiery_justice(), ann);
    let ev = g.resolve(id);
    // Damage first, then the life gain (608.2c order): 20 - 5 + 5.
    let d = ev
        .iter()
        .position(|e| matches!(e, Event::Damage { .. }))
        .unwrap();
    let l = ev
        .iter()
        .position(|e| matches!(e, Event::LifeGained { .. }))
        .unwrap();
    assert!(d < l);
    assert_eq!(g.players[P1].life, 20);
    // An opponent with hexproof (Leyline of Sanctity) can't be the target opponent: no cast.
    g.add_permanent(P1, cards::leyline_of_sanctity());
    g.players[P1].hexproof = true;
    let (c, d) = cards::fiery_justice();
    assert!(!g.can_cast(P0, c, d, &[], 0));
}

#[test]
fn player_hexproof_stops_only_opponents() {
    cr!("702.11c");
    let mut g = Game::new(2);
    g.add_permanent(P0, cards::leyline_of_sanctity());
    g.players[P0].hexproof = true;
    assert!(!legal(
        &mut g,
        P1,
        cards::lightning_bolt(),
        Announcement::targets(ts(&[p(P0)]))
    ));
    assert!(legal(
        &mut g,
        P0,
        cards::lightning_bolt(),
        Announcement::targets(ts(&[p(P0)]))
    ));
}

#[test]
fn hexproof_shroud_protection_and_bans() {
    cr!("702.11b", "702.18a", "702.16b");
    let mut g = Game::new(2);
    let scout = g.add_permanent(P0, cards::gladecover_scout());
    let swallower = g.add_permanent(P0, cards::simic_sky_swallower());
    let paladin = g.add_permanent(P0, cards::paladin_en_vec());
    let bolt = |t| Announcement::targets(ts(&[o(t)]));
    // Hexproof: its controller may target it, an opponent may not.
    assert!(legal(&mut g, P0, cards::shock(), bolt(scout)));
    assert!(!legal(&mut g, P1, cards::shock(), bolt(scout)));
    // Shroud: nobody may.
    assert!(!legal(&mut g, P0, cards::shock(), bolt(swallower)));
    assert!(!legal(&mut g, P1, cards::shock(), bolt(swallower)));
    // Protection from red: no red spell, whoever controls it; a white one may.
    assert!(!legal(&mut g, P0, cards::shock(), bolt(paladin)));
    assert!(legal(
        &mut g,
        P1,
        cards::swords_to_plowshares(),
        bolt(paladin)
    ));
    // ...and no ability from a red source.
    let pyro = g.add_permanent(P1, cards::prodigal_pyromancer());
    assert!(g
        .activate(pyro, cards::pyromancer_ability(), bolt(paladin))
        .is_err());
    assert!(g
        .activate(pyro, cards::pyromancer_ability(), bolt(scout))
        .is_err());
}

#[test]
fn hexproof_from_black_stops_only_opponents_black_spells_and_abilities() {
    cr!("702.11d");
    ruling!("Knight of Grace", "means \"This permanent can't be the target of black spells your opponents control or abilities of black sources your opponents control.\"");
    let mut g = Game::new(2);
    let knight = g.add_permanent(P0, cards::knight_of_grace());
    let ann = || Announcement::targets(ts(&[o(knight)]));
    assert!(!legal(&mut g, P1, cards::sorins_thirst(), ann()));
    assert!(legal(&mut g, P0, cards::sorins_thirst(), ann()));
    assert!(legal(&mut g, P1, cards::shock(), ann()));
    let black_pinger = g.add_permanent(
        P1,
        Characteristics::creature("Black Pinger", &[Color::Black], 1, 1),
    );
    assert!(g
        .activate(black_pinger, cards::pyromancer_ability(), ann())
        .is_err());
}

#[test]
fn cant_be_the_target_of_blue_or_black_spells_applies_to_its_controller_too() {
    cr!("601.2c");
    let mut g = Game::new(2);
    let strider = g.add_permanent(P0, cards::karplusan_strider());
    let ann = || Announcement::targets(ts(&[o(strider)]));
    assert!(!legal(&mut g, P0, cards::sorins_thirst(), ann()));
    assert!(!legal(&mut g, P1, cards::sorins_thirst(), ann()));
    assert!(legal(&mut g, P1, cards::shock(), ann()));
    // Abilities, even from a blue source, may target it.
    let blue = g.add_permanent(
        P1,
        Characteristics::creature("Blue Pinger", &[Color::Blue], 1, 1),
    );
    assert!(g.activate(blue, cards::pyromancer_ability(), ann()).is_ok());
}

#[test]
fn ward_triggers_once_per_permanent_for_opponents_spells() {
    cr!("702.21a", "603.2c", "601.2c");
    ruling!(
        "Waterfall Aerialist",
        "each of those ward abilities will trigger"
    );
    let mut g = Game::new(2);
    let a1 = g.add_permanent(P1, cards::waterfall_aerialist());
    let a2 = g.add_permanent(P1, cards::waterfall_aerialist());
    let ward = |g: &Game| {
        g.events
            .iter()
            .filter(|e| matches!(e, Event::TargetTriggered { trigger, .. } if trigger.starts_with("ward")))
            .count()
    };
    let ann = Announcement::targets(ts(&[o(a1), o(a2)])).division(vec![vec![1, 1]]);
    cast(&mut g, P0, cards::electrolyze(), ann);
    assert_eq!(ward(&g), 2);
    // Its controller's own spell doesn't trigger ward.
    cast(
        &mut g,
        P1,
        cards::shock(),
        Announcement::targets(ts(&[o(a1)])),
    );
    assert_eq!(ward(&g), 2);
    // Targeted three times by one spell: triggers once.
    cast(
        &mut g,
        P0,
        cards::seeds_of_strength(),
        Announcement::targets(vec![vec![o(a1)]; 3]),
    );
    assert_eq!(ward(&g), 3);
}

#[test]
fn becomes_the_target_of_a_spell_triggers_once_and_not_for_abilities() {
    cr!("603.2c");
    ruling!(
        "Tectonic Giant",
        "If a spell targets Tectonic Giant more than once, its ability triggers only once."
    );
    let mut g = Game::new(2);
    let giant = g.add_permanent(P1, cards::tectonic_giant());
    let count = |g: &Game| {
        g.events
            .iter()
            .filter(|e| matches!(e, Event::TargetTriggered { .. }))
            .count()
    };
    cast(
        &mut g,
        P0,
        cards::seeds_of_strength(),
        Announcement::targets(vec![vec![o(giant)]; 3]),
    );
    assert_eq!(count(&g), 1);
    let pyro = g.add_permanent(P0, cards::prodigal_pyromancer());
    g.activate(
        pyro,
        cards::pyromancer_ability(),
        Announcement::targets(ts(&[o(giant)])),
    )
    .unwrap();
    assert_eq!(count(&g), 1);
}

#[test]
fn a_mode_without_legal_targets_cant_be_chosen() {
    cr!("700.2a", "700.2c");
    ruling!(
        "Branching Bolt",
        "You can’t choose a mode unless there’s a legal target for it."
    );
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let (c, d) = cards::branching_bolt();
    assert_eq!(g.legal_modes(P0, c.clone(), d.clone()), vec![1]);
    assert!(!g.can_cast(P0, c.clone(), d.clone(), &[0, 1], 0));
    let thopter = g.add_permanent(P1, cards::ornithopter());
    assert!(g.can_cast(P0, c, d, &[0, 1], 0));
    let id = cast(
        &mut g,
        P0,
        cards::branching_bolt(),
        Announcement::targets(vec![vec![o(thopter)], vec![o(bear)]]).modes(&[0, 1]),
    );
    let ev = g.resolve(id);
    assert_eq!(damage_to(&ev, o(thopter)), 3);
    assert_eq!(damage_to(&ev, o(bear)), 3);
}

#[test]
fn cryptic_command_takes_two_different_modes() {
    cr!("700.2d", "601.2b");
    ruling!("Cryptic Command", "You must choose two different modes.");
    let mut g = Game::new(2);
    assert!(!legal(
        &mut g,
        P0,
        cards::cryptic_command(),
        Announcement::default().modes(&[3, 3])
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::cryptic_command(),
        Announcement::default().modes(&[3])
    ));
    assert!(legal(
        &mut g,
        P0,
        cards::cryptic_command(),
        Announcement::default().modes(&[2, 3])
    ));
}

#[test]
fn zero_targets_for_any_number_makes_an_untargeted_spell() {
    cr!("115.6", "601.2c");
    ruling!(
        "Fireball",
        "You may cast Fireball with zero targets, regardless of the value chosen for X."
    );
    let mut g = Game::new(2);
    let id = cast(
        &mut g,
        P0,
        cards::fireball(),
        Announcement::targets(vec![vec![]]).x(5),
    );
    assert!(!g.item(id).is_targeted());
    let ev = g.resolve(id);
    assert!(resolved(&ev, id));
    assert!(!ev.iter().any(|e| matches!(e, Event::Damage { .. })));
}

#[test]
fn for_each_opponent_one_target_that_player_controls() {
    cr!("601.2c");
    ruling!(
        "Blatant Thievery",
        "You gain control of only one permanent from each player."
    );
    let mut g = Game::new(3);
    let b1 = g.add_permanent(P1, cards::grizzly_bears());
    let e1 = g.add_permanent(P1, cards::llanowar_elves());
    let b2 = g.add_permanent(P2, cards::runeclaw_bear());
    let mine = g.add_permanent(P0, cards::grizzly_bears());
    // Instances are P1's then P2's.
    assert!(!legal(
        &mut g,
        P0,
        cards::blatant_thievery(),
        Announcement::targets(vec![vec![o(b1)], vec![o(e1)]])
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::blatant_thievery(),
        Announcement::targets(vec![vec![o(b1)], vec![o(mine)]])
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::blatant_thievery(),
        Announcement::targets(vec![vec![o(b1)]])
    ));
    let id = cast(
        &mut g,
        P0,
        cards::blatant_thievery(),
        Announcement::targets(vec![vec![o(b1)], vec![o(b2)]]),
    );
    g.resolve(id);
    assert_eq!(
        (
            g.obj(b1).controller,
            g.obj(b2).controller,
            g.obj(e1).controller
        ),
        (P0, P0, P1)
    );
}

#[test]
fn up_to_one_target_per_opponent() {
    cr!("601.2c", "115.6");
    let mut g = Game::new(3);
    let stone = g.add_permanent(P1, cards::mind_stone());
    let stone2 = g.add_permanent(P1, cards::mind_stone());
    assert!(!legal(
        &mut g,
        P0,
        cards::dismantling_wave(),
        Announcement::targets(vec![vec![o(stone), o(stone2)], vec![]])
    ));
    let id = cast(
        &mut g,
        P0,
        cards::dismantling_wave(),
        Announcement::targets(vec![vec![o(stone)], vec![]]),
    );
    let ev = g.resolve(id);
    assert!(ev.contains(&Event::Destroyed(stone)));
    assert!(!ev.contains(&Event::Destroyed(stone2)));
}

#[test]
fn targets_controlled_by_different_players() {
    cr!("601.2c");
    ruling!(
        "Chaos Mutation",
        "no two targets may be controlled by the same player"
    );
    let mut g = Game::new(3);
    let a = g.add_permanent(P1, cards::grizzly_bears());
    let b = g.add_permanent(P1, cards::llanowar_elves());
    let c = g.add_permanent(P2, cards::runeclaw_bear());
    let d = g.add_permanent(P0, cards::grizzly_bears());
    assert!(!legal(
        &mut g,
        P0,
        cards::chaos_mutation(),
        Announcement::targets(ts(&[o(a), o(b)]))
    ));
    assert!(legal(
        &mut g,
        P0,
        cards::chaos_mutation(),
        Announcement::targets(ts(&[o(a), o(c), o(d)]))
    ));
}

#[test]
fn targets_that_share_a_card_type() {
    cr!("601.2c");
    ruling!("Shifting Loyalties", "Either target can have card types the other does not, as long as they share at least one card type.");
    ruling!(
        "Shifting Loyalties",
        "You don’t have to control either target permanent."
    );
    let mut g = Game::new(3);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let thopter = g.add_permanent(P2, cards::ornithopter());
    let stone = g.add_permanent(P2, cards::mind_stone());
    let forest = g.add_permanent(P1, cards::forest());
    assert!(legal(
        &mut g,
        P0,
        cards::shifting_loyalties(),
        Announcement::targets(ts(&[o(bear), o(thopter)]))
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::shifting_loyalties(),
        Announcement::targets(ts(&[o(bear), o(stone)]))
    ));
    assert!(!legal(
        &mut g,
        P0,
        cards::shifting_loyalties(),
        Announcement::targets(ts(&[o(forest), o(stone)]))
    ));
}

#[test]
fn a_spell_with_a_single_target() {
    cr!("115.9a");
    ruling!("Deflection", "If a spell targets multiple things, you can’t target it with Deflection, even if all but one of those targets has become illegal.");
    ruling!("Deflection", "If a spell targets the same player or object multiple times, you can’t target it with Deflection.");
    ruling!("Bolt Bend", "If a spell or ability targets multiple things, you can't target it with Bolt Bend, even if all but one of those targets have become illegal.");
    ruling!("Bolt Bend", "If a spell or ability targets the same player or object multiple times, you can't target it with Bolt Bend.");
    ruling!("Willbender", "If a spell or ability targets multiple things, you can't target it with Willbender's triggered ability, even if all but one of those targets have become illegal.");
    ruling!("Willbender", "If a spell or ability targets the same player or object multiple times, you can't target it with Willbender's ability.");
    ruling!("Misdirection", "This does not check if the current target is legal. It just checks if the spell has a single target.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    let seeds = cast(
        &mut g,
        P1,
        cards::seeds_of_strength(),
        Announcement::targets(vec![vec![o(bear)]; 3]),
    );
    let ann = Announcement::targets(ts(&[o(bear), o(elves)])).division(vec![vec![1, 1]]);
    let electro = cast(&mut g, P1, cards::electrolyze(), ann);
    // Electrolyze's elves leave the battlefield: it still has two targets.
    g.move_to(elves, Zone::Graveyard);
    for t in [seeds, electro] {
        assert!(!legal(
            &mut g,
            P0,
            cards::deflection(),
            Announcement::targets(ts(&[o(t)]))
        ));
        assert!(!legal(
            &mut g,
            P0,
            cards::bolt_bend(),
            Announcement::targets(ts(&[o(t)]))
        ));
        assert!(!legal(
            &mut g,
            P0,
            cards::misdirection(),
            Announcement::targets(ts(&[o(t)]))
        ));
    }
    // A single target that is now illegal still makes a spell with a single target.
    let bolt = cast(
        &mut g,
        P1,
        cards::lightning_bolt(),
        Announcement::targets(ts(&[o(bear)])),
    );
    g.move_to(bear, Zone::Graveyard);
    assert!(legal(
        &mut g,
        P0,
        cards::misdirection(),
        Announcement::targets(ts(&[o(bolt)]))
    ));
    // Willbender's trigger: the Lightning Bolt is a legal choice, so the trigger stays and an
    // announcement targeting Seeds of Strength or Electrolyze is refused.
    let willbender = g.add_permanent(P0, cards::willbender());
    for t in [seeds, electro] {
        let n = g.events.len();
        assert!(g
            .trigger(
                willbender,
                P0,
                cards::willbender_trigger(),
                Announcement::targets(ts(&[o(t)]))
            )
            .is_err());
        assert!(!g.events[n..]
            .iter()
            .any(|e| matches!(e, Event::RemovedFromStack(_))));
    }
    let wb = g
        .trigger(
            willbender,
            P0,
            cards::willbender_trigger(),
            Announcement::targets(ts(&[o(bolt)])),
        )
        .unwrap();
    assert_eq!(g.item(wb).all_targets(), vec![o(bolt)]);
}

#[test]
fn a_triggered_ability_without_legal_targets_is_removed() {
    cr!("603.3d");
    let mut g = Game::new(2);
    let willbender = g.add_permanent(P0, cards::willbender());
    let r = g.trigger(
        willbender,
        P0,
        cards::willbender_trigger(),
        Announcement::targets(vec![vec![]]),
    );
    assert!(r.is_err());
    assert!(g.stack.is_empty());
    assert!(matches!(g.events.last(), Some(Event::RemovedFromStack(_))));
}

#[test]
fn a_modal_trigger_isnt_removed_for_an_illegal_mode_while_another_mode_is_legal() {
    cr!("700.2b", "603.3d");
    let mut g = Game::new(2);
    let knight = g.add_permanent(P0, cards::knight_of_autumn());
    // No artifact or enchantment: the destroy mode can't be chosen, but the others can, so
    // announcing it is refused and the ability isn't removed from the stack.
    let r = g.trigger(
        knight,
        P0,
        cards::knight_of_autumn_trigger(),
        Announcement::targets(vec![vec![]]).modes(&[1]),
    );
    assert!(r.is_err());
    assert!(g.stack.is_empty());
    assert!(
        !g.events
            .iter()
            .any(|e| matches!(e, Event::RemovedFromStack(_))),
        "a legal mode exists: {:?}",
        g.events
    );
    let id = g
        .trigger(
            knight,
            P0,
            cards::knight_of_autumn_trigger(),
            Announcement::default().modes(&[2]),
        )
        .unwrap();
    g.resolve(id);
    assert_eq!(g.players[P0].life, 24);
    // With an artifact, the destroy mode can be chosen.
    let stone = g.add_permanent(P1, cards::mind_stone());
    let id = g
        .trigger(
            knight,
            P0,
            cards::knight_of_autumn_trigger(),
            Announcement::targets(ts(&[o(stone)])).modes(&[1]),
        )
        .unwrap();
    assert!(g.resolve(id).contains(&Event::Destroyed(stone)));
}

#[test]
fn up_to_two_cards_in_your_graveyard() {
    cr!("115.2", "115.6");
    let mut g = Game::new(2);
    let mine = g.add(P0, Zone::Graveyard, cards::grizzly_bears());
    let land = g.add(P0, Zone::Graveyard, cards::forest());
    let theirs = g.add(P1, Zone::Graveyard, cards::grizzly_bears());
    let spell = g.add(P0, Zone::Graveyard, cards::shock().0);
    let on_bf = g.add_permanent(P0, cards::llanowar_elves());
    assert!(legal(
        &mut g,
        P0,
        cards::regenesis(),
        Announcement::targets(ts(&[o(mine), o(land)]))
    ));
    for bad in [theirs, spell, on_bf] {
        assert!(!legal(
            &mut g,
            P0,
            cards::regenesis(),
            Announcement::targets(ts(&[o(bad)]))
        ));
    }
    assert!(legal(
        &mut g,
        P0,
        cards::regenesis(),
        Announcement::targets(vec![vec![]])
    ));
}

#[test]
fn a_modal_trigger_with_no_mode_chosen_is_removed() {
    cr!("700.2b", "603.3c", "700.2a");
    ruling!("Ravager Wurm", "You may choose neither mode for Ravager Wurm's triggered ability. In this case, the ability is removed from the stack with no effect.");
    let mut g = Game::new(2);
    // Sawblade Slinger's "choose up to one" has Ravager Wurm's shape.
    let slinger = g.add_permanent(P0, cards::sawblade_slinger());
    let removed = |g: &Game, from: usize| {
        g.events[from..]
            .iter()
            .any(|e| matches!(e, Event::RemovedFromStack(_)))
    };
    // No artifact and no Zombie an opponent controls: no mode can be chosen, so none is, and
    // the ability is removed, also when a mode is announced anyway.
    for modes in [&[][..], &[0][..]] {
        let n = g.events.len();
        let tg = if modes.is_empty() {
            vec![]
        } else {
            vec![vec![]]
        };
        let r = g.trigger(
            slinger,
            P0,
            cards::sawblade_slinger_trigger(),
            Announcement::targets(tg).modes(modes),
        );
        assert!(r.is_err());
        assert!(g.stack.is_empty());
        assert!(removed(&g, n), "modes {modes:?}: {:?}", &g.events[n..]);
    }
    // With an artifact the first mode could be chosen; choosing neither still removes it.
    let stone = g.add_permanent(P1, cards::mind_stone());
    let n = g.events.len();
    let r = g.trigger(
        slinger,
        P0,
        cards::sawblade_slinger_trigger(),
        Announcement::default(),
    );
    assert!(r.is_err());
    assert!(g.stack.is_empty());
    assert!(removed(&g, n));
    assert!(g.obj(stone).exists);
    // Choosing the mode puts it on the stack.
    let id = g
        .trigger(
            slinger,
            P0,
            cards::sawblade_slinger_trigger(),
            Announcement::targets(ts(&[o(stone)])).modes(&[0]),
        )
        .unwrap();
    assert!(g.resolve(id).contains(&Event::Destroyed(stone)));
    // A modal spell that may choose no mode is cast with none (700.2a has no such rule).
    let d = cards::sawblade_slinger_trigger();
    let c = Characteristics::new("Up to one", &[CardType::Sorcery], &[Color::Green]);
    let n = g.events.len();
    let id = g.cast(P0, c, d, Announcement::default()).unwrap();
    assert!(!removed(&g, n));
    assert!(resolved(&g.resolve(id), id));
}

#[test]
fn a_divided_amount_has_at_most_that_many_targets() {
    cr!("601.2d", "601.2c");
    ruling!(
        "Meteor Swarm",
        "Each target must be assigned at least 1 damage. Because there is a maximum of eight targets, X can't be greater than 8."
    );
    let mut g = Game::new(2);
    let bears: Vec<ObjId> = (0..9)
        .map(|_| g.add_permanent(P1, cards::grizzly_bears()))
        .collect();
    // X = 9: nine targets can't each get at least 1 of 8 damage.
    let (c, d) = cards::meteor_swarm(9);
    assert!(!g.can_cast(P0, c.clone(), d.clone(), &[], 0));
    assert!(
        g.with_spell(P0, c, d, &[], 0, |g, id| !g.has_legal_choice(id)
            && !g.has_any_legal_choice(id)
            && g.first_legal_choice(id).is_none())
    );
    // X = 8: a legal choice, whose division is legal too.
    let (c, d) = cards::meteor_swarm(8);
    assert!(g.can_cast(P0, c.clone(), d.clone(), &[], 0));
    let first = g
        .with_spell(P0, c, d, &[], 0, |g, id| g.first_legal_choice(id))
        .unwrap();
    assert_eq!(first[0].targets.len(), 8);
    assert_eq!(first[0].division, vec![1; 8]);
    let ann = Announcement::targets(vec![first[0].targets.clone()])
        .division(vec![first[0].division.clone()]);
    let id = cast(&mut g, P0, cards::meteor_swarm(8), ann);
    let ev = g.resolve(id);
    for b in &bears[..8] {
        assert_eq!(damage_to(&ev, o(*b)), 1);
    }
    // Arc Lightning's "one, two, or three targets" for 3: the first legal choice divides it.
    let (c, d) = cards::arc_lightning();
    let first = g
        .with_spell(P0, c, d, &[], 0, |g, id| g.first_legal_choice(id))
        .unwrap();
    assert_eq!(first[0].division, vec![3]);
}

#[test]
fn cards_in_graveyards_cant_be_targeted_while_dennick_is_on_the_battlefield() {
    cr!("115.2", "113.6", "608.2b");
    ruling!(
        "Dennick, Pious Apprentice",
        "affects only spells and abilities that actually target cards in graveyards"
    );
    let mut g = Game::new(2);
    let mine = g.add(P0, Zone::Graveyard, cards::grizzly_bears());
    let theirs = g.add(P1, Zone::Graveyard, cards::runeclaw_bear());
    let ooze = g.add_permanent(P0, cards::scavenging_ooze());
    let raise = |t| Announcement::targets(ts(&[o(t)]));
    // Raise Dead is cast before Dennick arrives.
    let early = cast(&mut g, P0, cards::raise_dead(), raise(mine));
    let dennick = g.add_permanent(P1, cards::dennick_pious_apprentice());
    // No card in a graveyard is a legal target, for either player's spells or abilities.
    let (c, d) = cards::raise_dead();
    assert!(g.spell_candidates(P0, c.clone(), d.clone(), &[], 0)[0].is_empty());
    assert!(!g.can_cast(P0, c, d, &[], 0));
    assert!(!legal(&mut g, P0, cards::raise_dead(), raise(mine)));
    assert!(!legal(&mut g, P1, cards::raise_dead(), raise(theirs)));
    for t in [mine, theirs] {
        assert!(g
            .activate(ooze, cards::scavenging_ooze_ability(), raise(t))
            .is_err());
    }
    // The Raise Dead already on the stack has an illegal target as it resolves.
    let ev = g.resolve(early);
    assert!(ev.contains(&Event::DidNotResolve(early)));
    assert!(g.obj(mine).exists && g.obj(mine).zone == Zone::Graveyard);
    // Once Dennick has left the battlefield its ability no longer applies; the Dennick card
    // in the graveyard has no effect there.
    let dennick_card = g.move_to(dennick, Zone::Graveyard).unwrap();
    assert!(legal(&mut g, P0, cards::raise_dead(), raise(mine)));
    let id = g
        .activate(ooze, cards::scavenging_ooze_ability(), raise(dennick_card))
        .unwrap();
    assert!(g.resolve(id).contains(&Event::Exiled(dennick_card)));
}
