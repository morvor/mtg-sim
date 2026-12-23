//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that create
//! tokens when spells are cast, each alone keeping a round-trip card from being verified.
//! Each case provokes its trigger, checks exactly what is created (count, types, colors,
//! power and toughness, keywords, abilities), and provokes a near miss for every
//! qualifier of the trigger (whose spell, its type or color, the turn, "once each turn").

use super::vg4b_common::*;

#[test]
fn tokens_when_any_player_or_an_opponent_casts() {
    cr!("111.1", "111.10g", "601.2i", "603.2", "603.5");
    cases(&[
        // "Whenever a player casts a creature spell, destroy all Reflections. Then that
        // player creates an X/X white Reflection creature token, where X is the mana value
        // of that spell."
        ("Pure Reflection", |t, n| {
            t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            // Every creature type, so a Reflection.
            let changeling = t.battlefield(P1, "Woodland Changeling");
            p0_casts(t, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(ntok(t, P0), 0, "not a creature spell");
            assert!(t.on_battlefield(changeling));
            p0_casts(t, "Grizzly Bears", &[]);
            assert!(!t.on_battlefield(changeling), "all Reflections");
            assert!(t.on_battlefield(bear));
            let r = only(t, P0, 1, "2/2 white Reflection creature", &[])[0];
            p1_casts(t, "Hill Giant", &[]);
            assert!(!t.on_battlefield(r), "the earlier Reflection");
            only(t, P1, 1, "4/4 white Reflection creature", &[]);
            assert_eq!(ntok(t, P0), 0, "that player creates it");
        }),
        // "Whenever a player casts a spell, that player creates X 1/1 green Squirrel
        // creature tokens, where X is the number of cards in all graveyards with the same
        // name as that spell."
        ("Nantuko Shrine", |t, n| {
            t.battlefield(P0, n);
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P1, "Lightning Bolt");
            t.graveyard(P0, "Shock");
            p0_casts(t, "Grizzly Bears", &[]);
            assert_eq!(ntok(t, P0), 0, "no card with that name");
            p0_casts(t, "Lightning Bolt", &[pl(P1)]);
            // The Bolt itself is still on the stack.
            only(t, P0, 3, "1/1 green Squirrel creature", &[]);
            assert_eq!(ntok(t, P1), 0);
            p1_casts(t, "Lightning Bolt", &[pl(P0)]);
            only_of(t, P1, 4, "1/1 green Squirrel creature", &[]);
            assert_eq!(ntok(t, P0), 3, "that player creates them");
        }),
        // "Whenever an opponent casts a blue or black spell, you may create a 1/1 green
        // Snake creature token."
        ("Snake Pit", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Merfolk of the Pearl Trident", &[]);
            p0_casts(t, "Muck Rats", &[]);
            p1_casts(t, "Goblin Piker", &[]);
            assert_eq!(yn(t), 0, "your own spells; a red spell");
            t.answer_yes(P0, true);
            p1_casts(t, "Merfolk of the Pearl Trident", &[]);
            only(t, P0, 1, "1/1 green Snake creature", &[]);
            t.answer_yes(P0, true);
            p1_casts(t, "Muck Rats", &[]);
            only(t, P0, 2, "1/1 green Snake creature", &[]);
            t.answer_yes(P0, false);
            p1_casts(t, "Muck Rats", &[]);
            assert_eq!((yn(t), ntok(t, P0)), (3, 2), "declined");
        }),
        // "Whenever an opponent casts a blue spell during your turn, you may create a 4/4
        // green Elemental creature token."
        ("Eyes of the Wisent", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Opt", &[]);
            cast_resolve(t, P1, "Lightning Bolt", &[pl(P0)]);
            assert_eq!(t.life(P0), 17);
            p1_casts(t, "Opt", &[]);
            assert_eq!(yn(t), 0, "your own spell; a red spell; an opponent's turn");
            t.answer_yes(P0, true);
            cast_resolve(t, P1, "Opt", &[]);
            only(t, P0, 1, "4/4 green Elemental creature", &[]);
            t.answer_yes(P0, false);
            cast_resolve(t, P1, "Opt", &[]);
            assert_eq!((yn(t), ntok(t, P0)), (2, 1), "declined");
        }),
        // "Flying, trample. Whenever an opponent casts a spell, that player creates a Blood
        // token. Whenever this creature attacks, it gets +1/+0 until end of turn for each
        // Blood token defending player controls."
        ("Bloodvial Purveyor", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            p0_casts(t, "Grizzly Bears", &[]);
            assert_eq!(ntok(t, P0) + ntok(t, P1) + ntok(t, P2), 0, "your own spell");
            p1_casts(t, "Grizzly Bears", &[]);
            let b = only(t, P1, 1, BLOOD, &[])[0];
            assert_eq!(ntok(t, P0) + ntok(t, P2), 0, "that player");
            jump(t, P2);
            cast_resolve(t, P2, "Grizzly Bears", &[]);
            cast_resolve(t, P2, "Grizzly Bears", &[]);
            only_of(t, P2, 2, BLOOD, &[]);
            jump(t, P0);
            ruling!(
                "Bloodvial Purveyor",
                "Only Blood tokens controlled by the player Bloodvial Purveyor is attacking"
            );
            swing(t, &[(c, pl(P1))]);
            assert_eq!(t.life(P1), 14, "5 power and 1 Blood");
            // "{1}, {T}, Discard a card, Sacrifice this token: Draw a card."
            t.lands(P1, "Wastes", 1);
            assert!(
                act(t, P1, b, "draw a card", &[]).is_err(),
                "no card to discard"
            );
            let d = t.hand(P1, "Shock");
            act(t, P1, b, "draw a card", &[]).expect("the Blood's ability");
            t.resolve_all();
            assert!(!t.on_battlefield(b), "sacrificed");
            assert_eq!(t.zone(d), Zone::Graveyard(P1));
            assert_eq!(t.hand_size(P1), 1);
        }),
    ]);
}

