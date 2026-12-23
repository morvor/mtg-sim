//! One player choosing for each of several players or objects ("for each opponent, exile a
//! creature card they revealed", "for each of those tokens, you may attach an Equipment you
//! control to it"): every choice is made first, without what's already picked, then the
//! actions happen at once (CR 608.2f; `simultaneous.rs`; register
//! `choices-for-each-player-made-in-turn`). Tempt with Immortality's repetitions still go one
//! after another.

use crate::r_p067_common::{mana, o};
use crate::r_s01_common::{asked_since, supported, tokens, watch};
use crate::r_s06_common::attached_to;
use mtg_engine::decision::Decision;
use mtg_engine::game::Game;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn is_choose(d: &Decision) -> bool {
    matches!(d, Decision::ChooseEntities { .. })
}

/// How many attachments are attached to something, and how many cards are in exile.
fn attached_and_exiled(g: &Game) -> (usize, usize) {
    let attached = g.permanents().filter(|x| x.attached_to.is_some()).count();
    (attached, g.exile.len())
}

#[test]
fn equipment_for_each_token_is_chosen_first_then_attached_at_once() {
    cr!("608.2f", "701.3a");
    interp!("choices-for-each-player-made-in-turn");
    ruling!(
        "Goldwardens' Gambit",
        "You choose which Equipment to attach to each token, then attach those Equipment all at once."
    );
    ruling!(
        "Reckless Crew",
        "All Equipment you decide to attach to tokens become attached at the same time."
    );
    for spell in ["Goldwardens' Gambit", "Reckless Crew"] {
        supported(spell);
        let mut t = TestGame::new(2);
        let eq = [
            t.battlefield(P0, "Bonesplitter"),
            t.battlefield(P0, "Leonin Scimitar"),
        ];
        let s = t.hand(P0, spell);
        mana(&mut t, P0, ManaType::R, 2);
        mana(&mut t, P0, ManaType::C, 6);
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(eq[1])]);
        t.answer_choose(P0, &[o(eq[0])]);
        t.cast(P0, s).go();
        let seen = watch(&mut t, P0, is_choose, attached_and_exiled);
        t.resolve_all();
        // Nothing is attached yet as the second one is chosen.
        assert_eq!(*seen.lock().unwrap(), [(0, 0), (0, 0)], "{spell}");
        let toks = tokens(&t, P0);
        assert_eq!(attached_to(&t, eq[1]), Some(o(toks[0])), "{spell}");
        assert_eq!(attached_to(&t, eq[0]), Some(o(toks[1])), "{spell}");
    }
}

#[test]
fn inventory_management_attaches_everything_at_once() {
    cr!("608.2f", "701.3a");
    interp!("choices-for-each-player-made-in-turn");
    supported("Inventory Management");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let eq = [
        t.battlefield(P0, "Bonesplitter"),
        t.battlefield(P0, "Leonin Scimitar"),
    ];
    let im = t.hand(P0, "Inventory Management");
    mana(&mut t, P0, ManaType::R, 1);
    mana(&mut t, P0, ManaType::W, 1);
    let giant = t.battlefield(P0, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    // Two may go to the same creature: it isn't used up by the first.
    t.answer_choose(P0, &[o(giant)]);
    t.answer_choose(P0, &[o(giant)]);
    t.cast(P0, im).go();
    let seen = watch(&mut t, P0, is_choose, attached_and_exiled);
    t.resolve_all();
    assert_eq!(*seen.lock().unwrap(), [(0, 0), (0, 0)]);
    for e in eq {
        assert_eq!(attached_to(&t, e), Some(o(giant)));
    }
    // 3/3 with +2/+0 and +1/+1.
    assert_eq!(t.pt(giant), (6, 4));
    assert_eq!(t.pt(bears), (2, 2));
}

#[test]
fn valki_exiles_the_chosen_cards_at_once() {
    cr!("608.2f", "406.1");
    interp!("choices-for-each-player-made-in-turn");
    supported("Valki, God of Lies // Tibalt, Cosmic Impostor");
    let mut t = TestGame::new(3);
    let theirs = [t.hand(P1, "Grizzly Bears"), t.hand(P2, "Hill Giant")];
    for p in [P1, P2] {
        t.hand(p, "Gray Ogre");
    }
    for c in theirs {
        t.answer_choose(P0, &[o(c)]);
    }
    let seen = watch(&mut t, P0, is_choose, attached_and_exiled);
    let valki = t.enter(P0, "Valki, God of Lies // Tibalt, Cosmic Impostor");
    t.resolve_all();
    // P2's card is chosen before P1's is exiled.
    assert_eq!(*seen.lock().unwrap(), [(0, 0), (0, 0)]);
    for c in theirs {
        assert_eq!(t.zone(t.g.current(c)), Zone::Exile);
    }
    assert!(t.in_hand(P1, "Gray Ogre") && t.in_hand(P2, "Gray Ogre"));
    // Both are exiled with Valki, until it leaves.
    let v = t.g.current(valki);
    t.g.destroy(v, None);
    t.settle();
    assert!(t.in_hand(P1, "Grizzly Bears") && t.in_hand(P2, "Hill Giant"));
}

#[test]
fn liberated_livestocks_auras_enter_at_once_and_none_is_picked_twice() {
    cr!("608.2f", "303.4f");
    interp!("choices-for-each-player-made-in-turn");
    supported("Liberated Livestock");
    let mut t = TestGame::new(2);
    let auras = [t.hand(P0, "Holy Strength"), t.graveyard(P0, "Rancor")];
    // "Whenever an enchantment you control enters, ...": both Auras enter together, so
    // each choice is made before either is there.
    let ll = t.battlefield(P0, "Liberated Livestock");
    for _ in 0..3 {
        t.answer_yes(P0, true);
    }
    t.answer_choose(P0, &[o(auras[0])]);
    // Naming the first one again: it's taken, so the other is what's left.
    t.answer_choose(P0, &[o(auras[0])]);
    let seen = watch(&mut t, P0, is_choose, attached_and_exiled);
    let from = t.asked().len();
    t.g.destroy(ll, None);
    t.settle();
    t.resolve_all();
    assert!(seen.lock().unwrap().iter().all(|s| *s == (0, 0)));
    let offered: Vec<Vec<Entity>> = asked_since(&t, from)
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        })
        .collect();
    assert_eq!(offered.first().map(Vec::len), Some(2), "{offered:?}");
    assert!(
        offered[1..].iter().all(|c| !c.contains(&o(auras[0]))),
        "{offered:?}"
    );
    let on: Vec<_> = auras.iter().map(|a| attached_to(&t, *a)).collect();
    assert!(on[0].is_some() && on[1].is_some(), "{}", t.dump_log());
    assert_ne!(on[0], on[1]);
}

