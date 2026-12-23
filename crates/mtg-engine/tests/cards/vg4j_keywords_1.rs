//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger at the beginning
//! of combat and grant keywords, each alone keeping a round-trip card from being verified.
//! Each case checks whose combats trigger the ability, exactly which targets were offered or
//! which creatures were affected, the near misses of its condition, what the keyword does in
//! play, and that it's gone the next turn.

use super::vg4j_common::*;

#[test]
fn combat_begins_and_a_target_gains_a_keyword() {
    cr!("603.2b", "603.3d", "115.1d", "611.2a", "514.2", "613.1f");
    cases(&[
        // "Lord of Chaos — At the beginning of combat on your turn, another target creature
        // you control gains double strike until end of turn."
        ("Chaos Terminator Lord", |t, n| {
            cr!("702.4b");
            let l = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            aim(t, b);
            combat_n(t, P0, 1);
            only_targets(t, &[b, g]);
            assert!(!kw(t, g, K::DoubleStrike) && !kw(t, l, K::DoubleStrike));
            swing(t, P1, &[b, g]);
            assert_eq!(lives(t), [20, 13], "2 twice and 3 once");
            wears_off(t, b, (2, 2), (2, 2), &[K::DoubleStrike]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            aim(t, g);
            combat_n(t, P0, 1);
            swing(t, P1, &[b]);
            assert_eq!(lives(t), [20, 11], "it's over for the Bears");
        }),
        // "Melee. At the beginning of combat on your turn, another target creature you control
        // gains melee until end of turn. (If a creature has multiple instances of melee, each
        // triggers separately.)"
        ("Fang of the Pack", |_, n| {
            cr!("702.121a", "702.121b");
            let mut t = TestGame::new(3);
            let f = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P0, "Wings of the Guard");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            aim(&mut t, b);
            combat_n(&mut t, P0, 1);
            only_targets(&t, &[b, g, w]);
            assert!(!kw(&t, g, K::Melee));
            // Two opponents attacked: the Giant's attack counts for the Bears' melee.
            attack_as(&mut t, &[(b, pl(P1)), (g, pl(P2))], 1);
            ruling!("Fang of the Pack", "It doesn’t matter if the attacking creatures are still attacking or even if they are still on the battlefield.");
            vanish(&mut t, g);
            t.resolve_all();
            assert_eq!(pts(&t, [b, f, w]), [(4, 4), (5, 3), (1, 1)]);
            t.advance_to(P0, Step::CombatDamage);
            assert_eq!(lives(&t), [20, 16, 20]);
            wears_off(&mut t, b, (4, 4), (2, 2), &[K::Melee]);
            combat_n(&mut t, P1, 0);
            // A second instance of melee: two triggers. One opponent attacked by two.
            next_main(&mut t, P0);
            aim(&mut t, w);
            combat_n(&mut t, P0, 1);
            attack_as(&mut t, &[(w, pl(P1)), (b, pl(P1))], 2);
            t.resolve_all();
            ruling!("Fang of the Pack", "It doesn’t matter how many creatures you attacked a player with, only that you attacked a player with at least one creature.");
            assert_eq!(pts(&t, [w, b]), [(3, 3), (2, 2)]);
            // A planeswalker isn't an opponent.
            next_main(&mut t, P0);
            let jace = t.battlefield(P1, "Jace Beleren");
            aim(&mut t, b);
            combat_n(&mut t, P0, 1);
            attack_as(&mut t, &[(b, obj(jace))], 1);
            t.resolve_all();
            ruling!("Fang of the Pack", "Melee will trigger if the creature with melee attacks a planeswalker. However, the effect counts only opponents (and not planeswalkers) that you attacked");
            assert_eq!(t.pt(b), (2, 2));
        }),
        // "At the beginning of combat on your turn, target Mouse you control gains your choice
        // of double strike or trample until end of turn."
        ("Manifold Mouse", |t, n| {
            cr!("608.2d", "702.4b", "702.19b", "702.175a");
            // Cast with offspring {2}: a second one, 1/1, whose ability triggers too.
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 2);
            t.cast(P0, c).kicked(true).go();
            t.resolve_all();
            let c = t.g.current(c);
            let token = all_tokens(t, P0)[0];
            ruling!("Manifold Mouse", "The token copies exactly what was printed on the original creature and nothing else, except it’s a 1/1");
            assert_eq!(pts(t, [c, token]), [(1, 2), (1, 1)]);
            let j = t.battlefield(P0, "Canyon Jerboa");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Canyon Jerboa");
            aim(t, j);
            aim(t, c);
            pick(t, 0);
            pick(t, 1);
            combat_n(t, P0, 2);
            only_targets(t, &[c, token, j]);
            let o: Vec<String> = last_options(t).iter().map(|s| s.to_lowercase()).collect();
            assert_eq!(o, ["double strike", "trample"]);
            // (The second ability put on the stack, targeting the Mouse, resolved first.)
            let has = |t: &TestGame, x| (kw(t, x, K::DoubleStrike), kw(t, x, K::Trample));
            assert_eq!([has(t, c), has(t, j)], [(true, false), (false, true)]);
            assert_eq!([has(t, token), has(t, b)], [(false, false); 2]);
            with_p1p1_on(t, j, 2);
            let wall = t.battlefield(P1, "Suntail Hawk");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 2]));
            t.g.objects[c.0 as usize].summoning_sick = false;
            combat(t, &[(c, pl(P1)), (j, pl(P1))], &[(wall, j)]);
            t.clear_answers();
            assert_eq!(lives(t), [20, 16], "1 twice, and 2 trampled over");
            wear_off(
                t,
                &[
                    (c, (1, 2), (1, 2), &[K::DoubleStrike]),
                    (j, (3, 4), (3, 4), &[K::Trample]),
                ],
            );
            combat_n(t, P1, 0);
        }),
        // "At the beginning of combat on your turn, target artifact creature you control gains
        // lifelink and vigilance until end of turn."
        ("Kotori, Pilot Prodigy", |t, n| {
            cr!("702.15b", "702.20b");
            t.battlefield(P0, n);
            let m = t.battlefield(P0, "Memnite");
            let o = t.battlefield(P0, "Phyrexian Walker");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P0, "Sky Skiff");
            t.battlefield(P1, "Memnite");
            aim(t, m);
            combat_n(t, P0, 1);
            only_targets(t, &[m, o]);
            assert!(!kw(t, o, K::Lifelink) && !kw(t, o, K::Vigilance));
            swing(t, P1, &[m]);
            assert_eq!((lives(t), tapped(t, m)), (vec![21, 19], false));
            wears_off(t, m, (1, 1), (1, 1), &[K::Lifelink, K::Vigilance]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            aim(t, o);
            combat_n(t, P0, 1);
            swing(t, P1, &[m]);
            assert_eq!((lives(t), tapped(t, m)), (vec![21, 18], true));
        }),
        // "At the beginning of combat on your turn, target creature gains your choice of first
        // strike or vigilance until end of turn. If that creature is equipped, it gains first
        // strike and vigilance until end of turn instead."
        ("Éowyn, Lady of Rohan", |t, n| {
            cr!("608.2c", "608.2d", "702.7b", "702.20b", "301.5");
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let has = |t: &TestGame, x| (kw(t, x, K::FirstStrike), kw(t, x, K::Vigilance));
            // Enchanted, not equipped: a choice.
            let aura = t.battlefield(P0, "Holy Strength");
            attach(t, aura, b);
            aim(t, b);
            pick(t, 1);
            combat_n(t, P0, 1);
            only_targets(t, &[e, b, theirs]);
            let o: Vec<String> = last_options(t).iter().map(|s| s.to_lowercase()).collect();
            assert_eq!(o, ["first strike", "vigilance"]);
            assert_eq!([has(t, b), has(t, e)], [(false, true), (false, false)]);
            swing(t, P1, &[b]);
            assert!(!tapped(t, b), "vigilance");
            wears_off(t, b, (3, 4), (3, 4), &[K::Vigilance]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            vanish(t, aura);
            aim(t, b);
            pick(t, 0);
            combat_n(t, P0, 1);
            assert_eq!((has(t, b), options_asked(t)), ((true, false), 2));
            assert_eq!(clash(t, b, theirs), (true, false), "first strike");
            assert!(tapped(t, b));
            wears_off(t, b, (2, 2), (2, 2), &[K::FirstStrike]);
            // Equipped as the ability resolves: both, without a choice.
            next_main(t, P0);
            aim(t, b);
            trigger_at(t, P0, COMBAT, 1);
            let s = t.battlefield(P0, "Bonesplitter");
            attach(t, s, b);
            t.resolve_all();
            assert_eq!((has(t, b), options_asked(t)), ((true, true), 2));
            let bear = t.battlefield(P1, "Forest Bear");
            assert_eq!(clash(t, b, bear), (true, false));
            assert!(!tapped(t, b));
            wears_off(t, b, (4, 2), (4, 2), &[K::FirstStrike, K::Vigilance]);
            // An opponent's creature.
            next_main(t, P0);
            let x = t.battlefield(P1, "Hill Giant");
            aim(t, x);
            pick(t, 0);
            combat_n(t, P0, 1);
            assert_eq!([has(t, x), has(t, b)], [(true, false), (false, false)]);
        }),
        // "At the beginning of combat on your turn, target creature you control gains double
        // strike until end of turn."
        ("Blood Mist", |t, n| {
            cr!("702.4b");
            t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            combat_n(t, P0, 0);
            assert_eq!(aimed(t), 0, "no creature of yours");
            next_main(t, P0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            aim(t, g);
            combat_n(t, P0, 1);
            only_targets(t, &[b, g]);
            swing(t, P1, &[b, g]);
            assert_eq!(lives(t), [20, 12], "2 once and 3 twice");
            wears_off(t, g, (3, 3), (3, 3), &[K::DoubleStrike]);
            combat_n(t, P1, 0);
        }),
        // "At the beginning of combat on your turn, target creature you control gains
        // indestructible until end of turn."
        ("Nahiri's Machinations", |t, n| {
            cr!("702.12b", "608.2b");
            let m = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            let bear = t.battlefield(P1, "Forest Bear");
            aim(t, b);
            combat_n(t, P0, 1);
            only_targets(t, &[b, g]);
            cant_be_destroyed(t, b);
            assert!(!kw(t, g, K::Indestructible));
            // "{1}{R}: This enchantment deals 1 damage to target blocking creature."
            ruling!("Nahiri's Machinations", "Destroying a blocking creature doesn't cause the creature it was blocking to become unblocked.");
            attack_as(t, &[(b, pl(P1))], 0);
            block_n(t, &[(bear, b)], 0);
            for _ in 0..2 {
                t.lands(P0, "Mountain", 2);
                act(t, P0, m, "1 damage", &[obj(bear)]).expect("its other ability");
                t.resolve_all();
            }
            assert!(!t.on_battlefield(bear));
            end_combat(t);
            assert_eq!(lives(t), [20, 20], "still blocked");
            wears_off(t, b, (2, 2), (2, 2), &[K::Indestructible]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            aim(t, b);
            trigger_at(t, P0, COMBAT, 1);
            ruling!("Nahiri's Machinations", "Players can respond to the triggered ability of Nahiri's Machinations by destroying the creature you target before the ability that gives it indestructible has resolved.");
            cast_resolve_top(t, P1, "Murder", obj(b));
            assert!(!t.on_battlefield(b));
            t.resolve_all();
            assert!(!kw(t, g, K::Indestructible));
        }),
        // "At the beginning of combat on your turn, up to one target creature gains first
        // strike and vigilance until end of turn."
        ("Wild Pack Squad", |t, n| {
            cr!("115.6", "702.7b", "702.20b");
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            aim(t, b);
            combat_n(t, P0, 1);
            only_targets_of(t, (0, 1), &[s, b, theirs]);
            assert_eq!(clash(t, b, theirs), (true, false), "first strike");
            assert!(!tapped(t, b), "vigilance");
            assert!(!kw(t, s, K::FirstStrike) && !kw(t, s, K::Vigilance));
            wears_off(t, b, (2, 2), (2, 2), &[K::FirstStrike, K::Vigilance]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            let x = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[]);
            combat_n(t, P0, 1);
            assert_eq!(aimed(t), 2);
            assert!([s, b, x].iter().all(|c| !kw(t, *c, K::FirstStrike)));
            next_main(t, P0);
            aim(t, x);
            combat_n(t, P0, 1);
            assert!(kw(t, x, K::FirstStrike) && kw(t, x, K::Vigilance));
        }),
        // "Max speed — At the beginning of combat on your turn, target creature or Vehicle you
        // control gains double strike until end of turn."
        ("Pride of the Road", |t, n| {
            cr!("702.178a", "702.179a", "702.179e", "702.4b");
            let p = t.battlefield(P0, n);
            assert_eq!(t.g.players[0].speed, None);
            t.settle();
            ruling!("Pride of the Road", "Increasing your speed to 1 is something that happens as a state-based action as soon as you control a permanent with the ability.");
            assert_eq!(t.g.players[0].speed, Some(1));
            let v = t.battlefield(P0, "Sky Skiff");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sky Skiff");
            t.g.players[0].speed = Some(3);
            t.g.players[1].speed = Some(4);
            ruling!(
                "Pride of the Road",
                "Each player tracks their speed (or lack thereof) separately."
            );
            combat_n(t, P0, 0);
            next_main(t, P0);
            t.g.players[0].speed = Some(4);
            ruling!(
                "Pride of the Road",
                "A player “has max speed” if their speed is 4."
            );
            aim(t, v);
            combat_n(t, P0, 1);
            only_targets(t, &[p, v, b]);
            // Crewed afterwards, it attacks with double strike.
            crew(t, v, &[b]);
            assert!(kw(t, v, K::DoubleStrike) && !kw(t, b, K::DoubleStrike));
            swing(t, P1, &[v]);
            assert_eq!(lives(t), [20, 16]);
            t.advance_to(P1, Step::Upkeep);
            assert!(!kw(t, v, K::DoubleStrike));
            combat_n(t, P1, 0);
            next_main(t, P0);
            aim(t, b);
            combat_n(t, P0, 1);
            swing(t, P1, &[b]);
            assert_eq!(lives(t), [20, 12], "a creature");
            wears_off(t, b, (2, 2), (2, 2), &[K::DoubleStrike]);
        }),
    ]);
}

