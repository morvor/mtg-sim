//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger when a player or
//! a creature does something (attacks, blocks, dies, casts, draws, proliferates, faces a
//! dilemma), and make players gain or lose life, each alone keeping a round-trip card from
//! being verified. Each case counts what triggers for the event and its near misses, and
//! checks every player's life total.

use super::vg6c_common::*;

/// In a three-player game where P0 controls `n`: P0's `a` attacks P1; exactly `k` abilities
/// trigger and stay on the stack.
fn charge_n(t: &mut TestGame, a: &[ObjectId], p: PlayerId, k: usize) {
    let v: Vec<_> = a.iter().map(|a| (*a, pl(p))).collect();
    attack_as(t, &v, k);
}

#[test]
fn something_leaves_the_battlefield() {
    cr!("603.6c", "603.10a", "119.3");
    cases(&[
        // "Whenever a token you control leaves the battlefield, each opponent loses 1 life and
        // you gain 1 life."
        ("Nadier's Nightblade", |_, n| {
            cr!("111.1", "111.7");
            let mut t = three();
            let c = lent(&mut t, n);
            let mine = soldiers(&mut t, P0);
            let theirs = soldiers(&mut t, P1);
            let bears = t.battlefield(P0, "Grizzly Bears");
            dying(&mut t, theirs[0], 0);
            dying(&mut t, bears, 0);
            dying(&mut t, mine[0], 1);
            life_is(&t, &[21, 19, 19]);
            goes(&mut t, mine[1], Zone::Hand(P0), 1);
            life_is(&t, &[22, 18, 18]);
            // A token that P1 owns, in P1's turn, where P1 has the Nightblade back as the ability
            // resolves.
            jump(&mut t, P1);
            give(&mut t, theirs[1], P0);
            destroyed(&mut t, theirs[1]);
            resolves_lost(&mut t, c);
            life_is(&t, &[23, 17, 17]);
            // A token copy of it: both of them see it go.
            let token = token_enters(&mut t, P0, n, 0);
            dying(&mut t, token, 2);
            life_is(&t, &[25, 15, 15]);
            unasked(&t);
        }),
        // "Whenever an artifact you control is put into a graveyard from the battlefield, you may
        // pay {1}. If you do, you gain 1 life."
        ("Tablet of Epityr", |t, n| {
            cr!("118.12");
            let tablet = lent(t, n);
            let a: Vec<_> = (0..3).map(|_| t.battlefield(P0, "Memnite")).collect();
            let theirs = t.battlefield(P1, "Memnite");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let w = t.lands(P0, "Wastes", 3);
            dying(t, theirs, 0);
            dying(t, bears, 0);
            goes(t, a[0], Zone::Exile, 0);
            let c = t.hand(P0, "Memnite");
            t.g.discard(P0, c, None);
            stacked(t, 0, "from a hand");
            t.g.sacrifice(a[1], P0).expect("sacrificed");
            stacked(t, 1, "an artifact was put into a graveyard");
            may_pay(t, true, &w, 1);
            life_is(t, &[21, 20]);
            t.g.destroy(a[2], None);
            stacked(t, 1, "an artifact was put into a graveyard");
            may_pay(t, false, &w, 1);
            life_is(t, &[21, 20]);
            only_may(t, P0, 2);
            // P1's artifact in P1's turn, where P1 has the Tablet back as the ability resolves
            // (and could pay, too); and a token.
            t.lands(P1, "Wastes", 2);
            jump(t, P1);
            let a = lent(t, "Memnite");
            destroyed(t, a);
            give(t, tablet, P1);
            may_pay(t, true, &w, 1);
            give(t, tablet, P0);
            life_is(t, &[22, 20]);
            let gold = new_treasure(t, P0);
            destroyed(t, gold);
            may_pay(t, true, &w, 1);
            life_is(t, &[23, 20]);
            only_may(t, P0, 4);
            // Itself, without mana.
            for l in &w {
                tap(t, *l);
            }
            t.g.destroy(tablet, None);
            stacked(t, 1, "itself");
            t.answer_yes(P0, true);
            t.resolve_all();
            life_is(t, &[23, 20]);
        }),
        // "Whenever another creature or artifact you control is put into a graveyard from the
        // battlefield, each opponent loses 1 life."
        ("Marionette Apprentice", |_, n| {
            let mut t = three();
            let me = lent(&mut t, n);
            let v = [
                "Grizzly Bears",
                "Sol Ring",
                "Memnite",
                "Memnite",
                "Forest",
                "Intangible Virtue",
            ]
            .map(|c| t.battlefield(P0, c));
            let theirs = t.battlefield(P1, "Memnite");
            dying(&mut t, theirs, 0);
            dying(&mut t, v[4], 0);
            dying(&mut t, v[5], 0);
            dying(&mut t, v[0], 1);
            life_is(&t, &[20, 19, 19]);
            dying(&mut t, v[1], 1);
            life_is(&t, &[20, 18, 18]);
            // Once for an artifact creature, and not for leaving otherwise.
            dying(&mut t, v[2], 1);
            life_is(&t, &[20, 17, 17]);
            goes(&mut t, v[3], Zone::Exile, 0);
            let c = t.hand(P0, "Memnite");
            t.g.discard(P0, c, None);
            stacked(&mut t, 0, "from a hand");
            // Tokens; and P1's cards in P1's turn, where P1 has the Apprentice back as the
            // abilities resolve.
            for id in [new_treasure(&mut t, P0), soldiers(&mut t, P0)[0]] {
                dying(&mut t, id, 1);
            }
            life_is(&t, &[20, 15, 15]);
            jump(&mut t, P1);
            for card in ["Sol Ring", "Grizzly Bears"] {
                let id = lent(&mut t, card);
                destroyed(&mut t, id);
                resolves_lost(&mut t, me);
            }
            life_is(&t, &[20, 13, 13]);
            dying(&mut t, me, 0);
            unasked(&t);
        }),
        // Luminous Phantom: "Whenever another creature you control leaves the battlefield, you
        // gain 1 life."
        ("Lunarch Veteran // Luminous Phantom", |t, n| {
            let c = back_face(t, P1, n);
            give(t, c, P0);
            let v = ["Grizzly Bears", "Memnite", "Sol Ring"].map(|c| t.battlefield(P0, c));
            let theirs = t.battlefield(P1, "Memnite");
            dying(t, theirs, 0);
            dying(t, v[2], 0);
            dying(t, v[0], 1);
            life_is(t, &[21, 20]);
            goes(t, v[1], Zone::Hand(P0), 1);
            life_is(t, &[22, 20]);
            // A token; and P1's card in P1's turn, where P1 has the Phantom back as the ability
            // resolves.
            let token = soldiers(t, P0)[0];
            dying(t, token, 1);
            life_is(t, &[23, 20]);
            jump(t, P1);
            let id = lent(t, "Grizzly Bears");
            destroyed(t, id);
            resolves_lost(t, c);
            life_is(t, &[24, 20]);
            goes(t, c, Zone::Hand(P1), 0);
            // Leaving at the same time, it sees the other go.
            let c = back_face(t, P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.destroy_all(vec![c, b], None, false);
            stacked(t, 1, "both at once");
            t.resolve_all();
            life_is(t, &[25, 20]);
            unasked(t);
        }),
        // "Whenever another Zombie you control dies, target opponent loses 1 life."
        ("Diregraf Captain", |_, n| {
            cr!("603.3d", "700.4");
            let mut t = three();
            let c = lent(&mut t, n);
            let v =
                ["Scathe Zombies", "Scathe Zombies", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
            let theirs = t.battlefield(P1, "Scathe Zombies");
            dying(&mut t, theirs, 0);
            dying(&mut t, v[2], 0);
            goes(&mut t, v[0], Zone::Hand(P0), 0);
            aim_at(&mut t, P2);
            dying(&mut t, v[1], 1);
            only_players(&t, &[P1, P2]);
            life_is(&t, &[20, 20, 19]);
            // One of two colors.
            let gold = t.battlefield(P0, "Skullbriar, the Walking Grave");
            aim_at(&mut t, P1);
            dying(&mut t, gold, 1);
            life_is(&t, &[20, 19, 19]);
            // A token; and P1's card, in P1's turn.
            let token = token_enters(&mut t, P0, "Scathe Zombies", 0);
            aim_at(&mut t, P1);
            dying(&mut t, token, 1);
            life_is(&t, &[20, 18, 19]);
            jump(&mut t, P1);
            let id = lent(&mut t, "Scathe Zombies");
            aim_at(&mut t, P2);
            dying(&mut t, id, 1);
            life_is(&t, &[20, 18, 18]);
            dying(&mut t, c, 0);
            unasked(&t);
        }),
        // "Whenever one or more land cards are put into your graveyard from anywhere, you gain 2
        // life."
        ("Titania, Voice of Gaea", |t, n| {
            cr!("108.2b", "603.2c");
            let c = lent(t, n);
            let f = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Forest");
            dying(t, theirs, 0);
            dying(t, f, 1);
            life_is(t, &[22, 20]);
            // Two at once: once.
            let v = ["Forest", "Desert"].map(|c| (P0, t.hand(P0, c)));
            t.g.discard_together(&v, None);
            stacked(t, 1, "two land cards were discarded");
            t.resolve_all();
            life_is(t, &[24, 20]);
            let bears = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, bears, None);
            stacked(t, 0, "a nonland card");
            // A land card that goes elsewhere.
            let f = t.battlefield(P0, "Forest");
            goes(t, f, Zone::Hand(P0), 0);
            // From a library.
            let f = t.library_top(P0, "Forest");
            t.g.move_object(f, Zone::Graveyard(P0), MoveCause::Mill, None);
            stacked(t, 1, "from the library");
            t.resolve_all();
            life_is(t, &[26, 20]);
            // Your card, though an opponent controlled it.
            let f = t.battlefield(P0, "Forest");
            give(t, f, P1);
            dying(t, f, 1);
            let f = t.battlefield(P1, "Forest");
            give(t, f, P0);
            dying(t, f, 0);
            life_is(t, &[28, 20]);
            // A token isn't a card.
            let token = token_enters(t, P0, "Dryad Arbor", 0);
            dying(t, token, 0);
            // A green card, in P1's turn, where P1 has Titania back as the ability resolves.
            jump(t, P1);
            let arbor = t.battlefield(P0, "Dryad Arbor");
            destroyed(t, arbor);
            resolves_lost(t, c);
            life_is(t, &[30, 20]);
            unasked(t);
        }),
    ]);
}

#[test]
fn another_permanent_enters() {
    cr!("603.6a", "119.3");
    cases(&[
        // "Whenever another colorless creature you control enters, target opponent loses 1 life."
        ("Flayer Drone", |_, n| {
            cr!("603.3d", "702.114a", "105.2c");
            let mut t = three();
            // It's colorless itself.
            enters(&mut t, P0, n, 0);
            enters(&mut t, P0, "Grizzly Bears", 0);
            enters(&mut t, P0, "Isamaru, Hound of Konda", 0);
            enters(&mut t, P0, "Sol Ring", 0);
            enters(&mut t, P1, "Memnite", 0);
            aim_at(&mut t, P2);
            enters(&mut t, P0, "Memnite", 1);
            only_players(&t, &[P1, P2]);
            life_is(&t, &[20, 20, 19]);
            aim_at(&mut t, P1);
            enters(&mut t, P0, "Culling Drone", 1);
            life_is(&t, &[20, 19, 19]);
            // A token; and P1's card, in P1's turn.
            aim_at(&mut t, P1);
            token_enters(&mut t, P0, "Memnite", 1);
            aim_at(&mut t, P2);
            borrowed(&mut t, "Memnite", 1);
            t.resolve_all();
            life_is(&t, &[20, 18, 18]);
            unasked(&t);
        }),
        // "Whenever another creature you control enters, you gain 1 life and get {E} (an energy
        // counter)."
        ("Guide of Souls", |t, n| {
            cr!("107.14", "122.1");
            let c = enters_lent(t, n);
            stacked(t, 0, "it entered");
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Memnite", 0);
            enters(t, P0, "Grizzly Bears", 1);
            enters(t, P0, "Memnite", 1);
            life_is(t, &[22, 20]);
            assert_eq!([P0, P1].map(|p| energy(t, p)), [2, 0]);
            // A token; and P1's creature in P1's turn, where P1 has both cards back as the
            // ability resolves.
            token_enters(t, P0, "Memnite", 1);
            borrowed(t, "Memnite", 1);
            resolves_lost(t, c);
            life_is(t, &[24, 20]);
            assert_eq!([P0, P1].map(|p| energy(t, p)), [4, 0]);
            unasked(t);
        }),
        // "Whenever another creature you control enters, you lose 1 life and add {B}."
        ("Davvol, Evincar of Rath", |t, n| {
            cr!("106.4", "605.5a");
            let c = enters_lent(t, n);
            stacked(t, 0, "it entered");
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Memnite", 0);
            enters(t, P0, "Grizzly Bears", 1);
            life_is(t, &[19, 20]);
            let mana = |t: &TestGame, p| {
                let m = &t.g.player(p).mana_pool;
                (m.total(), m.count(ManaType::B))
            };
            assert_eq!([mana(t, P0), mana(t, P1)], [(1, 1), (0, 0)]);
            enters(t, P0, "Memnite", 1);
            life_is(t, &[18, 20]);
            assert_eq!(mana(t, P0), (2, 2));
            // A token; and P1's creature in P1's turn, where P1 has both cards back as the
            // ability resolves.
            token_enters(t, P0, "Memnite", 1);
            life_is(t, &[17, 20]);
            t.g.player_mut(P0).mana_pool.empty();
            borrowed(t, "Memnite", 1);
            resolves_lost(t, c);
            life_is(t, &[16, 20]);
            assert_eq!([mana(t, P0), mana(t, P1)], [(1, 1), (0, 0)]);
            unasked(t);
        }),
        // "Whenever this creature or another Ally you control enters, you may have target player
        // lose life equal to the number of Allies you control."
        ("Hagra Diabolist", |_, n| {
            cr!("603.3d", "603.5", "608.2h");
            ruling!(
                "Hagra Diabolist",
                "counts the number of Allies you control as it resolves"
            );
            let mut t = three();
            t.battlefield(P0, "Expedition Envoy");
            t.battlefield(P1, "Expedition Envoy");
            aim_at(&mut t, P2);
            let c = enters_lent(&mut t, n);
            stacked(&mut t, 1, "it entered");
            only_players(&t, &[P0, P1, P2]);
            lent(&mut t, "Expedition Envoy");
            t.answer_yes(P0, true);
            t.resolve_all();
            life_is(&t, &[20, 20, 17]);
            enters(&mut t, P0, "Grizzly Bears", 0);
            enters(&mut t, P1, "Expedition Envoy", 0);
            aim_at(&mut t, P1);
            t.answer_yes(P0, true);
            enters(&mut t, P0, "Expedition Envoy", 1);
            life_is(&t, &[20, 16, 17]);
            aim_at(&mut t, P1);
            t.answer_yes(P0, false);
            enters(&mut t, P0, "Expedition Envoy", 1);
            life_is(&t, &[20, 16, 17]);
            // A token: P0 controls the Diabolist, four Envoys, the token and what it copied.
            aim_at(&mut t, P2);
            t.answer_yes(P0, true);
            token_enters(&mut t, P0, "Expedition Envoy", 1);
            life_is(&t, &[20, 16, 10]);
            // P1's Ally of two colors enters tapped under P0's control in P1's turn, and P1 has
            // it and the Diabolist back as the ability resolves: P0 controls five Allies, P1 four.
            t.battlefield(P1, "Imposing Sovereign");
            aim_at(&mut t, P1);
            t.answer_yes(P0, true);
            borrowed(&mut t, "Veteran Warleader", 1);
            resolves_lost(&mut t, c);
            life_is(&t, &[20, 11, 10]);
            only_may(&t, P0, 5);
        }),
        // "Whenever this creature or another artifact you control enters, each opponent loses 1
        // life and you gain 1 life."
        ("Pactdoll Terror", |_, n| {
            let mut t = three();
            let c = enters_lent(&mut t, n);
            stacked(&mut t, 1, "it entered");
            t.resolve_all();
            life_is(&t, &[21, 19, 19]);
            enters(&mut t, P0, "Grizzly Bears", 0);
            enters(&mut t, P1, "Sol Ring", 0);
            enters(&mut t, P0, "Sol Ring", 1);
            life_is(&t, &[22, 18, 18]);
            token_enters(&mut t, P0, "Memnite", 1);
            life_is(&t, &[23, 17, 17]);
            // P1's artifact of two colors enters tapped under P0's control in P1's turn, and P1
            // has it and the Terror back as the ability resolves.
            t.battlefield(P1, "Imposing Sovereign");
            borrowed(&mut t, "Tidehollow Strix", 1);
            resolves_lost(&mut t, c);
            life_is(&t, &[24, 16, 16]);
            unasked(&t);
        }),
        // "Harbinger of Despair — Whenever this creature or another nontoken artifact you
        // control is put into a graveyard from the battlefield or is put into exile from the
        // battlefield, target opponent loses 1 life and you gain 1 life."
        ("Psychomancer", |_, n| {
            cr!("603.6c", "603.10a", "603.3d");
            let mut t = three();
            let c = lent(&mut t, n);
            let v =
                ["Memnite", "Memnite", "Memnite", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
            let theirs = t.battlefield(P1, "Memnite");
            let theirs2 = t.battlefield(P1, "Memnite");
            cast_resolve(&mut t, P0, "Gleaming Barrier", &[]);
            let wall = t.named_on_battlefield("Gleaming Barrier")[0];
            dying(&mut t, theirs, 0);
            goes(&mut t, theirs2, Zone::Exile, 0);
            dying(&mut t, v[3], 0);
            goes(&mut t, v[0], Zone::Hand(P0), 0);
            aim_at(&mut t, P2);
            dying(&mut t, v[1], 1);
            only_players(&t, &[P1, P2]);
            life_is(&t, &[21, 20, 19]);
            aim_at(&mut t, P1);
            goes(&mut t, v[2], Zone::Exile, 1);
            life_is(&t, &[22, 19, 19]);
            // A token (the Barrier's Treasure) isn't nontoken.
            aim_at(&mut t, P1);
            t.answer_targets(P0, &[pl(P1)]);
            dying(&mut t, wall, 1 + 1);
            let treasure = all_tokens(&t, P0)[0];
            t.clear_answers();
            life_is(&t, &[23, 18, 19]);
            dying(&mut t, treasure, 0);
            cast_resolve(&mut t, P0, "Strike It Rich", &[]);
            let treasure = all_tokens(&t, P0)[0];
            goes(&mut t, treasure, Zone::Exile, 0);
            let bears = t.battlefield(P0, "Grizzly Bears");
            goes(&mut t, bears, Zone::Exile, 0);
            let ring = t.hand(P0, "Sol Ring");
            goes(&mut t, ring, Zone::Exile, 0);
            life_is(&t, &[23, 18, 19]);
            // Tapped artifacts of two colors, P1's, there since the last turn, in P1's turn,
            // where P1 has the Psychomancer back as the abilities resolve; and P1's token.
            let v = [0, 1].map(|_| lent(&mut t, "Tidehollow Strix"));
            for id in v {
                tap(&mut t, id);
            }
            let gold = [0, 1].map(|_| new_treasure(&mut t, P1));
            for id in gold {
                give(&mut t, id, P0);
            }
            next_main(&mut t, P1);
            dying(&mut t, gold[0], 0);
            goes(&mut t, gold[1], Zone::Exile, 0);
            aim_at(&mut t, P2);
            destroyed(&mut t, v[0]);
            resolves_lost(&mut t, c);
            life_is(&t, &[24, 18, 18]);
            aim_at(&mut t, P1);
            moves_only(&mut t, v[1], Zone::Exile);
            stacked(&mut t, 1, "it was exiled");
            resolves_lost(&mut t, c);
            life_is(&t, &[25, 17, 18]);
            aim_at(&mut t, P2);
            goes(&mut t, c, Zone::Exile, 1);
            life_is(&t, &[26, 17, 17]);
            aim_at(&mut t, P2);
            let c = t.battlefield(P0, n);
            dying(&mut t, c, 1);
            life_is(&t, &[27, 17, 16]);
            unasked(&t);
            // A token copy of it is "this creature". (What it copied is exiled: two abilities.)
            for exiled in [false, true] {
                let mut t = three();
                let token = token_enters(&mut t, P0, n, 0);
                stacked(&mut t, 2, "the nontoken one was exiled");
                t.resolve_all();
                let before = lives(&t);
                aim_at(&mut t, P1);
                if exiled {
                    goes(&mut t, token, Zone::Exile, 1);
                } else {
                    dying(&mut t, token, 1);
                }
                assert_eq!(lives(&t), [before[0] + 1, before[1] - 1, before[2]]);
            }
        }),
    ]);
}

#[test]
fn an_opponent_does_something() {
    cr!("603.2", "119.3");
    cases(&[
        // "Whenever an Island an opponent controls becomes tapped, you may gain 1 life."
        ("Thoughtleech", |_, n| {
            cr!("603.2e", "603.5", "701.26a", "305.7");
            let mut t = three();
            // A token that Spreading Seas makes an Island.
            let arbor = token_enters(&mut t, P1, "Dryad Arbor", 0);
            let seas = t.battlefield(P1, "Spreading Seas");
            attach(&mut t, seas, arbor);
            let c = lent(&mut t, n);
            let mine = t.battlefield(P0, "Island");
            let f = t.battlefield(P1, "Forest");
            let i = t.battlefield(P1, "Tropical Island");
            let j = t.battlefield(P2, "Island");
            for (l, k) in [(mine, 0), (f, 0)] {
                t.g.tap(l);
                stacked(&mut t, k, "a land became tapped");
            }
            t.answer_yes(P0, true);
            t.g.tap(i);
            stacked(&mut t, 1, "an opponent's Island became tapped");
            t.resolve_all();
            life_is(&t, &[21, 20, 20]);
            // It's already tapped; untapping isn't it either.
            t.g.tap(i);
            t.g.untap(i);
            stacked(&mut t, 0, "it didn't become tapped");
            t.answer_yes(P0, false);
            t.g.tap(j);
            stacked(&mut t, 1, "an opponent's Island became tapped");
            t.resolve_all();
            life_is(&t, &[21, 20, 20]);
            // In P1's turn, where P1 has the enchantment back as the ability resolves.
            jump(&mut t, P1);
            t.answer_yes(P0, true);
            t.g.tap(arbor);
            stacked(&mut t, 1, "an opponent's Island became tapped");
            resolves_lost(&mut t, c);
            life_is(&t, &[22, 20, 20]);
            only_may(&t, P0, 3);
        }),
        // "Whenever an opponent casts a creature spell, that player loses 2 life unless they pay
        // {2}."
        ("Isolation Cell", |_, n| {
            cr!("118.12a");
            let mut t = three();
            t.battlefield(P0, n);
            for p in [P0, P1, P2] {
                t.lands(p, "Wastes", 4);
            }
            let tap2 = |t: &TestGame| [P0, P1, P2].map(|p| tapped_named(t, p, "Wastes"));
            casts(&mut t, P0, "Memnite", &[], 0);
            casts_on_turn(&mut t, P2, "Sol Ring", &[], 0);
            t.resolve_all();
            let before = tap2(&t);
            casts_on_turn(&mut t, P2, "Memnite", &[], 1);
            t.answer_yes(P2, true);
            t.resolve();
            assert_eq!(tap2(&t), [before[0], before[1], before[2] + 2]);
            t.resolve_all();
            life_is(&t, &[20, 20, 20]);
            casts_on_turn(&mut t, P1, "Memnite", &[], 1);
            t.answer_yes(P1, false);
            t.resolve_all();
            assert_eq!(tap2(&t), [before[0], before[1], before[2] + 2]);
            life_is(&t, &[20, 18, 20]);
            assert_eq!([P0, P1, P2].map(|p| asked_yes(&t, p)), [0, 1, 1]);
            // {1} isn't enough.
            for x in t.g.battlefield.clone() {
                tap(&mut t, x);
            }
            t.battlefield(P2, "Wastes");
            casts_on_turn(&mut t, P2, "Memnite", &[], 1);
            t.answer_yes(P2, true);
            t.resolve_all();
            life_is(&t, &[20, 18, 18]);
            // Not in their own turn: only they are asked.
            t.lands(P1, "Wastes", 2);
            t.lands(P2, "Wastes", 2);
            cast_n(&mut t, P1, "Ambush Viper", &[], 1);
            t.answer_yes(P1, false);
            t.resolve_all();
            life_is(&t, &[20, 16, 18]);
            assert_eq!([P0, P1, P2].map(|p| asked_yes(&t, p)), [0, 2, 1]);
        }),
        // "Whenever an opponent casts a spell with mana value 2 or less, you gain 2 life."
        ("Solarium Sentry", |t, n| {
            cr!("202.3");
            let c = lent(t, n);
            casts(t, P0, "Shock", &[pl(P0)], 0);
            life_is(t, &[18, 20]);
            casts_on_turn(t, P1, "Gray Ogre", &[], 0);
            t.resolve_all();
            casts_on_turn(t, P1, "Night's Whisper", &[], 1);
            t.resolve();
            life_is(t, &[20, 20]);
            t.resolve_all();
            casts_on_turn(t, P1, "Memnite", &[], 1);
            t.resolve_all();
            life_is(t, &[22, 18]);
            jump(t, P0);
            casts(t, P1, "Shock", &[pl(P1)], 1);
            life_is(t, &[24, 16]);
            cast_n(t, P1, "Shock", &[pl(P1)], 1);
            resolves_lost(t, c);
            life_is(t, &[26, 14]);
            unasked(t);
        }),
        // "When this enchantment enters, exile target creature an opponent controls with mana
        // value 3 or less until this enchantment leaves the battlefield. Whenever an opponent
        // casts a Vampire spell with the same name as a card exiled with this enchantment, you
        // gain 2 life."
        ("Circle of Confinement", |_, n| {
            cr!("201.2a", "607.2a");
            let mut t = three();
            let v = t.battlefield(P1, "Falkenrath Reaver");
            aim(&mut t, v);
            let c = enters_lent(&mut t, n);
            stacked(&mut t, 1, "it entered");
            t.resolve_all();
            assert_eq!(t.zone(v), Zone::Exile);
            // Another Vampire, exiled otherwise.
            t.exile(P1, "Highborn Vampire");
            casts_on_turn(&mut t, P1, "Highborn Vampire", &[], 0);
            t.resolve_all();
            // One is on the battlefield, too.
            casts_on_turn(&mut t, P1, "Highborn Vampire", &[], 0);
            t.resolve_all();
            // Yours.
            casts_on_turn(&mut t, P0, "Falkenrath Reaver", &[], 0);
            t.resolve_all();
            // P1 has the enchantment back as the ability resolves.
            casts_on_turn(&mut t, P2, "Falkenrath Reaver", &[], 1);
            resolves_lost(&mut t, c);
            life_is(&t, &[22, 20, 20]);
            // Another one in the same turn.
            cast_n(&mut t, P2, "Falkenrath Reaver", &[], 1);
            t.resolve_all();
            life_is(&t, &[24, 20, 20]);
            // The same name, but not a Vampire.
            let b = t.battlefield(P2, "Grizzly Bears");
            aim(&mut t, b);
            enters(&mut t, P0, n, 1);
            casts_on_turn(&mut t, P1, "Grizzly Bears", &[], 0);
            t.resolve_all();
            life_is(&t, &[24, 20, 20]);
            // A Vampire of two colors.
            let v = t.battlefield(P2, "Tithe Drinker");
            aim(&mut t, v);
            enters(&mut t, P0, n, 1);
            casts_on_turn(&mut t, P1, "Tithe Drinker", &[], 1);
            t.resolve_all();
            life_is(&t, &[26, 20, 20]);
            unasked(&t);
        }),
        // "Whenever an opponent casts a white spell, that player loses 1 life and you gain 1
        // life."
        ("Yawgmoth's Edict", |_, n| {
            cr!("105.2");
            let mut t = three();
            let c = lent(&mut t, n);
            casts(&mut t, P0, "Savannah Lions", &[], 0);
            casts_on_turn(&mut t, P2, "Gray Ogre", &[], 0);
            t.resolve_all();
            casts_on_turn(&mut t, P2, "Boros Swiftblade", &[], 1);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "before the spell");
            life_is(&t, &[21, 20, 19]);
            t.resolve_all();
            // Not in their own turn; and P1 has the enchantment back as the ability resolves.
            cast_n(&mut t, P1, "Raise the Alarm", &[], 1);
            resolves_lost(&mut t, c);
            life_is(&t, &[22, 19, 19]);
            unasked(&t);
        }),
        // "Whenever an opponent casts their first noncreature spell each turn, that player loses
        // life equal to that spell's mana value."
        ("The Frightful Four", |_, n| {
            cr!("202.3", "608.2i");
            let mut t = three();
            // The first one was cast before it was there: the second isn't the first.
            casts_on_turn(&mut t, P2, "Sol Ring", &[], 0);
            t.resolve_all();
            t.battlefield(P0, n);
            casts(&mut t, P2, "Divination", &[], 0);
            next_main(&mut t, P0);
            casts(&mut t, P0, "Divination", &[], 0);
            // A creature spell first doesn't matter.
            casts_on_turn(&mut t, P2, "Memnite", &[], 0);
            t.resolve_all();
            casts_on_turn(&mut t, P2, "Divination", &[], 1);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "before the spell");
            life_is(&t, &[20, 20, 17]);
            t.resolve_all();
            casts_on_turn(&mut t, P2, "Divination", &[], 0);
            t.resolve_all();
            // Another opponent's first one.
            cast_n(&mut t, P1, "Raise the Alarm", &[], 1);
            t.resolve_all();
            life_is(&t, &[20, 18, 17]);
            next_main(&mut t, P2);
            casts(&mut t, P2, "Gray Ogre", &[], 0);
            casts(&mut t, P2, "Sol Ring", &[], 1);
            life_is(&t, &[20, 18, 16]);
            unasked(&t);
        }),
    ]);
}

