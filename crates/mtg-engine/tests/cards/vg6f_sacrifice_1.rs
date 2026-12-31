//! Structure-coverage tests (item `verified-gap-6`): triggered abilities by which players
//! sacrifice permanents, each alone keeping a round-trip card from being verified. Each case
//! counts what triggers for the event and its near misses, checks who chose and exactly which
//! permanents were offered, and lists everything that changes in the game as the ability
//! resolves.

use super::vg6f_common::*;

/// "At the beginning of each player's upkeep, that player sacrifices a [permanent] of their
/// choice": in a game of three, `good` and `bad` are permanents that qualify and that don't.
/// The ability triggers in each upkeep, that player chooses among theirs (one is P0's, whoever
/// owns it), and in a second round has none that qualifies.
#[track_caller]
fn each_upkeep(t: &mut TestGame, good: [&str; 2], bad: &[&str]) {
    for p in [P0, P1, P2] {
        for b in bad {
            t.battlefield(p, b);
        }
    }
    let of = |t: &mut TestGame, p| have_all(t, p, good);
    let (a, b, c) = (of(t, P0), of(t, P1), of(t, P2));
    // P2 controls one of P1's as well.
    let g = t.battlefield(P1, good[0]);
    give(t, g, P2);
    trigger_at(t, P1, Step::Upkeep, 1);
    {
        let f = &mut fork(t);
        for x in b {
            vanish(f, x);
        }
        edicts_here(f, &[], &[]);
    }
    edicts_here(t, &[(P1, &b, &[b[1]])], &[]);
    trigger_at(t, P2, Step::Upkeep, 1);
    edicts_here(t, &[(P2, &[c[0], c[1], g], &[g])], &[]);
    trigger_at(t, P0, Step::Upkeep, 1);
    edicts_here(t, &[(P0, &a, &[a[0]])], &[]);
}

#[test]
fn at_the_beginning_of_each_upkeep_that_player_sacrifices_a_permanent() {
    cr!("603.2b", "701.21a", "608.2d");
    cases(&[
        // Kuon's Essence: "At the beginning of each player's upkeep, that player sacrifices a
        // creature of their choice."
        ("Kuon, Ogre Ascendant // Kuon's Essence", |_, n| {
            let t = &mut TestGame::new(3);
            flipped(t, P0, n);
            each_upkeep(
                t,
                ["Memnite", "Grizzly Bears"],
                &["Forest", "Sol Ring", "Jace Beleren", "Seal of Cleansing"],
            );
        }),
        // "At the beginning of each player's upkeep, that player sacrifices a land of their
        // choice."
        ("Mana Vortex", |_, n| {
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            each_upkeep(
                t,
                ["Dryad Arbor", "Island"],
                &["Memnite", "Sol Ring", "Seal of Cleansing"],
            );
        }),
        // "At the beginning of each player's upkeep, that player sacrifices a monocolored
        // creature of their choice."
        ("Defiler of Souls", |_, n| {
            cr!("105.2a");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            each_upkeep(
                t,
                ["Hill Giant", "Grizzly Bears"],
                &["Watchwolf", "Memnite", "Seal of Cleansing", "Forest"],
            );
        }),
        // "At the beginning of each player's upkeep, that player sacrifices a nonbasic land of
        // their choice."
        ("Destructive Flow", |_, n| {
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            each_upkeep(
                t,
                ["Dryad Arbor", "Taiga"],
                &["Forest", "Snow-Covered Forest", "Memnite", "Sol Ring"],
            );
        }),
        // "At the beginning of each player's upkeep, that player sacrifices an artifact of their
        // choice."
        ("Molder Slug", |_, n| {
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            each_upkeep(
                t,
                ["Memnite", "Sol Ring"],
                &["Grizzly Bears", "Forest", "Seal of Cleansing"],
            );
        }),
    ]);
}

