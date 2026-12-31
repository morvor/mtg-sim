//! Structure-coverage tests (item `verified-gap-6`): other triggered abilities that search a
//! library (as a step begins, when it dies, whenever another permanent enters, a spell is
//! cast, a creature attacks, deals or is dealt damage), each alone keeping a round-trip card
//! from being verified. Each case counts what triggers for the event and its near misses, and
//! checks exactly which cards could be found and how many, where they went, tapped or not,
//! whether they were revealed, and who searched and shuffled.

use super::vg6c_common::*;

/// A basic land card, put onto the battlefield tapped.
const LAND: Hunt = Hunt {
    yes: &[
        "Forest",
        "Mountain",
        "Swamp",
        "Wastes",
        "Snow-Covered Island",
    ],
    no: &["Tropical Island", "Karplusan Forest", "Grizzly Bears"],
    n: (0, 1),
    put: Put::Tapped,
    reveal: false,
};

/// A card revealed and put into the hand.
const HAND: Hunt = Hunt {
    put: Put::Hand,
    reveal: true,
    ..LAND
};

/// A three-player game where P0 controls P1's `n`, never draws, and has `h`'s cards in their
/// library.
fn with(n: &str, h: &Hunt) -> (TestGame, ObjectId, Vec<ObjectId>) {
    let mut t = three();
    never_draws(&mut t);
    let yes = stock(&mut t, h);
    let c = lent(&mut t, n);
    (t, c, yes)
}

/// Whose turn it is, or who controls the source, in turn: P0, P1, P0, ...
fn by_turns() -> impl Iterator<Item = PlayerId> {
    [P0, P1].into_iter().cycle()
}

/// It's P0's next upkeep, where one ability triggered; none did in the others' upkeeps.
#[track_caller]
fn to_upkeep(t: &mut TestGame) {
    trigger_at(t, P1, Step::Upkeep, 0);
    trigger_at(t, P2, Step::Upkeep, 0);
    trigger_at(t, P0, Step::Upkeep, 1);
}

#[test]
fn as_a_step_begins() {
    cr!("603.2b", "701.23a", "701.24a");
    cases(&[
        // "Survival — At the beginning of your second main phase, if this creature is tapped, you
        // may search your library for a card, put it into your graveyard, then shuffle."
        ("Cynical Loner", |_, n| {
            cr!("505.1", "603.4", "701.23d", "701.23e");
            ruling!(
                "Cynical Loner",
                "isn't tapped when your second main phase begins, the ability won't trigger at all"
            );
            ruling!("Cynical Loner", "that creature is untapped when the ability begins to resolve, that ability won't do anything");
            ruling!(
                "Cynical Loner",
                "use its tapped or untapped status as it last existed on the battlefield"
            );
            let h = Hunt {
                yes: &["Forest", "Shock"],
                no: &[],
                n: (1, 1),
                put: Put::Yard,
                reveal: false,
            };
            let (mut t, c, _) = with(n, &h);
            let main2 = Step::PostcombatMain;
            let other = t.battlefield(P0, "Grizzly Bears");
            tap(&mut t, other);
            trigger_at(&mut t, P0, main2, 0);
            tap(&mut t, c);
            trigger_at(&mut t, P1, main2, 0);
            let round = |t: &mut TestGame, c: ObjectId| {
                next_main(t, P0);
                tap(t, c);
                trigger_at(t, P0, main2, 1);
            };
            round(&mut t, c);
            declines(&mut t);
            round(&mut t, c);
            untap(&mut t, c);
            no_search(&mut t);
            // P1 has it back as the ability resolves.
            round(&mut t, c);
            give(&mut t, c, P1);
            t.answer_yes(P0, true);
            let any = all_of(&t, P0);
            seek(&mut t, P0, &any, &[7], &h);
            give(&mut t, c, P0);
            round(&mut t, c);
            moves_only(&mut t, c, Zone::Exile);
            t.answer_yes(P0, true);
            let any = all_of(&t, P0);
            seek(&mut t, P0, &any, &[0], &h);
            // P0's own, put into their library in response, is found there.
            let c = t.battlefield(P0, n);
            round(&mut t, c);
            moves_only(&mut t, c, Zone::Library(P0));
            t.answer_yes(P0, true);
            let any = all_of(&t, P0);
            assert_eq!(any.last(), Some(&t.g.current(c)));
            seek(&mut t, P0, &any, &[any.len() - 1], &h);
            only_may(&t, P0, 4);
        }),
        // "At the beginning of your upkeep, you may pay 2 life. If you do, search your library
        // for a card, then shuffle and put that card on top."
        ("Bringer of the Black Dawn", |_, n| {
            cr!("118.12", "119.4", "701.23d", "701.23e", "701.24b");
            let h = Hunt {
                yes: &["Forest", "Shock"],
                no: &[],
                n: (1, 1),
                put: Put::Top,
                reveal: false,
            };
            let (mut t, c, _) = with(n, &h);
            to_upkeep(&mut t);
            declines(&mut t);
            life_is(&t, &[20, 20, 20]);
            // P1 has it back as the ability resolves.
            to_upkeep(&mut t);
            give(&mut t, c, P1);
            t.answer_yes(P0, true);
            let any = all_of(&t, P0);
            seek(&mut t, P0, &any, &[7], &h);
            life_is(&t, &[18, 20, 20]);
            vanish(&mut t, c);
            // P0's own, put into their library in response, is found there.
            let c = t.battlefield(P0, n);
            to_upkeep(&mut t);
            moves_only(&mut t, c, Zone::Library(P0));
            t.answer_yes(P0, true);
            let any = all_of(&t, P0);
            assert_eq!(any.last(), Some(&t.g.current(c)));
            seek(&mut t, P0, &any, &[any.len() - 1], &h);
            life_is(&t, &[16, 20, 20]);
            only_may(&t, P0, 3);
            t.battlefield(P0, n);
            to_upkeep(&mut t);
            set_life(&mut t, P0, 1);
            t.answer_yes(P0, true);
            no_search(&mut t);
            life_is(&t, &[1, 20, 20]);
        }),
        // "At the beginning of your upkeep, you may sacrifice this creature. If you do, search
        // your library for a Demon card, reveal that card, put it into your hand, then shuffle."
        ("Blood Speaker", |_, n| {
            cr!("118.12", "701.21a", "701.23b", "702.73a");
            let h = Hunt {
                yes: &[
                    "Crib Swap",
                    "Rakdos, Lord of Riots",
                    "Rune-Scarred Demon",
                    "Scourge of Numai",
                ],
                no: &["Blood Speaker", "Embalmed Brawler", "Forest"],
                ..HAND
            };
            for take in [vec![1], vec![]] {
                let (mut t, c, yes) = with(n, &h);
                to_upkeep(&mut t);
                declines(&mut t);
                assert!(t.on_battlefield(c));
                to_upkeep(&mut t);
                t.answer_yes(P0, true);
                seek(&mut t, P0, &yes, &take, &h);
                assert_eq!(t.zone(c), Zone::Graveyard(P1), "sacrificed");
                only_may(&t, P0, 2);
            }
            // P1 has it back as P0 would sacrifice it.
            let (mut t, c, _) = with(n, &h);
            to_upkeep(&mut t);
            give(&mut t, c, P1);
            t.answer_yes(P0, true);
            no_search(&mut t);
            assert!(t.on_battlefield(c));
            // It's gone as it would be sacrificed.
            let (mut t, c, _) = with(n, &h);
            to_upkeep(&mut t);
            moves_only(&mut t, c, Zone::Exile);
            t.answer_yes(P0, true);
            no_search(&mut t);
        }),
        // "At the beginning of your upkeep, you may search your library for a Rat card, reveal it,
        // put it into your hand, then shuffle."
        ("Ratcatcher", |_, n| {
            cr!("701.23b", "702.73a");
            let h = Hunt {
                yes: &["Bog Rats", "Crib Swap", "Gobhobbler Rats", "Tunnel Rats"],
                no: &["Ratcatcher", "Grizzly Bears", "Forest"],
                ..HAND
            };
            let (mut t, c, yes) = with(n, &h);
            // Once it has triggered, P1 has it back every other time.
            let mut whose = by_turns();
            let asked = rounds(&mut t, &yes, true, &h, |t| {
                give(t, c, P0);
                to_upkeep(t);
                give(t, c, whose.next().unwrap());
                None
            });
            only_may(&t, P0, asked);
        }),
        // "III — Search your library for a card named Halvar, God of Battle or an Equipment card,
        // reveal it, put it into your hand, then shuffle."
        ("Forging the Tyrite Sword", |_, n| {
            cr!("715.2b", "704.5s", "201.2", "701.23b");
            ruling!("Forging the Tyrite Sword", "the ability on the stack won’t be affected if the Saga gains or loses counters, or if it leaves the battlefield");
            let h = Hunt {
                yes: &[
                    "Halvar, God of Battle",
                    "Behemoth Sledge",
                    "Bonesplitter",
                    "Halvar, God of Battle",
                ],
                no: &["Isamaru, Hound of Konda", "Sol Ring", "Pacifism"],
                ..HAND
            };
            for (take, gone) in [
                (vec![3], None),
                (vec![1], Some(true)),
                (vec![2], Some(false)),
                (vec![], None),
            ] {
                let (mut t, saga, yes) = with(n, &h);
                lore(&mut t, saga, 2);
                trigger_at(&mut t, P1, Step::PrecombatMain, 0);
                trigger_at(&mut t, P0, Step::PrecombatMain, 1);
                assert_eq!(t.counters(saga, "lore"), 3);
                // It's exiled, or P1 has it back.
                match gone {
                    Some(true) => moves_only(&mut t, saga, Zone::Exile),
                    Some(false) => give(&mut t, saga, P1),
                    None => {}
                }
                seek(&mut t, P0, &yes, &take, &h);
                t.settle();
                assert!(!t.on_battlefield(saga));
                assert!(all_tokens(&t, P0).is_empty(), "no Treasure");
                unasked(&t);
            }
        }),
    ]);
}

