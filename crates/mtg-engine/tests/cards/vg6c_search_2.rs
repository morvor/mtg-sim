//! Structure-coverage tests (item `verified-gap-6`): "when this enters, ..." abilities that
//! search a library with something more to them (a cost, a condition, a choice of modes, each
//! player searching, other zones searched too, two different cards), each alone keeping a
//! round-trip card from being verified. Each case checks exactly which cards could be found
//! and how many, where they went, and who searched and shuffled.

use super::vg6c_common::*;

const BASIC: Hunt = Hunt {
    yes: &["Forest", "Wastes", "Snow-Covered Island"],
    no: &["Tropical Island", "Karplusan Forest", "Grizzly Bears"],
    n: (0, 1),
    put: Put::Hand,
    reveal: true,
};

/// "When this land enters, sacrifice it. When you do, search your library for a basic [three
/// types] card, put it onto the battlefield tapped, then shuffle and you gain 1 life."
fn hideout(n: &str, yes: &[&str], no: &[&str]) {
    cr!("603.12", "701.21a", "701.23b", "119.3");
    let mut t = three();
    let h = Hunt {
        yes,
        no,
        n: (0, 1),
        put: Put::Tapped,
        reveal: false,
    };
    let yes = stock(&mut t, &h);
    for (i, take) in [vec![0], vec![1], vec![0], vec![]].iter().enumerate() {
        let c = arrives(&mut t, n);
        no_search(&mut t);
        assert_eq!(t.zone(c), Zone::Graveyard(P0));
        stacked(&mut t, 1, "you sacrificed it");
        let yes = left(&t, P0, &yes);
        seek(&mut t, P0, &yes, take, &h);
        life_is(&t, &[21 + i as i32, 20, 20]);
        assert_eq!(t.stack_len(), 0);
    }
    // P1's land under P0's control, in P1's turn: P0 sacrifices it and searches.
    jump(&mut t, P1);
    let c = enters_lent(&mut t, n);
    stacked(&mut t, 1, "it entered");
    no_search(&mut t);
    assert_eq!(t.zone(c), Zone::Graveyard(P1));
    stacked(&mut t, 1, "P0 sacrificed it");
    let mut yes = left(&t, P0, &yes);
    yes.push(t.library_top(P0, h.yes[0]));
    seek(&mut t, P0, &yes, &[yes.len() - 1], &h);
    life_is(&t, &[25, 20, 20]);
    // Once P1 has it back, P0 can't sacrifice it.
    let c = borrowed(&mut t, n, 1);
    no_search(&mut t);
    assert!(t.on_battlefield(c));
    stacked(&mut t, 0, "it wasn't sacrificed");
    jump(&mut t, P0);
    // It's gone as it would be sacrificed, and another land enters.
    let c = arrives(&mut t, n);
    vanish(&mut t, c);
    no_search(&mut t);
    let c = t.battlefield(P0, n);
    enters(&mut t, P0, "Forest", 0);
    enters(&mut t, P0, "Sol Ring", 0);
    assert!(t.on_battlefield(c));
    life_is(&t, &[25, 20, 20]);
    unasked(&t);
}

#[test]
fn a_land_that_sacrifices_itself() {
    cases(&[
        ("Brokers Hideout", |_, n| {
            hideout(
                n,
                &["Forest", "Snow-Covered Plains", "Island"],
                &["Swamp", "Mountain", "Wastes", "Tropical Island"],
            )
        }),
        ("Maestros Theater", |_, n| {
            hideout(
                n,
                &["Island", "Snow-Covered Swamp", "Mountain"],
                &["Plains", "Forest", "Wastes", "Badlands"],
            )
        }),
        ("Cabaretti Courtyard", |_, n| {
            hideout(
                n,
                &["Mountain", "Snow-Covered Plains", "Forest"],
                &["Island", "Swamp", "Wastes", "Savannah"],
            )
        }),
        ("Obscura Storefront", |_, n| {
            hideout(
                n,
                &["Plains", "Snow-Covered Island", "Swamp"],
                &["Mountain", "Forest", "Wastes", "Tundra"],
            )
        }),
        ("Riveteers Overlook", |_, n| {
            hideout(
                n,
                &["Swamp", "Mountain", "Forest"],
                &["Plains", "Snow-Covered Island", "Wastes", "Badlands"],
            )
        }),
    ]);
}

