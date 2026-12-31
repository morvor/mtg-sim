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
            t.battlefield(P0, n);
            let mine = soldiers(&mut t, P0);
            let theirs = soldiers(&mut t, P1);
            let bears = t.battlefield(P0, "Grizzly Bears");
            dying(&mut t, theirs[0], 0);
            dying(&mut t, bears, 0);
            dying(&mut t, mine[0], 1);
            life_is(&t, &[21, 19, 19]);
            goes(&mut t, mine[1], Zone::Hand(P0), 1);
            life_is(&t, &[22, 18, 18]);
            unasked(&t);
        }),
        // "Whenever an artifact you control is put into a graveyard from the battlefield, you may
        // pay {1}. If you do, you gain 1 life."
        ("Tablet of Epityr", |t, n| {
            cr!("118.12");
            let tablet = t.battlefield(P0, n);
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
            // Itself, without mana.
            for l in &w {
                tap(t, *l);
            }
            t.g.destroy(tablet, None);
            stacked(t, 1, "itself");
            t.answer_yes(P0, true);
            t.resolve_all();
            life_is(t, &[21, 20]);
        }),
        // "Whenever another creature or artifact you control is put into a graveyard from the
        // battlefield, each opponent loses 1 life."
        ("Marionette Apprentice", |_, n| {
            let mut t = three();
            let me = t.battlefield(P0, n);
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
            dying(&mut t, me, 0);
            unasked(&t);
        }),
        // Luminous Phantom: "Whenever another creature you control leaves the battlefield, you
        // gain 1 life."
        ("Lunarch Veteran // Luminous Phantom", |t, n| {
            let c = back_face(t, P0, n);
            let v = ["Grizzly Bears", "Memnite", "Sol Ring"].map(|c| t.battlefield(P0, c));
            let theirs = t.battlefield(P1, "Memnite");
            dying(t, theirs, 0);
            dying(t, v[2], 0);
            dying(t, v[0], 1);
            life_is(t, &[21, 20]);
            goes(t, v[1], Zone::Hand(P0), 1);
            life_is(t, &[22, 20]);
            goes(t, c, Zone::Hand(P0), 0);
            // Leaving at the same time, it sees the other go.
            let c = back_face(t, P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.destroy_all(vec![c, b], None, false);
            stacked(t, 1, "both at once");
            t.resolve_all();
            life_is(t, &[23, 20]);
            unasked(t);
        }),
        // "Whenever another Zombie you control dies, target opponent loses 1 life."
        ("Diregraf Captain", |_, n| {
            cr!("603.3d", "700.4");
            let mut t = three();
            let c = t.battlefield(P0, n);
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
            dying(&mut t, c, 0);
            unasked(&t);
        }),
        // "Whenever one or more land cards are put into your graveyard from anywhere, you gain 2
        // life."
        ("Titania, Voice of Gaea", |t, n| {
            cr!("603.2c");
            t.battlefield(P0, n);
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
            let c = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, c, None);
            stacked(t, 0, "a nonland card");
            // A land card that goes elsewhere.
            let f = t.battlefield(P0, "Forest");
            goes(t, f, Zone::Hand(P0), 0);
            // From a library.
            let c = t.library_top(P0, "Forest");
            t.g.move_object(c, Zone::Graveyard(P0), MoveCause::Mill, None);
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
            unasked(&t);
        }),
        // "Whenever another creature you control enters, you gain 1 life and get {E} (an energy
        // counter)."
        ("Guide of Souls", |t, n| {
            cr!("107.14", "122.1");
            enters(t, P0, n, 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Memnite", 0);
            enters(t, P0, "Grizzly Bears", 1);
            enters(t, P0, "Memnite", 1);
            life_is(t, &[22, 20]);
            assert_eq!([P0, P1].map(|p| energy(t, p)), [2, 0]);
            unasked(t);
        }),
        // "Whenever another creature you control enters, you lose 1 life and add {B}."
        ("Davvol, Evincar of Rath", |t, n| {
            cr!("106.4", "605.5a");
            enters(t, P0, n, 0);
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
            t.enter(P0, n);
            stacked(&mut t, 1, "it entered");
            only_players(&t, &[P0, P1, P2]);
            t.battlefield(P0, "Expedition Envoy");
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
            only_may(&t, P0, 3);
        }),
        // "Whenever this creature or another artifact you control enters, each opponent loses 1
        // life and you gain 1 life."
        ("Pactdoll Terror", |_, n| {
            let mut t = three();
            enters(&mut t, P0, n, 1);
            life_is(&t, &[21, 19, 19]);
            enters(&mut t, P0, "Grizzly Bears", 0);
            enters(&mut t, P1, "Sol Ring", 0);
            enters(&mut t, P0, "Sol Ring", 1);
            life_is(&t, &[22, 18, 18]);
            unasked(&t);
        }),
        // "Harbinger of Despair — Whenever this creature or another nontoken artifact you
        // control is put into a graveyard from the battlefield or is put into exile from the
        // battlefield, target opponent loses 1 life and you gain 1 life."
        ("Psychomancer", |_, n| {
            cr!("603.6c", "603.10a", "603.3d");
            let mut t = three();
            let c = t.battlefield(P0, n);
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
            aim_at(&mut t, P2);
            goes(&mut t, c, Zone::Exile, 1);
            life_is(&t, &[24, 18, 18]);
            aim_at(&mut t, P2);
            let c = t.battlefield(P0, n);
            dying(&mut t, c, 1);
            life_is(&t, &[25, 18, 17]);
            unasked(&t);
        }),
    ]);
}

