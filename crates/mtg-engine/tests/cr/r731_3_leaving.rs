//! CR 713.8, 731.3: a melded or merged permanent leaves the battlefield: where each of its cards
//! goes, who arranges them, and what finds them there.

use crate::merged_permanents_second_look::{main_phase, melded, merged, RATS};
use crate::r105_util::activated_uid;
use crate::r614_audit_common::{cast, cast_resolve, obj, supported};
use crate::r730_merging::{mutate_with, soldier_token};
use mtg_engine::card::card;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::game::Variant;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const VADROK: &str = "Vadrok, Apex of Thunder";
const COLOSSUS: &str = "Darksteel Colossus";
const HUNTER: &str = "Blind Hunter";
const BEARS: &str = "Grizzly Bears";
const SOLDIER: &str = "Soldier";

/// One permanent of P0's that `cards` represent, topmost first ("Soldier" is a token), however
/// they merged. The ones in `commanders` are P0's commanders.
pub fn pile(t: &mut TestGame, cards: &[&str], commanders: &[&str]) -> ObjectId {
    let one = match cards[0] {
        SOLDIER => soldier_token(t, P0),
        name => t.battlefield(P0, name),
    };
    t.settle();
    t.g.obj_mut(one).is_commander = commanders.contains(&cards[0]);
    for name in &cards[1..] {
        let beneath = t.g.create_card_object(card(name), P0, Zone::Nowhere);
        t.g.obj_mut(beneath).is_commander = commanders.contains(name);
        merge::merge(&mut t.g, beneath, one, false);
    }
    if !commanders.is_empty() {
        t.g.config.variant = Variant::Commander;
        for name in commanders {
            t.g.players[P0.idx()].commander_names.push((*name).into());
        }
    }
    t.settle();
    one
}

/// The names of the cards in `zone`, in order.
fn names_in(t: &TestGame, zone: Zone) -> Vec<String> {
    let cards = match zone {
        Zone::Exile => &t.g.exile,
        Zone::Command => &t.g.command,
        Zone::Graveyard(p) => &t.g.player(p).graveyard,
        Zone::Library(p) => &t.g.player(p).library,
        Zone::Hand(p) => &t.g.player(p).hand,
        z => panic!("{z:?}"),
    };
    let names = cards.iter().map(|o| t.obj(*o).chars.name.to_string());
    names.collect()
}

fn the_card(t: &TestGame, zone: Zone, name: &str) -> ObjectId {
    let found = t.g.find_in_zone(zone, name);
    assert_eq!(found.len(), 1, "{name}: {}", t.dump_log());
    found[0]
}

/// Whose library was shuffled since event `from`, and who shuffled it.
fn shuffles(t: &TestGame, from: usize) -> Vec<(PlayerId, PlayerId)> {
    let of = |e: &Event| match e {
        Event::Shuffled { player } => Some((*player, *player)),
        Event::ShuffledByAnother { library, by } => Some((*library, *by)),
        _ => None,
    };
    t.g.turn_events[from..].iter().filter_map(of).collect()
}

/// Who has been asked to put things in order.
fn asked_for_an_order(t: &TestGame) -> Vec<PlayerId> {
    let asked = t.asked();
    let orders = asked.iter();
    let orders = orders.filter(|(_, d)| matches!(d, Decision::Order { .. }));
    orders.map(|(p, _)| *p).collect()
}

fn dies(t: &mut TestGame, o: ObjectId) {
    t.g.destroy(o, None);
    t.settle();
}

// --- Commanders among them --------------------------------------------------------------------