#[test]
fn at_the_beginning_of_your_upkeep_sacrifice_this_or_another_permanent() {
    cr!("603.2b", "701.21a");
    cases(&[
        // "At the beginning of your first main phase, sacrifice this enchantment unless you pay
        // {E}."
        ("Static Prison", |t, n| {
            cr!("118.12a", "107.14", "505.1a");
            t.battlefield(P0, n);
            set_energy(t, P1, 3);
            quiet(t, P0, Step::PostcombatMain);
            quiet(t, P1, Step::PrecombatMain);
            quiet(t, P1, Step::PostcombatMain);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            // Without energy P0 isn't asked.
            res(&mut fork(t), &["Static Prison@0 -> G0"]);
            set_energy(t, P0, 2);
            res_may(&mut fork(t), false, &["Static Prison@0 -> G0"]);
            res_may(t, true, &["P0 energy=1"]);
        }),
        // "At the beginning of your upkeep, if you control another nonland permanent, sacrifice
        // this creature."
        ("Reclusive Wight", |t, n| {
            cr!("603.4");
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Sol Ring");
            only_mine(t, Step::Upkeep, 0);
            next_main(t, P1);
            let k = token(t, P0);
            {
                let f = &mut fork(t);
                quiet(f, P1, Step::End);
                trigger_at(f, P0, Step::Upkeep, 1);
                // It's true no longer as it resolves.
                vanish(f, k);
                res(f, &[]);
            }
            vanish(t, k);
            // (It doesn't untap.)
            let r = t.battlefield(P1, "Grim Monolith");
            give(t, r, P0);
            tap(t, r);
            only_mine(t, Step::Upkeep, 1);
            let f = &mut fork(t);
            res(t, &["Reclusive Wight@0 -> G0"]);
            // The Wight alone, and another one: "another".
            vanish(f, r);
            f.battlefield(P0, n);
            res(f, &["Reclusive Wight@0 -> G0"]);
            let _ = c;
        }),
        // "Fear. At the beginning of your upkeep, sacrifice a creature if you don't control an
        // Ogre."
        ("Painwracker Oni", |t, n| {
            cr!("608.2c", "608.2h");
            let c = t.battlefield(P0, n);
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            t.battlefield(P1, "Gray Ogre");
            only_mine(t, Step::Upkeep, 1);
            {
                let f = &mut fork(t);
                edicts_here(f, &[(P0, &[c, a.bear], &[c])], &[]);
            }
            {
                // It triggers with an Ogre too, and does nothing (or if there's one by then).
                let f = &mut fork(t);
                let o = f.battlefield(P0, "Gray Ogre");
                res(f, &[]);
                only_mine(f, Step::Upkeep, 1);
                vanish(f, o);
                edicts_here(f, &[(P0, &[c, a.bear], &[a.bear])], &[]);
            }
            // "You", whoever controls the Oni.
            edicts(t, &[(P0, &[c, a.bear], &[a.bear])], &[]);
        }),
        // "At the beginning of your upkeep, sacrifice a permanent."
        ("Greater Harvester", |t, n| {
            cr!("608.2d");
            let c = t.battlefield(P0, n);
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let r = t.battlefield(P1, "Memnite");
            give(t, r, P0);
            only_mine(t, Step::Upkeep, 1);
            tap(t, a.ring);
            let all = [c, a.bear, a.ring, a.seal, a.land, a.jace, r];
            edicts(&mut fork(t), &[(P0, &all, &[r])], &[]);
            edicts(t, &[(P0, &all, &[a.land])], &[]);
        }),
        // "At the beginning of your upkeep, sacrifice this creature unless you sacrifice a
        // Mountain."
        ("Lithophage", |t, n| {
            cr!("118.12a");
            t.battlefield(P0, n);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Mountain");
            only_mine(t, Step::Upkeep, 1);
            res(&mut fork(t), &["Lithophage@0 -> G0"]);
            let m = have_all(t, P0, ["Mountain", "Taiga"]);
            res_may(&mut fork(t), false, &["Lithophage@0 -> G0"]);
            may_edicts(t, &[(P0, &m, &[m[1]])], &[]);
        }),
    ]);
}

/// P0 sacrifices `id` (an effect).
fn sac_now(t: &mut TestGame, p: PlayerId, id: ObjectId) {
    t.g.sacrifice(id, p);
    t.settle();
}

