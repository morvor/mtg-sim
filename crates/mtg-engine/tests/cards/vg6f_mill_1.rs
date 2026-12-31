//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that mill, scry or
//! surveil, each alone keeping a round-trip card from being verified: when a permanent enters
//! or dies, at the beginning of a step, and when a player plays a land or casts a spell. Each
//! case counts what triggers for the event and its near misses, checks exactly which targets
//! were offered, and lists everything that changes in the game as the ability resolves.

use super::vg6f_common::*;

/// A land that enters tapped unless its controller controls two or more other lands: with one
/// other (and three of P1's) it enters tapped and nothing triggers; with two, its ability
/// triggers and P0 chooses mode `m` of exactly `available` and the targets `at`.
#[track_caller]
fn untapped(t: &mut TestGame, n: &str, m: usize, at: &[Entity], available: &[usize]) -> ObjectId {
    if count_subtype(t, P0, "Forest") == 0 {
        t.battlefield(P0, "Forest");
    }
    t.lands(P1, "Forest", 3);
    let c = enters(t, P0, n, 0);
    assert!(tapped(t, c), "with one other land");
    vanish(t, c);
    t.battlefield(P0, "Forest");
    let c = came_mode(t, n, m, at, available);
    assert!(!tapped(t, c), "with two");
    c
}

#[test]
fn a_land_enters_untapped_and_something_else_or_surveil_1() {
    cr!("603.6a", "700.2b", "701.25a");
    cases(&[
        // "This land enters tapped unless you control two or more other lands. When this land
        // enters untapped, choose one — • Put target creature card from your graveyard on top
        // of your library. • Surveil 1."
        ("The Unicomplex", |t, n| {
            cr!("603.3c");
            let g = t.graveyard(P0, "Grizzly Bears");
            let k = t.graveyard(P0, "Ornithopter");
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Hill Giant");
            t.battlefield(P0, "Hill Giant");
            {
                let f = &mut fork(t);
                untapped(f, n, 1, &[], &[0, 1]);
                sees(f, Surveil, 1, &[]);
            }
            let c = untapped(t, n, 0, &[obj(g)], &[0, 1]);
            offered(t, &objs(&[g, k]));
            res(t, &["Grizzly Bears@G0 -> L0 top"]);
            // Without a creature card in P0's graveyard only the other mode can be chosen.
            t.g.move_object(k, Zone::Exile, MoveCause::Effect, None);
            vanish(t, c);
            came_mode(t, n, 1, &[], &[1]);
            sees(t, Surveil, 1, &[]);
        }),
        // "... • Target creature gains flying until end of turn. • Surveil 1."
        ("Ni'Var Science Academy", |t, n| {
            cr!("611.2a");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            {
                let f = &mut fork(t);
                untapped(f, n, 1, &[], &[0, 1]);
                sees(f, Surveil, 1, &[]);
            }
            untapped(t, n, 0, &[obj(b.bear)], &[0, 1]);
            offered(t, &objs(&[a.bear, b.bear]));
            my_main2(t);
            let s = res(t, &["Grizzly Bears@1 +flying"]);
            s.fades(t, &[]);
        }),
        // "... • Target creature gets +1/+1 and gains vigilance until end of turn. • Surveil 1."
        ("Q Continuum", |t, n| {
            cr!("611.2a");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            {
                let f = &mut fork(t);
                untapped(f, n, 1, &[], &[0, 1]);
                sees(f, Surveil, 1, &[]);
            }
            untapped(t, n, 0, &[obj(b.bear)], &[0, 1]);
            offered(t, &objs(&[a.bear, b.bear]));
            my_main2(t);
            let s = res(t, &["Grizzly Bears@1 +vigilance", "Grizzly Bears@1 3/3"]);
            s.fades(t, &[]);
        }),
        // "... • You gain 2 life. • Surveil 1."
        ("Federation Outpost", |t, n| {
            {
                let f = &mut fork(t);
                untapped(f, n, 1, &[], &[0, 1]);
                sees(f, Surveil, 1, &[]);
            }
            untapped(t, n, 0, &[], &[0, 1]);
            res(t, &["P0 life +2"]);
        }),
    ]);
}