#[test]
fn a_commanders_card_under_a_token_goes_where_a_card_goes() {
    cr!("731.2d", "731.3e", "903.3c", "903.9a", "903.9b", "903.9c");
    // "If a card would be put into an opponent's graveyard from anywhere, exile it instead."
    // The permanent is a token and dies; the card, though it's a commander, is exiled.
    let mut t = main_phase();
    t.battlefield(P1, "Leyline of the Void");
    let one = pile(&mut t, &[SOLDIER, VADROK], &[VADROK]);
    assert!(t.obj(one).is_token() && t.obj(one).is_commander);
    t.answer_yes(P0, false);
    dies(&mut t, one);
    assert_eq!(names_in(&t, Zone::Exile), [VADROK]);
    assert!(t.obj(the_card(&t, Zone::Exile, VADROK)).is_commander);
    assert!(t.g.command.is_empty() && t.graveyard_size(P0) == 0);
    // It would be returned to its owner's hand: "that permanent" goes there, and the card into
    // the command zone, if P0 wants.
    for back in [true, false] {
        let mut t = main_phase();
        let one = pile(&mut t, &[SOLDIER, VADROK, BEARS], &[VADROK]);
        t.answer_yes(P0, back);
        cast_resolve(&mut t, P1, "Unsummon", &[obj(one)]);
        let (there, hand) = match back {
            true => (vec![VADROK], vec![BEARS]),
            false => (vec![], vec![VADROK, BEARS]),
        };
        assert_eq!(names_in(&t, Zone::Command), there);
        assert_eq!(names_in(&t, Zone::Hand(P0)), hand);
        let zone = if back { Zone::Command } else { Zone::Hand(P0) };
        let vadrok = t.obj(the_card(&t, zone, VADROK));
        assert!(vadrok.is_commander && !vadrok.is_token());
    }
}

#[test]
fn both_commanders_among_the_cards_go_to_the_command_zone() {
    cr!("903.3c", "903.9b", "903.9c", "702.124a");
    let two = ["Tymna the Weaver", "Thrasios, Triton Hero"];
    let mut t = main_phase();
    let one = pile(&mut t, &[two[0], BEARS, two[1]], &two);
    t.answer_yes(P0, true);
    cast_resolve(&mut t, P1, "Unsummon", &[obj(one)]);
    assert_eq!(names_in(&t, Zone::Command), two);
    assert_eq!(names_in(&t, Zone::Hand(P0)), [BEARS]);
}

#[test]
fn a_commanders_other_card_goes_where_the_permanent_would_have_gone() {
    cr!("903.9b", "903.9c");
    // "Put target creature on the bottom of its owner's library.", "... on top of its owner's
    // library.", "... into its owner's library second from the top."
    for (spell, place) in [("Bant Charm", 0), ("Time Ebb", 3), ("Chronostutter", 2)] {
        for cards in [[VADROK, BEARS], [BEARS, VADROK]] {
            let mut t = main_phase();
            for _ in 0..3 {
                t.library_top(P0, "Island");
            }
            let from = t.library_size(P0) - 3;
            let one = pile(&mut t, &cards, &[VADROK]);
            t.answer_yes(P0, true);
            if spell == "Time Ebb" {
                t.set_step(P1, Step::PrecombatMain);
            } else {
                t.answer(P1, DecisionKind::Modes, Answer::Indices(vec![1]));
            }
            cast_resolve(&mut t, P1, spell, &[obj(one)]);
            assert_eq!(names_in(&t, Zone::Command), [VADROK], "{spell}");
            let library = names_in(&t, Zone::Library(P0));
            let at = library.iter().position(|n| n == BEARS);
            let place = if place == 0 { 0 } else { from + place };
            assert_eq!(at, Some(place), "{spell}: {library:?}");
        }
    }
}

#[test]
fn only_the_commanders_permanent_is_split_up() {
    cr!("731.3", "903.9b", "903.9c");
    // P0's commander goes to the command zone instead of the hand, the card with it to the hand;
    // then another creature that was two cards dies.
    let mut t = main_phase();
    let one = pile(&mut t, &[VADROK, BEARS], &[VADROK]);
    let other = merged(&mut t, P0, "Hill Giant", true);
    t.answer_yes(P0, true);
    cast_resolve(&mut t, P1, "Unsummon", &[obj(one)]);
    assert_eq!(names_in(&t, Zone::Command), [VADROK]);
    dies(&mut t, other);
    assert_eq!(names_in(&t, Zone::Hand(P0)), [BEARS]);
    let mut dead = names_in(&t, Zone::Graveyard(P0));
    dead.sort();
    assert_eq!(dead, ["Gemrazer", "Hill Giant"]);
}

#[test]
fn a_commanders_other_cards_are_put_in_order_by_their_owner() {
    cr!("731.3a", "903.9c");
    let giant = "Hill Giant";
    for second in [0, 1] {
        let mut t = main_phase();
        let one = pile(&mut t, &[BEARS, VADROK, giant], &[VADROK]);
        t.answer_yes(P0, true);
        t.answer(
            P0,
            DecisionKind::Order,
            Answer::Indices(vec![1 - second, second]),
        );
        t.set_step(P1, Step::PrecombatMain);
        cast_resolve(&mut t, P1, "Time Ebb", &[obj(one)]);
        assert_eq!(names_in(&t, Zone::Command), [VADROK]);
        assert_eq!(asked_for_an_order(&t), [P0]);
        let library = names_in(&t, Zone::Library(P0));
        let on_top = [BEARS, giant][second];
        assert_eq!(library.last().expect("cards"), on_top, "{library:?}");
    }
}

