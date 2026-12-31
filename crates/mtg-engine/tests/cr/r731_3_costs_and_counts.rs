//! CR 713.8, 731.3: what a cost or an instruction moved, and how much that was, when it was a
//! melded or merged permanent.

use crate::merged_permanents_second_look::{main_phase, melded, merged};
use crate::r105_util::card_from_text;
use crate::r601_audit_common::can_cast;
use crate::r614_audit_common::{cast, cast_resolve, obj, supported};
use crate::r730_merging::{mutate_with, soldier_token};
use crate::r731_3_leaving::pile;
use mtg_engine::ability::{vars, Destination, Effect, Filter, PlayerRef, Sel, Value};
use mtg_engine::card::card;
use mtg_engine::casting::PaidCost;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, FaceState, Zone};
use mtg_engine::replacement::TokenCreate;
use mtg_engine::testing::*;
use mtg_engine::*;
use std::collections::{BTreeMap, BTreeSet};

const BEARS: &str = "Grizzly Bears";

// --- Costs --------------------------------------------------------------------------------------

/// Whether P0 can activate the first ability of `what`; if so, they do.
fn activated(t: &mut TestGame, what: ObjectId, targets: &[Entity]) -> bool {
    t.g.turn.priority = Some(P0);
    let done = t.activate(P0, what, 0, targets).is_ok();
    t.resolve_all();
    done
}

/// The token of P0's `maker` makes as it enters.
fn token_of(t: &mut TestGame, maker: &str, name: &str) -> ObjectId {
    let maker = t.hand(P0, maker);
    let maker =
        t.g.move_object(maker, Zone::Battlefield, MoveCause::Effect, None);
    let maker = maker.expect("it enters");
    t.settle();
    t.resolve_all();
    t.g.move_object(maker, Zone::Exile, MoveCause::Effect, None);
    let tokens = t.named_on_battlefield(name);
    for spare in &tokens[1..] {
        t.g.move_object(*spare, Zone::Exile, MoveCause::Effect, None);
    }
    t.settle();
    t.g.obj_mut(tokens[0]).summoning_sick = false;
    tokens[0]
}

#[test]
fn a_card_beneath_a_token_sacrificed_for_mana_is_exiled_for_the_same_cost() {
    cr!("731.2d", "731.3", "601.2g", "601.2h", "602.2b", "111.7");
    interp!("default-cost-helpers");
    for name in ["Vault Robber", "Phyrexian Altar", "Emrakul's Hatcher"] {
        supported(name);
    }
    // Vault Robber: "{1}, {T}, Exile a creature card from your graveyard: Create a Treasure
    // token." P0 has no card in the graveyard and no mana but a creature's: an Eldrazi Spawn
    // token ("Sacrifice this token: Add {C}.") or a Soldier token for a Phyrexian Altar, each
    // merged with a Gemrazer. With the token on top it's a token, but one of its cards goes to
    // the graveyard all the same.
    for altar in [false, true] {
        for on_top in [true, false] {
            let mut t = main_phase();
            let robber = t.battlefield(P0, "Vault Robber");
            let token = if altar {
                t.battlefield(P0, "Phyrexian Altar");
                soldier_token(&mut t, P0)
            } else {
                token_of(&mut t, "Emrakul's Hatcher", "Eldrazi Spawn Token")
            };
            t.settle();
            mutate_with(&mut t, P0, "Gemrazer", token, on_top);
            assert_eq!(t.g.obj(token).is_token(), !on_top);
            assert!(activated(&mut t, robber, &[]), "{altar} {on_top}");
            let case = format!("{altar} {on_top}: {}", t.dump_log());
            assert!(!t.g.is_live(token), "{case}");
            assert!(t.in_exile("Gemrazer"), "{case}");
            assert_eq!(t.named_on_battlefield("Treasure Token").len(), 1, "{case}");
        }
        // The token alone is no card.
        let mut t = main_phase();
        let robber = t.battlefield(P0, "Vault Robber");
        if altar {
            t.battlefield(P0, "Phyrexian Altar");
            soldier_token(&mut t, P0);
        } else {
            token_of(&mut t, "Emrakul's Hatcher", "Eldrazi Spawn Token");
        }
        assert!(!activated(&mut t, robber, &[]), "{altar}");
    }
}

