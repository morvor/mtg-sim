//! Changing targets (CR 115.7, 115.8).

mod common;
use common::*;
use mtg_data::{cr, cr_example, ruling};

/// Scripts the policy to pick the option whose final targets are `want`.
fn pick(g: &mut Game, item: ObjId, keep_allowed: bool, want: &[Vec<TargetRef>]) {
    let opts = g.new_target_options(item, keep_allowed);
    let idx = opts
        .iter()
        .position(|o| o.iter().map(|c| c.targets.clone()).collect::<Vec<_>>() == want)
        .expect("the wanted targets are an option");
    g.policy = Policy::Scripted(vec![idx].into());
}

fn targets(g: &Game, item: ObjId) -> Vec<Vec<TargetRef>> {
    g.item(item)
        .chosen
        .iter()
        .map(|c| c.targets.clone())
        .collect()
}

#[test]
fn redirect_swaps_arc_trails_targets() {
    cr!("115.7d", "115.7e");
    cr_example!("115.7e", "Arc Trail is a sorcery");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::runeclaw_bear());
    let elves = g.add_permanent(P0, cards::llanowar_elves());
    let trail = cast(
        &mut g,
        P1,
        cards::arc_trail(),
        Announcement::targets(vec![vec![o(bear)], vec![o(elves)]]),
    );
    let redirect = cast(
        &mut g,
        P0,
        cards::redirect(),
        Announcement::targets(ts(&[o(trail)])),
    );
    // Changing only the first target to the elves would break "any other target".
    let opts = g.new_target_options(trail, true);
    assert!(!opts
        .iter()
        .any(|x| x[0].targets == vec![o(elves)] && x[1].targets == vec![o(elves)]));
    pick(&mut g, trail, true, &[vec![o(elves)], vec![o(bear)]]);
    g.resolve(redirect);
    assert_eq!(targets(&g, trail), vec![vec![o(elves)], vec![o(bear)]]);
    let ev = g.resolve(trail);
    assert_eq!(damage_to(&ev, o(elves)), 2);
    assert_eq!(damage_to(&ev, o(bear)), 1);
}

#[test]
fn redirect_may_change_none_and_keeps_an_illegal_target_it_cant_replace() {
    cr!("115.7d");
    ruling!(
        "Redirect",
        "You may change any number of the targets, including all of them or none of them."
    );
    ruling!(
        "Redirect",
        "then it remains unchanged (even if the current target is illegal)"
    );
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let thirst = cast(
        &mut g,
        P1,
        cards::sorins_thirst(),
        Announcement::targets(ts(&[o(bear)])),
    );
    // Policy First: leave it unchanged.
    let r = cast(
        &mut g,
        P0,
        cards::redirect(),
        Announcement::targets(ts(&[o(thirst)])),
    );
    let elves = g.add_permanent(P0, cards::llanowar_elves());
    g.resolve(r);
    assert_eq!(targets(&g, thirst), vec![vec![o(bear)]]);
    assert_eq!(g.decisions.last().unwrap().answer, 0);
    // The bear dies and the elves leave too: no new legal target, the target stays.
    g.move_to(bear, Zone::Graveyard);
    g.move_to(elves, Zone::Graveyard);
    let r = cast(
        &mut g,
        P0,
        cards::redirect(),
        Announcement::targets(ts(&[o(thirst)])),
    );
    g.resolve(r);
    assert_eq!(targets(&g, thirst), vec![vec![o(bear)]]);
    assert!(g.resolve(thirst).contains(&Event::DidNotResolve(thirst)));
}