#[test]
fn whoever_shuffles_a_commanders_other_card_into_the_library_is_the_player_told_to() {
    cr!("109.5", "701.24a", "731.3d", "903.9b", "903.9c");
    interp!("shuffle-instead-shuffled-by-the-owner");
    // P0's commander merged with a Darksteel Colossus, under P1's control: "If Darksteel Colossus
    // would be put into a graveyard from anywhere, reveal Darksteel Colossus and shuffle it into
    // its owner's library instead." P1 sacrifices it.
    for cards in [[VADROK, COLOSSUS], [COLOSSUS, VADROK]] {
        for back in [true, false] {
            let mut t = main_phase();
            t.library_top(P0, "Island");
            let one = pile(&mut t, &cards, &[VADROK]);
            let magic = t.battlefield(P1, "Control Magic");
            assert!(t.g.attach(magic, obj(one)));
            t.settle();
            assert_eq!(t.obj(one).controller, P1);
            let altar = t.battlefield(P1, "Ashnod's Altar");
            let (from, library) = (t.g.turn_events.len(), t.library_size(P0));
            t.answer_choose(P1, &[obj(one)]);
            t.answer_yes(P0, back);
            t.activate(P1, altar, 0, &[]).expect("sacrifice it");
            t.settle();
            // One shuffle, by the player whose permanent it was; nobody puts the cards in order.
            assert_eq!(shuffles(&t, from), [(P0, P1)], "{cards:?} {back}");
            assert!(asked_for_an_order(&t).is_empty(), "{cards:?} {back}");
            let there = if back { vec![VADROK] } else { vec![] };
            assert_eq!(names_in(&t, Zone::Command), there);
            assert_eq!(t.library_size(P0), library + 2 - there.len());
            the_card(&t, Zone::Library(P0), COLOSSUS);
        }
    }
}

// --- Where they go and what moved them ------------------------------------------------------------

#[test]
fn each_card_goes_to_its_owners_zone() {
    cr!("400.3", "731.3");
    // (No effect merges cards of two players: a creature spell mutates onto a creature with the
    // same owner, CR 702.140a.)
    for bounced in [true, false] {
        let mut t = main_phase();
        let one = t.battlefield(P0, BEARS);
        let other = t.g.create_card_object(card("Gemrazer"), P1, Zone::Nowhere);
        merge::merge(&mut t.g, other, one, false);
        t.settle();
        assert!(t.obj(one).has_keyword(KeywordKind::Reach));
        let zone = if bounced {
            cast_resolve(&mut t, P0, "Unsummon", &[obj(one)]);
            Zone::Hand
        } else {
            dies(&mut t, one);
            Zone::Graveyard
        };
        the_card(&t, zone(P0), BEARS);
        the_card(&t, zone(P1), "Gemrazer");
    }
}

#[test]
fn each_card_moves_for_the_reason_the_permanent_does() {
    cr!("713.8", "731.3");
    // Sacrificed for "As an additional cost to cast this spell, sacrifice a creature.",
    // destroyed, exiled, and returned by P1's spells.
    for (by, spell, cause, to) in [
        (
            P0,
            "Village Rites",
            MoveCause::Sacrifice,
            Zone::Graveyard(P0),
        ),
        (P1, "Murder", MoveCause::Destroy, Zone::Graveyard(P0)),
        (P1, "Swords to Plowshares", MoveCause::Exile, Zone::Exile),
        (P1, "Unsummon", MoveCause::Return, Zone::Hand(P0)),
    ] {
        for case in 0..3 {
            let mut t = main_phase();
            let one = match case {
                2 => melded(&mut t, P0, RATS, "Chittering Host"),
                _ => merged(&mut t, P0, BEARS, case == 0),
            };
            let from = t.g.turn_events.len();
            if by == P0 {
                t.answer_choose(P0, &[obj(one)]);
                cast_resolve(&mut t, by, spell, &[]);
            } else {
                cast_resolve(&mut t, by, spell, &[obj(one)]);
            }
            let moved = t.g.turn_events[from..].iter().filter_map(|e| match e {
                Event::ZoneChange {
                    new,
                    to: z,
                    cause,
                    by,
                    ..
                } if *z == to => {
                    let o = t.obj(*new);
                    (o.prev == Some(one)).then_some((*cause, *by))
                }
                _ => None,
            });
            let moved: Vec<_> = moved.collect();
            assert_eq!(moved.len(), 2, "{spell}: {}", t.dump_log());
            assert_eq!(moved[0], moved[1], "{spell}");
            if spell != "Murder" {
                assert_eq!(moved[0].1, Some(by), "{spell}");
            }
            if matches!(cause, MoveCause::Sacrifice | MoveCause::Destroy) {
                assert_eq!(moved[0].0, cause);
            }
        }
    }
}