#[test]
fn you_cast_a_spell() {
    cr!("603.2", "601.2i", "119.3");
    cases(&[
        // "Whenever you cast a black spell or a Swamp you control enters, you gain 1 life."
        ("Staff of the Death Magus", |t, n| {
            cr!("603.6a", "105.2");
            ruling!(
                "Staff of the Death Magus",
                "any land with the appropriate basic land type"
            );
            ruling!(
                "Staff of the Death Magus",
                "Most nonbasic lands don’t have basic land types"
            );
            let s = grasped(t, "Terminate");
            jump(t, P0);
            let c = lent(t, n);
            casts(t, P0, "Divination", &[], 0);
            p1_casts(t, "Night's Whisper", &[], 0);
            enters(t, P0, "Scathe Zombies", 0);
            enters(t, P0, "Forest", 0);
            enters(t, P0, "Caves of Koilos", 0);
            enters(t, P1, "Swamp", 0);
            life_is(t, &[20, 18]);
            cast_n(t, P0, "Scathe Zombies", &[], 1);
            t.resolve();
            life_is(t, &[21, 18]);
            t.resolve_all();
            enters(t, P0, "Underground Sea", 1);
            life_is(t, &[22, 18]);
            // P1's cards in P1's turn, an instant of two colors and a land; P1 has the Staff back
            // as the abilities resolve.
            jump(t, P1);
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.lands(P0, "Badlands", 2);
            cast_card_as(t, P0, s, CastMethod::Normal, &[obj(bears)], 1);
            resolves_lost(t, c);
            life_is(t, &[23, 18]);
            borrowed(t, "Swamp", 1);
            resolves_lost(t, c);
            life_is(t, &[24, 18]);
            // A token that's a Swamp as it enters: each land is one (Urborg).
            t.battlefield(P1, "Urborg, Tomb of Yawgmoth");
            token_enters(t, P0, "Dryad Arbor", 1);
            life_is(t, &[25, 18]);
            unasked(t);
        }),
        // "Whenever you cast a blue spell or an Island you control enters, you gain 1 life."
        ("Staff of the Mind Magus", |t, n| {
            cr!("603.6a", "105.2");
            ruling!(
                "Staff of the Mind Magus",
                "any land with the appropriate basic land type"
            );
            let c = lent(t, n);
            casts(t, P0, "Gray Ogre", &[], 0);
            p1_casts(t, "Divination", &[], 0);
            enters(t, P0, "Wandering Ones", 0);
            enters(t, P0, "Forest", 0);
            enters(t, P1, "Island", 0);
            life_is(t, &[20, 20]);
            cast_n(t, P0, "Divination", &[], 1);
            t.resolve();
            life_is(t, &[21, 20]);
            t.resolve_all();
            enters(t, P0, "Tropical Island", 1);
            life_is(t, &[22, 20]);
            // P1's cards in P1's turn, an instant of two colors and a land; P1 has the Staff back
            // as the abilities resolve.
            let s = grasped(t, "Recoil");
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.lands(P0, "Underground Sea", 3);
            cast_card_as(t, P0, s, CastMethod::Normal, &[obj(bears)], 1);
            resolves_lost(t, c);
            life_is(t, &[23, 20]);
            borrowed(t, "Island", 1);
            resolves_lost(t, c);
            life_is(t, &[24, 20]);
            // A token that's an Island as it enters: all lands are.
            t.battlefield(P1, "Stormtide Leviathan");
            let arbor = t.battlefield(P0, "Dryad Arbor");
            // (The blue spell isn't cast by the player who controls the Staff.)
            give(t, c, P1);
            cast_n(t, P0, "Cackling Counterpart", &[obj(arbor)], 0);
            give(t, c, P0);
            t.resolve();
            stacked(t, 1, "a token that's an Island entered");
            t.resolve_all();
            life_is(t, &[25, 20]);
            unasked(t);
        }),
        // "Heroic — Whenever you cast a spell that targets this creature, each opponent loses 1
        // life. You gain life equal to the life lost this way."
        ("Tormented Hero", |_, n| {
            cr!("608.2c", "601.2c");
            ruling!(
                "Tormented Hero",
                "Heroic abilities will resolve before the spell that caused them to trigger"
            );
            let mut t = three();
            let c = lent(&mut t, n);
            let b = board(&mut t);
            casts(&mut t, P0, "Giant Growth", &[obj(b.mine)], 0);
            casts(&mut t, P1, "Giant Growth", &[obj(c)], 0);
            casts(&mut t, P0, "Divination", &[], 0);
            let tim = t.battlefield(P0, "Samite Healer");
            act(&mut t, P0, tim, "prevent", &[obj(c)]).expect("its ability");
            stacked(&mut t, 1, "an ability isn't a spell");
            t.resolve_all();
            life_is(&t, &[20, 20, 20]);
            cast_n(&mut t, P0, "Giant Growth", &[obj(c)], 1);
            t.resolve();
            assert_eq!(t.stack_len(), 1);
            life_is(&t, &[22, 19, 19]);
            assert_eq!(life_moved(&t), [(2, 0), (0, 1), (0, 1)]);
            t.resolve_all();
            casts(&mut t, P0, "Giant Growth", &[obj(c)], 1);
            life_is(&t, &[24, 18, 18]);
            // P1's card of two colors in P1's turn, where P1 has the Hero back as the ability
            // resolves.
            let s = grasped(&mut t, "Colossal Might");
            t.lands(P0, "Taiga", 2);
            cast_card_as(&mut t, P0, s, CastMethod::Normal, &[obj(c)], 1);
            resolves_lost(&mut t, c);
            life_is(&t, &[26, 17, 17]);
            unasked(&t);
        }),
        // "Whenever you cast a Spirit or Arcane spell, target opponent loses 1 life and you gain
        // 1 life."
        ("Thief of Hope", |_, n| {
            cr!("603.3d", "205.3m");
            let mut t = three();
            let c = lent(&mut t, n);
            no_spiritcraft(&mut t);
            aim_at(&mut t, P2);
            cast_n(&mut t, P0, "Reach Through Mists", &[], 1);
            only_players(&t, &[P1, P2]);
            t.resolve();
            life_is(&t, &[21, 20, 19]);
            t.resolve_all();
            aim_at(&mut t, P1);
            casts(&mut t, P0, "Wandering Ones", &[], 1);
            life_is(&t, &[22, 19, 19]);
            // P1's cards, the second of two colors, in P1's turn, where P1 has the Thief back as
            // the abilities resolve.
            for (card, land, k, p) in [
                ("Reach Through Mists", "Island", 1, P2),
                ("Empyrean Eagle", "Tundra", 3, P1),
            ] {
                let s = grasped(&mut t, card);
                t.lands(P0, land, k);
                aim_at(&mut t, p);
                cast_it(&mut t, s, 1);
                resolves_lost(&mut t, c);
            }
            life_is(&t, &[24, 18, 18]);
            unasked(&t);
        }),
        // "Whenever you cast an artifact spell, you may pay {1}. If you do, you gain 3 life."
        ("Lifesmith", |t, n| {
            cr!("118.12");
            let c = lent(t, n);
            casts(t, P0, "Gray Ogre", &[], 0);
            p1_casts(t, "Sol Ring", &[], 0);
            enters(t, P0, "Sol Ring", 0);
            let w = t.lands(P0, "Wastes", 2);
            casts_on_turn(t, P0, "Ornithopter", &[], 1);
            may_pay(t, true, &w, 1);
            life_is(t, &[23, 20]);
            t.resolve_all();
            casts_on_turn(t, P0, "Ornithopter", &[], 1);
            may_pay(t, false, &w, 1);
            life_is(t, &[23, 20]);
            t.resolve_all();
            only_may(t, P0, 2);
            // P1's card of two colors in P1's turn, where P1 has Lifesmith back as the ability
            // resolves.
            let s = grasped(t, "Tidehollow Strix");
            t.lands(P0, "Underground Sea", 2);
            cast_it(t, s, 1);
            for l in t.g.battlefield.clone() {
                tap(t, l);
            }
            let w = t.lands(P0, "Wastes", 1);
            give(t, c, P1);
            may_pay(t, true, &w, 1);
            give(t, c, P0);
            t.resolve_all();
            life_is(t, &[26, 20]);
            for l in t.g.battlefield.clone() {
                tap(t, l);
            }
            casts_on_turn(t, P0, "Ornithopter", &[], 1);
            may_pay(t, true, &w, 0);
            life_is(t, &[26, 20]);
        }),
        // "Repartee — Whenever you cast an instant or sorcery spell that targets a creature, each
        // opponent loses 1 life and you gain 1 life."
        ("Melancholic Poet", |_, n| {
            cr!("601.2c");
            ruling!(
                "Melancholic Poet",
                "It resolves even if that spell is countered or otherwise leaves the stack"
            );
            let mut t = three();
            let c = lent(&mut t, n);
            let b = board(&mut t);
            casts(&mut t, P0, "Lava Spike", &[pl(P0)], 0);
            casts(&mut t, P0, "Pacifism", &[obj(b.theirs)], 0);
            casts(&mut t, P1, "Giant Growth", &[obj(b.mine)], 0);
            let dead = t.graveyard(P0, "Grizzly Bears");
            casts(&mut t, P0, "Disentomb", &[obj(dead)], 0);
            life_is(&t, &[17, 20, 20]);
            let s = cast_n(&mut t, P0, "Giant Growth", &[obj(b.theirs)], 1);
            t.g.counter(s, None);
            t.resolve_all();
            life_is(&t, &[18, 19, 19]);
            casts(&mut t, P0, "Flame Slash", &[obj(b.theirs)], 1);
            life_is(&t, &[19, 18, 18]);
            // The Poet itself; and a token.
            casts(&mut t, P0, "Giant Growth", &[obj(c)], 1);
            let token = soldiers(&mut t, P2)[0];
            casts(&mut t, P0, "Giant Growth", &[obj(token)], 1);
            life_is(&t, &[21, 16, 16]);
            // P1's card of two colors in P1's turn, where P1 has the Poet back as the ability
            // resolves.
            let s = grasped(&mut t, "Colossal Might");
            t.lands(P0, "Taiga", 2);
            cast_card_as(&mut t, P0, s, CastMethod::Normal, &[obj(b.mine)], 1);
            resolves_lost(&mut t, c);
            life_is(&t, &[22, 15, 15]);
            let s = grasped(&mut t, "Flame Slash");
            t.lands(P0, "Mountain", 1);
            cast_card_as(&mut t, P0, s, CastMethod::Normal, &[obj(b.mine)], 1);
            t.resolve_all();
            life_is(&t, &[23, 14, 14]);
            unasked(&t);
        }),
    ]);
}