#[test]
fn a_token_merged_with_a_card_is_no_card_for_a_cost() {
    cr!("111.7", "731.2d", "731.3", "601.2h", "602.2b");
    interp!("default-cost-helpers");
    supported("Rust Harvester");
    supported("Phyrexian Altar");
    // Rust Harvester: "{2}, {T}, Exile an artifact card from your graveyard: Put a +1/+1 counter
    // on this creature, then it deals damage equal to its power to any target." An Ornithopter
    // card merged with a Gemrazer is an artifact card in the graveyard once the permanent is
    // sacrificed to Phyrexian Altar; a token that's a copy of it isn't.
    for token in [false, true] {
        for on_top in [true, false] {
            let mut t = main_phase();
            let harvester = t.battlefield(P0, "Rust Harvester");
            t.battlefield(P0, "Phyrexian Altar");
            t.battlefield(P0, "Wastes");
            let mut thopter = t.battlefield(P0, "Ornithopter");
            if token {
                let card = thopter;
                t.lands(P0, "Island", 3);
                cast_resolve(&mut t, P0, "Cackling Counterpart", &[obj(card)]);
                let all = t.named_on_battlefield("Ornithopter");
                thopter = *all.iter().find(|o| **o != card).expect("the token");
                t.g.move_object(card, Zone::Exile, MoveCause::Effect, None);
                for land in t.named_on_battlefield("Island") {
                    t.g.move_object(land, Zone::Exile, MoveCause::Effect, None);
                }
            }
            t.settle();
            mutate_with(&mut t, P0, "Gemrazer", thopter, on_top);
            let done = activated(&mut t, harvester, &[P1.into()]);
            let case = format!("token {token}, {on_top}: {}", t.dump_log());
            assert_eq!(done, !token, "{case}");
            assert_eq!(t.life(P1), if done { 18 } else { 20 }, "{case}");
            assert_eq!(t.g.is_live(thopter), token, "{case}");
        }
    }
}

#[test]
fn a_card_beneath_an_artifact_token_sacrificed_for_a_cost_is_exiled_for_it() {
    cr!("731.2d", "731.3", "602.2b", "601.2h");
    supported("Tawnos, Solemn Survivor");
    // "{1}{W}{U}{B}, {T}, Sacrifice two artifact tokens, Exile an artifact or creature card from
    // your graveyard: Create a token that's a copy of the exiled card, except it's an artifact in
    // addition to its other types." The graveyard is empty until a Thopter token on top of a
    // Gemrazer card is sacrificed: an artifact token, but not only a token.
    for with_card in [true, false] {
        let mut t = main_phase();
        let tawnos = t.battlefield(P0, "Tawnos, Solemn Survivor");
        t.lands(P0, "Plains", 1);
        t.lands(P0, "Island", 2);
        t.lands(P0, "Swamp", 1);
        let thopter = TokenCreate {
            chars: card("Ornithopter").characteristics(FaceState::Front),
            card: None,
            tapped: false,
            attacking: None,
            copy_of: None,
            copy_exceptions: vec![],
        };
        let tokens = t.g.create_tokens(P0, thopter, 2, None);
        t.settle();
        if with_card {
            mutate_with(&mut t, P0, "Gemrazer", tokens[0], false);
            assert!(t.g.obj(tokens[0]).is_token());
        }
        t.g.turn.priority = Some(P0);
        let done = t.activate(P0, tawnos, 1, &[]).is_ok();
        t.resolve_all();
        let case = format!("{with_card}: {}", t.dump_log());
        assert_eq!(done, with_card, "{case}");
        assert_eq!(t.in_exile("Gemrazer"), with_card, "{case}");
        let copies = t.named_on_battlefield("Gemrazer");
        assert_eq!(copies.len(), usize::from(with_card), "{case}");
    }
}

/// Whether P0 can cast `spell`; if so, they do.
fn is_cast(t: &mut TestGame, spell: ObjectId, method: CastMethod) -> bool {
    let offered = can_cast(t, P0, spell, method.clone());
    let done = t.cast(P0, spell).method(method).try_go().is_ok();
    assert_eq!(done, offered, "{}", t.dump_log());
    done
}