#[test]
fn at_the_beginning_of_an_end_step_sacrifice_or_transform() {
    cr!("603.2b");
    cases(&[
        // "At the beginning of the end step, if you control no artifacts, sacrifice this land."
        ("Glimmervoid", |t, n| {
            cr!("603.4", "701.21a");
            t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            let m = t.battlefield(P0, "Memnite");
            quiet(t, P0, Step::End);
            quiet(t, P1, Step::End);
            next_main(t, P1);
            vanish(t, m);
            {
                // Any player's end step.
                let f = &mut fork(t);
                trigger_at(f, P1, Step::End, 1);
                let g = &mut fork(f);
                res(f, &["Glimmervoid@0 -> G0"]);
                g.battlefield(P0, "Sol Ring");
                res(g, &[]);
            }
            jump(t, P0);
            trigger_at(t, P0, Step::End, 1);
            res(t, &["Glimmervoid@0 -> G0"]);
        }),
        // "At the beginning of your end step, if you sacrificed three or more Clues this turn,
        // transform Havengul Laboratory."
        ("Havengul Laboratory // Havengul Mystery", |t, n| {
            cr!("603.4", "701.27a");
            let c = t.battlefield(P0, n);
            let clues = |t: &mut TestGame, p| -> Vec<ObjectId> {
                for _ in 0..4 {
                    token_named(t, p, "Clue");
                }
                all_tokens(t, p)
            };
            let (a, b) = (clues(t, P0), clues(t, P1));
            {
                // Two of them (and one destroyed, and a Food); three, but P1's.
                let f = &mut fork(t);
                sac_now(f, P0, a[0]);
                sac_now(f, P0, a[1]);
                f.g.destroy(a[2], None);
                let r = f.battlefield(P0, "Sol Ring");
                sac_now(f, P0, r);
                for i in 0..3 {
                    sac_now(f, P1, b[i]);
                }
                quiet(f, P0, Step::End);
            }
            for i in 0..3 {
                sac_now(t, P0, a[i]);
            }
            {
                let f = &mut fork(t);
                jump(f, P1);
                quiet(f, P1, Step::End);
                // The turn after: "this turn".
                quiet(f, P0, Step::End);
            }
            trigger_at(t, P0, Step::End, 1);
            {
                let f = &mut fork(t);
                res(f, &["Havengul Laboratory@0 back"]);
            }
            sac_now(t, P0, a[3]);
            t.resolve_all();
            assert_eq!(t.obj_now(c).chars.name, "Havengul Mystery");
        }),
        // "Menace. At the beginning of your end step, if this creature attacked this turn,
        // sacrifice a nonland permanent."
        ("Targ Wrangler", |t, n| {
            cr!("603.4", "701.21a", "608.2d");
            let c = t.battlefield(P0, n);
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            attack_n(t, &[a.bear], 0);
            end_combat(t);
            quiet(t, P0, Step::End);
            quiet(t, P1, Step::End);
            next_main(t, P0);
            attack_n(t, &[c], 0);
            end_combat(t);
            {
                let f = &mut fork(t);
                f.set_step(P1, Step::PostcombatMain);
                quiet(f, P1, Step::End);
            }
            trigger_at(t, P0, Step::End, 1);
            let all = [c, a.bear, a.ring, a.seal, a.jace];
            edicts(&mut fork(t), &[(P0, &all, &[a.seal])], &[]);
            edicts_here(t, &[(P0, &all, &[c])], &[]);
        }),
        // "At the beginning of your end step, sacrifice each other creature you control."
        ("Plague Reaver", |t, n| {
            cr!("701.21a");
            t.battlefield(P0, n);
            t.battlefield(P0, n);
            zoo(t, P1);
            quiet(
                &mut {
                    let mut f = fork(t);
                    jump(&mut f, P1);
                    f
                },
                P1,
                Step::End,
            );
            zoo(t, P0);
            token(t, P0);
            let r = t.battlefield(P1, "Memnite");
            give(t, r, P0);
            tap(t, r);
            // The other Reaver is another creature.
            trigger_at(t, P0, Step::End, 2);
            counter_top(t);
            let from = t.asked().len();
            res_here(
                t,
                &[
                    "Plague Reaver@0 -> G0",
                    "Grizzly Bears@0 -> G0",
                    "Soldier Token@0 -> gone",
                    "Memnite@0 -> G1",
                ],
            );
            assert_eq!(choices_since(t, from), []);
        }),
        // "Void — At the beginning of your end step, sacrifice this Aura unless a nonland
        // permanent left the battlefield this turn or a spell was warped this turn."
        ("Chorale of the Void", |t, n| {
            cr!("608.2i", "702.185b");
            let b = t.battlefield(P0, "Hill Giant");
            let e = t.battlefield(P0, n);
            attach(t, e, b);
            t.settle();
            {
                // A creature leaves P1's turn before.
                let f = &mut fork(t);
                jump(f, P1);
                let r = f.battlefield(P1, "Sol Ring");
                goes(f, r, Zone::Exile, 0);
                quiet(f, P1, Step::End);
                trigger_at(f, P0, Step::End, 1);
                res(f, &["Chorale of the Void@0 -> G0"]);
            }
            let l = t.battlefield(P0, "Forest");
            goes(t, l, Zone::Exile, 0);
            let l = t.hand(P0, "Memnite");
            goes(t, l, Zone::Exile, 0);
            {
                // (It's already there as it resolves, and it needn't be before.)
                let f = &mut fork(t);
                trigger_at(f, P0, Step::End, 1);
                res(&mut fork(f), &["Chorale of the Void@0 -> G0"]);
                let r = f.battlefield(P1, "Sol Ring");
                vanish(f, r);
                res(f, &[]);
            }
            {
                // A spell was warped, by anyone, though it was countered.
                let f = &mut fork(t);
                f.lands(P1, "Plains", 3);
                f.battlefield(P1, "Vedalken Orrery");
                let k = f.hand(P1, "Knight Luminary");
                cast_card_as(f, P1, k, CastMethod::Keyword(K::Warp), &[], 0);
                counter_top(f);
                trigger_at(f, P0, Step::End, 1);
                res(f, &[]);
            }
            {
                // The same card cast normally.
                let f = &mut fork(t);
                cast_n(f, P0, "Knight Luminary", &[], 0);
                counter_top(f);
                trigger_at(f, P0, Step::End, 1);
                res(f, &["Chorale of the Void@0 -> G0"]);
            }
            let k = token(t, P1);
            goes(t, k, Zone::Hand(P1), 0);
            trigger_at(t, P0, Step::End, 1);
            res(t, &[]);
        }),
    ]);
}

