//! Damage dealt at the same time by several sources, or to several recipients: whether an
//! effect applies once to all of it or once to each (CR 700.1, 616.1; README reading 32).

use crate::common::*;

/// The creature of P0's that damage is redirected to, or that has the ability tested.
const MINE: ObjectId = 10;
/// Attackers and other sources of P1's.
const A: ObjectId = 30;
const B: ObjectId = 31;
const C: ObjectId = 32;

const ME: Target = Target::Player(P0);

fn to_you() -> Pattern {
    Pattern::damage(ObjFilter::any(), RecipientFilter::player(PlayerRel::You))
}

fn to_you_and_yours() -> Pattern {
    let yours = ObjFilter::any().controlled_by(PlayerRel::You);
    Pattern::damage(
        ObjFilter::any(),
        RecipientFilter::either(PlayerRel::You, yours),
    )
}

fn to_this() -> Pattern {
    Pattern::damage(ObjFilter::any(), RecipientFilter::object(ObjFilter::this()))
}

fn game() -> S {
    let mut s = S::new(2);
    for (id, name) in [(A, "A"), (B, "B"), (C, "C")] {
        s.creature(id, P1, name, 3, 3);
    }
    s
}

fn hits(list: &[(ObjectId, Target, u32)]) -> Vec<Event> {
    let hit = |&(source, to, n): &(ObjectId, Target, u32)| Event::combat_damage(source, to, n);
    list.iter().map(hit).collect()
}

/// "[Damage] is dealt to [`to`] instead", an ability of a new permanent `id` of P0's.
fn redirector(s: &mut S, eff: EffectId, id: ObjectId, pattern: Pattern, to: ObjectId) {
    if s.input.state.obj(id).is_none() {
        s.creature(id, P0, "Redirector", 2, 20);
    }
    let to = Target::Object(to);
    let action = Action::Redirect { to };
    s.eff(Effect::static_ability(eff, id, P0, pattern, action));
}

/// Pariah, "All damage that would be dealt to you is dealt to enchanted creature instead."
fn pariah(s: &mut S, eff: EffectId, on: ObjectId) {
    let aura = 200 + eff;
    s.bf(aura, P0, chars("Pariah", &[Enchantment]));
    redirector(s, eff, aura, to_you(), on);
}

/// "Put that many [counter] counters on this permanent instead", an ability of `id`.
fn counters_instead(eff: EffectId, id: ObjectId, pattern: Pattern, counter: &str) -> Effect {
    let put = Template::PutCounters {
        on: RecipientExpr::Object(ObjExpr::Source),
        counter: counter.into(),
        amount: AmountExpr::EventAmount,
    };
    Effect::static_ability(
        eff,
        id,
        P0,
        pattern,
        Action::ReplaceWith { events: vec![put] },
    )
}

/// Force Bubble: "If damage would be dealt to you, put that many depletion counters on this
/// enchantment instead."
fn force_bubble(s: &mut S, eff: EffectId) -> ObjectId {
    let id = s.bf(200 + eff, P0, chars("Force Bubble", &[Enchantment]));
    s.eff(counters_instead(eff, id, to_you(), "depletion"));
    id
}

/// Phytohydra: "If damage would be dealt to this creature, put that many +1/+1 counters on it
/// instead."
fn phytohydra(s: &mut S, eff: EffectId) {
    s.creature(MINE, P0, "Phytohydra", 1, 1);
    s.eff(counters_instead(eff, MINE, to_this(), "+1/+1"));
}

fn counters(out: &Outcome, id: ObjectId, kind: &str) -> u32 {
    let o = out.state.obj(id).unwrap();
    o.counters.get(kind).copied().unwrap_or(0)
}

fn marked(out: &Outcome, id: ObjectId) -> u32 {
    out.state.obj(id).unwrap().damage
}

/// The options of each decision, as effects.
fn asked(out: &Outcome) -> Vec<Vec<EffectId>> {
    let effects = |d: &Decision| {
        let id = |o: &OptionValue| match o {
            OptionValue::Effect(e) => *e,
            other => panic!("{other:?}"),
        };
        d.options.iter().map(id).collect()
    };
    out.decisions.iter().map(effects).collect()
}

// ------------------------------------------------- "damage that would be dealt to you"