const ESCAPE: CastMethod = CastMethod::Keyword(KeywordKind::Escape);

#[test]
fn all_the_cards_of_a_creature_sacrificed_for_a_cost_are_exiled_for_it() {
    cr!("118.3", "601.2h", "713.8", "731.3", "702.138a");
    ruling!(
        "Underworld Breach",
        "you may exile cards discarded or sacrificed this way to pay that part of its escape cost"
    );
    for name in ["Underworld Breach", "Village Rites"] {
        supported(name);
    }
    // Underworld Breach: "Each nonland card in your graveyard has escape. The escape cost is equal
    // to the card's mana cost plus exile three other cards from your graveyard." Village Rites:
    // "As an additional cost to cast this spell, sacrifice a creature." The three cards are
    // Islands and those of the creature: how many Islands it takes.
    let one = |cards: &'static [&'static str]| {
        move |t: &mut TestGame| match cards {
            [a, b, back] if *back == "Chittering Host" => melded(t, P0, [a, b], back),
            _ => pile(t, cards, &[]),
        }
    };
    let boards: [(&'static [&'static str], usize); 7] = [
        (&[BEARS], 2),
        (&["Gemrazer", BEARS], 1),
        (&[BEARS, "Gemrazer"], 1),
        (&["Graf Rats", "Midnight Scavengers", "Chittering Host"], 1),
        (&["Gemrazer", "Dreamtail Heron", BEARS], 0),
        // A token is no card, on top of others or by itself.
        (&["Soldier", "Gemrazer", BEARS], 1),
        (&["Soldier"], 3),
    ];
    for (cards, needed) in boards {
        for islands in 0..=needed {
            // (Another creature, which P0 would rather sacrifice, is one card.)
            for other in [false, true] {
                let mut t = main_phase();
                t.battlefield(P0, "Underworld Breach");
                t.lands(P0, "Swamp", 1);
                for _ in 0..islands {
                    t.graveyard(P0, "Island");
                }
                let rites = t.graveyard(P0, "Village Rites");
                let creature = one(cards)(&mut t);
                let elves = other.then(|| t.battlefield(P0, "Llanowar Elves"));
                if let Some(elves) = elves {
                    t.answer_choose(P0, &[obj(elves)]);
                }
                let case = format!("{cards:?} {islands} {other}");
                let enough = islands == needed || other && islands == 2;
                assert_eq!(is_cast(&mut t, rites, ESCAPE), enough, "{case}");
                if enough {
                    // (A token ceases to exist.)
                    t.settle();
                    let with_elves = other && islands >= 2;
                    assert_eq!(t.g.is_live(creature), with_elves, "{case}");
                    assert_eq!(t.g.exile.len(), 3, "{case}: {}", t.dump_log());
                    let cards = islands + if with_elves { 1 } else { 3 - needed };
                    assert_eq!(t.graveyard_size(P0), cards - 3, "{case}");
                }
            }
        }
    }
}