#[test]
fn a_creature_attacks_or_blocks_and_something_is_sacrificed() {
    cr!("701.21a");
    cases(&[
        // "Enchanted creature gets +3/+3. When enchanted creature attacks or blocks, sacrifice
        // this Aura at the beginning of the next cleanup step."
        ("Cunning", |t, n| {
            cr!("508.3a", "509.3a", "603.7a", "514.3a");
            let (b, g) = (
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P0, "Hill Giant"),
            );
            let theirs = t.battlefield(P1, "Memnite");
            let e = t.battlefield(P0, n);
            attach(t, e, b);
            t.settle();
            attack_n(t, &[g], 0);
            block_n(t, &[(theirs, g)], 0);
            end_combat(t);
            next_main(t, P1);
            {
                // It blocks in P1's turn.
                let f = &mut fork(t);
                let w = f.battlefield(P1, "Hill Giant");
                attack_n(f, &[w], 0);
                block_n(f, &[(b, w)], 1);
                res(f, &[]);
                f.advance_to(P1, Step::End);
                assert!(f.on_battlefield(e));
                f.advance_to(P0, Step::Upkeep);
                assert!(f.in_graveyard(P0, n));
            }
            next_main(t, P0);
            attack_n(t, &[b, g], 1);
            res(t, &[]);
            t.advance_to(P0, Step::End);
            assert!(t.on_battlefield(e));
            {
                // It isn't P0's any more.
                let f = &mut fork(t);
                give(f, e, P1);
                f.advance_to(P1, Step::Upkeep);
                assert!(f.on_battlefield(e));
            }
            // In the cleanup step the +3/+3 is over after the sacrifice.
            t.advance_to(P0, Step::Cleanup);
            stacked(t, 1, "the next cleanup step");
            res_here(t, &["Cunning@0 -> G0", "Grizzly Bears@0 2/2"]);
        }),
        // "When this creature attacks or blocks, sacrifice it at the beginning of the next end
        // step."
        ("Brackwater Elemental", |t, n| {
            cr!("508.3a", "509.3a", "603.7a");
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            attack_n(t, &[g], 0);
            end_combat(t);
            quiet(t, P0, Step::End);
            next_main(t, P1);
            {
                let f = &mut fork(t);
                untap(f, g);
                attack_n(f, &[theirs], 0);
                block_n(f, &[(g, theirs)], 0);
            }
            {
                // It blocks: P1's end step is the next one.
                let f = &mut fork(t);
                let w = f.battlefield(P1, "Hill Giant");
                attack_n(f, &[w], 0);
                block_n(f, &[(c, w)], 1);
                res(f, &[]);
                end_combat(f);
                assert!(f.on_battlefield(c));
                trigger_at(f, P1, Step::End, 1);
                res(f, &["Brackwater Elemental@0 -> G0"]);
            }
            next_main(t, P0);
            attack_n(t, &[c, g], 1);
            res(t, &[]);
            end_combat(t);
            trigger_at(t, P0, Step::End, 1);
            let f = &mut fork(t);
            res(t, &["Brackwater Elemental@0 -> G0"]);
            // P0 can't sacrifice it when it isn't theirs any more.
            give(f, c, P1);
            res_here(f, &[]);
        }),
        // "Defender, flying. When this creature blocks, sacrifice it at end of combat."
        ("Stoic Ephemera", |t, n| {
            cr!("509.3a", "603.7a", "511.2", "701.21a");
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let (w, v) = (
                t.battlefield(P1, "Grizzly Bears"),
                t.battlefield(P1, "Grizzly Bears"),
            );
            next_main(t, P1);
            attack_n(t, &[w, v], 0);
            {
                let f = &mut fork(t);
                block_n(f, &[(g, w)], 0);
                f.advance_to(P1, Step::EndOfCombat);
                stacked(f, 0, "another creature blocked");
            }
            block_n(t, &[(c, w)], 1);
            res(t, &[]);
            t.advance_to(P1, Step::CombatDamage);
            stacked(t, 0, "combat isn't over");
            assert!(!t.on_battlefield(w));
            t.advance_to(P1, Step::EndOfCombat);
            stacked(t, 1, "at end of combat");
            {
                // P0 can't sacrifice what P1 controls.
                let f = &mut fork(t);
                give(f, c, P1);
                res_here(f, &[]);
            }
            res(t, &["Stoic Ephemera@0 -> G0"]);
        }),
        // "Whenever this creature attacks, sacrifice it unless you sacrifice an Island."
        ("Thing from the Deep", |t, n| {
            cr!("508.3a", "118.12a");
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Island");
            attack_n(&mut fork(t), &[g], 0);
            attack_n(t, &[c, g], 1);
            res(&mut fork(t), &["Thing from the Deep@0 -> G0"]);
            let m = have_all(t, P0, ["Island", "Tundra"]);
            res_may(&mut fork(t), false, &["Thing from the Deep@0 -> G0"]);
            may_edicts(t, &[(P0, &m, &[m[1]])], &[]);
        }),
        // "Whenever this creature attacks, you may sacrifice another creature. If you do, this
        // creature can't be blocked this turn."
        ("Bloodmist Infiltrator", |t, n| {
            cr!("508.3a", "118.12", "509.1b");
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, "Sol Ring");
            {
                // No other creature: P0 isn't asked.
                let f = &mut fork(t);
                attack_n(f, &[c], 1);
                res(f, &[]);
            }
            let v = have_all(t, P0, ["Hill Giant", "Memnite"]);
            attack_n(&mut fork(t), &[v[0]], 0);
            attack_n(t, &[c, v[0]], 1);
            {
                let f = &mut fork(t);
                res_may(f, false, &[]);
                assert!(legal_block(f, &[(theirs, c)]));
            }
            may_edicts(t, &[(P0, &v, &[v[1]])], &[]);
            assert!(!legal_block(t, &[(theirs, c)]) && legal_block(t, &[(theirs, v[0])]));
            {
                let f = &mut fork(t);
                f.clear_answers();
                blocks_next_turn(f, c, theirs);
                another_combat(f, &[c]);
                f.answer_yes(P0, false);
                assert!(!could_block(f, c, theirs), "the whole turn");
            }
            end_combat(t);
            next_main(t, P0);
            t.answer_yes(P0, false);
            assert!(could_block(t, c, theirs), "it's over");
        }),
        // "Whenever this creature becomes blocked, defending player sacrifices a land of their
        // choice."
        ("Thresher Beast", |_, n| {
            cr!("509.3c", "508.5a", "608.2d");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            t.lands(P0, "Forest", 2);
            t.lands(P1, "Forest", 2);
            let l = have_all(t, P2, ["Dryad Arbor", "Island"]);
            let [b, w] = have_all(t, P2, ["Grizzly Bears", "Craw Wurm"]);
            t.battlefield(P2, "Sol Ring");
            attack_as(t, &[(c, pl(P2)), (g, pl(P2))], 0);
            {
                let f = &mut fork(t);
                block_n(f, &[(b, g)], 0);
            }
            // Once, however many block it.
            block_n(t, &[(b, c), (w, c)], 1);
            edicts(t, &[(P2, &l, &[l[1]])], &[]);
            // Each time.
            jump(t, P0);
            untap(t, c);
            attack_as(t, &[(c, pl(P2))], 0);
            block_n(t, &[(b, c)], 1);
            edicts(t, &[(P2, &[l[0]], &[l[0]])], &[]);
        }),
    ]);
}