#[test]
fn force_bubbles_give_one_choice_for_all_the_attackers() {
    cr!("616.1", "700.1", "510.2");
    // Force Bubble, 2004-10-04.
    ruling!("Force Bubble", "Note that damage from multiple sources that happens at one time (such as combat damage) gives one choice, not one per source.");
    for chosen in [1, 2] {
        let mut s = game();
        let bubbles = [force_bubble(&mut s, 1), force_bubble(&mut s, 2)];
        s.step(hits(&[(A, ME, 2), (B, ME, 3)]));
        s.script(vec![pick_effect(chosen)]);
        let out = s.run();
        assert_eq!(asked(&out), vec![vec![1, 2]]);
        assert_eq!(out.applied(), vec![chosen, chosen]);
        let on = bubbles.map(|b| counters(&out, b, "depletion"));
        assert_eq!(on, if chosen == 1 { [5, 0] } else { [0, 5] });
        // One event of five counters.
        assert_eq!(out.groups.len(), 1);
        assert_eq!(out.groups[0].len(), 1);
    }
}

#[test]
fn pariahs_dont_divide_the_damage_of_several_attackers() {
    cr!("614.9", "616.1", "700.1");
    // Pariah, 2024-04-12.
    ruling!("Pariah", "You can't divide damage dealt by one source or combat damage dealt by multiple creatures simultaneously.");
    ruling!(
        "Pariah",
        "the damage dealt to the enchanted creature instead is still combat damage"
    );
    let mut s = game();
    s.creature(MINE, P0, "First", 1, 20);
    s.creature(11, P0, "Second", 1, 20);
    pariah(&mut s, 1, MINE);
    pariah(&mut s, 2, 11);
    s.step(hits(&[(A, ME, 2), (B, ME, 3)]));
    s.script(vec![pick_effect(2)]);
    let out = s.run();
    assert_eq!(asked(&out), vec![vec![1, 2]]);
    // Each part has its own source still, and is combat damage.
    let second = Target::Object(11);
    assert_eq!(damage_dealt(&out), vec![(A, second, 2), (B, second, 3)]);
    let combat = |e: &&Event| matches!(e, Event::Damage { combat: true, .. });
    assert_eq!(out.events().into_iter().filter(combat).count(), 2);
}

#[test]
fn force_bubble_or_pariah_for_all_of_it() {
    cr!("616.1", "616.1f", "700.1");
    for (chosen, bubbled, redirected) in [(1, 5, 0), (2, 0, 5)] {
        let mut s = game();
        s.creature(MINE, P0, "Enchanted", 1, 20);
        let bubble = force_bubble(&mut s, 1);
        pariah(&mut s, 2, MINE);
        s.step(hits(&[(A, ME, 2), (B, ME, 3)]));
        s.script(vec![pick_effect(chosen)]);
        let out = s.run();
        assert_eq!(asked(&out), vec![vec![1, 2]]);
        assert_eq!(counters(&out, bubble, "depletion"), bubbled);
        assert_eq!(marked(&out, MINE), redirected);
    }
}

#[test]
fn a_fixed_change_to_the_result_is_made_once() {
    cr!("614.5", "616.2", "700.1");
    // Phytohydra dealt 2 and 3 damage at once, with Hardened Scales: 5 + 1 counters, not
    // 2 + 1 and 3 + 1.
    let mut s = game();
    phytohydra(&mut s, 1);
    hardened_scales(&mut s, 2, 50, P0);
    let it = Target::Object(MINE);
    s.step(hits(&[(A, it, 2), (B, it, 3)]));
    let out = s.run();
    assert_eq!(counters(&out, MINE, "+1/+1"), 6);
    assert!(out.decisions.is_empty());
    // At different times (first strike): each time.
    s.input.steps = vec![hits(&[(A, it, 2)]), hits(&[(B, it, 3)])];
    assert_eq!(counters(&s.run(), MINE, "+1/+1"), 7);
}

// ---------------------------------------------------- "you and permanents you control"