#[test]
fn all_the_cards_of_a_creature_sacrificed_for_mana_are_exiled_for_the_same_cost() {
    cr!("118.3", "601.2g", "601.2h", "713.8", "731.3", "702.138a");
    interp!("default-cost-helpers");
    for name in [
        "Skaab Goliath",
        "Makeshift Mauler",
        "Phyrexian Altar",
        "Blood Vassal",
    ] {
        supported(name);
    }
    // Skaab Goliath ({5}{U}): "As an additional cost to cast this spell, exile two creature cards
    // from your graveyard." Makeshift Mauler ({3}{U}): "... exile a creature card from your
    // graveyard.", and escaping with Underworld Breach three other cards. The creature cards are
    // those of a creature sacrificed for the mana, either to a Phyrexian Altar ("Sacrifice a
    // creature: Add one mana of any color.") or by its own ability (Blood Vassal: "Sacrifice this
    // creature: Add {B}{B}.").
    for escaping in [false, true] {
        for altar in [true, false] {
            let own = if altar { BEARS } else { "Blood Vassal" };
            let boards = [
                (vec!["Gemrazer", own], true),
                (vec![own, "Gemrazer"], true),
                (vec![own], false),
                // (The Soldier is no card.)
                (vec!["Soldier", own], false),
            ];
            for (cards, castable) in boards {
                let mut t = main_phase();
                let spell = if escaping {
                    t.battlefield(P0, "Underworld Breach");
                    t.graveyard(P0, "Island");
                    t.graveyard(P0, "Island");
                    t.graveyard(P0, "Makeshift Mauler")
                } else {
                    t.hand(P0, "Skaab Goliath")
                };
                let generic = if escaping { 3 } else { 5 };
                if altar {
                    t.battlefield(P0, "Phyrexian Altar");
                    t.lands(P0, "Wastes", generic);
                } else {
                    t.lands(P0, "Island", 1);
                    t.lands(P0, "Wastes", generic - 2);
                }
                let creature = pile(&mut t, &cards, &[]);
                let case = format!("{escaping} {altar} {cards:?}");
                let method = if escaping { ESCAPE } else { CastMethod::Normal };
                assert_eq!(is_cast(&mut t, spell, method), castable, "{case}");
                assert_eq!(t.g.is_live(creature), !castable, "{case}");
                if castable {
                    let exiled = if escaping { 4 } else { 2 };
                    assert_eq!(t.g.exile.len(), exiled, "{case}: {}", t.dump_log());
                    assert!(t.in_exile("Gemrazer") && t.in_exile(own), "{case}");
                    assert_eq!(t.graveyard_size(P0), 0, "{case}");
                }
            }
        }
    }
}

#[test]
fn a_creature_is_sacrificed_for_mana_if_its_cards_are_needed_and_only_then() {
    cr!("601.2g", "601.2h", "713.8", "731.3");
    interp!("default-cost-helpers");
    supported("Blood Pet");
    // Skaab Goliath ({5}{U}, and exile two creature cards from the graveyard) with so many lands,
    // creature cards in the graveyard, and creatures with "Sacrifice this creature: Add
    // {B}{B}." (Blood Vassal) or "... Add {B}." (Blood Pet): which of those are sacrificed. The
    // payment planned for a player sacrifices no more of them than it has to.
    let (vassal, pet) = (
        vec!["Gemrazer", "Blood Vassal"],
        vec!["Gemrazer", "Blood Pet"],
    );
    let boards = [
        // The lands make all the mana, but the cards are still on the battlefield.
        (6, 0, vec![vassal.clone()], vec![true]),
        (6, 1, vec![vassal.clone()], vec![true]),
        (6, 2, vec![vassal.clone()], vec![false]),
        // Two mana are missing, and one card or none.
        (
            4,
            1,
            vec![pet.clone(), vec!["Blood Vassal"]],
            vec![false, true],
        ),
        (
            4,
            2,
            vec![pet.clone(), vec!["Blood Vassal"]],
            vec![false, true],
        ),
        (4, 0, vec![pet, vec!["Blood Vassal"]], vec![true, true]),
    ];
    for (lands, bears, creatures, sacrificed) in boards {
        for on_top in [true, false] {
            let mut t = main_phase();
            t.lands(P0, "Island", lands);
            for _ in 0..bears {
                t.graveyard(P0, BEARS);
            }
            let mut there = Vec::new();
            for mut cards in creatures.clone() {
                if !on_top {
                    cards.reverse();
                }
                there.push(pile(&mut t, &cards, &[]));
            }
            let goliath = t.hand(P0, "Skaab Goliath");
            let case = format!("{lands} {bears} {creatures:?} {on_top}");
            assert!(is_cast(&mut t, goliath, CastMethod::Normal), "{case}");
            let gone: Vec<bool> = there.iter().map(|o| !t.g.is_live(*o)).collect();
            assert_eq!(gone, sacrificed, "{case}: {}", t.dump_log());
            assert_eq!(t.g.exile.len(), 2, "{case}");
        }
    }
}