#[test]
fn an_opponent_does_something() {
    cr!("603.2", "119.3");
    cases(&[
        // "Whenever an Island an opponent controls becomes tapped, you may gain 1 life."
        ("Thoughtleech", |_, n| {
            cr!("603.2e", "603.5", "701.26a");
            let mut t = three();
            t.battlefield(P0, n);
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
            only_may(&t, P0, 2);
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
            t.battlefield(P0, n);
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
            enters(&mut t, P0, n, 1);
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
            casts_on_turn(&mut t, P2, "Falkenrath Reaver", &[], 1);
            t.resolve_all();
            life_is(&t, &[22, 20, 20]);
            // The same name, but not a Vampire.
            let b = t.battlefield(P2, "Grizzly Bears");
            aim(&mut t, b);
            enters(&mut t, P0, n, 1);
            casts_on_turn(&mut t, P1, "Grizzly Bears", &[], 0);
            t.resolve_all();
            life_is(&t, &[22, 20, 20]);
            unasked(&t);
        }),
        // "Whenever an opponent casts a white spell, that player loses 1 life and you gain 1
        // life."
        ("Yawgmoth's Edict", |_, n| {
            cr!("105.2");
            let mut t = three();
            t.battlefield(P0, n);
            casts(&mut t, P0, "Savannah Lions", &[], 0);
            casts_on_turn(&mut t, P2, "Gray Ogre", &[], 0);
            t.resolve_all();
            casts_on_turn(&mut t, P2, "Boros Swiftblade", &[], 1);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "before the spell");
            life_is(&t, &[21, 20, 19]);
            t.resolve_all();
            // Not in their own turn.
            cast_n(&mut t, P1, "Raise the Alarm", &[], 1);
            t.resolve_all();
            life_is(&t, &[22, 19, 19]);
            unasked(&t);
        }),
        // "Whenever an opponent casts their first noncreature spell each turn, that player loses
        // life equal to that spell's mana value."
        ("The Frightful Four", |_, n| {
            cr!("202.3", "608.2i");
            let mut t = three();
            t.battlefield(P0, n);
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
            t.battlefield(P0, n);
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
            unasked(t);
        }),
        // "Whenever you cast a blue spell or an Island you control enters, you gain 1 life."
        ("Staff of the Mind Magus", |t, n| {
            cr!("603.6a", "105.2");
            ruling!(
                "Staff of the Mind Magus",
                "any land with the appropriate basic land type"
            );
            t.battlefield(P0, n);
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
            let c = t.battlefield(P0, n);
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
            unasked(&t);
        }),
        // "Whenever you cast a Spirit or Arcane spell, target opponent loses 1 life and you gain
        // 1 life."
        ("Thief of Hope", |_, n| {
            cr!("603.3d", "205.3m");
            let mut t = three();
            t.battlefield(P0, n);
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
            unasked(&t);
        }),
        // "Whenever you cast an artifact spell, you may pay {1}. If you do, you gain 3 life."
        ("Lifesmith", |t, n| {
            cr!("118.12");
            t.battlefield(P0, n);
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
            for l in t.g.battlefield.clone() {
                tap(t, l);
            }
            casts_on_turn(t, P0, "Ornithopter", &[], 1);
            may_pay(t, true, &w, 0);
            life_is(t, &[23, 20]);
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
            t.battlefield(P0, n);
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
            t.battlefield(P0, n);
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
            unasked(t);
            // Only this turn.
            next_main(t, P0);
            t.play_land(P0, third).expect("the land for the turn");
            let c = t.hand(P0, "Forest");
            assert!(t.play_land(P0, c).is_err());
        }),
        // "Seek out — Whenever you draw your second card each turn, you gain 4 life."
        ("Dr. Pulaski, Cynical Clinician", |t, n| {
            cr!("121.1", "121.2");
            ruling!(
                "Dr. Pulaski, Cynical Clinician",
                "doesn't need to have been under your control when the first card is drawn"
            );
            draws_n(t, P0, 1, 0);
            t.battlefield(P0, n);
            draws_n(t, P1, 3, 0);
            draws_n(t, P0, 1, 1);
            life_is(t, &[24, 20]);
            draws_n(t, P0, 2, 0);
            // Each turn, not only yours.
            next_turn(t);
            draws_n(t, P0, 1, 0);
            draws_n(t, P0, 2, 1);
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
            t.battlefield(P0, n);
            cast_n(&mut t, P1, "Steady Progress", &[], 0);
            t.resolve();
            stacked(&mut t, 0, "an opponent proliferated");
            // With nothing to give a counter.
            cast_n(&mut t, P0, "Steady Progress", &[], 0);
            t.resolve();
            stacked(&mut t, 1, "you proliferated");
            t.resolve_all();
            life_is(&t, &[22, 18, 18]);
            cast_n(&mut t, P0, "Steady Progress", &[], 0);
            t.resolve_all();
            life_is(&t, &[24, 16, 16]);
            unasked(&t);
        }),
    ]);
}