#[test]
fn a_creature_enters_or_attacks_and_something_else_or_surveil() {
    cr!("700.2b", "701.25a");
    cases(&[
        // "When Lore enters, choose one — • Target creature gets +1/+0 until end of turn and
        // can't be blocked this turn. • Surveil 2."
        ("Lore, Positronic Provocateur", |t, n| {
            cr!("603.6a", "611.2a", "509.1b");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P0, "Hill Giant");
            {
                let f = &mut fork(t);
                came_mode(f, n, 1, &[], &[0, 1]);
                sees(f, Surveil, 2, &[]);
            }
            let c = came_mode(t, n, 0, &[obj(g)], &[0, 1]);
            offered(t, &objs(&[a.bear, b.bear, g, c]));
            my_main2(t);
            let mut f = fork(t);
            let s = res(t, &["Hill Giant@0 4/3"]);
            s.fades(t, &[]);
            next_main(t, P0);
            assert!(could_block(t, g, b.bear), "it's over");
            jump(&mut f, P0);
            f.resolve_all();
            {
                // In P1's turn it's over.
                let f = &mut fork(&f);
                next_main(f, P1);
                give(f, g, P1);
                attack_n(f, &[g], 0);
                block_n(f, &[(a.bear, g)], 0);
            }
            assert_eq!(blockable(&mut f, [g, a.bear], b.bear), [false, true]);
            // In a second combat this turn, too.
            another_combat(&mut f, &[g]);
            assert!(!could_block(&mut f, g, b.bear));
        }),
        // "Flying. When this creature enters, choose one — • Target creature gets +1/+1 until
        // end of turn. • Surveil 1."
        ("Federation Probe", |t, n| {
            cr!("603.6a", "611.2a");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            {
                let f = &mut fork(t);
                came_mode(f, n, 1, &[], &[0, 1]);
                sees(f, Surveil, 1, &[]);
            }
            let c = came_mode(t, n, 0, &[obj(b.bear)], &[0, 1]);
            offered(t, &objs(&[a.bear, b.bear, c]));
            my_main2(t);
            let s = res(t, &["Grizzly Bears@1 3/3"]);
            s.fades(t, &[]);
        }),
        // "Flash. When Yuriko enters, choose one — • Target creature gets -X/-0 until end of
        // turn, where X is the number of cards in your graveyard. • Surveil 2."
        ("Yuriko, Hope from the Shadows", |t, n| {
            cr!("603.6a", "608.2h", "107.1b");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let w = t.battlefield(P1, "Craw Wurm");
            for c in ["Shock", "Forest", "Hill Giant"] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Shock");
            {
                let f = &mut fork(t);
                came_mode(f, n, 1, &[], &[0, 1]);
                sees(f, Surveil, 2, &[]);
            }
            let c = came_mode(t, n, 0, &[obj(w)], &[0, 1]);
            offered(t, &objs(&[a.bear, b.bear, w, c]));
            my_main2(t);
            {
                let f = &mut fork(t);
                for c in f.g.player(P0).graveyard.clone() {
                    f.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
                }
                res_here(f, &[]);
            }
            // (Counted as it resolves, and not again.)
            t.graveyard(P0, "Sol Ring");
            let s = res(t, &["Craw Wurm@1 2/4"]);
            t.graveyard(P0, "Sol Ring");
            t.g.dirty = true;
            t.settle();
            assert_eq!(t.pt(w), (2, 4));
            s.fades(t, &[]);
        }),
        // "Whenever this creature attacks, choose one — • Target creature you control gains
        // deathtouch until end of turn. • Surveil 1."
        ("Tal Shiar Operative", |t, n| {
            cr!("508.3a", "611.2a");
            let a = zoo(t, P0);
            zoo(t, P1);
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, n);
            attack_n(t, &[a.bear], 0);
            end_combat(t);
            next_main(t, P0);
            // (Blocking doesn't trigger it.)
            next_main(t, P1);
            give(t, theirs, P0);
            let w = t.battlefield(P1, "Craw Wurm");
            attack_n(t, &[w], 0);
            t.advance_to(P1, Step::CombatDamage);
            stacked(t, 0, "an opponent's creature attacked");
            next_main(t, P0);
            {
                let f = &mut fork(t);
                mode(f, 1);
                attack_n(f, &[theirs], 1);
                assert_eq!(last_modes(f), (vec![0, 1], 1, 1));
                sees(f, Surveil, 1, &[]);
            }
            mode(t, 0);
            aim(t, a.bear);
            attack_n(t, &[c, a.bear], 1);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            offered(t, &objs(&[a.bear, c, theirs]));
            p0_picks_modes(t);
            res(t, &["Grizzly Bears@0 +deathtouch"]);
            t.advance_to(P0, Step::PostcombatMain);
            assert!(kw(t, a.bear, K::Deathtouch));
            over(t, a.bear, (2, 2), &[]);
        }),
        // "When this creature enters, choose one — • You gain 3 life. • Surveil 2."
        ("Rogue Artificial Intelligence", |t, n| {
            cr!("603.6a");
            {
                let f = &mut fork(t);
                came_mode(f, n, 1, &[], &[0, 1]);
                sees(f, Surveil, 2, &[]);
            }
            came_mode(t, n, 0, &[], &[0, 1]);
            res(t, &["P0 life +3"]);
        }),
    ]);
}

