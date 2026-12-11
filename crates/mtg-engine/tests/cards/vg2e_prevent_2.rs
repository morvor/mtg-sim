//! verified-gap-2 (chunk E): activated abilities that prevent damage from a source of your
//! choice ("The next time a [quality] source of your choice would deal damage to you this
//! turn, prevent that damage", Circle of Protection), from creatures of a chosen type, and
//! all damage a chosen source would deal. Each row checks the source choice offered only the
//! sources of the quality (CR 609.7a), that only the chosen source's damage is prevented
//! (another offered source's damage is dealt, CR 609.7b), only to the recipient named, only
//! the next time, that the shield ends with the turn, and each cost (with a decoy for its
//! filter).

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vg2e_prevent_source_of_your_choice_to_you() {
    cr!("602.2", "609.7a", "609.7b", "615.7", "514.2");
    let rows: &[Row] = &[
        ("Story Circle", || {
            // "As this enchantment enters, choose a color. {W}: The next time a source of
            // your choice of the chosen color would deal damage to you this turn, prevent
            // that damage." Red chosen: a green and a colorless source aren't offered.
            // (Prismatic Circle: the same structure.)
            cop(
                |t| {
                    pick_color(t, P0, Color::Red);
                    let src = t.enter(P0, "Story Circle");
                    pay(t, P0, "W");
                    let goblin = t.battlefield(P1, "Raging Goblin");
                    let giant = t.battlefield(P1, "Hill Giant");
                    let bears = t.battlefield(P1, "Grizzly Bears");
                    let stone = t.battlefield(P1, "Mind Stone");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Cop {
                        src,
                        chosen: goblin,
                        also: vec![giant],
                        not: vec![bears, stone],
                        to: pl(P0),
                        other: Some(ob(w)),
                        targets: vec![],
                    }
                },
                "source of your choice",
            );
        }),
        ("Circle of Protection: Artifacts", || {
            // "{2}: The next time an artifact source of your choice would deal damage to you
            // this turn, prevent that damage." (Rune of Protection: Artifacts: the same
            // structure.) A noncreature artifact is a source too (it needn't be able to deal
            // damage).
            cop(
                |t| {
                    let src = t.battlefield(P0, "Circle of Protection: Artifacts");
                    pay(t, P0, "2");
                    let golem = t.battlefield(P1, "Su-Chi");
                    let stone = t.battlefield(P1, "Mind Stone");
                    let giant = t.battlefield(P1, "Hill Giant");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Cop {
                        src,
                        chosen: golem,
                        also: vec![stone],
                        not: vec![giant, w],
                        to: pl(P0),
                        other: Some(ob(w)),
                        targets: vec![],
                    }
                },
                "artifact source",
            );
        }),
        ("Pentagram of the Ages", || {
            // "{4}, {T}: The next time a source of your choice would deal damage to you this
            // turn, prevent that damage." Any source; a card in a graveyard isn't one.
            cop(
                |t| {
                    let src = t.battlefield(P0, "Pentagram of the Ages");
                    pay(t, P0, "4");
                    let giant = t.battlefield(P1, "Hill Giant");
                    let bears = t.battlefield(P1, "Grizzly Bears");
                    let stone = t.battlefield(P1, "Mind Stone");
                    let yard = t.graveyard(P1, "Shock");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Cop {
                        src,
                        chosen: giant,
                        also: vec![bears, stone, w],
                        not: vec![yard],
                        to: pl(P0),
                        other: Some(ob(w)),
                        targets: vec![],
                    }
                },
                "source of your choice",
            );
        }),
        ("Seasoned Tactician", || {
            // "{3}, Exile the top four cards of your library: The next time a source of your
            // choice would deal damage to you this turn, prevent that damage." Three cards
            // in the library can't pay.
            cop(
                |t| {
                    let src = t.battlefield(P0, "Seasoned Tactician");
                    pay(t, P0, "3");
                    let giant = t.battlefield(P1, "Hill Giant");
                    let bears = t.battlefield(P1, "Grizzly Bears");
                    let yard = t.graveyard(P1, "Shock");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Cop {
                        src,
                        chosen: giant,
                        also: vec![bears],
                        not: vec![yard],
                        to: pl(P0),
                        other: Some(ob(w)),
                        targets: vec![],
                    }
                },
                "exile the top four",
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Seasoned Tactician");
            pay(&mut t, P0, "3");
            let top = top_n(&t, P0, 5);
            t.battlefield(P1, "Hill Giant");
            run(&mut t, P0, src, "exile the top four", &[]);
            all_in(&t, &top[..4], Zone::Exile);
            assert_eq!(t.zone(top[4]), Zone::Library(P0), "only four");
            assert_eq!(t.library_size(P0), 26);
            t.g.mill(P0, 23);
            assert_eq!(t.library_size(P0), 3);
            assert!(
                refused(&mut t, P0, src, "exile the top four", &[]),
                "three cards"
            );
        }),
        ("Greater Realm of Preservation", || {
            // "{1}{W}: The next time a black or red source of your choice would deal damage
            // to you this turn, prevent that damage." Each color; a green and a colorless
            // source aren't offered.
            for black in [false, true] {
                let setup: fn(&mut TestGame) -> Cop = if black {
                    |t| {
                        let src = t.battlefield(P0, "Greater Realm of Preservation");
                        pay(t, P0, "1W");
                        let knight = t.battlefield(P1, "Shadow Rider");
                        let giant = t.battlefield(P1, "Hill Giant");
                        let bears = t.battlefield(P1, "Grizzly Bears");
                        let stone = t.battlefield(P1, "Mind Stone");
                        let w = t.battlefield(P0, "Ancient Brontodon");
                        Cop {
                            src,
                            chosen: knight,
                            also: vec![giant],
                            not: vec![bears, stone],
                            to: pl(P0),
                            other: Some(ob(w)),
                            targets: vec![],
                        }
                    }
                } else {
                    |t| {
                        let src = t.battlefield(P0, "Greater Realm of Preservation");
                        pay(t, P0, "1W");
                        let giant = t.battlefield(P1, "Hill Giant");
                        let knight = t.battlefield(P1, "Shadow Rider");
                        let bears = t.battlefield(P1, "Grizzly Bears");
                        let stone = t.battlefield(P1, "Mind Stone");
                        let w = t.battlefield(P0, "Ancient Brontodon");
                        Cop {
                            src,
                            chosen: giant,
                            also: vec![knight],
                            not: vec![bears, stone],
                            to: pl(P0),
                            other: Some(ob(w)),
                            targets: vec![],
                        }
                    }
                };
                cop(setup, "black or red source");
            }
        }),
        ("Righteous Aura", || {
            // "{W}, Pay 2 life: The next time a source of your choice would deal damage to
            // you this turn, prevent that damage."
            cop(
                |t| {
                    let src = t.battlefield(P0, "Righteous Aura");
                    pay(t, P0, "W");
                    let giant = t.battlefield(P1, "Hill Giant");
                    let bears = t.battlefield(P1, "Grizzly Bears");
                    let yard = t.graveyard(P1, "Shock");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Cop {
                        src,
                        chosen: giant,
                        also: vec![bears],
                        not: vec![yard],
                        to: pl(P0),
                        other: Some(ob(w)),
                        targets: vec![],
                    }
                },
                "pay 2 life",
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Righteous Aura");
            pay(&mut t, P0, "W");
            let g = t.battlefield(P1, "Hill Giant");
            choose(&mut t, P0, &[g]);
            run(&mut t, P0, src, "pay 2 life", &[]);
            assert_eq!(t.life(P0), 18, "paid 2 life");
        }),
        ("Haazda Shield Mate", || {
            // "{W}: The next time a source of your choice would deal damage to you this turn,
            // prevent that damage."
            cop(
                |t| {
                    let src = t.battlefield(P0, "Haazda Shield Mate");
                    pay(t, P0, "W");
                    let giant = t.battlefield(P1, "Hill Giant");
                    let bears = t.battlefield(P1, "Grizzly Bears");
                    let yard = t.graveyard(P1, "Shock");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Cop {
                        src,
                        chosen: giant,
                        also: vec![bears, src],
                        not: vec![yard],
                        to: pl(P0),
                        other: Some(ob(w)),
                        targets: vec![],
                    }
                },
                "source of your choice",
            );
        }),
        ("Rune of Protection: Lands", || {
            // "{W}: The next time a land source of your choice would deal damage to you this
            // turn, prevent that damage." A basic Mountain can be chosen though it can't
            // deal damage; nonland sources aren't offered. Activated with no damage coming.
            ruling!(
                "Rune of Protection: Lands",
                "A source doesn\u{2019}t need to be capable of dealing damage to be a legal choice."
            );
            ruling!(
                "Rune of Protection: Lands",
                "Can be used even when there is no damage to prevent."
            );
            cop(
                |t| {
                    let src = t.battlefield(P0, "Rune of Protection: Lands");
                    pay(t, P0, "W");
                    let mountain = t.battlefield(P1, "Mountain");
                    let forest = t.battlefield(P1, "Forest");
                    let giant = t.battlefield(P1, "Hill Giant");
                    let stone = t.battlefield(P1, "Mind Stone");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Cop {
                        src,
                        chosen: mountain,
                        also: vec![forest],
                        not: vec![giant, stone, w],
                        to: pl(P0),
                        other: Some(ob(w)),
                        targets: vec![],
                    }
                },
                "land source",
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_prevent_source_of_your_choice_to_any() {
    cr!("602.2", "609.7a", "609.7b", "615.7", "514.2", "115.4");
    let rows: &[Row] = &[
        ("Penance", || {
            // "Put a card from your hand on top of your library: The next time a black or
            // red source of your choice would deal damage this turn, prevent that damage."
            // Any recipient (here P0's creature). The card put on top is the one chosen.
            cop(
                |t| {
                    let src = t.battlefield(P0, "Penance");
                    let card = t.hand(P0, "Shock");
                    t.hand(P0, "Grizzly Bears");
                    choose(t, P0, &[card]);
                    let giant = t.battlefield(P1, "Hill Giant");
                    let knight = t.battlefield(P1, "Shadow Rider");
                    let bears = t.battlefield(P1, "Grizzly Bears");
                    let stone = t.battlefield(P1, "Mind Stone");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Cop {
                        src,
                        chosen: giant,
                        also: vec![knight],
                        not: vec![bears, stone],
                        to: ob(w),
                        other: None,
                        targets: vec![],
                    }
                },
                "black or red source",
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Penance");
            let card = t.hand(P0, "Shock");
            let keep = t.hand(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            choose(&mut t, P0, &[card]);
            choose(&mut t, P0, &[g]);
            run(&mut t, P0, src, "black or red source", &[]);
            assert_eq!(top_n(&t, P0, 1), vec![t.g.current(card)], "on top");
            assert_eq!(t.zone(keep), Zone::Hand(P0), "the other card stays");
            assert_eq!(deal(&mut t, g, pl(P0), 3), 0, "to P0 too");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Penance");
            t.hand(P1, "Shock");
            assert!(
                refused(&mut t, P0, src, "black or red", &[]),
                "no card in hand"
            );
        }),
        ("Circle of Despair", || {
            // "{1}, Sacrifice a creature: The next time a source of your choice would deal
            // damage to any target this turn, prevent that damage." Only to the target; the
            // noncreature artifact can't be sacrificed.
            cop(
                |t| {
                    let src = t.battlefield(P0, "Circle of Despair");
                    pay(t, P0, "1");
                    let fodder = t.battlefield(P0, "Grizzly Bears");
                    t.battlefield(P0, "Mind Stone");
                    choose(t, P0, &[fodder]);
                    let giant = t.battlefield(P1, "Hill Giant");
                    let goblin = t.battlefield(P1, "Raging Goblin");
                    let yard = t.graveyard(P1, "Shock");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Cop {
                        src,
                        chosen: giant,
                        also: vec![goblin],
                        not: vec![yard],
                        to: ob(w),
                        other: Some(pl(P0)),
                        targets: vec![ob(w)],
                    }
                },
                "sacrifice a creature",
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Circle of Despair");
            pay(&mut t, P0, "1");
            let fodder = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Savannah Lions");
            let ring = t.battlefield(P1, "Sol Ring");
            let g = t.battlefield(P1, "Hill Giant");
            choose(&mut t, P0, &[fodder]);
            choose(&mut t, P0, &[g]);
            act(&mut t, P0, src, "sacrifice a creature", &[pl(P0)]).unwrap();
            offers_e(&t, P0, &[pl(P0), pl(P1), ob(theirs)], &[ob(ring)]);
            t.resolve_all();
            chose_among_moved(&t, fodder, &[fodder], &[stone, theirs]);
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "sacrificed");
            assert_eq!(deal(&mut t, g, pl(P0), 3), 0, "prevented");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Circle of Despair");
            pay(&mut t, P0, "1");
            t.battlefield(P0, "Mind Stone");
            t.battlefield(P1, "Savannah Lions");
            assert!(
                refused(&mut t, P0, src, "sacrifice a creature", &[pl(P0)]),
                "none"
            );
        }),
        ("Sanctum Guardian", || {
            // "Sacrifice this creature: The next time a source of your choice would deal
            // damage to any target this turn, prevent that damage."
            cop(
                |t| {
                    let src = t.battlefield(P0, "Sanctum Guardian");
                    let giant = t.battlefield(P1, "Hill Giant");
                    let goblin = t.battlefield(P1, "Raging Goblin");
                    let yard = t.graveyard(P1, "Shock");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Cop {
                        src,
                        chosen: giant,
                        also: vec![goblin],
                        not: vec![yard],
                        to: pl(P0),
                        other: Some(ob(w)),
                        targets: vec![pl(P0)],
                    }
                },
                "source of your choice",
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Sanctum Guardian");
            let g = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P1, "Ancient Brontodon");
            let ring = t.battlefield(P1, "Sol Ring");
            choose(&mut t, P0, &[g]);
            act(&mut t, P0, src, "source of your choice", &[ob(w)]).unwrap();
            offers_e(&t, P0, &[ob(w), pl(P0), pl(P1)], &[ob(ring)]);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Sanctum Guardian"), "sacrificed");
            assert_eq!(deal(&mut t, g, ob(w), 3), 0, "prevented");
            assert_eq!(deal(&mut t, g, ob(w), 3), 3, "once");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_prevent_chosen_type_and_all_from_a_source() {
    cr!("602.2", "609.7a", "615.7", "615.1a", "514.2");
    let rows: &[Row] = &[
        ("Circle of Solace", || {
            // "As this enchantment enters, choose a creature type. {1}{W}: The next time a
            // creature of the chosen type would deal damage to you this turn, prevent that
            // damage." Goblin chosen: the first Goblin's damage is prevented, the second's
            // isn't (only the next time); a non-Goblin's, a Goblin noncreature's (a Kindred
            // Goblin enchantment) and damage to P0's creature aren't.
            let mut t = TestGame::new(2);
            pick_ctype(&mut t, P0, "Goblin");
            let src = t.enter(P0, "Circle of Solace");
            assert!(
                options_prompted(&t, P0, "creature type").contains(&"Goblin".to_string()),
                "a creature type chosen"
            );
            pay(&mut t, P0, "1W1W");
            let g1 = t.battlefield(P1, "Raging Goblin");
            let g2 = t.battlefield(P1, "Goblin Piker");
            let giant = t.battlefield(P1, "Hill Giant");
            let kindred = t.battlefield(P1, "Boggart Shenanigans");
            let w = t.battlefield(P0, "Ancient Brontodon");
            run(&mut t, P0, src, "chosen type", &[]);
            assert_eq!(deal(&mut t, giant, pl(P0), 3), 3, "not a Goblin");
            assert_eq!(
                deal(&mut t, kindred, pl(P0), 1),
                1,
                "a Goblin, not a creature"
            );
            assert_eq!(deal(&mut t, g1, ob(w), 1), 1, "not to P0");
            assert_eq!(
                deal(&mut t, g2, pl(P0), 2),
                0,
                "a Goblin's damage prevented"
            );
            assert_eq!(deal(&mut t, g1, pl(P0), 1), 1, "only the next time");
            run(&mut t, P0, src, "chosen type", &[]);
            next_turn(&mut t);
            assert_eq!(
                deal(&mut t, g1, pl(P0), 1),
                1,
                "the shield ended with the turn"
            );
        }),
        ("Mercenaries", || {
            // "{3}: The next time this creature would deal damage to you this turn, prevent
            // that damage. Any player may activate this ability." P1 activates P0's
            // Mercenaries: its damage to P1 is prevented once; to P0 it isn't; another
            // source's isn't.
            let mut t = TestGame::new(2);
            let m = t.battlefield(P0, "Mercenaries");
            let lands = pay(&mut t, P1, "3");
            run(&mut t, P1, m, "prevent that damage", &[]);
            assert!(all_tapped(&t, &lands), "P1 paid");
            let giant = t.battlefield(P0, "Hill Giant");
            assert_eq!(deal(&mut t, giant, pl(P1), 2), 2, "another source");
            assert_eq!(deal(&mut t, m, pl(P0), 1), 1, "not to P0");
            assert_eq!(deal(&mut t, m, pl(P1), 3), 0, "prevented");
            assert_eq!(deal(&mut t, m, pl(P1), 3), 3, "only the next time");
            pay(&mut t, P1, "3");
            run(&mut t, P1, m, "prevent that damage", &[]);
            next_turn(&mut t);
            assert_eq!(
                deal(&mut t, m, pl(P1), 3),
                3,
                "the shield ended with the turn"
            );
        }),
        ("Prahv, Spires of Order", || {
            // "{4}{W}{U}, {T}: Prevent all damage a source of your choice would deal this
            // turn." All of it, to anything, this turn; another source's isn't.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Prahv, Spires of Order");
            pay(&mut t, P0, "4WU");
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let yard = t.graveyard(P1, "Shock");
            let w = t.battlefield(P0, "Ancient Brontodon");
            choose(&mut t, P0, &[g]);
            run(&mut t, P0, src, "source of your choice", &[]);
            chose_among(&t, g, &[g, b, w], &[yard]);
            assert_eq!(deal(&mut t, b, pl(P0), 2), 2, "another source");
            assert_eq!(deal(&mut t, g, pl(P0), 3), 0, "prevented");
            assert_eq!(deal(&mut t, g, ob(w), 3), 0, "to anything");
            assert_eq!(deal(&mut t, g, pl(P0), 3), 0, "all of it this turn");
            next_turn(&mut t);
            assert_eq!(deal(&mut t, g, pl(P0), 3), 3, "this turn only");
        }),
        ("Shieldmage Advocate", || {
            // "{T}: Return target card from an opponent's graveyard to their hand. Prevent
            // all damage that would be dealt to any target this turn by a source of your
            // choice." P0's own graveyard card isn't offered; the chosen source's damage to
            // the target is prevented all turn, to another recipient it isn't.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Shieldmage Advocate");
            let card = t.graveyard(P1, "Shock");
            let mine = t.graveyard(P0, "Shock");
            let w = t.battlefield(P0, "Ancient Brontodon");
            let ring = t.battlefield(P1, "Sol Ring");
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            choose(&mut t, P0, &[g]);
            act(&mut t, P0, src, "opponent's graveyard", &[ob(card), ob(w)]).unwrap();
            let asks = target_choices(&t, P0);
            assert!(asks[0].contains(&ob(card)) && !asks[0].contains(&ob(mine)));
            assert!(asks[1].contains(&ob(w)) && asks[1].contains(&pl(P1)));
            assert!(
                !asks[1].contains(&ob(ring)),
                "a noncreature artifact isn't a target"
            );
            t.resolve_all();
            in_hand_of(&t, card, P1);
            assert_eq!(t.zone(mine), Zone::Graveyard(P0));
            assert_eq!(deal(&mut t, b, ob(w), 2), 2, "another source");
            assert_eq!(deal(&mut t, g, pl(P0), 2), 2, "another recipient");
            assert_eq!(deal(&mut t, g, ob(w), 3), 0, "prevented");
            assert_eq!(deal(&mut t, g, ob(w), 3), 0, "all of it this turn");
            next_turn(&mut t);
            assert_eq!(deal(&mut t, g, ob(w), 1), 1, "this turn only");
        }),
    ];
    run_rows(rows);
}
