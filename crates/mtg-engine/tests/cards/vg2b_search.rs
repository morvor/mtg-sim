//! verified-gap-2 (chunk B): activated abilities that search a library (CR 701.23): the
//! fetch lands ("a Forest or Island card", nonbasic lands with those types included), the
//! Landscapes and Panoramas ("a basic Swamp, Forest, or Island card ... tapped"), basic
//! land searches, and searches for a kind of card ("a legendary card", "a creature card
//! with mana value X or less", "a card named ~", "any number of God cards", "an Aura card
//! and/or an Equipment card"), onto the battlefield (tapped or not), into a hand (revealed
//! or not), into a graveyard or exile, then shuffling. Each row puts matching cards and
//! decoys into the library and checks which were offered, where the chosen ones went,
//! that the library was shuffled, the reveal where the text says so, and the cost's
//! filter or the activation restriction with a decoy.

use super::vg2b_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Where a search puts the cards found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum To {
    Bf { tapped: bool },
    Hand,
    Yard,
}

/// The candidates of the first "choose entities" decision asked of P0 that offered any of
/// `lib`: the search's choice.
pub fn search_choice(t: &TestGame, lib: &[ObjectId]) -> Vec<Entity> {
    t.asked()
        .into_iter()
        .find_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. }
                if p == P0
                    && lib
                        .iter()
                        .any(|l| candidates.iter().any(|c| same_card(t, c, *l))) =>
            {
                Some(candidates)
            }
            _ => None,
        })
        .expect("a search choice")
}

/// Puts `lib` on top of P0's library (`lib[0]` on top), queues P0's taking the cards at
/// `take` (indices into `lib`), activates `src`'s ability containing `text` with
/// `targets` and resolves it; checks the search offered the cards at `yes` and none of
/// the others of `lib`, that each card taken went to `to` (under P0's control on the
/// battlefield), that the cards not taken stayed in the library, that P0's library was
/// shuffled (and no other), and, if `reveal`, that each taken card was revealed. Returns
/// the cards of `lib`.
#[allow(clippy::too_many_arguments)]
pub fn search(
    t: &mut TestGame,
    src: ObjectId,
    text: &str,
    targets: &[Entity],
    lib: &[&str],
    yes: &[usize],
    take: &[usize],
    to: To,
    reveal: bool,
) -> Vec<ObjectId> {
    let ids = stack(t, P0, lib);
    let taken: Vec<ObjectId> = take.iter().map(|i| ids[*i]).collect();
    choose(t, P0, &taken);
    act(t, P0, src, text, targets).expect("activating");
    t.resolve_all();
    let c = search_choice(t, &ids);
    for (i, id) in ids.iter().enumerate() {
        let offered = c.iter().any(|e| same_card(t, e, *id));
        assert_eq!(
            offered,
            yes.contains(&i),
            "{} offered: {}",
            lib[i],
            yes.contains(&i)
        );
    }
    for (i, id) in ids.iter().enumerate() {
        if take.contains(&i) {
            match to {
                To::Bf { tapped } => {
                    assert!(t.on_battlefield(*id), "{} onto the battlefield", lib[i]);
                    assert_eq!(t.obj_now(*id).tapped, tapped, "{} tapped", lib[i]);
                    assert_eq!(t.obj_now(*id).controller, P0);
                }
                To::Hand => assert!(now_in(t, *id, Zone::Hand(P0)), "{} to hand", lib[i]),
                To::Yard => {
                    assert!(
                        now_in(t, *id, Zone::Graveyard(P0)),
                        "{} to graveyard",
                        lib[i]
                    )
                }
            }
        } else {
            assert!(now_in(t, *id, Zone::Library(P0)), "{} stays", lib[i]);
        }
    }
    assert!(shuffled(t, P0), "shuffled");
    assert!(!shuffled(t, P1), "only P0's library");
    if reveal {
        let log = t.dump_log();
        for i in take {
            assert!(
                log.lines()
                    .any(|l| l.contains("reveals") && l.contains(lib[*i])),
                "{} revealed",
                lib[*i]
            );
        }
    }
    ids
}