/// "When this enters, [you may] search your library and/or graveyard for `h`'s card, reveal it,
/// and put it into your hand. If you search your library this way, shuffle."
fn wide(n: &str, may: bool, h: Hunt) {
    cr!("603.6a", "701.23a", "701.23b", "701.24a");
    interp!("graveyard-match-must-be-found");
    let mut t = three();
    let start = |t: &mut TestGame, library: bool| {
        let c = arrives(t, n);
        if may {
            t.answer_yes(P0, true);
        }
        t.answer_yes(P0, library);
        c
    };
    let mut yes = seed(&mut t, P0, h.yes);
    seed(&mut t, P0, h.no);
    seed(&mut t, P1, h.yes);
    for c in h.no {
        t.graveyard(P0, c);
    }
    t.graveyard(P1, h.yes[0]);
    t.hand(P0, h.yes[0]);
    t.exile(P0, h.yes[0]);
    yes.extend([0, 0].map(|i| t.graveyard(P0, h.yes[i])));
    let mut asked = 0;
    if may {
        let c = arrives(&mut t, n);
        declines(&mut t);
        vanish(&mut t, c);
        asked += 1;
    }
    let each = 1 + may as usize;
    // Only the graveyard: no shuffle, and what's there must be found.
    let c = start(&mut t, false);
    let k = yes.len();
    let must = Hunt { n: (1, 1), ..h };
    seek_in(&mut t, P0, None, &yes[k - 2..], &[1], &must, None);
    yes.pop();
    vanish(&mut t, c);
    // Both, taking a card from the graveyard, then one from the library, then none.
    let c = start(&mut t, true);
    seek_in(&mut t, P0, Some(P0), &yes, &[k - 2], &h, None);
    yes.pop();
    vanish(&mut t, c);
    let c = start(&mut t, true);
    seek_in(&mut t, P0, Some(P0), &yes, &[yes.len() - 1], &h, None);
    yes.pop();
    vanish(&mut t, c);
    start(&mut t, true);
    seek_in(&mut t, P0, Some(P0), &yes, &[], &h, None);
    borrowed_seek(&mut t, n, &yes, &h, |t| {
        for _ in 0..each {
            t.answer_yes(P0, true);
        }
    });
    only_may(&t, P0, asked + 5 * each);
    t.battlefield(P0, n);
    only_itself(&mut t);
}