#[test]
fn combat_begins_and_an_artifact_becomes_a_flying_creature() {
    cr!("603.2b", "611.2a", "205.1b", "613.4b", "613.1d", "702.9b");
    cases(&[
        // "At the beginning of combat on your turn, target artifact or creature becomes an
        // artifact creature with base power and toughness 5/5 and gains flying."
        ("Iron Man, Futurist Paragon", |t, n| {
            let i = t.battlefield(P0, n);
            let ring = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Hill Giant");
            let tr = t.battlefield(P1, "Sol Ring");
            aim(t, ring);
            combat_n(t, P0, 1);
            only_targets(t, &[i, ring, b, theirs, tr]);
            let types = |t: &TestGame, x: ObjectId| {
                let o = t.obj_now(x);
                (o.is(CardType::Artifact), o.is_creature())
            };
            assert_eq!([types(t, ring), types(t, b)], [(true, true), (false, true)]);
            // 5/5 and the Anthem's +1/+1; it's still a Sol Ring.
            assert_eq!(t.pt(ring), (6, 6));
            assert!(t.obj(ring).chars.subtypes.is_empty() && kw(t, ring, K::Flying));
            assert!(!could_block(t, ring, theirs), "flying");
            assert_eq!(lives(t), [20, 14]);
            untap(t, ring);
            t.activate(P0, ring, 0, &[]).expect("it keeps its ability");
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::C), 2);
            combat_n(t, P1, 0);
            // No duration: it lasts, even without Iron Man.
            next_main(t, P0);
            with_p1p1_on(t, b, 1);
            aim(t, b);
            combat_n(t, P0, 1);
            vanish(t, i);
            let o = t.obj(b);
            assert!(o.chars.has_subtype("Bear") && o.chars.colors.iter().eq([Color::Green]));
            assert_eq!([types(t, ring), types(t, b)], [(true, true); 2]);
            next_main(t, P1);
            next_main(t, P0);
            assert_eq!(pts(t, [ring, b, theirs]), [(6, 6), (7, 7), (3, 3)]);
            assert!(kw(t, ring, K::Flying) && kw(t, b, K::Flying));
            assert_eq!(
                [types(t, ring), types(t, tr)],
                [(true, true), (true, false)]
            );
        }),
    ]);
}