#[test]
fn tokens_when_you_cast_a_spell_of_a_type() {
    cr!("111.1", "111.4", "601.2i", "603.2", "603.5");
    cases(&[
        // "Whenever you cast a Kobold spell, you may pay {2}. If you do, create a 4/4 red
        // Dragon creature token with flying."
        ("Rohgahh, Kher Keep Overlord", |t, n| {
            t.battlefield(P0, n);
            t.lands(P0, "Wastes", 2);
            t.lands(P1, "Wastes", 2);
            p0_casts(t, "Goblin Piker", &[]);
            p1_casts(t, "Kobold Taskmaster", &[]);
            assert_eq!(yn(t), 0, "not a Kobold; an opponent's spell");
            ruling!(
                "Rohgahh, Kher Keep Overlord",
                "goes on the stack above the spell that caused it to trigger and resolves first"
            );
            let c = pay(t, P0, "Kobold Taskmaster");
            let s = t.cast(P0, c).go();
            t.answer_yes(P0, true);
            t.resolve();
            assert_eq!(t.zone(s), Zone::Stack, "the spell hasn't resolved");
            only(t, P0, 1, "4/4 red Dragon creature", &[K::Flying]);
            assert!(t
                .g
                .battlefield
                .iter()
                .all(|x| !t.obj_now(*x).is(CardType::Land)
                    || t.obj_now(*x).controller != P0
                    || tapped(t, *x)));
            t.resolve_all();
            t.lands(P0, "Wastes", 2);
            t.answer_yes(P0, false);
            p0_casts(t, "Kobold Taskmaster", &[]);
            assert_eq!((yn(t), ntok(t, P0)), (2, 1), "declined");
            assert_eq!(untapped(t, P0, "Wastes"), 2);
            only_asked(t, P0);
        }),
        // "Whenever you cast a Spirit or Arcane spell, create a 3/3 white Spirit creature
        // token with flying."
        ("Oyobi, Who Split the Heavens", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Grizzly Bears", &[]);
            p0_casts(t, "Lightning Bolt", &[pl(P1)]);
            p1_casts(t, "Gnarled Mass", &[]);
            assert_eq!(ntok(t, P0), 0, "neither Spirit nor Arcane; an opponent's");
            p0_casts(t, "Gnarled Mass", &[]);
            only(t, P0, 1, "3/3 white Spirit creature", &[K::Flying]);
            p0_casts(t, "Lava Spike", &[pl(P1)]);
            only(t, P0, 2, "3/3 white Spirit creature", &[K::Flying]);
        }),
        // "Whenever you cast a Villain spell, create a 2/1 black Villain creature token
        // with menace."
        ("Madame Hydra", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Grizzly Bears", &[]);
            p1_casts(t, "Ghost, Spectral Saboteur", &[]);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "not a Villain; an opponent's");
            p0_casts(t, "Ghost, Spectral Saboteur", &[]);
            only(t, P0, 1, "2/1 black Villain creature", &[K::Menace]);
        }),
        // "Whenever you cast a creature spell, create a 1/1 green and white Human Citizen
        // creature token."
        ("Silk, Web Weaver", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Lightning Bolt", &[pl(P1)]);
            p1_casts(t, "Grizzly Bears", &[]);
            etb(t, P0, "Grizzly Bears");
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                0,
                "an instant; an opponent's; a creature that wasn't cast"
            );
            p0_casts(t, "Grizzly Bears", &[]);
            only(t, P0, 1, "1/1 green and white Human Citizen creature", &[]);
        }),
        // "Whenever you cast a creature spell, create a 1/1 red Mercenary creature token
        // with '{T}: Target creature you control gets +1/+0 until end of turn. Activate
        // only as a sorcery.'"
        ("Selvala, Eager Trailblazer", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Lightning Bolt", &[pl(P1)]);
            p1_casts(t, "Grizzly Bears", &[]);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "an instant; an opponent's");
            p0_casts(t, "Grizzly Bears", &[]);
            let m = only(t, P0, 1, "1/1 red Mercenary creature +1", &[])[0];
            use_mercenary(t, m);
        }),
        // "Whenever you cast a historic spell, create a 1/1 white Soldier creature token.
        // (Artifacts, legendaries, and Sagas are historic.)"
        ("Alistair, the Brigadier", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Grizzly Bears", &[]);
            p0_casts(t, "Future Sight", &[]);
            p1_casts(t, "Sol Ring", &[]);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "not historic; an opponent's");
            for (i, h) in [
                "Sol Ring",
                "Ghost, Spectral Saboteur",
                "Azusa's Many Journeys",
            ]
            .into_iter()
            .enumerate()
            {
                p0_casts(t, h, &[]);
                only(t, P0, i + 1, "1/1 white Soldier creature", &[]);
            }
        }),
        // "Whenever you cast an enchantment spell, if you don't control a creature named
        // Keimi, create Keimi, a legendary 3/3 black and green Frog creature token with
        // 'Whenever you cast an enchantment spell, each opponent loses 1 life and you gain
        // 1 life.'"
        ("Tatsunari, Toad Rider", |t, n| {
            cr!("603.4");
            *t = TestGame::new(3);
            let keimi = "legendary 3/3 black and green Frog creature +1 named Keimi";
            t.battlefield(P0, n);
            t.battlefield(P1, n);
            p0_casts(t, "Grizzly Bears", &[]);
            p1_casts(t, "Crusade", &[]);
            assert_eq!(
                (ntok(t, P0), ntok(t, P1)),
                (0, 1),
                "a creature spell; an opponent's enchantment"
            );
            // An opponent controls one.
            p0_casts(t, "Future Sight", &[]);
            let k = only_of(t, P0, 1, keimi, &[])[0];
            assert_eq!(t.life(P0), 20);
            // You control Keimi: only Keimi's own ability triggers.
            let c = pay(t, P0, "Future Sight");
            t.cast(P0, c).go();
            t.settle();
            assert_eq!(t.stack_len(), 2);
            t.resolve_all();
            let lives = |t: &TestGame| (t.life(P0), t.life(P1), t.life(P2));
            assert_eq!(lives(t), (21, 19, 19));
            assert_eq!((ntok(t, P0), created(t)), (1, 2));
            p0_casts(t, "Grizzly Bears", &[]);
            assert_eq!(t.life(P0), 21, "Keimi: an enchantment spell");
            p1_casts(t, "Crusade", &[]);
            assert_eq!(lives(t), (20, 20, 18), "that player's own Keimi");
            // Yours isn't a creature: another one is created.
            let stars = t.battlefield(P0, "One with the Stars");
            attach(t, stars, k);
            assert!(!t.obj_now(k).is_creature() && t.obj_now(k).chars.name == "Keimi");
            p0_casts(t, "Future Sight", &[]);
            assert_eq!(created(t), 3);
            // Two enchantment spells cast before the first trigger resolves: the condition
            // is false when the second one's trigger resolves.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            for _ in 0..2 {
                let c = pay(&mut t2, P0, "Seal Away");
                t2.cast(P0, c).go();
                t2.settle();
            }
            assert_eq!(t2.stack_len(), 4, "both triggered");
            t2.resolve_all();
            assert_eq!((ntok(&t2, P0), departures(&t2)), (1, 0));
        }),
        // "Whenever you cast an instant or sorcery spell, create a 3/3 black Wraith
        // creature token with menace. Then if you control nine or more Wraiths, Wraiths you
        // control have base power and toughness 9/9 until end of turn."
        ("Lord of the Nazgûl", |t, n| {
            // "Wraiths you control have protection from Ring-bearers."
            let kws = &[K::Menace, K::Protection];
            let lord = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Bog Wraith");
            // Nine permanents that aren't Wraiths.
            t.lands(P0, "Wastes", 9);
            p0_casts(t, "Grizzly Bears", &[]);
            p1_casts(t, "Lightning Bolt", &[pl(P0)]);
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                0,
                "a creature spell; an opponent's"
            );
            p0_casts(t, "Lightning Bolt", &[pl(P1)]);
            only(t, P0, 1, "3/3 black Wraith creature", kws);
            let w = t.lands(P0, "Bog Wraith", 5)[0];
            p0_casts(t, "Divination", &[]);
            // Eight Wraiths: the Lord, five Bog Wraiths and two tokens.
            only(t, P0, 2, "3/3 black Wraith creature", kws);
            p0_casts(t, "Lightning Bolt", &[pl(P1)]);
            only(t, P0, 3, "9/9 black Wraith creature", kws);
            assert_eq!((t.pt(lord), t.pt(w)), ((9, 9), (9, 9)));
            assert_eq!((t.pt(bear), t.pt(theirs)), ((2, 2), (3, 3)));
            let later = t.battlefield(P0, "Bog Wraith");
            assert_eq!(t.pt(later), (3, 3), "it entered later");
            next_turn(t);
            only(t, P0, 3, "3/3 black Wraith creature", kws);
            assert_eq!(t.pt(lord), (4, 3), "until end of turn");
            // Eleven Wraiths.
            p0_casts(t, "Lightning Bolt", &[pl(P1)]);
            only(t, P0, 4, "9/9 black Wraith creature", kws);
        }),
    ]);
}