#[test]
fn redirect_an_aura_spell_and_a_spell_without_targets() {
    cr!("115.7d", "115.1b", "115.6");
    ruling!(
        "Redirect",
        "you could use it to change the target of an Aura spell"
    );
    ruling!("Redirect", "Redirect won’t have any effect on it.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    let pac = cast(
        &mut g,
        P1,
        cards::pacifism(),
        Announcement::targets(ts(&[o(bear)])),
    );
    let r = cast(
        &mut g,
        P0,
        cards::redirect(),
        Announcement::targets(ts(&[o(pac)])),
    );
    pick(&mut g, pac, true, &[vec![o(elves)]]);
    g.resolve(r);
    let ev = g.resolve(pac);
    assert!(ev.iter().any(
        |e| matches!(e, Event::EnteredBattlefield { attached_to: Some(t), .. } if *t == o(elves))
    ));
    // A creature spell has no targets.
    let mut d = SpellDef {
        name: "Grizzly Bears".into(),
        ..Default::default()
    };
    d.permanent = true;
    let creature = g
        .cast(P1, cards::grizzly_bears(), d, Announcement::default())
        .unwrap();
    let r = cast(
        &mut g,
        P0,
        cards::redirect(),
        Announcement::targets(ts(&[o(creature)])),
    );
    let n = g.decisions.len();
    let ev = g.resolve(r);
    assert_eq!(g.decisions.len(), n);
    assert!(!ev.iter().any(|e| matches!(e, Event::TargetsChanged { .. })));
    // Fireball cast with zero targets isn't targeted: Redirect can't give it any.
    let fb = cast(
        &mut g,
        P1,
        cards::fireball(),
        Announcement::targets(vec![vec![]]).x(3),
    );
    let r = cast(
        &mut g,
        P0,
        cards::redirect(),
        Announcement::targets(ts(&[o(fb)])),
    );
    let ev = g.resolve(r);
    assert_eq!(g.decisions.len(), n);
    assert!(!ev.iter().any(|e| matches!(e, Event::TargetsChanged { .. })));
    assert!(!g.item(fb).is_targeted());
}