#[test]
fn the_library_and_or_other_zones() {
    cases(&[
        // "When this creature enters, search your library and/or graveyard for a card named
        // Command Tower, reveal it, and put it into your hand. If you search your library this
        // way, shuffle."
        ("Tower Winder", |_, n| {
            cr!("201.2");
            wide(
                n,
                false,
                Hunt {
                    yes: &["Command Tower", "Command Tower"],
                    no: &["Forest", "Tower Winder"],
                    ..BASIC
                },
            )
        }),
        // The same for a card named TARDIS.
        ("The First Doctor", |_, n| {
            cr!("201.2");
            wide(
                n,
                false,
                Hunt {
                    yes: &["TARDIS", "TARDIS"],
                    no: &["Colossal Plow", "Sol Ring"],
                    ..BASIC
                },
            )
        }),
        // The same for an artifact card with mana value 2 or less.
        ("Delivery Moogle", |_, n| {
            cr!("202.3");
            wide(
                n,
                false,
                Hunt {
                    yes: &[
                        "Memnite",
                        "Swooping Lookout",
                        "TARDIS",
                        "Chalice of the Void",
                    ],
                    no: &["Runed Crown", "Grizzly Bears", "Forest"],
                    ..BASIC
                },
            )
        }),
        // "When this creature enters, you may search your library and/or graveyard for a creature
        // card with no abilities, reveal it, and put it into your hand. If you search your
        // library this way, shuffle."
        ("Fang-Druid Summoner", |_, n| {
            cr!("305.6");
            wide(
                n,
                true,
                Hunt {
                    yes: &["Grizzly Bears", "Memnite"],
                    no: &["Wall of Stone", "Dryad Arbor", "Forest", "Shock"],
                    ..BASIC
                },
            )
        }),
        // The same for a Rune card.
        ("Runeforge Champion", |_, n| {
            wide(
                n,
                true,
                Hunt {
                    yes: &["Rune of Might", "Rune of Flight"],
                    no: &["Pacifism", "Runed Crown", "Rune-Scarred Demon"],
                    ..BASIC
                },
            )
        }),
        // "When this creature enters, you may search your graveyard, hand and/or library for a
        // card named Magnifying Glass and/or a card named Thinking Cap and put them onto the
        // battlefield. If you search your library this way, shuffle."
        ("Agency Outfitter", |_, n| {
            cr!("201.2", "701.23b", "110.2a");
            let mut t = three();
            let (g, c) = ("Magnifying Glass", "Thinking Cap");
            seed(&mut t, P0, &["Sol Ring", "Bonesplitter"]);
            seed(&mut t, P1, &[g, c]);
            t.graveyard(P1, g);
            t.exile(P0, g);
            let lib = seed(&mut t, P0, &[g, c]);
            let hand = [t.hand(P0, g), t.hand(P0, c)];
            let yard = [t.graveyard(P0, g), t.graveyard(P0, c)];
            t.hand(P0, "Sol Ring");
            let o = arrives(&mut t, n);
            declines(&mut t);
            vanish(&mut t, o);
            // `glass` and `cap` are found, in all three zones or without the library.
            let find = |t: &mut TestGame,
                        library: bool,
                        take: [Option<ObjectId>; 2],
                        of: [&[ObjectId]; 2]| {
                let o = arrives(t, n);
                t.answer_yes(P0, true);
                t.answer_yes(P0, library);
                for x in take {
                    let v: Vec<_> = x.iter().map(|x| obj(*x)).collect();
                    t.answer_choose(P0, &v);
                }
                let (from, ev) = (t.offered().len(), t.g.turn_events.len());
                t.resolve();
                let made = choices(t, P0, from);
                assert_eq!(made.len(), 2);
                for (c, want) in made.iter().zip(of) {
                    offers(t, &c.0, want);
                    assert_eq!(c.1, (0, 1));
                }
                let want = if library {
                    (vec![(P0, P0)], vec![P0])
                } else {
                    (vec![], vec![])
                };
                assert_eq!(searches(t, ev), want);
                assert_eq!(shown(t, ev), vec![]);
                for x in take.into_iter().flatten() {
                    put_is(t, P0, x, Put::Field);
                }
                vanish(t, o);
            };
            let of = [&[hand[0], yard[0]][..], &[hand[1], yard[1]][..]];
            find(&mut t, false, [Some(hand[0]), Some(yard[1])], of);
            let of = [&[yard[0], lib[0]][..], &[hand[1], lib[1]][..]];
            find(&mut t, true, [Some(lib[0]), None], of);
            let of = [&[yard[0]][..], &[hand[1], lib[1]][..]];
            find(&mut t, true, [None, Some(lib[1])], of);
            assert_eq!(
                (
                    t.named_on_battlefield(g).len(),
                    t.named_on_battlefield(c).len()
                ),
                (2, 2)
            );
            // P1's, in P1's turn, and P1 has it back.
            let cap = t.library_top(P0, c);
            borrowed(&mut t, n, 1);
            for _ in 0..2 {
                t.answer_yes(P0, true);
            }
            t.answer_choose(P0, &[]);
            t.answer_choose(P0, &[obj(cap)]);
            let ev = t.g.turn_events.len();
            t.resolve();
            put_is(&t, P0, cap, Put::Field);
            assert_eq!(searches(&t, ev), (vec![(P0, P0)], vec![P0]));
            jump(&mut t, P0);
            only_may(&t, P0, 9);
            t.battlefield(P0, n);
            only_itself(&mut t);
        }),
        // "When this Equipment enters, you may search your library, hand, and/or graveyard for a
        // Rune card and put it onto the battlefield attached to this Equipment. If you search
        // your library this way, shuffle."
        ("Runed Crown", |_, n| {
            cr!("701.3a", "303.4i", "110.2a");
            let mut t = three();
            let h = Hunt {
                put: Put::Field,
                reveal: false,
                ..BASIC
            };
            seed(&mut t, P0, &["Pacifism", "Rune-Scarred Demon"]);
            seed(&mut t, P1, &["Rune of Might"]);
            t.graveyard(P1, "Rune of Might");
            t.hand(P0, "Pacifism");
            t.battlefield(P0, "Grizzly Bears");
            let mut yes = seed(&mut t, P0, &["Rune of Might", "Rune of Flight"]);
            yes.push(t.hand(P0, "Rune of Might"));
            yes.push(t.graveyard(P0, "Rune of Flight"));
            arrives(&mut t, n);
            declines(&mut t);
            for (library, take, of) in [
                (false, 1, 2..4),
                (true, 2, 0..3),
                (true, 1, 0..2),
                (true, 9, 0..1),
            ] {
                let crown = arrives(&mut t, n);
                t.answer_yes(P0, true);
                t.answer_yes(P0, library);
                let v = &yes[of];
                let take: Vec<usize> = (take..v.len().min(take + 1)).collect();
                let whose = library.then_some(P0);
                seek_in(&mut t, P0, whose, v, &take, &h, None);
                if let Some(i) = take.first() {
                    assert!(attached(&t, t.g.current(v[*i]), crown), "attached to it");
                    // "When this Aura enters, draw a card."
                    stacked(&mut t, 1, "the Rune's own ability");
                }
                t.clear_answers();
                // Nothing is drawn of what's still to be found.
                t.g.stack.clear();
            }
            // P1's Crown, back under P1's control: P0's Rune is attached to it all the same.
            let v = [yes[0], t.library_top(P0, "Rune of Might")];
            let crown = borrowed(&mut t, n, 1);
            for _ in 0..2 {
                t.answer_yes(P0, true);
            }
            seek_in(&mut t, P0, Some(P0), &v, &[1], &h, None);
            assert!(attached(&t, t.g.current(v[1]), crown), "attached to it");
            t.g.stack.clear();
            jump(&mut t, P0);
            // Without the Crown the Rune stays where it is.
            let crown = arrives(&mut t, n);
            vanish(&mut t, crown);
            for _ in 0..2 {
                t.answer_yes(P0, true);
            }
            t.answer_choose(P0, &[obj(v[0])]);
            let ev = t.g.turn_events.len();
            t.resolve();
            assert_eq!(t.zone(v[0]), Zone::Library(P0));
            assert_eq!(searches(&t, ev), (vec![(P0, P0)], vec![P0]));
            stacked(&mut t, 0, "no Rune entered");
            only_may(&t, P0, 13);
            t.battlefield(P0, n);
            only_itself(&mut t);
        }),
    ]);
}