// --- Who puts them in order -----------------------------------------------------------------------

#[test]
fn cards_shuffled_into_a_library_arent_put_in_order() {
    cr!("701.24a", "713.8a", "731.3a");
    // "The owner of target nonland permanent shuffles it into their library, then draws two
    // cards." (P1 can't tell, either, that there was anything to arrange.)
    for case in 0..4 {
        let mut t = main_phase();
        let one = match case {
            2 => melded(&mut t, P0, RATS, "Chittering Host"),
            3 => pile(&mut t, &[BEARS, VADROK, "Hill Giant"], &[VADROK]),
            _ => merged(&mut t, P0, BEARS, case == 0),
        };
        t.answer_yes(P0, true);
        let from = t.g.turn_events.len();
        cast_resolve(&mut t, P1, "Oblation", &[obj(one)]);
        assert!(!t.g.is_live(one));
        assert_eq!(t.g.command.len(), usize::from(case == 3));
        assert_eq!(shuffles(&t, from), [(P0, P0)]);
        assert!(asked_for_an_order(&t).is_empty());
    }
}

#[test]
fn the_player_whose_effect_exiles_it_instead_orders_its_cards() {
    cr!("613.7m", "713.8b", "731.3b");
    interp!("exiled-by-the-ability-whose-replacement-effect-exiles");
    // P0's creature has lethal damage; P1's Leyline of the Void exiles it instead.
    for first in [0, 1] {
        for case in 0..2 {
            let mut t = main_phase();
            let (one, cards) = match case {
                0 => (merged(&mut t, P0, BEARS, true), ["Gemrazer", BEARS]),
                _ => (melded(&mut t, P0, RATS, "Chittering Host"), RATS),
            };
            t.battlefield(P1, "Leyline of the Void");
            t.answer(
                P1,
                DecisionKind::Order,
                Answer::Indices(vec![first, 1 - first]),
            );
            let source = t.battlefield(P0, "Hill Giant");
            t.g.deal_damage(source, obj(one), 9, false);
            t.settle();
            assert_eq!(asked_for_an_order(&t), [P1]);
            let [a, b] = cards.map(|c| t.obj(the_card(&t, Zone::Exile, c)).timestamp);
            assert_eq!(a < b, first == 0, "{case}");
        }
    }
}

#[test]
fn nobody_orders_the_cards_exiled_from_under_a_token() {
    cr!("731.3b", "731.3e");
    // "If a merged permanent is exiled, the player who exiles it ...": this one is put into the
    // graveyard, and Leyline of the Void exiles the cards under the token.
    let mut t = main_phase();
    t.battlefield(P1, "Leyline of the Void");
    let one = pile(&mut t, &[SOLDIER, BEARS, "Hill Giant"], &[]);
    cast_resolve(&mut t, P1, "Murder", &[obj(one)]);
    assert_eq!(names_in(&t, Zone::Exile), [BEARS, "Hill Giant"]);
    assert!(asked_for_an_order(&t).is_empty());
}