#[test]
fn one_players_recipients_are_one_choice_too() {
    cr!("614.9", "616.1", "700.1");
    // Saving Grace, 2017-07-14; Gideon's Sacrifice, 2019-05-03.
    ruling!("Saving Grace", "all damage that would be dealt at once to you and/or permanents you control is dealt to one of the enchanted creatures of your choice. It's not dealt to all of them, and you can't split the damage between them.");
    ruling!("Gideon's Sacrifice", "The next time damage would be dealt to you, you may choose a different one of those permanents to be dealt that damage.");
    let mut s = game();
    s.creature(10, P0, "First", 1, 20);
    s.creature(11, P0, "Second", 1, 20);
    s.creature(12, P0, "Blocker", 1, 1);
    redirector(&mut s, 1, 201, to_you_and_yours(), 10);
    redirector(&mut s, 2, 202, to_you_and_yours(), 11);
    // A is unblocked, B is blocked.
    let step = hits(&[(A, ME, 2), (B, Target::Object(12), 3)]);
    s.input.steps = vec![step.clone(), step];
    // The other effect then applies to all of what the first had dealt to its creature, which is
    // a permanent P0 controls (616.1f): applied first, 1 leaves it all on 2's creature.
    s.script(vec![pick_effect(1), pick_effect(2)]);
    let out = s.run();
    assert_eq!(asked(&out), vec![vec![1, 2], vec![1, 2]]);
    assert_eq!(out.applied(), vec![1, 1, 2, 2, 2, 2, 1, 1]);
    assert_eq!((marked(&out, 10), marked(&out, 11)), (5, 5));
    assert_eq!((marked(&out, 12), life(&out, P0)), (0, 20));
}

#[test]
fn one_of_two_channel_harms_prevents_it_all() {
    cr!("615.13", "616.1", "700.1");
    // "One of the 3/3s will be dealt 6 damage by the Channel Harm that targeted it, and the
    // other will take nothing from the other Channel Harm. It doesn't matter if one or both of
    // the 3/3s is blocked." (Callum Milne, February 10, 2015,
    // https://apps.magicjudges.org/forum/topic/15946/)
    let mut s = game();
    s.creature(12, P0, "Blocker", 1, 9);
    for (eff, target) in [(1, A), (2, B)] {
        let harm = 40 + eff;
        s.add(harm, P0, Zone::Graveyard, chars("Channel Harm", &[Instant]));
        let deal = Template::Damage {
            source: ObjExpr::Source,
            to: RecipientExpr::Object(ObjExpr::Is(target)),
            amount: AmountExpr::EventAmount,
        };
        let action = Action::Prevent {
            amount: PreventAmount::All,
            then: vec![deal],
        };
        s.eff(Effect::resolved(
            eff,
            Some(harm),
            P0,
            to_you_and_yours(),
            action,
        ));
    }
    s.step(hits(&[(A, ME, 3), (B, Target::Object(12), 3)]));
    s.script(vec![pick_effect(2)]);
    let out = s.run();
    assert_eq!(asked(&out), vec![vec![1, 2]]);
    assert_eq!(damage_dealt(&out), vec![(42, Target::Object(B), 6)]);
    assert_eq!(out.prevented.len(), 1);
}

#[test]
fn an_effect_on_one_recipient_can_come_before_one_on_all() {
    cr!("616.1", "616.1e", "616.1f");
    // Phytohydra, 2005-10-01.
    ruling!("Phytohydra", "If another effect would prevent damage from being dealt to Phytohydra or replace it with something else, Phytohydra's controller chooses which effect to apply first.");
    // Palisade Giant and Phytohydra; damage to the player and to Phytohydra, in either order
    // of the input.
    for turned in [false, true] {
        for (first, on_hydra, on_giant) in [(1, 0, 5), (2, 2, 3)] {
            let mut s = game();
            redirector(&mut s, 1, 201, to_you_and_yours(), 201);
            phytohydra(&mut s, 2);
            let mut step = hits(&[(A, ME, 3), (B, Target::Object(MINE), 2)]);
            if turned {
                step.reverse();
            }
            s.step(step);
            s.script(vec![pick_effect(first)]);
            let out = s.run();
            assert_eq!(asked(&out), vec![vec![1, 2]]);
            assert_eq!(counters(&out, MINE, "+1/+1"), on_hydra);
            assert_eq!(marked(&out, 201), on_giant);
        }
    }
}

// ------------------------------------------- "if a source would deal damage ..."