#[test]
fn tokens_when_you_cast_a_noncreature_spell() {
    cr!("111.1", "202.3", "601.2i", "603.2", "603.7", "700.2b", "702.33d");
    cases(&[
        // "Whenever you cast a kicked spell, create a 2/2 blue Drake creature token with
        // flying."
        ("Roost of Drakes", |t, n| {
            t.battlefield(P0, n);
            let ox = t.battlefield(P1, "Hexplate Golem");
            let cast = |t: &mut TestGame, p: PlayerId, kicked: bool| {
                let c = pay(t, p, "Shivan Fire");
                t.lands(p, "Wastes", 4);
                let s = t.cast(p, c).kicked(kicked).target(ox).go();
                assert_eq!(
                    t.obj_now(s).stack.as_ref().unwrap().cast.times_kicked,
                    kicked as u32
                );
                t.resolve_all();
            };
            cast(t, P0, false);
            jump(t, P1);
            cast(t, P1, true);
            jump(t, P0);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "not kicked; an opponent's");
            next_turn(t);
            cast(t, P0, true);
            only(t, P0, 1, "2/2 blue Drake creature", &[K::Flying]);
        }),
        // "Whenever you cast a noncreature spell you don't own, create two tapped Treasure
        // tokens."
        ("Don Andres, the Renegade", |t, n| {
            t.battlefield(P0, n);
            // A creature spell you don't own, exiled by Siphon Insight (your own spell).
            let bears = t.library_top(P1, "Grizzly Bears");
            t.answer_choose(P0, &[obj(bears)]);
            p0_casts(t, "Siphon Insight", &[pl(P1)]);
            let bears = t.g.current(bears);
            assert_eq!(t.zone(bears), Zone::Exile);
            t.lands(P0, "Wastes", 2);
            t.cast(P0, bears).go();
            t.resolve_all();
            let bears = t.g.current(bears);
            assert_eq!(t.obj_now(bears).controller, P0);
            assert_eq!(ntok(t, P0), 0, "a spell you own; a creature spell");
            // Memory Plunder: "You may cast target instant or sorcery card from an
            // opponent's graveyard without paying its mana cost."
            let bolt = t.graveyard(P1, "Lightning Bolt");
            t.answer_yes(P0, true);
            p0_casts(t, "Memory Plunder", &[obj(bolt), pl(P1)]);
            assert_eq!(t.life(P1), 17, "you cast the Bolt");
            only(t, P0, 2, "tapped colorless Treasure artifact +1", &[]);
            // An opponent casting a spell they own, which you don't own.
            p1_casts(t, "Divination", &[]);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 2, "you cast");
        }),
        // "Flying. Whenever you cast a noncreature spell, choose one — • Exile another
        // target creature you control. Return that card to the battlefield under its
        // owner's control at the beginning of the next end step. • Create a 1/1 white Spirit
        // creature token with flying."
        ("Kykar, Zephyr Awakener", |t, n| {
            let c = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            p0_casts(t, "Goblin Piker", &[]);
            let piker = t.named_on_battlefield("Goblin Piker")[0];
            p1_casts(t, "Divination", &[]);
            assert!(
                mode_choices(t).is_empty(),
                "a creature spell; an opponent's"
            );
            mode(t, 1);
            p0_casts(t, "Sol Ring", &[]);
            only(t, P0, 1, "1/1 white Spirit creature", &[K::Flying]);
            assert!(t.on_battlefield(bear));
            mode(t, 0);
            p0_casts(t, "Sol Ring", &[obj(bear)]);
            let spirit = all_tokens(t, P0)[0];
            assert!(exactly(
                &last_targets(t),
                &[obj(bear), obj(piker), obj(spirit)]
            ));
            assert!(!last_targets(t).contains(&obj(c)) && !last_targets(t).contains(&obj(theirs)));
            assert_eq!(t.zone(bear), Zone::Exile);
            assert!(!t.obj_now(bear).face_down, "face up");
            assert_eq!(ntok(t, P0), 1, "one mode");
            assert_eq!(mode_choices(t), vec![vec![0, 1], vec![0, 1]]);
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            assert_eq!(count_named(t, P0, "Grizzly Bears"), 0, "not yet");
            p0_end(t);
            assert_eq!(count_named(t, P0, "Grizzly Bears"), 1, "returned");
            let back = t.g.current(bear);
            assert!(t.on_battlefield(back) && !tapped(t, back));
            // A creature you control but don't own: under its owner's control.
            my_turn(t);
            let magic = t.battlefield(P0, "Control Magic");
            attach(t, magic, theirs);
            assert_eq!(t.obj_now(theirs).controller, P0);
            mode(t, 0);
            p0_casts(t, "Sol Ring", &[obj(theirs)]);
            assert_eq!(t.zone(theirs), Zone::Exile);
            assert_eq!(count_named(t, P1, "Grizzly Bears"), 0);
            p0_end(t);
            assert_eq!(count_named(t, P1, "Grizzly Bears"), 1, "its owner's");
            assert_eq!(count_named(t, P0, "Grizzly Bears"), 1);
        }),
        // "Whenever you cast a noncreature spell, create a 1/1 white Spirit creature token
        // with flying. This ability triggers only once each turn."
        ("Whispering Wizard", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Grizzly Bears", &[]);
            p1_casts(t, "Divination", &[]);
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                0,
                "a creature spell; an opponent's"
            );
            p0_casts(t, "Sol Ring", &[]);
            only(t, P0, 1, "1/1 white Spirit creature", &[K::Flying]);
            p0_casts(t, "Divination", &[]);
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_turn(t);
            p0_casts(t, "Opt", &[]);
            assert_eq!(ntok(t, P0), 2, "a new turn");
        }),
        // "Whenever you cast a noncreature spell, create an X/X blue Shark creature token
        // with flying, where X is that spell's mana value."
        ("Shark Typhoon", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Hill Giant", &[]);
            p1_casts(t, "Divination", &[]);
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                0,
                "a creature spell; an opponent's"
            );
            p0_casts(t, "Divination", &[]);
            let s = only(t, P0, 1, "3/3 blue Shark creature", &[K::Flying])[0];
            ruling!("Shark Typhoon", "For spells with {X} in their mana costs, use the value chosen for X to determine the spell's mana value.");
            let c = t.hand(P0, "Blaze");
            t.lands(P0, "Mountain", 5);
            t.cast(P0, c).x(4).target(P1).go();
            t.resolve_all();
            assert_eq!(t.life(P1), 16);
            let ts = all_tokens(t, P0);
            assert_eq!(ts.len(), 2);
            let big = *ts.iter().find(|x| **x != s).unwrap();
            check_token(t, big, "5/5 blue Shark creature", &[K::Flying]);
        }),
    ]);
}