#[test]
fn a_cost_or_a_choice_first() {
    cr!("603.6a", "701.23a", "701.23b", "701.24a");
    cases(&[
        // "When this creature enters, choose one — • Search your library for a creature card,
        // reveal it, then shuffle and put that card on top. • Put target noncreature permanent on
        // the bottom of its owner's library."
        ("Brutalizer Exarch", |_, n| {
            cr!("700.2b", "701.24b", "603.3d");
            let mut t = three();
            let h = Hunt {
                yes: &["Grizzly Bears", "Memnite", "Dryad Arbor"],
                no: &["Forest", "Sol Ring", "Shock"],
                put: Put::Top,
                ..BASIC
            };
            let yes = stock(&mut t, &h);
            // Without a noncreature permanent, only the search can be chosen.
            let mut f = three();
            f.library_top(P0, "Memnite");
            f.battlefield(P1, "Memnite");
            arrives(&mut f, n);
            assert_eq!(last_modes(&f), (vec![0], 1, 1));
            let b = board(&mut t);
            for take in [vec![1], vec![]] {
                mode(&mut t, 0);
                arrives(&mut t, n);
                one_of_two(&t);
                let yes = left(&t, P0, &yes);
                seek(&mut t, P0, &yes, &take, &h);
            }
            mode(&mut t, 0);
            borrowed_seek(&mut t, n, &yes, &h, |_| {});
            finds_itself(n, false, Put::Top, true);
            let f = t.battlefield(P1, "Forest");
            let aura = t.battlefield(P2, "Intangible Virtue");
            // P1 controls P2's enchantment: it goes to its owner's library.
            give(&mut t, aura, P1);
            // A token too, but not a creature token, and what was there before this turn.
            next_main(&mut t, P0);
            tap(&mut t, f);
            soldiers(&mut t, P1);
            let lands = ["Wastes", "Plains"].map(|c| t.named_on_battlefield(c)[0]);
            let gold = new_treasure(&mut t, P2);
            mode(&mut t, 1);
            aim(&mut t, aura);
            arrives(&mut t, n);
            only_targets(&t, &[b.ring, f, aura, lands[0], lands[1], gold]);
            no_search(&mut t);
            assert_eq!(t.g.player(P2).library[0], t.g.current(aura));
            assert!(t.on_battlefield(b.ring) && t.on_battlefield(f));
            unasked(&t);
            t.battlefield(P0, n);
            only_itself(&mut t);
        }),
        // "When Gert and Old Lace enter, you may discard a card. If you do, search your library
        // for a basic land card, reveal it, put it into your hand, then shuffle."
        ("Gert and Old Lace, Runaways", |_, n| {
            discards_to_seek(n, BASIC)
        }),
        // The same for an enchantment card.
        ("Pia, Aether Ascetic", |_, n| {
            discards_to_seek(
                n,
                Hunt {
                    yes: &[
                        "Pacifism",
                        "Sterling Grove",
                        "Sanctum of Tranquil Light",
                        "Bitterblossom",
                    ],
                    no: &["Sol Ring", "Grizzly Bears", "Forest"],
                    ..BASIC
                },
            )
        }),
        // "When this Vehicle enters, you may pay {G}. If you do, search your library for a basic
        // land card, reveal it, put it into your hand, then shuffle."
        ("Subway Train", |_, n| {
            cr!("118.12");
            let mut t = three();
            let yes = stock(&mut t, &BASIC);
            let s = t.battlefield(P0, "Swamp");
            let f = t.lands(P0, "Forest", 3);
            arrives(&mut t, n);
            declines(&mut t);
            for (i, take) in [vec![2], vec![]].iter().enumerate() {
                arrives(&mut t, n);
                t.answer_yes(P0, true);
                let yes = left(&t, P0, &yes);
                seek(&mut t, P0, &yes, take, &BASIC);
                assert_eq!(
                    (tapped_of(&t, &f), tapped(&t, s)),
                    (i + 1, false),
                    "{{G}} was paid"
                );
            }
            // P1 could pay too.
            t.battlefield(P1, "Forest");
            borrowed_seek(&mut t, n, &yes, &BASIC, |t| {
                t.answer_yes(P0, true);
            });
            assert_eq!((tapped_of(&t, &f), tapped(&t, s)), (3, false));
            only_may(&t, P0, 4);
            // No {G}.
            for l in f {
                tap(&mut t, l);
            }
            arrives(&mut t, n);
            t.answer_yes(P0, true);
            no_search(&mut t);
            assert!(!tapped(&t, s));
            t.clear_answers();
            t.battlefield(P0, n);
            only_itself(&mut t);
        }),
        // "When this creature enters, you may pay {X}. If you do, search your library for an
        // Equipment card with mana value X or less, put that card onto the battlefield, then
        // shuffle."
        ("Taj-Nar Swordsmith", |_, n| {
            cr!("118.12", "107.3f", "202.3", "110.2a");
            let mut t = three();
            let h = Hunt {
                yes: &["Bone Saw"],
                put: Put::Field,
                reveal: false,
                ..BASIC
            };
            seed(&mut t, P0, &["Sol Ring", "TARDIS", "Memnite"]);
            let e = seed(
                &mut t,
                P0,
                &[
                    "Bone Saw",
                    "Bonesplitter",
                    "Seraphic Greatsword",
                    "Runed Crown",
                ],
            );
            let w = t.lands(P0, "Wastes", 5);
            let x = |t: &mut TestGame, x: i64| {
                arrives(t, n);
                t.answer(P0, DecisionKind::X, Answer::Number(x));
            };
            x(&mut t, 2);
            declines(&mut t);
            assert_eq!(tapped_of(&t, &w), 0);
            x(&mut t, 2);
            t.answer_yes(P0, true);
            seek(&mut t, P0, &e[..3], &[2], &h);
            assert_eq!(tapped_of(&t, &w), 2);
            x(&mut t, 1);
            t.answer_yes(P0, true);
            seek(&mut t, P0, &e[..2], &[], &h);
            assert_eq!(tapped_of(&t, &w), 3);
            x(&mut t, 0);
            t.answer_yes(P0, true);
            seek(&mut t, P0, &e[..1], &[0], &h);
            assert_eq!(tapped_of(&t, &w), 3);
            borrowed_seek(&mut t, n, &e[..2], &h, |t| {
                t.answer(P0, DecisionKind::X, Answer::Number(1));
                t.answer_yes(P0, true);
            });
            assert_eq!(tapped_of(&t, &w), 4);
            only_may(&t, P0, 5);
            t.clear_answers();
            t.battlefield(P0, n);
            only_itself(&mut t);
        }),
        // "When this Spacecraft enters, you may sacrifice a land or Lander. If you do, search your
        // library for up to two basic land cards, put them onto the battlefield tapped, then
        // shuffle."
        ("Larval Scoutlander", |_, n| {
            cr!("118.12", "701.21a", "110.2a");
            let mut t = three();
            let h = Hunt {
                n: (0, 2),
                put: Put::Tapped,
                reveal: false,
                ..BASIC
            };
            let yes = stock(&mut t, &h);
            board(&mut t);
            t.battlefield(P1, "Forest");
            // Nothing to sacrifice.
            let c = arrives(&mut t, n);
            t.answer_yes(P0, true);
            no_search(&mut t);
            vanish(&mut t, c);
            t.clear_answers();
            let l = t.battlefield(P0, "Tropical Island");
            cast_resolve(&mut t, P0, "Sami's Curiosity", &[]);
            let lander = all_tokens(&t, P0)[0];
            let before = asked_yes(&t, P0);
            let c = arrives(&mut t, n);
            declines(&mut t);
            vanish(&mut t, c);
            assert!(t.on_battlefield(l) && t.on_battlefield(lander));
            // (P1's card is one of P0's lands too, and P1's token one of P0's Landers.)
            lent(&mut t, "Forest");
            jump(&mut t, P1);
            cast_resolve(&mut t, P1, "Sami's Curiosity", &[]);
            let stolen = all_tokens(&t, P1)[0];
            give(&mut t, stolen, P0);
            jump(&mut t, P0);
            for (sac, take) in [(l, vec![0, 2]), (lander, vec![0])] {
                let c = arrives(&mut t, n);
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[obj(sac)]);
                let from = t.offered().len();
                let yes = left(&t, P0, &yes);
                let could: Vec<_> =
                    t.g.permanents()
                        .filter(|o| o.controller == P0)
                        .filter(|o| o.is(CardType::Land) || [lander, stolen].contains(&o.id))
                        .map(|o| o.id)
                        .collect();
                seek(&mut t, P0, &yes, &take, &h);
                let first = &choices(&t, P0, from)[0];
                offers(&t, &first.0, &could);
                assert_eq!(first.1, (1, 1));
                assert!(!t.on_battlefield(sac));
                vanish(&mut t, c);
            }
            assert_eq!(
                t.g.turn_events
                    .iter()
                    .filter(|e| matches!(e, Event::Sacrificed { .. }))
                    .count(),
                2
            );
            // A land found before is sacrificed.
            let land = t.g.current(yes[0]);
            borrowed_seek(&mut t, n, &yes, &h, |t| {
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[obj(land)]);
            });
            assert_eq!(t.zone(land), Zone::Graveyard(P0));
            only_may(&t, P0, before + 4);
            t.battlefield(P0, n);
            only_itself(&mut t);
        }),
    ]);
}