#[test]
fn at_the_beginning_of_a_step_a_player_mills_or_you_scry_or_surveil() {
    cr!("603.2b");
    cases(&[
        // "Flying. At the beginning of combat on your turn, each player mills three cards."
        ("Mindwrack Harpy", |_, n| {
            cr!("701.17a");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            only_mine(t, COMBAT, 1);
            mills(t, &[3, 3, 3], &[]);
        }),
        // "Flying. At the beginning of combat on your turn, if you've cast a noncreature spell
        // this turn, surveil 1."
        ("H.E.R.B.I.E., Lovable Robot", |t, n| {
            cr!("603.4", "701.25a");
            // The noncreature spell needn't have resolved, nor H.E.R.B.I.E. been there.
            {
                let f = &mut fork(t);
                {
                    // (A colored one that isn't historic, two of them.)
                    let g = &mut fork(f);
                    casts(g, P0, "Divination", &[], 0);
                    casts(g, P0, "Giant Spider", &[], 0);
                    casts(g, P0, "Divination", &[], 0);
                    g.battlefield(P0, n);
                    trigger_at(g, P0, COMBAT, 1);
                }
                cast_n(f, P0, "Sol Ring", &[], 0);
                counter_top(f);
                f.battlefield(P0, n);
                {
                    // (Not in another player's turn.)
                    let g = &mut fork(f);
                    jump(g, P1);
                    quiet(g, P1, COMBAT);
                }
                trigger_at(f, P0, COMBAT, 1);
                sees(f, Surveil, 1, &[]);
                // It isn't cast again the next turn.
                next_main(f, P1);
                quiet(f, P0, COMBAT);
            }
            t.battlefield(P0, n);
            // A creature spell, an artifact creature spell and an opponent's noncreature one.
            casts(t, P0, "Grizzly Bears", &[], 0);
            casts(t, P0, "Memnite", &[], 0);
            t.battlefield(P1, "Vedalken Orrery");
            casts(t, P1, "Divination", &[], 0);
            enters(t, P0, "Sol Ring", 0);
            quiet(t, P0, COMBAT);
        }),
        // "At the beginning of each player's upkeep, that player mills X cards, where X is the
        // number of cards in their hand."
        ("Dreamborn Muse", |_, n| {
            cr!("701.17a", "608.2h");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            for (p, k) in [(P0, 1), (P1, 3), (P2, 6)] {
                (0..k).for_each(|_| {
                    t.hand(p, "Forest");
                });
            }
            trigger_at(t, P1, Step::Upkeep, 1);
            // (As it resolves.)
            t.hand(P1, "Forest");
            mills_here(t, &[0, 4], &[]);
            {
                let f = &mut fork(t);
                trigger_at(f, P2, Step::Upkeep, 1);
                empty_hand(f, P2);
                res_here(f, &[]);
            }
            t.set_step(P2, Step::End);
            trigger_at(t, P0, Step::Upkeep, 1);
            mills_here(t, &[1], &[]);
        }),
        // "Disappear — At the beginning of your end step, if a permanent left the battlefield
        // under your control this turn, scry 1."
        ("Insectoid Exterminator", |t, n| {
            cr!("603.4", "701.22a", "608.2i");
            ruling!("Insectoid Exterminator", "If a permanent hasn't left the battlefield under your control that turn by the time the disappear ability would trigger, it won't trigger at all.");
            let c = t.battlefield(P0, n);
            // One of P0's, in P1's turn.
            let r = t.battlefield(P0, "Sol Ring");
            jump(t, P1);
            goes(t, r, Zone::Exile, 0);
            quiet(t, P1, Step::End);
            // The turn after: a permanent P1 controls, though P0 owns it, and a card of P0's
            // that leaves another zone.
            next_main(t, P0);
            let r = t.battlefield(P0, "Sol Ring");
            give(t, r, P1);
            goes(t, r, Zone::Exile, 0);
            let r = t.hand(P0, "Sol Ring");
            goes(t, r, Zone::Exile, 0);
            quiet(t, P0, Step::End);
            // One P1 owns, a land, and a token.
            next_main(t, P0);
            {
                let f = &mut fork(t);
                let k = token(f, P0);
                goes(f, k, Zone::Hand(P0), 0);
                trigger_at(f, P0, Step::End, 1);
                sees(f, Scry, 1, &[]);
            }
            let r = t.battlefield(P1, "Forest");
            give(t, r, P0);
            goes(t, r, Zone::Hand(P1), 0);
            trigger_at(t, P0, Step::End, 1);
            vanish(t, c);
            sees(t, Scry, 1, &[]);
        }),
        // "Raid — At the beginning of your end step, if you attacked this turn, target opponent
        // mills four cards."
        ("Navigator's Ruin", |_, n| {
            cr!("603.4", "701.17a", "603.3d");
            ruling!("Navigator's Ruin", "even if the permanent with that raid ability wasn't on the battlefield when you attacked");
            ruling!(
                "Navigator's Ruin",
                "That creature doesn't have to still be on the battlefield"
            );
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            quiet(t, P0, Step::End);
            // An opponent attacks, in their turn, and P0 blocks.
            next_main(t, P1);
            attack_n(t, &[g], 0);
            end_combat(t);
            quiet(t, P1, Step::End);
            next_main(t, P0);
            vanish(t, c);
            attack_as(t, &[(b, pl(P2))], 0);
            end_combat(t);
            t.battlefield(P0, n);
            vanish(t, b);
            {
                // Still "this turn" in another player's end step.
                let f = &mut fork(t);
                f.set_step(P1, Step::PostcombatMain);
                quiet(f, P1, Step::End);
            }
            t.answer_targets(P0, &[pl(P2)]);
            trigger_at(t, P0, Step::End, 1);
            offered(t, &[pl(P1), pl(P2)]);
            mills(t, &[0, 0, 4], &[]);
            quiet(t, P0, Step::End);
        }),
        // "Flying, lifelink. At the beginning of your end step, if you descended this turn, scry
        // 1. (You descended if a permanent card was put into your graveyard from anywhere.)"
        ("Ruin-Lurker Bat", |t, n| {
            cr!("603.4", "700.11", "701.22a");
            ruling!(
                "Ruin-Lurker Bat",
                "These cards don't need to have been under your control at the time you descended"
            );
            ruling!("Ruin-Lurker Bat", "Tokens are not cards, and while tokens are put into the graveyard before ceasing to exist, that action doesn't count as a player having descended.");
            ruling!(
                "Ruin-Lurker Bat",
                "it doesn't matter if those cards are still in that player's graveyard"
            );
            ruling!("Ruin-Lurker Bat", "will trigger only once during your end step, no matter how many times you descended this turn");
            {
                // Twice, before the Bat was there, from the hand and from the library.
                let f = &mut fork(t);
                discards_n(f, P0, &["Forest"], 0);
                stack_library(f, P0, &["Hill Giant"]);
                f.g.mill(P0, 1);
                for c in gy(f, P0) {
                    f.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
                }
                f.battlefield(P0, n);
                {
                    let g = &mut fork(f);
                    jump(g, P1);
                    quiet(g, P1, Step::End);
                }
                trigger_at(f, P0, Step::End, 1);
                sees(f, Scry, 1, &[]);
                quiet(f, P0, Step::End);
            }
            t.battlefield(P0, n);
            // A token and a sorcery card in P0's graveyard, a card of P1's that P0 controlled in
            // P1's, and a permanent card of P0's in exile.
            let k = token(t, P0);
            dying(t, k, 0);
            discards_n(t, P0, &["Divination"], 0);
            let r = t.battlefield(P1, "Sol Ring");
            give(t, r, P0);
            goes(t, r, Zone::Graveyard(P1), 0);
            let r = t.battlefield(P0, "Sol Ring");
            goes(t, r, Zone::Exile, 0);
            quiet(t, P0, Step::End);
        }),
        // "Trample. At the beginning of your upkeep, sacrifice this creature unless you mill two
        // cards."
        ("Deep Spawn", |t, n| {
            cr!("118.12a", "701.17b", "701.21a");
            let c = t.battlefield(P0, n);
            only_mine(t, Step::Upkeep, 1);
            {
                let f = &mut fork(t);
                res_may(f, false, &["Deep Spawn@0 -> G0"]);
            }
            {
                // With one card in the library P0 can't choose to mill two.
                let f = &mut fork(t);
                while f.library_size(P0) > 1 {
                    let c = top(f, P0);
                    f.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
                }
                res(f, &["Deep Spawn@0 -> G0"]);
            }
            {
                let f = &mut fork(t);
                give(f, c, P1);
                res_may(f, false, &[]);
                assert!(f.on_battlefield(c), "P0 can't sacrifice it (CR 701.21a)");
            }
            mills_if(t, &[true], &[2], &[]);
            assert!(t.on_battlefield(c));
        }),
        // "Visit — Scry 1." (Lit: 2, 3 and 6.)
        ("Fortune Teller", |t, n| {
            cr!("702.159a", "701.52a");
            t.battlefield(P0, n);
            visit(t, 4);
            assert_eq!(looks_so_far(t), 0);
            stack_library(t, P0, &["Shock", "Forest"]);
            for r in [2, 3, 6] {
                t.g.dice.loaded.push_back(r);
                mtg_engine::variants::roll_to_visit(&mut t.g, P0);
                t.g.flush_events();
                stacked(t, 1, "it was visited");
                sees(t, Scry, 1, &[]);
            }
        }),
    ]);
}

