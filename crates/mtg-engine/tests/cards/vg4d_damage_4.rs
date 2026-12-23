//! Structure-coverage tests (item `verified-gap-4`): abilities that deal damage whenever a
//! permanent enters, dies or is tapped, a spell is cast, or day and night change; each alone
//! keeping a round-trip card from being verified. Each case checks the exact damage and
//! every rider, and a near miss for each qualifier of the trigger and each target
//! restriction.

use super::vg4d_common::*;

#[test]
fn damage_when_a_permanent_you_control_enters() {
    cr!("603.2", "603.6a", "120.3a", "120.3e");
    cases(&[
        // "Whenever a Dinosaur you control enters, you may have this creature deal 1 damage to
        // each creature."
        ("Forerunner of the Empire", |t, n| {
            cr!("603.5");
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            etb(t, P0, "Grizzly Bears");
            etb(t, P1, "Thrashing Brontodon");
            assert_eq!(asked_yes(t, P0), 0, "not a Dinosaur; an opponent's");
            t.answer_yes(P0, true);
            let d = etb(t, P0, "Thrashing Brontodon");
            assert_eq!(
                (damage(t, c), damage(t, w), damage(t, d)),
                (1, 1, 1),
                "each creature, itself and the Dinosaur too"
            );
            assert_eq!(t.counters(pw, "loyalty"), 4, "not a planeswalker");
            assert_eq!(lives(t), [20, 20]);
            t.answer_yes(P0, false);
            etb(t, P0, "Thrashing Brontodon");
            assert_eq!((asked_yes(t, P0), damage(t, w)), (2, 1), "declined");
        }),
        // "Whenever a Human you control enters, this enchantment deals 1 damage to any target."
        ("Vigilante Justice", |t, n| {
            cr!("115.4");
            let e = t.battlefield(P0, n);
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            etb(t, P0, "Grizzly Bears");
            etb(t, P1, "Glory Seeker");
            assert_eq!(aimed(t), 0, "not a Human; an opponent's");
            t.answer_targets(P0, &[obj(g)]);
            etb(t, P0, "Glory Seeker");
            offers(t, &[obj(g), obj(mine), obj(pw), pl(P0), pl(P1)], &[obj(e)]);
            assert_eq!((damage(t, g), damage(t, mine)), (1, 0));
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, "Glory Seeker");
            assert_eq!(lives(t), [20, 19]);
        }),
        // "Whenever a Swamp you control enters, choose one — • You draw a card and you lose 1
        // life. • This creature deals 2 damage to any target and you gain 2 life."
        ("Dread Presence", |t, n| {
            cr!("700.2", "700.2b", "608.2b", "119.3", "115.4", "205.3i");
            ruling!("Dread Presence", "A Swamp is a land with the subtype Swamp, not any land with a mana ability that produces black mana.");
            ruling!(
                "Dread Presence",
                "You won't gain 2 life, and the ability won't change to the first mode."
            );
            let mode = |t: &mut TestGame, i: usize| {
                t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![i]));
            };
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            etb(t, P0, "Blackcleave Cliffs");
            etb(t, P1, "Swamp");
            assert_eq!((lives(t), aimed(t)), (vec![20, 20], 0));
            assert_eq!(t.hand_size(P0), 0, "not a Swamp; an opponent's");
            mode(t, 0);
            etb(t, P0, "Swamp");
            assert_eq!((t.hand_size(P0), lives(t)), (1, vec![19, 20]));
            assert_eq!(t.hand_size(P1), 0, "you draw");
            let one = t.asked().into_iter().find_map(|(_, d)| match d {
                Decision::ChooseModes { min, max, .. } => Some((min, max)),
                _ => None,
            });
            assert_eq!(one, Some((1, 1)), "choose one");
            mode(t, 1);
            t.answer_targets(P0, &[obj(g)]);
            etb(t, P0, "Bayou");
            offers(t, &[obj(g), obj(c), pl(P0), pl(P1)], &[obj(r)]);
            assert_eq!((damage(t, g), lives(t)), (2, vec![21, 20]));
            assert_eq!(t.hand_size(P0), 1, "one mode");
            // The target of the second mode is gone.
            mode(t, 1);
            t.answer_targets(P0, &[obj(g)]);
            t.enter(P0, "Swamp");
            t.settle();
            assert_eq!(t.stack_len(), 1);
            moves(t, g, Zone::Hand(P1));
            assert_eq!((t.hand_size(P0), lives(t)), (1, vec![21, 20]));
        }),
        // "Landfall — Whenever a land you control enters, you may have this creature deal 1
        // damage to target player or planeswalker."
        ("Cosi's Ravager", |t, n| {
            cr!("603.5", "120.3c");
            ruling!("Cosi's Ravager", "It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control.");
            let c = t.battlefield(P0, n);
            let pw = t.battlefield(P1, "Ajani Goldmane");
            etb(t, P1, "Forest");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(aimed(t), 0, "an opponent's land; not a land");
            t.answer_targets(P0, &[obj(pw)]);
            t.answer_yes(P0, true);
            let l = t.hand(P0, "Forest");
            t.play_land(P0, l).expect("a land");
            t.resolve_all();
            offers(t, &[obj(pw), pl(P0), pl(P1)], &[obj(c)]);
            assert_eq!(t.counters(pw, "loyalty"), 3, "played");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            etb(t, P0, "Forest");
            assert_eq!(lives(t), [20, 19], "put onto the battlefield");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, false);
            etb(t, P0, "Forest");
            assert_eq!((asked_yes(t, P0), t.life(P1)), (3, 19), "declined");
        }),
        // "Landfall — Whenever a land you control enters, Tannuk deals 1 damage to each opponent.
        // If this is the second time this ability has resolved this turn, draw a card."
        ("Tannuk, Memorial Ensign", |t, n| {
            cr!("121.1");
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            etb(t, P1, "Forest");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(lives(t), [20, 20, 20]);
            etb(t, P0, "Forest");
            assert_eq!(
                (lives(t), t.hand_size(P0)),
                (vec![20, 19, 19], 0),
                "the first"
            );
            etb(t, P0, "Forest");
            assert_eq!(
                (lives(t), t.hand_size(P0)),
                (vec![20, 18, 18], 1),
                "the second"
            );
            etb(t, P0, "Forest");
            assert_eq!(
                (lives(t), t.hand_size(P0)),
                (vec![20, 17, 17], 1),
                "the third"
            );
            // The next turn counts anew.
            next_turn(t);
            etb(t, P0, "Forest");
            assert_eq!((lives(t), t.hand_size(P0)), (vec![20, 16, 16], 1));
            etb(t, P0, "Forest");
            assert_eq!((lives(t), t.hand_size(P0)), (vec![20, 15, 15], 2));
            assert_eq!((t.hand_size(P1), t.hand_size(P2)), (0, 0), "you draw");
        }),
        // "Landfall — Whenever a land you control enters, this creature deals 1 damage to target
        // opponent."
        ("Iridescent Vinelasher", |t, n| {
            cr!("115.1");
            ruling!("Iridescent Vinelasher", "It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control.");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            etb(t, P1, "Forest");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(aimed(t), 0);
            t.answer_targets(P0, &[pl(P2)]);
            etb(t, P0, "Forest");
            offers(t, &[pl(P1), pl(P2)], &[pl(P0), obj(c)]);
            assert_eq!(lives(t), [20, 20, 19]);
            t.answer_targets(P0, &[pl(P1)]);
            let l = t.hand(P0, "Forest");
            t.play_land(P0, l).expect("a land");
            t.resolve_all();
            assert_eq!(lives(t), [20, 19, 19]);
        }),
        // "Whenever an artifact you control enters, this creature deals 1 damage to target
        // opponent."
        ("Hedron Detonator", |t, n| {
            cr!("115.1");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Glorious Anthem");
            assert_eq!(aimed(t), 0, "an opponent's; not an artifact");
            t.answer_targets(P0, &[pl(P2)]);
            etb(t, P0, "Sol Ring");
            offers(t, &[pl(P1), pl(P2)], &[pl(P0), obj(c)]);
            assert_eq!(lives(t), [20, 20, 19]);
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, "Memnite");
            assert_eq!(lives(t), [20, 19, 19], "an artifact creature");
        }),
        // "Lord of Torment — Whenever another Demon you control enters, it deals damage equal to
        // its power to any target."
        // "Prince of Chaos — When Be'lakor enters, you draw X cards and you lose X life, where X
        // is the number of Demons you control."
        ("Be'lakor, the Dark Master", |t, n| {
            cr!("115.4", "608.2k", "702.15b", "119.3");
            ruling!(
                "Be'lakor, the Dark Master",
                "If Be'lakor is still on the battlefield, it will count itself."
            );
            t.battlefield(P0, "Abyssal Persecutor");
            t.battlefield(P1, "Abyssal Persecutor");
            let c = etb(t, P0, n);
            assert_eq!((t.hand_size(P0), lives(t)), (2, vec![18, 20]));
            assert_eq!(aimed(t), 0, "another Demon");
            etb(t, P1, "Abyssal Persecutor");
            etb(t, P0, "Serra Angel");
            assert_eq!(aimed(t), 0, "an opponent's; not a Demon");
            // The Demon that entered deals the damage: Griselbrand has lifelink.
            let w = t.battlefield(P1, "Ancient Brontodon");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, "Griselbrand");
            offers(t, &[obj(w), obj(c), pl(P0), pl(P1)], &[obj(r)]);
            assert_eq!(damage(t, w), 7, "Griselbrand's power, not Be'lakor's 6");
            assert_eq!(lives(t), [25, 20]);
            assert_eq!(t.hand_size(P0), 2);
        }),
        // "Whenever another creature or artifact you control enters, this creature deals 1 damage
        // to each opponent."
        ("Weftstalker Ardent", |t, n| {
            *t = TestGame::new(3);
            etb(t, P0, n);
            assert_eq!(lives(t), [20, 20, 20], "another");
            etb(t, P1, "Memnite");
            etb(t, P0, "Glorious Anthem");
            assert_eq!(lives(t), [20, 20, 20], "an opponent's; neither");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(lives(t), [20, 19, 19], "a creature");
            etb(t, P0, "Sol Ring");
            assert_eq!(lives(t), [20, 18, 18], "an artifact");
            etb(t, P0, "Memnite");
            assert_eq!(lives(t), [20, 17, 17], "both: once");
        }),
    ]);
}