#[test]
fn when_it_is_put_into_a_graveyard() {
    cr!("603.6c", "603.10a", "701.23a", "701.23b", "701.24a");
    cases(&[
        // "When Kura dies, choose one — • Search your library for up to three land cards, reveal
        // them, put them into your hand, then shuffle. • Create an X/X green Spirit creature
        // token, where X is the number of lands you control."
        ("Kura, the Boundless Sky", |_, n| {
            cr!("700.2b", "700.4", "608.2h");
            let h = Hunt {
                yes: &[
                    "Forest",
                    "Tropical Island",
                    "Dryad Arbor",
                    "Karplusan Forest",
                    "Wastes",
                ],
                no: &["Grizzly Bears", "Sol Ring", "Shock"],
                n: (0, 3),
                ..HAND
            };
            let (mut t, c, yes) = with(n, &h);
            vanish(&mut t, c);
            let mut turns = by_turns();
            rounds(&mut t, &yes, false, &h, |t| {
                jump(t, turns.next().unwrap());
                let c = lent(t, n);
                mode(t, 0);
                destroyed(t, c);
                one_of_two(t);
                None
            });
            // In P1's turn, with a land of P1's and a token among P0's.
            jump(&mut t, P1);
            let c = lent(&mut t, n);
            lent(&mut t, "Forest");
            let arbor = token_enters(&mut t, P0, "Dryad Arbor", 0);
            t.lands(P1, "Forest", 2);
            for b in ["Grizzly Bears", "Isamaru, Hound of Konda"] {
                let b = t.battlefield(P0, b);
                dying(&mut t, b, 0);
            }
            mode(&mut t, 1);
            destroyed(&mut t, c);
            t.battlefield(P0, "Dryad Arbor");
            no_search(&mut t);
            // P1's Forest, the token, what paid for it (three Islands) and Dryad Arbor.
            let spirit = all_tokens(&t, P0).into_iter().find(|x| *x != arbor);
            let spirit = spirit.expect("a token");
            assert_eq!([P0, P1, P2].map(|p| all_tokens(&t, p).len()), [2, 0, 0]);
            is_tok(&t, P0, spirit, "6/6 green Spirit creature");
            t.battlefield(P0, "Forest");
            assert_eq!(t.pt(spirit), (6, 6), "X is fixed");
            let c = t.battlefield(P0, n);
            goes(&mut t, c, Zone::Hand(P0), 0);
            unasked(&t);
            // Without lands, a 0/0, which dies.
            let (mut t, c, _) = with(n, &h);
            mode(&mut t, 1);
            destroyed(&mut t, c);
            no_search(&mut t);
            assert!(all_tokens(&t, P0).is_empty());
            let made = |e: &&Event| matches!(e, Event::TokenCreated { .. });
            assert_eq!(t.g.turn_events.iter().filter(made).count(), 1);
        }),
        // "When enchanted creature dies, you may search your library for a card named Infectious
        // Bloodlust, reveal it, put it into your hand, then shuffle."
        ("Infectious Bloodlust", |_, n| {
            cr!("700.4", "201.2");
            let h = Hunt {
                yes: &[n, n, n],
                no: &["Rancor", "Shock"],
                ..HAND
            };
            let (mut t, c, yes) = with(n, &h);
            vanish(&mut t, c);
            // An opponent's creature, whose controller isn't asked, nor is the Aura's owner.
            let wears = |t: &mut TestGame| {
                let b = t.battlefield(P1, "Grizzly Bears");
                let a = lent(t, "Infectious Bloodlust");
                attach(t, a, b);
                (a, b)
            };
            let mut turns = by_turns();
            let asked = rounds(&mut t, &yes, true, &h, |t| {
                jump(t, turns.next().unwrap());
                let (a, b) = wears(t);
                destroyed(t, b);
                assert_eq!(t.zone(a), Zone::Graveyard(P1));
                None
            });
            // On a token; P0's own Aura, put into their library in response, is found there.
            let b = soldiers(&mut t, P1)[0];
            let a = t.battlefield(P0, n);
            attach(&mut t, a, b);
            destroyed(&mut t, b);
            assert_eq!(t.zone(a), Zone::Graveyard(P0));
            moves_only(&mut t, a, Zone::Library(P0));
            t.answer_yes(P0, true);
            let mut v = left(&t, P0, &yes);
            v.push(t.g.current(a));
            seek(&mut t, P0, &v, &[v.len() - 1], &h);
            let (a, b) = wears(&mut t);
            let other = t.battlefield(P1, "Grizzly Bears");
            dying(&mut t, other, 0);
            goes(&mut t, b, Zone::Hand(P1), 0);
            assert!(!t.on_battlefield(a));
            let (a, _) = wears(&mut t);
            dying(&mut t, a, 0);
            only_may(&t, P0, asked + 1);
        }),
        // "When this creature dies, search your library for a creature card with power or
        // toughness 6 or greater, reveal it, put it into your hand, then shuffle."
        ("Rootless Yew", |_, n| {
            cr!("700.4");
            let h = Hunt {
                yes: &[
                    "Craw Wurm",
                    "Sphinx of the Steel Wind",
                    "Force of Savagery",
                    "Redwood Treefolk",
                    "Wall of Stone",
                ],
                no: &[
                    "Rootless Yew",
                    "Blanchwood Treefolk",
                    "Colossal Plow",
                    "Forest",
                ],
                ..HAND
            };
            dies_seek(n, false, h);
        }),
        // "When this creature dies, you may search your library for up to three Forest cards, put
        // them onto the battlefield tapped, then shuffle."
        ("Seedguide Ash", |_, n| {
            cr!("700.4", "110.2a");
            let h = Hunt {
                yes: &[
                    "Forest",
                    "Snow-Covered Forest",
                    "Tropical Island",
                    "Dryad Arbor",
                    "Forest",
                ],
                no: &["Island", "Karplusan Forest", "Grizzly Bears"],
                n: (0, 3),
                ..LAND
            };
            dies_seek(n, true, h);
        }),
        // "When Flagstones of Trokair is put into a graveyard from the battlefield, you may search
        // your library for a Plains card, put it onto the battlefield tapped, then shuffle."
        ("Flagstones of Trokair", |_, n| {
            cr!("110.2a");
            let h = Hunt {
                yes: &["Plains", "Snow-Covered Plains", "Tundra"],
                no: &[
                    "Island",
                    "Caves of Koilos",
                    "Flagstones of Trokair",
                    "Savannah Lions",
                ],
                ..LAND
            };
            let mut t = dies_seek(n, true, h);
            let c = lent(&mut t, n);
            for l in ["Plains", "Wastes", "Nykthos, Shrine to Nyx"] {
                let l = t.battlefield(P0, l);
                dying(&mut t, l, 0);
            }
            t.g.sacrifice(c, P0).expect("sacrificed");
            stacked(&mut t, 1, "it was sacrificed");
            declines(&mut t);
        }),
    ]);
}