#[test]
fn a_creature_dies_or_you_gain_life_and_you_surveil() {
    cr!("701.25a");
    cases(&[
        // "Enchant creature. Enchanted creature gets -4/-4. When enchanted creature dies, surveil
        // 2."
        ("Failed Conversion", |t, n| {
            cr!("603.6c", "603.10a", "700.4");
            ruling!("Failed Conversion", "you may put all of those cards into your graveyard, or you may put some of those cards on top and the rest of them into your graveyard");
            let (w, v) = (
                t.battlefield(P1, "Colossal Dreadmaw"),
                t.battlefield(P1, "Colossal Dreadmaw"),
            );
            let a = t.battlefield(P0, n);
            attach(t, a, w);
            t.settle();
            dying(t, v, 0);
            {
                let f = &mut fork(t);
                goes(f, w, Zone::Hand(P1), 0);
                let w = f.battlefield(P1, "Colossal Dreadmaw");
                let a = f.battlefield(P0, n);
                attach(f, a, w);
                f.settle();
                goes(f, a, Zone::Graveyard(P0), 0);
                dying(f, w, 0);
            }
            {
                // It's too small for the Aura.
                let f = &mut fork(t);
                let b = f.battlefield(P1, "Hill Giant");
                attach(f, a, b);
                stacked(f, 1, "it died");
                sees(f, Surveil, 2, &[]);
            }
            {
                // P0 controls P1's Aura.
                let f = &mut fork(t);
                let (w, a) = (f.battlefield(P1, "Colossal Dreadmaw"), f.battlefield(P1, n));
                attach(f, a, w);
                give(f, a, P0);
                die_n(f, w, 1);
                sees(f, Surveil, 2, &[]);
            }
            die_n(t, w, 1);
            sees(t, Surveil, 2, &[]);
        }),
        // "Flying. When this creature dies, surveil 2."
        ("Citywatch Sphinx", |t, n| {
            cr!("603.6c", "603.10a", "700.4");
            stolen_dies(t, n);
            assert!(t.in_graveyard(P1, n));
            sees(t, Surveil, 2, &[]);
        }),
        // "Flying. When MACH-1 enters and whenever you gain life, surveil 1. This ability
        // triggers only once each turn."
        ("MACH-1, Swooping Scoundrel", |t, n| {
            cr!("603.6a", "119.9");
            let c = came(t, n);
            sees(t, Surveil, 1, &[]);
            t.g.gain_life(P0, 2);
            stacked(t, 0, "it triggered this turn");
            next_main(t, P0);
            enters(t, P0, "Memnite", 0);
            enters(t, P0, "Grizzly Bears", 0);
            t.g.gain_life(P1, 2);
            t.g.lose_life(P0, 1);
            stacked(t, 0, "an opponent gained life");
            t.g.gain_life(P0, 1);
            stacked(t, 1, "P0 gained life");
            sees(t, Surveil, 1, &[]);
            t.g.gain_life(P0, 1);
            stacked(t, 0, "it triggered this turn");
            // Another MACH-1 has its own ability, and each turn is another one.
            vanish(t, c);
            enters_n(t, n, 1);
            counter_top(t);
            t.g.gain_life(P0, 1);
            stacked(t, 0, "it triggered as it entered");
            next_main(t, P1);
            t.g.gain_life(P0, 1);
            stacked(t, 1, "another player's turn");
        }),
    ]);
}

