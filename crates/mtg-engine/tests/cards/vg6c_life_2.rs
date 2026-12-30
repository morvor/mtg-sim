//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger when something
//! enters or leaves the battlefield, is cast, cycled or targeted, or a Saga gets its last
//! lore counter, and make players gain or lose life, each alone keeping a round-trip card
//! from being verified. Each case counts what triggers for the event and its near misses,
//! and checks every player's life total.

use super::vg6c_common::*;

#[test]
fn it_enters_with_a_choice() {
    cr!("603.6a", "603.3c", "700.2b", "119.3");
    cases(&[
        // "When this creature enters, choose one — • Bardic Inspiration — Target creature gets
        // +2/+2 until end of turn. • Song of Rest — You gain 3 life."
        ("Inspiring Bard", |_, n| {
            cr!("611.2a", "514.2");
            for m in [0, 1] {
                let mut t = TestGame::new(2);
                let b = board(&mut t);
                mode(&mut t, m);
                aim(&mut t, b.theirs);
                let c = self_enters(&mut t, n, 1);
                one_of_two(&t);
                unasked(&t);
                if m == 0 {
                    only_targets(&t, &[b.mine, b.theirs, c]);
                    are(&t, &[(b.mine, (2, 2)), (c, (3, 3))]);
                    life_is(&t, &[20, 20]);
                    wears_off(&mut t, b.theirs, (5, 5), (3, 3), &[]);
                } else {
                    life_is(&t, &[23, 20]);
                    are(&t, &[(b.theirs, (3, 3)), (c, (3, 3))]);
                    assert_eq!(aimed(&t), 0);
                }
            }
        }),
        // "When this creature enters, choose one — • You gain 2 life. • Target opponent loses 2
        // life."
        ("Inquisitor Exarch", |_, n| {
            for m in [0, 1] {
                let mut t = three();
                mode(&mut t, m);
                aim_at(&mut t, P2);
                self_enters(&mut t, n, 1);
                one_of_two(&t);
                unasked(&t);
                if m == 0 {
                    assert_eq!(aimed(&t), 0);
                    life_is(&t, &[22, 20, 20]);
                } else {
                    only_players(&t, &[P1, P2]);
                    life_is(&t, &[20, 20, 18]);
                }
            }
        }),
    ]);
}