#[test]
fn tokens_when_you_cast_from_elsewhere() {
    cr!("111.1", "111.10b", "601.2i", "603.2", "603.6a");
    cases(&[
        // "Paradox — Whenever you cast a spell from anywhere other than your hand, create a
        // Food token."
        ("Graham O'Brien", |t, n| {
            ruling!("Graham O'Brien", "Paradox abilities count any spells cast from zones other than your hand. These are usually spells cast from exile, the graveyard, or the command zone.");
            t.battlefield(P0, n);
            p0_casts(t, "Grizzly Bears", &[]);
            // An opponent's flashback.
            jump(t, P1);
            let c = t.graveyard(P1, "Strike It Rich");
            t.lands(P1, "Mountain", 3);
            t.cast(P1, c).method(CastMethod::Keyword(K::Flashback)).go();
            t.resolve_all();
            jump(t, P0);
            assert_eq!(ntok(t, P1), 1, "their Treasure");
            assert_eq!(ntok(t, P0), 0, "from your hand; an opponent's spell");
            let c = t.graveyard(P0, "Strike It Rich");
            t.lands(P0, "Mountain", 3);
            t.cast(P0, c).method(CastMethod::Keyword(K::Flashback)).go();
            t.resolve();
            let f = only_of(t, P0, 1, FOOD, &[])[0];
            t.resolve_all();
            assert_eq!(tokens(t, P0, "Treasure").len(), 1);
            assert_eq!(ntok(t, P1), 1, "only you");
            eat(t, f);
            // From your library.
            t.battlefield(P0, "Future Sight");
            let c = t.library_top(P0, "Memnite");
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!(tokens(t, P0, "Food").len(), 1);
        }),
        // "Whenever you cast a spell from exile or a land you control enters from exile,
        // create a 2/2 green Wolf creature token. {1}, {T}, Discard a card: Exile the top
        // card of your library. You may play it this turn."
        ("Faldorn, Dread Wolf Herald", |t, n| {
            let c = t.battlefield(P0, n);
            let wolf = "2/2 green Wolf creature";
            p0_casts(t, "Memnite", &[]);
            let f = t.hand(P0, "Forest");
            t.play_land(P0, f).unwrap();
            t.resolve_all();
            let enter = |t: &mut TestGame, p: PlayerId, n: &str| {
                let c = t.exile(p, n);
                t.g.move_object(c, Zone::Battlefield, MoveCause::Effect, Some(p));
                t.resolve_all();
                assert_eq!(count_named(t, p, n), 1);
            };
            enter(t, P1, "Forest");
            enter(t, P0, "Sol Ring");
            // Reckless Impulse: "Exile the top two cards of your library. Until the end of
            // your next turn, you may play those cards."
            jump(t, P1);
            let theirs = t.library_top(P1, "Memnite");
            cast_resolve(t, P1, "Reckless Impulse", &[]);
            let theirs = t.g.current(theirs);
            t.cast(P1, theirs).go();
            t.resolve_all();
            assert_eq!(count_named(t, P1, "Memnite"), 1);
            let land = t.exile(P0, "Forest");
            bounce(t, land);
            assert!(t.in_hand(P0, "Forest"));
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                0,
                "from your hand; an opponent's land; not a land; an opponent's spell; a land \
                 card put into your hand"
            );
            let dig = |t: &mut TestGame, top: &str| {
                next_main(t, P0);
                t.lands(P0, "Wastes", 1);
                let d = t.hand(P0, "Shock");
                let x = t.library_top(P0, top);
                t.answer_choose(P0, &[obj(d)]);
                act(t, P0, c, "exile the top card", &[]).expect("Faldorn's ability");
                t.resolve_all();
                assert_eq!(t.zone(x), Zone::Exile);
                t.g.current(x)
            };
            let x = dig(t, "Memnite");
            t.cast(P0, x).go();
            t.resolve();
            assert_eq!(t.zone(x), Zone::Stack);
            only(t, P0, 1, wolf, &[]);
            t.resolve_all();
            let x = dig(t, "Island");
            t.play_land(P0, x).unwrap();
            t.resolve_all();
            only(t, P0, 2, wolf, &[]);
            // Not played: a land you control entering from exile some other way.
            enter(t, P0, "Swamp");
            only(t, P0, 3, wolf, &[]);
        }),
        // "Thopters you control have haste. Whenever you play a land from exile or cast a
        // spell from exile, create a 1/1 colorless Thopter artifact creature token with
        // flying."
        ("Pia Nalaar, Consul of Revival", |t, n| {
            t.battlefield(P0, n);
            let thopter = "1/1 colorless Thopter artifact creature";
            p0_casts(t, "Memnite", &[]);
            let f = t.hand(P0, "Forest");
            t.play_land(P0, f).unwrap();
            t.resolve_all();
            let x = t.exile(P0, "Forest");
            t.g.move_object(x, Zone::Battlefield, MoveCause::Effect, Some(P0));
            t.resolve_all();
            assert_eq!(count_named(t, P0, "Forest"), 2);
            assert_eq!(
                ntok(t, P0),
                0,
                "from your hand; a land put onto the battlefield"
            );
            // Reckless Impulse: "Exile the top two cards of your library. Until the end of
            // your next turn, you may play those cards."
            next_turn(t);
            jump(t, P1);
            let theirs = t.library_top(P1, "Memnite");
            let land = t.library_top(P1, "Tranquil Thicket");
            cast_resolve(t, P1, "Reckless Impulse", &[]);
            let (theirs, land) = (t.g.current(theirs), t.g.current(land));
            t.cast(P1, theirs).go();
            t.resolve_all();
            t.play_land(P1, land).unwrap();
            t.resolve_all();
            assert_eq!(count_named(t, P1, "Memnite"), 1);
            assert_eq!(count_named(t, P1, "Tranquil Thicket"), 1);
            assert_eq!(ntok(t, P0), 0, "an opponent's");
            next_main(t, P0);
            let a = t.library_top(P0, "Forest");
            let b = t.library_top(P0, "Memnite");
            p0_casts(t, "Reckless Impulse", &[]);
            let (a, b) = (t.g.current(a), t.g.current(b));
            t.play_land(P0, a).unwrap();
            t.resolve_all();
            let first = only(t, P0, 1, thopter, &[K::Flying, K::Haste])[0];
            t.cast(P0, b).go();
            t.resolve_all();
            only(t, P0, 2, thopter, &[K::Flying, K::Haste]);
            swing(t, &[(first, pl(P1))]);
            assert_eq!(t.life(P1), 19, "it attacks the turn it was created");
        }),
    ]);
}