#[test]
fn a_permanent_enters_and_players_lose_life_mill_scry_or_surveil() {
    cr!("603.6a", "608.2c");
    cases(&[
        // "Flying. When this creature enters, each opponent loses 1 life and you gain 1 life.
        // Scry 1."
        ("Dream Beavers", |_, n| {
            cr!("701.22a");
            let t = &mut TestGame::new(3);
            came(t, n);
            sees(t, Scry, 1, &["P0 life +1", "P1 life -1", "P2 life -1"]);
        }),
        // "When this enchantment enters, each opponent loses 2 life and you gain 2 life. Surveil
        // 2."
        ("Corroding Dragonstorm", |_, n| {
            cr!("701.25a");
            let t = &mut TestGame::new(3);
            came(t, n);
            sees(t, Surveil, 2, &["P0 life +2", "P1 life -2", "P2 life -2"]);
        }),
        // "When this creature enters, mill four cards, then put all Elf cards from among them
        // into your hand."
        ("Cantankerous Keepers", |t, n| {
            cr!("701.17a", "701.17c");
            t.graveyard(P0, "Llanowar Elves");
            let lib = [
                "Llanowar Elves",
                "Grizzly Bears",
                // "Kindred Sorcery — Elf".
                "Elvish Promenade",
                // Changeling.
                "Woodland Changeling",
                "Elvish Mystic",
            ];
            {
                // One of two colors.
                let f = &mut fork(t);
                stack_library(f, P0, &["Coiling Oracle", "Shock", "Shock", "Shock"]);
                came(f, n);
                res(f, &["Coiling Oracle@L0 -> H0", "3x Shock@L0 -> G0"]);
            }
            stack_library(t, P0, &lib);
            stack_library(t, P1, &lib);
            let before = t.asked().len();
            came(t, n);
            res(
                t,
                &[
                    "Llanowar Elves@L0 -> H0",
                    "Grizzly Bears@L0 -> G0",
                    "Elvish Promenade@L0 -> H0",
                    "Woodland Changeling@L0 -> H0",
                ],
            );
            let choice = |d: &Decision| matches!(d, Decision::ChooseEntities { .. });
            assert!(t.offered_since(before).iter().all(|(_, d)| !choice(d)));
            let milled: Vec<ObjectId> =
                t.g.turn_events
                    .iter()
                    .filter_map(|e| match e {
                        Event::ZoneChange {
                            from: Zone::Library(P0),
                            to: Zone::Graveyard(P0),
                            new,
                            ..
                        } => Some(*new),
                        _ => None,
                    })
                    .collect();
            assert_eq!(milled.len(), 4, "all four were milled");
        }),
        // "Flying. When this creature enters, mill four cards. If at least one Angel card is
        // milled this way, you gain 4 life."
        ("Renegade Reaper", |t, n| {
            cr!("701.17a", "701.17c");
            // An Angel is the fifth card, one is in the graveyard, and P0 controls another.
            t.graveyard(P0, "Serra Angel");
            let four = ["Shock", "Hill Giant", "Forest", "Grizzly Bears"];
            stack_library(t, P0, &["Serra Angel"]);
            stack_library(t, P1, &["Serra Angel"; 4]);
            stack_library(t, P0, &four);
            let lines = four.map(|c| format!("{c}@L0 -> G0"));
            let lines: Vec<&str> = lines.iter().map(|l| l.as_str()).collect();
            {
                // Nothing to mill.
                let f = &mut fork(t);
                came(f, n);
                for c in f.g.player(P0).library.clone() {
                    f.g.move_object(c, Zone::Outside(P0), MoveCause::Effect, None);
                }
                res_here(f, &[]);
                // An Angel of more than one color.
                stack_library(f, P0, &["Firemane Angel", "Shock", "Shock", "Shock"]);
                came(f, n);
                let want = ["3x Shock@L0 -> G0", "Firemane Angel@L0 -> G0", "P0 life +4"];
                res(f, &want);
            }
            came(t, n);
            res(t, &lines);
            // One, and two of them.
            stack_library(t, P0, &["Serra Angel", "Forest"]);
            stack_library(t, P0, &["Shock", "Shock"]);
            let f = &mut fork(t);
            let want = [
                "2x Shock@L0 -> G0",
                "Forest@L0 -> G0",
                "Serra Angel@L0 -> G0",
                "P0 life +4",
            ];
            came(t, n);
            res(t, &want);
            stack_library(f, P0, &["Serra Angel", "Shock"]);
            came(f, n);
            let want = ["3x Shock@L0 -> G0", "Serra Angel@L0 -> G0", "P0 life +4"];
            res(f, &want);
            stack_library(f, P0, &["Serra Angel", "Serra Angel", "Shock", "Shock"]);
            came(f, n);
            let want = ["2x Shock@L0 -> G0", "2x Serra Angel@L0 -> G0", "P0 life +4"];
            res(f, &want);
        }),
        // "Menace. When this creature enters, mill three cards. Then if there is an Elf card in
        // your graveyard, each opponent loses 2 life and you gain 2 life."
        ("Dawnhand Eulogist", |_, n| {
            cr!("701.17a");
            let t = &mut TestGame::new(3);
            t.graveyard(P1, "Llanowar Elves");
            t.battlefield(P0, "Llanowar Elves");
            t.graveyard(P0, "Hill Giant");
            stack_library(t, P0, &["Llanowar Elves"]);
            came(t, n);
            mills(t, &[3], &[]);
            // One that's milled, or one that was there (a noncreature card, too).
            let drain = ["P0 life +2", "P1 life -2", "P2 life -2"];
            let f = &mut fork(t);
            stack_library(t, P0, &["Shock", "Forest", "Llanowar Elves"]);
            came(t, n);
            let mill = [
                "Shock@L0 -> G0",
                "Forest@L0 -> G0",
                "Llanowar Elves@L0 -> G0",
            ];
            res(t, &[&mill[..], &drain[..]].concat());
            came(t, n);
            mills(t, &[3], &drain);
            for e in ["Elvish Promenade", "Coiling Oracle"] {
                let f = &mut fork(f);
                f.graveyard(P0, e);
                came(f, n);
                mills(f, &[3], &drain);
            }
        }),
        // "Flying. When this creature enters, roll a d20. 1—9 | Scry 1. 10—19 | Scry 2. 20 |
        // Scry 3."
        ("Djinni Windseer", |t, n| {
            cr!("706.3a", "701.22a");
            for (r, k) in [(1, 1), (9, 1), (10, 2), (19, 2), (20, 3)] {
                let f = &mut fork(t);
                came(f, n);
                f.g.dice.loaded.push_back(r);
                sees(f, Scry, k, &[]);
                assert_eq!(die_rolls(f), [(P0, 20)], "a d20");
                assert!(f.g.dice.loaded.is_empty());
            }
        }),
        // "When The Mouth of Sauron enters, target player mills three cards. Then amass Orcs X,
        // where X is the number of instant and sorcery cards in that player's graveyard."
        ("The Mouth of Sauron", |_, n| {
            cr!("701.17a", "701.47a", "603.3d");
            ruling!("The Mouth of Sauron", "If you don't control an Army, the Orc Army token you create enters the battlefield as a 0/0 creature before receiving counters.");
            ruling!("The Mouth of Sauron", "If that Army isn't already an Orc, it becomes an Orc in addition to its other types.");
            let t = &mut TestGame::new(3);
            for c in ["Shock", "Shock", "Shock", "Shock", "Shock", "Shock"] {
                t.graveyard(P0, c);
            }
            for c in ["Opt", "Electrolyze", "Hill Giant"] {
                t.graveyard(P1, c);
            }
            let f = &mut fork(t);
            // (An Army of P1's: changeling.)
            t.battlefield(P1, "Woodland Changeling");
            let lib = ["Shock", "Grizzly Bears", "Ponder", "Shock"];
            stack_library(t, P1, &lib);
            let c = came_at(t, n, &[pl(P1)]);
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            res(
                t,
                &[
                    "Shock@L1 -> G1",
                    "Grizzly Bears@L1 -> G1",
                    "Ponder@L1 -> G1",
                    "new Orc Army Token@0 4/4",
                ],
            );
            let k = only(t, P0, 1, "4/4 black Orc Army creature", &[])[0];
            assert_eq!(n1(t, k), 4);
            // A Zombie Army P0 controls grows, and becomes an Orc too.
            vanish(t, k);
            vanish(t, c);
            jump(t, P0);
            cast_resolve(t, P0, "Relentless Advance", &[]);
            let z = only(t, P0, 1, "3/3 black Zombie Army creature", &[])[0];
            came_at(t, n, &[pl(P1)]);
            stack_library(t, P1, &["Opt", "Forest", "Forest"]);
            res(
                t,
                &[
                    "Opt@L1 -> G1",
                    "2x Forest@L1 -> G1",
                    "Zombie Army Token@0 +1/+1=8",
                    "Zombie Army Token@0 8/8",
                ],
            );
            assert!(has_types(
                t,
                z,
                &[CardType::Creature],
                &["Army", "Orc", "Zombie"]
            ));
            // X is 0: the token has no toughness.
            came_at(f, n, &[pl(P2)]);
            stack_library(f, P2, &["Forest", "Swamp", "Island", "Shock"]);
            let before = created_now(f);
            res(f, &["Forest@L2 -> G2", "Swamp@L2 -> G2", "Island@L2 -> G2"]);
            assert_eq!(created_now(f), before + 1, "a 0/0 token");
        }),
    ]);
}