#[test]
fn a_permanent_enters_and_each_opponent_or_player_sacrifices() {
    cr!("603.6a", "701.21a", "608.2e");
    cases(&[
        // "When Gaius van Baelsar enters, choose one — • Each player sacrifices a creature token
        // of their choice. • Each player sacrifices a nontoken creature of their choice. • Each
        // player sacrifices an enchantment of their choice."
        ("Gaius van Baelsar", |_, n| {
            cr!("700.2b", "101.4");
            let t = &mut TestGame::new(3);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let (x, y) = (soldiers(t, P0), soldiers(t, P1));
            let z = zoo(t, P2);
            for p in [P0, P1] {
                token_named(t, p, "Clue");
            }
            let g = t.battlefield(P1, "Hill Giant");
            {
                let f = &mut fork(t);
                let c = came_mode(f, n, 1, &[], &[0, 1, 2]);
                // In P1's turn: P1 chooses first, then P2, then P0.
                edicts_here(
                    f,
                    &[
                        (P1, &[b.bear, g], &[g]),
                        (P2, &[z.bear], &[z.bear]),
                        (P0, &[a.bear, c], &[a.bear]),
                    ],
                    &[],
                );
            }
            {
                let f = &mut fork(t);
                came_mode(f, n, 2, &[], &[0, 1, 2]);
                let s = f.battlefield(P0, "Leafcrown Dryad");
                edicts(
                    f,
                    &[
                        (P1, &[b.seal], &[b.seal]),
                        (P2, &[z.seal], &[z.seal]),
                        (P0, &[a.seal, s], &[s]),
                    ],
                    &[],
                );
            }
            came_mode(t, n, 0, &[], &[0, 1, 2]);
            edicts(t, &[(P1, &y, &[y[1]]), (P0, &x, &[x[0]])], &[]);
        }),
        // "When this Spacecraft enters, each opponent sacrifices a nontoken creature of their
        // choice."
        ("Susurian Dirgecraft", |_, n| {
            cr!("101.4");
            let t = &mut TestGame::new(3);
            zoo(t, P0);
            let (b, c) = (zoo(t, P1), zoo(t, P2));
            soldiers(t, P1);
            let g = t.battlefield(P1, "Memnite");
            let r = t.battlefield(P1, "Hill Giant");
            give(t, r, P2);
            came(t, n);
            edicts(
                t,
                &[(P1, &[b.bear, g], &[g]), (P2, &[c.bear, r], &[r])],
                &[],
            );
        }),
        // "Raid — When this creature enters, if you attacked this turn, target opponent
        // sacrifices a permanent of their choice."
        ("Storm Fleet Arsonist", |_, n| {
            cr!("603.4", "603.3d", "508.1a");
            ruling!(
                "Storm Fleet Arsonist",
                "That creature doesn't have to still be on the battlefield."
            );
            let t = &mut TestGame::new(3);
            let g = t.battlefield(P0, "Hill Giant");
            let (b, c) = (zoo(t, P1), zoo(t, P2));
            enters(t, P0, n, 0);
            jump(t, P1);
            attack_as(t, &[(b.bear, pl(P0))], 0);
            end_combat(t);
            enters(t, P0, n, 0);
            next_main(t, P0);
            attack_as(t, &[(g, pl(P1))], 0);
            end_combat(t);
            // (The creature that attacked is gone.)
            vanish(t, g);
            enters(t, P0, "Memnite", 0);
            enters(t, P1, n, 0);
            t.answer_targets(P0, &[pl(P2)]);
            enters_n(t, n, 1);
            offered(t, &[pl(P1), pl(P2)]);
            let all = [c.bear, c.ring, c.seal, c.land, c.jace];
            tap(t, c.ring);
            edicts(t, &[(P2, &all, &[c.land])], &[]);
            next_main(t, P1);
            enters(t, P0, n, 0);
        }),
        // "Siege Monster — When this creature enters, roll a d20. 1—9 | Each player sacrifices a
        // permanent of their choice. 10—19 | Each opponent sacrifices a permanent of their
        // choice. 20 | Each opponent sacrifices two permanents of their choice."
        ("Earth-Cult Elemental", |_, n| {
            cr!("706.3a", "101.4");
            ruling!("Earth-Cult Elemental", "Players decide in turn order, starting with the active player (or the next opponent in turn order if the active player isn't sacrificing anything), which permanent(s) they will sacrifice.");
            let t = &mut TestGame::new(3);
            let a = have_all(t, P0, ["Forest", "Sol Ring"]);
            let b = have_all(t, P1, ["Forest", "Seal of Cleansing", "Memnite"]);
            let c = have_all(t, P2, ["Grizzly Bears", "Jace Beleren", "Memnite"]);
            for id in [a[1], b[0], c[0]] {
                tap(t, id);
            }
            for r in [1, 9, 10, 19, 20] {
                let f = &mut fork(t);
                let e = came(f, n);
                f.g.dice.loaded.push_back(r);
                if r < 10 {
                    let mine: [ObjectId; 3] = [a[0], a[1], e];
                    edicts_here(
                        f,
                        &[(P1, &b, &[b[0]]), (P2, &c, &[c[1]]), (P0, &mine, &[a[1]])],
                        &[],
                    );
                } else if r < 20 {
                    edicts(f, &[(P1, &b, &[b[0]]), (P2, &c, &[c[1]])], &[]);
                } else {
                    let (x, y) = ([b[0], b[2]], [c[1], c[2]]);
                    edicts(f, &[(P1, &b, &x), (P2, &c, &y)], &[]);
                }
                assert_eq!(die_rolls(f), [(P0, 20)], "a d20");
            }
        }),
        // "Exploit. When this creature exploits a creature, each opponent sacrifices a creature
        // of their choice."
        ("Rot-Tide Gargantua", |_, n| {
            cr!("702.110a", "702.110b", "101.4");
            let t = &mut TestGame::new(3);
            let a = zoo(t, P0);
            let (b, c) = (zoo(t, P1), zoo(t, P2));
            let k = soldiers(t, P1);
            {
                // P0 sacrifices nothing.
                let f = &mut fork(t);
                f.enter(P0, n);
                stacked(f, 1, "exploit");
                f.answer_choose(P0, &[]);
                res_here(f, &[]);
            }
            {
                // Another creature exploits one.
                let f = &mut fork(t);
                f.battlefield(P0, n);
                let s = f.battlefield(P0, "Memnite");
                f.enter(P0, "Sidisi's Faithful");
                stacked(f, 1, "exploit");
                f.answer_choose(P0, &[obj(s)]);
                f.resolve();
                stacked(f, 1, "the Faithful's own ability");
                assert!(f.in_graveyard(P0, "Memnite"));
            }
            for itself in [false, true] {
                let f = &mut fork(t);
                let g = f.enter(P0, n);
                stacked(f, 1, "exploit");
                let s = if itself { g } else { a.bear };
                f.answer_choose(P0, &[obj(s)]);
                f.resolve();
                assert!(!f.on_battlefield(s));
                stacked(f, 1, "it exploited a creature");
                edicts(
                    f,
                    &[
                        (P1, &[b.bear, k[0], k[1]], &[k[1]]),
                        (P2, &[c.bear], &[c.bear]),
                    ],
                    &[],
                );
            }
        }),
    ]);
}