#[test]
fn tokens_when_you_cast_a_spell_with_a_quality() {
    cr!("111.1", "202.3", "601.2i", "603.2", "603.2c", "700.13");
    cases(&[
        // "Heroic — Whenever you cast a spell that targets this creature, create a 1/1 red
        // Soldier creature token with haste."
        ("Akroan Crusader", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            p0_casts(t, "Giant Growth", &[obj(b)]);
            p1_casts(t, "Giant Growth", &[obj(c)]);
            let py = t.battlefield(P0, "Prodigal Pyromancer");
            act(t, P0, py, "1 damage", &[obj(c)]).unwrap();
            t.resolve_all();
            assert_eq!(damage(t, c), 1);
            assert_eq!(
                ntok(t, P0),
                0,
                "another target; an opponent's spell; an ability"
            );
            ruling!("Akroan Crusader", "Heroic abilities will trigger only once per spell, even if that spell targets the creature with the heroic ability multiple times.");
            p0_casts(t, "Seeds of Strength", &[obj(c), obj(c), obj(c)]);
            assert_eq!(t.pt(c), (7, 7), "all three targets, after the Giant Growth");
            let s = only(t, P0, 1, "1/1 red Soldier creature", &[K::Haste])[0];
            swing(t, &[(s, pl(P1))]);
            assert_eq!(t.life(P1), 19, "haste");
        }),
        // "Whenever you cast a spell with mana value 5 or greater, create a Food token."
        ("Skybeast Tracker", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Hill Giant", &[]);
            p1_casts(t, "Lava Axe", &[pl(P0)]);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "mana value 4; an opponent's");
            p0_casts(t, "Lava Axe", &[pl(P1)]);
            let f = only(t, P0, 1, FOOD, &[])[0];
            eat(t, f);
            p0_casts(t, "Craw Wurm", &[]);
            assert_eq!(ntok(t, P0), 1, "mana value 6");
            ruling!("Skybeast Tracker", "If a spell has {X} in its mana cost, use the value chosen for that X to determine the mana value of that spell.");
            for (x, n) in [(3, 1), (4, 2)] {
                let c = t.hand(P0, "Blaze");
                t.lands(P0, "Mountain", x + 1);
                t.cast(P0, c).x(x as i64).target(P1).go();
                t.resolve_all();
                assert_eq!(ntok(t, P0), n, "X is {x}");
            }
        }),
        // "Repartee — Whenever you cast an instant or sorcery spell that targets a creature,
        // create a 1/1 white and black Inkling creature token with flying."
        ("Informed Inkwright", |t, n| {
            t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            p0_casts(t, "Lightning Bolt", &[pl(P1)]);
            p0_casts(t, "Pacifism", &[obj(w)]);
            let ring = t.battlefield(P1, "Sol Ring");
            p0_casts(t, "Shatter", &[obj(ring)]);
            assert!(!t.on_battlefield(ring));
            p1_casts(t, "Shock", &[obj(w)]);
            assert_eq!(damage(t, w), 2);
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                0,
                "a player; not an instant or sorcery; an artifact; an opponent's"
            );
            let c = pay(t, P0, "Shock");
            let s = t.cast(P0, c).target(w).go();
            ruling!(
                "Informed Inkwright",
                "A repartee ability resolves before the spell that caused it to trigger."
            );
            t.resolve();
            assert_eq!(t.zone(s), Zone::Stack);
            only(
                t,
                P0,
                1,
                "1/1 white and black Inkling creature",
                &[K::Flying],
            );
            t.resolve_all();
            let mine = t.battlefield(P0, "Craw Wurm");
            p0_casts(t, "Flame Slash", &[obj(mine)]);
            only(
                t,
                P0,
                2,
                "1/1 white and black Inkling creature",
                &[K::Flying],
            );
        }),
        // "Whenever you cast your first enchantment spell each turn, create a 2/2 white
        // Nymph enchantment creature token."
        ("Psemilla, Meletian Poet", |t, n| {
            ruling!("Psemilla, Meletian Poet", "its first ability won't trigger that turn even if you cast another enchantment spell later in the turn.");
            let nymph = "2/2 white Nymph enchantment creature";
            p0_casts(t, "Future Sight", &[]);
            t.battlefield(P0, n);
            p0_casts(t, "Future Sight", &[]);
            assert_eq!(ntok(t, P0), 0, "the second this turn");
            next_main(t, P0);
            p1_casts(t, "Future Sight", &[]);
            p0_casts(t, "Memnite", &[]);
            assert_eq!(ntok(t, P0), 0, "an opponent's; not an enchantment");
            p0_casts(t, "Future Sight", &[]);
            only(t, P0, 1, nymph, &[]);
            p0_casts(t, "Future Sight", &[]);
            assert_eq!(ntok(t, P0), 1, "the second this turn");
            next_main(t, P0);
            p0_casts(t, "Future Sight", &[]);
            only(t, P0, 2, nymph, &[]);
        }),
        // "Whenever you cast your first spell during each opponent's turn, create a 1/1
        // black Faerie Rogue creature token with flying."
        ("Alela, Cunning Conqueror", |t, n| {
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            let rogue = "1/1 black Faerie Rogue creature";
            p0_casts(t, "Opt", &[]);
            assert_eq!(ntok(t, P0), 0, "your own turn");
            next_main(t, P1);
            cast_resolve(t, P1, "Opt", &[]);
            assert_eq!(ntok(t, P0), 0, "an opponent's spell");
            p0_casts(t, "Opt", &[]);
            only(t, P0, 1, rogue, &[K::Flying]);
            p0_casts(t, "Opt", &[]);
            assert_eq!(ntok(t, P0), 1, "your second spell this turn");
            next_main(t, P2);
            p0_casts(t, "Opt", &[]);
            only(t, P0, 2, rogue, &[K::Flying]);
        }),
        // "Whenever you commit a crime, create a 1/1 red Mercenary creature token with
        // '{T}: Target creature you control gets +1/+0 until end of turn. Activate only as
        // a sorcery.' This ability triggers only once each turn."
        ("At Knifepoint", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Craw Wurm");
            let g = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Grizzly Bears");
            p0_casts(t, "Shock", &[obj(b)]);
            p0_casts(t, "Regrowth", &[obj(mine)]);
            p1_casts(t, "Shock", &[pl(P0)]);
            assert_eq!(ntok(t, P0), 0, "your own things; an opponent's crime");
            ruling!("At Knifepoint", "As soon as you’re finished casting the spell, activating the ability, or putting the triggered ability on the stack, you’ve committed a crime.");
            let c = pay(t, P0, "Shock");
            let s = t.cast(P0, c).target(P1).go();
            t.resolve();
            assert_eq!(t.zone(s), Zone::Stack);
            // "During your turn, outlaws you control have first strike."
            let m = only(t, P0, 1, "1/1 red Mercenary creature +1", &[K::FirstStrike])[0];
            t.resolve_all();
            p0_casts(t, "Shock", &[pl(P1)]);
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            // An ability targeting a card in an opponent's graveyard, a turn later.
            next_turn(t);
            let d = t.battlefield(P0, "Withered Wretch");
            t.lands(P0, "Wastes", 1);
            act(t, P0, d, "exile target card", &[obj(g)]).unwrap();
            t.resolve_all();
            assert_eq!(ntok(t, P0), 2, "a new turn");
            use_mercenary(t, m);
        }),
    ]);
}