#[test]
fn cards_put_on_the_bottom_in_a_random_order_arent_put_in_order() {
    cr!("101.1", "731.3a");
    use crate::r703_common::run_effect;
    use mtg_engine::ability::{Destination, Effect, LibraryPosition, Sel, ZoneKind};
    // "... each player puts all creatures they control on the bottom of their deck in a random
    // order." (Terminus, End of the Line, a plane whose text isn't supported.)
    let mut seen = std::collections::BTreeSet::new();
    for i in 0..16 {
        let mut t = main_phase();
        for _ in 0..i {
            t.g.shuffle_library(P0);
        }
        t.library_top(P0, "Island");
        let one = merged(&mut t, P0, BEARS, true);
        let mut to = Destination::zone(ZoneKind::Library);
        to.position = LibraryPosition::BottomRandom;
        let what = Sel::Target(0);
        run_effect(&mut t, P1, None, Effect::Move { what, to }, &[obj(one)]);
        assert!(asked_for_an_order(&t).is_empty());
        let mut library = names_in(&t, Zone::Library(P0));
        library.truncate(2);
        seen.insert(library);
    }
    let orders = [["Gemrazer", BEARS], [BEARS, "Gemrazer"]];
    let orders = orders.map(|o| o.map(String::from).to_vec());
    assert_eq!(seen, orders.into_iter().collect());
}

// --- Exiled with an object ----------------------------------------------------------------------

#[test]
fn each_card_is_exiled_with_the_object_that_exiled_the_permanent() {
    cr!("406.6", "607.2a", "607.5", "713.8d", "731.3d");
    supported("Void Maw");
    // "If another creature would die, exile it instead. Put a card exiled with this creature into
    // its owner's graveyard: This creature gets +2/+2 until end of turn."
    for (case, copied) in (0..3).flat_map(|n| [(n, false), (n, true)]) {
        let mut t = main_phase();
        let mut maw = t.battlefield(P1, "Void Maw");
        if copied {
            // A copy of it has the two abilities, linked to each other.
            t.answer_yes(P1, true);
            t.answer_choose(P1, &[obj(maw)]);
            let clone = t.enter(P1, "Clone");
            t.g.move_object(maw, Zone::Hand(P1), MoveCause::Effect, None);
            t.settle();
            maw = clone;
            assert_eq!(t.obj(maw).chars.name, "Void Maw");
        }
        let one = match case {
            2 => melded(&mut t, P0, RATS, "Chittering Host"),
            _ => merged(&mut t, P0, BEARS, case == 0),
        };
        dies(&mut t, one);
        assert_eq!(t.g.exile.len(), 2);
        t.g.turn.priority = Some(P1);
        for n in 1..=2 {
            t.activate(P1, maw, 0, &[]).expect("a card exiled with it");
            t.resolve();
            assert_eq!(t.pt(maw), (4 + 2 * n, 5 + 2 * n), "{case}");
            assert_eq!(t.graveyard_size(P0), n as usize);
        }
        assert!(t.activate(P1, maw, 0, &[]).is_err());
    }
}

// --- What finds them ----------------------------------------------------------------------------

/// `creature` dies, and Blind Hunter's haunt ability ("When this creature dies, exile it haunting
/// target creature.") targets `host`; it's on the stack.
fn haunting(t: &mut TestGame, creature: ObjectId, host: ObjectId) {
    t.answer_targets(P0, &[obj(host)]);
    dies(t, creature);
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
}

/// `host` dies: "When ... the creature it haunts dies, target player loses 2 life and you gain 2
/// life." for as many cards as haunt it.
fn haunted(t: &mut TestGame, host: ObjectId, times: i32) {
    let (one, other) = (t.life(P0), t.life(P1));
    t.answer_targets(P0, &[Entity::Player(P1)]);
    dies(t, host);
    t.resolve_all();
    let change = (t.life(P0) - one, t.life(P1) - other);
    assert_eq!(change, (2 * times, -2 * times), "{}", t.dump_log());
}

