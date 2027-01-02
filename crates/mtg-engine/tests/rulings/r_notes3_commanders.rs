//! Notes on Marvel Super Heroes and Mystery Booster Commander Edition (item rulings-notes-3):
//! commanders. Spells that look at them, partners, and a sorcery that can be one.

use crate::r_notes1_common::*;
use crate::r_s01_common::supported;
use crate::r_s05_common::move_to;
use crate::r_s06_common::give_control;
use crate::r_s07_common::cast_methods;
use crate::r_s13_common::{commander, commander_game};
use crate::r_s25_common::{abilities_from, spell_copies, targets_of};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

const ISAMARU: &str = "Isamaru, Hound of Konda";

/// Puts the real card onto the battlefield under `p`'s control as `p`'s commander.
fn leader(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = commander(t, p, name);
    move_to(t, id, Zone::Battlefield).unwrap()
}

/// Records that `p`'s commander has been cast `n` times from the command zone.
fn set_casts(t: &mut TestGame, p: PlayerId, id: ObjectId, n: u32) {
    let key = mtg_engine::kw::partner::commander_key(&t.g, id);
    t.g.players[p.idx()].commander_casts.insert(key, n);
}

#[test]
fn ancestral_communion_copies_itself_once_with_any_of_your_commanders() {
    cr!("603.2", "702.124e", "903.3", "707.10");
    release_note!("Ancestral Communion", "36a926a1");
    const COMMUNION: &str = "Ancestral Communion";
    supported(COMMUNION);
    const AKROMA: &str = "Akroma, Vision of Ixidor";
    const KRARK: &str = "Krark, the Thumbless";
    // Which of P0's two commanders P0 controls; and P1's commander, or P0's under P1's control.
    for (akroma, krark, stolen, copies) in [
        (true, true, false, 1),
        (true, false, false, 1),
        (false, true, false, 1),
        (false, false, false, 0),
        (true, false, true, 0),
    ] {
        let mut t = commander_game();
        // Krark's own coin flip would copy the spell or return it: he has no abilities here.
        for (name, there) in [(AKROMA, akroma), (KRARK, krark)] {
            let id = commander(&mut t, P0, name);
            if there {
                let id = move_to(&mut t, id, Zone::Battlefield).unwrap();
                crate::r_s26_common::modify_until_eot(
                    &mut t,
                    id,
                    vec![mtg_engine::ability::Modification::RemoveAllAbilities],
                );
                if stolen {
                    give_control(&mut t, id, P1);
                }
            }
        }
        // P1's commander, under P0's control, isn't P0's.
        let other = leader(&mut t, P1, ISAMARU);
        give_control(&mut t, other, P0);
        let cards = [t.graveyard(P0, "Forest"), t.graveyard(P0, "Grizzly Bears")];
        let spell = cast_rich(&mut t, P0, COMMUNION, &[e(cards[0])]);
        t.settle();
        assert_eq!(abilities_from(&t, spell).len(), copies);
        assert_eq!(t.stack_len(), 1 + copies);
        if copies == 0 {
            t.resolve_all();
            assert_eq!(t.zone(cards[1]), Zone::Graveyard(P0));
            continue;
        }
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[e(cards[1])]);
        t.resolve();
        assert_eq!(spell_copies(&t).len(), 1);
        assert_eq!(targets_of(&t, spell_copies(&t)[0]), vec![e(cards[1])]);
        t.resolve_all();
        for c in cards {
            assert_eq!(t.zone(c), Zone::Hand(P0));
        }
    }
    // The commander is looked for as the spell is cast; it may be gone as the ability resolves.
    let mut t = commander_game();
    let akroma = leader(&mut t, P0, AKROMA);
    let cards = [t.graveyard(P0, "Forest"), t.graveyard(P0, "Island")];
    cast_rich(&mut t, P0, COMMUNION, &[e(cards[0])]);
    t.settle();
    t.answer_yes(P0, false);
    move_to(&mut t, akroma, Zone::Library(P0));
    t.clear_answers();
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[e(cards[1])]);
    t.resolve_all();
    assert!(cards.iter().all(|c| t.zone(*c) == Zone::Hand(P0)));
}