/// "When this is put into a graveyard from the battlefield, [you may] search ...".
#[track_caller]
fn dies_seek(n: &str, may: bool, h: Hunt) -> TestGame {
    let (mut t, c, yes) = with(n, &h);
    let other = t.battlefield(P0, "Hill Giant");
    dying(&mut t, other, 0);
    goes(&mut t, c, Zone::Hand(P1), 0);
    let mut turns = by_turns();
    let asked = rounds(&mut t, &yes, may, &h, |t| {
        jump(t, turns.next().unwrap());
        let c = lent(t, n);
        destroyed(t, c);
        assert_eq!(t.zone(c), Zone::Graveyard(P1));
        None
    });
    let c = t.battlefield(P0, n);
    goes(&mut t, c, Zone::Exile, 0);
    let c = t.hand(P0, n);
    t.g.discard(P0, c, None);
    stacked(&mut t, 0, "from a hand");
    only_may(&t, P0, asked);
    t
}

#[test]
fn another_permanent_enters() {
    cr!("603.6a", "701.23a", "701.23b", "701.24a", "110.2a");
    cases(&[
        // "When this enchantment enters, manifest dread. Whenever a face-down permanent you
        // control enters, search your library for a basic land card, put it onto the battlefield
        // tapped, then shuffle."
        ("Threats Around Every Corner", |_, n| {
            cr!("701.62a", "708.3");
            ruling!("Threats Around Every Corner", "turning a permanent face up doesn't cause any enters-the-battlefield abilities to trigger");
            let mut t = three();
            let yes = stock(&mut t, &LAND);
            seed(&mut t, P0, &["Savannah Lions", "Shock"]);
            arrives(&mut t, n);
            no_search(&mut t);
            stacked(&mut t, 1, "the manifested card entered face down");
            seek(&mut t, P0, &yes, &[3], &LAND);
            enters(&mut t, P0, "Grizzly Bears", 0);
            casts_on_turn(&mut t, P1, "Soul Summons", &[], 0);
            t.resolve();
            stacked(&mut t, 0, "an opponent's face-down permanent");
            jump(&mut t, P0);
            assert_eq!(t.g.permanents().filter(|o| o.face_down).count(), 2);
            t.answer_choose(P0, &[]);
            let c = face_down(&mut t, "Battering Craghorn", K::Morph, 1);
            turn_up(&mut t, P0, c, &["Mountain", "Mountain", "Mountain"], 0);
            seed(&mut t, P0, &["Memnite"]);
            cast_n(&mut t, P0, "Soul Summons", &[], 0);
            t.resolve();
            stacked(&mut t, 1, "another manifested card");
            let yes = left(&t, P0, &yes);
            seek(&mut t, P0, &yes, &[], &LAND);
            // P1's card, manifested under P0's control in P1's turn; P1 has the enchantment, which
            // was P1's too, back as the ability resolves.
            let old = t.named_on_battlefield(n)[0];
            vanish(&mut t, old);
            let c = lent(&mut t, n);
            t.battlefield(P0, "Thieving Amalgam");
            t.battlefield(P1, "Imposing Sovereign");
            trigger_at(&mut t, P1, Step::Upkeep, 1);
            t.resolve();
            stacked(&mut t, 1, "P1's card is a face-down permanent P0 controls");
            let hidden: Vec<_> = t.g.permanents().filter(|o| o.face_down).collect();
            assert!(hidden.last().unwrap().tapped, "it entered tapped");
            give(&mut t, c, P1);
            let yes = left(&t, P0, &yes);
            seek(&mut t, P0, &yes, &[0], &LAND);
            unasked(&t);
        }),
        // "When Kyoshi Island Plaza enters, search your library for up to X basic land cards,
        // where X is the number of Shrines you control. Put those cards onto the battlefield
        // tapped, then shuffle. Whenever another Shrine you control enters, search your library
        // for a basic land card, put it onto the battlefield tapped, then shuffle."
        ("Kyoshi Island Plaza", |_, n| {
            cr!("608.2h");
            ruling!(
                "Kyoshi Island Plaza",
                "the number of Shrines you control is checked when the ability resolves"
            );
            ruling!(
                "Kyoshi Island Plaza",
                "still search and shuffle your library if you control no Shrines"
            );
            let mut t = three();
            let yes = stock(&mut t, &LAND);
            t.battlefield(P1, "Honden of Cleansing Fire");
            arrives(&mut t, n);
            t.battlefield(P0, "Honden of Cleansing Fire");
            seek(&mut t, P0, &yes, &[1, 4], &Hunt { n: (0, 2), ..LAND });
            let yes = left(&t, P0, &yes);
            enters(&mut t, P0, "Intangible Virtue", 0);
            enters(&mut t, P1, "Sanctum of Tranquil Light", 0);
            for take in [vec![2], vec![]] {
                let yes = left(&t, P0, &yes);
                let c = t.enter(P0, "Sanctum of Tranquil Light");
                stacked(&mut t, 1, "another Shrine entered");
                seek(&mut t, P0, &yes, &take, &LAND);
                vanish(&mut t, c);
            }
            // P1's Shrine under P0's control in P1's turn; P1 has it back, and the Plaza too, as
            // the ability resolves.
            let old = t.named_on_battlefield(n)[0];
            vanish(&mut t, old);
            let plaza = lent(&mut t, n);
            borrowed(&mut t, "Honden of Life's Web", 1);
            give(&mut t, plaza, P1);
            let yes = left(&t, P0, &yes);
            seek(&mut t, P0, &yes, &[0], &LAND);
            jump(&mut t, P0);
            // A Shrine creature, whose own ability makes a token that's a Shrine too.
            give(&mut t, plaza, P0);
            let ev = t.g.turn_events.len();
            t.enter(P0, "Go-Shintai of Life's Origin");
            stacked(&mut t, 2, "Go-Shintai entered");
            t.resolve_all();
            assert_eq!(all_tokens(&t, P0).len(), 1);
            assert_eq!(searches(&t, ev), (vec![(P0, P0); 2], vec![P0; 2]));
            unasked(&t);
            // With P1's Plaza back under P1's control, X is 2 (P0's Shrines, one of them P1's
            // card), then 0.
            let mut t = three();
            let yes = stock(&mut t, &LAND);
            let shrines = [
                t.battlefield(P0, "Honden of Cleansing Fire"),
                lent(&mut t, "Honden of Life's Web"),
            ];
            for s in ["Honden of Cleansing Fire", "Honden of Night's Reach"] {
                t.battlefield(P1, s);
            }
            borrowed(&mut t, n, 1);
            seek(&mut t, P0, &yes, &[0, 3], &Hunt { n: (0, 2), ..LAND });
            borrowed(&mut t, n, 1);
            for s in shrines {
                vanish(&mut t, s);
            }
            let (yes, from, ev) = (left(&t, P0, &yes), t.offered().len(), t.g.turn_events.len());
            t.resolve();
            assert_eq!(left(&t, P0, &yes), yes, "no lands");
            assert!(choices(&t, P0, from).iter().all(|c| c.1 .1 == 0));
            assert_eq!(searches(&t, ev), (vec![(P0, P0)], vec![P0]));
            unasked(&t);
        }),
    ]);
}