#[test]
fn haunt_finds_each_card_that_is_still_where_it_was_put() {
    cr!("400.7e", "603.6c", "702.55a", "702.55b", "702.55c", "731.3c", "903.9a");
    supported(HUNTER);
    // Each of three cards, with Blind Hunter on the bottom.
    let mut t = main_phase();
    let host = t.battlefield(P1, "Hill Giant");
    let one = merged(&mut t, P0, HUNTER, true);
    mutate_with(&mut t, P0, "Dreamtail Heron", one, true);
    haunting(&mut t, one, host);
    t.resolve();
    let mut exiled = names_in(&t, Zone::Exile);
    exiled.sort();
    assert_eq!(exiled, [HUNTER, "Dreamtail Heron", "Gemrazer"]);
    haunted(&mut t, host, 1);
    // On top of it P0's commander, which is put into the command zone before that.
    let mut t = main_phase();
    let host = t.battlefield(P1, "Hill Giant");
    let one = pile(&mut t, &[VADROK, HUNTER], &[VADROK]);
    t.answer_yes(P0, true);
    haunting(&mut t, one, host);
    assert_eq!(names_in(&t, Zone::Command), [VADROK]);
    t.resolve();
    assert_eq!(names_in(&t, Zone::Exile), [HUNTER]);
    assert_eq!(names_in(&t, Zone::Command), [VADROK]);
    haunted(&mut t, host, 1);
    // One of the cards is exiled from the graveyard in response: "Exile target card from a
    // graveyard." It isn't exiled again, and doesn't haunt if it's Blind Hunter.
    for card in [HUNTER, "Gemrazer"] {
        let mut t = main_phase();
        let host = t.battlefield(P1, "Hill Giant");
        let one = merged(&mut t, P0, HUNTER, true);
        haunting(&mut t, one, host);
        let there = the_card(&t, Zone::Graveyard(P0), card);
        t.g.turn.priority = Some(P1);
        cast(&mut t, P1, "Cremate", &[obj(there)]);
        t.resolve();
        let gone = the_card(&t, Zone::Exile, card);
        t.resolve();
        assert_eq!(the_card(&t, Zone::Exile, card), gone);
        assert_eq!(t.g.exile.len(), 2);
        haunted(&mut t, host, i32::from(card != HUNTER));
    }
}

#[test]
fn a_card_exiled_from_under_a_token_haunts() {
    cr!("406.7", "702.55a", "702.55b", "731.3c", "731.3e");
    // The permanent, a token, is put into the graveyard: its haunt ability triggers. The card
    // under it is exiled instead of being put there, and is one of the objects "it" became: it's
    // exiled anew, haunting the creature.
    let mut t = main_phase();
    t.battlefield(P1, "Leyline of the Void");
    let host = t.battlefield(P1, "Hill Giant");
    let one = pile(&mut t, &[SOLDIER, HUNTER], &[]);
    haunting(&mut t, one, host);
    the_card(&t, Zone::Exile, HUNTER);
    t.resolve();
    the_card(&t, Zone::Exile, HUNTER);
    haunted(&mut t, host, 1);
}

#[test]
fn that_creature_is_what_it_was_though_none_of_its_cards_is_left() {
    cr!("603.10a", "608.2h", "731.3c");
    supported("Proper Burial");
    // "Whenever a creature you control dies, you gain life equal to that creature's toughness."
    // P1 exiles P0's graveyard in response. Gemrazer is 4/4, Grizzly Bears 2/2, Chittering Host
    // 5/6.
    for case in 0..3 {
        let mut t = main_phase();
        t.battlefield(P0, "Proper Burial");
        let (one, toughness) = match case {
            2 => (melded(&mut t, P0, RATS, "Chittering Host"), 6),
            _ => (
                merged(&mut t, P0, BEARS, case == 0),
                if case == 0 { 4 } else { 2 },
            ),
        };
        dies(&mut t, one);
        assert_eq!(t.stack_len(), 1);
        let crypt = t.battlefield(P1, "Tormod's Crypt");
        t.g.turn.priority = Some(P1);
        t.activate(P1, crypt, 0, &[Entity::Player(P0)])
            .expect("exile them");
        t.resolve();
        assert_eq!(t.graveyard_size(P0), 0);
        t.resolve();
        assert_eq!(t.life(P0), 20 + toughness, "{case}");
    }
}

#[test]
fn a_library_is_shuffled_though_none_of_the_cards_is_left() {
    cr!("400.7e", "701.24c", "731.3c");
    let dragon = "Alabaster Dragon";
    supported(dragon);
    // "When this creature dies, shuffle it into its owner's library." P1 exiles P0's graveyard in
    // response, or doesn't.
    for cards in [&[dragon][..], &["Gemrazer", dragon], &[dragon, "Gemrazer"]] {
        for gone in [true, false] {
            let mut t = main_phase();
            let one = pile(&mut t, cards, &[]);
            dies(&mut t, one);
            assert_eq!(t.stack_len(), 1);
            if gone {
                let crypt = t.battlefield(P1, "Tormod's Crypt");
                t.g.turn.priority = Some(P1);
                t.activate(P1, crypt, 0, &[Entity::Player(P0)])
                    .expect("exile them");
                t.resolve();
            }
            assert_eq!(t.graveyard_size(P0) == 0, gone);
            let (from, library) = (t.g.turn_events.len(), t.library_size(P0));
            t.resolve();
            let case = format!("{cards:?} {gone}: {}", t.dump_log());
            assert_eq!(shuffles(&t, from), [(P0, P0)], "{case}");
            let found = if gone { 0 } else { cards.len() };
            assert_eq!(t.library_size(P0), library + found, "{case}");
        }
    }
}