/// "When this enters, you may discard a card. If you do, search your library for `h`'s card,
/// reveal it, put it into your hand, then shuffle."
fn discards_to_seek(n: &str, h: Hunt) {
    cr!("118.12", "701.9a");
    let mut t = three();
    seed(&mut t, P0, h.no);
    let yes = seed(&mut t, P0, h.yes);
    let hand = ["Shock", "Forest", "Memnite"].map(|c| t.hand(P0, c));
    t.hand(P1, "Shock");
    let c = arrives(&mut t, n);
    declines(&mut t);
    assert_eq!(t.hand_size(P0), 3);
    vanish(&mut t, c);
    for (d, take, size) in [(hand[1], vec![2], 3), (hand[0], vec![], 2)] {
        let c = arrives(&mut t, n);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(d)]);
        let from = t.offered().len();
        let could = t.g.player(P0).hand.clone();
        let yes = left(&t, P0, &yes);
        seek(&mut t, P0, &yes, &take, &h);
        let first = &choices(&t, P0, from)[0];
        offers(&t, &first.0, &could);
        assert_eq!(first.1, (1, 1), "one card");
        assert_eq!(t.zone(d), Zone::Graveyard(P0));
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), (size, 1));
        vanish(&mut t, c);
    }
    borrowed_seek(&mut t, n, &yes, &h, |t| {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(hand[2])]);
    });
    assert_eq!(t.zone(hand[2]), Zone::Graveyard(P0));
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (2, 1));
    only_may(&t, P0, 4);
    t.battlefield(P0, n);
    only_itself(&mut t);
    // Without a card there's nothing to discard.
    for c in t.g.player(P0).hand.clone() {
        vanish(&mut t, c);
    }
    arrives(&mut t, n);
    t.answer_yes(P0, true);
    no_search(&mut t);
}