/// Undead Alchemist: "If a Zombie you control would deal combat damage to a player, instead that
/// player mills that many cards."
fn undead_alchemist(s: &mut S, eff: EffectId) {
    s.creature(60, P1, "Undead Alchemist", 4, 2);
    for id in [A, B] {
        s.obj(id).chars.subtypes = vec!["Zombie".into()];
    }
    let zombie = ObjFilter::any()
        .subtype("Zombie")
        .controlled_by(PlayerRel::You);
    // The model has no instruction to mill "that many": `exile_top` stands for it.
    let action = Action::ReplaceWith {
        events: vec![Template::ExileTop {
            player: PlayerExpr::EventPlayer,
            count: AmountExpr::EventAmount,
        }],
    };
    let pattern = Pattern::damage(zombie, RecipientFilter::player(PlayerRel::Any));
    s.eff(Effect::static_ability(eff, 60, P1, pattern, action));
}

#[test]
fn a_zombie_wording_is_applied_to_each_zombies_damage() {
    cr!("616.1", "616.1f", "700.1");
    // Undead Alchemist, 2011-09-22.
    ruling!("Undead Alchemist", "Combat damage dealt to a player by a Zombie you control will be replaced only once with cards being put into that player's graveyard.");
    // Two Zombies (2 and 3) and another creature (4) hit P0, who has a Force Bubble (effect 1).
    // P0 orders the two effects for each Zombie; Force Bubble takes whatever is left, once.
    let cases: [(&[EffectId], u32, u32); 4] = [
        (&[1, 1], 0, 9),
        (&[1, 2], 3, 6),
        (&[2, 1], 2, 7),
        (&[2, 2], 5, 4),
    ];
    for (script, cards, bubbled) in cases {
        let mut s = game();
        let bubble = force_bubble(&mut s, 1);
        undead_alchemist(&mut s, 2);
        s.library(P0, 100, 10);
        s.step(hits(&[(A, ME, 2), (B, ME, 3), (C, ME, 4)]));
        s.script(script.iter().map(|e| pick_effect(*e)).collect());
        let out = s.run();
        assert_eq!(asked(&out), vec![vec![1, 2], vec![1, 2]], "{script:?}");
        assert!(out.decisions.iter().all(|d| d.chooser == P0));
        let left = out.state.player(P0).unwrap().library.len() as u32;
        assert_eq!(10 - left, cards, "{script:?}");
        assert_eq!(counters(&out, bubble, "depletion"), bubbled, "{script:?}");
        // All the counters are put as one event.
        let puts = |e: &&Event| matches!(e, Event::PutCounters { .. });
        assert_eq!(out.events().into_iter().filter(puts).count(), 1);
    }
}

#[test]
fn guardian_seraph_prevents_one_from_each_source() {
    cr!("615.10", "616.1", "616.1f");
    // Guardian Seraph, 2009-10-01; Protection of the Hekma, 2017-04-18.
    ruling!(
        "Guardian Seraph",
        "This ability prevents 1 damage from each source an opponent controls each time that source would deal damage to you."
    );
    ruling!("Protection of the Hekma", "If multiple sources would deal damage to you at once (for example, several attacking creatures), 1 damage from each of those sources is prevented.");
    // With Pariah: the Seraph's effect is about damage to the player, so not about what Pariah
    // has already been applied to. It can come first for either attacker, or both.
    let cases: [(&[EffectId], u32); 4] = [(&[1, 1], 3), (&[1, 2], 4), (&[2, 1], 4), (&[2, 2], 5)];
    for (script, dealt) in cases {
        let mut s = game();
        s.creature(MINE, P0, "Enchanted", 1, 20);
        s.creature(50, P0, "Guardian Seraph", 3, 4);
        let theirs = ObjFilter::any().controlled_by(PlayerRel::Opponent);
        s.eff(Effect::static_ability(
            1,
            50,
            P0,
            Pattern::damage(theirs, RecipientFilter::player(PlayerRel::You)),
            Action::Prevent {
                amount: PreventAmount::Up(1),
                then: vec![],
            },
        ));
        pariah(&mut s, 2, MINE);
        s.step(hits(&[(A, ME, 2), (B, ME, 3)]));
        s.script(script.iter().map(|e| pick_effect(*e)).collect());
        let out = s.run();
        assert_eq!(asked(&out).len(), 2, "{script:?}");
        assert_eq!(marked(&out, MINE), dealt, "{script:?}");
    }
}