#[test]
fn you_cast_a_spell() {
    cr!("601.2i", "603.2", "701.23a", "701.24a");
    cases(&[
        // "Whenever you cast a colorless spell with mana value 7 or greater, you may sacrifice
        // this land. If you do, search your library for a colorless creature card, reveal it, put
        // it into your hand, then shuffle."
        ("Sanctum of Ugin", |_, n| {
            cr!("105.2c", "118.12", "202.3", "701.21a", "701.23b", "702.114a");
            let h = Hunt {
                yes: &["Memnite", "Culling Drone", "Endless One"],
                no: &["Sol Ring", "Grizzly Bears", "Dryad Arbor", "Forest"],
                ..HAND
            };
            for (cast, take) in [("Pentavus", vec![1]), ("Ulamog's Crusher", vec![])] {
                let (mut t, c, yes) = with(n, &h);
                for (p, spell) in [
                    (P0, "Plague Wind"),
                    (P0, "Myojin of Night's Reach"),
                    (P0, "Wurmcoil Engine"),
                    (P1, "Pentavus"),
                ] {
                    jump(&mut t, p);
                    casts(&mut t, p, spell, &[], 0);
                }
                enters(&mut t, P0, "Pentavus", 0);
                jump(&mut t, P0);
                cast_n(&mut t, P0, cast, &[], 1);
                declines(&mut t);
                assert!(t.on_battlefield(c));
                t.resolve_all();
                cast_n(&mut t, P0, cast, &[], 1);
                t.answer_yes(P0, true);
                seek(&mut t, P0, &yes, &take, &h);
                assert_eq!(
                    (t.zone(c), t.stack_len()),
                    (Zone::Graveyard(P1), 1),
                    "before the spell"
                );
                only_may(&t, P0, 2);
            }
            // In P1's turn, a spell with flash and P1's card, cast by P0; P1 has the land back the
            // first time.
            let (mut t, c, yes) = with(n, &h);
            let s = grasped(&mut t, "Pentavus");
            t.lands(P0, "Wastes", 7);
            for back in [true, false] {
                if back {
                    cast_n(&mut t, P0, "Ancient Stone Idol", &[], 1);
                } else {
                    cast_it(&mut t, s, 1);
                }
                t.answer_yes(P0, true);
                if back {
                    give(&mut t, c, P1);
                    no_search(&mut t);
                    assert!(t.on_battlefield(c), "not P0's to sacrifice");
                    give(&mut t, c, P0);
                } else {
                    seek(&mut t, P0, &yes, &[0], &h);
                    assert_eq!(t.zone(c), Zone::Graveyard(P1));
                }
                t.clear_answers();
                t.resolve_all();
            }
            assert_eq!(asked_yes(&t, P1), 0);
            let (mut t, c, _) = with(n, &h);
            cast_n(&mut t, P0, "Pentavus", &[], 1);
            moves_only(&mut t, c, Zone::Exile);
            t.answer_yes(P0, true);
            no_search(&mut t);
        }),
        // "Whenever you cast a Spirit or Arcane spell, you may search your library for an Aura
        // card with enchant creature, reveal it, put it into your hand, then shuffle."
        ("Tallowisp", |_, n| {
            cr!("702.5a", "701.23b", "205.3m");
            let mut t = three();
            let c = lent(&mut t, n);
            no_spiritcraft(&mut t);
            let h = Hunt {
                yes: &["Pacifism", "Rancor", "Wings of Aesthir"],
                no: &[
                    "Wild Growth",
                    "Rune of Might",
                    "Intangible Virtue",
                    "Grizzly Bears",
                ],
                ..HAND
            };
            let yes = stock(&mut t, &h);
            // A bestow card is no Aura card in a library.
            seed(&mut t, P0, &["Spiteful Returned"]);
            let mut spells = ["Wandering Ones", "Lava Spike", "Wandering Ones"].into_iter();
            let mut asked = 0;
            for take in [None, Some(vec![2]), Some(vec![])] {
                let s = spells.next().unwrap();
                let at: &[Entity] = if s == "Lava Spike" { &[pl(P1)] } else { &[] };
                cast_n(&mut t, P0, s, at, 1);
                asked += 1;
                match take {
                    None => declines(&mut t),
                    Some(v) => {
                        t.answer_yes(P0, true);
                        let yes = left(&t, P0, &yes);
                        seek(&mut t, P0, &yes, &v, &h);
                    }
                }
                assert_eq!(t.stack_len(), 1, "before the spell");
                t.resolve_all();
            }
            // P1's cards, an instant and a Spirit of two colors, cast by P0 in P1's turn, with P1's
            // Tallowisp back under P1's control.
            for (s, land) in [
                ("Path of Anger's Flame", "Mountain"),
                ("Empyrean Eagle", "Tundra"),
            ] {
                let s = grasped(&mut t, s);
                t.lands(P0, land, 3);
                cast_it(&mut t, s, 1);
                give(&mut t, c, P1);
                t.answer_yes(P0, true);
                let yes = left(&t, P0, &yes);
                seek(&mut t, P0, &yes, &[0], &h);
                t.resolve_all();
                give(&mut t, c, P0);
            }
            only_may(&t, P0, asked + 2);
        }),
        // "Whenever you cast an artifact spell, you may search your graveyard, hand, and/or
        // library for a card with the same name as that spell and put it onto the battlefield. If
        // you search your library this way, shuffle."
        ("Mishra, Artificer Prodigy", |_, n| {
            cr!("201.2a", "701.23b", "110.2a");
            let mut t = three();
            let c = lent(&mut t, n);
            casts(&mut t, P0, "Savannah Lions", &[], 0);
            p1_casts(&mut t, "Sol Ring", &[], 0);
            let h = Hunt {
                put: Put::Field,
                reveal: false,
                ..HAND
            };
            for x in ["Sol Ring", "Savannah Lions"] {
                t.library_top(P0, x);
                t.graveyard(P0, x);
                t.hand(P0, x);
            }
            t.graveyard(P1, "Memnite");
            t.library_top(P1, "Memnite");
            t.exile(P0, "Memnite");
            let mut yes = vec![t.library_top(P0, "Memnite"), t.library_top(P0, "Memnite")];
            yes.push(t.hand(P0, "Memnite"));
            yes.push(t.graveyard(P0, "Memnite"));
            cast_n(&mut t, P0, "Memnite", &[], 1);
            declines(&mut t);
            t.resolve_all();
            for (library, take, of) in [
                (false, Some(1), 2..4),
                (true, Some(2), 0..3),
                (true, Some(0), 0..2),
                (true, None, 1..2),
            ] {
                cast_n(&mut t, P0, "Memnite", &[], 1);
                t.answer_yes(P0, true);
                t.answer_yes(P0, library);
                let take: Vec<usize> = take.into_iter().collect();
                seek_in(&mut t, P0, library.then_some(P0), &yes[of], &take, &h, None);
                assert_eq!(t.stack_len(), 1, "before the spell");
                t.resolve_all();
            }
            // An artifact spell with flash and one of two colors (Vedalken Orrery) in P1's turn,
            // with P1's Mishra back under P1's control.
            t.battlefield(P0, "Vedalken Orrery");
            jump(&mut t, P1);
            for x in ["Goblin Firebomb", "Tidehollow Strix"] {
                let yes = t.library_top(P0, x);
                t.library_top(P1, x);
                cast_n(&mut t, P0, x, &[], 1);
                give(&mut t, c, P1);
                t.answer_yes(P0, true);
                t.answer_yes(P0, true);
                seek(&mut t, P0, &[yes], &[0], &h);
                assert_eq!(t.stack_len(), 1, "before the spell");
                t.resolve_all();
                give(&mut t, c, P0);
            }
            // P1's card, cast by P0: it's still P0's zones that are searched.
            let yes = t.library_top(P0, "Ornithopter");
            let s = grasped(&mut t, "Ornithopter");
            t.library_top(P1, "Ornithopter");
            cast_it(&mut t, s, 1);
            for _ in 0..2 {
                t.answer_yes(P0, true);
            }
            seek(&mut t, P0, &[yes], &[0], &h);
            assert_eq!(t.stack_len(), 1, "before the spell");
            only_may(&t, P0, 15);
        }),
    ]);
}

