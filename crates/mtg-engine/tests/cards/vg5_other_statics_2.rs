//! verified-gap-5: static abilities of mixed kinds, part 2: level symbols, power and toughness
//! defined by a count, "Sliver spells can't be countered", an opponent's lands entering
//! tapped, a casting restriction, and the Conspiracy cards that work during a draft.

#![allow(dead_code)]

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_other_spells::*;
use super::vg5_other_statics::has_act;
use mtg_engine::card::{card, CardDef};
use mtg_engine::draft::{Draft, DraftError, DraftOption, DraftStyle};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::sync::Arc;

/// P0 pays `cost` (with new lands) to level up `c`.
fn level_up(t: &mut TestGame, c: ObjectId, cost: &str) {
    let lands = mana(t, P0, cost);
    act(t, P0, c, "level up", &[]).expect("level up");
    assert!(lands.iter().all(|l| tapped(t, *l)), "the level up cost");
    t.resolve_all();
}

#[test]
fn vg5_level_symbols() {
    cr!("711.2a", "711.2b", "711.4", "711.5", "702.87a");
    cases(&[
        // "Level up {3} / LEVEL 1-3 4/2 / LEVEL 4+ 7/3 {B}: Regenerate this creature."
        ("Null Champion", |t, n| {
            cr!("701.19a");
            ruling!(
                "Null Champion",
                "If a leveler gets level counters due to some other effect (such as Clockspinning) or loses level counters for some reason"
            );
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pt(t, c), (1, 1));
            for (level, size) in [(1, (4, 2)), (2, (4, 2)), (3, (4, 2)), (4, (7, 3))] {
                assert!(!has_act(t, c, "Regenerate"), "level {}", level - 1);
                level_up(t, c, "CCC");
                assert_eq!(t.counters(c, "level"), level);
                assert_eq!(pt(t, c), size, "level {level}");
            }
            assert_eq!(pt(t, bears), (2, 2), "only the Champion");
            assert!(!has_act(t, bears, "Regenerate"));
            assert!(act(t, P0, c, "Regenerate", &[]).is_err(), "{{B}}");
            mana(t, P0, "B");
            act(t, P0, c, "Regenerate", &[]).expect("level 4");
            t.resolve_all();
            kill(t, c);
            assert!(t.on_battlefield(c) && tapped(t, c), "regenerated");
            level_up(t, c, "CCC");
            assert_eq!(pt(t, c), (7, 3), "level 5");
            assert!(has_act(t, c, "Regenerate"));
            t.g.remove_counters(obj(c), "level", 2);
            assert_eq!(pt(t, c), (4, 2), "level 3 again");
            assert!(!has_act(t, c, "Regenerate") && has_act(t, c, "level up"));
        }),
        // "Level up {1}{G} / LEVEL 1-4 1/2 {T}: Add {G}{G}. / LEVEL 5+ 1/4 Elves you control
        // have "{T}: Add {G}{G}.""
        ("Joraga Treespeaker", |t, n| {
            cr!("605.3b");
            ruling!(
                "Joraga Treespeaker",
                "If Joraga Treespeaker is level 5 or greater, it grants the mana ability to each Elf you control, including itself."
            );
            let c = t.battlefield(P0, n);
            let elf = t.battlefield(P0, "Elvish Warrior");
            let theirs = t.battlefield(P1, "Elvish Warrior");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let gg = "Add {G}{G}";
            assert_eq!(pt(t, c), (1, 1));
            assert!(!has_act(t, c, gg), "level 0");
            for _ in 1..=4 {
                level_up(t, c, "GC");
                assert_eq!(pt(t, c), (1, 2));
                assert!(has_act(t, c, gg));
                assert!(!has_act(t, elf, gg), "only the Treespeaker");
            }
            act(t, P0, c, gg, &[]).expect("level 4");
            assert!(tapped(t, c));
            assert_eq!(pool(t, P0, ManaType::G), 2);
            t.g.players[0].mana_pool = Default::default();
            level_up(t, c, "GC");
            assert_eq!(pt(t, c), (1, 4), "level 5");
            assert!([c, elf].iter().all(|x| has_act(t, *x, gg)));
            let is = |a: &&ability::Ability| {
                matches!(a.kind, ability::AbilityKind::Activated(_)) && a.text.contains(gg)
            };
            let has = t.obj_now(c).chars.abilities.iter().filter(is).count();
            assert_eq!(has, 1, "not the one of levels 1 to 4 too");
            assert!([theirs, bears].iter().all(|x| !has_act(t, *x, gg)));
            act(t, P0, elf, gg, &[]).expect("an Elf");
            assert_eq!(pool(t, P0, ManaType::G), 2);
        }),
    ]);
}