#[test]
fn damage_when_a_permanent_dies_or_is_tapped() {
    cr!("603.2", "120.3a");
    cases(&[
        // "Whenever a creature dies, this artifact deals 2 damage to that creature's
        // controller."
        ("Dingus Staff", |t, n| {
            cr!("603.10a", "700.4", "608.2h");
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P2, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, a);
            assert_eq!(lives(t), [18, 20, 20], "yours too");
            kill(t, b);
            assert_eq!(lives(t), [18, 18, 20]);
            kill(t, r);
            moves(t, c, Zone::Exile);
            assert_eq!(lives(t), [18, 18, 20], "not a creature; it didn't die");
            // A creature P1 owns that P2 controls: its controller.
            let d = t.battlefield(P1, "Grizzly Bears");
            t.g.objects[d.0 as usize].base_controller = P2;
            t.g.dirty = true;
            t.g.recompute();
            assert_eq!(t.obj_now(d).controller, P2);
            kill(t, d);
            assert!(t.in_graveyard(P1, "Grizzly Bears"));
            assert_eq!(lives(t), [18, 18, 18]);
        }),
        // "Whenever an artifact an opponent controls is put into a graveyard from the
        // battlefield, this creature deals 1 damage to that player."
        // "Whenever a player casts their first spell each turn, they create a Treasure token."
        ("Pain Distributor", |t, n| {
            cr!("603.10a", "603.6c", "111.10");
            ruling!("Pain Distributor", "Pain Distributor’s second ability triggers whenever a player casts their first spell each turn, not just on their own turn.");
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Memnite");
            let bounced = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Sol Ring");
            kill(t, mine);
            kill(t, b);
            moves(t, bounced, Zone::Hand(P1));
            assert_eq!(
                lives(t),
                [20, 20, 20],
                "yours; not an artifact; not a graveyard"
            );
            kill(t, theirs);
            assert_eq!(lives(t), [20, 19, 20], "that player");
            // P2's first spell this turn (yours): a Treasure; sacrificing it is 1 damage.
            cast_resolve(t, P2, "Bandage", &[pl(P2)]);
            next_turn(t);
            bolt(t, P2, pl(P1));
            let tr = tokens(t, P2, "Treasure");
            assert_eq!(tr.len(), 2, "one each turn");
            t.activate(P2, tr[0], 0, &[]).expect("a Treasure");
            t.resolve_all();
            assert!(!t.on_battlefield(tr[0]));
            assert_eq!(lives(t), [20, 16, 19]);
        }),
        // "Whenever enchanted artifact becomes tapped or a player activates an ability of
        // enchanted artifact without {T} in its activation cost, this Aura deals 2 damage to that
        // artifact's controller."
        ("Artifact Possession", |t, n| {
            cr!("602.2", "603.2e", "303.4");
            let axe = t.battlefield(P1, "Bonesplitter");
            let icy = t.battlefield(P1, "Icy Manipulator");
            let free = t.battlefield(P1, "Bonesplitter");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(axe)]);
            cast_resolve(t, P0, n, &[obj(icy)]);
            jump(t, P1);
            t.lands(P1, "Wastes", 3);
            // An ability without {T} in its cost: as it's activated, not as it resolves.
            act(t, P1, axe, "equip", &[obj(b)]).expect("equip");
            t.settle();
            assert_eq!(t.stack_len(), 2);
            t.resolve();
            assert_eq!(lives(t), [20, 18]);
            assert_eq!(t.obj(axe).attached_to, None, "equip hasn't resolved");
            t.resolve_all();
            // An ability with {T}: only because it becomes tapped.
            act(t, P1, icy, "tap target", &[obj(b)]).expect("the Icy Manipulator");
            t.resolve_all();
            assert_eq!(lives(t), [20, 16], "once");
            t.g.tap(axe);
            t.resolve_all();
            assert_eq!(lives(t), [20, 14], "tapped by an effect");
            t.g.untap(axe);
            act(t, P1, free, "equip", &[obj(b)]).expect("equip");
            t.g.tap(free);
            t.resolve_all();
            assert_eq!(lives(t), [20, 14], "untapped; another artifact");
            // On your own artifact, whose mana ability has no {T}: a player activates it, you.
            jump(t, P0);
            let kci = t.battlefield(P0, "Krark-Clan Ironworks");
            let fuel = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(kci)]);
            t.answer_choose(P0, &[obj(fuel)]);
            t.activate(P0, kci, 0, &[]).expect("a mana ability");
            t.resolve_all();
            assert!(!t.on_battlefield(fuel));
            assert_eq!(lives(t), [18, 14]);
        }),
        // "Whenever a player taps an Island for mana, this enchantment deals 1 damage to that
        // player."
        ("Scald", |t, n| {
            cr!("106.12", "605.1b");
            t.battlefield(P0, n);
            let i = t.battlefield(P1, "Island");
            let v = t.battlefield(P1, "Tropical Island");
            let f = t.battlefield(P1, "Forest");
            let by_effect = t.battlefield(P1, "Island");
            let mine = t.battlefield(P0, "Island");
            t.activate(P1, i, 0, &[]).expect("tapped for {U}");
            t.settle();
            assert_eq!(t.stack_len(), 1, "it uses the stack");
            t.resolve_all();
            assert_eq!(lives(t), [20, 19]);
            t.activate(P1, f, 0, &[]).expect("tapped for {G}");
            t.g.tap(by_effect);
            t.resolve_all();
            assert_eq!(lives(t), [20, 19], "not an Island; not for mana");
            // An Island tapped for {G}.
            let g = t.g.player(P1).mana_pool.count(ManaType::G);
            act(t, P1, v, "{g}", &[]).expect("tapped for {G}");
            t.resolve_all();
            assert_eq!(t.g.player(P1).mana_pool.count(ManaType::G), g + 1);
            assert_eq!(lives(t), [20, 18]);
            t.activate(P0, mine, 0, &[]).expect("tapped for {U}");
            t.resolve_all();
            assert_eq!(lives(t), [19, 18], "you too");
        }),
    ]);
}