/// "Whenever you face a dilemma, each opponent loses `k` life and you gain `k` life."
fn dilemma(n: &str, k: i32) {
    cr!("700.2", "700.2a", "700.2b");
    let mut t = three();
    t.battlefield(P0, n);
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
            t.battlefield(P0, n);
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
            unasked(&t);
        }),
        // "Whenever a creature you control with defender blocks, you may gain 2 life."
        ("Perimeter Captain", |t, n| {
            cr!("509.1i", "603.5", "702.3b");
            let c = t.battlefield(P0, n);
            let wall = t.battlefield(P0, "Wall of Stone");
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
            t.resolve_all();
            life_is(t, &[22, 20]);
            only_may(t, P0, 2);
        }),
        // "Whenever an Insect, Leech, Slug, or Worm you control attacks, defending player loses 1
        // life and you gain 1 life."
        ("Fumulus, the Infestation", |_, n| {
            cr!("508.5", "802.2a");
            let mut t = three();
            // It's an Insect itself.
            let c = t.battlefield(P0, n);
            let slug = t.battlefield(P0, "Catacomb Slug");
            let beetle = t.battlefield(P0, "Dune Beetle");
            let leech = t.battlefield(P0, "Jorubai Murk Lurker");
            let worm = t.battlefield(P0, "Reef Worm");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Dune Beetle");
            let at = [
                (slug, pl(P2)),
                (beetle, pl(P2)),
                (leech, pl(P2)),
                (worm, pl(P1)),
                (bears, pl(P2)),
            ];
            attack_as(&mut t, &at, 4);
            t.resolve_all();
            life_is(&t, &[24, 19, 17]);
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
            let c = t.battlefield(P0, n);
            let b = board(&mut t);
            t.battlefield(P0, "Jace Beleren");
            t.battlefield(P1, "Vraska, Relic Seeker");
            charge_n(&mut t, &[c], P1, 0);
            next_main(&mut t, P0);
            let v = t.battlefield(P0, "Vraska, Relic Seeker");
            charge_n(&mut t, &[b.mine], P1, 0);
            next_main(&mut t, P0);
            let before = lives(&t);
            aim_at(&mut t, P2);
            charge_n(&mut t, &[c], P1, 1);
            only_players(&t, &[P1, P2]);
            t.resolve_all();
            assert_eq!(lives(&t), [before[0] + 2, before[1], before[2] - 2]);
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
            unasked(&t);
        }),
        // "Whenever Atlas attacks or blocks, you gain 1 life for each creature you control with
        // power 4 or greater."
        ("Atlas, Sizable Stooge", |t, n| {
            cr!("509.1i", "608.2h");
            let c = t.battlefield(P0, n);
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
            assert_eq!(t.life(P0), 23);
            assert_eq!(life_moved(t)[1].0, 0);
            next_main(t, P1);
            charge_n(t, &[a], P0, 0);
            block_n(t, &[(v[3], a), (small[0], a), (small[1], a)], 0);
            next_main(t, P1);
            untap(t, c);
            let a = t.battlefield(P1, "Craw Wurm");
            charge_n(t, &[a], P0, 0);
            block_n(t, &[(c, a), (v[2], a)], 1);
            // Itself gone, only two are left.
            moves(t, c, Zone::Exile);
            assert_eq!(t.life(P0), 25);
            unasked(t);
        }),
        // "Whenever this creature attacks or blocks, you lose 1 life if you don't control a
        // Demon."
        ("Takenuma Bleeder", |t, n| {
            cr!("509.1i", "608.2c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.battlefield(P1, "Renegade Demon");
            charge_n(t, &[b.mine], P1, 0);
            next_main(t, P0);
            charge_n(t, &[c], P1, 1);
            t.resolve_all();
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
            // It triggers with a Demon too.
            let c = t.battlefield(P0, n);
            next_main(t, P0);
            t.battlefield(P0, "Renegade Demon");
            charge_n(t, &[c], P1, 1);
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
            let c = t.battlefield(P0, n);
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
            t.resolve_all();
            assert_eq!(life_moved(t), [(3, 0), (0, 0)]);
            assert_eq!([mana(t, P0), mana(t, P1)], [(3, 3), (0, 0)]);
            t.g.player_mut(P0).mana_pool.add_type(ManaType::R, 1);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(mana(t, P0), (3, 3), "only this mana stays");
            t.advance_to(P0, Step::End);
            assert_eq!(mana(t, P0), (3, 3));
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(mana(t, P0), (0, 0), "until end of turn");
            unasked(t);
        }),
        // Angelic Enforcer: "Whenever this creature attacks, double your life total."
        ("Enduring Angel // Angelic Enforcer", |t, n| {
            cr!("701.10d", "107.1b");
            let c = back_face(t, P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            set_life(t, P0, 7);
            charge_n(t, &[b], P1, 0);
            life_is(t, &[7, 20]);
            next_main(t, P0);
            charge_n(t, &[c], P1, 1);
            let theirs = t.life(P1);
            t.resolve_all();
            life_is(t, &[14, theirs]);
            assert_eq!(life_moved(t)[0], (7, 0), "gained");
            assert_eq!(t.pt(c), (14, 14));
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
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            let worn = t.battlefield(P0, "Rancor");
            attach(&mut t, worn, dog);
            let e: Vec<_> = (0..4).map(|_| t.battlefield(P0, "Bonesplitter")).collect();
            let aura = t.battlefield(P0, "Rancor");
            attach(&mut t, aura, c);
            attach(&mut t, e[3], b);
            set_life(&mut t, P1, 50);
            charge_n(&mut t, &[c], P1, 0);
            next_main(&mut t, P0);
            for e in &e[..3] {
                attach(&mut t, *e, c);
            }
            charge_n(&mut t, &[b, dog], P1, 0);
            next_main(&mut t, P0);
            let before = lives(&t);
            charge_n(&mut t, &[c], P1, 1);
            t.resolve_all();
            assert_eq!(lives(&t), [before[0] + 3, before[1] - 3, before[2] - 3]);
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
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            charge_n(t, &[b], P1, 0);
            let mut life = 20;
            for (roll, gain) in [(1, 1), (9, 1), (10, 2), (19, 2), (20, 5)] {
                next_main(t, P0);
                set_life(t, P1, 20);
                t.g.dice.loaded.push_back(roll);
                charge_n(t, &[c], P1, 1);
                t.resolve_all();
                life += gain;
                life_is(t, &[life, 20]);
                assert_eq!(die_rolls(t), [(P0, 20)]);
            }
            unasked(t);
        }),
        // "Whenever this creature attacks, you lose 1 life and this creature endures 1. (Put a
        // +1/+1 counter on it or create a 1/1 white Spirit creature token.)"
        ("Sinkhole Surveyor", |t, n| {
            cr!("701.63a");
            ruling!("Sinkhole Surveyor", "you’ll just create a Spirit token");
            let c = t.battlefield(P0, n);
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
            next_main(t, P0);
            charge_n(t, &[c], P1, 1);
            moves(t, c, Zone::Exile);
            assert_eq!(t.life(P0), 17);
            made(t, P0, 2, "1/1 white Spirit creature");
        }),
        // "Whenever this creature or enchanted creature attacks, defending player loses 2 life."
        ("Spiteful Returned", |_, n| {
            cr!("508.5", "802.2a", "702.103b");
            let mut t = three();
            let c = t.battlefield(P0, n);
            let b = board(&mut t);
            attack_as(&mut t, &[(c, pl(P2)), (b.mine, pl(P1))], 1);
            t.resolve_all();
            life_is(&t, &[20, 20, 18]);
            // Bestowed on a creature of another player's, attacking you: you're the defending
            // player.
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
            next_main(&mut t, P1);
            let before = lives(&t);
            charge_n(&mut t, &[b.theirs], P2, 1);
            t.resolve_all();
            assert_eq!(lives(&t), [before[0], before[1], before[2] - 2]);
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
            t.resolve_all();
            life_is(t, &[24, 20]);
            // Under another one it still has the ability.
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
            unasked(t);
        }),
    ]);
}