#[test]
fn you_do_something() {
    cr!("603.2", "119.3");
    cases(&[
        // "Whenever you activate a loyalty ability, you gain 1 life. You may play an additional
        // land this turn."
        ("Way of the Paradox", |t, n| {
            cr!("606.2", "305.2", "602.2");
            let c = lent(t, n);
            let jace = t.battlefield(P0, "Jace Beleren");
            let theirs = t.battlefield(P1, "Jace Beleren");
            let tim = t.battlefield(P0, "Prodigal Sorcerer");
            jump(t, P1);
            act(t, P1, theirs, "each player draws", &[]).expect("a loyalty ability");
            stacked(t, 1, "an opponent's");
            t.resolve_all();
            jump(t, P0);
            act(t, P0, tim, "1 damage", &[pl(P1)]).expect("its ability");
            stacked(t, 1, "not a loyalty ability");
            t.resolve_all();
            plays_n(t, "Forest", 0);
            let second = t.hand(P0, "Forest");
            assert!(t.play_land(P0, second).is_err(), "one land a turn");
            act(t, P0, jace, "each player draws", &[]).expect("a loyalty ability");
            stacked(t, 2, "you activated a loyalty ability");
            t.resolve();
            assert_eq!(t.stack_len(), 1, "before the loyalty ability");
            life_is(t, &[21, 19]);
            t.resolve_all();
            t.play_land(P0, second).expect("an additional land");
            let third = t.hand(P0, "Forest");
            assert!(t.play_land(P0, third).is_err(), "only one more");
            let vraska = t.battlefield(P0, "Vraska, Relic Seeker");
            act(t, P0, vraska, "Pirate", &[]).expect("a loyalty ability");
            stacked(t, 2, "another loyalty ability");
            t.resolve_all();
            life_is(t, &[22, 19]);
            t.advance_to(P0, Step::PostcombatMain);
            t.play_land(P0, third).expect("one more");
            let third = t.hand(P0, "Forest");
            assert!(t.play_land(P0, third).is_err(), "only one more");
            // In P1's turn with P1's planeswalker, and P1 has the enchantment back as the ability
            // resolves: the additional land isn't P1's.
            next_main(t, P1);
            let emperor = enters_lent(t, "The Wandering Emperor");
            act(t, P0, emperor, "Samurai", &[]).expect("a loyalty ability");
            stacked(t, 2, "you activated a loyalty ability");
            resolves_lost(t, c);
            life_is(t, &[23, 19]);
            let lands = [0, 1].map(|_| t.hand(P1, "Forest"));
            t.play_land(P1, lands[0]).expect("the land for the turn");
            assert!(t.play_land(P1, lands[1]).is_err());
            // Only this turn.
            next_main(t, P0);
            t.play_land(P0, third).expect("the land for the turn");
            let land = t.hand(P0, "Forest");
            assert!(t.play_land(P0, land).is_err());
            // A tapped planeswalker from an earlier turn.
            tap(t, vraska);
            act(t, P0, vraska, "Pirate", &[]).expect("a loyalty ability");
            stacked(t, 2, "another loyalty ability");
            t.resolve_all();
            life_is(t, &[24, 19]);
            // Not in P0's next turn either, though P0 has had the enchantment all the while.
            next_main(t, P0);
            t.play_land(P0, land).expect("the land for the turn");
            let land = t.hand(P0, "Forest");
            assert!(t.play_land(P0, land).is_err());
            // The Jace token its other ability makes: a token, and not legendary.
            vanish(t, c);
            enters(t, P0, n, 1);
            let mut made = all_tokens(t, P0).into_iter();
            let walker = made.find(|x| t.obj(*x).is(CardType::Planeswalker));
            act(t, P0, walker.expect("Jace"), "surveil 1", &[]).expect("a loyalty ability");
            stacked(t, 2, "you activated a loyalty ability");
            t.resolve_all();
            life_is(t, &[25, 19]);
            unasked(t);
        }),
        // "Seek out — Whenever you draw your second card each turn, you gain 4 life."
        ("Dr. Pulaski, Cynical Clinician", |t, n| {
            cr!("121.1", "121.2");
            ruling!(
                "Dr. Pulaski, Cynical Clinician",
                "doesn't need to have been under your control when the first card is drawn"
            );
            draws_n(t, P0, 1, 0);
            let c = lent(t, n);
            draws_n(t, P1, 3, 0);
            draws_n(t, P0, 1, 1);
            life_is(t, &[24, 20]);
            draws_n(t, P0, 2, 0);
            // Each turn, not only yours.
            next_turn(t);
            draws_n(t, P0, 1, 0);
            t.g.draw_cards(P0, 2);
            stacked(t, 1, "P0 drew two cards more");
            resolves_lost(t, c);
            life_is(t, &[28, 20]);
            unasked(t);
        }),
        // "Whenever you face a dilemma, each opponent loses 1 life and you gain 1 life. (You face
        // a dilemma as you choose one or more modes for a spell or ability.)"
        ("Obsidian Order Operative", |_, n| dilemma(n, 1)),
        // "Whenever you face a dilemma, each opponent loses 2 life and you gain 2 life."
        ("Elim Garak, Simple Tailor", |_, n| dilemma(n, 2)),
        // "Whenever you proliferate, each opponent loses 2 life and you gain 2 life."
        ("Scheming Aspirant", |_, n| {
            cr!("701.34a");
            let mut t = three();
            let c = lent(&mut t, n);
            cast_n(&mut t, P1, "Steady Progress", &[], 0);
            t.resolve();
            stacked(&mut t, 0, "an opponent proliferated");
            // With nothing to give a counter.
            cast_n(&mut t, P0, "Steady Progress", &[], 0);
            t.resolve();
            stacked(&mut t, 1, "you proliferated");
            t.resolve_all();
            life_is(&t, &[22, 18, 18]);
            // In P1's turn, where P1 has the Aspirant back as the ability resolves.
            jump(&mut t, P1);
            cast_n(&mut t, P0, "Steady Progress", &[], 0);
            t.resolve();
            stacked(&mut t, 1, "you proliferated again");
            resolves_lost(&mut t, c);
            life_is(&t, &[24, 16, 16]);
            unasked(&t);
        }),
    ]);
}