#[test]
fn a_condition_or_an_unusual_search() {
    cr!("603.6a", "701.23a", "701.24a");
    cases(&[
        // "When this creature enters, each player may search their library for a basic land card,
        // reveal it, put it into their hand, then shuffle."
        ("Jungle Wayfinder", |_, n| {
            cr!("101.4", "608.2d", "701.23i", "701.23b");
            let mut t = three();
            let ids = [P0, P1, P2].map(|p| {
                seed(&mut t, p, BASIC.no);
                seed(&mut t, p, BASIC.yes)
            });
            // P1 doesn't, P2 finds nothing.
            let c = arrives(&mut t, n);
            unasked(&t);
            for (p, yes) in [(P0, true), (P1, false), (P2, true)] {
                t.answer_yes(p, yes);
            }
            t.answer_choose(P0, &[obj(ids[0][2])]);
            t.answer_choose(P2, &[]);
            let ev = t.g.turn_events.len();
            t.resolve();
            assert_eq!([P0, P1, P2].map(|p| asked_yes(&t, p)), [1, 1, 1]);
            for (i, p) in [P0, P2].into_iter().enumerate() {
                let c = choices(&t, p, 0);
                assert_eq!(c.len(), 1);
                offers(&t, &c[0].0, &ids[i * 2]);
                assert_eq!(c[0].1, (0, 1));
            }
            assert_eq!(choices(&t, P1, 0).len(), 0);
            assert_eq!(searches(&t, ev), (vec![(P0, P0), (P2, P2)], vec![P0, P2]));
            assert_eq!(shown(&t, ev), [t.g.current(ids[0][2])]);
            put_is(&t, P0, ids[0][2], Put::Hand);
            assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), [1, 0, 0]);
            vanish(&mut t, c);
            // Everyone finds one.
            arrives(&mut t, n);
            for (i, p) in [P0, P1, P2].into_iter().enumerate() {
                t.answer_yes(p, true);
                t.answer_choose(p, &[obj(ids[i][1])]);
            }
            t.resolve();
            for (i, p) in [P0, P1, P2].into_iter().enumerate() {
                put_is(&t, p, ids[i][1], Put::Hand);
            }
            assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), [2, 1, 1]);
            // P1 and P2 can't search, so they can't choose to, nor do they shuffle.
            t.battlefield(P0, "Stranglehold");
            arrives(&mut t, n);
            for p in [P0, P1, P2] {
                t.answer_yes(p, true);
            }
            t.answer_choose(P0, &[]);
            let ev = t.g.turn_events.len();
            t.resolve();
            assert_eq!([P0, P1, P2].map(|p| asked_yes(&t, p)), [3, 2, 2]);
            assert_eq!(searches(&t, ev), (vec![(P0, P0)], vec![P0]));
            t.battlefield(P0, n);
            only_itself(&mut t);
        }),
        // "When this creature enters, if an opponent controls more lands than you, search your
        // library for a Desert card, put it onto the battlefield tapped, then shuffle."
        ("Sand Scout", |_, n| {
            cr!("603.4", "701.23b", "110.2a");
            let mut t = three();
            let h = Hunt {
                yes: &[
                    "Survivors' Encampment",
                    "Sunscorched Desert",
                    "Desert of the Glorified",
                ],
                no: &["Wastes", "Desert Twister", "Grizzly Bears"],
                put: Put::Tapped,
                reveal: false,
                ..BASIC
            };
            let yes = stock(&mut t, &h);
            enters(&mut t, P0, n, 0);
            // (P1 owns P0's land.)
            lent(&mut t, "Forest");
            t.battlefield(P1, "Forest");
            t.battlefield(P2, "Forest");
            enters(&mut t, P0, n, 0);
            t.lands(P2, "Forest", 3);
            arrives(&mut t, n);
            seek(&mut t, P0, &yes, &[2], &h);
            let yes = left(&t, P0, &yes);
            arrives(&mut t, n);
            seek(&mut t, P0, &yes, &[], &h);
            // As many as P2 as it would resolve.
            arrives(&mut t, n);
            t.lands(P0, "Forest", 2);
            no_search(&mut t);
            enters(&mut t, P0, n, 0);
            // Both opponents control more.
            t.lands(P1, "Forest", 12);
            t.lands(P2, "Forest", 9);
            arrives(&mut t, n);
            let yes = left(&t, P0, &yes);
            seek(&mut t, P0, &yes, &[0], &h);
            // P0 has fewer than P2, but P1, whose turn it is, doesn't.
            assert_eq!([P1, P2].map(|p| count_named(&t, p, "Forest")), [13, 13]);
            borrowed_seek(&mut t, n, &yes, &h, |_| {});
            unasked(&t);
            t.battlefield(P0, n);
            only_itself(&mut t);
        }),
        // "When Iname as One enters, if you cast it from your hand, you may search your library
        // for a Spirit permanent card, put it onto the battlefield, then shuffle."
        ("Iname as One", |_, n| {
            cr!("603.4", "701.23b", "110.2a", "110.4a", "702.73a");
            ruling!("Iname as One", "Effects that put Iname onto the battlefield don't cause its \"enters\" ability to trigger");
            ruling!(
                "Iname as One",
                "casting it from the Command zone does not count as casting it from your hand"
            );
            ruling!(
                "Iname as One",
                "will still trigger as long as you cast that creature spell from your hand"
            );
            let h = Hunt {
                yes: &[
                    "Wandering Ones",
                    "Empyrean Eagle",
                    "Kodama of the West Tree",
                    "Thief of Hope",
                ],
                no: &["Crib Swap", "Grizzly Bears", "Forest"],
                put: Put::Field,
                reveal: false,
                ..BASIC
            };
            let mut t = three();
            let yes = stock(&mut t, &h);
            let c = enters(&mut t, P0, n, 0);
            vanish(&mut t, c);
            for take in [None, Some(vec![2]), Some(vec![])] {
                cast_n(&mut t, P0, n, &[], 0);
                t.resolve();
                stacked(&mut t, 1, "it entered, cast from the hand");
                match take {
                    None => declines(&mut t),
                    Some(v) => {
                        t.answer_yes(P0, true);
                        let yes = left(&t, P0, &yes);
                        seek(&mut t, P0, &yes, &v, &h);
                    }
                }
                let c = t.named_on_battlefield(n)[0];
                enters(&mut t, P0, "Skullbriar, the Walking Grave", 0);
                vanish(&mut t, c);
            }
            only_may(&t, P0, 3);
            t.lands(P0, "Bayou", 12);
            let k = t.command(P0, n);
            t.g.objects[k.0 as usize].is_commander = true;
            cast_card_as(&mut t, P0, k, CastMethod::Normal, &[], 0);
            t.resolve();
            assert!(t.on_battlefield(k));
            stacked(&mut t, 0, "cast from the command zone");
            // Another creature of its colors cast from the hand.
            cast_n(&mut t, P0, "Skullbriar, the Walking Grave", &[], 0);
            t.resolve();
            stacked(&mut t, 0, "another creature entered");
            // Cast as though it had flash in P1's turn, and P1 gains control of it.
            let mut t = three();
            let yes = stock(&mut t, &h);
            t.battlefield(P0, "Vedalken Orrery");
            jump(&mut t, P1);
            cast_n(&mut t, P0, n, &[], 0);
            t.resolve();
            stacked(&mut t, 1, "it entered, cast from the hand");
            let c = t.named_on_battlefield(n)[0];
            give(&mut t, c, P1);
            t.answer_yes(P0, true);
            seek(&mut t, P0, &yes, &[1], &h);
            only_may(&t, P0, 1);
            // Put into the library in response, it's found there itself.
            jump(&mut t, P0);
            cast_n(&mut t, P0, n, &[], 0);
            t.resolve();
            stacked(&mut t, 1, "it entered, cast from the hand");
            let c = *t.named_on_battlefield(n).last().unwrap();
            assert_eq!(whose(&t, c), P0);
            moves_only(&mut t, c, Zone::Library(P0));
            t.answer_yes(P0, true);
            let mut yes = left(&t, P0, &yes);
            yes.push(t.g.current(c));
            seek(&mut t, P0, &yes, &[yes.len() - 1], &h);
            // Cast from the hand, a Clone enters as a copy of P1's.
            let mut t = three();
            let yes = stock(&mut t, &h);
            let theirs = t.battlefield(P1, n);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(theirs)]);
            cast_n(&mut t, P0, "Clone", &[], 0);
            t.resolve();
            stacked(&mut t, 1, "the copy entered");
            t.answer_yes(P0, true);
            seek(&mut t, P0, &yes, &[0], &h);
        }),
        // "When this creature enters, search your library for a card, put it into your hand, then
        // shuffle."
        ("Rune-Scarred Demon", |_, n| {
            cr!("701.23d", "701.23e");
            let mut t = three();
            let h = Hunt {
                n: (1, 1),
                reveal: false,
                ..BASIC
            };
            seed(&mut t, P0, &["Forest", "Shock", "Grizzly Bears"]);
            arrives(&mut t, n);
            let any = all_of(&t, P0);
            seek(&mut t, P0, &any, &[31], &h);
            assert_eq!(t.hand_size(P0), 1);
            borrowed(&mut t, n, 1);
            let any = all_of(&t, P0);
            seek(&mut t, P0, &any, &[30], &h);
            jump(&mut t, P0);
            assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), [2, 0, 0]);
            unasked(&t);
            t.battlefield(P0, n);
            only_itself(&mut t);
        }),
        // "When this creature enters, search your library for an instant or sorcery card with the
        // same name as a card in your graveyard, reveal it, put it into your hand, then shuffle."
        ("Frostpyre Arcanist", |_, n| {
            cr!("201.2a", "701.23b");
            let mut t = three();
            // (And Lava Spike, which `enter_seek` puts there.)
            t.graveyard(P0, "Shock");
            t.graveyard(P0, "Make Your Mark");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Divination");
            t.hand(P0, "Reach Through Mists");
            enter_seek_in(
                t,
                n,
                false,
                Hunt {
                    yes: &["Lava Spike", "Make Your Mark", "Shock", "Shock"],
                    no: &["Grizzly Bears", "Divination", "Reach Through Mists"],
                    ..BASIC
                },
            );
        }),
        // "When this creature enters, you may search your library for a card named Alpine Watchdog
        // and/or a card named Igneous Cur, reveal them, put them into your hand, then shuffle."
        ("Alpine Houndmaster", |_, n| {
            cr!("201.2", "701.23b");
            let mut t = three();
            let names = [
                "Alpine Watchdog",
                "Alpine Watchdog",
                "Igneous Cur",
                "Igneous Cur",
            ];
            seed(&mut t, P0, &["Savannah Lions", "Grizzly Bears"]);
            seed(&mut t, P1, &names);
            t.graveyard(P0, "Igneous Cur");
            let ids = seed(&mut t, P0, &names);
            let c = arrives(&mut t, n);
            declines(&mut t);
            vanish(&mut t, c);
            for take in [[Some(1), Some(2)], [None, Some(3)], [Some(0), None]] {
                let c = arrives(&mut t, n);
                t.answer_yes(P0, true);
                let of = [left(&t, P0, &ids[..2]), left(&t, P0, &ids[2..])];
                for x in take.iter().zip(&of).filter(|x| !x.1.is_empty()) {
                    let v: Vec<_> = x.0.iter().map(|x: &usize| obj(ids[*x])).collect();
                    t.answer_choose(P0, &v);
                }
                let (from, ev) = (t.offered().len(), t.g.turn_events.len());
                t.resolve();
                let made = choices(&t, P0, from);
                for (want, i) in of.iter().filter(|v| !v.is_empty()).zip(0..) {
                    offers(&t, &made[i].0, want);
                    assert_eq!(made[i].1, (0, 1), "one of each name");
                }
                let mut got: Vec<_> = take
                    .into_iter()
                    .flatten()
                    .map(|i| t.g.current(ids[i]))
                    .collect();
                got.sort();
                for id in &got {
                    put_is(&t, P0, *id, Put::Hand);
                }
                assert_eq!(shown(&t, ev), got);
                assert_eq!(searches(&t, ev), (vec![(P0, P0)], vec![P0]));
                vanish(&mut t, c);
            }
            assert_eq!(t.hand_size(P0), 4);
            // P1's, in P1's turn, and P1 has it back.
            let dog = t.library_top(P0, "Alpine Watchdog");
            borrowed(&mut t, n, 1);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(dog)]);
            let ev = t.g.turn_events.len();
            t.resolve();
            put_is(&t, P0, dog, Put::Hand);
            assert_eq!(searches(&t, ev), (vec![(P0, P0)], vec![P0]));
            jump(&mut t, P0);
            only_may(&t, P0, 5);
            t.battlefield(P0, n);
            only_itself(&mut t);
        }),
    ]);
}