// --------------------------------------------- "all damage ... by unblocked creatures"

#[test]
fn an_effect_on_some_of_the_sources_is_applied_once_to_theirs() {
    cr!("614.9", "616.1", "616.1f", "700.1");
    // Veteran Bodyguard, 2004-10-04.
    ruling!("Veteran Bodyguard", "If you have multiple Veteran Bodyguards, you can decide which one receives the redirected damage each time damage would be dealt to you.");
    // "All damage that would be dealt to you by unblocked creatures": A and B are, C (blocked,
    // with trample) isn't.
    let bodyguard = |s: &mut S, eff, id| {
        let unblocked = ObjFilter::any().subtype("Unblocked");
        let pattern = Pattern::damage(unblocked, RecipientFilter::player(PlayerRel::You));
        redirector(s, eff, id, pattern, id);
        for id in [A, B] {
            s.obj(id).chars.subtypes = vec!["Unblocked".into()];
        }
    };
    let step = hits(&[(A, ME, 2), (B, ME, 3), (C, ME, 4)]);

    // Two Bodyguards: one choice, for A's and B's damage together.
    let mut s = game();
    bodyguard(&mut s, 1, 21);
    bodyguard(&mut s, 2, 22);
    s.step(step.clone());
    s.script(vec![pick_effect(2)]);
    let out = s.run();
    assert_eq!(asked(&out), vec![vec![1, 2]]);
    assert_eq!((marked(&out, 21), marked(&out, 22)), (0, 5));
    assert_eq!(life(&out, P0), 16);

    // A Bodyguard and Pariah: Pariah first leaves the Bodyguard nothing; the Bodyguard first
    // leaves Pariah C's damage. In either order of the input, one choice.
    for turned in [false, true] {
        for (first, guard, enchanted) in [(1, 5, 4), (2, 0, 9)] {
            let mut s = game();
            s.creature(MINE, P0, "Enchanted", 1, 20);
            bodyguard(&mut s, 1, 21);
            pariah(&mut s, 2, MINE);
            let mut step = step.clone();
            if turned {
                step.reverse();
            }
            s.step(step);
            // Asked for C's damage first, P0 is asked about each of the others.
            s.script(vec![pick_effect(first), pick_effect(first)]);
            let out = s.run();
            let choices = 1 + usize::from(turned && first == 2);
            assert_eq!(asked(&out), vec![vec![1, 2]; choices]);
            assert_eq!(
                (marked(&out, 21), marked(&out, MINE)),
                (guard, enchanted),
                "first {first}, turned {turned}"
            );
        }
    }
}

// ------------------------------------------------------------------------ "you may"

#[test]
fn blood_of_the_martyr_asks_once_for_each_creature() {
    cr!("614.9", "616.1", "700.1");
    // Blood of the Martyr (no rulings): "Until end of turn, if damage would be dealt to any
    // creature, you may have that damage dealt to you instead." 10 is blocked by A and B, and C
    // deals damage to P1's own 12: the caster is asked about each creature, not each source.
    // "The choice for each player is made separately": Battletide Alchemist, 2008-04-01, on
    // "to a player, you may".
    ruling!(
        "Battletide Alchemist",
        "The choice for each player is made separately."
    );
    let mut s = game();
    s.creature(MINE, P0, "Blocked", 1, 20);
    s.creature(12, P1, "Theirs", 1, 20);
    let creature = RecipientFilter::object(ObjFilter::typed(Creature));
    s.eff(Effect::resolved(
        1,
        None,
        P0,
        Pattern::damage(ObjFilter::any(), creature),
        Action::MayRedirect { to: ME },
    ));
    s.step(hits(&[
        (A, Target::Object(MINE), 2),
        (C, Target::Object(12), 4),
        (B, Target::Object(MINE), 3),
    ]));
    for (answers, on_mine, on_theirs, life_left) in [
        ([yes(), no()], 0, 4, 15),
        ([no(), yes()], 5, 0, 16),
        ([no(), no()], 5, 4, 20),
    ] {
        s.script(answers.to_vec());
        let out = s.run();
        let kinds: Vec<_> = out.decisions.iter().map(|d| (d.chooser, d.kind)).collect();
        assert_eq!(kinds, vec![(P0, DecisionKind::Optional); 2]);
        assert_eq!((marked(&out, MINE), marked(&out, 12)), (on_mine, on_theirs));
        assert_eq!(life(&out, P0), life_left);
    }
}

