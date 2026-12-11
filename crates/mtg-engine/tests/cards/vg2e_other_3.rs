//! verified-gap-2 (chunk E): activated abilities with combat restrictions and requirements —
//! can't be blocked (except by, or by, some creatures), can't block, can't attack, must
//! attack or block, goad — and shroud, phasing out. Each row checks the restriction applies
//! to the target and not to other creatures (CR 508.1c-d, 509.1b-c), that it ends with the
//! turn, the decoys of each target restriction and each cost and activation restriction.

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Asserts none of `blockers` can block `a` (attacking).
fn unblockable_by(t: &mut TestGame, a: ObjectId, blockers: &[ObjectId]) {
    assert!(t.g.is_attacking(a), "{} attacking", t.obj_now(a).chars.name);
    for b in blockers {
        assert!(
            !can_block(t, *b, a),
            "{} can't block {}",
            t.obj_now(*b).chars.name,
            t.obj_now(a).chars.name
        );
    }
}

/// Asserts each of `blockers` can block `a`.
fn blockable_by(t: &mut TestGame, a: ObjectId, blockers: &[ObjectId]) {
    for b in blockers {
        assert!(
            can_block(t, *b, a),
            "{} can block {}",
            t.obj_now(*b).chars.name,
            t.obj_now(a).chars.name
        );
    }
}