#[test]
fn a_creature_sacrificed_for_mana_isnt_sacrificed_for_the_cost_too() {
    cr!("118.3", "601.2g", "601.2h", "713.8", "731.3", "702.138a");
    // Village Rites ({B}, and sacrifice a creature) escaping with Underworld Breach: P0 has no
    // land but a Blood Vassal merged with a Gemrazer, two of the three cards to exile once
    // it's sacrificed for the mana.
    for on_top in [true, false] {
        // The other creature, the Islands in the graveyard, and whether that's enough.
        for (other, islands, castable) in [
            (None, 3, false),
            (Some("Llanowar Elves"), 0, true),
            (Some("Soldier"), 0, false),
            (Some("Soldier"), 1, true),
        ] {
            let mut t = main_phase();
            t.battlefield(P0, "Underworld Breach");
            for _ in 0..islands {
                t.graveyard(P0, "Island");
            }
            let rites = t.graveyard(P0, "Village Rites");
            let mut cards = ["Gemrazer", "Blood Vassal"];
            if !on_top {
                cards.reverse();
            }
            let vassal = pile(&mut t, &cards, &[]);
            let other = other.map(|name| pile(&mut t, &[name], &[]));
            let case = format!("{on_top} {other:?} {islands}");
            assert_eq!(is_cast(&mut t, rites, ESCAPE), castable, "{case}");
            if castable {
                let live = |o: ObjectId| t.g.is_live(o);
                assert!(!live(vassal) && !other.is_some_and(live), "{case}");
                assert_eq!(t.g.exile.len(), 3, "{case}: {}", t.dump_log());
            }
        }
    }
}

#[test]
fn all_the_cards_of_a_creature_sacrificed_for_mana_are_exiled_for_delve() {
    cr!("601.2g", "601.2h", "702.66a", "713.8", "731.3", "111.7");
    let signets = ["Dimir Signet", "Golgari Signet"];
    for name in ["Gurmag Angler", "Blood Vassal", signets[0], signets[1]] {
        supported(name);
    }
    // Gurmag Angler ({6}{B}, delve): P0 has a creature with "Sacrifice this creature: Add
    // {B}{B}.", Islands in the graveyard and at times a Wastes, a Dimir Signet ("{1}, {T}: Add
    // {U}{B}.") or that and a Golgari Signet: each adds one mana to the two, and each card is
    // exiled for one.
    let boards = [
        (vec!["Blood Vassal"], 1),
        (vec!["Gemrazer", "Blood Vassal"], 2),
        (vec!["Blood Vassal", "Gemrazer"], 2),
        (vec!["Gemrazer", "Dreamtail Heron", "Blood Vassal"], 3),
        // (A token is no card.)
        (vec!["Soldier", "Blood Vassal"], 1),
        (vec!["Soldier", "Gemrazer", "Blood Vassal"], 2),
    ];
    for (cards, its) in boards {
        for (wastes, with) in [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2)] {
            let mana = 2 + wastes + with;
            let islands: usize = 7 - mana - its;
            for castable in [false, true] {
                // One Island too few, unless it needs none.
                let Some(there) = islands.checked_sub(usize::from(!castable)) else {
                    continue;
                };
                let mut t = main_phase();
                t.lands(P0, "Wastes", wastes);
                for signet in &signets[..with] {
                    t.battlefield(P0, signet);
                }
                for _ in 0..there {
                    t.graveyard(P0, "Island");
                }
                let vassal = pile(&mut t, &cards, &[]);
                let angler = t.hand(P0, "Gurmag Angler");
                let case = format!("{cards:?} {wastes} {with} {islands}");
                let done = is_cast(&mut t, angler, CastMethod::Normal);
                assert_eq!(done, castable, "{case}");
                assert_eq!(t.g.is_live(vassal), !castable, "{case}");
                if castable {
                    assert_eq!(t.g.exile.len(), islands + its, "{case}: {}", t.dump_log());
                    // (The token ceases to exist.)
                    t.settle();
                    assert_eq!(t.graveyard_size(P0), 0, "{case}");
                }
            }
        }
    }
}