/// How many tokens were created this turn.
fn created_now(t: &TestGame) -> usize {
    let new = |e: &&Event| matches!(e, Event::TokenCreated { .. });
    t.g.turn_events.iter().filter(new).count()
}

#[test]
fn a_land_or_legendary_creature_of_yours_enters_and_players_mill() {
    cr!("603.6a", "603.2c");
    cases(&[
        // "Landfall — Whenever a land you control enters, any number of target players each mill
        // X cards, where X is twice the number of Crabs, Lobsters, Nautiluses, Starfish, and/or
        // Trilobites you control."
        ("Homer, the Hermit", |_, n| {
            cr!("701.17a", "115.6", "608.2h");
            let t = &mut TestGame::new(3);
            let c = enters(t, P0, n, 0);
            t.battlefield(P1, "Hermit Druid");
            t.battlefield(P1, "Purple-Crystal Crab");
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Forest", 0);
            t.answer_targets(P0, &[pl(P0), pl(P2)]);
            enters_n(t, "Forest", 1);
            offered_n(t, (0, 3), &[pl(P0), pl(P1), pl(P2)]);
            mills_here(t, &[2, 0, 2], &[]);
            // Homer, each other kind once, a changeling (once), and none of them a Fish.
            for k in [
                "Ragost, Deft Gastronaut",
                "Chambered Nautilus",
                "Sinister Starfish",
                "Electryte",
                "Woodland Changeling",
                "Coral Merfolk",
            ] {
                t.battlefield(P0, k);
            }
            jump(t, P1);
            t.answer_targets(P0, &[pl(P1)]);
            enters_n(t, "Forest", 1);
            let f = &mut fork(t);
            mills_here(t, &[0, 12], &[]);
            {
                let f = &mut fork(f);
                for c in f.g.battlefield.clone() {
                    if f.obj(c).is_creature() {
                        vanish(f, c);
                    }
                }
                res_here(f, &[]);
            }
            // Without Homer.
            vanish(f, c);
            mills(f, &[0, 10], &[]);
            // No player.
            t.answer_targets(P0, &[]);
            enters_n(t, "Forest", 1);
            res(t, &[]);
        }),
        // "When Tinybones Joins Up enters, ... Whenever a legendary creature you control enters,
        // any number of target players each mill a card and lose 1 life."
        ("Tinybones Joins Up", |_, n| {
            cr!("701.17a", "115.6");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P0, "Mox Amber", 0);
            enters(t, P1, "Isamaru, Hound of Konda", 0);
            t.answer_targets(P0, &[pl(P0), pl(P2)]);
            let i = enters_n(t, "Isamaru, Hound of Konda", 1);
            offered_n(t, (0, 3), &[pl(P0), pl(P1), pl(P2)]);
            mills(t, &[1, 0, 1], &["P0 life -1", "P2 life -1"]);
            vanish(t, i);
            jump(t, P1);
            t.answer_targets(P0, &[]);
            enters_n(t, "Isamaru, Hound of Konda", 1);
            res(t, &[]);
        }),
        // "Landfall — Whenever a land you control enters, choose one — • You may tap or untap
        // target creature. • Scry 1."
        ("Retreat to Coralhelm", |t, n| {
            cr!("700.2b", "701.22a", "608.2d");
            ruling!("Retreat to Coralhelm", "It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control.");
            ruling!("Retreat to Coralhelm", "A landfall ability doesn't trigger if a permanent already on the battlefield becomes a land.");
            t.battlefield(P0, n);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Forest", 0);
            let f = t.hand(P0, "Forest");
            mode(t, 1);
            t.play_land(P0, f).expect("a land");
            stacked(t, 1, "P0 played a land");
            // (There's no creature.)
            assert_eq!(last_modes(t), (vec![1], 1, 1));
            sees(t, Scry, 1, &[]);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            // "Nontoken creatures you control are Forest lands in addition to their other types":
            // it enters as a land, and the bear becomes one.
            {
                let f = &mut fork(t);
                f.enter(P0, "Ashaya, Soul of the Wild");
                stacked(f, 1, "one land entered");
            }
            {
                // In P1's turn: P0 chooses the mode.
                let f = &mut fork(t);
                jump(f, P1);
                mode(f, 1);
                enters_n(f, "Forest", 1);
                let who = |(p, d): (PlayerId, Decision)| {
                    matches!(d, Decision::ChooseModes { .. }).then_some(p)
                };
                assert_eq!(f.offered().into_iter().filter_map(who).last(), Some(P0));
                sees(f, Scry, 1, &[]);
            }
            mode(t, 0);
            aim(t, b.bear);
            enters_n(t, "Forest", 1);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            offered(t, &objs(&[a.bear, b.bear]));
            let g = &mut fork(t);
            res_may(g, false, &[]);
            tap(g, b.bear);
            g.settle();
            tap_or_untap(t, false);
            res_may(t, true, &["Grizzly Bears@1 tapped"]);
            mode(t, 0);
            aim(t, b.bear);
            enters_n(t, "Forest", 1);
            tap_or_untap(t, true);
            res_may(t, true, &["Grizzly Bears@1 not tapped"]);
        }),
    ]);
}