/// Puts `cards` on the battlefield, in the graveyard or in the hand ("b", "g", "h") of the
/// players named.
fn put(t: &mut TestGame, cards: &[(PlayerId, &str, &str)]) {
    for (p, zone, c) in cards {
        match *zone {
            "b" => t.battlefield(*p, c),
            "g" => t.graveyard(*p, c),
            _ => t.hand(*p, c),
        };
    }
}

/// `n`, on the battlefield and in P0's hand, has the size `first` alone and the size `size` with
/// `counted` (and then `decoys`, which change nothing) added, in a game of three; another creature
/// of P0's keeps its own.
fn defined(
    n: &str,
    first: [(i32, i32); 2],
    counted: &[(PlayerId, &str, &str)],
    decoys: &[(PlayerId, &str, &str)],
    size: [(i32, i32); 2],
) {
    let mut t = TestGame::new(3);
    let held = t.hand(P0, n);
    let c = t.battlefield(P0, n);
    // (Mana value 0, colorless: not counted by any of them.)
    let other = t.battlefield(P0, "Ornithopter");
    let sizes = |t: &mut TestGame| {
        assert_eq!(pt(t, other), (0, 2), "only {n}");
        [pt(t, c), pt(t, held)]
    };
    assert_eq!(sizes(&mut t), first, "{n} alone");
    put(&mut t, counted);
    assert_eq!(sizes(&mut t), size, "{n}, counted");
    put(&mut t, decoys);
    assert_eq!(sizes(&mut t), size, "{n}, with the decoys");
}