#[test]
fn it_attacks() {
    cr!("508.1m", "701.23a", "701.23b", "701.24a");
    cases(&[
        // "Whenever this creature attacks while saddled, search your library for a basic Plains
        // card, reveal it, put it into your hand, then shuffle."
        ("Gloryheath Lynx", |_, n| {
            ruling!("Gloryheath Lynx", "will trigger only if that creature was saddled when it was declared as an attacker");
            let h = Hunt {
                yes: &["Plains", "Snow-Covered Plains", "Plains"],
                no: &["Island", "Tundra", "Wastes", "Savannah Lions"],
                ..HAND
            };
            saddled_seek(n, &h);
        }),
        // "Whenever this creature attacks while saddled, search your library for a nonland
        // permanent card with mana value 3 or less, put it onto the battlefield, then shuffle."
        ("Guardian Sunmare", |_, n| {
            cr!("110.4a", "202.3", "110.2a");
            ruling!("Guardian Sunmare", "will trigger only if that creature was saddled when it was declared as an attacker");
            let h = Hunt {
                yes: &["Memnite", "Sol Ring", "Jace Beleren", "Intangible Virtue"],
                no: &["Hill Giant", "Dryad Arbor", "Forest", "Shock"],
                put: Put::Field,
                reveal: false,
                ..HAND
            };
            saddled_seek(n, &h);
        }),
        // "Vanguard Species — Whenever this creature attacks, you may remove a +1/+1 counter from
        // it. If you do, search your library for a basic land card, put it onto the battlefield
        // tapped, then shuffle."
        ("Purestrain Genestealer", |_, n| {
            cr!("118.12", "110.2a");
            let (mut t, c, yes) = with(n, &LAND);
            vanish(&mut t, c);
            let c = enters_lent(&mut t, n);
            stacked(&mut t, 0, "it entered");
            assert_eq!(n1(&t, c), 2);
            t.g.add_counters(obj(c), "charge", 1, None);
            let other = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t, P0, "Battlegrowth", &[obj(other)]);
            next_main(&mut t, P0);
            attack_n(&mut t, &[other], 0);
            let mut have = vec![];
            let asked = rounds(&mut t, &yes, true, &LAND, |t| {
                next_main(t, P0);
                have.push(n1(t, c));
                attack_n(t, &[c], 1);
                None
            });
            assert_eq!(have, [2, 2, 1]);
            assert_eq!((n1(&t, c), n1(&t, other)), (0, 1));
            assert_eq!(t.counters(c, "charge"), 1);
            only_may(&t, P0, asked);
            // It attacks twice in a turn; without a counter the second time there's none to
            // remove.
            next_main(&mut t, P0);
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            attack_n(&mut t, &[c], 1);
            t.answer_yes(P0, true);
            let yes = left(&t, P0, &yes);
            seek(&mut t, P0, &yes, &[0], &LAND);
            assert_eq!(n1(&t, c), 0);
            attacks_again(&mut t, &[(c, pl(P2))], 1);
            t.answer_yes(P0, true);
            no_search(&mut t);
            // P1 has it back as P0 removes the counter.
            t.clear_answers();
            next_main(&mut t, P0);
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            attack_n(&mut t, &[c], 1);
            give(&mut t, c, P1);
            t.answer_yes(P0, true);
            let yes = left(&t, P0, &yes);
            seek(&mut t, P0, &yes, &[1], &LAND);
            assert_eq!(n1(&t, c), 0);
        }),
        // "Whenever Zur attacks, you may search your library for an enchantment card with mana
        // value 3 or less, put it onto the battlefield, then shuffle."
        ("Zur the Enchanter", |_, n| {
            cr!("202.3", "303.4f", "303.4g", "110.2a");
            ruling!(
                "Zur the Enchanter",
                "you choose what it will enchant as it enters the battlefield"
            );
            let h = Hunt {
                yes: &[
                    "Pacifism",
                    "Angelic Shield",
                    "Bitterblossom",
                    "Underworld Dreams",
                ],
                no: &["Honden of Cleansing Fire", "Sol Ring", "Memnite", "Forest"],
                put: Put::Field,
                reveal: false,
                ..HAND
            };
            let (mut t, c, yes) = with(n, &h);
            let others = [
                "Grizzly Bears",
                "Boros Swiftblade",
                "Isamaru, Hound of Konda",
            ]
            .map(|c| t.battlefield(P0, c));
            attack_n(&mut t, &others, 0);
            let asked = rounds(&mut t, &yes, true, &h, |t| {
                next_main(t, P0);
                attack_n(t, &[c], 1);
                None
            });
            only_may(&t, P0, asked);
            // Twice in a turn. An Aura, on an opponent's creature with hexproof.
            let scout = t.battlefield(P1, "Gladecover Scout");
            next_main(&mut t, P0);
            attack_n(&mut t, &[c], 1);
            t.answer_yes(P0, true);
            let yes = left(&t, P0, &yes);
            seek_in(&mut t, P0, Some(P0), &yes, &[0], &h, Some(obj(scout)));
            assert!(attached(&t, t.g.current(yes[0]), scout));
            attacks_again(&mut t, &[(c, pl(P2))], 1);
            give(&mut t, c, P1);
            t.answer_yes(P0, true);
            let yes = left(&t, P0, &yes);
            seek(&mut t, P0, &yes, &[0], &h);
            give(&mut t, c, P0);
            // One that could enchant nothing stays in the library.
            next_main(&mut t, P0);
            for l in t.g.battlefield.clone() {
                if t.obj(l).is(CardType::Land) {
                    vanish(&mut t, l);
                }
            }
            let growth = t.library_top(P0, "Wild Growth");
            attack_n(&mut t, &[c], 1);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(growth)]);
            let ev = t.g.turn_events.len();
            t.resolve();
            assert_eq!(t.zone(growth), Zone::Library(P0));
            assert_eq!(searches(&t, ev), (vec![(P0, P0)], vec![P0]));
        }),
    ]);
}