#[test]
fn buzzcrushers_lands_are_all_chosen_before_any_is_destroyed() {
    cr!("608.2f", "701.8a");
    interp!("choices-for-each-player-made-in-turn");
    supported("Krenko's Buzzcrusher");
    fn nonbasics(g: &Game) -> usize {
        g.permanents()
            .filter(|x| x.is(CardType::Land) && !x.chars.has_supertype(Supertype::Basic))
            .count()
    }
    let mut t = TestGame::new(3);
    let lands = [
        t.battlefield(P1, "Wasteland"),
        t.battlefield(P2, "Strip Mine"),
    ];
    for l in lands {
        t.answer_choose(P0, &[o(l)]);
    }
    let seen = watch(&mut t, P0, is_choose, nonbasics);
    t.enter(P0, "Krenko's Buzzcrusher");
    t.resolve_all();
    assert_eq!(*seen.lock().unwrap(), [2, 2]);
    assert!(t.in_graveyard(P1, "Wasteland") && t.in_graveyard(P2, "Strip Mine"));
}

#[test]
fn tempt_with_immortality_returns_your_cards_one_after_another() {
    cr!("608.2c", "707.5");
    interp!("choices-for-each-player-made-in-turn");
    ruling!(
        "Tempt with Immortality",
        "Then, the effect happens again for you a number of times equal to the number of opponents who accepted."
    );
    supported("Tempt with Immortality");
    // The Clone returned for the second opponent who accepted may enter as a copy of the
    // Giant returned for the first.
    let mut t = TestGame::new(3);
    let first = t.graveyard(P0, "Grizzly Bears");
    let giant = t.graveyard(P0, "Hill Giant");
    let clone = t.graveyard(P0, "Clone");
    for p in [P1, P2] {
        t.graveyard(p, "Gray Ogre");
        t.answer_yes(p, true);
    }
    let lions = t.battlefield(P1, "Savannah Lions");
    for c in [first, giant, clone, lions] {
        t.answer_choose(P0, &[o(c)]);
    }
    t.answer_yes(P0, true);
    let from = t.asked().len();
    let spell = t.hand(P0, "Tempt with Immortality");
    mana(&mut t, P0, ManaType::B, 5);
    t.cast(P0, spell).go();
    t.resolve_all();
    for c in [first, giant, clone].map(|c| t.g.current(c)) {
        assert!(t.on_battlefield(c), "{}", t.dump_log());
    }
    // What the Clone may copy includes the Giant that returned just before it.
    let last = asked_since(&t, from)
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates),
            _ => None,
        })
        .next_back()
        .expect("what to copy");
    assert!(last.contains(&o(t.g.current(giant))), "{last:?}");
}
