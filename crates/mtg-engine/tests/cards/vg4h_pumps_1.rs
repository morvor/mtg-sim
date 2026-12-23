//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that change power
//! and toughness until end of turn, at the beginning of combat, at the beginning of an
//! upkeep and as chapter abilities, each alone keeping a round-trip card from being
//! verified. Each case checks exactly which creatures are affected or offered as targets,
//! whose turns trigger it, the near misses of its conditions, and the end of the effect.

use super::vg4h_common::*;

#[test]
fn combat_begins_and_a_target_gets_bigger() {
    cr!("603.2b", "603.3d", "115.1d", "611.2a", "514.2", "613.4c");
    cases(&[
        // "Grand Strategist — At the beginning of combat on your turn, another target
        // artifact creature you control gets +2/+2 and gains menace until end of turn."
        ("Imotekh the Stormlord", |t, n| {
            cr!("702.111b");
            t.battlefield(P0, n);
            let m = t.battlefield(P0, "Memnite");
            let thopter = t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Memnite");
            let giant = t.battlefield(P1, "Hill Giant");
            let wurm = t.battlefield(P1, "Craw Wurm");
            aim(t, m);
            combat_n(t, P0, 1);
            only_targets(t, &[m, thopter]);
            assert_eq!(t.pt(thopter), (0, 2));
            assert!(!could_block(t, m, giant), "one blocker isn't enough");
            assert_eq!(lives(t), [20, 17]);
            wears_off(t, m, (3, 3), (1, 1), &[K::Menace]);
            combat_n(t, P1, 0);
            // Two creatures can block it.
            next_main(t, P0);
            aim(t, m);
            combat_n(t, P0, 1);
            attack_as(t, &[(m, pl(P1))], 0);
            block_n(t, &[(giant, m), (wurm, m)], 0);
        }),
        // "At the beginning of combat on your turn, another target creature you control gets
        // +1/+0 and gains haste until end of turn."
        ("Living Lightning, Charged Up", |t, n| {
            cr!("702.10b", "302.6");
            t.battlefield(P0, n);
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let g = t.battlefield_sick(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            aim(t, b);
            trigger_at(t, P0, COMBAT, 1);
            only_targets(t, &[b, g]);
            assert!(!legal_attack(t, &[(b, pl(P1))]), "summoning sick");
            t.resolve_all();
            assert_eq!(pts(t, [b, g]), [(3, 2), (3, 3)]);
            assert!(
                !legal_attack(t, &[(g, pl(P1))]),
                "only the target has haste"
            );
            swing(t, P1, &[b]);
            assert_eq!(lives(t), [20, 17]);
            wears_off(t, b, (3, 2), (2, 2), &[K::Haste]);
            combat_n(t, P1, 0);
        }),
        // "At the beginning of combat on your turn, another target creature you control gets
        // +X/+0 until end of turn, where X is War Machine's power."
        ("War Machine, Legacy of Iron", |t, n| {
            cr!("107.1b", "608.2h");
            // A 1/3, a 2/4 with a counter as the ability triggers and a 4/6 as it resolves.
            let w = t.battlefield(P0, n);
            with_p1p1_on(t, w, 1);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            aim(t, b);
            trigger_at(t, P0, COMBAT, 1);
            only_targets(t, &[b, g]);
            with_p1p1_on(t, w, 2);
            t.resolve_all();
            assert_eq!(pts(t, [b, w, g]), [(6, 2), (4, 6), (3, 3)]);
            // X was determined as the ability resolved.
            with_p1p1_on(t, w, 1);
            assert_eq!(t.pt(w), (5, 7));
            wears_off(t, b, (6, 2), (2, 2), &[]);
            combat_n(t, P1, 0);
            // X is 0 when his power is -1.
            t.g.add_counters(obj(w), "-1/-1", 6, None);
            aim(t, b);
            combat_n(t, P0, 1);
            assert_eq!(pts(t, [w, b]), [(-1, 1), (2, 2)]);
        }),
        // "At the beginning of combat on your turn, choose one — • Target creature you control
        // gets +2/+0 until end of turn. • Target creature you control gains menace and haste
        // until end of turn."
        ("Ferocification", |t, n| {
            cr!("700.2b", "702.10b", "702.111b");
            t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Hill Giant");
            combat_n(t, P0, 0);
            assert_eq!(aimed(t), 0, "no creature of yours to target");
            next_main(t, P0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            mode(t, 0);
            aim(t, b);
            combat_n(t, P0, 1);
            assert_eq!(mode_choices(t).last(), Some(&vec![0, 1]));
            only_targets(t, &[b, g]);
            assert!(!kw(t, b, K::Menace) && !kw(t, b, K::Haste));
            assert_eq!(t.pt(g), (3, 3));
            wears_off(t, b, (4, 2), (2, 2), &[]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            let s = t.battlefield_sick(P0, "Grizzly Bears");
            mode(t, 1);
            aim(t, s);
            combat_n(t, P0, 1);
            only_targets(t, &[b, g, s]);
            assert!(!could_block(t, s, theirs), "menace");
            assert_eq!(lives(t), [20, 18], "it attacked with haste, as a 2/2");
            wears_off(t, s, (2, 2), (2, 2), &[K::Menace, K::Haste]);
        }),
        // "At the beginning of combat on your turn, target artifact creature you control gets
        // +2/+2 and gains indestructible until end of turn."
        ("Aethershield Artificer", |t, n| {
            cr!("702.12b");
            t.battlefield(P0, n);
            let m = t.battlefield(P0, "Memnite");
            let o = t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Memnite");
            aim(t, m);
            combat_n(t, P0, 1);
            only_targets(t, &[m, o]);
            assert_eq!(t.pt(o), (0, 2));
            t.g.destroy(m, None);
            t.settle();
            assert!(t.on_battlefield(m), "indestructible");
            wears_off(t, m, (3, 3), (1, 1), &[K::Indestructible]);
            dying(t, m, 0);
            combat_n(t, P1, 0);
        }),
        // "When Baxter Stockman enters, create a 1/1 colorless Robot artifact creature token."
        // "At the beginning of combat on your turn, target artifact creature you control gets
        // +3/+0 and gains first strike and vigilance until end of turn."
        ("Baxter Stockman", |t, n| {
            cr!("702.7b", "702.20b");
            enters(t, P0, n, 1);
            let robot = assert_tokens(t, P0, 1, "Robot", Some((1, 1)), &[], CardType::Artifact)[0];
            assert!(t.obj(robot).is_creature());
            let m = t.battlefield(P0, "Memnite");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Memnite");
            let giant = t.battlefield(P1, "Hill Giant");
            aim(t, m);
            combat_n(t, P0, 1);
            only_targets(t, &[m, robot]);
            assert_eq!(t.pt(robot), (1, 1));
            combat(t, &[(m, pl(P1))], &[(giant, m)]);
            assert!(
                !t.on_battlefield(giant) && t.on_battlefield(m),
                "first strike"
            );
            assert!(!tapped(t, m), "vigilance");
            wears_off(t, m, (4, 1), (1, 1), &[K::FirstStrike, K::Vigilance]);
            combat_n(t, P1, 0);
        }),
        // "At the beginning of combat on your turn, target creature token you control gets
        // +1/+1 until end of turn and can't be blocked this turn."
        ("Temmet, Vizier of Naktamun", |t, n| {
            cr!("509.1b", "111.1");
            t.battlefield(P0, n);
            let s = soldiers(t, P0);
            cast_resolve(t, P0, "Strike It Rich", &[]);
            t.battlefield(P0, "Grizzly Bears");
            soldiers(t, P1);
            let giant = t.battlefield(P1, "Hill Giant");
            aim(t, s[0]);
            combat_n(t, P0, 1);
            only_targets(t, &s);
            wear_off(
                t,
                &[(s[0], (2, 2), (1, 1), &[]), (s[1], (1, 1), (1, 1), &[])],
            );
            combat_n(t, P1, 0);
            next_main(t, P0);
            aim(t, s[0]);
            combat_n(t, P0, 1);
            assert!(!could_block(t, s[0], giant), "it can't be blocked");
            assert_eq!(lives(t), [20, 18]);
            // This turn only, and only the target.
            next_main(t, P0);
            aim(t, s[1]);
            combat_n(t, P0, 1);
            assert!(could_block(t, s[0], giant));
        }),
        // "At the beginning of combat on your turn, target creature you control gets +1/+1
        // until end of turn. If that creature has toxic, instead it gets +2/+2 until end of
        // turn."
        ("Porcelain Zealot", |t, n| {
            cr!("608.2c");
            let z = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let toxic = t.battlefield(P0, "Branchblight Stalker");
            t.battlefield(P1, "Branchblight Stalker");
            t.battlefield(P0, "Sol Ring");
            aim(t, b);
            combat_n(t, P0, 1);
            only_targets(t, &[z, b, toxic]);
            assert_eq!(pts(t, [z, toxic]), [(2, 3), (3, 1)]);
            wears_off(t, b, (3, 3), (2, 2), &[]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            aim(t, toxic);
            combat_n(t, P0, 1);
            assert_eq!(t.pt(b), (2, 2));
            wears_off(t, toxic, (5, 3), (3, 1), &[]);
        }),
        // "At the beginning of combat on your turn, up to one target creature gets +2/+0 and
        // gains firebending 2 until end of turn."
        ("Fire Nation Turret", |t, n| {
            cr!("115.6", "702.189a");
            ruling!(
                "Fire Nation Turret",
                "Mana from firebending abilities isn't lost until you leave combat and go to your second main phase."
            );
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            aim(t, b);
            combat_n(t, P0, 1);
            only_targets_of(t, (0, 1), &[b, theirs]);
            ruling!(
                "Fire Nation Turret",
                "Firebending abilities aren't mana abilities. They use the stack and can be responded to."
            );
            let red = |t: &TestGame| t.g.player(P0).mana_pool.count(ManaType::R);
            attack_as(t, &[(b, pl(P1))], 1);
            assert_eq!(red(t), 0);
            t.resolve_all();
            assert_eq!(red(t), 2, "firebending 2");
            t.advance_to(P0, Step::CombatDamage);
            assert_eq!((red(t), lives(t)), (2, vec![20, 16]));
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(red(t), 0);
            wears_off(t, b, (4, 2), (2, 2), &[K::Firebending]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            t.answer_targets(P0, &[]);
            combat_n(t, P0, 1);
            assert_eq!(aimed(t), 2);
            assert_eq!(pts(t, [b, theirs]), [(2, 2), (3, 3)], "no target");
            next_main(t, P0);
            aim(t, theirs);
            combat_n(t, P0, 1);
            assert_eq!(pts(t, [b, theirs]), [(2, 2), (5, 3)]);
        }),
    ]);
}

#[test]
fn combat_begins_and_you_may() {
    cr!("603.2b", "603.5", "611.2a", "514.2");
    cases(&[
        // "At the beginning of combat on your turn, you may clash with an opponent. If you
        // win, this creature gets +2/+0 and loses defender until end of turn."
        ("Sentry Oak", |t, n| {
            cr!("701.30a", "701.30d", "702.3b");
            ruling!(
                "Sentry Oak",
                "Specifically, this ability triggers when the beginning of combat step starts during your turn."
            );
            let o = t.battlefield(P0, n);
            // Declined.
            t.library_top(P0, "Craw Wurm");
            let theirs = t.library_top(P1, "Grizzly Bears");
            t.answer_yes(P0, false);
            combat_n(t, P0, 1);
            assert_eq!((asked_yes(t, P0), asked_yes(t, P1)), (1, 0));
            assert_eq!(t.pt(o), (3, 5));
            assert!(!legal_attack(t, &[(o, pl(P1))]), "defender");
            assert!(!revealed(t, theirs));
            combat_n(t, P1, 0);
            next_main(t, P0);
            // Won, each player keeping their card on top.
            let mine = t.library_top(P0, "Craw Wurm");
            let theirs = t.library_top(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_yes(P0, false);
            t.answer_yes(P1, false);
            combat_n(t, P0, 1);
            assert!(revealed(t, mine) && revealed(t, theirs));
            assert!(!kw(t, o, K::Defender));
            swing(t, P1, &[o]);
            assert_eq!(lives(t), [20, 15]);
            wears_off(t, o, (5, 5), (3, 5), &[]);
            assert!(kw(t, o, K::Defender), "until end of turn");
            next_main(t, P0);
            // Clashed without winning: the same mana value.
            let mine = t.library_top(P0, "Runeclaw Bear");
            t.library_top(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_yes(P0, false);
            t.answer_yes(P1, false);
            combat_n(t, P0, 1);
            assert!(revealed(t, mine));
            assert_eq!(t.pt(o), (3, 5));
            assert!(kw(t, o, K::Defender));
            // With one opponent, whom P0 chooses.
            let mut t = TestGame::new(3);
            let o = t.battlefield(P0, n);
            t.library_top(P0, "Hill Giant");
            let p1s = t.library_top(P1, "Craw Wurm");
            let p2s = t.library_top(P2, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[pl(P2)]);
            combat_n(&mut t, P0, 1);
            assert!(exactly(&last_offered(&t), &[pl(P1), pl(P2)]));
            assert!(!revealed(&t, p1s) && revealed(&t, p2s));
            assert_eq!(t.pt(o), (5, 5));
        }),
        // "At the beginning of combat on your turn, you may have target creature you control
        // get +2/+0 and gain haste until end of turn. If you do, sacrifice it at the beginning
        // of the next end step."
        ("Hazoret's Favor", |t, n| {
            cr!("603.7b", "603.7c", "702.10b", "701.21a");
            t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            aim(t, b);
            t.answer_yes(P0, false);
            combat_n(t, P0, 1);
            only_targets(t, &[b, g]);
            assert_eq!((asked_yes(t, P0), t.pt(b)), (1, (2, 2)));
            assert!(!kw(t, b, K::Haste));
            trigger_at(t, P0, Step::End, 0);
            combat_n(t, P1, 0);
            next_main(t, P0);
            let s = t.battlefield_sick(P0, "Grizzly Bears");
            aim(t, s);
            t.answer_yes(P0, true);
            combat_n(t, P0, 1);
            assert!(kw(t, s, K::Haste) && !kw(t, b, K::Haste));
            swing(t, P1, &[s]);
            assert_eq!((t.pt(s), lives(t)), ((4, 2), vec![20, 16]));
            trigger_at(t, P0, Step::End, 1);
            assert!(t.on_battlefield(s));
            t.resolve_all();
            assert_eq!(t.zone(s), Zone::Graveyard(P0), "sacrificed");
            assert!(t.on_battlefield(b) && t.on_battlefield(g));
            // Under P1's control by then, it can't be sacrificed; the rest is over next turn.
            next_main(t, P0);
            aim(t, g);
            t.answer_yes(P0, true);
            combat_n(t, P0, 1);
            give(t, g, P1);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            assert!(t.on_battlefield(g));
            wears_off(t, g, (5, 3), (3, 3), &[K::Haste]);
        }),
        // "At the beginning of combat on your turn, you may pay {E}. If you do, another target
        // creature you control gets +1/+0 and gains haste until end of turn."
        ("Conduit Goblin", |t, n| {
            cr!("107.14", "118.12", "608.2b", "702.10b");
            // "When this creature enters, you get {E}{E}."
            let c = enters(t, P0, n, 1);
            assert_eq!((energy(t, P0), energy(t, P1)), (2, 0));
            tempt_p1(t);
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let ox = t.battlefield(P0, "Pillarfield Ox");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            aim(t, b);
            t.answer_yes(P0, true);
            combat_n(t, P0, 1);
            only_targets(t, &[b, ox]);
            assert_eq!(energy(t, P0), 1);
            assert_eq!(pts(t, [c, ox]), [(2, 2), (2, 4)]);
            swing(t, P1, &[b]);
            assert_eq!(lives(t), [20, 17], "a 3/2 with haste");
            wears_off(t, b, (3, 2), (2, 2), &[K::Haste]);
            combat_n(t, P1, 0);
            // Declined, able to pay.
            next_main(t, P0);
            aim(t, b);
            t.answer_yes(P0, false);
            combat_n(t, P0, 1);
            assert_eq!(asked_yes(t, P0), 2);
            assert_eq!((energy(t, P0), t.pt(b)), (1, (2, 2)));
            // The target is gone: nothing to pay for.
            ruling!(
                "Conduit Goblin",
                "each permanent that it targets has become an illegal target, the spell or ability won't resolve. You can't pay any {E} even if you want to."
            );
            next_main(t, P0);
            aim(t, b);
            t.answer_yes(P0, true);
            trigger_at(t, P0, COMBAT, 1);
            moves(t, b, Zone::Exile);
            assert_eq!((asked_yes(t, P0), energy(t, P0)), (2, 1));
            t.clear_answers();
            // The last energy counter, then none.
            next_main(t, P0);
            let g = t.battlefield(P0, "Hill Giant");
            aim(t, g);
            t.answer_yes(P0, true);
            combat_n(t, P0, 1);
            assert_eq!((energy(t, P0), t.pt(g)), (0, (4, 3)));
            next_main(t, P0);
            aim(t, g);
            t.answer_yes(P0, true);
            combat_n(t, P0, 1);
            assert_eq!((energy(t, P0), t.pt(g)), (0, (3, 3)), "it can't be paid");
            p1_unasked(t);
        }),
        // "At the beginning of combat on your turn, you may pay {E}{E}. When you do, choose one
        // — • This creature gains vigilance and lifelink until end of turn. • Other creatures
        // you control get +1/+1 until end of turn."
        ("Voltstorm Angel", |t, n| {
            cr!("107.14", "603.12", "700.2b", "702.15b", "702.20b", "611.2c");
            // "When this creature enters, you get {E}{E}{E}."
            next_main(t, P1);
            let a = enters(t, P0, n, 1);
            assert_eq!((energy(t, P0), energy(t, P1)), (3, 0));
            let b = enters(t, P0, "Grizzly Bears", 0);
            tempt_p1(t);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            next_main(t, P0);
            t.answer_yes(P0, true);
            trigger_at(t, P0, COMBAT, 1);
            assert!(mode_choices(t).is_empty(), "no mode before paying");
            mode(t, 0);
            t.resolve();
            assert_eq!((energy(t, P0), t.stack_len()), (1, 1), "when you do");
            assert_eq!(mode_choices(t), [[0, 1]]);
            assert!(!kw(t, a, K::Lifelink));
            t.resolve_all();
            assert!(!kw(t, b, K::Lifelink) && !kw(t, b, K::Vigilance));
            swing(t, P1, &[a]);
            assert_eq!((lives(t), tapped(t, a)), (vec![24, 16], false));
            assert_eq!(t.pt(b), (2, 2));
            wears_off(t, a, (4, 4), (4, 4), &[K::Vigilance, K::Lifelink]);
            combat_n(t, P1, 0);
            // One {E} isn't enough.
            next_main(t, P0);
            t.answer_yes(P0, true);
            combat_n(t, P0, 1);
            t.clear_answers();
            assert_eq!((energy(t, P0), mode_choices(t).len()), (1, 1));
            // Declined, able to pay.
            t.g.add_counters(pl(P0), "energy", 2, None);
            next_main(t, P0);
            let q = asked_yes(t, P0);
            t.answer_yes(P0, false);
            combat_n(t, P0, 1);
            assert_eq!(asked_yes(t, P0), q + 1);
            assert_eq!((energy(t, P0), mode_choices(t).len()), (3, 1));
            next_main(t, P0);
            t.answer_yes(P0, true);
            mode(t, 1);
            let land = t.battlefield(P0, "Mishra's Factory");
            combat_n(t, P0, 1);
            assert_eq!(energy(t, P0), 1);
            wakes_unchanged(t, land);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pts(t, [a, theirs, late]), [(4, 4), (2, 2), (2, 2)]);
            assert!(!kw(t, a, K::Lifelink));
            wears_off(t, b, (3, 3), (2, 2), &[]);
            p1_unasked(t);
        }),
    ]);
}

#[test]
fn combat_begins_under_a_condition() {
    cr!("603.2b", "603.4", "611.2a", "514.2");
    cases(&[
        // "Celebration — At the beginning of combat on your turn, if two or more nonland
        // permanents entered the battlefield under your control this turn, target creature you
        // control gets +1/+1 until end of turn."
        ("Raging Battle Mouse", |t, n| {
            cr!("608.2i", "115.1d");
            let m = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            next_main(t, P0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Forest", 0);
            enters(t, P1, "Memnite", 0);
            combat_n(t, P0, 0);
            next_main(t, P1);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Bonesplitter", 0);
            combat_n(t, P1, 0);
            next_main(t, P0);
            combat_n(t, P0, 0);
            next_main(t, P0);
            ruling!("Raging Battle Mouse", "The permanents that entered the battlefield don't need to remain on the battlefield or under your control.");
            enters(t, P0, "Sol Ring", 0);
            let gone = enters(t, P0, "Memnite", 0);
            dying(t, gone, 0);
            aim(t, b);
            combat_n(t, P0, 1);
            only_targets(t, &[m, b]);
            assert_eq!(t.pt(m), (2, 1));
            wears_off(t, b, (3, 3), (2, 2), &[]);
            ruling!("Raging Battle Mouse", "They won't get more powerful if more than two permanents entered the battlefield under your control in a turn.");
            next_main(t, P0);
            for _ in 0..4 {
                enters(t, P0, "Sol Ring", 0);
            }
            aim(t, m);
            combat_n(t, P0, 1);
            assert_eq!(pts(t, [m, b]), [(3, 2), (2, 2)]);
        }),
        // "At the beginning of combat on your turn, if you control a creature with power 4 or
        // greater, this creature gets +1/+0 until end of turn and can attack this turn as
        // though it didn't have defender."
        ("Territorial Witchstalker", |t, n| {
            cr!("702.3b");
            let w = t.battlefield(P0, n);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Craw Wurm");
            // An 8/6, but not a creature.
            t.battlefield(P0, "Aradara Express");
            let wall = t.battlefield(P0, "Wall of Stone");
            combat_n(t, P0, 0);
            assert!(!legal_attack(t, &[(w, pl(P1))]));
            next_main(t, P0);
            let four = t.battlefield(P0, "Air Elemental");
            combat_n(t, P0, 1);
            assert_eq!(pts(t, [w, four]), [(3, 3), (4, 4)]);
            assert!(kw(t, w, K::Defender), "as though it didn't have defender");
            assert!(legal_attack(t, &[(w, pl(P1))]) && !legal_attack(t, &[(wall, pl(P1))]));
            swing(t, P1, &[w]);
            assert_eq!(lives(t), [20, 17]);
            wears_off(t, w, (3, 3), (2, 3), &[]);
            combat_n(t, P1, 0);
            // The power-4 creature is gone when the ability resolves.
            next_main(t, P0);
            trigger_at(t, P0, COMBAT, 1);
            moves(t, four, Zone::Exile);
            assert_eq!(t.pt(w), (2, 3));
            assert!(!legal_attack(t, &[(w, pl(P1))]), "this turn only");
        }),
        // "At the beginning of combat on your turn, if you control a legendary Assassin, this
        // creature gets +1/+0 until end of turn and can't be blocked this turn."
        ("Brotherhood Spy", |t, n| {
            cr!("509.1b");
            // An Assassin that isn't legendary, a legendary Dog, and P1's legendary Assassin.
            let s = t.battlefield(P0, n);
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P1, "Black Widow, Natasha Romanoff");
            let ox = t.battlefield(P1, "Pillarfield Ox");
            combat_n(t, P0, 0);
            next_main(t, P0);
            let l = t.battlefield(P0, "Black Widow, Natasha Romanoff");
            combat_n(t, P0, 1);
            assert_eq!(pts(t, [s, l]), [(2, 3), (2, 2)]);
            assert_eq!(blockable(t, [s, l], ox), [false, true]);
            assert_eq!(lives(t), [20, 16]);
            wears_off(t, s, (2, 3), (1, 3), &[]);
            combat_n(t, P1, 0);
            next_main(t, P0);
            trigger_at(t, P0, COMBAT, 1);
            moves(t, l, Zone::Exile);
            assert_eq!(t.pt(s), (1, 3), "no longer controlled");
            assert!(could_block(t, s, ox), "that turn only");
        }),
        // "Coven — At the beginning of combat on your turn, if you control three or more
        // creatures with different powers, creatures you control get +1/+0 until end of turn."
        ("Dawnhart Wardens", |t, n| {
            cr!("611.2c");
            ruling!("Dawnhart Wardens", "For three creatures to have different powers from one another, each of their powers needs to be different.");
            // Powers 3, 2 and 3, and P1's 1.
            let w = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Memnite");
            // An 8/6, but not a creature.
            t.battlefield(P0, "Aradara Express");
            combat_n(t, P0, 0);
            next_main(t, P0);
            ruling!(
                "Dawnhart Wardens",
                "They do not, however, need to be the same set of creatures in both cases."
            );
            let m = t.battlefield(P0, "Memnite");
            let land = t.battlefield(P0, "Mishra's Factory");
            trigger_at(t, P0, COMBAT, 1);
            let wurm = t.battlefield(P0, "Craw Wurm");
            moves(t, m, Zone::Exile);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pts(t, [theirs, late]), [(1, 1), (2, 2)]);
            wakes_unchanged(t, land);
            wear_off(
                t,
                &[
                    (w, (4, 3), (3, 3), &[]),
                    (b, (3, 2), (2, 2), &[]),
                    (g, (4, 3), (3, 3), &[]),
                    (wurm, (7, 4), (6, 4), &[]),
                ],
            );
            combat_n(t, P1, 0);
            // Two different powers are left when it resolves.
            next_main(t, P0);
            trigger_at(t, P0, COMBAT, 1);
            moves(t, wurm, Zone::Exile);
            assert_eq!(pts(t, [w, b, g]), [(3, 3), (2, 2), (3, 3)]);
        }),
    ]);
}

#[test]
fn combat_begins_and_creatures_change() {
    cr!("603.2b", "611.2a", "611.2c", "514.2");
    cases(&[
        // "At the beginning of combat on your turn, creatures you control with toughness 4 or
        // greater get +2/+2 and gain vigilance until end of turn."
        ("Sight of the Scalelords", |t, n| {
            cr!("702.20b");
            t.battlefield(P0, n);
            let g = t.battlefield(P0, "Borderland Minotaur");
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let spider = t.battlefield(P0, "Leatherback Baloth");
            let theirs = t.battlefield(P1, "Pillarfield Ox");
            // An 8/6, but not a creature.
            let car = t.battlefield(P0, "Aradara Express");
            combat_n(t, P0, 1);
            assert!(!kw(t, car, K::Vigilance));
            assert_eq!(pts(t, [g, theirs]), [(4, 3), (2, 4)]);
            assert!(!kw(t, g, K::Vigilance) && !kw(t, theirs, K::Vigilance));
            let late = t.battlefield(P0, "Pillarfield Ox");
            assert_eq!(t.pt(late), (2, 4), "it wasn't there");
            swing(t, P1, &[ox]);
            assert_eq!((lives(t), tapped(t, ox)), (vec![20, 16], false));
            wear_off(
                t,
                &[
                    (ox, (4, 6), (2, 4), &[K::Vigilance]),
                    (spider, (6, 7), (4, 5), &[K::Vigilance]),
                ],
            );
            combat_n(t, P1, 0);
        }),
        // "At the beginning of each combat, other Goblins and Orcs you control get +2/+2 until
        // end of turn. Creatures your opponents control get -1/-1 until end of turn."
        ("Bolg, Erebor's Reckoning", |t, n| {
            cr!("704.5f");
            *t = TestGame::new(3);
            let bolg = t.battlefield(P0, n);
            let gob = t.battlefield(P0, "Goblin Piker");
            let orc = t.battlefield(P0, "Unyielding Krumar");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Goblin Assailant");
            let mem = t.battlefield(P1, "Memnite");
            let ox = t.battlefield(P2, "Pillarfield Ox");
            let land = t.battlefield(P1, "Mishra's Factory");
            combat_n(t, P0, 1);
            wakes_unchanged(t, land);
            assert_eq!(pts(t, [bolg, b]), [(6, 6), (2, 2)]);
            assert!(!t.on_battlefield(mem), "a 0/0");
            wear_off(
                t,
                &[
                    (gob, (4, 3), (2, 1), &[]),
                    (orc, (5, 5), (3, 3), &[]),
                    (theirs, (1, 1), (2, 2), &[]),
                    (ox, (1, 3), (2, 4), &[]),
                ],
            );
            // Each combat: an opponent's too.
            combat_n(t, P1, 1);
            assert_eq!(
                pts(t, [bolg, gob, orc, b, theirs, ox]),
                [(6, 6), (4, 3), (5, 5), (2, 2), (1, 1), (1, 3)]
            );
        }),
    ]);
}

#[test]
fn pumps_at_the_beginning_of_an_upkeep() {
    cr!("603.2b", "115.1d", "611.2a", "514.2");
    cases(&[
        // "Delirium — At the beginning of each opponent's upkeep, if there are four or more
        // card types among cards in your graveyard, target creature that player controls gets
        // -1/-1 until end of turn."
        ("Tooth Collector", |t, n| {
            cr!("603.4");
            ruling!("Tooth Collector", "For example, Wicker Witch (an artifact creature) along with Catalog (an instant) and Chaplain's Blessing (a sorcery) will enable delirium.");
            *t = TestGame::new(3);
            let mine = t.battlefield(P0, "Pillarfield Ox");
            let p1s = t.battlefield(P1, "Pillarfield Ox");
            let giant = t.battlefield(P1, "Hill Giant");
            let p2s = t.battlefield(P2, "Pillarfield Ox");
            t.battlefield(P2, "Sol Ring");
            // Four cards, but three card types.
            for c in ["Catalog", "Catalog", "Chaplain's Blessing", "Grizzly Bears"] {
                t.graveyard(P0, c);
            }
            for c in ["Wicker Witch", "Forest"] {
                t.graveyard(P1, c);
            }
            // "When this creature enters, target creature an opponent controls gets -1/-1
            // until end of turn."
            aim(t, p1s);
            enters(t, P0, n, 1);
            only_targets(t, &[p1s, giant, p2s]);
            wears_off(t, p1s, (1, 3), (2, 4), &[]);
            stacked(t, 0, "P1's upkeep");
            trigger_at(t, P2, Step::Upkeep, 0);
            trigger_at(t, P0, Step::Upkeep, 0);
            let witch = t.graveyard(P0, "Wicker Witch");
            aim(t, p1s);
            trigger_at(t, P1, Step::Upkeep, 1);
            only_targets(t, &[p1s, giant]);
            t.resolve_all();
            assert_eq!(pts(t, [mine, giant, p2s]), [(2, 4), (3, 3), (2, 4)]);
            wears_off(t, p1s, (1, 3), (2, 4), &[]);
            aim(t, p2s);
            stacked(t, 1, "P2's upkeep");
            only_targets(t, &[p2s]);
            ruling!("Tooth Collector", "The number of card types is checked again as the trigger resolves, and if it has become too low somehow, the ability does nothing.");
            moves(t, witch, Zone::Exile);
            assert_eq!(t.pt(p2s), (2, 4));
            t.graveyard(P0, "Wicker Witch");
            trigger_at(t, P0, Step::Upkeep, 0);
        }),
        // "At the beginning of your upkeep, you may have target creature you control get +X/+X
        // until end of turn, where X is the number of creatures you control. If you do,
        // sacrifice that creature at the beginning of the next end step."
        ("Junkyo Bell", |t, n| {
            cr!("603.5", "608.2h", "603.7b", "701.21a");
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Grizzly Bears");
            trigger_at(t, P1, Step::Upkeep, 0);
            aim(t, b);
            t.answer_yes(P0, false);
            trigger_at(t, P0, Step::Upkeep, 1);
            only_targets(t, &[b, g]);
            t.resolve_all();
            assert_eq!((asked_yes(t, P0), t.pt(b)), (1, (2, 2)), "declined");
            trigger_at(t, P0, Step::End, 0);
            aim(t, b);
            t.answer_yes(P0, true);
            trigger_at(t, P0, Step::Upkeep, 1);
            // Three creatures as it resolves; two noncreature permanents and P1's creature
            // don't count, nor does one that enters later.
            t.battlefield(P0, "Memnite");
            t.battlefield(P0, "Sol Ring");
            t.resolve_all();
            t.battlefield(P0, "Memnite");
            assert_eq!(pts(t, [b, g]), [(5, 5), (3, 3)]);
            trigger_at(t, P0, Step::End, 1);
            assert_eq!(t.pt(b), (5, 5));
            t.resolve_all();
            assert_eq!(t.zone(b), Zone::Graveyard(P0), "sacrificed");
            assert!(t.on_battlefield(g));
            // Under P1's control by then, it can't be sacrificed; the rest is over next turn.
            aim(t, g);
            t.answer_yes(P0, true);
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve_all();
            give(t, g, P1);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            assert!(t.on_battlefield(g));
            wears_off(t, g, (6, 6), (3, 3), &[]);
        }),
    ]);
}

#[test]
fn pumps_as_chapter_abilities() {
    cr!("715.2b", "715.3c", "611.2a", "514.2");
    cases(&[
        // "I, II — Target creature you control gets +1/+1 and gains flying until end of turn."
        // "III — Exile this Saga, then return it to the battlefield transformed under your
        // control."
        ("Befriending the Moths // Imperial Moth", |t, n| {
            cr!("115.1d", "702.9b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Wild Elephant");
            t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Hill Giant");
            aim(t, b);
            let saga = enters(t, P0, n, 1);
            only_targets(t, &[b, g]);
            assert_eq!(t.pt(g), (3, 3));
            assert!(!could_block(t, b, theirs), "flying");
            assert_eq!(lives(t), [20, 17]);
            wears_off(t, b, (3, 3), (2, 2), &[K::Flying]);
            aim(t, g);
            next_main(t, P0);
            assert_eq!(aimed(t), 2);
            assert_eq!((t.counters(saga, "lore"), t.pt(b)), (2, (2, 2)));
            wears_off(t, g, (4, 4), (3, 3), &[K::Flying]);
            next_main(t, P0);
            assert_eq!(aimed(t), 2, "chapter III doesn't target");
            assert!(!t.g.is_live(saga));
            let moth = t.g.current(saga);
            assert_eq!(t.obj(moth).chars.name, "Imperial Moth");
            assert_eq!((t.obj(moth).controller, t.pt(moth)), (P0, (2, 4)));
            assert!(kw(t, moth, K::Flying));
        }),
        // "I, II, III, IV — Stampede! — Other creatures you control get +1/+0 until end of
        // turn." (Sacrifice after IV.)
        ("Summon: Choco/Mog", |t, n| {
            cr!("715.4", "611.2c");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P0, "Mishra's Factory");
            let s = enters(t, P0, n, 1);
            wakes_unchanged(t, land);
            for chapter in 1..=4 {
                if chapter < 4 {
                    assert_eq!((t.counters(s, "lore"), t.pt(s)), (chapter, (3, 3)));
                } else {
                    assert_eq!(t.zone(s), Zone::Graveyard(P0), "sacrificed after IV");
                }
                let late = t.battlefield(P0, "Grizzly Bears");
                assert_eq!(pts(t, [theirs, late]), [(2, 2), (2, 2)]);
                moves(t, late, Zone::Exile);
                wear_off(t, &[(b, (3, 2), (2, 2), &[]), (g, (4, 3), (3, 3), &[])]);
                next_main(t, P0);
            }
            assert_eq!(pts(t, [b, g]), [(2, 2), (3, 3)]);
        }),
        // "I — Exile up to one target creature."
        // "II — Target creature you control gets +2/+2 and gains flying until end of turn."
        // "III — Return the exiled card to the battlefield under its owner's control."
        ("The Princess Takes Flight", |t, n| {
            cr!("115.1d", "702.9b", "715.4");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = t.battlefield(P0, "Wild Elephant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let giant = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            aim(t, theirs);
            let saga = enters(t, P0, n, 1);
            only_targets_of(t, (0, 1), &[b, e, theirs, giant]);
            assert_eq!(t.zone(theirs), Zone::Exile);
            aim(t, b);
            next_main(t, P0);
            only_targets(t, &[b, e]);
            assert_eq!(t.pt(e), (3, 3));
            assert!(!could_block(t, b, giant), "flying");
            assert_eq!(lives(t), [20, 16]);
            wears_off(t, b, (4, 4), (2, 2), &[K::Flying]);
            next_main(t, P0);
            assert!(t.on_battlefield(theirs));
            assert_eq!(t.obj_now(theirs).controller, P1);
            assert_eq!(t.zone(saga), Zone::Graveyard(P0), "sacrificed after III");
        }),
        // "I — Create a 1/1 green and white Citizen creature token."
        // "II — Put two +1/+1 counters on target creature you control."
        // "III — Target creature you control gets +3/+3 and gains trample until end of turn."
        ("Origin of the Hulk", |t, n| {
            cr!("115.1d", "702.19b", "715.4");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            let saga = enters(t, P0, n, 1);
            let c = assert_tokens(
                t,
                P0,
                1,
                "Citizen",
                Some((1, 1)),
                &[Color::White, Color::Green],
                CardType::Creature,
            )[0];
            let b = t.battlefield(P0, "Hill Giant");
            aim(t, c);
            next_main(t, P0);
            only_targets(t, &[c, b]);
            assert_eq!((n1(t, c), t.pt(c)), (2, (3, 3)));
            aim(t, c);
            next_main(t, P0);
            only_targets(t, &[c, b]);
            assert_eq!(t.pt(b), (3, 3));
            assert_eq!(t.zone(saga), Zone::Graveyard(P0), "sacrificed after III");
            combat(t, &[(c, pl(P1))], &[(theirs, c)]);
            assert_eq!(lives(t), [20, 16], "a 6/6 with trample");
            wears_off(t, c, (6, 6), (3, 3), &[K::Trample]);
        }),
    ]);
}