#[test]
fn each_card_of_one_permanent_may_be_exiled_for_another_part_of_a_cost() {
    cr!("118.3", "601.2h", "713.8", "731.3");
    // No printed cost exiles cards of two kinds and sacrifices a creature.
    let costs = [
        "sacrifice a creature",
        "exile an artifact card from your graveyard",
        "exile a land card from your graveyard",
    ];
    let costs = costs.map(|c| format!("As an additional cost to cast this spell, {c}."));
    let text = &format!("{}\nDraw a card.", costs.join("\n"));
    for (cards, castable) in [
        (["Ornithopter", "Dryad Arbor"], true),
        (["Dryad Arbor", "Ornithopter"], true),
        (["Gemrazer", "Ornithopter"], false),
        (["Gemrazer", "Dryad Arbor"], false),
    ] {
        let mut t = main_phase();
        let spell = card_from_text("Dismantle and Plow", "{0}", "Sorcery", None, text);
        assert!(spell.unsupported_text().is_empty());
        let spell = t.custom(P0, spell, Zone::Hand(P0));
        let creature = pile(&mut t, &cards, &[]);
        let done = is_cast(&mut t, spell, CastMethod::Normal);
        assert_eq!(done, castable, "{cards:?}");
        assert_eq!(t.g.is_live(creature), !castable);
        assert_eq!(t.g.exile.len(), if castable { 2 } else { 0 });
    }
}

#[test]
fn what_a_cost_moved_is_each_card_in_a_public_zone() {
    cr!("400.7j", "111.7", "731.3", "731.3c", "903.9b", "903.9c");
    // "If the cost of a spell or ability causes an object to move to a public zone, that spell
    // or ability's effects can find that object."
    let moved = |t: &TestGame, paid: PaidCost, var| -> BTreeSet<ObjectId> {
        let mut noted = BTreeMap::new();
        zones::record_cost_moved(&t.g, &paid, &mut noted);
        let found = noted.remove(&var).unwrap_or_default();
        found.iter().filter_map(|e| e.object()).collect()
    };
    let cards = |t: &TestGame, zone, names: &[&str]| -> BTreeSet<ObjectId> {
        let found = names.iter().map(|n| t.g.find_in_zone(zone, n)[0]);
        found.collect()
    };
    let isamaru = "Isamaru, Hound of Konda";
    for commander_on_top in [true, false] {
        let names = if commander_on_top {
            [isamaru, BEARS]
        } else {
            [BEARS, isamaru]
        };
        // Exiled for the cost, and the commander put into the command zone since (a state-based
        // action, CR 903.9a).
        let mut t = main_phase();
        let one = pile(&mut t, &names, &[isamaru]);
        t.answer_yes(P0, true);
        t.g.move_object(one, Zone::Exile, MoveCause::Cost, None);
        t.settle();
        assert!(t.in_exile(BEARS), "{}", t.dump_log());
        let paid = PaidCost {
            objects: vec![one],
            exiled: vec![one],
            ..Default::default()
        };
        let exiled = moved(&t, paid.clone(), zones::COST_EXILED);
        assert_eq!(exiled, cards(&t, Zone::Exile, &[BEARS]), "{names:?}");
        let all = moved(&t, paid, zones::COST_MOVED);
        let mut both = cards(&t, Zone::Command, &[isamaru]);
        both.extend(exiled);
        assert_eq!(all, both, "{names:?}");
        // Returned to its owner's hand, but for the commander.
        let mut t = main_phase();
        let one = pile(&mut t, &names, &[isamaru]);
        t.answer_yes(P0, true);
        t.g.move_object(one, Zone::Hand(P0), MoveCause::Cost, None);
        let paid = PaidCost {
            objects: vec![one],
            ..Default::default()
        };
        let found = moved(&t, paid, zones::COST_MOVED);
        assert_eq!(found, cards(&t, Zone::Command, &[isamaru]), "{names:?}");
    }
    // A creature tapped for the cost didn't move, and a token that was sacrificed is found only
    // until it ceases to exist.
    let mut t = main_phase();
    let tapped = t.battlefield(P0, BEARS);
    let token = soldier_token(&mut t, P0);
    t.settle();
    t.g.move_object(token, Zone::Graveyard(P0), MoveCause::Cost, None);
    let paid = PaidCost {
        objects: vec![tapped, token],
        tapped: vec![tapped],
        sacrificed: vec![token],
        ..Default::default()
    };
    let there = t.g.current(token);
    let found = moved(&t, paid.clone(), zones::COST_MOVED);
    assert_eq!(found, BTreeSet::from([there]));
    t.settle();
    assert!(moved(&t, paid, zones::COST_MOVED).is_empty());
}