#[test]
fn it_enters_and_is_sacrificed_unless() {
    cr!("603.6a", "118.12a", "701.21a");
    cases(&[
        // "Trample. When this creature enters, sacrifice it unless you pay {1} for each card in
        // your hand."
        ("Megatherium", |t, n| {
            cr!("608.2h");
            for _ in 0..3 {
                t.hand(P1, "Forest");
            }
            t.lands(P1, "Wastes", 3);
            t.lands(P0, "Wastes", 2);
            came(t, n);
            {
                // (Nothing in hand: {0}.)
                let f = &mut fork(t);
                res_may(f, true, &[]);
            }
            t.hand(P0, "Forest");
            t.hand(P0, "Forest");
            res_may(&mut fork(t), false, &["Megatherium@0 -> G0"]);
            {
                let f = &mut fork(t);
                f.hand(P0, "Forest");
                res(f, &["Megatherium@0 -> G0"]);
            }
            res_may(t, true, &["2x Wastes@0 tapped"]);
        }),
        // "Flying. When this creature enters, sacrifice it unless you sacrifice two Mountains."
        ("Rathi Dragon", |t, n| {
            t.battlefield(P0, "Forest");
            t.lands(P1, "Mountain", 2);
            let m = t.battlefield(P0, "Mountain");
            came(t, n);
            res(&mut fork(t), &["Rathi Dragon@0 -> G0"]);
            let v = have_all(t, P0, ["Taiga", "Mountain"]);
            res_may(&mut fork(t), false, &["Rathi Dragon@0 -> G0"]);
            may_edicts(t, &[(P0, &[m, v[0], v[1]], &[v[0], v[1]])], &[]);
        }),
        // "Vigilance. When this creature enters, look at the top three cards ... When this
        // creature enters, sacrifice it unless {W} was spent to cast it."
        ("Court Hussar", |t, n| {
            cr!("603.3b");
            ruling!("Court Hussar", "If this enters in a way other than announcing it as a spell, then the appropriate mana can't have been paid, and you'll have to sacrifice it.");
            for (lands, stays) in [
                (Some(["Island", "Island", "Island"]), false),
                (Some(["Island", "Wastes", "Plains"]), true),
                (Some(["Plains", "Island", "Plains"]), true),
                (None, false),
            ] {
                let f = &mut fork(t);
                f.battlefield(P0, "Plains");
                let p = f.named_on_battlefield("Plains")[0];
                tap(f, p);
                if let Some(ls) = lands {
                    for l in ls {
                        f.battlefield(P0, l);
                    }
                    let c = f.hand(P0, n);
                    cast_card_as(f, P0, c, CastMethod::Normal, &[], 0);
                    f.resolve();
                } else {
                    f.enter(P0, n);
                }
                stacked(f, 2, "it entered");
                let mut want = vec!["Filler@L0 -> H0"];
                if !stays {
                    want.push("Court Hussar@0 -> G0");
                }
                res(f, &want);
            }
            t.battlefield(P0, n);
            enters(t, P0, "Memnite", 0);
            enters(t, P0, "Grizzly Bears", 0);
        }),
    ]);
}