#[test]
fn vg5_characteristic_defining_counts() {
    // It functions in every zone: a card in hand has the size too.
    cr!("604.3", "113.6a", "208.2a");
    cases(&[
        // "Kraven's power is equal to the greatest mana value among permanents you control."
        ("Kraven, Proud Predator", |t, n| {
            cr!("202.3e");
            ruling!(
                "Kraven, Proud Predator",
                "If a permanent on the battlefield has {X} in its mana cost, X is 0"
            );
            defined(
                n,
                [(3, 4); 2],
                &[
                    (P0, "b", "Mind Stone"),
                    (P0, "b", "Shivan Dragon"),
                    (P0, "b", "Hill Giant"),
                ],
                &[
                    (P1, "b", "Darksteel Colossus"),
                    (P0, "h", "Darksteel Colossus"),
                    (P0, "g", "Craw Wurm"),
                ],
                [(6, 4); 2],
            );
            // A noncreature permanent; none at all; X is 0.
            let held = t.hand(P0, n);
            assert_eq!(pt(t, held), (0, 4), "no permanents");
            cast_x(t, "Stonecoil Serpent", 5, &[]);
            assert_eq!(count_named(t, P0, "Stonecoil Serpent"), 1);
            assert_eq!(pt(t, held), (0, 4), "X is 0");
            t.battlefield(P0, "Propaganda");
            assert_eq!(pt(t, held), (3, 4), "an enchantment");
        }),
        // "Lhurgoyf's power is equal to the number of creature cards in all graveyards and its
        // toughness is equal to that number plus 1."
        ("Lhurgoyf", |t, n| {
            defined(
                n,
                [(0, 1); 2],
                &[
                    (P0, "g", "Hill Giant"),
                    (P1, "g", "Hill Giant"),
                    (P1, "g", "Memnite"),
                    (P2, "g", "Hill Giant"),
                ],
                &[
                    (P0, "g", "Forest"),
                    (P1, "g", "Shock"),
                    (P2, "g", "Bonesplitter"),
                    (P1, "b", "Hill Giant"),
                    (P1, "h", "Hill Giant"),
                ],
                [(4, 5); 2],
            );
            // In a graveyard it counts itself.
            let c = t.graveyard(P0, n);
            assert_eq!(pt(t, c), (1, 2));
        }),
        // "Nightstalker Engine's power is equal to the number of creature cards in your
        // graveyard."
        ("Nightstalker Engine", |_, n| {
            defined(
                n,
                [(0, 3); 2],
                &[(P0, "g", "Hill Giant"), (P0, "g", "Memnite")],
                &[
                    (P0, "g", "Forest"),
                    (P0, "g", "Shock"),
                    (P1, "g", "Hill Giant"),
                    (P0, "b", "Hill Giant"),
                ],
                [(2, 3); 2],
            );
        }),
        // "Coiling Woodworm's power is equal to the number of Forests on the battlefield."
        ("Coiling Woodworm", |_, n| {
            defined(
                n,
                [(0, 1); 2],
                &[
                    (P0, "b", "Forest"),
                    (P1, "b", "Bayou"),
                    (P2, "b", "Snow-Covered Forest"),
                ],
                &[
                    (P0, "b", "Tundra"),
                    (P0, "g", "Forest"),
                    (P0, "h", "Forest"),
                    (P1, "b", "Llanowar Elves"),
                ],
                [(3, 1); 2],
            );
        }),
        // "Wilderness Elemental's power is equal to the number of nonbasic lands your opponents
        // control."
        ("Wilderness Elemental", |_, n| {
            cr!("205.4c");
            defined(
                n,
                [(0, 3); 2],
                &[
                    (P1, "b", "Wasteland"),
                    (P1, "b", "Bayou"),
                    (P2, "b", "Wasteland"),
                    (P2, "b", "Treetop Village"),
                ],
                &[
                    (P1, "b", "Forest"),
                    (P2, "b", "Snow-Covered Forest"),
                    (P1, "b", "Bonesplitter"),
                    (P0, "b", "Wasteland"),
                    (P1, "g", "Wasteland"),
                ],
                [(4, 3); 2],
            );
        }),
        // "An-Havva Constable's toughness is equal to 1 plus the number of green creatures on
        // the battlefield."
        ("An-Havva Constable", |_, n| {
            // Itself, a green creature on the battlefield, is the one counted at first.
            defined(
                n,
                [(2, 2); 2],
                &[
                    (P0, "b", "Grizzly Bears"),
                    (P1, "b", "Llanowar Elves"),
                    (P2, "b", "Kraven, Proud Predator"),
                ],
                &[
                    (P0, "b", "Hill Giant"),
                    (P1, "b", "Rancor"),
                    (P1, "b", "Memnite"),
                    (P0, "g", "Grizzly Bears"),
                ],
                [(2, 5); 2],
            );
        }),
        // "Defender; reach / Traproot Kami's toughness is equal to the number of Forests on the
        // battlefield."
        ("Traproot Kami", |t, n| {
            cr!("704.5f");
            defined(
                n,
                [(0, 0); 2],
                &[(P0, "b", "Forest"), (P1, "b", "Forest"), (P2, "b", "Bayou")],
                &[
                    (P1, "b", "Tundra"),
                    (P0, "g", "Forest"),
                    (P1, "b", "Llanowar Elves"),
                ],
                [(0, 3); 2],
            );
            // The last Forest gone, it dies.
            let f = t.battlefield(P1, "Forest");
            let c = t.battlefield(P0, n);
            t.settle();
            assert!(t.on_battlefield(c));
            t.g.move_object(f, Zone::Exile, MoveCause::Effect, None);
            t.settle();
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        }),
    ]);
}