#[test]
fn a_saga_a_cast_a_cycling() {
    cr!("119.3");
    cases(&[
        // "III — Target player loses 3 life and you gain 3 life."
        ("The Trickster-God's Heist", |_, n| {
            cr!("715.2b", "115.1d", "704.5s");
            ruling!("The Trickster-God's Heist", "the ability on the stack won't be affected if the Saga gains or loses counters, or if it leaves the battlefield");
            for (who, want) in [(P2, [23, 20, 17]), (P0, [20, 20, 20])] {
                let mut t = three();
                let saga = t.battlefield(P0, n);
                lore(&mut t, saga, 2);
                t.advance_to(P1, Step::Upkeep);
                aim_at(&mut t, who);
                trigger_at(&mut t, P0, Step::PrecombatMain, 1);
                only_players(&t, &[P0, P1, P2]);
                assert_eq!(t.counters(saga, "lore"), 3);
                if who == P2 {
                    vanish(&mut t, saga);
                }
                t.resolve_all();
                life_is(&t, &want);
                assert!(!t.on_battlefield(saga));
                unasked(&t);
            }
        }),
        // "When you cast this spell, target opponent loses 3 life and you gain 3 life."
        ("Abundant Maw", |_, n| {
            cr!("603.2", "601.2i");
            ruling!("Abundant Maw", "resolves before the spell that caused it to trigger. It resolves even if that spell is countered");
            let mut t = three();
            t.battlefield(P0, n);
            // It isn't cast here, and another spell is.
            enters(&mut t, P0, n, 0);
            cast_n(&mut t, P0, "Savannah Lions", &[], 0);
            t.resolve();
            stacked(&mut t, 0, "another creature you cast entered");
            aim_at(&mut t, P2);
            let s = cast_n(&mut t, P0, n, &[], 1);
            only_players(&t, &[P1, P2]);
            t.g.counter(s, None);
            t.resolve_all();
            life_is(&t, &[23, 20, 17]);
            assert!(t.in_graveyard(P0, n));
            aim_at(&mut t, P1);
            cast_n(&mut t, P0, n, &[], 1);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "the spell is still there");
            life_is(&t, &[26, 17, 17]);
            // Other spells while it's on the stack.
            cast_n(&mut t, P0, "Reach Through Mists", &[], 0);
            cast_n(&mut t, P1, "Reach Through Mists", &[], 0);
            t.resolve_all();
            life_is(&t, &[26, 17, 17]);
            unasked(&t);
        }),
        // "When you cycle this card, you may have target player lose life equal to the number
        // of Zombies on the battlefield."
        ("Gempalm Polluter", |_, n| {
            cr!("702.29c", "603.5", "608.2h");
            ruling!("Gempalm Polluter", "The triggered ability will resolve before you draw a card from the cycling ability");
            let mut t = three();
            t.battlefield(P0, "Scathe Zombies");
            t.battlefield(P0, "Grizzly Bears");
            t.lands(P1, "Warpath Ghoul", 2);
            // Not on the battlefield.
            t.graveyard(P0, "Scathe Zombies");
            discards_plainly(&mut t, n);
            aim_at(&mut t, P1);
            cycle(&mut t, n, &["Swamp", "Swamp"]);
            assert_eq!(t.stack_len(), 2);
            only_players(&t, &[P0, P1, P2]);
            t.battlefield(P0, "Scathe Zombies");
            t.answer_yes(P0, true);
            let hand = t.hand_size(P0);
            t.resolve();
            life_is(&t, &[20, 16, 20]);
            assert_eq!((t.stack_len(), t.hand_size(P0)), (1, hand));
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + 1);
            aim_at(&mut t, P2);
            cycle(&mut t, n, &["Swamp", "Swamp"]);
            t.answer_yes(P0, false);
            t.resolve_all();
            life_is(&t, &[20, 16, 20]);
            only_may(&t, P0, 2);
            // Another card is cycled.
            cycle(&mut t, "Barren Moor", &["Swamp"]);
            assert_eq!(t.stack_len(), 1);
        }),
    ]);
}

#[test]
fn it_enters_or_something_else_happens_to_it() {
    cr!("603.6a", "119.3");
    cases(&[
        // "When this creature enters or becomes the target of a spell or ability an opponent
        // controls, you gain 3 life."
        ("Shield Mare", |t, n| {
            cr!("603.2", "115.1");
            let b = board(t);
            let c = self_enters(t, n, 1);
            life_is(t, &[23, 20]);
            // Your own spell, and an opponent's spell with another target.
            casts(t, P0, "Giant Growth", &[obj(c)], 0);
            casts(t, P1, "Giant Growth", &[obj(b.mine)], 0);
            life_is(t, &[23, 20]);
            cast_n(t, P1, "Giant Growth", &[obj(c)], 1);
            t.resolve();
            life_is(t, &[26, 20]);
            assert_eq!(t.stack_len(), 1, "before the spell");
            t.resolve_all();
            let tim = t.battlefield(P1, "Prodigal Sorcerer");
            act(t, P1, tim, "1 damage", &[obj(c)]).expect("its ability");
            stacked(t, 2, "the target of an opponent's ability");
            t.resolve_all();
            life_is(t, &[29, 20]);
            let tim = t.battlefield(P0, "Prodigal Sorcerer");
            act(t, P0, tim, "1 damage", &[obj(c)]).expect("its ability");
            stacked(t, 1, "the target of your ability");
            t.resolve_all();
            life_is(t, &[29, 20]);
            unasked(t);
        }),
        // "When this creature enters or leaves the battlefield, you lose 3 life if you don't
        // control a Demon."
        ("Raving Oni-Slave", |t, n| {
            cr!("603.6c", "603.10a", "608.2c");
            t.battlefield(P1, "Renegade Demon");
            let c = self_enters(t, n, 1);
            life_is(t, &[17, 20]);
            let m = t.battlefield(P0, "Memnite");
            dying(t, m, 0);
            dying(t, c, 1);
            life_is(t, &[14, 20]);
            // The "if" is the effect's: it triggers with a Demon too.
            let demon = t.battlefield(P0, "Renegade Demon");
            let c = self_enters(t, n, 1);
            let d = self_enters(t, n, 1);
            goes(t, c, Zone::Hand(P0), 1);
            life_is(t, &[14, 20]);
            vanish(t, demon);
            goes(t, d, Zone::Exile, 1);
            life_is(t, &[11, 20]);
            unasked(t);
        }),
    ]);
}