/// Queues P0's choice between "tap" and "untap".
fn tap_or_untap(t: &mut TestGame, untap: bool) {
    pick(t, usize::from(untap));
}

#[test]
fn a_spell_is_cast_or_an_enchantment_enters_and_players_mill_or_you_surveil() {
    cases(&[
        // "Whenever a player casts a blue spell, you may pay {1}. If you do, target player mills
        // two cards."
        ("Drowner Initiate", |_, n| {
            cr!("603.3d", "701.17a", "118.12");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            for p in [P1, P2] {
                t.lands(p, "Forest", 2);
            }
            casts(t, P0, "Grizzly Bears", &[], 0);
            casts(t, P0, "Leonin Scimitar", &[], 0);
            // P2 casts one, blue and black.
            jump(t, P2);
            t.answer_targets(P0, &[pl(P1)]);
            cast_n(t, P2, "Baleful Strix", &[], 1);
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            let f = &mut fork(t);
            {
                // P0 can't pay.
                let g = &mut fork(t);
                g.resolve();
                assert_eq!(asked_yes(g, P0), 0);
                assert_eq!(g.graveyard_size(P1), 0);
            }
            let w = t.battlefield(P0, "Wastes");
            stack_library(t, P1, &["Shock", "Forest", "Island"]);
            res1_may(
                t,
                true,
                &["Shock@L1 -> G1", "Forest@L1 -> G1", "Wastes@0 tapped"],
            );
            assert!(tapped(t, w));
            f.battlefield(P0, "Wastes");
            res1_may(f, false, &[]);
            t.resolve_all();
            jump(t, P0);
            t.answer_targets(P0, &[pl(P0)]);
            cast_n(t, P0, "Opt", &[], 1);
        }),
        // "Flying. Eerie — Whenever an enchantment you control enters and whenever you fully
        // unlock a Room, surveil 1."
        ("Skullsnap Nuisance", |t, n| {
            cr!("603.6a", "709.5i", "701.25a");
            eerie(t, n, &[]);
            sees(t, Surveil, 1, &[]);
        }),
        // "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a
        // Room, target player mills two cards."
        ("Scrabbling Skullcrab", |_, n| {
            cr!("603.6a", "709.5i", "603.3d", "701.17a");
            let t = &mut TestGame::new(3);
            eerie(t, n, &[pl(P2)]);
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            mills(t, &[0, 0, 2], &[]);
        }),
        // "Constellation — Whenever an enchantment you control enters, target player mills two
        // cards."
        ("Sage of Mysteries", |_, n| {
            cr!("603.6a", "603.3d", "701.17a");
            ruling!("Sage of Mysteries", "Enchantments with other card types, such as enchantment creatures, will also cause constellation abilities to trigger.");
            ruling!(
                "Sage of Mysteries",
                "It doesn’t enter the battlefield, so constellation abilities don’t trigger."
            );
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Memnite", 0);
            enters(t, P1, "Intangible Virtue", 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_n(t, P0, "Holy Strength", &[obj(b)], 0);
            vanish(t, b);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Holy Strength") && aimed(t) == 1);
            jump(t, P1);
            for (e, p) in [("Intangible Virtue", P2), ("Leafcrown Dryad", P0)] {
                t.answer_targets(P0, &[pl(p)]);
                enters_n(t, e, 1);
                offered(t, &[pl(P0), pl(P1), pl(P2)]);
                let v = [P0, P1, P2].map(|q| if q == p { 2 } else { 0 });
                mills(t, &v, &[]);
            }
        }),
        // "Whenever another blue creature you control enters, target player mills two cards."
        ("Sage's Row Denizen", |_, n| {
            cr!("603.6a", "603.3d", "701.17a", "105.2");
            let t = &mut TestGame::new(3);
            enters(t, P0, n, 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P0, "Memnite", 0);
            // (Blue, but no creature.)
            enters(t, P0, "Propaganda", 0);
            enters(t, P1, "Coral Merfolk", 0);
            jump(t, P1);
            for (e, p) in [("Coral Merfolk", P2), ("Wasp Lancer", P0)] {
                t.answer_targets(P0, &[pl(p)]);
                enters_n(t, e, 1);
                offered(t, &[pl(P0), pl(P1), pl(P2)]);
                let v = [P0, P1, P2].map(|q| if q == p { 2 } else { 0 });
                mills(t, &v, &[]);
            }
        }),
        // "Whenever another snow permanent you control enters, you may have target player mill two
        // cards."
        ("Iceberg Cancrix", |_, n| {
            cr!("603.6a", "603.3d", "701.17a");
            let t = &mut TestGame::new(3);
            enters(t, P0, n, 0);
            enters(t, P0, "Island", 0);
            enters(t, P0, "Coral Merfolk", 0);
            enters(t, P1, "Snow-Covered Island", 0);
            jump(t, P1);
            for (e, p) in [
                ("Snow-Covered Island", P2),
                ("Boreal Druid", P0),
                // It enters tapped.
                ("Arctic Treeline", P1),
            ] {
                t.answer_targets(P0, &[pl(p)]);
                enters_n(t, e, 1);
                offered(t, &[pl(P0), pl(P1), pl(P2)]);
                res_may(&mut fork(t), false, &[]);
                let v = [P0, P1, P2].map(|q| if q == p { 2 } else { 0 });
                mills_if(t, &[true], &v, &[]);
            }
        }),
    ]);
}

/// "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room":
/// counts what triggers for the qualifying events (each time with the targets `at`) and their
/// near misses. The last one stays on the stack.
#[track_caller]
fn eerie(t: &mut TestGame, n: &str, at: &[Entity]) {
    const ROOM: &str = "Dazzling Theater // Prop Room";
    t.battlefield(P0, n);
    enters(t, P0, "Sol Ring", 0);
    enters(t, P1, "Retreat to Valakut", 0);
    jump(t, P1);
    let theirs = enters(t, P1, ROOM, 0);
    unlock_n(t, P1, theirs, 0, "Plains", 0);
    unlock_n(t, P1, theirs, 1, "Plains", 0);
    for (e, k) in [("Intangible Virtue", 1), ("Leafcrown Dryad", 1)] {
        t.answer_targets(P0, at);
        enters_n(t, e, k);
        counter_top(t);
    }
    t.clear_answers();
    jump(t, P0);
    // A Room put onto the battlefield is an enchantment with both doors locked.
    t.answer_targets(P0, at);
    let r = enters_n(t, ROOM, 1);
    counter_top(t);
    unlock_n(t, P0, r, 1, "Plains", 0);
    if !at.is_empty() {
        t.answer_targets(P0, at);
    }
    unlock_only(t, r, 0);
}

/// P0 unlocks the door `half` of the Room, and one ability triggers. It stays on the stack.
#[track_caller]
fn unlock_only(t: &mut TestGame, room: ObjectId, half: usize) {
    t.lands(P0, "Plains", 4);
    let a = SpecialAction::Other {
        name: format!("{}{half}", mtg_engine::rooms::UNLOCK_ACTION),
        obj: Some(room),
    };
    special_n(t, P0, a, 1);
    assert_eq!(mtg_engine::rooms::unlocked(&t.g, room), [true, true]);
}