/// A fetch land: "{T}, Pay 1 life, Sacrifice ~: Search your library for an `a` or `b`
/// card, put it onto the battlefield, then shuffle." `dual` has both types, `other` is a
/// basic of neither.
fn fetch(card: &str, a: &str, b: &str, dual: &str, other: &str) {
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, card);
    search(
        &mut t,
        s,
        "search",
        &[],
        &[a, b, dual, other, "Wastes", "Grizzly Bears"],
        &[0, 1, 2],
        &[1],
        To::Bf { tapped: false },
        false,
    );
    lives(&t, &[19, 20]);
    assert!(now_in(&t, s, Zone::Graveyard(P0)), "sacrificed");
}

#[test]
fn vg2b_fetch_lands() {
    cr!("602.2", "701.23a", "701.24a", "305.6");
    let rows: &[Row] = &[
        ("Misty Rainforest", || {
            fetch(
                "Misty Rainforest",
                "Forest",
                "Island",
                "Tropical Island",
                "Plains",
            )
        }),
        ("Flooded Strand", || {
            fetch("Flooded Strand", "Plains", "Island", "Tundra", "Swamp")
        }),
        ("Verdant Catacombs", || {
            fetch("Verdant Catacombs", "Swamp", "Forest", "Bayou", "Island")
        }),
        ("Windswept Heath", || {
            fetch(
                "Windswept Heath",
                "Forest",
                "Plains",
                "Savannah",
                "Mountain",
            )
        }),
        ("Scalding Tarn", || {
            fetch(
                "Scalding Tarn",
                "Island",
                "Mountain",
                "Volcanic Island",
                "Forest",
            )
        }),
        ("Bloodstained Mire", || {
            fetch(
                "Bloodstained Mire",
                "Swamp",
                "Mountain",
                "Badlands",
                "Plains",
            )
        }),
        ("Polluted Delta", || {
            fetch(
                "Polluted Delta",
                "Island",
                "Swamp",
                "Underground Sea",
                "Forest",
            )
        }),
        ("Wooded Foothills", || {
            fetch("Wooded Foothills", "Mountain", "Forest", "Taiga", "Island")
        }),
        ("Marsh Flats", || {
            fetch("Marsh Flats", "Plains", "Swamp", "Scrubland", "Forest")
        }),
        ("Prismatic Vista", || {
            // "{T}, Pay 1 life, Sacrifice ~: Search your library for a basic land card, put
            // it onto the battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Prismatic Vista");
            search(
                &mut t,
                s,
                "search",
                &[],
                &[
                    "Mountain",
                    "Snow-Covered Island",
                    "Tropical Island",
                    "Grizzly Bears",
                ],
                &[0, 1],
                &[1],
                To::Bf { tapped: false },
                false,
            );
            lives(&t, &[19, 20]);
        }),
    ];
    run_rows(rows);
}

/// A Landscape or Panorama: "Search your library for a basic `a`, `b`, or `c` card, put
/// it onto the battlefield tapped, then shuffle." `dual` is a nonbasic with one of the
/// types; `x`, `y` the other two basic land types.
fn basic_of(card: &str, cost: &str, [a, b, c]: [&str; 3], dual: &str, [x, y]: [&str; 2]) {
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, card);
    let l = pay(&mut t, P0, cost);
    search(
        &mut t,
        s,
        "search",
        &[],
        &[a, b, c, dual, x, y, "Wastes"],
        &[0, 1, 2],
        &[2],
        To::Bf { tapped: true },
        false,
    );
    assert!(all_tapped(&t, &l));
    assert!(now_in(&t, s, Zone::Graveyard(P0)), "sacrificed");
    lives(&t, &[20, 20]);
}