/// "Coven — At the beginning of combat on your turn, if you control three or more creatures
/// with different powers, this creature gains [keyword] until end of turn": it doesn't
/// trigger with `twin` (as much power as the creature) and `mid` (another power), whatever
/// P1 controls; it triggers with a Memnite (power 1) too, does nothing if the condition isn't
/// true as it resolves, and works if other creatures make it true then. Returns the creature
/// with the keyword, in P0's beginning of combat step, and the Craw Wurm that joined it.
fn coven(t: &mut TestGame, n: &str, twin: &str, mid: &str, k: K) -> (ObjectId, ObjectId) {
    let c = t.battlefield(P0, n);
    let w = t.battlefield(P0, twin);
    t.battlefield(P0, mid);
    assert_eq!(t.pt(w).0, t.pt(c).0, "the same power");
    t.battlefield(P1, "Craw Wurm");
    t.battlefield(P1, "Memnite");
    combat_n(t, P0, 0);
    next_main(t, P0);
    let m = t.battlefield(P0, "Memnite");
    trigger_at(t, P0, COMBAT, 1);
    vanish(t, m);
    t.resolve_all();
    assert!(!kw(t, c, k), "two different powers as it resolves");
    next_main(t, P0);
    let m = t.battlefield(P0, "Memnite");
    trigger_at(t, P0, COMBAT, 1);
    vanish(t, m);
    let wurm = t.battlefield(P0, "Craw Wurm");
    t.resolve_all();
    assert!(kw(t, c, k), "three other creatures");
    for x in [w, wurm] {
        assert!(!kw(t, x, k), "only itself");
    }
    (c, wurm)
}