#[test]
fn a_permanent_leaves_the_battlefield_and_a_player_sacrifices() {
    cr!("603.6c", "603.10a", "701.21a");
    cases(&[
        // "Enchant creature. When enchanted creature leaves the battlefield, its controller
        // sacrifices a creature of their choice."
        ("Funeral March", |_, n| {
            cr!("608.2h", "608.2d");
            let t = &mut TestGame::new(3);
            for p in [P0, P1] {
                have_all(t, p, ["Hill Giant", "Memnite"]);
            }
            // P2 controls P1's bear.
            let b = t.battlefield(P1, "Grizzly Bears");
            give(t, b, P2);
            let v = have_all(t, P2, ["Hill Giant", "Memnite"]);
            t.battlefield(P2, "Sol Ring");
            let e = t.battlefield(P0, n);
            attach(t, e, b);
            t.settle();
            dying(&mut fork(t), v[0], 0);
            goes(&mut fork(t), e, Zone::Hand(P0), 0);
            for z in [Zone::Exile, Zone::Hand(P1), Zone::Graveyard(P1)] {
                let f = &mut fork(t);
                f.g.move_object(b, z, MoveCause::Effect, None);
                stacked(f, 1, "it left the battlefield");
                edicts(f, &[(P2, &v, &[v[1]])], &[]);
            }
        }),
        // "When you control a Dwarf, sacrifice this creature."
        ("Goblins of the Flarg", |t, n| {
            cr!("603.8");
            let c = t.battlefield(P0, n);
            enters(t, P1, "Dwarven Trader", 0);
            enters(t, P0, "Grizzly Bears", 0);
            {
                // The state counts, not the entering; once while it's on the stack.
                let f = &mut fork(t);
                let d = f.battlefield(P1, "Dwarven Trader");
                give(f, d, P0);
                stacked(f, 1, "P0 controls a Dwarf");
                stacked(f, 1, "it's on the stack");
                counter_top(f);
                stacked(f, 1, "P0 still controls one");
                // It needn't be true as it resolves.
                vanish(f, d);
                res(f, &["Goblins of the Flarg@0 -> G0"]);
            }
            for d in t.named_on_battlefield("Dwarven Trader") {
                vanish(t, d);
            }
            t.battlefield(P0, "Woodland Changeling");
            stacked(t, 1, "every creature type");
            give(t, c, P1);
            res_here(t, &[]);
        }),
        // "When this creature leaves the battlefield, sacrifice a creature."
        ("Servant of Volrath", |t, n| {
            cr!("608.2d");
            let c = t.battlefield(P1, n);
            give(t, c, P0);
            let v = have_all(t, P0, ["Hill Giant", "Memnite"]);
            have_all(t, P1, ["Hill Giant", "Memnite"]);
            t.battlefield(P0, "Sol Ring");
            dying(&mut fork(t), v[0], 0);
            for z in [Zone::Exile, Zone::Hand(P1), Zone::Graveyard(P1)] {
                let f = &mut fork(t);
                f.g.move_object(c, z, MoveCause::Effect, None);
                stacked(f, 1, "it left the battlefield");
                edicts(f, &[(P0, &v, &[v[1]])], &[]);
            }
        }),
        // "When this creature leaves the battlefield, sacrifice a Powerstone."
        ("Horned Stoneseeker", |t, n| {
            cr!("608.2d");
            let c = t.battlefield(P1, n);
            give(t, c, P0);
            let v = have_all(t, P0, ["Sol Ring", "Mightstone's Animation"]);
            for p in [P0, P0, P1] {
                token_named(t, p, "Powerstone");
            }
            let k = all_tokens(t, P0);
            dying(&mut fork(t), v[0], 0);
            for z in [Zone::Exile, Zone::Hand(P1), Zone::Graveyard(P1)] {
                let f = &mut fork(t);
                f.g.move_object(c, z, MoveCause::Effect, None);
                stacked(f, 1, "it left the battlefield");
                edicts(f, &[(P0, &k, &[k[1]])], &[]);
            }
        }),
        // "When Yukora leaves the battlefield, sacrifice all non-Ogre creatures you control."
        ("Yukora, the Prisoner", |t, n| {
            let c = t.battlefield(P1, n);
            give(t, c, P0);
            zoo(t, P0);
            zoo(t, P1);
            t.battlefield(P0, "Gray Ogre");
            let r = t.battlefield(P1, "Memnite");
            give(t, r, P0);
            token(t, P0);
            tap(t, r);
            let s = t.battlefield(P0, "Jedit Ojanen");
            dying(t, s, 0);
            for z in [Zone::Exile, Zone::Hand(P1), Zone::Graveyard(P1)] {
                let f = &mut fork(t);
                f.g.move_object(c, z, MoveCause::Effect, None);
                stacked(f, 1, "it left the battlefield");
                let from = f.asked().len();
                res(
                    f,
                    &[
                        "Grizzly Bears@0 -> G0",
                        "Memnite@0 -> G1",
                        "Soldier Token@0 -> gone",
                    ],
                );
                assert_eq!(choices_since(f, from), []);
            }
        }),
        // "Whenever another creature you control with deathtouch dies, each opponent sacrifices a
        // nontoken creature of their choice."
        ("The Serpent Society", |_, n| {
            cr!("700.4", "101.4");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let (b, d) = (zoo(t, P1), zoo(t, P2));
            soldiers(t, P1);
            let g = t.battlefield(P1, "Hill Giant");
            let theirs = t.battlefield(P1, "Deadly Recluse");
            {
                let f = &mut fork(t);
                die_n(f, theirs, 0);
                let k = f.battlefield(P0, "Grizzly Bears");
                die_n(f, k, 0);
                let k = f.battlefield(P0, "Deadly Recluse");
                goes(f, k, Zone::Exile, 0);
                die_n(f, c, 0);
            }
            let k = t.battlefield(P0, "Watchwolf");
            let e = t.battlefield(P0, "Basilisk Collar");
            attach(t, e, k);
            t.g.recompute();
            die_n(t, k, 1);
            edicts(
                t,
                &[(P1, &[b.bear, g, theirs], &[g]), (P2, &[d.bear], &[d.bear])],
                &[],
            );
            let k = t.battlefield(P1, "Deadly Recluse");
            give(t, k, P0);
            // (In P1's turn.)
            jump(t, P1);
            die_together(t, &[k, c], 1);
        }),
    ]);
}