#[test]
fn changing_targets_doesnt_change_the_mode() {
    cr!("115.8", "700.2f");
    ruling!("Redirect", "you can’t choose a different mode.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let stone = g.add_permanent(P1, cards::mind_stone());
    let charm = cast(
        &mut g,
        P1,
        cards::emerald_charm(),
        Announcement::targets(ts(&[o(bear)])).modes(&[2]),
    );
    let r = cast(
        &mut g,
        P0,
        cards::redirect(),
        Announcement::targets(ts(&[o(charm)])),
    );
    // Only creatures are options for the "target creature" mode: not the Mind Stone.
    let opts = g.new_target_options(charm, true);
    assert!(opts
        .iter()
        .all(|x| x.len() == 1 && x[0].slot == 2 && x[0].targets != vec![o(stone)]));
    g.resolve(r);
    assert_eq!(g.item(charm).modes, vec![2]);
}

#[test]
fn a_spell_targeting_a_spell_can_be_redirected_to_redirect_but_not_itself() {
    cr!("115.5", "115.7d", "608.2b");
    ruling!("Redirect", "If you do, that spell won’t resolve when it tries to resolve because Redirect will have left the stack by then.");
    let mut g = Game::new(2);
    let bolt = cast(
        &mut g,
        P0,
        cards::lightning_bolt(),
        Announcement::targets(ts(&[p(P1)])),
    );
    let cancel = cast(
        &mut g,
        P1,
        cards::cancel(),
        Announcement::targets(ts(&[o(bolt)])),
    );
    let r = cast(
        &mut g,
        P0,
        cards::redirect(),
        Announcement::targets(ts(&[o(cancel)])),
    );
    let opts = g.new_target_options(cancel, true);
    assert!(!opts.iter().any(|x| x[0].targets == vec![o(cancel)]));
    pick(&mut g, cancel, true, &[vec![o(r)]]);
    g.resolve(r);
    let ev = g.resolve(cancel);
    assert!(ev.contains(&Event::DidNotResolve(cancel)));
    assert!(g.obj(bolt).exists);
}

#[test]
fn the_final_set_of_targets_must_be_legal() {
    cr!("115.7d", "115.7e");
    ruling!(
        "Shifting Loyalties",
        "you can change the targets only such that the final set of targets is still legal"
    );
    ruling!("Shifting Loyalties", "You could, however, change just the second target to a creature controlled by a different opponent.");
    ruling!(
        "Shifting Loyalties",
        "The two new targets can share a different card type than the two original targets did."
    );
    let mut g = Game::new(3);
    let mine = g.add_permanent(P0, cards::grizzly_bears());
    let theirs = g.add_permanent(P1, cards::runeclaw_bear());
    let stone1 = g.add_permanent(P1, cards::mind_stone());
    let other = g.add_permanent(P2, cards::llanowar_elves());
    let stone2 = g.add_permanent(P2, cards::mind_stone());
    let sl = cast(
        &mut g,
        P0,
        cards::shifting_loyalties(),
        Announcement::targets(ts(&[o(mine), o(theirs)])),
    );
    let opts: Vec<Vec<TargetRef>> = g
        .new_target_options(sl, true)
        .into_iter()
        .map(|x| x[0].targets.clone())
        .collect();
    assert!(!opts.contains(&vec![o(mine), o(stone1)]));
    assert!(opts.contains(&vec![o(mine), o(other)]));
    assert!(opts.contains(&vec![o(stone1), o(stone2)]));
}

#[test]
fn the_division_stays_with_the_target_positions() {
    cr!("115.7f");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let elves = g.add_permanent(P0, cards::llanowar_elves());
    let ann = Announcement::targets(ts(&[o(bear), o(elves)])).division(vec![vec![1, 1]]);
    let el = cast(&mut g, P1, cards::electrolyze(), ann);
    // Arc Lightning style: the 2 goes where the first target was.
    let r = cast(
        &mut g,
        P0,
        cards::redirect(),
        Announcement::targets(ts(&[o(el)])),
    );
    pick(&mut g, el, true, &[vec![p(P1), o(elves)]]);
    g.resolve(r);
    assert_eq!(g.item(el).chosen[0].division, vec![1, 1]);
    let ev = g.resolve(el);
    assert_eq!(damage_to(&ev, p(P1)), 1);
    assert_eq!(damage_to(&ev, o(bear)), 0);
}

#[test]
fn change_the_targets_is_all_or_nothing() {
    cr!("115.7a");
    // An effect that changes the target(s) of Arc Trail: if one target can't be changed to
    // another legal target, neither is changed.
    let change_all = (
        Characteristics::new("Change All", &[CardType::Instant], &[Color::Blue]),
        SpellDef {
            name: "Change All".into(),
            slots: vec![TargetSlot::one(Filter::Spell(Pred::Any))],
            instrs: vec![Instr::ChangeTargets {
                slot: 0,
                kind: ChangeKind::TheTargets,
            }],
            ..Default::default()
        },
    );
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let forest = g.add_permanent(P0, cards::forest());
    let thirst = cast(
        &mut g,
        P1,
        (cards::sorins_thirst().0, {
            let mut d = cards::sorins_thirst().1;
            d.slots.push(TargetSlot::one(Filter::Permanent(Pred::Type(
                CardType::Land,
            ))));
            d
        }),
        Announcement::targets(vec![vec![o(bear)], vec![o(forest)]]),
    );
    let _elves = g.add_permanent(P0, cards::llanowar_elves());
    // The creature could move to the elves, but there is no other land.
    let id = cast(
        &mut g,
        P0,
        change_all.clone(),
        Announcement::targets(ts(&[o(thirst)])),
    );
    g.resolve(id);
    assert_eq!(targets(&g, thirst)[0], vec![o(bear)]);
    // With a second land, both change.
    let forest2 = g.add_permanent(P1, cards::forest());
    let id = cast(
        &mut g,
        P0,
        change_all,
        Announcement::targets(ts(&[o(thirst)])),
    );
    g.resolve(id);
    assert_eq!(targets(&g, thirst)[1], vec![o(forest2)]);
    assert_ne!(targets(&g, thirst)[0], vec![o(bear)]);
}

#[test]
fn deflection_must_change_to_another_legal_target_if_there_is_one() {
    cr!("115.7a");
    ruling!(
        "Deflection",
        "If there is no other legal target for the spell, this does not change the target."
    );
    ruling!("Deflection", "This does not check if the current target is legal. It just checks if the spell has a single target.");
    ruling!("Deflection", "You choose the spell to target on announcement, but you pick the new target for that spell on resolution.");
    ruling!("Deflection", "This only targets the spell being changed, not the original or new target of the spell it is affecting.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let thirst = cast(
        &mut g,
        P1,
        cards::sorins_thirst(),
        Announcement::targets(ts(&[o(bear)])),
    );
    let d = cast(
        &mut g,
        P0,
        cards::deflection(),
        Announcement::targets(ts(&[o(thirst)])),
    );
    assert_eq!(g.item(d).all_targets(), vec![o(thirst)]);
    // No other creature: unchanged.
    g.resolve(d);
    assert_eq!(targets(&g, thirst), vec![vec![o(bear)]]);
    // The bear is gone; a creature arrives after Deflection is cast: it becomes the target.
    let d = cast(
        &mut g,
        P0,
        cards::deflection(),
        Announcement::targets(ts(&[o(thirst)])),
    );
    g.move_to(bear, Zone::Graveyard);
    let theirs = g.add_permanent(P1, cards::runeclaw_bear());
    g.resolve(d);
    assert_eq!(targets(&g, thirst), vec![vec![o(theirs)]]);
    let ev = g.resolve(thirst);
    assert_eq!(damage_to(&ev, o(theirs)), 2);
}

#[test]
fn deflection_may_point_a_counterspell_at_itself_or_another_spell() {
    cr!("115.5", "115.7a");
    ruling!(
        "Deflection",
        "You can choose to make a spell on the stack target this spell"
    );
    ruling!(
        "Deflection",
        "You can’t make a spell which is on the stack target itself."
    );
    ruling!("Deflection", "can be changed to any other spell on the stack, even if the new target will resolve before the spell does.");
    ruling!(
        "Misdirection",
        "You can choose to make a spell on the stack target this spell"
    );
    ruling!(
        "Misdirection",
        "You can’t make a spell which is on the stack target itself."
    );
    for card in [cards::deflection(), cards::misdirection()] {
        let mut g = Game::new(2);
        let bolt = cast(
            &mut g,
            P0,
            cards::lightning_bolt(),
            Announcement::targets(ts(&[p(P1)])),
        );
        let cancel = cast(
            &mut g,
            P1,
            cards::cancel(),
            Announcement::targets(ts(&[o(bolt)])),
        );
        let shock = cast(
            &mut g,
            P0,
            cards::shock(),
            Announcement::targets(ts(&[p(P1)])),
        );
        let d = cast(&mut g, P0, card, Announcement::targets(ts(&[o(cancel)])));
        let opts: Vec<Vec<TargetRef>> = g
            .new_target_options(cancel, false)
            .into_iter()
            .map(|x| x[0].targets.clone())
            .collect();
        assert!(opts.contains(&vec![o(d)]));
        assert!(opts.contains(&vec![o(shock)]));
        assert!(!opts.contains(&vec![o(cancel)]));
        assert!(!opts.contains(&vec![o(bolt)]));
        // Point it at the Deflection or Misdirection itself: it won't resolve.
        pick(&mut g, cancel, false, &[vec![o(d)]]);
        g.resolve(d);
        assert_eq!(g.item(cancel).all_targets(), vec![o(d)]);
        g.resolve(shock);
        assert!(g.resolve(cancel).contains(&Event::DidNotResolve(cancel)));
    }
}

#[test]
fn the_new_target_becomes_a_target_and_hexproof_counts_for_the_spells_controller() {
    cr!("115.7a", "702.21a", "702.11b");
    ruling!("Deflection", "Once the spell resolves, the new target is considered to be targeted by the deflected spell. This will trigger any effects which trigger on being targeted.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    // P0's own hexproof Scout can't become the target of P1's spell; P0's ward creature
    // can, and its ward triggers.
    let _scout = g.add_permanent(P0, cards::gladecover_scout());
    let aerialist = g.add_permanent(P0, cards::waterfall_aerialist());
    let thirst = cast(
        &mut g,
        P1,
        cards::sorins_thirst(),
        Announcement::targets(ts(&[o(bear)])),
    );
    let d = cast(
        &mut g,
        P0,
        cards::deflection(),
        Announcement::targets(ts(&[o(thirst)])),
    );
    let opts: Vec<Vec<TargetRef>> = g
        .new_target_options(thirst, false)
        .into_iter()
        .map(|x| x[0].targets.clone())
        .collect();
    assert_eq!(opts, vec![vec![o(aerialist)]]);
    let ev = {
        g.resolve(d);
        g.events.clone()
    };
    assert!(ev.contains(&Event::TargetTriggered {
        permanent: aerialist,
        trigger: "ward {2}".into(),
        item: thirst
    }));
}

#[test]
fn only_a_changed_target_becomes_a_target_again() {
    // Reading: a target that stays unchanged doesn't "become the target" again.
    cr!("115.7b", "702.21a");
    let mut g = Game::new(2);
    let aerialist = g.add_permanent(P0, cards::waterfall_aerialist());
    let skite = g.add_permanent(P0, cards::spellskite());
    let ward = |g: &Game| {
        g.events
            .iter()
            .filter(|e| matches!(e, Event::TargetTriggered { permanent, .. } if *permanent == aerialist))
            .count()
    };
    let ann = Announcement::targets(ts(&[o(aerialist), p(P0)])).division(vec![vec![1, 1]]);
    let el = cast(&mut g, P1, cards::electrolyze(), ann);
    assert_eq!(ward(&g), 1);
    let ab = g
        .activate(
            skite,
            cards::spellskite_ability(),
            Announcement::targets(ts(&[o(el)])),
        )
        .unwrap();
    // Change the player target, not the Aerialist.
    g.policy = Policy::Scripted(vec![1].into());
    g.resolve(ab);
    assert_eq!(g.item(el).chosen[0].targets, vec![o(aerialist), o(skite)]);
    assert!(g.events.contains(&Event::BecameTarget {
        item: el,
        target: o(skite)
    }));
    assert_eq!(ward(&g), 1);
}

#[test]
fn willbender_and_bolt_bend_must_change_the_target_if_possible() {
    cr!("115.7a", "603.3d");
    ruling!("Willbender", "You must change the target if possible. However, you can't change the target to an illegal target. If there are no legal targets to choose from, the target isn't changed. It doesn't matter if the original target of that spell has somehow become illegal itself.");
    ruling!("Bolt Bend", "You must change the target if possible. However, you can't change the target to an illegal target. If there are no legal targets to choose from, the target isn't changed. It doesn't matter if the original target has somehow become illegal itself.");
    let mut g = Game::new(2);
    let bear = g.add_permanent(P0, cards::grizzly_bears());
    let pyro = g.add_permanent(P1, cards::prodigal_pyromancer());
    // An ability with a single target, redirected by Willbender's trigger to P1.
    let ab = g
        .activate(
            pyro,
            cards::pyromancer_ability(),
            Announcement::targets(ts(&[o(bear)])),
        )
        .unwrap();
    let wb = g.add_permanent(P0, cards::willbender());
    let t = g
        .trigger(
            wb,
            P0,
            cards::willbender_trigger(),
            Announcement::targets(ts(&[o(ab)])),
        )
        .unwrap();
    pick(&mut g, ab, false, &[vec![p(P1)]]);
    g.resolve(t);
    assert_eq!(targets(&g, ab), vec![vec![p(P1)]]);
    // Bolt Bend on a spell whose creature target is gone and no other creature: unchanged.
    g.move_to(wb, Zone::Hand);
    g.move_to(pyro, Zone::Hand);
    let thirst = cast(
        &mut g,
        P1,
        cards::sorins_thirst(),
        Announcement::targets(ts(&[o(bear)])),
    );
    let bb = cast(
        &mut g,
        P0,
        cards::bolt_bend(),
        Announcement::targets(ts(&[o(thirst)])),
    );
    g.move_to(bear, Zone::Graveyard);
    let n = g.decisions.len();
    g.resolve(bb);
    assert_eq!(g.decisions.len(), n);
    assert_eq!(targets(&g, thirst), vec![vec![o(bear)]]);
}

#[test]
fn spellskite_changes_a_target_to_itself() {
    cr!("115.7b");
    ruling!("Spellskite", "you choose which one target you're changing to Spellskite as Spellskite's ability resolves");
    ruling!("Spellskite", "If a spell or ability has a variable number of targets, you can't change the number of targets.");
    let mut g = Game::new(2);
    let skite = g.add_permanent(P0, cards::spellskite());
    let bear = g.add_permanent(P1, cards::grizzly_bears());
    let elves = g.add_permanent(P1, cards::llanowar_elves());
    let seeds = cast(
        &mut g,
        P1,
        cards::seeds_of_strength(),
        Announcement::targets(vec![vec![o(bear)], vec![o(elves)], vec![o(bear)]]),
    );
    let ab = g
        .activate(
            skite,
            cards::spellskite_ability(),
            Announcement::targets(ts(&[o(seeds)])),
        )
        .unwrap();
    g.policy = Policy::Scripted(vec![1].into());
    g.resolve(ab);
    assert_eq!(
        targets(&g, seeds),
        vec![vec![o(bear)], vec![o(skite)], vec![o(bear)]]
    );
    // Arc Lightning on two targets: one of them becomes Spellskite; still two targets, same division.
    let ann = Announcement::targets(ts(&[o(bear), p(P0)])).division(vec![vec![2, 1]]);
    let arc = cast(&mut g, P1, cards::arc_lightning(), ann);
    let ab = g
        .activate(
            skite,
            cards::spellskite_ability(),
            Announcement::targets(ts(&[o(arc)])),
        )
        .unwrap();
    g.policy = Policy::First;
    g.resolve(ab);
    assert_eq!(g.item(arc).chosen[0].targets, vec![o(skite), p(P0)]);
    assert_eq!(g.item(arc).chosen[0].division, vec![2, 1]);
}

#[test]
fn spellskite_changes_nothing_when_it_cant_be_a_legal_target() {
    cr!("115.7b", "115.3");
    ruling!("Spellskite", "If Spellskite leaves the battlefield before its ability resolves or otherwise becomes an illegal target for the target spell or ability before its ability resolves, no targets are changed.");
    ruling!("Spellskite", "You can activate Spellskite's ability even if Spellskite isn't a legal target for the target spell or ability");
    ruling!("Spellskite", "If changing one target of a spell or ability to Spellskite would make other targets of that spell or ability illegal, that target can't be changed to Spellskite.");
    ruling!(
        "Spellskite",
        "you can only change one of the targets to Spellskite."
    );
    let mut g = Game::new(2);
    let skite = g.add_permanent(P0, cards::spellskite());
    // A counterspell: Spellskite isn't a legal target; activating is still fine.
    let bolt = cast(
        &mut g,
        P0,
        cards::lightning_bolt(),
        Announcement::targets(ts(&[p(P1)])),
    );
    let cancel = cast(
        &mut g,
        P1,
        cards::cancel(),
        Announcement::targets(ts(&[o(bolt)])),
    );
    let ab = g
        .activate(
            skite,
            cards::spellskite_ability(),
            Announcement::targets(ts(&[o(cancel)])),
        )
        .unwrap();
    g.resolve(ab);
    assert_eq!(targets(&g, cancel), vec![vec![o(bolt)]]);
    // Arc Trail at Spellskite and P0: the other target can't become Spellskite too.
    let trail = cast(
        &mut g,
        P1,
        cards::arc_trail(),
        Announcement::targets(vec![vec![o(skite)], vec![p(P0)]]),
    );
    let ab = g
        .activate(
            skite,
            cards::spellskite_ability(),
            Announcement::targets(ts(&[o(trail)])),
        )
        .unwrap();
    g.resolve(ab);
    assert_eq!(targets(&g, trail), vec![vec![o(skite)], vec![p(P0)]]);
    // Several targets for one "target" (Hex): only one of them can become Spellskite.
    let cs: Vec<TargetRef> = (0..6)
        .map(|_| o(g.add_permanent(P0, cards::grizzly_bears())))
        .collect();
    let hex = cast(&mut g, P1, cards::hex(), Announcement::targets(ts(&cs)));
    let ab = g
        .activate(
            skite,
            cards::spellskite_ability(),
            Announcement::targets(ts(&[o(hex)])),
        )
        .unwrap();
    g.resolve(ab);
    let t = &targets(&g, hex)[0];
    assert_eq!(t.iter().filter(|x| **x == o(skite)).count(), 1);
    // Spellskite left the battlefield: nothing changes.
    let shock = cast(
        &mut g,
        P1,
        cards::shock(),
        Announcement::targets(ts(&[p(P0)])),
    );
    let ab = g
        .activate(
            skite,
            cards::spellskite_ability(),
            Announcement::targets(ts(&[o(shock)])),
        )
        .unwrap();
    g.move_to(skite, Zone::Graveyard);
    g.resolve(ab);
    assert_eq!(targets(&g, shock), vec![vec![p(P0)]]);
}