#[test]
fn vg5_rules_for_spells_and_lands() {
    cr!("604.2");
    cases(&[
        // "This spell can't be countered. / Sliver spells can't be countered."
        ("Root Sliver", |t, n| {
            cr!("101.2", "701.6a", "702.73a");
            ruling!(
                "Root Sliver",
                "The first ability applies when this card is not on the battlefield."
            );
            ruling!(
                "Root Sliver",
                "The second ability applies when this card is on the battlefield."
            );
            // Whether P1's Counterspell counters the spell `s` of `p`.
            let meets = |t: &mut TestGame, p: PlayerId, s: &str| {
                t.set_step(p, Step::PrecombatMain);
                let id = on_stack(t, p, s, &[]);
                on_stack(t, P1, "Counterspell", &[obj(id)]);
                t.resolve_all();
                countered(t, id)
            };
            t.hand(P0, n);
            assert!(
                meets(t, P0, "Metallic Sliver"),
                "Root Sliver isn't on the battlefield"
            );
            let root = t.battlefield(P0, n);
            assert!(!meets(t, P0, "Metallic Sliver"));
            assert!(!meets(t, P1, "Predatory Sliver"), "anyone's");
            assert!(!meets(t, P0, "Woodland Changeling"), "every creature type");
            assert!(meets(t, P0, "Grizzly Bears"), "not a Sliver");
            assert!(meets(t, P1, "Raise the Alarm"));
            t.g.move_object(root, Zone::Exile, MoveCause::Effect, None);
            assert!(meets(t, P0, "Metallic Sliver"), "Root Sliver is gone");
            assert!(!meets(t, P0, n), "its own first ability");
        }),
        // "Snow lands your opponents control enter tapped."
        (
            "Reidane, God of the Worthy // Valkmira, Protector's Shield",
            |t, n| {
                cr!("614.1d", "205.4g");
                *t = TestGame::new(3);
                let forest = "Snow-Covered Forest";
                let enters = |t: &mut TestGame, p: PlayerId, c: &str| {
                    let id = t.enter(p, c);
                    tapped(t, id)
                };
                assert!(!enters(t, P1, forest), "before");
                let reidane = t.battlefield(P0, n);
                assert!(enters(t, P1, forest));
                assert!(enters(t, P2, "Scrying Sheets"), "each opponent's, nonbasic");
                assert!(!enters(t, P1, "Forest"), "not snow");
                assert!(
                    !enters(t, P1, "Icehide Golem"),
                    "a snow permanent, not a land"
                );
                assert!(!enters(t, P0, forest), "P0's own");
                // Played, too.
                t.set_step(P1, Step::PrecombatMain);
                let l = t.hand(P1, forest);
                t.play_land(P1, l).unwrap();
                assert!(tapped(t, l));
                t.g.move_object(reidane, Zone::Exile, MoveCause::Effect, None);
                assert!(!enters(t, P1, forest), "after it's gone");
            },
        ),
        // "Threshold — You can't cast this spell unless there are seven or more cards in your
        // graveyard. / Menace / {B}, Discard this card: Target creature gets -3/-1 until end of
        // turn."
        ("Proft, Sinister Mastermind", |t, n| {
            cr!("601.3", "113.6e", "207.2c");
            for _ in 0..6 {
                t.graveyard(P0, "Forest");
            }
            for _ in 0..8 {
                t.graveyard(P1, "Forest");
            }
            let c = pay(t, P0, n);
            assert_eq!(ways(t, P0, c), vec![], "six cards of P0's");
            assert!(t.cast(P0, c).try_go().is_err());
            assert_eq!(t.zone(c), Zone::Hand(P0));
            // P0 can cast another spell for as much, and discard Proft for its ability.
            let other = t.hand(P0, "Phyrexian Rager");
            assert_eq!(ways(t, P0, other), [CastMethod::Normal]);
            let second = t.hand(P0, n);
            let giant = t.battlefield(P1, "Siege Mastodon");
            let axe = t.battlefield(P1, "Bonesplitter");
            act(t, P0, second, "gets -3/-1", &[obj(giant)]).expect("{B}, discard");
            offers(t, &[obj(giant)], &[obj(axe)]);
            t.resolve_all();
            assert_eq!(pt(t, giant), (0, 4));
            // The discarded Proft is the seventh card.
            assert_eq!(t.graveyard_size(P0), 7);
            t.battlefield(P0, "Swamp");
            assert_eq!(ways(t, P0, c), [CastMethod::Normal]);
            t.cast(P0, c).go();
            t.resolve_all();
            assert!(t.on_battlefield(c));
            assert_eq!(pt(t, c), (5, 5));
        }),
    ]);
}

fn pack(names: &[&str]) -> Vec<Arc<CardDef>> {
    names.iter().map(|n| card(n)).collect()
}

/// A Conspiracy draft of three players, who open the packs `a`, `b` and `c`; packs go to the
/// left: from P0 to P1 to P2 to P0.
fn draft(a: &[&str], b: &[&str], c: &[&str]) -> Draft {
    let packs = [a, b, c].map(|p| vec![pack(p)]).to_vec();
    Draft::new(packs, DraftStyle::Conspiracy, 1)
}

/// The names in the pack in front of `p`.
fn front(d: &Draft, p: PlayerId) -> Vec<String> {
    d.pack(p).iter().map(|c| c.name.to_string()).collect()
}

/// The names of the cards `p` has drafted.
fn drafted(d: &Draft, p: PlayerId) -> Vec<String> {
    d.pool(p).iter().map(|c| c.name.to_string()).collect()
}