#[test]
fn a_spell_is_cast_or_a_second_card_drawn_and_a_player_sacrifices() {
    cr!("701.21a");
    cases(&[
        // "Whenever an opponent casts a spell, that player sacrifices a permanent of their choice
        // unless they pay {1}."
        ("Spelltithe Enforcer", |_, n| {
            cr!("118.12a", "608.2d");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            t.lands(P0, "Wastes", 2);
            t.lands(P1, "Wastes", 2);
            casts(t, P0, "Memnite", &[], 0);
            jump(t, P2);
            cast_n(t, P2, "Memnite", &[], 1);
            let c = zoo(t, P2);
            let all = [c.bear, c.ring, c.seal, c.land, c.jace];
            {
                // P2 has no mana: (the Ring and the Forest) tapped.
                let f = &mut fork(t);
                tap(f, c.ring);
                tap(f, c.land);
                let from = f.asked().len();
                f.answer_choose(P2, &[obj(c.seal)]);
                res1(f, &["Seal of Cleansing@2 -> G2"]);
                let mut v = all.to_vec();
                v.sort();
                assert_eq!(choices_since(f, from), [(P2, (1, 1), v)]);
            }
            tap(t, c.ring);
            {
                let f = &mut fork(t);
                let from = f.asked().len();
                f.answer_choose(P2, &[obj(c.jace)]);
                counter_below(f);
                res_who(f, &[(P2, false)], &["Jace Beleren@2 -> G2"]);
                assert_eq!(choices_since(f, from).len(), 1);
            }
            counter_below(t);
            res_who(t, &[(P2, true)], &["Forest@2 tapped"]);
            // Each spell (a red sorcery here).
            cast_n(t, P2, "Lava Spike", &[pl(P0)], 1);
        }),
        // "Noncreature spells you cast cost {2} less to cast. Whenever you cast a noncreature
        // spell, counter that spell unless you sacrifice a creature."
        ("Blood Funnel", |t, n| {
            cr!("118.12a", "701.6a");
            t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            casts(t, P0, "Memnite", &[], 0);
            for m in t.named_on_battlefield("Memnite") {
                vanish(t, m);
            }
            jump(t, P1);
            casts(t, P1, "Divination", &[], 0);
            jump(t, P0);
            cast_n(t, P0, "Leonin Scimitar", &[], 1);
            // Without a creature P0 isn't asked.
            res1(&mut fork(t), &["Leonin Scimitar@S -> G0"]);
            let v = have_all(t, P0, ["Hill Giant", "Memnite"]);
            res1_may(&mut fork(t), false, &["Leonin Scimitar@S -> G0"]);
            let from = t.asked().len();
            t.answer_choose(P0, &[obj(v[1])]);
            res1_may(t, true, &["Memnite@0 -> G0"]);
            assert_eq!(choices_since(t, from), [(P0, (1, 1), v.to_vec())]);
            t.resolve_all();
            assert_eq!(count_named(t, P0, "Leonin Scimitar"), 1);
            cast_n(t, P0, "Divination", &[], 1);
        }),
        // "Deathtouch. Heroic — Whenever you cast a spell that targets this creature, each
        // opponent sacrifices a creature of their choice."
        ("Agent of the Fates", |_, n| {
            cr!("115.9b", "101.4");
            ruling!(
                "Agent of the Fates",
                "Heroic abilities will resolve before the spell that caused them to trigger."
            );
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let a = zoo(t, P0);
            let (b, d) = (zoo(t, P1), zoo(t, P2));
            let g = t.battlefield(P1, "Memnite");
            {
                let f = &mut fork(t);
                let e = f.battlefield(P0, "Leonin Scimitar");
                attach(f, e, a.bear);
                casts(f, P0, "Giant Growth", &[obj(a.bear)], 0);
            }
            casts(t, P0, "Giant Growth", &[obj(a.bear)], 0);
            jump(t, P1);
            casts(t, P1, "Giant Growth", &[obj(c)], 0);
            jump(t, P0);
            // An ability isn't a spell.
            let e = t.battlefield(P0, "Leonin Scimitar");
            t.battlefield(P0, "Wastes");
            act(t, P0, e, "equip", &[obj(c)]).expect("equip");
            stacked(t, 1, "the ability");
            t.resolve_all();
            cast_n(t, P0, "Giant Growth", &[obj(c)], 1);
            counter_below(t);
            edicts(
                t,
                &[(P1, &[b.bear, g], &[g]), (P2, &[d.bear], &[d.bear])],
                &[],
            );
            // An Aura spell too.
            cast_n(t, P0, "Holy Strength", &[obj(c)], 1);
        }),
        // "Flying. Whenever you draw your second card each turn, target opponent sacrifices a
        // nontoken creature of their choice."
        ("M.O.D.O.K., Evil Intellect", |_, n| {
            cr!("603.3d", "608.2d");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            let c = zoo(t, P2);
            let p1_bear = zoo(t, P1).bear;
            soldiers(t, P2);
            let g = t.battlefield(P2, "Memnite");
            draws_n(t, P1, 2, 0);
            draws_n(t, P0, 1, 0);
            t.answer_targets(P0, &[pl(P2)]);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second card");
            offered(t, &[pl(P1), pl(P2)]);
            edicts(t, &[(P2, &[c.bear, g], &[g])], &[]);
            draws_n(t, P0, 2, 0);
            next_main(t, P1);
            draws_n(t, P0, 1, 0);
            t.answer_targets(P0, &[pl(P1)]);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second card of another turn");
            edicts(t, &[(P1, &[p1_bear], &[p1_bear])], &[]);
            // (P0's draw step was the first one.)
            next_main(t, P0);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "and of another one");
        }),
    ]);
}
