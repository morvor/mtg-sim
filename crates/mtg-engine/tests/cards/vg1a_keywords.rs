//! verified-gap-1 (half A): keyword structures no other test exercised, one row per real
//! card: affinity for a kind of permanent (CR 702.41), kicker, buyback and cycling with a
//! nonmana cost (CR 702.33, 702.27, 702.29), protection from a quality (CR 702.16), ward
//! with a nonmana cost (CR 702.21), and other keywords with unusual costs.

use super::structure_activated_2::{act, target_choices};
use super::structure_seed_common::*;
use super::vg1a_common::*;
use mtg_engine::decision::{Action, Answer, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The number of untapped lands `p` controls.
fn untapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| {
            let o = t.obj_now(**id);
            o.controller == p && o.is(types::CardType::Land) && !o.tapped
        })
        .count()
}

/// "Affinity for <lands>" on a spell with generic cost `generic`: with `n` of the lands
/// (which also pay for it) it can't be cast, with `n + 1` it can.
fn affinity_for_lands(card: &str, land: &str, n: usize) {
    let mut t = TestGame::new(2);
    t.lands(P0, land, n);
    t.lands(P1, land, 3);
    let c = t.hand(P0, card);
    assert!(t.cast(P0, c).try_go().is_err(), "{n} {land}s aren't enough");
    t.clear_answers();
    t.battlefield(P0, land);
    t.cast(P0, c).go();
    assert_eq!(t.zone(c), Zone::Stack);
}

/// P0 casts `spell` (a spell with "any target") at P1; `protected` wasn't among the
/// targets it could choose.
fn not_targetable_by(t: &mut TestGame, spell: &str, protected: ObjectId, why: &str) {
    let s = t.hand(P0, spell);
    t.cast(P0, s).target(P1).go();
    let c = target_choices(t, P0).pop().unwrap();
    assert!(c.contains(&Entity::Player(P1)));
    assert!(!c.contains(&Entity::Object(protected)), "protection {why}");
    t.resolve_all();
}

/// Casts `name` for P1 targeting `target` (P1 gets the mana it needs from Mountains).
fn p1_shocks(t: &mut TestGame, target: ObjectId) -> ObjectId {
    t.lands(P1, "Mountain", 1);
    let s = t.hand(P1, "Shock");
    t.cast(P1, s).target(target).go()
}

/// A permanent with ward and a nonmana cost (CR 702.21a). With only `short`, P1 can't pay
/// the cost: P1's Shock targeting it is countered though P1 would pay. With `enough` too,
/// P1 pays (`paid` checks what was paid) and the Shock resolves. P0's own Shock isn't
/// affected by ward.
fn ward_cost(card: &str, short: fn(&mut TestGame), enough: fn(&mut TestGame), paid: fn(&TestGame)) {
    let mut t = TestGame::new(2);
    let w = t.battlefield(P0, card);
    short(&mut t);
    t.answer_yes(P1, true);
    let shock = p1_shocks(&mut t, w);
    t.resolve_all();
    assert_eq!(t.obj_now(w).damage, 0, "{card}: the Shock was countered");
    assert_eq!(t.zone(shock), Zone::Graveyard(P1));
    assert!(t.on_battlefield(w));
    // No part of a cost that can't be paid in full is paid.
    assert!(t.g.exile.is_empty(), "{card}: nothing exiled");
    assert!(
        t.g.battlefield.iter().all(|id| {
            let o = t.obj_now(*id);
            o.controller != P1 || !o.tapped || o.chars.name.as_str() == "Mountain"
        }),
        "{card}: nothing tapped but the Shock's Mountain"
    );
    t.clear_answers();
    // P0's own Shock isn't affected by ward.
    t.lands(P0, "Mountain", 1);
    let s = t.hand(P0, "Shock");
    t.cast(P0, s).target(w).go();
    t.resolve_all();
    assert_eq!(
        t.obj_now(w).damage,
        2,
        "{card}: ward only counters opponents' spells"
    );
    let mut t = TestGame::new(2);
    let w = t.battlefield(P0, card);
    short(&mut t);
    enough(&mut t);
    t.answer_yes(P1, true);
    let shock = p1_shocks(&mut t, w);
    t.resolve_all();
    assert_eq!(t.zone(shock), Zone::Graveyard(P1));
    assert_eq!(t.obj_now(w).damage, 2, "{card}: the ward cost was paid");
    paid(&t);
}