#[test]
fn vg2b_landscapes_and_panoramas() {
    cr!("602.2", "701.23a", "205.4c");
    let rows: &[Row] = &[
        ("Foreboding Landscape", || {
            basic_of(
                "Foreboding Landscape",
                "",
                ["Swamp", "Forest", "Island"],
                "Bayou",
                ["Plains", "Mountain"],
            )
        }),
        ("Contaminated Landscape", || {
            basic_of(
                "Contaminated Landscape",
                "",
                ["Plains", "Island", "Swamp"],
                "Tundra",
                ["Mountain", "Forest"],
            )
        }),
        ("Bountiful Landscape", || {
            basic_of(
                "Bountiful Landscape",
                "",
                ["Forest", "Island", "Mountain"],
                "Taiga",
                ["Plains", "Swamp"],
            )
        }),
        ("Deceptive Landscape", || {
            basic_of(
                "Deceptive Landscape",
                "",
                ["Plains", "Swamp", "Forest"],
                "Scrubland",
                ["Island", "Mountain"],
            )
        }),
        ("Sheltering Landscape", || {
            basic_of(
                "Sheltering Landscape",
                "",
                ["Mountain", "Forest", "Plains"],
                "Plateau",
                ["Island", "Swamp"],
            )
        }),
        ("Shattered Landscape", || {
            basic_of(
                "Shattered Landscape",
                "",
                ["Mountain", "Plains", "Swamp"],
                "Badlands",
                ["Island", "Forest"],
            )
        }),
        ("Twisted Landscape", || {
            basic_of(
                "Twisted Landscape",
                "",
                ["Swamp", "Mountain", "Forest"],
                "Bayou",
                ["Plains", "Island"],
            )
        }),
        ("Tranquil Landscape", || {
            basic_of(
                "Tranquil Landscape",
                "",
                ["Forest", "Plains", "Island"],
                "Savannah",
                ["Swamp", "Mountain"],
            )
        }),
        ("Seething Landscape", || {
            basic_of(
                "Seething Landscape",
                "",
                ["Island", "Swamp", "Mountain"],
                "Underground Sea",
                ["Plains", "Forest"],
            )
        }),
        ("Perilous Landscape", || {
            basic_of(
                "Perilous Landscape",
                "",
                ["Island", "Mountain", "Plains"],
                "Volcanic Island",
                ["Swamp", "Forest"],
            )
        }),
        ("Jund Panorama", || {
            basic_of(
                "Jund Panorama",
                "1",
                ["Swamp", "Mountain", "Forest"],
                "Taiga",
                ["Plains", "Island"],
            )
        }),
        ("Esper Panorama", || {
            basic_of(
                "Esper Panorama",
                "1",
                ["Plains", "Island", "Swamp"],
                "Scrubland",
                ["Mountain", "Forest"],
            )
        }),
        ("Naya Panorama", || {
            basic_of(
                "Naya Panorama",
                "1",
                ["Mountain", "Forest", "Plains"],
                "Savannah",
                ["Island", "Swamp"],
            )
        }),
        ("Grixis Panorama", || {
            basic_of(
                "Grixis Panorama",
                "1",
                ["Island", "Swamp", "Mountain"],
                "Volcanic Island",
                ["Plains", "Forest"],
            )
        }),
        ("Bant Panorama", || {
            basic_of(
                "Bant Panorama",
                "1",
                ["Forest", "Plains", "Island"],
                "Tropical Island",
                ["Swamp", "Mountain"],
            )
        }),
    ];
    run_rows(rows);
}

/// The library for a basic land search: two basics, a nonbasic and a nonland card.
const BASICS: [&str; 4] = [
    "Forest",
    "Snow-Covered Island",
    "Tropical Island",
    "Grizzly Bears",
];