/// `p` drafts the card named `n`.
fn take(d: &mut Draft, p: PlayerId, n: &str) {
    let k = d
        .pack(p)
        .iter()
        .position(|c| c.name == n)
        .expect("in the pack");
    d.pick(p, &[k]).unwrap();
}

/// "Draft an additional card" with the face-up card `with`: the card named `n`.
fn additional(d: &Draft, p: PlayerId, with: &str, n: &str) -> DraftOption {
    let extra = d
        .pack(p)
        .iter()
        .position(|c| c.name == n)
        .expect("in the pack");
    DraftOption::Additional {
        with: with.into(),
        extra,
    }
}

/// In the game after the draft, the card is a creature of the size `size` and its draft ability
/// does nothing.
fn plays(d: Draft, n: &str, size: (i32, i32)) {
    let (pools, info) = d.finish();
    assert!(pools[0].iter().any(|c| c.name == n), "in P0's card pool");
    let mut t = TestGame::new(3);
    t.g.start.draft = info;
    let c = t.battlefield(P0, n);
    assert_eq!(pt(&mut t, c), size);
    t.settle();
    assert!(t.g.stack.is_empty() && t.on_battlefield(c));
}

#[test]
fn vg5_draft_an_additional_card() {
    cr!("905.1a", "905.1b", "905.2", "905.2c");
    cases(&[
        // "Draft this card face up. / As you draft a card, you may draft an additional card from
        // that booster pack. If you do, put this card into that booster pack."
        ("Cogwork Librarian", |_, n| {
            ruling!(
                "Cogwork Librarian",
                "in exchange for putting Cogwork Librarian back into that booster pack"
            );
            ruling!(
                "Cogwork Librarian",
                "you can draft three cards from one booster pack and put two Cogwork Librarians into that booster pack"
            );
            let start = || {
                draft(
                    &[n, "Opt", "Shock", "Forest"],
                    &["Memnite", "Hill Giant", "Craw Wurm", "Bonesplitter"],
                    &[n, "Island", "Swamp", "Plains"],
                )
            };
            let mut d = start();
            // It must have been drafted already.
            let opt = additional(&d, P0, n, "Shock");
            assert_eq!(
                d.pick_with(P0, &[1], Some(opt)),
                Err(DraftError::InvalidOption)
            );
            take(&mut d, P0, n);
            assert!(d.can_see(P1, n) && d.can_see(P2, n), "face up");
            take(&mut d, P1, "Memnite");
            take(&mut d, P2, "Island");
            // Two cards from P2's pack, one of them another Librarian; the first goes in.
            assert_eq!(front(&d, P0), [n, "Swamp", "Plains"]);
            let opt = additional(&d, P0, n, "Plains");
            d.pick_with(P0, &[1], Some(opt)).unwrap();
            assert_eq!(drafted(&d, P0), ["Swamp", "Plains"]);
            take(&mut d, P1, "Opt");
            take(&mut d, P2, "Hill Giant");
            assert_eq!(front(&d, P1), [n, n], "it's passed with the pack");
            // Two Librarians at once: three cards, and both go into the pack.
            let mut d = start();
            take(&mut d, P0, n);
            take(&mut d, P1, "Memnite");
            take(&mut d, P2, "Island");
            take(&mut d, P0, n);
            take(&mut d, P1, "Opt");
            take(&mut d, P2, "Hill Giant");
            assert_eq!(front(&d, P0), ["Craw Wurm", "Bonesplitter"]);
            let one = additional(&d, P0, n, "Bonesplitter");
            let again = d
                .clone()
                .pick_with_options(P0, &[0], vec![one.clone(), one.clone()]);
            assert_eq!(again, Err(DraftError::InvalidOption), "one card twice");
            // "May": without the option, one card is drafted and the Librarian is kept.
            let mut declined = d.clone();
            take(&mut declined, P0, "Craw Wurm");
            assert_eq!(drafted(&declined, P0), [n, n, "Craw Wurm"]);
            plays(declined, n, (3, 3));
            d.pick_with(P0, &[0], Some(one)).unwrap();
            assert_eq!(drafted(&d, P0), [n, "Craw Wurm", "Bonesplitter"]);
            let mut d = draft(
                &[n, "Opt", "Shock", "Forest", "Duress"],
                &[
                    "Memnite",
                    "Hill Giant",
                    "Craw Wurm",
                    "Bonesplitter",
                    "Air Elemental",
                ],
                &[n, "Island", "Swamp", "Plains", "Mountain"],
            );
            for (a, b, c) in [(n, "Memnite", "Island"), (n, "Opt", "Hill Giant")] {
                take(&mut d, P0, a);
                take(&mut d, P1, b);
                take(&mut d, P2, c);
            }
            let both = ["Bonesplitter", "Air Elemental"].map(|c| additional(&d, P0, n, c));
            d.pick_with_options(P0, &[0], both.to_vec()).unwrap();
            assert_eq!(
                drafted(&d, P0),
                ["Craw Wurm", "Bonesplitter", "Air Elemental"]
            );
            take(&mut d, P1, "Swamp");
            take(&mut d, P2, "Shock");
            assert_eq!(front(&d, P1), [n, n]);
        }),
        // "Draft this card face up. / As you draft a card, you may draft an additional card from
        // that booster pack. If you do, turn this card face down, then pass the next booster
        // pack without drafting a card from it."
        ("Leovold's Operative", |_, n| {
            ruling!(
                "Leovold's Operative",
                "for each Leovold's Operative you turn face down, you will skip drafting a card from an additional future booster pack"
            );
            let start = || {
                let mut d = draft(
                    &[n, "Opt", "Shock", "Forest", "Duress", "Divination"],
                    &[
                        "Memnite",
                        "Hill Giant",
                        "Craw Wurm",
                        "Bonesplitter",
                        "Sol Ring",
                        "Ornithopter",
                    ],
                    &[n, "Island", "Swamp", "Plains", "Mountain", "Wastes"],
                );
                take(&mut d, P0, n);
                take(&mut d, P1, "Memnite");
                take(&mut d, P2, "Island");
                d
            };
            let mut d = start();
            assert!(d.drafted(P0)[0].face_up && d.can_see(P1, n));
            let opt = additional(&d, P0, n, "Plains");
            d.pick_with(P0, &[1], Some(opt)).unwrap();
            assert_eq!(drafted(&d, P0), [n, "Swamp", "Plains"], "it's kept");
            assert!(!d.drafted(P0)[0].face_up, "turned face down");
            assert!(!d.can_see(P2, n), "face down, and P2 has no pack with one");
            take(&mut d, P1, "Opt");
            take(&mut d, P2, "Hill Giant");
            // The next pack: P0 sees it, but passes it whole.
            let next = front(&d, P0);
            assert_eq!(
                next,
                ["Craw Wurm", "Bonesplitter", "Sol Ring", "Ornithopter"]
            );
            assert_eq!(d.pick(P0, &[0]), Err(DraftError::InvalidPick));
            d.pick(P0, &[]).unwrap();
            take(&mut d, P1, "Mountain");
            take(&mut d, P2, "Shock");
            assert_eq!(front(&d, P1), next);
            assert_eq!(drafted(&d, P0).len(), 3);
            // Then P0 drafts as usual, and has no face-up card to use.
            let opt = additional(&d, P0, n, "Duress");
            assert_eq!(
                d.pick_with(P0, &[0], Some(opt)),
                Err(DraftError::InvalidOption)
            );
            assert_eq!(
                d.pick(P0, &[]),
                Err(DraftError::InvalidPick),
                "a pick is due"
            );
            take(&mut d, P0, "Forest");
            assert_eq!(drafted(&d, P0), [n, "Swamp", "Plains", "Forest"]);
            plays(d, n, (3, 2));
            // Two Operatives used on one pack: two packs passed.
            let mut d = start();
            take(&mut d, P0, n);
            take(&mut d, P1, "Opt");
            take(&mut d, P2, "Hill Giant");
            let both = ["Bonesplitter", "Sol Ring"].map(|c| additional(&d, P0, n, c));
            d.pick_with_options(P0, &[0], both.to_vec()).unwrap();
            assert_eq!(drafted(&d, P0).len(), 5);
            assert!(d.drafted(P0).iter().all(|c| !c.face_up));
            take(&mut d, P1, "Swamp");
            take(&mut d, P2, "Shock");
            for (b, c) in [("Ornithopter", "Plains"), ("Forest", "Mountain")] {
                assert_eq!(d.pick(P0, &[0]), Err(DraftError::InvalidPick));
                d.pick(P0, &[]).unwrap();
                if d.pack(P1).iter().any(|x| x.name == b) {
                    take(&mut d, P1, b);
                } else {
                    d.pick(P1, &[0]).unwrap();
                }
                if d.pack(P2).iter().any(|x| x.name == c) {
                    take(&mut d, P2, c);
                } else if !d.pack(P2).is_empty() {
                    d.pick(P2, &[0]).unwrap();
                }
            }
            assert_eq!(drafted(&d, P0).len(), 5, "two packs passed");
        }),
    ]);
}