/// "Whenever you face a dilemma, each opponent loses `k` life and you gain `k` life."
fn dilemma(n: &str, k: i32) {
    cr!("700.2", "700.2a", "700.2b");
    let mut t = three();
    let c = lent(&mut t, n);
    let life = |i: i32| [20 + i * k, 20 - i * k, 20 - i * k];
    // A spell without modes, and an opponent's modal spell.
    casts(&mut t, P0, "Divination", &[], 0);
    t.answer(P1, DecisionKind::Modes, Answer::Indices(vec![2]));
    casts(&mut t, P1, "Izzet Charm", &[], 0);
    mode(&mut t, 2);
    let s = cast_n(&mut t, P0, "Izzet Charm", &[], 1);
    // It resolves first, even if the spell is countered.
    t.g.counter(s, None);
    t.resolve_all();
    life_is(&t, &life(1));
    // More than one mode is one dilemma.
    let b = board(&mut t);
    modes(&mut t, &[0, 1]);
    casts(
        &mut t,
        P0,
        "Subtle Strike",
        &[obj(b.theirs), obj(b.mine)],
        1,
    );
    assert_eq!(pts(&t, [b.theirs, b.mine]), [(2, 2), (3, 3)]);
    life_is(&t, &life(2));
    // A triggered ability with modes.
    mode(&mut t, 1);
    t.enter(P0, "Inspiring Bard");
    stacked(&mut t, 2, "a modal triggered ability");
    t.resolve_all();
    let mut want = life(3);
    want[0] += 3;
    life_is(&t, &want);
    // In P1's turn, where P1 has the permanent back as the ability resolves.
    jump(&mut t, P1);
    mode(&mut t, 2);
    cast_n(&mut t, P0, "Izzet Charm", &[], 1);
    resolves_lost(&mut t, c);
    let mut want = life(4);
    want[0] += 3;
    life_is(&t, &want);
    unasked(&t);
}