#[test]
fn vg2e_cant_be_blocked() {
    cr!("602.2", "509.1b", "115.1c", "514.2", "506.8a", "506.8g", "107.4e", "107.4f");
    let rows: &[Row] = &[
        ("Zhuge Jin, Wu Strategist", || {
            // "{T}: Target creature can't be blocked this turn. Activate only during your
            // turn, before attackers are declared." Refused on P1's turn and once attackers
            // are declared; in the beginning of combat step it works.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zhuge Jin, Wu Strategist");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P0, "Mind Stone");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "can't be blocked", &[ob(b)]),
                "P1's turn"
            );
            t.set_step(P0, Step::BeginningOfCombat);
            act(&mut t, P0, s, "can't be blocked", &[ob(b)]).unwrap();
            offers(&t, P0, &[b, x, s], &[stone]);
            t.resolve_all();
            attacking(&mut t, &[b]);
            unblockable_by(&mut t, b, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[b]);
            blockable_by(&mut t, b, &[x]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zhuge Jin, Wu Strategist");
            let b = t.battlefield(P0, "Grizzly Bears");
            attacking(&mut t, &[b]);
            assert!(
                refused(&mut t, P0, s, "can't be blocked", &[ob(b)]),
                "attackers declared"
            );
        }),
        ("Joven's Tools", || {
            // "{4}, {T}: Target creature can't be blocked this turn except by Walls."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Joven's Tools");
            pay(&mut t, P0, "4");
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            let wall = t.battlefield(P1, "Wall of Stone");
            let x = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "except by walls", &[ob(b)]).unwrap();
            offers(&t, P0, &[b, x], &[stone]);
            t.resolve_all();
            attacking(&mut t, &[b, other]);
            unblockable_by(&mut t, b, &[x]);
            blockable_by(&mut t, b, &[wall]);
            blockable_by(&mut t, other, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[b]);
            blockable_by(&mut t, b, &[x]);
        }),
        ("Tower of Coireall", || {
            // "{T}: Target creature can't be blocked by Walls this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tower of Coireall");
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            let wall = t.battlefield(P1, "Wall of Stone");
            let x = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "by walls", &[ob(b)]).unwrap();
            offers(&t, P0, &[b, x], &[s]);
            t.resolve_all();
            attacking(&mut t, &[b, other]);
            unblockable_by(&mut t, b, &[wall]);
            blockable_by(&mut t, b, &[x]);
            blockable_by(&mut t, other, &[wall]);
            p0_next_main(&mut t);
            attacking(&mut t, &[b]);
            blockable_by(&mut t, b, &[wall]);
        }),
        ("Runed Arch", || {
            // "{X}, {T}, Sacrifice this artifact: X target creatures with power 2 or less
            // can't be blocked this turn." X = 2; a 3-power creature isn't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Runed Arch");
            pay(&mut t, P0, "2");
            let b1 = t.battlefield(P0, "Grizzly Bears");
            let b2 = t.battlefield(P0, "Savannah Lions");
            let big = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Craw Wurm");
            x_is(&mut t, P0, 2);
            t.answer_targets(P0, &[ob(b1), ob(b2)]);
            act_nth(&mut t, P0, s, "can't be blocked", 0, &[]).unwrap();
            let (c, min, max) = target_asks(&t, P0).pop().unwrap();
            assert!(c.contains(&ob(b1)) && c.contains(&ob(b2)) && !c.contains(&ob(big)));
            assert_eq!((min, max), (2, 2), "X targets");
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Runed Arch"), "sacrificed");
            attacking(&mut t, &[b1, b2, big]);
            unblockable_by(&mut t, b1, &[x]);
            unblockable_by(&mut t, b2, &[x]);
            blockable_by(&mut t, big, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[b1]);
            blockable_by(&mut t, b1, &[x]);
        }),
        ("Trespassing Souleater", || {
            // "{U/P}: This creature can't be blocked this turn." Paid with 2 life; at 1 life,
            // with {U} (and without an Island, it can't be paid).
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Trespassing Souleater");
            let x = t.battlefield(P1, "Hill Giant");
            run(&mut t, P0, s, "can't be blocked", &[]);
            assert_eq!(t.life(P0), 18, "2 life for {{U/P}}");
            attacking(&mut t, &[s]);
            unblockable_by(&mut t, s, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[s]);
            blockable_by(&mut t, s, &[x]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Trespassing Souleater");
            t.g.players[0].life = 1;
            assert!(
                refused(&mut t, P0, s, "can't be blocked", &[]),
                "no {{U}}, 1 life"
            );
            let i = t.lands(P0, "Island", 1);
            run(&mut t, P0, s, "can't be blocked", &[]);
            assert!(all_tapped(&t, &i), "{{U}} paid");
            assert_eq!(t.life(P0), 1);
        }),
        ("Minamo Sightbender", || {
            // "{X}, {T}: Target creature with power X or less can't be blocked this turn." X
            // = 2: power 2 offered, power 3 not.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Minamo Sightbender");
            pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            let big = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Craw Wurm");
            x_is(&mut t, P0, 2);
            act(&mut t, P0, s, "power x or less", &[ob(b)]).unwrap();
            offers(&t, P0, &[b, s], &[big, x]);
            t.resolve_all();
            attacking(&mut t, &[b]);
            unblockable_by(&mut t, b, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[b]);
            blockable_by(&mut t, b, &[x]);
        }),
        ("Deekah, Fractal Theorist", || {
            // "{3}{U}: Target creature token can't be blocked this turn." A nontoken creature
            // and a noncreature token (a Treasure) aren't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Deekah, Fractal Theorist");
            pay(&mut t, P0, "3U");
            let tok = token(&mut t, P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let tr = predef(&mut t, P0, "Treasure");
            act(&mut t, P0, s, "creature token", &[ob(tok)]).unwrap();
            offers(&t, P0, &[tok], &[b, s, x, tr]);
            t.resolve_all();
            attacking(&mut t, &[tok, b]);
            unblockable_by(&mut t, tok, &[x]);
            blockable_by(&mut t, b, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[tok]);
            blockable_by(&mut t, tok, &[x]);
        }),
        ("Cephalid Pathmage", || {
            // "{T}, Sacrifice this creature: Target creature can't be blocked this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cephalid Pathmage");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "target creature can't be blocked", &[ob(b)]).unwrap();
            offers(&t, P0, &[b, x], &[stone]);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Cephalid Pathmage"), "sacrificed");
            attacking(&mut t, &[b]);
            unblockable_by(&mut t, b, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[b]);
            blockable_by(&mut t, b, &[x]);
        }),
        ("Higure, the Still Wind", || {
            // "{2}: Target Ninja creature can't be blocked this turn." A non-Ninja isn't
            // offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Higure, the Still Wind");
            pay(&mut t, P0, "2");
            let n = t.battlefield(P0, "Ninja of the Deep Hours");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "ninja creature", &[ob(n)]).unwrap();
            offers(&t, P0, &[n, s], &[b, x]);
            t.resolve_all();
            attacking(&mut t, &[n]);
            unblockable_by(&mut t, n, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[n]);
            blockable_by(&mut t, n, &[x]);
        }),
        ("Daughter of the Deep", || {
            // "{U}, {T}: Target Merfolk can't be blocked this turn." A non-Merfolk isn't
            // offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Daughter of the Deep");
            pay(&mut t, P0, "U");
            let m = t.battlefield(P0, "Coral Merfolk");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "target merfolk", &[ob(m)]).unwrap();
            offers(&t, P0, &[m, s], &[b, x]);
            t.resolve_all();
            attacking(&mut t, &[m]);
            unblockable_by(&mut t, m, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[m]);
            blockable_by(&mut t, m, &[x]);
        }),
        ("Eardrum Rattler", || {
            // "{1}, {T}: Another target creature you control with power 2 or less can't be
            // blocked this turn." Not itself, not power 3, not P1's.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Eardrum Rattler");
            pay(&mut t, P0, "1");
            let b = t.battlefield(P0, "Grizzly Bears");
            let big = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Savannah Lions");
            let x = t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "power 2 or less", &[ob(b)]).unwrap();
            offers(&t, P0, &[b], &[s, big, theirs, x]);
            t.resolve_all();
            attacking(&mut t, &[b]);
            unblockable_by(&mut t, b, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[b]);
            blockable_by(&mut t, b, &[x]);
        }),
        ("Giant Koi", || {
            // "Waterbend {3}: This creature can't be blocked this turn." Paid with two
            // Wastes and a creature tapped.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Giant Koi");
            let l = pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            choose(&mut t, P0, &[b]);
            run(&mut t, P0, s, "can't be blocked", &[]);
            assert!(all_tapped(&t, &l) && is_tapped(&t, b), "paid");
            attacking(&mut t, &[s]);
            unblockable_by(&mut t, s, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[s]);
            blockable_by(&mut t, s, &[x]);
        }),
        ("Shrewd Hatchling", || {
            // "{U/R}: Target creature can't block this creature this turn." That creature
            // can still block another attacker; another creature can block the Hatchling.
            // Red or blue pays.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shrewd Hatchling");
            pay(&mut t, P0, "R");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Craw Wurm");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "can't block", &[ob(x)]).unwrap();
            offers(&t, P0, &[x, y, b], &[stone]);
            t.resolve_all();
            attacking(&mut t, &[s, b]);
            unblockable_by(&mut t, s, &[x]);
            blockable_by(&mut t, s, &[y]);
            blockable_by(&mut t, b, &[x]);
            p0_next_main(&mut t);
            attacking(&mut t, &[s]);
            blockable_by(&mut t, s, &[x]);
            // Blue pays the hybrid too; green can't.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shrewd Hatchling");
            let f = pay(&mut t, P0, "G");
            let x = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "can't block", &[ob(x)]),
                "green can't pay"
            );
            let u = pay(&mut t, P0, "U");
            run(&mut t, P0, s, "can't block", &[ob(x)]);
            assert!(all_tapped(&t, &u) && !all_tapped(&t, &f), "blue paid");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_cant_block_or_attack() {
    cr!("602.2", "508.1c", "509.1b", "115.1c", "514.2");
    let rows: &[Row] = &[
        ("Thundersong Trumpeter", || {
            // "{T}: Target creature can't attack or block this turn." Each half; another
            // creature is unaffected.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thundersong Trumpeter");
            let a = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Craw Wurm");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "can't attack or block", &[ob(x)]).unwrap();
            offers(&t, P0, &[x, a], &[stone]);
            t.resolve_all();
            attacking(&mut t, &[a]);
            unblockable_by(&mut t, a, &[x]);
            blockable_by(&mut t, a, &[y]);
            p0_next_main(&mut t);
            attacking(&mut t, &[a]);
            blockable_by(&mut t, a, &[x]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thundersong Trumpeter");
            let a = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            run(&mut t, P0, s, "can't attack or block", &[ob(a)]);
            assert!(!t.g.can_attack(a), "can't attack");
            assert!(t.g.can_attack(other));
            p0_next_main(&mut t);
            assert!(t.g.can_attack(a), "this turn only");
        }),
        ("Sandstorm Eidolon", || {
            // "{R}, Sacrifice this creature: Target creature can't block this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sandstorm Eidolon");
            pay(&mut t, P0, "R");
            let a = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Craw Wurm");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "can't block", &[ob(x)]).unwrap();
            offers(&t, P0, &[x, a], &[stone]);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Sandstorm Eidolon"), "sacrificed");
            attacking(&mut t, &[a]);
            unblockable_by(&mut t, a, &[x]);
            blockable_by(&mut t, a, &[y]);
            p0_next_main(&mut t);
            attacking(&mut t, &[a]);
            blockable_by(&mut t, a, &[x]);
        }),
        ("Panic Spellbomb", || {
            // "{T}, Sacrifice this artifact: Target creature can't block this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Panic Spellbomb");
            let a = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Craw Wurm");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "can't block", &[ob(x)]).unwrap();
            offers(&t, P0, &[x, a], &[stone]);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Panic Spellbomb"), "sacrificed");
            attacking(&mut t, &[a]);
            unblockable_by(&mut t, a, &[x]);
            blockable_by(&mut t, a, &[y]);
            p0_next_main(&mut t);
            attacking(&mut t, &[a]);
            blockable_by(&mut t, a, &[x]);
        }),
        ("Sandstorm Verge", || {
            // "{3}, {T}: Target creature can't block this turn. Activate only as a sorcery."
            // Refused on P1's turn and in combat.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sandstorm Verge");
            pay(&mut t, P0, "3");
            let a = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Craw Wurm");
            t.set_step(P1, Step::PrecombatMain);
            assert!(refused(&mut t, P0, s, "can't block", &[ob(x)]), "P1's turn");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(refused(&mut t, P0, s, "can't block", &[ob(x)]), "in combat");
            t.set_step(P0, Step::PrecombatMain);
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "can't block", &[ob(x)]).unwrap();
            offers(&t, P0, &[x, y, a], &[stone]);
            t.resolve_all();
            attacking(&mut t, &[a]);
            unblockable_by(&mut t, a, &[x]);
            blockable_by(&mut t, a, &[y]);
            p0_next_main(&mut t);
            attacking(&mut t, &[a]);
            blockable_by(&mut t, a, &[x]);
        }),
        ("Martyred Rusalka", || {
            // "{W}, Sacrifice a creature: Target creature can't attack this turn." On P1's
            // turn, P1's creature can't attack; the noncreature can't be sacrificed.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Martyred Rusalka");
            pay(&mut t, P0, "W");
            let fodder = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Craw Wurm");
            t.set_step(P1, Step::PrecombatMain);
            choose(&mut t, P0, &[fodder]);
            act(&mut t, P0, s, "can't attack", &[ob(x)]).unwrap();
            offers(&t, P0, &[x, y], &[stone]);
            t.resolve_all();
            chose_among_moved(&t, fodder, &[fodder, s], &[stone, x]);
            assert!(!t.g.can_attack(x), "can't attack");
            assert!(t.g.can_attack(y), "another can");
            next_turn(&mut t);
            assert!(t.g.can_attack(x), "this turn only");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_combat_requirements_and_goad() {
    cr!("602.2", "508.1d", "509.1c", "701.15a", "115.1c");
    let rows: &[Row] = &[
        ("Mortipede", || {
            // "{2}{G}: All creatures able to block this creature this turn do so." P1's two
            // untapped creatures block it (the declaring player chose no blocks); a tapped
            // one can't.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mortipede");
            pay(&mut t, P0, "2G");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Grizzly Bears");
            let z = t.battlefield(P1, "Craw Wurm");
            tap1(&mut t, z);
            run(&mut t, P0, s, "able to block", &[]);
            declare(&mut t, &[(s, pl(P1))]);
            t.advance_to(P0, Step::DeclareBlockers);
            let bl = t.g.blockers();
            assert!(bl.contains(&x) && bl.contains(&y), "both block");
            assert!(!bl.contains(&z), "the tapped one can't");
            // Activated on one turn, it doesn't apply to the next turn's combat.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mortipede");
            pay(&mut t, P0, "2G");
            t.battlefield(P1, "Hill Giant");
            run(&mut t, P0, s, "able to block", &[]);
            p0_next_main(&mut t);
            declare(&mut t, &[(s, pl(P1))]);
            t.advance_to(P0, Step::DeclareBlockers);
            assert!(t.g.is_attacking(s));
            assert!(t.g.blockers().is_empty(), "this turn only");
        }),
        ("Nettling Curse", || {
            // "{1}{R}: Enchanted creature attacks this turn if able." On P1's turn, P1's
            // enchanted creature attacks (P1 declared none); another doesn't.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nettling Curse");
            pay(&mut t, P0, "1R");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Grizzly Bears");
            attach(&mut t, s, x);
            t.set_step(P1, Step::PrecombatMain);
            run(&mut t, P0, s, "attacks this turn if able", &[]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(t.g.is_attacking(x), "it attacks");
            assert!(!t.g.is_attacking(y));
            next_turn(&mut t);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(!t.g.is_attacking(x), "this turn only");
        }),
        ("Glóin, Dwarf Emissary", || {
            // "{T}, Sacrifice a Treasure: Goad target creature." A Food can't be sacrificed.
            // P1's goaded creature attacks P0 on P1's turn; it stays goaded until P0's next
            // turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Glóin, Dwarf Emissary");
            let food = predef(&mut t, P0, "Food");
            let x = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "goad", &[ob(x)]),
                "a Food isn't a Treasure"
            );
            let tr = predef(&mut t, P0, "Treasure");
            act(&mut t, P0, s, "goad", &[ob(x)]).unwrap();
            offers(&t, P0, &[x, s], &[stone]);
            t.resolve_all();
            token_gone(&t, tr);
            assert!(t.on_battlefield(food));
            assert_eq!(t.obj_now(x).goaded_by, vec![P0]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert_eq!(
                t.g.combat.as_ref().and_then(|c| c.attack_target(x)),
                Some(pl(P0)),
                "goaded: it attacks"
            );
            t.advance_to(P0, Step::Upkeep);
            assert!(t.obj_now(x).goaded_by.is_empty(), "until P0's next turn");
        }),
        ("Laser Screwdriver", || {
            // "{3}, {T}: Goad target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Laser Screwdriver");
            pay(&mut t, P0, "3");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "goad", &[ob(x)]).unwrap();
            offers(&t, P0, &[x, y], &[stone, s]);
            t.resolve_all();
            assert_eq!(t.obj_now(x).goaded_by, vec![P0]);
            assert!(t.obj_now(y).goaded_by.is_empty());
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(t.g.is_attacking(x), "goaded: it attacks");
            assert!(!t.g.is_attacking(y));
            t.advance_to(P0, Step::Upkeep);
            assert!(t.obj_now(x).goaded_by.is_empty(), "until P0's next turn");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_shroud_and_phasing() {
    cr!("602.2", "702.18a", "702.26a", "702.26b", "115.1c");
    let rows: &[Row] = &[
        ("Hisoka's Guard", || {
            // "{1}{U}, {T}: Target creature you control other than this creature has shroud
            // for as long as this creature remains tapped." Not itself, not P1's creature, not
            // P0's noncreature; the shroud ends when the Guard untaps.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hisoka's Guard");
            pay(&mut t, P0, "1U");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "has shroud", &[ob(b)]).unwrap();
            offers(&t, P0, &[b], &[s, theirs, stone]);
            t.resolve_all();
            assert!(t.obj_now(b).has_keyword(K::Shroud), "shroud");
            next_turn(&mut t);
            assert!(
                t.obj_now(b).has_keyword(K::Shroud),
                "while the Guard stays tapped"
            );
            t.g.untap(s);
            t.g.recompute();
            assert!(!t.obj_now(b).has_keyword(K::Shroud), "the Guard untapped");
        }),
        ("Vodalian Illusionist", || {
            // "{U}{U}, {T}: Target creature phases out." It phases in as P1 untaps.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vodalian Illusionist");
            pay(&mut t, P0, "UU");
            let x = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "phases out", &[ob(x)]).unwrap();
            offers(&t, P0, &[x, s], &[stone]);
            t.resolve_all();
            assert!(t.obj_now(x).phased_out, "phased out");
            assert!(!t.obj_now(stone).phased_out);
            next_turn(&mut t);
            assert!(!t.obj_now(x).phased_out, "phased in during P1's untap step");
        }),
        ("Haystack", || {
            // "{2}, {T}: Target creature you control phases out." P1's creature isn't
            // offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Haystack");
            pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "phases out", &[ob(b)]).unwrap();
            offers(&t, P0, &[b], &[theirs, s]);
            t.resolve_all();
            assert!(t.obj_now(b).phased_out, "phased out");
            next_turn(&mut t);
            assert!(t.obj_now(b).phased_out, "still out on P1's turn");
            t.advance_to(P0, Step::Upkeep);
            assert!(!t.obj_now(b).phased_out, "phased in during P0's untap step");
        }),
        ("Frenetic Efreet", || {
            // "{0}: Flip a coin. If you win the flip, this creature phases out. If you lose
            // the flip, sacrifice this creature."
            for win in [true, false] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Frenetic Efreet");
                coin(&mut t, win);
                run(&mut t, P0, s, "flip a coin", &[]);
                if win {
                    assert!(t.obj_now(s).phased_out, "won: phased out");
                    assert!(t.on_battlefield(s));
                    next_turn(&mut t);
                    assert!(t.obj_now(s).phased_out, "still out on P1's turn");
                    t.advance_to(P0, Step::Upkeep);
                    assert!(!t.obj_now(s).phased_out, "phased in during P0's untap step");
                } else {
                    assert!(t.in_graveyard(P0, "Frenetic Efreet"), "lost: sacrificed");
                }
            }
        }),
    ];
    run_rows(rows);
}