#[test]
fn damage_when_a_player_casts_a_spell() {
    cr!("603.2", "601.2i", "120.3a");
    cases(&[
        // "Whenever a player casts a spell, if it's not their turn, this creature deals 4 damage
        // to them."
        ("Scytheclaw Raptor", |t, n| {
            cr!("603.4");
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Bandage", &[pl(P0)]);
            assert_eq!(lives(t), [20, 20, 20], "their own turn");
            cast_resolve(t, P2, "Bandage", &[pl(P0)]);
            assert_eq!(lives(t), [20, 20, 16]);
            next_main(t, P1);
            cast_resolve(t, P1, "Grizzly Bears", &[]);
            assert_eq!(lives(t), [20, 20, 16]);
            cast_resolve(t, P0, "Bandage", &[pl(P1)]);
            assert_eq!(lives(t), [16, 20, 16], "you too");
        }),
        // "Whenever a player casts a spell, if no mana was spent to cast that spell, this
        // enchantment deals 5 damage to that player."
        // "At the beginning of each player's upkeep, this enchantment deals 1 damage to them."
        // "{R}: Your opponents can't gain life this turn."
        ("Roiling Vortex", |t, n| {
            cr!("603.4", "608.2h");
            ruling!("Roiling Vortex", "An ability that triggers when a player casts a spell resolves before the spell that caused it to trigger. It resolves even if that spell is countered.");
            t.battlefield(P0, n);
            cast_resolve(t, P1, "Reach Through Mists", &[]);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(lives(t), [20, 20], "mana was spent");
            jump(t, P1);
            let m = t.hand(P1, "Memnite");
            t.cast(P1, m).go();
            t.settle();
            assert_eq!(t.stack_len(), 2);
            t.resolve();
            assert_eq!(lives(t), [20, 15]);
            assert_eq!(t.stack_len(), 1, "before the spell");
            t.resolve_all();
            // Yours, countered.
            jump(t, P0);
            let m = t.hand(P0, "Memnite");
            let s = t.cast(P0, m).go();
            t.settle();
            let c = pay(t, P1, "Counterspell");
            t.cast(P1, c).target(s).go();
            t.resolve();
            assert_eq!((t.stack_len(), t.life(P0)), (1, 20), "the ability is left");
            assert!(t.in_graveyard(P0, "Memnite"));
            t.resolve_all();
            assert_eq!(lives(t), [15, 15]);
        }),
        // "Whenever a player casts a spell, this enchantment deals X damage to that player, where
        // X is twice the number of cards in all graveyards with the same name as that spell."
        ("Dwarven Shrine", |t, n| {
            cr!("201.2a", "608.2h");
            t.battlefield(P0, n);
            t.graveyard(P0, "Bandage");
            t.graveyard(P1, "Bandage");
            t.graveyard(P1, "Bandage");
            t.graveyard(P1, "Lightning Bolt");
            t.exile(P1, "Bandage");
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P1, "Bandage", &[obj(b)]);
            assert_eq!(lives(t), [20, 14], "twice three");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(lives(t), [20, 14], "no card with that name");
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(lives(t), [18, 11], "one Bolt in a graveyard");
        }),
        // "Renown 1"
        // "Whenever an opponent casts a noncreature spell, if this creature is renowned, this
        // creature deals 2 damage to that player."
        ("Scab-Clan Berserker", |t, n| {
            cr!("603.4", "702.112a", "702.112b");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            cast_resolve(t, P1, "Reach Through Mists", &[]);
            assert_eq!(lives(t), [20, 20, 20], "not renowned");
            swing(t, P2, &[c]);
            assert_eq!((t.life(P2), t.pt(c)), (18, (3, 3)), "renowned");
            cast_resolve(t, P1, "Reach Through Mists", &[]);
            assert_eq!(lives(t), [20, 18, 18], "that player");
            cast_resolve(t, P0, "Reach Through Mists", &[]);
            next_main(t, P1);
            cast_resolve(t, P1, "Memnite", &[]);
            assert_eq!(lives(t), [20, 18, 18], "yours; a creature spell");
            cast_resolve(t, P1, "Sol Ring", &[]);
            assert_eq!(lives(t), [20, 16, 18]);
            cast_resolve(t, P2, "Reach Through Mists", &[]);
            assert_eq!(lives(t), [20, 16, 16], "another opponent's");
        }),
    ]);
}