#[test]
fn a_creature_attacks_or_blocks() {
    cr!("508.1m", "119.3");
    cases(&[
        // "Whenever a creature you control attacks alone, target opponent loses 1 life and you
        // gain 1 life."
        ("HYDRA Infiltration", |_, n| {
            cr!("506.5", "603.3d");
            let mut t = three();
            let hydra = lent(&mut t, n);
            let b = board(&mut t);
            let c = t.battlefield(P0, "Hill Giant");
            aim_at(&mut t, P2);
            charge_n(&mut t, &[b.mine], P1, 1);
            only_players(&t, &[P1, P2]);
            t.resolve_all();
            life_is(&t, &[21, 20, 19]);
            next_main(&mut t, P1);
            charge_n(&mut t, &[b.theirs], P0, 0);
            next_main(&mut t, P0);
            charge_n(&mut t, &[b.mine, c], P1, 0);
            // A token; then, once more that turn, P1's card with vigilance. P1 has the
            // enchantment and that creature back as the abilities resolve.
            let token = soldiers(&mut t, P0)[0];
            let alert = lent(&mut t, "Alert Shu Infantry");
            next_main(&mut t, P0);
            let before = lives(&t);
            aim_at(&mut t, P2);
            charge_n(&mut t, &[token], P1, 1);
            resolves_lost(&mut t, hydra);
            assert_eq!(lives(&t), [before[0] + 1, before[1], before[2] - 1]);
            aim_at(&mut t, P2);
            attacks_again(&mut t, &[(alert, pl(P1))], 1);
            give(&mut t, alert, P1);
            resolves_lost(&mut t, hydra);
            // (The token dealt P1 1 damage.)
            assert_eq!(lives(&t), [before[0] + 2, before[1] - 1, before[2] - 2]);
            unasked(&t);
        }),
        // "Whenever a creature you control with defender blocks, you may gain 2 life."
        ("Perimeter Captain", |t, n| {
            cr!("509.1i", "603.5");
            // P1's card, and a token.
            let c = lent(t, n);
            let wall = token_enters(t, P0, "Wall of Stone", 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Wall of Stone");
            let a: Vec<_> = (0..3).map(|_| t.battlefield(P1, "Memnite")).collect();
            // An opponent's creature with defender blocks.
            charge_n(t, &[b], P1, 0);
            block_n(t, &[(theirs, b)], 0);
            next_main(t, P1);
            untap(t, b);
            charge_n(t, &a, P0, 0);
            block_n(t, &[(c, a[0]), (wall, a[1]), (b, a[2])], 2);
            t.answer_yes(P0, true);
            t.answer_yes(P0, false);
            resolves_lost(t, c);
            life_is(t, &[22, 20]);
            only_may(t, P0, 2);
        }),
        // "Whenever an Insect, Leech, Slug, or Worm you control attacks, defending player loses 1
        // life and you gain 1 life."
        ("Fumulus, the Infestation", |_, n| {
            cr!("508.5", "802.2a");
            let mut t = three();
            // It's an Insect itself.
            let c = lent(&mut t, n);
            let names = [
                "Catacomb Slug",
                "Dune Beetle",
                "Jorubai Murk Lurker",
                "Reef Worm",
            ];
            let v = names.map(|x| lent(&mut t, x));
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Dune Beetle");
            // Attacking doesn't tap them.
            t.battlefield(P0, "Serra's Blessing");
            let at = [
                (v[0], pl(P2)),
                (v[1], pl(P2)),
                (v[2], pl(P2)),
                (v[3], pl(P1)),
                (bears, pl(P2)),
            ];
            attack_as(&mut t, &at, 4);
            // P1 has Fumulus back as the abilities resolve.
            resolves_lost(&mut t, c);
            life_is(&t, &[24, 19, 17]);
            // Token copies. P1 gains control of one, which stops attacking: the defending player
            // is still the one it attacked.
            let v = names.map(|x| token_enters(&mut t, P0, x, 0));
            next_main(&mut t, P0);
            let before = lives(&t);
            let at = [
                (v[0], pl(P1)),
                (v[1], pl(P1)),
                (v[2], pl(P1)),
                (v[3], pl(P2)),
            ];
            attack_as(&mut t, &at, 4);
            cast_n(&mut t, P1, "Ray of Command", &[obj(v[3])], 0);
            t.resolve();
            assert!(whose(&t, v[3]) == P1 && !t.g.is_attacking(v[3]));
            assert_eq!(t.stack_len(), 4);
            t.resolve_all();
            assert_eq!(lives(&t), [before[0] + 4, before[1] - 3, before[2] - 1]);
            next_main(&mut t, P0);
            charge_n(&mut t, &[bears], P1, 0);
            next_main(&mut t, P1);
            charge_n(&mut t, &[theirs], P0, 0);
            next_main(&mut t, P0);
            let before = lives(&t);
            charge_n(&mut t, &[c], P2, 1);
            t.resolve_all();
            assert_eq!(lives(&t), [before[0] + 1, before[1], before[2] - 1]);
            unasked(&t);
        }),
        // "Whenever this creature attacks or blocks, if you control a Vraska planeswalker, target
        // opponent loses 2 life and you gain 2 life."
        ("Vraska's Conquistador", |_, n| {
            cr!("509.1i", "603.4", "603.3d");
            let mut t = three();
            let c = lent(&mut t, n);
            let b = board(&mut t);
            t.battlefield(P0, "Jace Beleren");
            t.battlefield(P1, "Vraska, Relic Seeker");
            charge_n(&mut t, &[c], P1, 0);
            next_main(&mut t, P0);
            let v = lent(&mut t, "Vraska, Relic Seeker");
            charge_n(&mut t, &[b.mine], P1, 0);
            next_main(&mut t, P0);
            let before = lives(&t);
            aim_at(&mut t, P2);
            charge_n(&mut t, &[c], P1, 1);
            only_players(&t, &[P1, P2]);
            // P1 has it back as the ability resolves.
            resolves_lost(&mut t, c);
            assert_eq!(lives(&t), [before[0] + 2, before[1], before[2] - 2]);
            // Twice in one turn.
            next_main(&mut t, P0);
            for (again, p) in [(false, P2), (true, P1)] {
                aim_at(&mut t, p);
                charge_or_again(&mut t, again, c, P1);
                let mut want = lives(&t);
                want[0] += 2;
                want[p.idx()] -= 2;
                t.resolve_all();
                assert_eq!(lives(&t), want);
            }
            // Another creature blocks.
            let d = t.battlefield(P0, "Hill Giant");
            next_main(&mut t, P1);
            charge_n(&mut t, &[b.theirs], P0, 0);
            block_n(&mut t, &[(d, b.theirs)], 0);
            // It blocks.
            let d = t.battlefield(P0, "Hill Giant");
            next_main(&mut t, P1);
            let theirs = t.battlefield(P1, "Hill Giant");
            let b = Board { theirs, ..b };
            let before = lives(&t);
            untap(&mut t, c);
            charge_n(&mut t, &[b.theirs], P0, 0);
            aim_at(&mut t, P1);
            block_n(&mut t, &[(c, b.theirs), (d, b.theirs)], 1);
            // The planeswalker is gone as it would resolve.
            moves(&mut t, v, Zone::Exile);
            assert_eq!(lives(&t), before);
            // Another one is there as it blocks, and P1 has it back as the ability resolves.
            let c = lent(&mut t, n);
            t.battlefield(P0, "Vraska, Relic Seeker");
            next_main(&mut t, P1);
            let theirs = t.battlefield(P1, "Hill Giant");
            charge_n(&mut t, &[theirs], P0, 0);
            let before = lives(&t);
            aim_at(&mut t, P2);
            block_n(&mut t, &[(c, theirs)], 1);
            resolves_lost(&mut t, c);
            assert_eq!(lives(&t), [before[0] + 2, before[1], before[2] - 2]);
            unasked(&t);
        }),
        // "Whenever Atlas attacks or blocks, you gain 1 life for each creature you control with
        // power 4 or greater."
        ("Atlas, Sizable Stooge", |t, n| {
            cr!("509.1i", "608.2h");
            let c = lent(t, n);
            // P1's card and a token count too.
            lent(t, "Craw Wurm");
            token_enters(t, P0, "Craw Wurm", 0);
            let v = ["Rumbling Baloth", "Craw Wurm", "Hill Giant", "Hill Giant"]
                .map(|c| t.battlefield(P0, c));
            let small =
                ["Isamaru, Hound of Konda", "Boros Swiftblade"].map(|c| t.battlefield(P0, c));
            let a = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P1, "Craw Wurm");
            // It has power 6, but isn't a creature.
            t.battlefield(P0, "Colossal Plow");
            charge_n(t, &[v[0], small[0], small[1]], P1, 0);
            next_main(t, P0);
            charge_n(t, &[c], P1, 1);
            t.resolve_all();
            assert_eq!(t.life(P0), 25);
            // Once more that turn, where P1 has Atlas back as the ability resolves.
            attacks_again(t, &[(c, pl(P1))], 1);
            resolves_lost(t, c);
            assert_eq!(t.life(P0), 29);
            assert_eq!(life_moved(t)[1].0, 0);
            next_main(t, P1);
            charge_n(t, &[a], P0, 0);
            block_n(t, &[(v[3], a), (small[0], a), (small[1], a)], 0);
            next_main(t, P1);
            untap(t, c);
            let a = t.battlefield(P1, "Craw Wurm");
            charge_n(t, &[a], P0, 0);
            block_n(t, &[(c, a), (v[2], a)], 1);
            // Itself gone, only four are left.
            moves(t, c, Zone::Exile);
            assert_eq!(t.life(P0), 33);
            unasked(t);
        }),
        // "Whenever this creature attacks or blocks, you lose 1 life if you don't control a
        // Demon."
        ("Takenuma Bleeder", |t, n| {
            cr!("509.1i", "608.2c");
            let c = lent(t, n);
            let b = board(t);
            t.battlefield(P1, "Renegade Demon");
            charge_n(t, &[b.mine], P1, 0);
            next_main(t, P0);
            charge_n(t, &[c], P1, 1);
            // P1 has it back as the ability resolves.
            resolves_lost(t, c);
            assert_eq!(life_moved(t)[..2], [(0, 1), (0, 0)]);
            next_main(t, P1);
            untap(t, b.mine);
            charge_n(t, &[b.theirs], P0, 0);
            block_n(t, &[(b.mine, b.theirs)], 0);
            let b = board(t);
            next_main(t, P1);
            untap(t, c);
            untap(t, b.mine);
            charge_n(t, &[b.theirs], P0, 0);
            block_n(t, &[(c, b.theirs), (b.mine, b.theirs)], 1);
            t.resolve_all();
            assert_eq!(t.life(P0), 18);
            // It triggers with a Demon too: P1's card, then a token.
            let c = t.battlefield(P0, n);
            next_main(t, P0);
            let demon = lent(t, "Renegade Demon");
            charge_n(t, &[c], P1, 1);
            t.resolve_all();
            assert_eq!(t.life(P0), 18);
            vanish(t, demon);
            token_enters(t, P0, "Renegade Demon", 0);
            attacks_again(t, &[(c, pl(P1))], 1);
            t.resolve_all();
            assert_eq!(t.life(P0), 18);
            unasked(t);
        }),
    ]);
}