/// "Whenever this creature attacks while saddled, search your library for ...".
fn saddled_seek(n: &str, h: &Hunt) {
    cr!("702.171a", "702.171b");
    let (mut t, c, yes) = with(n, h);
    let rider = t.battlefield(P0, "Craw Wurm");
    let other = t.battlefield(P0, "Grizzly Bears");
    set_life(&mut t, P1, 99);
    attack_n(&mut t, &[c], 0);
    next_main(&mut t, P0);
    saddle(&mut t, c, &[rider]);
    attack_n(&mut t, &[other], 0);
    rounds(&mut t, &yes, false, h, |t| {
        next_main(t, P0);
        saddle(t, c, &[rider]);
        attack_n(t, &[c, other], 1);
        None
    });
    // Twice in a turn; P1 has it back as the second ability resolves.
    next_main(&mut t, P0);
    saddle(&mut t, c, &[rider]);
    attack_n(&mut t, &[c], 1);
    let yes = left(&t, P0, &yes);
    seek(&mut t, P0, &yes, &[], h);
    attacks_again(&mut t, &[(c, pl(P2))], 1);
    give(&mut t, c, P1);
    seek(&mut t, P0, &yes, &[0], h);
    give(&mut t, c, P0);
    // Saddled only until end of turn.
    next_main(&mut t, P0);
    attack_n(&mut t, &[c], 0);
    unasked(&t);
}

/// The active player's `id`, given double strike (Temur Battle Rage), attacks `dp` and isn't
/// blocked: each time it deals combat damage one ability triggers, and `then` has it resolve
/// (the first time, the second).
#[track_caller]
fn hits_twice(
    t: &mut TestGame,
    id: ObjectId,
    dp: PlayerId,
    mut then: impl FnMut(&mut TestGame, bool),
) {
    let ap = t.g.turn.active;
    cast_resolve(t, P0, "Temur Battle Rage", &[obj(id)]);
    attack_as(t, &[(id, pl(dp))], 0);
    for (step, second) in [(Step::FirstStrikeDamage, false), (Step::CombatDamage, true)] {
        t.advance_to(ap, step);
        stacked(t, 1, "combat damage was dealt");
        then(t, second);
    }
}