#[test]
fn a_card_left_when_the_commander_has_gone_is_no_evidence_either() {
    cr!("701.59b", "731.3c", "903.9a");
    ruling!(
        "Lamplight Phoenix",
        "You can't exile Lamplight Phoenix from your graveyard to pay the collect evidence cost of its triggered ability."
    );
    // "When this creature dies, you may exile it and collect evidence 4. If you do, return this
    // card to the battlefield tapped." The Phoenix (mana value 3) was merged with P0's commander,
    // which has gone to the command zone; the only other card there has mana value 1.
    for commander_on_top in [true, false] {
        for wurm in [false, true] {
            let mut t = main_phase();
            t.graveyard(P0, "Llanowar Elves");
            if wurm {
                t.graveyard(P0, "Craw Wurm");
            }
            let mut names = ["Isamaru, Hound of Konda", "Lamplight Phoenix"];
            if !commander_on_top {
                names.reverse();
            }
            let one = pile(&mut t, &names, &["Isamaru, Hound of Konda"]);
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            t.g.destroy(one, None);
            t.settle();
            t.resolve_all();
            let case = format!("{commander_on_top} {wurm}: {}", t.dump_log());
            let commander = t.g.find_in_zone(Zone::Command, "Isamaru, Hound of Konda");
            assert_eq!(commander.len(), 1, "{case}");
            let back = t.named_on_battlefield("Lamplight Phoenix");
            assert_eq!(back.len(), usize::from(wurm), "{case}");
            assert_eq!(t.in_graveyard(P0, "Lamplight Phoenix"), !wurm, "{case}");
            assert!(!t.in_graveyard(P0, "Craw Wurm"), "{case}");
        }
    }
}

// --- Instructions -------------------------------------------------------------------------------

#[test]
fn a_target_that_was_one_of_the_cards_exiled_first_isnt_returned() {
    cr!("400.7", "608.2b", "731.3", "731.3c");
    ruling!(
        "Celestial Gatekeeper",
        "You can choose to target this card as one of the two Bird and/or Cleric cards. If you do, it gets exiled and does not get returned to the battlefield."
    );
    supported("Celestial Gatekeeper");
    // "When this creature dies, exile it, then return up to two target Bird and/or Cleric
    // permanent cards from your graveyard to the battlefield." It was merged with a Dreamtail
    // Heron (an Elemental Bird), which is exiled with it.
    for on_top in [true, false] {
        for target in ["Celestial Gatekeeper", "Dreamtail Heron"] {
            let mut t = main_phase();
            let one = t.battlefield(P0, "Celestial Gatekeeper");
            mutate_with(&mut t, P0, "Dreamtail Heron", one, on_top);
            let bishop = t.graveyard(P0, "Bishop of Wings");
            t.g.destroy(one, None);
            let there = t.g.find_in_zone(Zone::Graveyard(P0), target)[0];
            t.answer_targets(P0, &[obj(there), obj(bishop)]);
            t.settle();
            t.resolve_all();
            let case = format!("{on_top} {target}: {}", t.dump_log());
            assert_eq!(t.named_on_battlefield("Bishop of Wings").len(), 1, "{case}");
            assert!(t.in_exile("Celestial Gatekeeper"), "{case}");
            assert!(t.in_exile("Dreamtail Heron"), "{case}");
        }
    }
}

#[test]
fn what_each_player_exiles_at_once_is_each_card() {
    cr!("608.2e", "731.3", "731.3c", "400.7j");
    // "Each player exiles all creatures they control. Return those cards to the battlefield under
    // their owners' control."
    for on_top in [true, false] {
        let mut t = main_phase();
        let one = merged(&mut t, P0, BEARS, on_top);
        let giant = t.battlefield(P1, "Hill Giant");
        let exile = Effect::Exile {
            what: Sel::All(Filter::creature().you_control()),
            face_down: false,
            link: false,
        };
        let each = Effect::ForEachPlayer {
            who: PlayerRef::EachPlayer,
            effect: Box::new(Effect::AsPlayer {
                who: PlayerRef::Iterated,
                effect: Box::new(exile),
            }),
        };
        let back = Effect::Move {
            what: Sel::Var(vars::IT),
            to: Destination {
                controller: None,
                ..Destination::battlefield()
            },
        };
        crate::r703_common::run_effect(&mut t, P0, None, Effect::Seq(vec![each, back]), &[]);
        t.settle();
        t.resolve_all();
        assert!(!t.g.is_live(one) && !t.g.is_live(giant));
        for name in ["Gemrazer", BEARS, "Hill Giant"] {
            let case = format!("{on_top}: {}", t.dump_log());
            assert_eq!(t.named_on_battlefield(name).len(), 1, "{name}: {case}");
        }
    }
}