// -------------------------------------------------- redirected onto other damage

#[test]
fn redirected_damage_joins_the_damage_already_dealt_to_the_creature() {
    cr!("614.5", "616.1", "616.1f", "616.2");
    // Pariah on Phytohydra, which is dealt 3 damage itself, and Hardened Scales. Pariah first:
    // one event of 7 damage, 7 + 1 counters. Phytohydra's effect first: 3 + 1; the 4 damage
    // Pariah then redirects isn't what that effect was applied to, so 4 + 1 more.
    for turned in [false, true] {
        for (first, total) in [(1, 9), (2, 8)] {
            let mut s = game();
            phytohydra(&mut s, 1);
            pariah(&mut s, 2, MINE);
            hardened_scales(&mut s, 3, 50, P0);
            let mut step = hits(&[(A, Target::Object(MINE), 3), (B, ME, 4)]);
            if turned {
                step.reverse();
            }
            s.step(step);
            s.script(vec![pick_effect(first)]);
            let out = s.run();
            assert_eq!(asked(&out), vec![vec![1, 2]]);
            assert_eq!(counters(&out, MINE, "+1/+1"), total, "turned {turned}");
            assert!(damage_dealt(&out).is_empty());
        }
    }
}

#[test]
fn a_source_wording_applies_once_to_what_was_redirected_together() {
    cr!("614.5", "616.1", "616.1f");
    // P1's red trampler deals 2 to a blocker and 3 to P0, who controls Palisade Giant (effect
    // 2). "If a red source you control would deal damage to an opponent or a permanent an
    // opponent controls, it deals that much damage plus 2 instead" (Torbran, effect 1): redirected
    // first, it's 5 damage of one source to one permanent, plus 2.
    let cases: [(&[EffectId], u32); 2] = [(&[2, 2], 7), (&[1, 1], 9)];
    for (script, dealt) in cases {
        let mut s = game();
        s.creature(12, P0, "Blocker", 1, 2);
        s.creature(61, P1, "Torbran, Thane of Red Fell", 2, 4);
        let theirs = ObjFilter::any().controlled_by(PlayerRel::Opponent);
        s.eff(Effect::static_ability(
            1,
            61,
            P1,
            Pattern::damage(
                ObjFilter::any().controlled_by(PlayerRel::You),
                RecipientFilter::either(PlayerRel::Opponent, theirs),
            ),
            Action::AddDamage { amount: 2 },
        ));
        redirector(&mut s, 2, 201, to_you_and_yours(), 201);
        s.step(hits(&[(A, Target::Object(12), 2), (A, ME, 3)]));
        s.script(script.iter().map(|e| pick_effect(*e)).collect());
        let out = s.run();
        assert_eq!(marked(&out, 201), dealt, "{script:?}");
    }
}

// ------------------------------------------------------- "you and/or creatures you control"

#[test]
fn cover_of_winter_prevents_x_from_each_creature_over_its_recipients() {
    cr!("615.10", "616.1", "700.1");
    // Cover of Winter, 2006-07-15: "If a creature would deal combat damage to you and/or one or
    // more creatures you control, prevent X of that damage".
    ruling!(
        "Cover of Winter",
        "This prevention is applied creature by creature."
    );
    ruling!("Cover of Winter", "You may prevent damage that would be dealt to the first creature, the second creature, and/or you, as long as the total amount of that creature's damage that would be prevented is X.");
    let mut s = game();
    s.creature(12, P0, "Blocker", 1, 9);
    s.bf(50, P0, chars("Cover of Winter", &[Enchantment]));
    let action = Action::Prevent {
        amount: PreventAmount::Up(2),
        then: vec![],
    };
    s.eff(Effect::static_ability(1, 50, P0, to_you_and_yours(), action).once_for(true, false));
    // A tramples over the blocker; B is unblocked.
    s.step(hits(&[(A, Target::Object(12), 3), (A, ME, 3), (B, ME, 1)]));
    for (on_blocker, blocker, life_left) in [(2, 1, 17), (1, 2, 18), (0, 3, 19)] {
        s.script(vec![Answer::Value(OptionValue::Amount(on_blocker))]);
        let out = s.run();
        assert_eq!(out.decisions.len(), 1);
        assert_eq!(out.decisions[0].kind, DecisionKind::ShieldAmount);
        assert_eq!((marked(&out, 12), life(&out, P0)), (blocker, life_left));
    }
}