#[test]
fn combat_damage_to_a_player() {
    cr!("510.3a", "510.4", "603.2", "701.23a", "701.24a");
    cases(&[
        // "Whenever a modified creature you control deals combat damage to a player, search your
        // library for a basic land card, put it onto the battlefield tapped, then shuffle."
        ("Kodama of the West Tree", |_, n| {
            cr!("700.9", "701.23b", "110.2a");
            ruling!("Kodama of the West Tree", "considered modified no matter what kind of counter it is or which player put it on that creature");
            ruling!(
                "Kodama of the West Tree",
                "considered modified no matter who controls the Equipment"
            );
            ruling!("Kodama of the West Tree", "An Aura controlled by an opponent does not cause a creature you control to be modified");
            let (mut t, kodama, yes) = with(n, &LAND);
            let v: Vec<_> = [
                "Savannah Lions",
                "Memnite",
                "Alert Shu Infantry",
                "Savannah Lions",
                "Memnite",
            ]
            .iter()
            .map(|c| t.battlefield(P0, c))
            .collect();
            t.g.add_counters(obj(v[0]), "charge", 1, None);
            let e = t.battlefield(P1, "Bonesplitter");
            attach(&mut t, e, v[1]);
            let a = t.battlefield(P0, "Rancor");
            attach(&mut t, a, v[2]);
            let a = t.battlefield(P1, "Rancor");
            attach(&mut t, a, v[3]);
            pings_n(&mut t, v[0], pl(P1), 0);
            hits(&mut t, P1, &v, 3);
            // The three modified ones (the third untapped); the fourth has only P1's Aura, the
            // fifth nothing.
            assert_eq!(triggered_by(&t), v[..3]);
            for take in [vec![4], vec![1], vec![]] {
                let yes = left(&t, P0, &yes);
                seek(&mut t, P0, &yes, &take, &LAND);
            }
            assert_eq!(t.stack_len(), 0);
            // A token, and a creature of two colors that P1 owns; P1 has Kodama back as the
            // abilities resolve.
            let token = soldiers(&mut t, P0)[0];
            let swift = lent(&mut t, "Boros Swiftblade");
            next_main(&mut t, P0);
            for id in [token, swift] {
                t.g.add_counters(obj(id), "+1/+1", 1, None);
            }
            attack_as(&mut t, &[(token, pl(P2)), (swift, pl(P2))], 0);
            for (step, by, take) in [
                (Step::FirstStrikeDamage, vec![swift], vec![vec![0]]),
                (
                    Step::CombatDamage,
                    vec![token, swift],
                    vec![vec![], vec![0]],
                ),
            ] {
                t.advance_to(P0, step);
                stacked(&mut t, by.len(), "combat damage was dealt");
                assert_eq!(triggered_by(&t), by);
                give(&mut t, kodama, P1);
                for take in take {
                    let yes = left(&t, P0, &yes);
                    seek(&mut t, P0, &yes, &take, &LAND);
                }
                give(&mut t, kodama, P0);
            }
            // An opponent's modified creature.
            let theirs = t.battlefield(P1, "Memnite");
            t.g.add_counters(obj(theirs), "charge", 1, None);
            next_main(&mut t, P1);
            hits(&mut t, P0, &[theirs], 0);
            // Blocked, it deals its damage to a creature.
            next_main(&mut t, P0);
            let wall = t.battlefield(P1, "Wall of Stone");
            attack_as(&mut t, &[(v[0], pl(P1))], 0);
            block_n(&mut t, &[(wall, v[0])], 0);
            t.advance_to(P0, Step::CombatDamage);
            assert_eq!(t.obj(wall).damage, 2);
            stacked(&mut t, 0, "no damage to a player");
            hits_home(&mut t, v[0]);
            let yes = left(&t, P0, &yes);
            seek(&mut t, P0, &yes, &[0], &LAND);
            // Kodama itself, once it's modified.
            set_life(&mut t, P1, 20);
            next_main(&mut t, P0);
            hits(&mut t, P1, &[kodama], 0);
            t.g.add_counters(obj(kodama), "charge", 1, None);
            next_main(&mut t, P0);
            hits(&mut t, P1, &[kodama], 1);
            let yes = left(&t, P0, &yes);
            seek(&mut t, P0, &yes, &[], &LAND);
            unasked(&t);
        }),
        // "Whenever enchanted creature deals combat damage to a player, you may search your
        // library for a basic land card, put that card onto the battlefield tapped, then shuffle."
        ("One with Nature", |_, n| {
            cr!("701.23b", "110.2a");
            let (mut t, aura, yes) = with(n, &LAND);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            attach(&mut t, aura, theirs);
            let b = t.battlefield(P0, "Grizzly Bears");
            hits(&mut t, P1, &[b], 0);
            pings_n(&mut t, theirs, pl(P2), 0);
            // Whoever controls the creature and whoever is dealt the damage, P0 searches.
            let mut at = [P2, P0, P2].into_iter();
            let asked = rounds(&mut t, &yes, true, &LAND, |t| {
                next_main(t, P1);
                hits(t, at.next().unwrap(), &[theirs], 1);
                None
            });
            // Twice in a turn; P1 has the Aura back as the ability resolves.
            next_main(&mut t, P1);
            hits_twice(&mut t, theirs, P2, |t, second| {
                give(t, aura, P1);
                t.answer_yes(P0, true);
                let yes = left(t, P0, &yes);
                seek(t, P0, &yes, &[second as usize], &LAND);
                give(t, aura, P0);
            });
            only_may(&t, P0, asked + 2);
        }),
        // "Whenever this creature deals combat damage to a player, you may pay {2}. If you do,
        // search that player's library for a card and exile it, then the player shuffles."
        ("Rootwater Thief", |_, n| {
            cr!("118.12", "701.23d", "701.23e");
            let h = Hunt {
                yes: &["Forest"],
                no: &[],
                n: (1, 1),
                put: Put::Exile,
                reveal: false,
            };
            let (mut t, c, _) = with(n, &h);
            let other = t.battlefield(P0, "Grizzly Bears");
            let w = t.lands(P0, "Wastes", 3);
            hits(&mut t, P1, &[other], 0);
            pings_n(&mut t, c, pl(P1), 0);
            next_main(&mut t, P0);
            hits(&mut t, P1, &[c], 1);
            declines(&mut t);
            assert_eq!(tapped_of(&t, &w), 0);
            for (p, i) in [(P2, 5), (P1, 0)] {
                next_main(&mut t, P0);
                hits(&mut t, p, &[c], 1);
                t.answer_yes(P0, true);
                let any = all_of(&t, p);
                seek_in(&mut t, P0, Some(p), &any, &[i], &h, None);
                assert_eq!(tapped_of(&t, &w), 2);
            }
            only_may(&t, P0, 3);
            // Twice in a turn, paid for both times; P1 has the Thief back as the second ability
            // resolves.
            next_main(&mut t, P0);
            t.lands(P0, "Wastes", 2);
            let all = |t: &TestGame| t.g.permanents().filter(|o| o.tapped).count();
            hits_twice(&mut t, c, P2, |t, second| {
                let before = all(t);
                if second {
                    give(t, c, P1);
                }
                t.answer_yes(P0, true);
                let any = all_of(t, P2);
                seek_in(t, P0, Some(P2), &any, &[2], &h, None);
                assert_eq!(all(t), before + 2, "{{2}} was paid");
            });
            give(&mut t, c, P0);
            only_may(&t, P0, 5);
            next_main(&mut t, P0);
            hits(&mut t, P1, &[c], 1);
            for l in t.g.battlefield.clone() {
                tap(&mut t, l);
            }
            t.answer_yes(P0, true);
            no_search(&mut t);
            t.clear_answers();
            // Its damage dealt to P0: P0's own library.
            t.lands(P0, "Wastes", 2);
            hits_home(&mut t, c);
            t.answer_yes(P0, true);
            let any = all_of(&t, P0);
            seek_in(&mut t, P0, Some(P0), &any, &[3], &h, None);
        }),
        // "Whenever this creature deals combat damage to a player, you may search your library for
        // a card named Tempest Hawk, reveal it, put it into your hand, then shuffle."
        ("Tempest Hawk", |_, n| {
            cr!("201.2", "701.23b");
            let h = Hunt {
                yes: &[n, n, n],
                no: &["Snapping Drake", "Savannah Lions"],
                ..HAND
            };
            let (mut t, c, yes) = with(n, &h);
            let other = t.battlefield(P0, "Snapping Drake");
            hits(&mut t, P1, &[other], 0);
            pings_n(&mut t, c, pl(P1), 0);
            let asked = rounds(&mut t, &yes, true, &h, |t| {
                next_main(t, P0);
                hits(t, P2, &[c], 1);
                None
            });
            // Twice in a turn; P1 has it back as the second ability resolves.
            next_main(&mut t, P0);
            hits_twice(&mut t, c, P1, |t, second| {
                let take: &[usize] = if second { &[0] } else { &[] };
                if second {
                    give(t, c, P1);
                }
                t.answer_yes(P0, true);
                let yes = left(t, P0, &yes);
                seek(t, P0, &yes, take, &h);
            });
            // P0's own, put into their library in response, is found there.
            let c = t.battlefield(P0, n);
            next_main(&mut t, P0);
            hits(&mut t, P2, &[c], 1);
            moves_only(&mut t, c, Zone::Library(P0));
            t.answer_yes(P0, true);
            let mut v = left(&t, P0, &yes);
            v.push(t.g.current(c));
            seek(&mut t, P0, &v, &[v.len() - 1], &h);
            let c = t.battlefield(P0, n);
            hits_home(&mut t, c);
            t.answer_yes(P0, true);
            let v = left(&t, P0, &yes);
            seek(&mut t, P0, &v, &[], &h);
            only_may(&t, P0, asked + 4);
        }),
    ]);
}