#[test]
fn it_enters_and_life_changes_by_a_count() {
    cr!("603.6a", "119.3", "608.2h");
    cases(&[
        // "When this creature enters, each opponent loses life equal to the number of Vampires
        // you control. You gain life equal to the life lost this way."
        ("Malakir Bloodwitch", |_, n| {
            cr!("608.2c");
            let mut t = three();
            t.battlefield(P0, "Highborn Vampire");
            t.battlefield(P0, "Highborn Vampire");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Highborn Vampire");
            enters(&mut t, P0, "Falkenrath Reaver", 0);
            self_enters(&mut t, n, 1);
            life_is(&t, &[28, 16, 16]);
            assert_eq!(life_moved(&t), [(8, 0), (0, 4), (0, 4)]);
            unasked(&t);
        }),
        // "Converge — When this creature enters, each opponent loses X life and you gain X life,
        // where X is the number of colors of mana spent to cast this spell."
        ("Radiant Epicure", |_, n| {
            cr!("107.3", "106.1");
            ruling!(
                "Radiant Epicure",
                "then the number of colors spent to cast it will be zero"
            );
            ruling!("Radiant Epicure", "Colorless is not a color");
            let mut t = three();
            for l in ["Swamp", "Swamp", "Forest", "Island", "Wastes"] {
                t.battlefield(P0, l);
            }
            let c = t.hand(P0, n);
            cast_it(&mut t, c, 0);
            t.resolve();
            stacked(&mut t, 1, "it entered");
            t.resolve_all();
            life_is(&t, &[23, 17, 17]);
            self_enters(&mut t, n, 1);
            life_is(&t, &[23, 17, 17]);
            unasked(&t);
        }),
        // "Undergrowth — When this creature enters, you gain 1 life for each creature card in
        // your graveyard."
        ("Kraul Foragers", |t, n| {
            ruling!(
                "Kraul Foragers",
                "Creature cards with other types, such as artifact creature cards, count"
            );
            for c in ["Grizzly Bears", "Memnite", "Hill Giant", "Shock", "Forest"] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Grizzly Bears");
            t.lands(P0, "Grizzly Bears", 4);
            self_enters(t, n, 1);
            life_is(t, &[23, 20]);
            unasked(t);
        }),
        // "Devour 2. When this creature enters, you gain 2 life for each creature it devoured."
        ("Marrow Chomper", |t, n| {
            cr!("702.82a", "702.82b");
            let v: Vec<_> = (0..4).map(|_| t.battlefield(P0, "Memnite")).collect();
            // Sacrificed, but not devoured.
            sacs(t, P0, v[3], 0);
            let ate: Vec<_> = v[..3].iter().map(|c| obj(*c)).collect();
            t.answer_choose(P0, &ate);
            let c = self_enters(t, n, 1);
            assert_eq!(n1(t, c), 6);
            life_is(t, &[26, 20]);
            t.answer_choose(P0, &[]);
            self_enters(t, n, 1);
            life_is(t, &[26, 20]);
            unasked(t);
        }),
        // "When this creature enters, you gain life equal to the greatest toughness among other
        // creatures you control."
        ("Flourishing Hunter", |t, n| {
            // Its own toughness is greater, as is a noncreature's and an opponent's creature's.
            t.battlefield(P1, "Kami of Old Stone");
            self_enters(t, n, 1);
            life_is(t, &[20, 20]);
            let first = t.named_on_battlefield(n)[0];
            vanish(t, first);
            t.battlefield(P0, "Raging Poltergeist");
            t.battlefield(P0, "Kraken Hatchling");
            t.battlefield(P0, "Consulate Dreadnought");
            self_enters(t, n, 1);
            life_is(t, &[24, 20]);
            unasked(t);
        }),
    ]);
}