#[test]
fn damage_when_day_and_night_change() {
    cr!("732.1a", "732.2", "120.3a");
    cases(&[
        // "If it's neither day nor night, it becomes day as this creature enters."
        // "Whenever day becomes night or night becomes day, this creature deals 1 damage to each
        // opponent."
        ("Brimstone Vandal", |t, n| {
            ruling!(
                "Brimstone Vandal",
                "It does not trigger when the game becomes day or night for the first time."
            );
            ruling!("Brimstone Vandal", "If it is day, and the active player of the previous turn cast no spells during their turn, it becomes night.");
            ruling!("Brimstone Vandal", "If it is night, and the active player of the previous turn cast two or more spells during their turn, it becomes day.");
            *t = TestGame::new(3);
            assert_eq!(t.g.day, None);
            etb(t, P0, n);
            assert_eq!((t.g.day, lives(t)), (Some(true), vec![20, 20, 20]));
            // P0 cast nothing: night in P1's turn.
            at(t, P1, Step::Upkeep);
            assert_eq!((t.g.day, lives(t)), (Some(false), vec![20, 19, 19]));
            // One spell isn't enough for day.
            at(t, P1, Step::PrecombatMain);
            cast_resolve(t, P1, "Grizzly Bears", &[]);
            at(t, P2, Step::PrecombatMain);
            assert_eq!((t.g.day, lives(t)), (Some(false), vec![20, 19, 19]));
            cast_resolve(t, P2, "Grizzly Bears", &[]);
            cast_resolve(t, P2, "Grizzly Bears", &[]);
            assert_eq!(lives(t), [20, 19, 19]);
            at(t, P0, Step::Upkeep);
            assert_eq!((t.g.day, lives(t)), (Some(true), vec![20, 18, 18]));
        }),
    ]);
}