#[test]
fn hatut_zerazes_copies_come_first_and_even_if_the_spell_is_countered() {
    cr!("603.2", "608.2h", "707.10", "707.10f", "405.5");
    release_note!("Hatut Zeraze Strike Force", "d461cc5a");
    const FORCE: &str = "Hatut Zeraze Strike Force";
    supported(FORCE);
    for casts in 0..=3u32 {
        // The spell resolves; it's countered; it's returned to its owner's hand.
        for answer in [None, Some("Counterspell"), Some("Unsubstantiate")] {
            let gone = answer.is_some();
            let mut t = commander_game();
            let own = commander(&mut t, P0, ISAMARU);
            set_casts(&mut t, P0, own, casts);
            // P1's casts don't count.
            let other = commander(&mut t, P1, "Kid Loki");
            set_casts(&mut t, P1, other, 5);
            let spell = cast_rich(&mut t, P0, FORCE, &[]);
            t.settle();
            let trigger = abilities_from(&t, spell);
            assert_eq!(trigger.len(), 1);
            if let Some(answer) = answer {
                cast_rich(&mut t, P1, answer, &[e(spell)]);
                t.resolve();
                let to = match answer {
                    "Counterspell" => Zone::Graveyard(P0),
                    _ => Zone::Hand(P0),
                };
                assert_eq!(t.zone(spell), to);
                assert_eq!(t.g.stack, trigger);
            }
            t.resolve();
            let copies = spell_copies(&t);
            assert_eq!(copies.len(), casts as usize, "{casts} {answer:?}");
            // All above the spell, and resolving first, into tokens.
            assert_eq!(t.g.stack[t.g.stack.len() - copies.len()..], copies[..]);
            if !gone {
                assert_eq!(t.g.stack[0], spell);
            }
            for n in 1..=copies.len() {
                t.resolve();
                let made = t.named_on_battlefield(FORCE);
                assert_eq!(made.len(), n);
                assert!(made.iter().all(|i| t.g.obj(*i).is_token()));
                // The enters ability of each.
                t.resolve();
                assert_eq!(t.zone(spell) == Zone::Stack, !gone);
            }
            t.resolve_all();
            assert_eq!(
                t.named_on_battlefield(FORCE).len(),
                copies.len() + usize::from(!gone)
            );
        }
    }
}

// --- Ashaya's Enduring Bond, a sorcery as commander ------------------------------------------------------------------

const BOND: &str = "Ashaya's Enduring Bond";