#[test]
fn it_enters_and_if_something_is_true() {
    cr!("603.6a", "603.4", "119.3");
    cases(&[
        // "Kicker {4}{G}. When this creature enters, if it was kicked, you gain 10 life."
        ("Krosan Druid", |t, n| {
            cr!("702.33d");
            ruling!("Krosan Druid", "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it");
            for (kicked, life) in [(false, 20), (true, 30)] {
                t.lands(P0, "Forest", 8);
                let c = t.hand(P0, n);
                t.cast(P0, c).kicked(kicked).go();
                t.resolve();
                stacked(t, usize::from(kicked), "it entered");
                t.resolve_all();
                life_is(t, &[life, 20]);
            }
            enters(t, P0, n, 0);
            unasked(t);
        }),
        // "Tribute 3. When this creature enters, if tribute wasn't paid, you gain 4 life."
        ("Snake of the Golden Grove", |t, n| {
            cr!("702.104a", "702.104b");
            t.answer_yes(P1, true);
            let c = enters(t, P0, n, 0);
            assert_eq!(n1(t, c), 3);
            life_is(t, &[20, 20]);
            t.answer_yes(P1, false);
            t.enter(P0, n);
            stacked(t, 1, "tribute wasn't paid");
            let m = t.enter(P0, "Savannah Lions");
            stacked(t, 1, "only its own tribute");
            vanish(t, m);
            only_may(t, P1, 2);
            // It needn't be there any more.
            let c = t.named_on_battlefield(n)[1];
            assert_eq!(n1(t, c), 0);
            moves(t, c, Zone::Exile);
            life_is(t, &[24, 20]);
            only_may(t, P1, 2);
        }),
        // "Drain Life — When this creature enters, if you cast it, target opponent loses half
        // their life, rounded up. You gain life equal to the life lost this way."
        ("Shard of the Nightbringer", |_, n| {
            cr!("107.1a", "608.2c");
            let mut t = three();
            enters(&mut t, P0, n, 0);
            set_life(&mut t, P0, 5);
            set_life(&mut t, P2, 17);
            aim_at(&mut t, P2);
            cast_n(&mut t, P0, n, &[], 0);
            t.resolve();
            stacked(&mut t, 1, "you cast it");
            only_players(&t, &[P1, P2]);
            t.resolve_all();
            life_is(&t, &[14, 20, 8]);
            // Another creature you cast.
            cast_n(&mut t, P0, "Savannah Lions", &[], 0);
            t.resolve();
            stacked(&mut t, 0, "another creature you cast entered");
            unasked(&t);
        }),
        // "Metalcraft — When this creature enters, if you control three or more artifacts,
        // target player loses 4 life and you gain 4 life."
        ("Bleak Coven Vampires", |_, n| {
            let mut t = three();
            t.lands(P0, "Forest", 3);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P0, "Memnite");
            t.lands(P1, "Sol Ring", 3);
            enters(&mut t, P0, n, 0);
            let third = t.battlefield(P0, "Sol Ring");
            enters(&mut t, P0, "Grizzly Bears", 0);
            aim_at(&mut t, P2);
            self_enters(&mut t, n, 1);
            only_players(&t, &[P0, P1, P2]);
            life_is(&t, &[24, 20, 16]);
            let fourth = t.battlefield(P0, "Sol Ring");
            aim_at(&mut t, P1);
            self_enters(&mut t, n, 1);
            life_is(&t, &[28, 16, 16]);
            // Two are left as it would resolve.
            vanish(&mut t, fourth);
            aim_at(&mut t, P1);
            t.enter(P0, n);
            stacked(&mut t, 1, "three artifacts");
            moves(&mut t, third, Zone::Exile);
            life_is(&t, &[28, 16, 16]);
            unasked(&t);
        }),
        // "When this creature enters, if your life total is less than 7, your life total becomes
        // 7."
        ("Elderscale Wurm", |t, n| {
            cr!("119.5");
            let gained = |t: &TestGame| t.g.history.life_gained.get(&P0).copied();
            set_life(t, P0, 7);
            set_life(t, P1, 2);
            let c = enters(t, P0, n, 0);
            vanish(t, c);
            for low in [6, 3] {
                set_life(t, P0, low);
                let c = self_enters(t, n, 1);
                life_is(t, &[7, 2]);
                vanish(t, c);
            }
            assert_eq!(gained(t), Some(5), "1 and 4");
            set_life(t, P0, 3);
            t.enter(P0, n);
            stacked(t, 1, "less than 7");
            set_life(t, P0, 9);
            t.resolve_all();
            life_is(t, &[9, 2]);
            set_life(t, P0, 3);
            enters(t, P0, "Savannah Lions", 0);
            unasked(t);
        }),
    ]);
}