#[test]
fn combat_begins_and_if_a_condition_is_true_it_gains_a_keyword() {
    cr!("603.2b", "603.4", "611.2a", "514.2");
    cases(&[
        // "Coven — At the beginning of combat on your turn, if you control three or more
        // creatures with different powers, this creature gains flying until end of turn."
        ("Candlegrove Witch", |t, n| {
            cr!("702.9b");
            ruling!("Candlegrove Witch", "A 1/1 creature, a 2/1 creature, and another 2/1 creature aren't three creatures with different powers");
            ruling!(
                "Candlegrove Witch",
                "They do not, however, need to be the same set of creatures in both cases."
            );
            let (w, _) = coven(t, n, "Grizzly Bears", "Hill Giant", K::Flying);
            let g = t.battlefield(P1, "Hill Giant");
            assert!(!could_block(t, w, g), "flying");
            assert_eq!(lives(t), [20, 18]);
            wears_off(t, w, (2, 2), (2, 2), &[K::Flying]);
            combat_n(t, P1, 0);
        }),
        // "... this creature gains lifelink until end of turn."
        ("Ritual Guardian", |t, n| {
            cr!("702.15b");
            ruling!("Ritual Guardian", "You must control three or more creatures with different powers at the time the ability triggers and at the time the ability tries to resolve.");
            let (c, wurm) = coven(t, n, "Hill Giant", "Grizzly Bears", K::Lifelink);
            swing(t, P1, &[c, wurm]);
            assert_eq!(lives(t), [23, 11]);
            wears_off(t, c, (3, 2), (3, 2), &[K::Lifelink]);
            combat_n(t, P1, 0);
        }),
        // "... this creature gains trample until end of turn."
        ("Candlelit Cavalry", |t, n| {
            cr!("702.19b");
            let (c, wurm) = coven(t, n, "Grizzled Outrider", "Grizzly Bears", K::Trample);
            let b = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(tramples(t, c, b, 2), 3, "trample");
            wears_off(t, c, (5, 5), (5, 5), &[K::Trample]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            vanish(t, wurm);
            let b = t.battlefield(P1, "Grizzly Bears");
            combat_n(t, P0, 0);
            assert_eq!(tramples(t, c, b, 2), 0, "no trample any more");
        }),
        // "At the beginning of combat on your turn, if you control two or more multicolored
        // permanents, this creature gains double strike until end of turn."
        ("Scuttling Butler", |t, n| {
            cr!("702.4b", "105.2b");
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Watchwolf");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Watchwolf");
            t.battlefield(P1, "Glare of Subdual");
            combat_n(t, P0, 0);
            next_main(t, P0);
            let glare = t.battlefield(P0, "Glare of Subdual");
            trigger_at(t, P0, COMBAT, 1);
            vanish(t, glare);
            t.resolve_all();
            assert!(!kw(t, c, K::DoubleStrike), "only one as it resolves");
            next_main(t, P0);
            t.battlefield(P0, "Glare of Subdual");
            combat_n(t, P0, 1);
            swing(t, P1, &[c]);
            assert_eq!(lives(t), [20, 12]);
            wears_off(t, c, (4, 1), (4, 1), &[K::DoubleStrike]);
            combat_n(t, P1, 0);
        }),
        // "At the beginning of combat on your turn, if you've cast a noncreature spell this
        // turn, Human Torch gains flying, double strike, and haste until end of turn."
        ("Human Torch", |t, n| {
            cr!("702.9b", "702.4b", "702.10b", "302.6");
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P1, "Hill Giant");
            // A creature spell (an artifact too), an opponent's spell.
            cast_resolve(t, P0, "Memnite", &[]);
            cast_resolve(t, P1, "Shock", &[pl(P0)]);
            combat_n(t, P0, 0);
            next_main(t, P0);
            vanish(t, c);
            let c = t.battlefield_sick(P0, n);
            cast_resolve(t, P0, "Shock", &[pl(P1)]);
            trigger_at(t, P0, COMBAT, 1);
            assert!(!legal_attack(t, &[(c, pl(P1))]), "summoning sick");
            t.resolve_all();
            assert!(!could_block(t, c, g), "flying");
            assert_eq!(lives(t), [18, 12], "a Shock, and 3 twice");
            wears_off(
                t,
                c,
                (3, 2),
                (3, 2),
                &[K::Flying, K::DoubleStrike, K::Haste],
            );
            // P1 casts one during their turn, P0 too: it's not P0's turn.
            jump(t, P1);
            cast_resolve(t, P0, "Shock", &[pl(P1)]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            combat_n(t, P0, 0);
        }),
    ]);
}