#[test]
fn a_sorcery_can_be_a_commander_like_any_other() {
    cr!("903.8", "903.9a", "903.9b", "903.3");
    release_note!("Ashaya's Enduring Bond", "c7bc67f5");
    supported(BOND);
    // It can lead a deck.
    let pair = vec![mtg_engine::card::card(BOND)];
    let mut deck = pair.clone();
    deck.extend((0..99).map(|_| mtg_engine::card::card("Wastes")));
    assert!(
        mtg_engine::kw::partner::check_commander_deck(&deck, &pair, &[], false).is_empty(),
        "Ashaya's Enduring Bond can be your commander"
    );
    // Cast three times from the command zone: {1}{R}{G}, then {2} and {4} more. After resolving it
    // goes to the graveyard, and P0 puts it into the command zone.
    let mut t = commander_game();
    let mut card = commander(&mut t, P0, BOND);
    t.battlefield(P0, ISAMARU);
    for extra in [0usize, 2, 4] {
        for i in 0..8 {
            // Whatever discover finds is put into P0's hand.
            t.library_top(P0, if i % 2 == 0 { "Memnite" } else { "Forest" });
        }
        only_mana(&mut t, P0, &format!("RG{}", "C".repeat(extra)));
        assert!(cast_methods(&mut t, P0, card).is_empty(), "{extra}");
        only_mana(&mut t, P0, &format!("RG{}", "C".repeat(1 + extra)));
        t.cast(P0, card).go();
        assert_eq!(mana_left(&t, P0), 0);
        t.answer_yes(P0, false);
        t.answer_yes(P0, true);
        t.resolve();
        t.settle();
        t.clear_answers();
        assert_eq!(t.zone(card), Zone::Command, "{extra}");
        card = t.g.current(card);
        assert!(t.g.obj(card).is_commander);
    }
    // Countered, exiled, returned to hand, put into the library: the same choice each time, and
    // P0 may leave it there.
    for zone in [
        Zone::Graveyard(P0),
        Zone::Exile,
        Zone::Hand(P0),
        Zone::Library(P0),
    ] {
        for back in [true, false] {
            let mut t = commander_game();
            let card = commander(&mut t, P0, BOND);
            t.battlefield(P0, ISAMARU);
            only_mana(&mut t, P0, "RGC");
            t.cast(P0, card).go();
            t.answer_yes(P0, back);
            // Off the stack before it resolves.
            move_to(&mut t, card, zone);
            assert_eq!(
                t.zone(card),
                if back { Zone::Command } else { zone },
                "{zone:?}"
            );
            assert!(t.obj_now(card).is_commander);
        }
    }
    // In a deck it isn't leading, it's no commander: it stays in the graveyard, unasked.
    let mut t = commander_game();
    t.battlefield(P0, ISAMARU);
    let card = t.hand(P0, BOND);
    only_mana(&mut t, P0, "RGC");
    t.library_top(P0, "Memnite");
    t.cast(P0, card).go();
    t.answer_yes(P0, false);
    t.answer_yes(P0, true);
    t.resolve();
    t.settle();
    assert_eq!(t.zone(card), Zone::Graveyard(P0));
}

#[test]
fn a_legendary_sorcery_is_only_harder_to_cast() {
    cr!("205.4e", "205.4d", "704.5j");
    release_note!("Ashaya's Enduring Bond", "d6610a29");
    let mut t = TestGame::new(2);
    let two = [t.hand(P0, BOND), t.hand(P0, BOND)];
    rich(&mut t, P0);
    let can = |t: &mut TestGame, c| !cast_methods(t, P0, c).is_empty();
    assert!(!can(&mut t, two[0]));
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, ISAMARU);
    assert!(
        !can(&mut t, two[0]),
        "P1's {ISAMARU}, P0's nonlegendary {bears:?}"
    );
    let dog = t.battlefield(P0, ISAMARU);
    assert!(can(&mut t, two[0]));
    move_to(&mut t, dog, Zone::Exile);
    t.battlefield(P0, "Jace Beleren");
    assert!(can(&mut t, two[0]));
    // Two of them on the stack (Leyline of Anticipation: "You may cast spells as though they had
    // flash"), in the graveyard, in hand, in exile: nothing like the legend rule touches them.
    t.battlefield(P0, "Leyline of Anticipation");
    for c in two {
        rich(&mut t, P0);
        t.cast(P0, c).go();
        t.settle();
    }
    assert_eq!(t.stack_len(), 2);
    // The legendary permanent is needed only to cast them.
    let jace = t.named_on_battlefield("Jace Beleren")[0];
    move_to(&mut t, jace, Zone::Exile);
    let hand = t.hand_size(P0);
    for _ in 0..2 {
        t.library_top(P0, "Memnite");
        t.answer_yes(P0, false);
    }
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 2);
    for zone in [Zone::Graveyard(P0), Zone::Hand(P0), Zone::Exile] {
        for c in two {
            move_to(&mut t, c, zone);
        }
        t.settle();
        assert!(two.iter().all(|c| t.zone(*c) == zone), "{zone:?}");
    }
}