#[test]
fn it_attacks() {
    cr!("508.1m", "119.3");
    cases(&[
        // "Whenever this Vehicle attacks, add {W}{W}{W} and you gain 3 life. Until end of turn,
        // you don't lose this mana as steps and phases end."
        ("Colossal Plow", |t, n| {
            cr!("106.4", "500.5", "605.5a");
            let c = lent(t, n);
            let w = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P0, "Grizzly Bears");
            let mana = |t: &TestGame, p| {
                let m = &t.g.player(p).mana_pool;
                (m.total(), m.count(ManaType::W))
            };
            let m = t.battlefield(P0, "Memnite");
            charge_n(t, &[b, m], P1, 0);
            next_main(t, P0);
            tap_for(t, P0, c, "Crew", &[w]).expect("crewed");
            t.g.player_mut(P0).mana_pool.add_type(ManaType::R, 1);
            charge_n(t, &[c], P1, 1);
            // P1 has it back as the ability resolves.
            resolves_lost(t, c);
            assert_eq!(life_moved(t), [(3, 0), (0, 0)]);
            assert_eq!([mana(t, P0), mana(t, P1)], [(3, 3), (0, 0)]);
            t.g.player_mut(P0).mana_pool.add_type(ManaType::R, 1);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(mana(t, P0), (3, 3), "only this mana stays");
            t.advance_to(P0, Step::End);
            assert_eq!(mana(t, P0), (3, 3));
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(mana(t, P0), (0, 0), "until end of turn");
            // Twice in one turn.
            next_main(t, P0);
            tap_for(t, P0, c, "Crew", &[w]).expect("crewed");
            for (again, gained) in [(false, 3), (true, 6)] {
                charge_or_again(t, again, c, P1);
                t.resolve_all();
                assert_eq!(life_moved(t)[0], (gained, 0));
            }
            unasked(t);
        }),
        // Angelic Enforcer: "Whenever this creature attacks, double your life total."
        ("Enduring Angel // Angelic Enforcer", |t, n| {
            cr!("701.10d", "107.1b");
            let c = back_face(t, P1, n);
            give(t, c, P0);
            let b = t.battlefield(P0, "Grizzly Bears");
            set_life(t, P0, 7);
            charge_n(t, &[b], P1, 0);
            life_is(t, &[7, 20]);
            next_main(t, P0);
            charge_n(t, &[c], P1, 1);
            let theirs = t.life(P1);
            // P1 has it back as the ability resolves.
            resolves_lost(t, c);
            life_is(t, &[14, theirs]);
            assert_eq!(life_moved(t)[0], (7, 0), "gained");
            assert_eq!(t.pt(c), (14, 14));
            // Twice in one turn.
            set_life(t, P1, 100);
            next_main(t, P0);
            for (again, life) in [(false, 28), (true, 56)] {
                charge_or_again(t, again, c, P1);
                t.resolve_all();
                assert_eq!(t.life(P0), life);
            }
            // A negative life total becomes twice as negative.
            t.battlefield(P0, "Platinum Angel");
            next_main(t, P0);
            charge_n(t, &[c], P1, 1);
            set_life(t, P0, -5);
            let theirs = t.life(P1);
            let lost = life_moved(t)[0].1;
            t.resolve_all();
            life_is(t, &[-10, theirs]);
            assert_eq!(life_moved(t)[0], (0, lost + 5));
            unasked(t);
        }),
        // "Whenever Whiplash attacks, if he's equipped, each opponent loses X life and you gain X
        // life, where X is the number of Equipment attached to him."
        ("Whiplash, Vengeful Engineer", |_, n| {
            cr!("603.4", "301.5", "608.2h");
            let mut t = three();
            let c = lent(&mut t, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            let worn = t.battlefield(P0, "Rancor");
            attach(&mut t, worn, dog);
            let e: Vec<_> = (0..4).map(|_| t.battlefield(P0, "Bonesplitter")).collect();
            let aura = t.battlefield(P0, "Rancor");
            attach(&mut t, aura, c);
            attach(&mut t, e[3], b);
            set_life(&mut t, P1, 100);
            charge_n(&mut t, &[c], P1, 0);
            next_main(&mut t, P0);
            for e in &e[..3] {
                attach(&mut t, *e, c);
            }
            charge_n(&mut t, &[b, dog], P1, 0);
            next_main(&mut t, P0);
            let before = lives(&t);
            charge_n(&mut t, &[c], P1, 1);
            // P1 has him back as the ability resolves.
            resolves_lost(&mut t, c);
            assert_eq!(lives(&t), [before[0] + 3, before[1] - 3, before[2] - 3]);
            // Twice in one turn.
            next_main(&mut t, P0);
            for again in [false, true] {
                charge_or_again(&mut t, again, c, P1);
                let before = lives(&t);
                t.resolve_all();
                assert_eq!(lives(&t), [before[0] + 3, before[1] - 3, before[2] - 3]);
            }
            next_main(&mut t, P0);
            let before = lives(&t);
            charge_n(&mut t, &[c], P1, 1);
            for e in &e[..3] {
                attach(&mut t, *e, b);
            }
            t.resolve_all();
            assert_eq!(lives(&t), before);
            unasked(&t);
        }),
        // "Whenever this creature attacks, roll a d20. 1—9 | You gain 1 life. 10—19 | You gain 2
        // life. 20 | You gain 5 life."
        ("Sylvan Shepherd", |t, n| {
            cr!("706.1a", "706.3a");
            let c = lent(t, n);
            // Another creature with vigilance.
            let b = t.battlefield(P0, "Alert Shu Infantry");
            charge_n(t, &[b], P1, 0);
            let mut life = 20;
            for (roll, gain) in [(1, 1), (9, 1), (10, 2), (19, 2), (20, 5)] {
                next_main(t, P0);
                set_life(t, P1, 20);
                t.g.dice.loaded.push_back(roll);
                charge_n(t, &[c], P1, 1);
                resolves_lost(t, c);
                life += gain;
                life_is(t, &[life, 20]);
                assert_eq!(die_rolls(t), [(P0, 20)]);
            }
            // Twice in one turn.
            next_main(t, P0);
            for (again, roll, gain) in [(false, 9, 1), (true, 20, 5)] {
                t.g.dice.loaded.push_back(roll);
                charge_or_again(t, again, c, P1);
                t.resolve_all();
                life += gain;
                assert_eq!(t.life(P0), life);
            }
            assert_eq!(die_rolls(t), [(P0, 20); 2]);
            unasked(t);
        }),
        // "Whenever this creature attacks, you lose 1 life and this creature endures 1. (Put a
        // +1/+1 counter on it or create a 1/1 white Spirit creature token.)"
        ("Sinkhole Surveyor", |t, n| {
            cr!("701.63a");
            ruling!("Sinkhole Surveyor", "you’ll just create a Spirit token");
            let c = lent(t, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            charge_n(t, &[b], P1, 0);
            for i in [0, 1] {
                next_main(t, P0);
                charge_n(t, &[c], P1, 1);
                pick(t, i);
                t.resolve_all();
                assert_eq!(life_moved(t), [(0, 1), (0, 0)]);
                unasked(t);
                assert_eq!(n1(t, c), 1);
                assert_eq!(all_tokens(t, P0).len(), i);
                assert_eq!(n1(t, b), 0);
            }
            // Once more in the same turn.
            attacks_again(t, &[(c, pl(P1))], 1);
            pick(t, 0);
            t.resolve_all();
            assert_eq!(life_moved(t)[0], (0, 2));
            assert_eq!((n1(t, c), all_tokens(t, P0).len()), (2, 1));
            // P1 controls it as the ability resolves: P0 loses the life, but it's the creature's
            // controller who chooses, and whose token it is.
            next_main(t, P0);
            charge_n(t, &[c], P1, 1);
            give(t, c, P1);
            t.answer(P1, DecisionKind::Option, Answer::Index(1));
            t.resolve_all();
            assert_eq!(life_moved(t), [(0, 1), (0, 0)]);
            made_by(t, P1, 1, "1/1 white Spirit creature");
            assert_eq!((n1(t, c), all_tokens(t, P0).len()), (2, 1));
            give(t, c, P0);
            next_main(t, P0);
            charge_n(t, &[c], P1, 1);
            moves(t, c, Zone::Exile);
            assert_eq!(t.life(P0), 15);
            made_by(t, P0, 2, "1/1 white Spirit creature");
        }),
        // "Whenever this creature or enchanted creature attacks, defending player loses 2 life."
        ("Spiteful Returned", |_, n| {
            cr!("508.5", "802.2a", "702.103b");
            let mut t = three();
            let c = lent(&mut t, n);
            let b = board(&mut t);
            attack_as(&mut t, &[(c, pl(P2)), (b.mine, pl(P1))], 1);
            // P1 has it back as the ability resolves: it's no longer attacking, but P2 is still
            // the defending player.
            cast_n(&mut t, P1, "Ray of Command", &[obj(c)], 0);
            t.resolve();
            assert!(whose(&t, c) == P1 && !t.g.is_attacking(c));
            t.resolve_all();
            life_is(&t, &[20, 20, 18]);
            // Twice in one turn, two different players.
            next_main(&mut t, P0);
            for (again, p) in [(false, P2), (true, P1)] {
                charge_or_again(&mut t, again, c, p);
                let mut want = lives(&t);
                want[p.idx()] -= 2;
                t.resolve_all();
                assert_eq!(lives(&t), want);
            }
            // Bestowed on a creature of another player's: the player it attacks loses 2 life, and
            // that can be you.
            let mut t = three();
            let b = board(&mut t);
            t.lands(P0, "Swamp", 4);
            let card = t.hand(P0, n);
            let how = CastMethod::Keyword(K::Bestow);
            cast_card_as(&mut t, P0, card, how, &[obj(b.theirs)], 0);
            t.resolve_all();
            let aura = t.g.current(card);
            assert!(attached(&t, aura, b.theirs) && !t.obj(aura).is_creature());
            charge_n(&mut t, &[b.mine], P1, 0);
            // (The second attack doesn't tap it; the third attacker is a token.)
            let token = soldiers(&mut t, P1)[0];
            for (i, a, p) in [(0, b.theirs, P2), (1, b.theirs, P0), (2, token, P2)] {
                next_main(&mut t, P1);
                if i == 1 {
                    t.battlefield(P1, "Serra's Blessing");
                }
                if i == 2 {
                    attach(&mut t, aura, a);
                }
                let mut want = lives(&t);
                want[p.idx()] -= 2;
                charge_n(&mut t, &[a], p, 1);
                t.resolve_all();
                assert_eq!(lives(&t), want);
            }
            unasked(&t);
        }),
        // "Whenever this creature mutates, you gain 4 life."
        ("Majestic Auricorn", |t, n| {
            cr!("702.140d");
            let host = t.battlefield(P0, "Grizzly Bears");
            enters(t, P0, n, 0);
            t.lands(P0, "Plains", 4);
            let c = t.hand(P0, n);
            let how = || CastMethod::Keyword(K::Mutate);
            cast_card_as(t, P0, c, how(), &[obj(host)], 0);
            pick(t, 0);
            t.resolve();
            stacked(t, 1, "it mutated");
            // P1 controls it as the ability resolves.
            let pile = t.g.current(c);
            give(t, pile, P1);
            t.resolve_all();
            life_is(t, &[24, 20]);
            give(t, pile, P0);
            // Under another one it still has the ability; it mutates in P1's turn.
            t.battlefield(P0, "Vedalken Orrery");
            jump(t, P1);
            t.lands(P0, "Plains", 4);
            let host = t.battlefield(P0, "Grizzly Bears");
            let c = t.hand(P0, n);
            cast_card_as(t, P0, c, how(), &[obj(host)], 0);
            pick(t, 1);
            t.resolve();
            stacked(t, 1, "it mutated");
            t.resolve_all();
            life_is(t, &[28, 20]);
            // Both creatures' abilities trigger.
            t.lands(P0, "Forest", 4);
            let r = t.hand(P0, "Glowstone Recluse");
            let pile = t.g.current(c);
            cast_card_as(t, P0, r, how(), &[obj(pile)], 0);
            t.resolve();
            stacked(t, 2, "the Auricorn's and the Recluse's");
            t.resolve_all();
            life_is(t, &[32, 20]);
            // Another creature mutates.
            let host = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Forest", 4);
            let c = t.hand(P0, "Glowstone Recluse");
            cast_card_as(t, P0, c, how(), &[obj(host)], 0);
            t.resolve_all();
            life_is(t, &[32, 20]);
            // P0's own, but P1's to control: the ability is P1's.
            let host = t.battlefield(P0, n);
            give(t, host, P1);
            t.lands(P0, "Forest", 4);
            let c = t.hand(P0, "Glowstone Recluse");
            cast_card_as(t, P0, c, how(), &[obj(host)], 0);
            t.resolve();
            stacked(t, 2, "the Auricorn's and the Recluse's");
            t.resolve_all();
            life_is(t, &[32, 24]);
            unasked(t);
        }),
    ]);
}