#[test]
fn vg5_reveal_as_you_draft() {
    cr!("905.1c", "905.2", "905.2b");
    cases(&[
        // "Reveal this card as you draft it. After you draft this card, you may add a booster
        // pack to the draft."
        ("Lore Seeker", |_, n| {
            ruling!(
                "Lore Seeker",
                "first pass the booster pack that contained Lore Seeker to the next player. Then open the new booster pack, draft a card, and pass the new booster pack in the same direction"
            );
            let start = || {
                let mut d = draft(
                    &[n, "Opt", "Shock"],
                    &["Memnite", "Hill Giant", "Craw Wurm"],
                    &["Island", "Swamp", "Plains"],
                );
                assert!(!d.can_add_booster(P0));
                take(&mut d, P0, n);
                d
            };
            let new = ["Mountain", "Forest", "Duress"];
            let mut d = start();
            assert!(d.can_see(P1, n) && d.can_see(P2, n), "revealed");
            assert!(d.can_add_booster(P0) && !d.can_add_booster(P1));
            assert_eq!(
                d.add_booster(P1, pack(&new)),
                Err(DraftError::InvalidOption)
            );
            d.add_booster(P0, pack(&new)).unwrap();
            assert_eq!(
                d.add_booster(P0, pack(&new)),
                Err(DraftError::InvalidOption),
                "one"
            );
            take(&mut d, P1, "Memnite");
            take(&mut d, P2, "Island");
            assert!(!d.can_see(P1, n), "face down now");
            // The Seeker's pack went to P1; P0 opened the new one.
            assert_eq!(front(&d, P1), ["Opt", "Shock"]);
            assert_eq!(front(&d, P0), new);
            take(&mut d, P0, "Forest");
            take(&mut d, P1, "Opt");
            take(&mut d, P2, "Hill Giant");
            // It went on to P1, and P0 has the pack P2 passed.
            assert_eq!(front(&d, P1), ["Mountain", "Duress"]);
            assert_eq!(front(&d, P0), ["Swamp", "Plains"]);
            // "May": without it, P0 gets P2's pack at once.
            let mut d = start();
            take(&mut d, P1, "Memnite");
            take(&mut d, P2, "Island");
            assert_eq!(front(&d, P0), ["Swamp", "Plains"]);
            take(&mut d, P0, "Swamp");
            assert!(!d.can_add_booster(P0), "only right after drafting it");
            plays(d, n, (2, 2));
        }),
        // "Reveal this card as you draft it. You may look at the next card drafted from this
        // booster pack. / Flying"
        ("Cogwork Spy", |_, n| {
            let mut d = draft(
                &[n, "Opt", "Shock", "Forest"],
                &["Memnite", "Hill Giant", "Craw Wurm", "Bonesplitter"],
                &["Island", "Swamp", "Plains", "Mountain"],
            );
            take(&mut d, P0, n);
            assert!(d.can_see(P1, n) && d.can_see(P2, n), "revealed");
            take(&mut d, P1, "Memnite");
            take(&mut d, P2, "Island");
            assert!(!d.can_see(P1, n) && !d.can_see(P2, n));
            assert!(!d.can_see(P0, "Memnite"), "drafted from another pack");
            // P1 drafts the next card from the Spy's pack, P2 one from P1's.
            assert_eq!(front(&d, P1), ["Opt", "Shock", "Forest"]);
            take(&mut d, P1, "Shock");
            take(&mut d, P2, "Hill Giant");
            assert!(d.can_see(P0, "Shock"));
            assert!(!d.can_see(P2, "Shock"), "only P0 looks");
            assert!(!d.can_see(P0, "Hill Giant"));
            take(&mut d, P0, "Swamp");
            // The card after that one isn't shown.
            assert_eq!(front(&d, P2), ["Opt", "Forest"]);
            take(&mut d, P2, "Opt");
            assert!(!d.can_see(P0, "Opt"));
            plays(d, n, (2, 1));
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            works(&mut t, c, &[KeywordKind::Flying]);
        }),
    ]);
}