// ------------------------------------------------------------------- "the next time"

#[test]
fn a_next_time_effect_is_used_for_all_of_it_and_another_is_kept() {
    cr!("614.5", "616.1", "616.1f");
    // Kill-Suit Cultist, 2006-05-01.
    ruling!(
        "Kill-Suit Cultist",
        "This ability causes a creature to be destroyed instead of being dealt damage."
    );
    // Two of its abilities resolved for one creature, which A and B damage at once: one of them
    // destroys it, and the other isn't used up.
    let mut s = game();
    s.creature(MINE, P0, "Target", 1, 5);
    let pattern = Pattern::damage(
        ObjFilter::any(),
        RecipientFilter::object(ObjFilter::is(MINE)),
    );
    let destroy = Template::Destroy {
        object: ObjExpr::Is(MINE),
    };
    for eff in [1, 2] {
        let events = vec![destroy.clone()];
        let action = Action::ReplaceWith { events };
        s.eff(Effect::resolved(eff, None, P1, pattern.clone(), action).once());
    }
    let it = Target::Object(MINE);
    s.step(hits(&[(A, it, 2), (B, it, 3)]));
    s.script(vec![pick_effect(2)]);
    let out = s.run();
    assert_eq!(asked(&out), vec![vec![1, 2]]);
    assert_eq!(zone_changes(&out).len(), 1);
    let uses: Vec<_> = out.effects.iter().map(|e| e.uses).collect();
    assert_eq!(uses, vec![Some(1), Some(0)]);
}

#[test]
fn glarecaster_redirects_damage_to_you_and_it() {
    cr!("614.9", "700.1");
    // Glarecaster, 2004-10-04.
    ruling!("Glarecaster", "If both you and this card would be dealt damage at the same time, or if either you or this card would be dealt damage from multiple sources at the same time, the redirection will apply to both chunks of damage.");
    // Activated twice, for A (effect 1) and for P1 (effect 2).
    let mut s = game();
    s.creature(MINE, P0, "Glarecaster", 3, 3);
    let it = ObjFilter::is(MINE);
    let pattern = Pattern::damage(
        ObjFilter::any(),
        RecipientFilter::either(PlayerRel::You, it),
    );
    for (eff, to) in [(1, Target::Object(A)), (2, Target::Player(P1))] {
        let action = Action::Redirect { to };
        s.eff(Effect::resolved(eff, None, P0, pattern.clone(), action).once());
    }
    s.step(hits(&[
        (A, ME, 2),
        (B, ME, 1),
        (C, Target::Object(MINE), 4),
    ]));
    s.script(vec![pick_effect(2)]);
    let out = s.run();
    assert_eq!(asked(&out), vec![vec![1, 2]]);
    assert_eq!(life(&out, P1), 13);
    assert_eq!((marked(&out, A), life(&out, P0)), (0, 20));
    let uses: Vec<_> = out.effects.iter().map(|e| e.uses).collect();
    assert_eq!(uses, vec![Some(1), Some(0)]);
}

// ----------------------------------------------------------------------------- input

#[test]
fn json_forms_of_once_for_and_may_redirect() {
    cr!("700.1");
    let json = r#"{"id": 1, "controller": 0, "origin": {"kind": "resolved"},
        "pattern": {"kind": "damage"},
        "action": {"kind": "may_redirect", "to": {"player": 0}},
        "once_for": {"each_source": true}}"#;
    let e: Effect = serde_json::from_str(json).unwrap();
    assert_eq!(e.action, Action::MayRedirect { to: ME });
    let each_source = OnceFor {
        each_source: true,
        each_recipient: false,
    };
    assert_eq!(e.once_for, Some(each_source));
    // Left out, the wording is what the action usually stands for, and it isn't written.
    let e = Effect {
        once_for: None,
        ..e
    };
    let each_recipient = OnceFor {
        each_source: false,
        each_recipient: true,
    };
    assert_eq!(e.damage_extent(), each_recipient);
    assert!(!serde_json::to_string(&e).unwrap().contains("once_for"));
}