#[test]
fn vg2b_basic_land_searches() {
    cr!("602.2", "701.23a", "205.4c", "702.142a");
    let rows: &[Row] = &[
        ("Frontier Guide", || {
            // "{3}{G}, {T}: Search your library for a basic land card, put it onto the
            // battlefield tapped, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Frontier Guide");
            pay(&mut t, P0, "3G");
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[0],
                To::Bf { tapped: true },
                false,
            );
            assert!(t.obj_now(s).tapped);
        }),
        ("Silverglade Pathfinder", || {
            // "{1}{G}, {T}, Discard a card: Search your library for a basic land card, put
            // that card onto the battlefield tapped, then shuffle."
            ruling!(
                "Silverglade Pathfinder",
                "you don’t have to find the card if you don’t want to"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Silverglade Pathfinder");
            pay(&mut t, P0, "1G");
            assert!(refused(&mut t, P0, s, "search", &[]), "no card to discard");
            let c = t.hand(P0, "Shock");
            choose(&mut t, P0, &[c]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[0],
                To::Bf { tapped: true },
                false,
            );
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            // Finding nothing: nothing moves, still shuffled.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Silverglade Pathfinder");
            pay(&mut t, P0, "1G");
            let c = t.hand(P0, "Shock");
            choose(&mut t, P0, &[c]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[],
                To::Bf { tapped: true },
                false,
            );
        }),
        ("Greater Tanuki", || {
            // "{2}{G}, Discard ~: Search your library for a basic land card, put it onto
            // the battlefield tapped, then shuffle."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2G");
            let s = t.hand(P0, "Greater Tanuki");
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[1],
                To::Bf { tapped: true },
                false,
            );
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
        }),
        ("Neverwinter Dryad", || {
            // "{2}, Sacrifice ~: Search your library for a basic Forest card, put it onto
            // the battlefield tapped, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Neverwinter Dryad");
            pay(&mut t, P0, "2");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Forest", "Snow-Covered Forest", "Tropical Island", "Island"],
                &[0, 1],
                &[1],
                To::Bf { tapped: true },
                false,
            );
        }),
        ("Hithlain Rope", || {
            // "{1}, {T}: Search your library for a basic land card, put it onto the
            // battlefield tapped, then shuffle. The player to your right gains control of
            // ~."
            ruling!(
                "Hithlain Rope",
                "In a two-player game, the other player is the player to your right."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hithlain Rope");
            pay(&mut t, P0, "1");
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[0],
                To::Bf { tapped: true },
                false,
            );
            assert_eq!(t.obj_now(s).controller, P1);
        }),
        ("Renegade Map", || {
            // "{T}, Sacrifice ~: Search your library for a basic land card, reveal it, put
            // it into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Renegade Map");
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[1],
                To::Hand,
                true,
            );
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "sacrificed");
        }),
        ("Journeyer's Kite", || {
            // "{3}, {T}: Search your library for a basic land card, reveal it, put it into
            // your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Journeyer's Kite");
            pay(&mut t, P0, "3");
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[0],
                To::Hand,
                true,
            );
        }),
        ("Greenseeker", || {
            // "{G}, {T}, Discard a card: Search your library for a basic land card, reveal
            // it, put it into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Greenseeker");
            pay(&mut t, P0, "G");
            let c = t.hand(P0, "Shock");
            choose(&mut t, P0, &[c]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[0],
                To::Hand,
                true,
            );
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
        }),
        ("Horizon Seeker", || {
            // "Boast — {1}{G}: Search your library for a basic land card, reveal it, put it
            // into your hand, then shuffle. (Activate only if this creature attacked this
            // turn and only once each turn.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Horizon Seeker");
            pay(&mut t, P0, "1G1G");
            assert!(refused(&mut t, P0, s, "search", &[]), "not attacked");
            attacking(&mut t, &[s]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[0],
                To::Hand,
                true,
            );
            assert!(refused(&mut t, P0, s, "search", &[]), "once each turn");
        }),
        ("Sunblade Samurai", || {
            // "Channel — {2}, Discard ~: Search your library for a basic Plains card,
            // reveal it, put it into your hand, then shuffle. You gain 2 life."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2");
            let s = t.hand(P0, "Sunblade Samurai");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Plains", "Snow-Covered Plains", "Savannah", "Island"],
                &[0, 1],
                &[0],
                To::Hand,
                true,
            );
            lives(&t, &[22, 20]);
        }),
        ("Spinewoods Armadillo", || {
            // "{1}{G}, Discard ~: Search your library for a basic land card or a Desert
            // card, reveal it, put it into your hand, then shuffle. You gain 3 life."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "1G");
            let s = t.hand(P0, "Spinewoods Armadillo");
            search(
                &mut t,
                s,
                "search",
                &[],
                &[
                    "Forest",
                    "Painted Bluffs",
                    "Tropical Island",
                    "Grizzly Bears",
                ],
                &[0, 1],
                &[1],
                To::Hand,
                true,
            );
            lives(&t, &[23, 20]);
        }),
        ("Khalni Heart Expedition", || {
            // "Remove three quest counters from ~ and sacrifice it: Search your library for
            // up to two basic land cards, put them onto the battlefield tapped, then
            // shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Khalni Heart Expedition");
            add_counters(&mut t, s, "quest", 2);
            assert!(refused(&mut t, P0, s, "search", &[]), "two quest counters");
            add_counters(&mut t, s, "quest", 1);
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[0, 1],
                To::Bf { tapped: true },
                false,
            );
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
        }),
        ("Point the Way", || {
            // "{3}{G}, Sacrifice ~: Search your library for up to X basic land cards, where
            // X is your speed. Put those cards onto the battlefield tapped, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Point the Way");
            pay(&mut t, P0, "3G");
            t.g.players[0].speed = Some(2);
            t.g.players[1].speed = Some(4);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Forest", "Island", "Plains", "Tropical Island"],
                &[0, 1, 2],
                &[0, 2],
                To::Bf { tapped: true },
                false,
            );
            let max = t
                .asked()
                .into_iter()
                .find_map(|(_, d)| match d {
                    Decision::ChooseEntities {
                        max, candidates, ..
                    } if candidates.len() > 2 => Some(max),
                    _ => None,
                })
                .expect("the search");
            assert_eq!(max, 2, "up to X = speed 2");
        }),
        ("Dreamscape Artist", || {
            // "{2}{U}, {T}, Discard a card, Sacrifice a land: Search your library for up to
            // two basic land cards, put them onto the battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dreamscape Artist");
            pay(&mut t, P0, "2U");
            let c = t.hand(P0, "Shock");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Forest");
            let land = t.battlefield(P0, "Forest");
            choose(&mut t, P0, &[c]);
            choose(&mut t, P0, &[land]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[0, 1],
                To::Bf { tapped: false },
                false,
            );
            chose_among(&t, land, &[land], &[stone, theirs]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
        }),
        ("Troop of Ponies", || {
            // "{2}, {T}, Sacrifice ~: Search your library for up to two basic land cards,
            // reveal them, put one onto the battlefield tapped and the other into your
            // hand, then shuffle."
            ruling!(
                "Troop of Ponies",
                "If you choose to find only one basic land card, you put it onto the battlefield tapped."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Troop of Ponies");
            pay(&mut t, P0, "2");
            let ids = stack(&mut t, P0, &BASICS);
            choose(&mut t, P0, &[ids[0], ids[1]]);
            choose(&mut t, P0, &[ids[1]]);
            act(&mut t, P0, s, "search", &[]).expect("activating");
            t.resolve_all();
            let c = search_choice(&t, &ids);
            assert!(c.iter().any(|e| same_card(&t, e, ids[0])));
            assert!(!c
                .iter()
                .any(|e| same_card(&t, e, ids[2]) || same_card(&t, e, ids[3])));
            assert!(t.on_battlefield(ids[1]) && t.obj_now(ids[1]).tapped);
            assert!(now_in(&t, ids[0], Zone::Hand(P0)));
            assert!(revealed(&t, "Forest") && revealed(&t, "Snow-Covered Island"));
            assert!(shuffled(&t, P0));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Troop of Ponies");
            pay(&mut t, P0, "2");
            search(
                &mut t,
                s,
                "search",
                &[],
                &BASICS,
                &[0, 1],
                &[1],
                To::Bf { tapped: true },
                true,
            );
        }),
        ("Navigation Orb", || {
            // "{2}, {T}, Sacrifice ~: Search your library for up to two basic land cards
            // and/or Gate cards, reveal those cards, put one onto the battlefield tapped and
            // the other into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Navigation Orb");
            pay(&mut t, P0, "2");
            let ids = stack(
                &mut t,
                P0,
                &[
                    "Forest",
                    "Rakdos Guildgate",
                    "Tropical Island",
                    "Grizzly Bears",
                ],
            );
            choose(&mut t, P0, &[ids[0], ids[1]]);
            choose(&mut t, P0, &[ids[1]]);
            act(&mut t, P0, s, "search", &[]).expect("activating");
            t.resolve_all();
            let c = search_choice(&t, &ids);
            assert!(c.iter().any(|e| same_card(&t, e, ids[0])));
            assert!(c.iter().any(|e| same_card(&t, e, ids[1])));
            assert!(!c
                .iter()
                .any(|e| same_card(&t, e, ids[2]) || same_card(&t, e, ids[3])));
            assert!(t.on_battlefield(ids[1]) && t.obj_now(ids[1]).tapped);
            assert!(now_in(&t, ids[0], Zone::Hand(P0)));
            assert!(revealed(&t, "Forest") && revealed(&t, "Rakdos Guildgate"));
            assert!(shuffled(&t, P0));
        }),
        ("Korlash, Heir to Blackblade", || {
            // "Grandeur — Discard another card named Korlash, Heir to Blackblade: Search
            // your library for up to two Swamp cards, put them onto the battlefield tapped,
            // then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Korlash, Heir to Blackblade");
            let other = t.hand(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "search", &[]), "no other Korlash");
            let k = t.hand(P0, "Korlash, Heir to Blackblade");
            choose(&mut t, P0, &[k]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Swamp", "Bayou", "Island", "Snow-Covered Swamp"],
                &[0, 1, 3],
                &[0, 1],
                To::Bf { tapped: true },
                false,
            );
            chose_among(&t, k, &[k], &[other]);
        }),
    ];
    run_rows(rows);
}