#[test]
fn it_enters_and_you_gain_life_and_more() {
    cr!("603.6a", "119.3");
    cases(&[
        // "When this creature enters, you gain 3 life and get {E}{E}{E} (three energy
        // counters)."
        ("Reservoir Walker", |t, n| {
            cr!("107.14", "122.1");
            self_enters(t, n, 1);
            life_is(t, &[23, 20]);
            assert_eq!([P0, P1].map(|p| energy(t, p)), [3, 0]);
            unasked(t);
        }),
        // "When this creature enters, you may put a name sticker on it. You gain X life, where X
        // is the number of unique vowels on that sticker. (The vowels are A, E, I, O, U, and
        // Y.)"
        ("_____ Bird Gets the Worm", |_, n| {
            cr!("123.3", "123.6e", "603.5");
            use mtg_engine::stickers::{self, *};
            for accept in [true, false] {
                let mut t = TestGame::new(2);
                let st = |kind| StickerDef {
                    kind,
                    ticket_cost: 0,
                };
                let sheet = StickerSheet {
                    name: "Test Sheet".into(),
                    stickers: vec![
                        st(StickerKind::Name("Banana".into())),
                        st(StickerKind::Name("Eyrie".into())),
                        st(StickerKind::PowerToughness(6, 5)),
                    ],
                };
                stickers::choose_sheets(&mut t.g, P0, vec![sheet], SheetFormat::Limited).unwrap();
                let bears = t.battlefield(P0, "Grizzly Bears");
                t.answer_yes(P0, accept);
                pick(&mut t, 1);
                let c = self_enters(&mut t, n, 1);
                only_may(&t, P0, 1);
                if accept {
                    let of = |d: &Decision| match d {
                        Decision::ChooseOption { options, .. } => Some(options.len()),
                        _ => None,
                    };
                    let first = t.asked().iter().find_map(|(_, d)| of(d));
                    assert_eq!(first, Some(2), "a name sticker");
                }
                assert_eq!(stickers::is_stickered(&t.g, c), accept);
                assert!(!stickers::is_stickered(&t.g, bears));
                assert_eq!(t.pt(c), (2, 4));
                // E, Y and I: three of its four different letters, five in all.
                life_is(&t, &[if accept { 23 } else { 20 }, 20]);
                assert_eq!(t.obj_now(c).chars.name.contains("Eyrie"), accept);
            }
        }),
        // "When this creature enters, you may put target enchantment card from your graveyard on
        // top of your library. If you do, you gain life equal to its mana value."
        ("Lagonna-Band Storyteller", |t, n| {
            cr!("603.5", "608.2h", "115.1d");
            let two = t.graveyard(P0, "Intangible Virtue");
            let three = t.graveyard(P0, "Boggart Shenanigans");
            t.graveyard(P0, "Hill Giant");
            t.graveyard(P1, "Boggart Shenanigans");
            t.battlefield(P0, "Boggart Shenanigans");
            for (accept, c) in [(false, two), (true, three)] {
                aim(t, c);
                t.answer_yes(P0, accept);
                let library = t.library_size(P0);
                self_enters(t, n, 1);
                only_targets(t, &[two, three]);
                if accept {
                    assert_eq!(top(t, P0), t.g.current(three));
                    assert_eq!(t.library_size(P0), library + 1);
                    life_is(t, &[23, 20]);
                } else {
                    assert_eq!(t.zone(two), Zone::Graveyard(P0));
                    life_is(t, &[20, 20]);
                }
            }
            only_may(t, P0, 2);
            // The card is gone: nothing happens.
            aim(t, two);
            t.enter(P0, n);
            stacked(t, 1, "it entered");
            t.answer_yes(P0, true);
            moves(t, two, Zone::Exile);
            life_is(t, &[23, 20]);
        }),
    ]);
}