#[test]
fn one_of_the_creatures_that_died_is_a_creature_not_one_of_its_cards() {
    cr!("608.2d", "713.8c", "713.8e", "731.3", "731.3c");
    supported("Rinoa, Angel Wing");
    // "Whenever one or more attacking creatures you control die, you may return one of them to the
    // battlefield tapped under its owner's control with a flying counter on it." Two died: Hill
    // Giant, and the one that was two cards.
    for case in 0..3 {
        let mut t = main_phase();
        t.battlefield(P0, "Rinoa, Angel Wing");
        let giant = t.battlefield(P0, "Hill Giant");
        let (one, cards) = match case {
            2 => (melded(&mut t, P0, RATS, "Chittering Host"), RATS),
            _ => (merged(&mut t, P0, BEARS, case == 0), [BEARS, "Gemrazer"]),
        };
        t.g.obj_mut(one).summoning_sick = false;
        // (Chittering Host has menace, and gave it to the others.)
        let [a, b, c, d] = [(); 4].map(|()| t.battlefield(P1, "Craw Wurm"));
        t.answer_choose_moved(P0, &[obj(one)]);
        let at = |c| (c, Entity::Player(P1));
        t.attack(
            &[at(one), at(giant)],
            &[(a, one), (b, one), (c, giant), (d, giant)],
        );
        let chosen = t.asked().into_iter().filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates.len()),
            _ => None,
        });
        assert_eq!(chosen.last(), Some(2), "{case}: {}", t.dump_log());
        for card in cards {
            let back = t.named_on_battlefield(card);
            assert_eq!(back.len(), 1, "{case}: {card}: {}", t.dump_log());
            assert!(t.obj(back[0]).tapped);
            assert_eq!(t.counters(back[0], "flying"), 1);
        }
        assert_eq!(names_in(&t, Zone::Graveyard(P0)), ["Hill Giant"]);
    }
}

/// P0 crafts with `what` and six Ornithopters: "Craft with six artifacts {4}". The ability is on
/// the stack.
fn craft(t: &mut TestGame, what: ObjectId) {
    let uid = activated_uid(t, what, 0);
    let six: Vec<Entity> = (0..6)
        .map(|_| obj(t.battlefield(P0, "Ornithopter")))
        .collect();
    t.lands(P0, "Wastes", 4);
    t.answer_choose(P0, &six);
    t.g.turn.priority = Some(P0);
    t.g.activate_ability(P0, what, uid).expect("craft");
    t.settle();
}

#[test]
fn a_card_exiled_to_craft_returns_only_if_its_still_exiled() {
    cr!("400.7", "702.167a", "712.11a", "731.3c", "903.9a");
    let (tetzin, colossus) = ("Tetzin, Gnome Champion", "The Golden-Gear Colossus");
    // "({4}, Exile this artifact, Exile the six ...: Return this card transformed under its owner's
    // control. Craft only as a sorcery.)" P0's commander may be put into the command zone before
    // that. Gemrazer, exiled with it, has no back face and stays exiled.
    for back in [false, true] {
        for with_gemrazer in [false, true] {
            let mut t = main_phase();
            let cards = [tetzin, "Gemrazer"];
            let cards = if with_gemrazer {
                &cards[..]
            } else {
                &cards[..1]
            };
            let one = pile(&mut t, cards, &[tetzin]);
            t.answer_yes(P0, back);
            craft(&mut t, one);
            let zone = if back { Zone::Command } else { Zone::Exile };
            the_card(&t, zone, tetzin);
            t.resolve_all();
            let returned = t.named_on_battlefield(colossus).len();
            assert_eq!(returned, usize::from(!back), "{}", t.dump_log());
            assert_eq!(t.g.command.len(), usize::from(back));
            assert_eq!(t.in_exile("Gemrazer"), with_gemrazer);
            let ornithopters = t.g.find_in_zone(Zone::Exile, "Ornithopter");
            assert_eq!(ornithopters.len(), 6);
        }
    }
}