#[test]
fn a_permanent_shuffled_into_the_library_counts_once() {
    cr!("701.24a", "731.3");
    ruling!(
        "The Great Aurora",
        "The number of cards you draw is equal to the number of permanents on the battlefield that you shuffle into your library plus the number of cards from your hand that you shuffle into your library."
    );
    supported("The Great Aurora");
    for on_top in [true, false] {
        let board = || {
            let mut t = main_phase();
            merged(&mut t, P0, BEARS, on_top);
            t.battlefield(P0, "Hill Giant");
            t
        };
        // "Each player shuffles all cards from their hand and all permanents they own into their
        // library, then draws that many cards. ...": the two creatures and the lands for it.
        let mut t = board();
        cast(&mut t, P0, "The Great Aurora", &[]);
        let permanents = t.g.battlefield.len();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), permanents, "{}", t.dump_log());
        assert!(t.g.battlefield.is_empty());
        // "Shuffle all creatures you control into your library, then draw that many cards.": as
        // the instruction itself counts them (Whirlpool Drake's, about cards in a hand).
        let mut t = board();
        let shuffle = Effect::ShuffleIntoLibrary {
            what: Sel::All(Filter::creature().you_control()),
            library: PlayerRef::You,
        };
        let draw = Effect::Draw {
            who: PlayerRef::You,
            n: Value::Prev,
        };
        let both = Effect::Seq(vec![shuffle, draw]);
        crate::r703_common::run_effect(&mut t, P0, None, both, &[]);
        assert_eq!(t.hand_size(P0), 2, "{}", t.dump_log());
    }
}

#[test]
fn what_one_verb_moves_is_each_card_of_one_permanent() {
    cr!("608.2c", "731.3", "731.3c", "400.7j");
    // An instruction whose verb moves several things at once (`Effect::OneMove`, as in "Target
    // opponent exiles a creature they control and their graveyard.", Strategic Betrayal) notes
    // what it moved as an instruction that moves only the creature does: one creature exiled, two
    // cards, and "return those cards" returns both.
    supported("Strategic Betrayal");
    let it = || Sel::Var(vars::IT);
    let gain = |what: Sel| Effect::GainLife {
        who: PlayerRef::You,
        n: Value::CountSel(Box::new(what)),
    };
    // "For each creature exiled this way", "for each card ..." and "that many".
    let were = |f: Filter| Sel::Matching(Box::new(Sel::Before(Box::new(it()))), f);
    let counts = [
        (were(Filter::creature()), 21),
        (were(Filter::Card), 22),
        (it(), 21),
    ];
    for on_top in [true, false] {
        for one_verb in [true, false] {
            for (counted, life) in counts.clone() {
                let mut t = main_phase();
                let one = merged(&mut t, P1, BEARS, on_top);
                let mut exile = Effect::Exile {
                    what: Sel::Target(0),
                    face_down: false,
                    link: false,
                };
                if one_verb {
                    exile = Effect::OneMove(Box::new(exile));
                }
                let back = Effect::Move {
                    what: it(),
                    to: Destination::battlefield(),
                };
                let case = format!("{on_top} {one_verb} {counted:?}");
                let all = Effect::Seq(vec![exile, gain(counted), back]);
                crate::r703_common::run_effect(&mut t, P0, None, all, &[obj(one)]);
                t.settle();
                t.resolve_all();
                let case = format!("{case}: {}", t.dump_log());
                assert_eq!(t.life(P0), life, "{case}");
                for name in ["Gemrazer", BEARS] {
                    assert_eq!(t.named_on_battlefield(name).len(), 1, "{name}: {case}");
                }
            }
        }
    }
}
