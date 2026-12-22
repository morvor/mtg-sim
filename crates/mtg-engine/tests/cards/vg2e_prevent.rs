//! verified-gap-2 (chunk E): activated abilities that prevent the next N damage that would be
//! dealt to a target, to you or to the ability's source this turn. Each row checks the exact
//! damage prevented (N of N + 2), that the shield is used up (the next damage is dealt in
//! full, CR 615.7), that it ends with the turn, that other recipients aren't shielded, the
//! decoys of each target restriction not offered, each cost paid (with a decoy for its
//! filter) and each activation restriction refused with a control activation that differs
//! only in it.

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vg2e_prevent_next_n_to_target_creature() {
    cr!("602.2", "615.7", "115.1c", "514.2");
    let rows: &[Row] = &[
        ("Kei Takahashi", || {
            // "{T}: Prevent the next 2 damage that would be dealt to target creature this
            // turn." (Oasis, Squee's Toy: the same structure, 1.)
            next_n(
                |t| {
                    let src = t.battlefield(P0, "Kei Takahashi");
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let mine = t.battlefield(P0, "Craw Wurm");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![ob(mine), ob(src)],
                        decoys: vec![ob(stone), pl(P0), pl(P1)],
                    }
                },
                "prevent the next 2",
                2,
            );
        }),
        ("Argivian Blacksmith", || {
            // "{T}: Prevent the next 2 damage that would be dealt to target artifact
            // creature this turn." (Abuna Acolyte's second ability: the same structure.)
            next_n(
                |t| {
                    let src = t.battlefield(P0, "Argivian Blacksmith");
                    let colossus = t.battlefield(P1, "Phyrexian Colossus");
                    let memnite = t.battlefield(P0, "Memnite");
                    let wurm = t.battlefield(P0, "Craw Wurm");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(colossus),
                        also: vec![ob(memnite)],
                        decoys: vec![ob(wurm), ob(stone), ob(src), pl(P0), pl(P1)],
                    }
                },
                "artifact creature",
                2,
            );
        }),
        ("Wandering Mage", || {
            // "{W}, Pay 1 life: Prevent the next 2 damage that would be dealt to target
            // creature this turn."
            let t = next_n(
                |t| {
                    let src = t.battlefield(P0, "Wandering Mage");
                    pay(t, P0, "W");
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![ob(src)],
                        decoys: vec![ob(stone), pl(P0), pl(P1)],
                    }
                },
                "pay 1 life",
                2,
            );
            assert_eq!(t.life(P0), 19, "paid 1 life");
        }),
        ("Martyrs' Tomb", || {
            // "Pay 2 life: Prevent the next 1 damage that would be dealt to target creature
            // this turn."
            let t = next_n(
                |t| {
                    let src = t.battlefield(P0, "Martyrs' Tomb");
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![],
                        decoys: vec![ob(stone), ob(src), pl(P0), pl(P1)],
                    }
                },
                "pay 2 life",
                1,
            );
            assert_eq!(t.life(P0), 18, "paid 2 life");
            // With 1 life, 2 life can't be paid (CR 119.4).
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Martyrs' Tomb");
            let w = t.battlefield(P1, "Grizzly Bears");
            t.g.players[0].life = 1;
            assert!(refused(&mut t, P0, src, "pay 2 life", &[ob(w)]), "1 life");
            t.g.players[0].life = 2;
            assert!(!refused(&mut t, P0, src, "pay 2 life", &[ob(w)]), "2 life");
        }),
        ("Samite Pilgrim", || {
            // "Domain — {T}: Prevent the next X damage that would be dealt to target
            // creature this turn, where X is the number of basic land types among lands you
            // control." Two Plains and an Island (2 types), a Desert and Wastes (no basic
            // land type) and P1's Swamp: X = 2.
            ruling!(
                "Samite Pilgrim",
                "Domain abilities count the number of basic land types among lands you control"
            );
            ruling!(
                "Samite Pilgrim",
                "Land types other than basic land types (such as Desert) don't contribute"
            );
            next_n(
                |t| {
                    let src = t.battlefield(P0, "Samite Pilgrim");
                    t.lands(P0, "Plains", 2);
                    t.battlefield(P0, "Island");
                    t.battlefield(P0, "Sunscorched Desert");
                    t.battlefield(P0, "Wastes");
                    t.battlefield(P1, "Swamp");
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![ob(src)],
                        decoys: vec![ob(stone), pl(P1)],
                    }
                },
                "prevent the next x",
                2,
            );
        }),
        ("Alms", || {
            // "{1}, Exile the top card of your graveyard: Prevent the next 1 damage that
            // would be dealt to target creature this turn." The top card is the one put
            // there most recently.
            ruling!(
                "Alms",
                "The \u{201c}top\u{201d} card of your graveyard is the card that was put there most recently."
            );
            let mut t = next_n(
                |t| {
                    let src = t.battlefield(P0, "Alms");
                    pay(t, P0, "1");
                    t.graveyard(P0, "Grizzly Bears");
                    t.graveyard(P0, "Shock");
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![],
                        decoys: vec![ob(stone), ob(src), pl(P0), pl(P1)],
                    }
                },
                "exile the top card",
                1,
            );
            assert!(t.in_exile("Shock"), "the top card exiled");
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "the other stays");
            // An empty graveyard can't pay; P1's graveyard doesn't count.
            let src = t.named_on_battlefield("Alms")[0];
            let bears = t.g.player(P0).graveyard[0];
            t.g.move_object(
                bears,
                Zone::Exile,
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            t.graveyard(P1, "Shock");
            pay(&mut t, P0, "1");
            let w = t.named_on_battlefield("Ancient Brontodon")[0];
            assert!(
                refused(&mut t, P0, src, "exile the top card", &[ob(w)]),
                "no card in P0's graveyard"
            );
        }),
        ("Field Surgeon", || {
            // "Tap an untapped creature you control: Prevent the next 1 damage that would be
            // dealt to target creature this turn." The tapped creature, the noncreature and
            // P1's creature can't pay.
            let t = next_n(
                |t| {
                    let src = t.battlefield(P0, "Field Surgeon");
                    let fodder = t.battlefield(P0, "Grizzly Bears");
                    let tapped = t.battlefield(P0, "Hill Giant");
                    tap1(t, tapped);
                    let stone = t.battlefield(P0, "Mind Stone");
                    let theirs = t.battlefield(P1, "Savannah Lions");
                    tap1(t, src);
                    let _ = theirs;
                    choose(t, P0, &[fodder]);
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![ob(fodder)],
                        decoys: vec![ob(stone), pl(P0), pl(P1)],
                    }
                },
                "tap an untapped creature",
                1,
            );
            let fodder = t.named_on_battlefield("Grizzly Bears")[0];
            let tapped = t.named_on_battlefield("Hill Giant")[0];
            let stone = t.named_on_battlefield("Mind Stone")[0];
            let theirs = t.named_on_battlefield("Savannah Lions")[0];
            let src = t.named_on_battlefield("Field Surgeon")[0];
            assert!(is_tapped(&t, fodder), "tapped for the cost");
            chose_among(&t, fodder, &[fodder], &[tapped, stone, theirs, src]);
            // With no untapped creature of P0's, it can't be paid.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Field Surgeon");
            tap1(&mut t, src);
            let tapped = t.battlefield(P0, "Hill Giant");
            tap1(&mut t, tapped);
            t.battlefield(P0, "Mind Stone");
            t.battlefield(P1, "Savannah Lions");
            let w = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, src, "tap an untapped", &[ob(w)]),
                "nothing to tap"
            );
        }),
        ("Kitsune Bonesetter", || {
            // "{T}: Prevent the next 3 damage that would be dealt to target creature this
            // turn. Activate only if you have more cards in hand than each opponent." Equal
            // hands, or more than one opponent but not the other: refused.
            next_n(
                |t| {
                    let src = t.battlefield(P0, "Kitsune Bonesetter");
                    in_hand(t, P0, &["Shock", "Shock"]);
                    in_hand(t, P1, &["Shock"]);
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![ob(src)],
                        decoys: vec![ob(stone), pl(P0), pl(P1)],
                    }
                },
                "prevent the next 3",
                3,
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Kitsune Bonesetter");
            let w = t.battlefield(P1, "Grizzly Bears");
            in_hand(&mut t, P0, &["Shock"]);
            in_hand(&mut t, P1, &["Shock"]);
            assert!(refused(&mut t, P0, src, "prevent", &[ob(w)]), "equal hands");
            t.hand(P0, "Shock");
            assert!(!refused(&mut t, P0, src, "prevent", &[ob(w)]), "one more");
            let mut t = TestGame::new(3);
            let src = t.battlefield(P0, "Kitsune Bonesetter");
            let w = t.battlefield(P1, "Grizzly Bears");
            in_hand(&mut t, P0, &["Shock", "Shock"]);
            in_hand(&mut t, P1, &["Shock"]);
            in_hand(&mut t, P2, &["Shock", "Shock"]);
            assert!(
                refused(&mut t, P0, src, "prevent", &[ob(w)]),
                "not more than P2"
            );
            t.hand(P0, "Shock");
            assert!(
                !refused(&mut t, P0, src, "prevent", &[ob(w)]),
                "more than each"
            );
        }),
        ("Samite Sanctuary", || {
            // "{2}: Prevent the next 1 damage that would be dealt to target creature this
            // turn. Any player may activate this ability." P1 activates P0's Sanctuary,
            // paying with its own mana.
            next_n(
                |t| {
                    let src = t.battlefield(P0, "Samite Sanctuary");
                    let lands = pay(t, P1, "2");
                    let _ = lands;
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P0, "Mind Stone");
                    Shield {
                        p: P1,
                        src,
                        target: ob(w),
                        also: vec![],
                        decoys: vec![ob(stone), ob(src), pl(P0), pl(P1)],
                    }
                },
                "prevent the next 1",
                1,
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Samite Sanctuary");
            let lands = pay(&mut t, P1, "2");
            let w = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P1, src, "prevent", &[ob(w)]);
            assert!(all_tapped(&t, &lands), "P1 paid {{2}}");
        }),
        ("Eiganjo Castle", || {
            // "{W}, {T}: Prevent the next 2 damage that would be dealt to target legendary
            // creature this turn." The nonlegendary creature and the legendary land (the
            // Castle itself) are decoys.
            next_n(
                |t| {
                    let src = t.battlefield(P0, "Eiganjo Castle");
                    pay(t, P0, "W");
                    let konda = t.battlefield(P1, "Konda, Lord of Eiganjo");
                    let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    Shield {
                        p: P0,
                        src,
                        target: ob(konda),
                        also: vec![ob(isamaru)],
                        decoys: vec![ob(w), ob(src), pl(P0), pl(P1)],
                    }
                },
                "legendary creature",
                2,
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_prevent_next_n_to_any_target() {
    cr!("602.2", "615.7", "115.4", "514.2");
    let rows: &[Row] = &[
        ("Noble Vestige", || {
            // "{T}: Prevent the next 1 damage that would be dealt to target player or
            // planeswalker this turn." Each half; a creature and a noncreature artifact
            // are decoys.
            next_n(
                |t| {
                    let src = t.battlefield(P0, "Noble Vestige");
                    let karn = t.battlefield(P1, "Karn Liberated");
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: pl(P0),
                        also: vec![pl(P1), ob(karn)],
                        decoys: vec![ob(w), ob(stone), ob(src)],
                    }
                },
                "player or planeswalker",
                1,
            );
            next_n(
                |t| {
                    let src = t.battlefield(P0, "Noble Vestige");
                    let karn = t.battlefield(P1, "Karn Liberated");
                    Shield {
                        p: P0,
                        src,
                        target: ob(karn),
                        also: vec![pl(P1)],
                        decoys: vec![ob(src)],
                    }
                },
                "player or planeswalker",
                1,
            );
        }),
        ("Caregiver", || {
            // "{W}, Sacrifice a creature: Prevent the next 1 damage that would be dealt to
            // any target this turn." The noncreature can't be sacrificed.
            let t = next_n(
                |t| {
                    let src = t.battlefield(P0, "Caregiver");
                    pay(t, P0, "W");
                    let fodder = t.battlefield(P0, "Grizzly Bears");
                    t.battlefield(P0, "Mind Stone");
                    choose(t, P0, &[fodder]);
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let karn = t.battlefield(P1, "Karn Liberated");
                    let ring = t.battlefield(P1, "Sol Ring");
                    Shield {
                        p: P0,
                        src,
                        target: pl(P0),
                        also: vec![pl(P1), ob(w), ob(karn)],
                        decoys: vec![ob(ring)],
                    }
                },
                "sacrifice a creature",
                1,
            );
            let stone = t.named_on_battlefield("Mind Stone")[0];
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "sacrificed");
            let bears = t.g.player(P0).graveyard[0];
            chose_among_moved(&t, bears, &[], &[stone]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Caregiver");
            pay(&mut t, P0, "W");
            t.battlefield(P0, "Mind Stone");
            t.battlefield(P1, "Grizzly Bears");
            // Caregiver itself is a creature: sacrificed for its own cost, it still works.
            choose(&mut t, P0, &[src]);
            run(&mut t, P0, src, "sacrifice a creature", &[pl(P0)]);
            assert!(t.in_graveyard(P0, "Caregiver"), "itself");
            let g = p1_source(&mut t);
            assert_eq!(deal(&mut t, g, pl(P0), 3), 2, "1 prevented");
        }),
        ("Hypochondria", || {
            // "{W}, Discard a card: Prevent the next 3 damage that would be dealt to any
            // target this turn."
            let t = next_n(
                |t| {
                    let src = t.battlefield(P0, "Hypochondria");
                    pay(t, P0, "W");
                    t.hand(P0, "Shock");
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![pl(P0), pl(P1)],
                        decoys: vec![ob(stone), ob(src)],
                    }
                },
                "discard a card",
                3,
            );
            assert!(t.in_graveyard(P0, "Shock"), "discarded");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Hypochondria");
            pay(&mut t, P0, "W");
            t.hand(P1, "Shock");
            assert!(
                refused(&mut t, P0, src, "discard a card", &[pl(P0)]),
                "no card"
            );
        }),
        ("Defender en-Vec", || {
            // "Remove a fade counter from this creature: Prevent the next 2 damage that
            // would be dealt to any target this turn." Refused with the fade counter on
            // another permanent of P0's.
            next_n(
                |t| {
                    let src = with_counters(t, P0, "Defender en-Vec", "fade", 1);
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: pl(P0),
                        also: vec![pl(P1), ob(src)],
                        decoys: vec![ob(stone)],
                    }
                },
                "remove a fade counter",
                2,
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Defender en-Vec");
            let other = with_counters(&mut t, P0, "Defender en-Vec", "fade", 2);
            assert!(
                refused(&mut t, P0, src, "remove a fade counter", &[pl(P0)]),
                "the counters are on the other one"
            );
            add_counters(&mut t, src, "fade", 1);
            run(&mut t, P0, src, "remove a fade counter", &[pl(P0)]);
            has_counters(&t, src, &[]);
            has_counters(&t, other, &[("fade", 2)]);
        }),
        ("Master Apothecary", || {
            // "Tap an untapped Cleric you control: Prevent the next 2 damage that would be
            // dealt to any target this turn." A tapped Cleric, a non-Cleric and P1's
            // Cleric can't pay.
            let t = next_n(
                |t| {
                    let src = t.battlefield(P0, "Master Apothecary");
                    tap1(t, src);
                    let cleric = t.battlefield(P0, "Kitsune Healer");
                    let tapped = t.battlefield(P0, "Field Surgeon");
                    tap1(t, tapped);
                    t.battlefield(P0, "Grizzly Bears");
                    t.battlefield(P1, "Samite Pilgrim");
                    choose(t, P0, &[cleric]);
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: pl(P0),
                        also: vec![pl(P1), ob(cleric)],
                        decoys: vec![ob(stone)],
                    }
                },
                "tap an untapped cleric",
                2,
            );
            let cleric = t.named_on_battlefield("Kitsune Healer")[0];
            let tapped = t.named_on_battlefield("Field Surgeon")[0];
            let bears = t.named_on_battlefield("Grizzly Bears")[0];
            let theirs = t.named_on_battlefield("Samite Pilgrim")[0];
            assert!(is_tapped(&t, cleric), "tapped for the cost");
            chose_among(&t, cleric, &[cleric], &[tapped, bears, theirs]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Master Apothecary");
            tap1(&mut t, src);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Samite Pilgrim");
            assert!(
                refused(&mut t, P0, src, "tap an untapped cleric", &[pl(P0)]),
                "no untapped Cleric of P0's"
            );
        }),
        ("Panacea", || {
            // "{X}{X}, {T}: Prevent the next X damage that would be dealt to any target this
            // turn." X = 2 costs four mana.
            let t = next_n(
                |t| {
                    let src = t.battlefield(P0, "Panacea");
                    pay(t, P0, "4");
                    x_is(t, P0, 2);
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![pl(P0), pl(P1)],
                        decoys: vec![ob(stone), ob(src)],
                    }
                },
                "prevent the next x",
                2,
            );
            assert_eq!(untapped_lands(&t, P0), 0, "{{X}}{{X}} with X = 2 paid");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Panacea");
            pay(&mut t, P0, "3");
            x_is(&mut t, P0, 2);
            assert!(
                refused(&mut t, P0, src, "prevent", &[pl(P0)]),
                "X = 2 needs four"
            );
        }),
        ("Troubled Healer", || {
            // "Sacrifice a land: Prevent the next 2 damage that would be dealt to any target
            // this turn." The nonland artifact and P1's land can't be sacrificed.
            let t = next_n(
                |t| {
                    let src = t.battlefield(P0, "Troubled Healer");
                    let land = t.battlefield(P0, "Forest");
                    t.battlefield(P0, "Mind Stone");
                    t.battlefield(P1, "Plains");
                    choose(t, P0, &[land]);
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let ring = t.battlefield(P1, "Sol Ring");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![pl(P0), ob(src)],
                        decoys: vec![ob(ring)],
                    }
                },
                "sacrifice a land",
                2,
            );
            assert!(t.in_graveyard(P0, "Forest"), "sacrificed");
            let forest = t.g.player(P0).graveyard[0];
            let stone = t.named_on_battlefield("Mind Stone")[0];
            let plains = t.named_on_battlefield("Plains")[0];
            chose_among_moved(&t, forest, &[], &[stone, plains]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Troubled Healer");
            t.battlefield(P0, "Mind Stone");
            t.battlefield(P1, "Plains");
            assert!(
                refused(&mut t, P0, src, "sacrifice a land", &[pl(P0)]),
                "no land"
            );
        }),
        ("Hallowed Healer", || {
            // "Threshold — {T}: Prevent the next 4 damage that would be dealt to any target
            // this turn. Activate only if there are seven or more cards in your graveyard."
            // Six in P0's (and seven in P1's): refused; seven: it works.
            next_n(
                |t| {
                    let src = t.battlefield(P0, "Hallowed Healer");
                    fill_yard(t, P0, 7);
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![pl(P0), pl(P1)],
                        decoys: vec![ob(stone)],
                    }
                },
                "prevent the next 4",
                4,
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Hallowed Healer");
            fill_yard(&mut t, P0, 6);
            fill_yard(&mut t, P1, 7);
            assert!(
                refused(&mut t, P0, src, "prevent the next 4", &[pl(P0)]),
                "six"
            );
            fill_yard(&mut t, P0, 1);
            assert!(
                !refused(&mut t, P0, src, "prevent the next 4", &[pl(P0)]),
                "seven"
            );
        }),
        ("Combat Medic", || {
            // "{1}{W}: Prevent the next 1 damage that would be dealt to any target this
            // turn."
            next_n(
                |t| {
                    let src = t.battlefield(P0, "Combat Medic");
                    pay(t, P0, "1W");
                    let karn = t.battlefield(P1, "Karn Liberated");
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    let stone = t.battlefield(P1, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(karn),
                        also: vec![pl(P0), pl(P1), ob(w)],
                        decoys: vec![ob(stone)],
                    }
                },
                "prevent the next 1",
                1,
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_prevent_next_n_untargeted() {
    cr!("602.2", "615.7", "514.2");
    let rows: &[Row] = &[
        ("Reinforced Bulwark", || {
            // "{T}: Prevent the next 1 damage that would be dealt to you this turn." Only
            // to P0: its creature isn't shielded.
            next_n_untargeted(
                |t| {
                    let src = t.battlefield(P0, "Reinforced Bulwark");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Shield {
                        p: P0,
                        src,
                        target: pl(P0),
                        also: vec![],
                        decoys: vec![ob(w), pl(P1)],
                    }
                },
                "prevent the next 1",
                1,
            );
        }),
        ("Shield of the Ages", || {
            // "{2}: Prevent the next 1 damage that would be dealt to you this turn."
            next_n_untargeted(
                |t| {
                    let src = t.battlefield(P0, "Shield of the Ages");
                    pay(t, P0, "2");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Shield {
                        p: P0,
                        src,
                        target: pl(P0),
                        also: vec![],
                        decoys: vec![ob(w), pl(P1)],
                    }
                },
                "prevent the next 1",
                1,
            );
        }),
        ("Ethereal Champion", || {
            // "Pay 1 life: Prevent the next 1 damage that would be dealt to this creature
            // this turn." Only to the Champion (3/4): another creature and P0 aren't
            // shielded.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ethereal Champion");
            run(&mut t, P0, src, "pay 1 life", &[]);
            assert_eq!(t.life(P0), 19, "paid 1 life");
            next_n_untargeted(
                |t| {
                    let src = t.battlefield(P0, "Ethereal Champion");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Shield {
                        p: P0,
                        src,
                        target: ob(src),
                        also: vec![],
                        decoys: vec![ob(w), pl(P1)],
                    }
                },
                "pay 1 life",
                1,
            );
        }),
        ("Ursine Fylgja", || {
            // "Remove a healing counter from this creature: Prevent the next 1 damage that
            // would be dealt to this creature this turn." Refused with the healing counters
            // on another permanent of P0's.
            next_n_untargeted(
                |t| {
                    let src = with_counters(t, P0, "Ursine Fylgja", "healing", 1);
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    Shield {
                        p: P0,
                        src,
                        target: ob(src),
                        also: vec![],
                        decoys: vec![ob(w), pl(P0)],
                    }
                },
                "remove a healing counter",
                1,
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ursine Fylgja");
            let other = with_counters(&mut t, P0, "Ursine Fylgja", "healing", 4);
            assert!(
                refused(&mut t, P0, src, "remove a healing counter", &[]),
                "the counters are on the other one"
            );
            add_counters(&mut t, src, "healing", 2);
            run(&mut t, P0, src, "remove a healing counter", &[]);
            has_counters(&t, src, &[("healing", 1)]);
            has_counters(&t, other, &[("healing", 4)]);
        }),
        ("Fylgja", || {
            // "Remove a healing counter from this Aura: Prevent the next 1 damage that would
            // be dealt to enchanted creature this turn." The Aura on a Brontodon; another
            // creature isn't shielded; refused with the counters on another permanent.
            next_n_untargeted(
                |t| {
                    let src = with_counters(t, P0, "Fylgja", "healing", 1);
                    let w = t.battlefield(P1, "Ancient Brontodon");
                    attach(t, src, w);
                    let other = t.battlefield(P1, "Ancient Brontodon");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![],
                        decoys: vec![ob(other), pl(P0)],
                    }
                },
                "remove a healing counter",
                1,
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Fylgja");
            let w = t.battlefield(P0, "Ancient Brontodon");
            attach(&mut t, src, w);
            let other = with_counters(&mut t, P0, "Ursine Fylgja", "healing", 4);
            assert!(
                refused(&mut t, P0, src, "remove a healing counter", &[]),
                "the counters are on the other one"
            );
            add_counters(&mut t, src, "healing", 1);
            run(&mut t, P0, src, "remove a healing counter", &[]);
            has_counters(&t, src, &[]);
            has_counters(&t, other, &[("healing", 4)]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_prevent_next_n_with_riders() {
    cr!("602.2", "615.7", "115.1c", "502.3");
    let rows: &[Row] = &[
        ("Samite Alchemist", || {
            // "{W}{W}, {T}: Prevent the next 4 damage that would be dealt this turn to
            // target creature you control. Tap that creature. It doesn't untap during your
            // next untap step."
            let t = next_n(
                |t| {
                    let src = t.battlefield(P0, "Samite Alchemist");
                    pay(t, P0, "WW");
                    let w = t.battlefield(P0, "Ancient Brontodon");
                    let theirs = t.battlefield(P1, "Grizzly Bears");
                    let stone = t.battlefield(P0, "Mind Stone");
                    Shield {
                        p: P0,
                        src,
                        target: ob(w),
                        also: vec![ob(src)],
                        decoys: vec![ob(theirs), ob(stone), pl(P0)],
                    }
                },
                "prevent the next 4",
                4,
            );
            let w = t.named_on_battlefield("Ancient Brontodon")[0];
            assert!(is_tapped(&t, w), "tapped");
            // It stays tapped through P0's next untap step, then untaps the one after.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Samite Alchemist");
            pay(&mut t, P0, "WW");
            let w = t.battlefield(P0, "Ancient Brontodon");
            run(&mut t, P0, src, "prevent the next 4", &[ob(w)]);
            assert!(is_tapped(&t, w), "tapped");
            p0_next_main(&mut t);
            assert!(is_tapped(&t, w), "not untapped in the next untap step");
            assert!(!is_tapped(&t, src), "the Alchemist untapped");
            p0_next_main(&mut t);
            assert!(!is_tapped(&t, w), "untapped the turn after");
        }),
        ("Soldevi Heretic", || {
            // "{W}, {T}: Prevent the next 2 damage that would be dealt to target creature
            // this turn. Target opponent may draw a card." P1 may draw or not; P0 isn't an
            // opponent. Another creature and the players aren't shielded.
            for draws in [true, false] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Soldevi Heretic");
                pay(&mut t, P0, "W");
                let w = t.battlefield(P1, "Ancient Brontodon");
                let other = t.battlefield(P0, "Craw Wurm");
                let stone = t.battlefield(P1, "Mind Stone");
                t.answer_yes(P1, draws);
                act(&mut t, P0, src, "prevent the next 2", &[ob(w), pl(P1)]).unwrap();
                let asks = target_choices(&t, P0);
                assert!(asks[0].contains(&ob(w)) && asks[0].contains(&ob(other)));
                assert!(!asks[0].contains(&ob(stone)));
                assert!(!asks[0].contains(&pl(P0)) && !asks[0].contains(&pl(P1)));
                assert!(asks[1].contains(&pl(P1)) && !asks[1].contains(&pl(P0)));
                t.resolve_all();
                hands(&t, &[0, usize::from(draws)]);
                let g = p1_source(&mut t);
                others_unshielded(&mut t, g, ob(w), &[ob(other), pl(P0), pl(P1)]);
                assert_eq!(deal(&mut t, g, ob(w), 4), 2, "2 prevented");
                assert_eq!(deal(&mut t, g, ob(w), 3), 3, "used up");
            }
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Soldevi Heretic");
            pay(&mut t, P0, "W");
            let w = t.battlefield(P1, "Ancient Brontodon");
            act(&mut t, P0, src, "prevent the next 2", &[ob(w), pl(P1)]).unwrap();
            t.resolve_all();
            next_turn(&mut t);
            let g = p1_source(&mut t);
            assert_eq!(
                deal(&mut t, g, ob(w), 3),
                3,
                "the shield ended with the turn"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_prevent_all_damage_to_or_by() {
    cr!("602.2", "615.1a", "115.1c", "514.2");
    let rows: &[Row] = &[
        ("Kitsune Healer", || {
            // "{T}: Prevent all damage that would be dealt to target legendary creature this
            // turn." All of it, from any source, until the turn ends; a nonlegendary
            // creature and a legendary land are decoys.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Kitsune Healer");
            let isamaru = t.battlefield(P1, "Isamaru, Hound of Konda");
            let konda = t.battlefield(P0, "Konda, Lord of Eiganjo");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let castle = t.battlefield(P0, "Eiganjo Castle");
            act(&mut t, P0, src, "legendary creature", &[ob(isamaru)]).unwrap();
            offers(&t, P0, &[isamaru, konda], &[bears, castle, src]);
            t.resolve_all();
            let g = p1_source(&mut t);
            let h = t.battlefield(P0, "Craw Wurm");
            assert_eq!(deal(&mut t, g, ob(isamaru), 5), 0, "prevented");
            assert_eq!(deal(&mut t, h, ob(isamaru), 5), 0, "all of it");
            assert_eq!(deal(&mut t, g, ob(konda), 1), 1, "only the target");
            next_turn(&mut t);
            assert_eq!(deal(&mut t, g, ob(isamaru), 1), 1, "this turn only");
        }),
        ("Trained Pronghorn", || {
            // "Discard a card: Prevent all damage that would be dealt to this creature this
            // turn." Refused with an empty hand.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Trained Pronghorn");
            let other = t.battlefield(P0, "Craw Wurm");
            t.hand(P1, "Shock");
            assert!(refused(&mut t, P0, src, "discard a card", &[]), "no card");
            t.hand(P0, "Shock");
            run(&mut t, P0, src, "discard a card", &[]);
            assert!(t.in_graveyard(P0, "Shock"), "discarded");
            let g = p1_source(&mut t);
            assert_eq!(deal(&mut t, g, ob(src), 3), 0, "prevented");
            assert_eq!(deal(&mut t, g, ob(src), 3), 0, "all of it");
            assert_eq!(deal(&mut t, g, ob(other), 1), 1, "only to the Pronghorn");
            next_turn(&mut t);
            assert_eq!(
                deal(&mut t, g, ob(src), 1),
                1,
                "dealt: the 1/1 is destroyed"
            );
            assert!(!t.on_battlefield(src), "this turn only");
        }),
        ("Faithful Squire // Kaiso, Memory of Loyalty", || {
            // Kaiso: "Remove a ki counter from Kaiso: Prevent all damage that would be dealt
            // to target creature this turn." Refused with the ki counter on another
            // permanent.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Faithful Squire // Kaiso, Memory of Loyalty");
            assert!(mtg_engine::flip::flip(&mut t.g, src), "flipped");
            t.g.recompute();
            assert_eq!(t.obj_now(src).chars.name, "Kaiso, Memory of Loyalty");
            let other = with_counters(&mut t, P0, "Callow Jushi // Jaraku the Interloper", "ki", 2);
            let w = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, src, "remove a ki counter", &[ob(w)]),
                "the counters are on the other one"
            );
            add_counters(&mut t, src, "ki", 1);
            act(&mut t, P0, src, "remove a ki counter", &[ob(w)]).unwrap();
            offers(&t, P0, &[w, src, other], &[stone]);
            t.resolve_all();
            has_counters(&t, src, &[]);
            has_counters(&t, other, &[("ki", 2)]);
            let g = p1_source(&mut t);
            assert_eq!(deal(&mut t, g, ob(w), 5), 0, "prevented");
            assert_eq!(deal(&mut t, g, ob(w), 5), 0, "all of it");
            assert_eq!(deal(&mut t, g, ob(other), 1), 1, "only the target");
            next_turn(&mut t);
            deal(&mut t, g, ob(w), 2);
            assert!(!t.on_battlefield(w), "this turn only");
        }),
        ("Kry Shield", || {
            // "{2}, {T}: Prevent all damage that would be dealt this turn by target creature
            // you control. That creature gets +0/+X until end of turn, where X is its mana
            // value." Hill Giant (mana value 4, 3/3: X isn't its power or toughness)
            // becomes 3/7 and deals no damage.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Kry Shield");
            pay(&mut t, P0, "2");
            let w = t.battlefield(P0, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, src, "prevent all damage", &[ob(w)]).unwrap();
            offers(&t, P0, &[w, bears], &[theirs, stone]);
            t.resolve_all();
            assert_eq!(t.pt(w), (3, 7), "+0/+4, its mana value");
            assert_eq!(deal(&mut t, w, ob(theirs), 2), 0, "prevented");
            assert_eq!(deal(&mut t, w, pl(P1), 4), 0, "all of it");
            assert_eq!(deal(&mut t, bears, pl(P1), 2), 2, "only the target's");
            assert_eq!(deal(&mut t, theirs, ob(w), 5), 5, "damage to it isn't");
            next_turn(&mut t);
            assert_eq!(t.pt(w), (3, 3), "until end of turn");
            assert_eq!(deal(&mut t, w, pl(P1), 2), 2, "this turn only");
        }),
    ];
    run_rows(rows);
}