#[test]
fn a_land_enters() {
    cr!("603.6a", "119.3");
    cases(&[
        // "Whenever a land an opponent controls enters, that player loses 2 life and you gain 2
        // life."
        ("Polluted Bonds", |_, n| {
            let mut t = three();
            t.battlefield(P0, n);
            enters(&mut t, P0, "Forest", 0);
            enters(&mut t, P1, "Memnite", 0);
            enters(&mut t, P2, "Forest", 1);
            life_is(&t, &[22, 20, 18]);
            enters(&mut t, P2, "Desert", 1);
            enters(&mut t, P1, "Forest", 1);
            life_is(&t, &[26, 18, 16]);
            unasked(&t);
        }),
        // "Landfall — Whenever a land you control enters, choose one — • Target creature gets
        // +1/+0 and gains deathtouch until end of turn. • Each opponent loses 1 life and you
        // gain 1 life."
        ("Retreat to Hagra", |_, n| {
            cr!("603.3c", "700.2b", "611.2a", "514.2", "702.2b");
            for m in [0, 1] {
                let mut t = three();
                t.battlefield(P0, n);
                let b = board(&mut t);
                enters(&mut t, P1, "Forest", 0);
                enters(&mut t, P0, "Sol Ring", 0);
                mode(&mut t, m);
                aim(&mut t, b.theirs);
                plays_n(&mut t, "Forest", 1);
                one_of_two(&t);
                unasked(&t);
                if m == 0 {
                    only_targets(&t, &[b.mine, b.theirs]);
                    life_is(&t, &[20, 20, 20]);
                    is(&t, b.mine, (2, 2), &[]);
                    wears_off(&mut t, b.theirs, (4, 3), (3, 3), &[K::Deathtouch]);
                } else {
                    assert_eq!(aimed(&t), 0);
                    life_is(&t, &[21, 19, 19]);
                    is(&t, b.theirs, (3, 3), &[]);
                    mode(&mut t, m);
                    enters(&mut t, P0, "Desert", 1);
                    life_is(&t, &[22, 18, 18]);
                }
            }
        }),
        // "Landfall — Whenever a land you control enters, you gain 1 life. If this is the second
        // time this ability has resolved this turn, investigate."
        ("Jake Sisko, War Correspondent", |t, n| {
            cr!("608.2c", "701.16a");
            t.battlefield(P0, n);
            enters(t, P1, "Forest", 0);
            enters(t, P0, "Memnite", 0);
            plays_n(t, "Forest", 1);
            life_is(t, &[21, 20]);
            assert_eq!(all_tokens(t, P0).len(), 0);
            enters(t, P0, "Desert", 1);
            life_is(t, &[22, 20]);
            made1(t, P0, "colorless Clue artifact +1");
            enters(t, P0, "Forest", 1);
            life_is(t, &[23, 20]);
            assert_eq!(all_tokens(t, P0).len(), 1, "only the second time");
            next_turn(t);
            enters(t, P0, "Forest", 1);
            life_is(t, &[24, 20]);
            assert_eq!(all_tokens(t, P0).len(), 1, "the first time this turn");
            enters(t, P0, "Forest", 1);
            assert_eq!(all_tokens(t, P0).len(), 2);
            unasked(t);
        }),
        // "Landfall — Whenever a land you control enters, this creature gains flying until end
        // of turn and you gain 1 life."
        ("Rabaroo Troop", |t, n| {
            cr!("611.2a", "514.2", "702.9b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            enters(t, P1, "Forest", 0);
            enters(t, P0, "Memnite", 0);
            is(t, c, (3, 5), &[]);
            plays_n(t, "Forest", 1);
            life_is(t, &[21, 20]);
            is(t, b.mine, (2, 2), &[]);
            enters(t, P0, "Desert", 1);
            life_is(t, &[22, 20]);
            assert!(!could_block(t, c, b.theirs));
            wears_off(t, c, (3, 5), (3, 5), &[K::Flying]);
            unasked(t);
        }),
        // "Whenever a nonbasic land an opponent controls enters, you gain 1 life."
        ("Spectrum Sentinel", |_, n| {
            cr!("205.4c");
            let mut t = three();
            t.battlefield(P0, n);
            enters(&mut t, P0, "Desert", 0);
            enters(&mut t, P1, "Snow-Covered Forest", 0);
            enters(&mut t, P1, "Sol Ring", 0);
            // A basic land type doesn't make it basic.
            enters(&mut t, P1, "Savannah", 1);
            enters(&mut t, P2, "Desert", 1);
            life_is(&t, &[22, 20, 20]);
            unasked(&t);
        }),
    ]);
}

#[test]
fn a_player_casts_a_spell() {
    cr!("603.2", "601.2i", "119.3");
    cases(&[
        // "Whenever a player casts a black spell, you may pay {1}. If you do, target player
        // loses 1 life."
        ("Smolder Initiate", |_, n| {
            cr!("603.3d", "118.12", "105.2");
            let mut t = three();
            t.battlefield(P0, n);
            let w = t.lands(P0, "Wastes", 3);
            t.lands(P1, "Wastes", 3);
            casts_on_turn(&mut t, P1, "Divination", &[], 0);
            t.resolve_all();
            aim_at(&mut t, P2);
            casts_on_turn(&mut t, P1, "Night's Whisper", &[], 1);
            only_players(&t, &[P0, P1, P2]);
            may_pay(&mut t, true, &w, 1);
            life_is(&t, &[20, 20, 19]);
            assert_eq!(t.stack_len(), 1, "before the spell");
            t.resolve_all();
            life_is(&t, &[20, 18, 19]);
            // Yours too; this time you decline.
            aim_at(&mut t, P1);
            casts_on_turn(&mut t, P0, "Dark Ritual", &[], 1);
            may_pay(&mut t, false, &w, 1);
            t.resolve_all();
            life_is(&t, &[20, 18, 19]);
            only_may(&t, P0, 2);
            // Without mana you can't.
            t.g.player_mut(P0).mana_pool.empty();
            for l in &w {
                tap(&mut t, *l);
            }
            aim_at(&mut t, P1);
            cast_n(&mut t, P2, "Dark Ritual", &[], 1);
            may_pay(&mut t, true, &[], 0);
            life_is(&t, &[20, 18, 19]);
        }),
        // "Whenever a player casts a Goblin spell, you may pay {G}. If you do, you gain 2 life."
        ("Bog-Strider Ash", |t, n| {
            cr!("118.12", "308.1");
            t.battlefield(P0, n);
            let f = t.lands(P0, "Forest", 3);
            t.lands(P1, "Forest", 3);
            casts_on_turn(t, P1, "Gray Ogre", &[], 0);
            t.resolve_all();
            casts_on_turn(t, P1, "Mons's Goblin Raiders", &[], 1);
            may_pay(t, true, &f, 1);
            life_is(t, &[22, 20]);
            t.resolve_all();
            // A kindred instant, and your own.
            casts_on_turn(t, P0, "Tarfire", &[pl(P1)], 1);
            may_pay(t, false, &f, 1);
            cast_n(t, P1, "Tarfire", &[pl(P1)], 1);
            t.answer_yes(P0, false);
            t.resolve_all();
            life_is(t, &[22, 16]);
            only_may(t, P0, 3);
            // Only green mana pays.
            for l in &f {
                tap(t, *l);
            }
            let w = t.lands(P0, "Wastes", 2);
            casts_on_turn(t, P1, "Mons's Goblin Raiders", &[], 1);
            may_pay(t, true, &w, 0);
            life_is(t, &[22, 16]);
            t.resolve_all();
            enters(t, P1, "Mons's Goblin Raiders", 0);
        }),
        // "Whenever a player casts a Kithkin spell, you may have target player lose 1 life."
        ("Quill-Slinger Boggart", |_, n| {
            cr!("603.3d", "603.5");
            let mut t = three();
            t.battlefield(P0, n);
            casts_on_turn(&mut t, P1, "Savannah Lions", &[], 0);
            t.resolve_all();
            aim_at(&mut t, P2);
            casts_on_turn(&mut t, P1, "Goldmeadow Dodger", &[], 1);
            only_players(&t, &[P0, P1, P2]);
            t.answer_yes(P0, true);
            t.resolve();
            life_is(&t, &[20, 20, 19]);
            t.resolve_all();
            aim_at(&mut t, P2);
            casts_on_turn(&mut t, P0, "Goldmeadow Dodger", &[], 1);
            t.answer_yes(P0, false);
            t.resolve_all();
            life_is(&t, &[20, 20, 19]);
            // P1's changeling instant in P0's turn.
            let lions = t.named_on_battlefield("Savannah Lions")[0];
            aim_at(&mut t, P0);
            cast_n(&mut t, P1, "Crib Swap", &[obj(lions)], 1);
            t.answer_yes(P0, true);
            t.resolve_all();
            life_is(&t, &[19, 20, 19]);
            only_may(&t, P0, 3);
            enters(&mut t, P0, "Goldmeadow Dodger", 0);
        }),
        // "As this artifact enters, choose a color. Whenever a player casts a spell of the
        // chosen color, you may pay {2}. If you do, you gain 2 life."
        ("Jeweled Torque", |t, n| {
            cr!("118.12", "105.2", "607.2d");
            pick_color(t, "red");
            enters(t, P0, n, 0);
            five_colors(t);
            let w = t.lands(P0, "Wastes", 4);
            t.lands(P1, "Wastes", 2);
            casts_on_turn(t, P1, "Divination", &[], 0);
            t.resolve_all();
            casts_on_turn(t, P1, "Sol Ring", &[], 0);
            t.resolve_all();
            // A spell of several colors, one of them the chosen one.
            casts_on_turn(t, P1, "Boros Swiftblade", &[], 1);
            may_pay(t, true, &w, 2);
            life_is(t, &[22, 20]);
            t.resolve_all();
            casts_on_turn(t, P0, "Gray Ogre", &[], 1);
            may_pay(t, false, &w, 2);
            t.resolve_all();
            life_is(t, &[22, 20]);
            only_may(t, P0, 2);
            // P1's, in P0's turn.
            cast_n(t, P1, "Shock", &[pl(P1)], 1);
            t.answer_yes(P0, false);
            t.resolve_all();
            life_is(t, &[22, 18]);
            // {1} isn't enough.
            for l in t.named_on_battlefield("Wastes") {
                tap(t, l);
            }
            t.battlefield(P0, "Wastes");
            casts_on_turn(t, P1, "Gray Ogre", &[], 1);
            may_pay(t, true, &w, 0);
            life_is(t, &[22, 18]);
        }),
        // "Whenever a player casts a spell, that player gains X life, where X is the number of
        // cards in all graveyards with the same name as that spell."
        ("Aven Shrine", |_, n| {
            cr!("201.2a", "608.2h");
            let mut t = three();
            t.battlefield(P0, n);
            t.graveyard(P0, "Divination");
            t.graveyard(P1, "Divination");
            t.graveyard(P2, "Divination");
            t.graveyard(P2, "Shock");
            t.hand(P0, "Divination");
            casts_on_turn(&mut t, P1, "Divination", &[], 1);
            t.resolve();
            // (The spell itself is still on the stack.)
            life_is(&t, &[20, 23, 20]);
            t.resolve_all();
            casts_on_turn(&mut t, P0, "Divination", &[], 1);
            t.resolve_all();
            life_is(&t, &[24, 23, 20]);
            casts_on_turn(&mut t, P2, "Memnite", &[], 1);
            t.resolve_all();
            life_is(&t, &[24, 23, 20]);
            // Not in their own turn.
            cast_n(&mut t, P1, "Shock", &[pl(P0)], 1);
            t.resolve();
            life_is(&t, &[24, 24, 20]);
            unasked(&t);
        }),
        // "Whenever a player casts a spell, they lose 1 life for each spell they've cast this
        // turn."
        ("Rug of Smothering", |_, n| {
            cr!("608.2h", "608.2i");
            let mut t = three();
            // Before the Rug was there.
            casts_on_turn(&mut t, P1, "Memnite", &[], 0);
            t.resolve_all();
            t.battlefield(P0, n);
            casts_on_turn(&mut t, P1, "Memnite", &[], 1);
            t.resolve_all();
            life_is(&t, &[20, 18, 20]);
            casts_on_turn(&mut t, P2, "Memnite", &[], 1);
            t.resolve_all();
            life_is(&t, &[20, 18, 19]);
            casts_on_turn(&mut t, P0, "Memnite", &[], 1);
            // Counted as it resolves: both abilities see two spells.
            cast_n(&mut t, P0, "Reach Through Mists", &[], 1);
            t.resolve_all();
            life_is(&t, &[16, 18, 19]);
            // In another player's turn.
            next_main(&mut t, P2);
            cast_n(&mut t, P1, "Reach Through Mists", &[], 1);
            t.resolve_all();
            life_is(&t, &[16, 17, 19]);
            unasked(&t);
        }),
    ]);
}