#[test]
fn it_is_dealt_damage() {
    cr!("120.3e", "603.2", "701.23a", "701.23b", "701.24a", "110.2a");
    cases(&[
        // "Enrage — Whenever this creature is dealt damage, you may search your library for a
        // basic land card, put it onto the battlefield tapped, then shuffle."
        ("Ranging Raptors", |_, n| {
            ruling!("Ranging Raptors", "the enrage ability triggers only once");
            ruling!("Ranging Raptors", "If lethal damage is dealt to a creature with an enrage ability, that ability triggers");
            let (mut t, c, yes) = with(n, &LAND);
            let src = t.battlefield(P1, "Sol Ring");
            let other = t.battlefield(P0, "Hill Giant");
            pings_n(&mut t, src, obj(other), 0);
            pings_n(&mut t, c, obj(other), 0);
            // In P0's turns and in P1's, where P1 has it back once it has triggered.
            let mut turns = by_turns();
            let asked = rounds(&mut t, &yes, true, &LAND, |t| {
                let p = turns.next().unwrap();
                give(t, c, P0);
                next_main(t, p);
                t.g.deal_damage(src, obj(c), 1, false);
                stacked(t, 1, "it was dealt damage");
                give(t, c, p);
                None
            });
            give(&mut t, c, P0);
            // Two blockers at once.
            next_main(&mut t, P0);
            let b = [0, 1].map(|_| t.battlefield(P1, "Memnite"));
            attack_as(&mut t, &[(c, pl(P1))], 0);
            block_n(&mut t, &[(b[0], c), (b[1], c)], 0);
            t.advance_to(P0, Step::CombatDamage);
            stacked(&mut t, 1, "two creatures dealt damage at once");
            t.answer_yes(P0, true);
            let v = left(&t, P0, &yes);
            seek(&mut t, P0, &v, &[2], &LAND);
            // Once more that turn, and it dies.
            t.g.deal_damage(src, obj(c), 1, false);
            stacked(&mut t, 1, "it was dealt lethal damage");
            assert!(!t.on_battlefield(c));
            t.answer_yes(P0, true);
            let yes = left(&t, P0, &yes);
            seek(&mut t, P0, &yes, &[1], &LAND);
            only_may(&t, P0, asked + 2);
        }),
        // "Whenever this creature is dealt damage, you may search your library for up to that many
        // land cards, put them onto the battlefield tapped, then shuffle."
        ("Hexhaven Invigorator", |_, n| {
            let h = Hunt {
                yes: &[
                    "Forest",
                    "Tropical Island",
                    "Dryad Arbor",
                    "Karplusan Forest",
                    "Wastes",
                    "Swamp",
                    "Mountain",
                    "Island",
                    "Plains",
                ],
                no: &["Grizzly Bears", "Sol Ring", "Shock"],
                n: (0, 2),
                ..LAND
            };
            let (mut t, c, yes) = with(n, &h);
            let src = t.battlefield(P1, "Sol Ring");
            let other = t.battlefield(P0, "Hill Giant");
            pings_n(&mut t, src, obj(other), 0);
            // In P0's turns and in P1's, where P1 has it back once it has triggered.
            let mut turns = by_turns();
            let asked = rounds(&mut t, &yes, true, &h, |t| {
                let p = turns.next().unwrap();
                give(t, c, P0);
                next_main(t, p);
                t.g.deal_damage(src, obj(c), 2, false);
                stacked(t, 1, "it was dealt damage");
                give(t, c, p);
                None
            });
            give(&mut t, c, P0);
            // The damage of two blockers together, of what's left.
            next_main(&mut t, P0);
            let g = t.battlefield(P1, "Hill Giant");
            let m = t.battlefield(P1, "Memnite");
            attack_as(&mut t, &[(c, pl(P1))], 0);
            block_n(&mut t, &[(m, c), (g, c)], 0);
            t.advance_to(P0, Step::CombatDamage);
            stacked(&mut t, 1, "two creatures dealt damage at once");
            t.answer_yes(P0, true);
            let v = left(&t, P0, &yes);
            seek(&mut t, P0, &v, &[0, 2], &Hunt { n: (0, 4), ..h });
            // Once more that turn.
            t.g.deal_damage(src, obj(c), 1, false);
            stacked(&mut t, 1, "it was dealt damage again");
            t.answer_yes(P0, true);
            let v = left(&t, P0, &yes);
            seek(&mut t, P0, &v, &[0], &Hunt { n: (0, 1), ..h });
            only_may(&t, P0, asked + 2);
        }),
    ]);
}