#[test]
fn vg1a_keyword_costs_and_qualities() {
    cr!(
        "702.41a", "601.2f", "702.33a", "702.27a", "702.16a", "702.16b", "702.21a", "702.29a",
        "702.37a", "702.37e"
    );
    let rows: &[Row] = &[
        // Affinity (CR 702.41a): {1} less for each permanent of the kind you control.
        ("Dross Golem", || {
            affinity_for_lands("Dross Golem", "Swamp", 2)
        }),
        ("Tangle Golem", || {
            affinity_for_lands("Tangle Golem", "Forest", 3)
        }),
        ("Oxidda Golem", || {
            affinity_for_lands("Oxidda Golem", "Mountain", 2)
        }),
        ("Spire Golem", || {
            affinity_for_lands("Spire Golem", "Island", 2)
        }),
        ("Razor Golem", || {
            affinity_for_lands("Razor Golem", "Plains", 2)
        }),
        ("Travel the Overworld", || {
            // {5}{U}{U}: with four Towns that tap for {U} it costs {1}{U}{U}.
            affinity_for_lands("Travel the Overworld", "Treno, Dark City", 3);
            let mut t = TestGame::new(2);
            t.lands(P0, "Treno, Dark City", 5);
            let c = t.hand(P0, "Travel the Overworld");
            t.cast(P0, c).go();
            assert_eq!(untapped_lands(&t, P0), 3, "it cost {{U}}{{U}}");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 4, "draw four cards");
        }),
        ("Tomik, Wielder of Law", || {
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "WB");
            t.battlefield(P1, "Ajani Goldmane");
            let c = t.hand(P0, "Tomik, Wielder of Law");
            assert!(
                t.cast(P0, c).try_go().is_err(),
                "the opponent's planeswalker"
            );
            t.clear_answers();
            t.battlefield(P0, "Ajani Goldmane");
            t.cast(P0, c).go();
            assert_eq!(untapped_lands(&t, P0), 0);
        }),
        ("Urza, Chief Artificer", || {
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "WUB");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Memnite");
            t.battlefield(P0, "Howling Mine");
            t.battlefield(P1, "Phyrexian Walker");
            let c = t.hand(P0, "Urza, Chief Artificer");
            assert!(
                t.cast(P0, c).try_go().is_err(),
                "two artifact creatures (Howling Mine isn't one)"
            );
            t.clear_answers();
            t.battlefield(P0, "Phyrexian Walker");
            t.cast(P0, c).go();
            assert_eq!(t.zone(c), Zone::Stack);
        }),
        ("Banish to Another Universe", || {
            // Historic: an artifact, a legendary and a Saga make {4}{W} cost {1}{W} (the
            // opponent's historic permanents and the Bears don't count).
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "W");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P0, "The Eldest Reborn");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Memnite");
            t.battlefield(P1, "Ragnar");
            let c = t.hand(P0, "Banish to Another Universe");
            assert!(
                t.cast(P0, c).try_go().is_err(),
                "{{1}}{{W}}: one Plains isn't enough"
            );
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).go();
            assert_eq!(t.zone(c), Zone::Stack);
            assert_eq!(untapped_lands(&t, P0), 0, "it cost {{1}}{{W}}");
        }),
        // Kicker with a nonmana cost (CR 702.33a).
        ("Vicious Offering", || {
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "1B");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let tusker = t.battlefield(P1, "Krosan Tusker");
            let c = t.hand(P0, "Vicious Offering");
            t.answer_choose(P0, &[Entity::Object(bears)]);
            t.cast(P0, c).kicked(true).target(tusker).go();
            assert!(!t.on_battlefield(bears), "sacrificed as the kicker cost");
            t.resolve_all();
            assert!(!t.on_battlefield(tusker), "-5/-5 kills a 6/5");
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "1B");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let tusker = t.battlefield(P1, "Krosan Tusker");
            let c = t.hand(P0, "Vicious Offering");
            t.cast(P0, c).kicked(false).target(tusker).go();
            t.resolve_all();
            assert!(t.on_battlefield(bears));
            assert_eq!(t.pt(tusker), (4, 3), "unkicked: -2/-2");
        }),
        ("Primal Growth", || {
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "2G");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let f1 = t.library_top(P0, "Forest");
            let f2 = t.library_top(P0, "Plains");
            let c = t.hand(P0, "Primal Growth");
            t.answer_choose(P0, &[Entity::Object(bears)]);
            t.cast(P0, c).kicked(true).go();
            assert!(!t.on_battlefield(bears));
            t.answer_choose(P0, &[Entity::Object(f1), Entity::Object(f2)]);
            t.resolve_all();
            assert!(
                t.on_battlefield(f1) && t.on_battlefield(f2),
                "two basic lands"
            );
        }),
        ("Phyrexian Scuta", || {
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "3B");
            let c = t.hand(P0, "Phyrexian Scuta");
            t.cast(P0, c).kicked(true).go();
            assert_eq!(t.life(P0), 17, "paid 3 life");
            t.resolve_all();
            assert_eq!(t.counters(c, "+1/+1"), 2);
            assert_eq!(t.pt(c), (5, 5));
        }),
        ("Arctic Merfolk", || {
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "1U");
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Hill Giant");
            let c = t.hand(P0, "Arctic Merfolk");
            t.answer_choose(P0, &[Entity::Object(bears)]);
            t.cast(P0, c).kicked(true).go();
            assert!(
                t.in_hand(P0, "Grizzly Bears"),
                "returned as the kicker cost"
            );
            t.resolve_all();
            assert_eq!(t.counters(c, "+1/+1"), 1);
            assert_eq!(t.pt(c), (2, 2));
        }),
        // Buyback with a nonmana cost (CR 702.27a).
        ("Forbid", || {
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "1UU");
            t.lands(P1, "Mountain", 1);
            let bolt = t.hand(P1, "Lightning Bolt");
            let bolt = t.cast(P1, bolt).target(P0).go();
            let a = t.hand(P0, "Grizzly Bears");
            let b = t.hand(P0, "Hill Giant");
            let f = t.hand(P0, "Forbid");
            t.answer_choose(P0, &[Entity::Object(a), Entity::Object(b)]);
            t.cast(P0, f).kicked(true).target(bolt).go();
            assert!(t.in_graveyard(P0, "Grizzly Bears") && t.in_graveyard(P0, "Hill Giant"));
            t.resolve_all();
            assert_eq!(t.life(P0), 20, "the Bolt was countered");
            assert!(t.in_graveyard(P1, "Lightning Bolt"));
            assert!(t.in_hand(P0, "Forbid"), "bought back");
        }),
        ("Demonic Collusion", || {
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "3BB");
            let wanted = t.library_top(P0, "Craw Wurm");
            let a = t.hand(P0, "Grizzly Bears");
            let b = t.hand(P0, "Hill Giant");
            let c = t.hand(P0, "Demonic Collusion");
            t.answer_choose(P0, &[Entity::Object(a), Entity::Object(b)]);
            t.cast(P0, c).kicked(true).go();
            assert_eq!(t.graveyard_size(P0), 2, "discarded two cards");
            t.answer_choose(P0, &[Entity::Object(wanted)]);
            t.resolve_all();
            assert!(t.in_hand(P0, "Craw Wurm"));
            assert!(t.in_hand(P0, "Demonic Collusion"), "bought back");
        }),
        ("Walk the Aeons", || {
            let mut t = TestGame::new(2);
            let islands = t.lands(P0, "Island", 9);
            let c = t.hand(P0, "Walk the Aeons");
            t.answer_choose(
                P0,
                &[
                    Entity::Object(islands[6]),
                    Entity::Object(islands[7]),
                    Entity::Object(islands[8]),
                ],
            );
            t.cast(P0, c).kicked(true).target(P0).go();
            assert_eq!(
                t.named_on_battlefield("Island").len(),
                6,
                "sacrificed three Islands"
            );
            t.resolve_all();
            assert!(t.in_hand(P0, "Walk the Aeons"), "bought back");
            t.advance_to_step(Step::Upkeep);
            assert_eq!(t.g.turn.active, P0, "P0 takes an extra turn");
        }),
        // Protection (CR 702.16a-b): can't be the target of what it has protection from.
        ("Guardian of the Guildpact", || {
            let mut t = TestGame::new(2);
            let g = t.battlefield(P1, "Guardian of the Guildpact");
            pay(&mut t, P0, "RBR");
            not_targetable_by(&mut t, "Lightning Bolt", g, "monocolored");
            let term = t.hand(P0, "Terminate");
            t.cast(P0, term).target(g).go();
            t.resolve_all();
            assert!(!t.on_battlefield(g), "a multicolored spell can target it");
        }),
        ("Kitsune Riftwalker", || {
            let mut t = TestGame::new(2);
            let k = t.battlefield(P1, "Kitsune Riftwalker");
            pay(&mut t, P0, "1RR");
            not_targetable_by(&mut t, "Glacial Ray", k, "Arcane");
            let shock = t.hand(P0, "Shock");
            t.cast(P0, shock).target(k).go();
            t.resolve_all();
            assert!(!t.on_battlefield(k), "a non-Arcane spell can target it");
        }),
        ("Greensleeves, Maro-Sorcerer", || {
            let mut t = TestGame::new(2);
            let g = t.battlefield(P1, "Greensleeves, Maro-Sorcerer");
            t.lands(P1, "Forest", 2);
            let bears = t.battlefield(P1, "Grizzly Bears");
            let ps = t.battlefield(P0, "Prodigal Sorcerer");
            act(&mut t, P0, ps, "damage", &[Entity::Object(bears)]).unwrap();
            let c = target_choices(&t, P0).pop().unwrap();
            assert!(c.contains(&Entity::Object(bears)));
            assert!(!c.contains(&Entity::Object(g)), "protection from Wizards");
            t.resolve_all();
            let ch = t.battlefield(P0, "Chandra, the Firebrand");
            act(&mut t, P0, ch, "+1:", &[Entity::Player(P1)]).unwrap();
            let c = target_choices(&t, P0).pop().unwrap();
            assert!(
                !c.contains(&Entity::Object(g)),
                "protection from planeswalkers"
            );
            t.resolve_all();
            assert_eq!(t.life(P1), 19);
            protection(&mut t, g, &["Prodigal Sorcerer"], &["Grizzly Bears"]);
        }),
        ("Emrakul, the World Anew", || {
            let mut t = TestGame::new(2);
            let e = t.battlefield(P1, "Emrakul, the World Anew");
            pay(&mut t, P0, "R");
            not_targetable_by(&mut t, "Lightning Bolt", e, "from spells");
            let ps = t.battlefield(P0, "Prodigal Sorcerer");
            act(&mut t, P0, ps, "damage", &[Entity::Object(e)]).unwrap();
            t.resolve_all();
            assert_eq!(t.obj_now(e).damage, 1, "a permanent not cast this turn can");
        }),
        // Ward with a nonmana cost (CR 702.21a).
        ("Axebane Ferox", || {
            ruling!(
                "Axebane Ferox",
                "If you can't exile enough cards to meet or exceed the required mana value"
            );
            // Collect evidence 4: the Bears (mana value 2) aren't enough; the Giant (4) is.
            ward_cost(
                "Axebane Ferox",
                |t| {
                    t.graveyard(P1, "Grizzly Bears");
                },
                |t| {
                    let g = t.graveyard(P1, "Hill Giant");
                    t.answer_choose(P1, &[Entity::Object(g)]);
                },
                |t| {
                    assert!(t.in_exile("Hill Giant") && t.in_graveyard(P1, "Grizzly Bears"));
                },
            )
        }),
        ("Ygra, Eater of All", || {
            ruling!(
                "Ygra, Eater of All",
                "are still Food artifacts as they leave the battlefield"
            );
            // P1's creatures are Food artifacts while P0 controls Ygra.
            ward_cost(
                "Ygra, Eater of All",
                |_| {},
                |t| {
                    t.battlefield(P1, "Grizzly Bears");
                },
                |t| {
                    assert!(t.in_graveyard(P1, "Grizzly Bears"), "sacrificed a Food");
                    let y = t.named_on_battlefield("Ygra, Eater of All")[0];
                    assert_eq!(t.counters(y, "+1/+1"), 2, "a Food went to a graveyard");
                },
            )
        }),
        ("The Unagi of Kyoshi Island", || {
            ruling!(
                "The Unagi of Kyoshi Island",
                "even one you haven't controlled continuously since the beginning"
            );
            // Waterbend {4}: three Wastes and an Ornithopter tapped for the fourth {1}.
            ward_cost(
                "The Unagi of Kyoshi Island",
                |t| {
                    t.battlefield_sick(P1, "Ornithopter");
                },
                |t| {
                    t.lands(P1, "Wastes", 3);
                },
                |t| {
                    let p1: Vec<_> =
                        t.g.battlefield
                            .iter()
                            .filter(|id| t.obj_now(**id).controller == P1)
                            .collect();
                    assert_eq!(p1.len(), 5);
                    assert!(p1.iter().all(|id| t.obj_now(**id).tapped), "all tapped");
                },
            )
        }),
        ("Vein Ripper", || {
            ward_cost(
                "Vein Ripper",
                |_| {},
                |t| {
                    t.battlefield(P1, "Grizzly Bears");
                },
                |t| {
                    assert!(t.in_graveyard(P1, "Grizzly Bears"), "sacrificed a creature");
                    assert_eq!((t.life(P0), t.life(P1)), (22, 18), "its death trigger");
                },
            )
        }),
        // Cycling with a nonmana cost (CR 702.29a).
        ("Edge of Autumn", || {
            let mut t = TestGame::new(2);
            let c = t.hand(P0, "Edge of Autumn");
            assert!(
                act(&mut t, P0, c, "cycling", &[]).is_err(),
                "no land to sacrifice"
            );
            t.clear_answers();
            let f = t.battlefield(P0, "Forest");
            act(&mut t, P0, c, "cycling", &[]).unwrap();
            assert!(!t.on_battlefield(f) && t.in_graveyard(P0, "Forest"));
            assert!(t.in_graveyard(P0, "Edge of Autumn"));
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "drew a card");
        }),
        // Morph with a nonmana cost (CR 702.37a).
        ("Gathan Raiders", || {
            let mut t = TestGame::new(2);
            t.lands(P0, "Wastes", 3);
            let c = t.hand(P0, "Gathan Raiders");
            let fodder = t.hand(P0, "Grizzly Bears");
            t.cast(P0, c)
                .method(CastMethod::FaceDown(KeywordKind::Morph))
                .go();
            t.resolve_all();
            let id = t.g.current(c);
            assert!(t.obj_now(id).face_down);
            assert_eq!(t.pt(id), (2, 2));
            t.answer_choose(P0, &[Entity::Object(fodder)]);
            t.g.turn.priority = Some(P0);
            t.g.perform_action(P0, Action::Special(SpecialAction::TurnFaceUp { obj: id }))
                .unwrap();
            assert!(!t.obj_now(id).face_down);
            assert!(
                t.in_graveyard(P0, "Grizzly Bears"),
                "discarded to turn it up"
            );
            assert_eq!(t.pt(id), (5, 5), "hellbent: no cards in hand");
        }),
    ];
    run_rows(rows);
}