#[test]
fn combat_begins_and_each_of_your_creatures_of_a_kind_gains_keywords() {
    cr!("603.2b", "611.2a", "611.2c", "514.2");
    cases(&[
        // "At the beginning of combat on your turn, choose one — • Incubate 2 twice.
        // • Transform all Incubator tokens you control. • Phyrexians you control gain first
        // strike and deathtouch until end of turn."
        ("Glissa, Herald of Predation", |t, n| {
            cr!("700.2b", "701.53a", "701.53b", "701.27a", "702.7b", "702.2b");
            let g = t.battlefield(P0, n);
            jump(t, P1);
            cast_resolve(t, P1, "Eyes of Gitaxias", &[]);
            jump(t, P0);
            let theirs = all_tokens(t, P1)[0];
            // Incubate 2 twice.
            mode(t, 0);
            combat_n(t, P0, 1);
            assert_eq!(mode_choices(t).last(), Some(&vec![0, 1, 2]));
            let inc = assert_tokens(t, P0, 2, "Incubator", None, &[], CardType::Artifact);
            assert_eq!(ns(t, [inc[0], inc[1]]), [2, 2]);
            assert!(inc.iter().all(|i| !t.obj(*i).is_creature()));
            assert!(!kw(t, g, K::FirstStrike), "one mode");
            t.lands(P0, "Wastes", 2);
            act(t, P0, inc[0], "transform", &[]).expect("{2}: Transform this token.");
            t.resolve_all();
            let two = Some((2, 2));
            let front = |t: &TestGame, i: ObjectId| t.obj(i).chars.has_subtype("Incubator");
            assert_eq!((front(t, inc[0]), front(t, inc[1])), (false, true));
            assert_eq!(t.pt(inc[0]), (2, 2));
            combat_n(t, P1, 0);
            // Transform all Incubator tokens you control: not the Phyrexian, not P1's.
            next_main(t, P0);
            mode(t, 1);
            combat_n(t, P0, 1);
            let ts = assert_tokens(t, P0, 2, "Phyrexian", two, &[], CardType::Artifact);
            assert!(ts.iter().all(|i| t.obj(*i).is_creature() && !front(t, *i)));
            assert!(front(t, theirs));
            // Phyrexians you control gain first strike and deathtouch.
            next_main(t, P0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let p1s = t.battlefield(P1, "Phyrexian Hulk");
            mode(t, 2);
            combat_n(t, P0, 1);
            let late = t.battlefield(P0, "Phyrexian Hulk");
            let has = |t: &TestGame, x| (kw(t, x, K::FirstStrike), kw(t, x, K::Deathtouch));
            for x in [g, ts[0], ts[1]] {
                assert_eq!(has(t, x), (true, true));
            }
            for x in [b, p1s, late] {
                assert_eq!(has(t, x), (false, false));
            }
            assert_eq!(all_tokens(t, P0).len(), 2);
            // A 2/2 kills a 5/4 before it deals damage.
            assert_eq!(clash(t, ts[0], p1s), (true, false));
            let both: &[K] = &[K::FirstStrike, K::Deathtouch];
            wear_off(
                t,
                &[
                    (g, (3, 5), (3, 5), both),
                    (ts[0], (2, 2), (2, 2), both),
                    (ts[1], (2, 2), (2, 2), both),
                ],
            );
        }),
        // "At the beginning of combat on your turn, creatures you control with defender gain
        // exalted until end of turn. (Whenever a creature you control attacks alone, it gets
        // +1/+1 until end of turn for each instance of exalted among permanents you control.)"
        ("Rammas Echor, Ancient Shield", |t, n| {
            cr!("702.83a", "702.83b", "702.3b");
            let r = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Wall of Stone");
            let o = t.battlefield(P0, "Wall of Omens");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Wall of Stone");
            combat_n(t, P0, 1);
            let late = t.battlefield(P0, "Wall of Omens");
            let has = [w, o, b, g, theirs, late].map(|x| kw(t, x, K::Exalted));
            assert_eq!(has, [true, true, false, false, false, false]);
            attack_as(t, &[(b, pl(P1))], 2);
            t.resolve_all();
            assert_eq!(pts(t, [b, g]), [(4, 4), (3, 3)]);
            t.advance_to(P0, Step::CombatDamage);
            assert_eq!(lives(t), [20, 16]);
            let ex: &[K] = &[K::Exalted];
            wear_off(
                t,
                &[
                    (w, (0, 8), (0, 8), ex),
                    (o, (0, 4), (0, 4), ex),
                    (b, (4, 4), (2, 2), &[]),
                ],
            );
            combat_n(t, P1, 0);
            next_main(t, P0);
            combat_n(t, P0, 1);
            ruling!("Rammas Echor, Ancient Shield", "exalted won't trigger if you attack with multiple creatures and all but one of them are removed from combat.");
            attack_as(t, &[(b, pl(P1)), (g, pl(P1))], 0);
            next_main(t, P0);
            vanish(t, r);
            combat_n(t, P0, 0);
            attack_as(t, &[(b, pl(P1))], 0);
        }),
        // "At the beginning of combat on your turn, other Spiders you control gain flying,
        // first strike, trample, lifelink, and haste until end of turn."
        ("Cosmic Spider-Man", |t, n| {
            cr!("702.9b", "702.7b", "702.19b", "702.15b", "702.10b", "302.6");
            let c = t.battlefield(P0, n);
            let s = t.battlefield_sick(P0, "Giant Spider");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Giant Spider");
            let giant = t.battlefield(P1, "Hill Giant");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            assert!(!legal_attack(t, &[(s, pl(P1))]));
            combat_n(t, P0, 1);
            let late = t.battlefield(P0, "Giant Spider");
            let all = [K::Flying, K::FirstStrike, K::Trample, K::Lifelink, K::Haste];
            for k in all {
                assert_eq!(
                    [s, b, theirs, late].map(|x| kw(t, x, k)),
                    [true, false, false, false],
                    "{k:?}"
                );
                assert_eq!(instances(t, c, k), 1, "\"other Spiders\": {k:?}");
            }
            // The Hawk dies before it deals damage, and 1 of 2 damage tramples over.
            assert_eq!(tramples(t, s, hawk, 1), 1);
            assert!(!block_offered(t, giant, s) && block_offered(t, hawk, s));
            assert!(!t.on_battlefield(hawk));
            assert_eq!((damage(t, s), lives(t)), (0, vec![22, 19]));
            wears_off(t, s, (2, 4), (2, 4), &all);
            combat_n(t, P1, 0);
        }),
    ]);
}
