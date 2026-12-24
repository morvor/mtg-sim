//! One player choosing for each of several players or objects ("for each opponent, exile a
//! creature card they revealed", "for each of those tokens, you may attach an Equipment you
//! control to it"): every choice is made first, without what's already picked, then the
//! actions happen at once (CR 608.2f; `simultaneous.rs`; register
//! `choices-for-each-player-made-in-turn`), the tempting offers' repetitions included.

use crate::r_p067_common::{mana, o};
use crate::r_s01_common::{asked_since, custom_card, supported, tokens, watch};
use crate::r_s06_common::attached_to;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn is_choose(d: &Decision) -> bool {
    matches!(d, Decision::ChooseEntities { .. })
}

fn is_yes_no(d: &Decision) -> bool {
    matches!(d, Decision::YesNo { .. })
}

/// Attaches `a` to `to`.
fn attach(t: &mut TestGame, a: ObjectId, to: ObjectId) {
    assert!(t.g.attach(a, o(to)));
    t.g.recompute();
}

/// P0 casts Inventory Management, to attach the first two Auras and Equipment it asks about
/// to `to`.
fn manage_two(t: &mut TestGame, to: ObjectId) {
    let im = t.hand(P0, "Inventory Management");
    mana(t, P0, ManaType::R, 1);
    mana(t, P0, ManaType::W, 1);
    for _ in 0..2 {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(to)]);
    }
    t.cast(P0, im).go();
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
fn whether_each_can_be_attached_is_judged_before_any_of_them_is() {
    cr!("608.2f", "701.3a", "702.16c", "704.5m");
    interp!("choices-for-each-player-made-in-turn");
    // Sword of War and Peace (protection from red and from white) and Holy Strength (white)
    // both go to the Hill Giant at once: neither keeps the other from becoming attached. Then
    // Holy Strength can't stay there. (One after another, the Sword first, it would have
    // stayed on the Bears.)
    let setup = || {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let sword = t.battlefield(P0, "Sword of War and Peace");
        let holy = t.battlefield(P0, "Holy Strength");
        attach(&mut t, holy, bears);
        (t, giant, sword, holy)
    };
    let check = |t: &TestGame, giant: ObjectId, sword: ObjectId| {
        assert_eq!(attached_to(t, sword), Some(o(giant)), "{}", t.dump_log());
        assert!(t.in_graveyard(P0, "Holy Strength"), "{}", t.dump_log());
    };
    // One instruction for each of them.
    supported("Inventory Management");
    let (mut t, giant, sword, _) = setup();
    manage_two(&mut t, giant);
    t.resolve_all();
    check(&t, giant, sword);
    // One instruction that attaches both.
    supported("Ardenn, Intrepid Archaeologist");
    let (mut t, giant, sword, holy) = setup();
    t.battlefield(P0, "Ardenn, Intrepid Archaeologist");
    t.answer_targets(P0, &[o(giant)]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(sword), o(holy)]);
    t.advance_to(P0, mtg_engine::turn::Step::BeginningOfCombat);
    t.resolve_all();
    check(&t, giant, sword);
}

#[test]
fn attachments_made_at_once_are_timestamped_in_the_order_their_controller_chooses() {
    cr!("613.7m", "701.3c");
    interp!("choices-for-each-player-made-in-turn");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let eq = [
        t.battlefield(P0, "Bonesplitter"),
        t.battlefield(P0, "Leonin Scimitar"),
    ];
    manage_two(&mut t, giant);
    // P0 has the Scimitar's timestamp be the earlier one.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    let from = t.asked().len();
    t.resolve_all();
    let orders = asked_since(&t, from)
        .iter()
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::Order { .. }))
        .count();
    assert_eq!(orders, 1);
    for e in eq {
        assert_eq!(attached_to(&t, e), Some(o(giant)));
    }
    assert!(t.g.obj(eq[1]).timestamp < t.g.obj(eq[0]).timestamp);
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
fn intellect_devourers_cards_are_all_chosen_before_any_is_exiled() {
    cr!("101.4", "608.2e");
    interp!("choices-for-each-player-made-in-turn");
    supported("Intellect Devourer");
    // "When this creature enters, each opponent exiles a card from their hand until this
    // creature leaves the battlefield.": each of them chooses their own.
    let mut t = TestGame::new(3);
    let theirs = [(P1, "Grizzly Bears"), (P2, "Hill Giant")].map(|(p, n)| {
        let c = t.hand(p, n);
        t.hand(p, "Gray Ogre");
        t.answer_choose(p, &[o(c)]);
        c
    });
    let seen = [P1, P2].map(|p| watch(&mut t, p, is_choose, attached_and_exiled));
    let devourer = t.enter(P0, "Intellect Devourer");
    t.resolve_all();
    for s in seen {
        assert_eq!(*s.lock().unwrap(), [(0, 0)]);
    }
    for c in theirs {
        assert_eq!(t.zone(t.g.current(c)), Zone::Exile);
    }
    let d = t.g.current(devourer);
    t.g.destroy(d, None);
    t.settle();
    assert!(t.in_hand(P1, "Grizzly Bears") && t.in_hand(P2, "Hill Giant"));
}

#[test]
fn giant_albatrosss_killers_are_destroyed_together_after_every_decision() {
    cr!("101.4", "608.2f", "701.8a", "118.12");
    interp!("choices-for-each-player-made-in-turn");
    ruling!(
        "Giant Albatross",
        "It seeks out all creatures that damaged it during the turn and causes them to be destroyed."
    );
    supported("Giant Albatross");
    fn killers(g: &Game) -> usize {
        let names = ["Grizzly Bears", "Hill Giant"];
        g.permanents()
            .filter(|x| names.contains(&&*x.chars.name))
            .count()
    }
    // "When this creature dies, you may pay {1}{U}. If you do, for each creature that dealt
    // damage to this creature this turn, destroy that creature unless its controller pays 2
    // life. ...": P1 declines, then P2 does, before P1's Bears are destroyed.
    let mut t = TestGame::new(3);
    let albatross = t.battlefield(P0, "Giant Albatross");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P2, "Hill Giant");
    let damage = [(bears, 2), (giant, 3)].map(|(c, n)| (c, o(albatross), n));
    t.g.deal_damage_batch(damage.to_vec(), false);
    mana(&mut t, P0, ManaType::U, 2);
    t.answer_yes(P0, true);
    for p in [P1, P2] {
        t.answer_yes(p, false);
    }
    let seen = [P1, P2].map(|p| watch(&mut t, p, is_yes_no, killers));
    t.settle();
    t.resolve_all();
    for s in seen {
        assert_eq!(*s.lock().unwrap(), [2], "{}", t.dump_log());
    }
    assert!(t.in_graveyard(P1, "Grizzly Bears") && t.in_graveyard(P2, "Hill Giant"));
    assert_eq!((t.life(P1), t.life(P2)), (20, 20));
}

#[test]
fn siroccos_target_decides_for_every_card_before_paying_or_discarding() {
    cr!("608.2f", "118.12", "119.4");
    interp!("choices-for-each-player-made-in-turn");
    supported("Sirocco");
    // "Target player reveals their hand. For each blue instant card revealed this way, that
    // player discards that card unless they pay 4 life."
    fn hand_and_life(g: &Game) -> (usize, i32) {
        (g.player(P1).hand.len(), g.player(P1).life)
    }
    let cast = |life: i32, answers: [bool; 2]| {
        let mut t = TestGame::new(2);
        for c in ["Counterspell", "Opt", "Shock"] {
            t.hand(P1, c);
        }
        t.g.player_mut(P1).life = life;
        let s = t.hand(P0, "Sirocco");
        mana(&mut t, P0, ManaType::R, 2);
        for a in answers {
            t.answer_yes(P1, a);
        }
        t.cast(P0, s).target(P1).go();
        let seen = watch(&mut t, P1, is_yes_no, hand_and_life);
        t.resolve_all();
        let seen = seen.lock().unwrap().clone();
        (t, seen)
    };
    let (t, seen) = cast(20, [false, true]);
    assert_eq!(seen, [(3, 20), (3, 20)], "{}", t.dump_log());
    assert_eq!((t.hand_size(P1), t.life(P1)), (2, 16));
    // 5 life pays for one of the two only.
    let (t, _) = cast(5, [true, true]);
    assert_eq!((t.hand_size(P1), t.life(P1)), (2, 1), "{}", t.dump_log());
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
    cr!("608.2f", "701.8a", "608.2d", "702.12b");
    interp!("choices-for-each-player-made-in-turn");
    interp!("chosen-permanents-to-destroy-can-be-destroyed");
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
    // A nonbasic land too, but one that can't be destroyed: it isn't offered.
    let citadel = t.battlefield(P2, "Darksteel Citadel");
    for l in lands {
        t.answer_choose(P0, &[o(l)]);
    }
    let seen = watch(&mut t, P0, is_choose, nonbasics);
    let from = t.asked().len();
    t.enter(P0, "Krenko's Buzzcrusher");
    t.resolve_all();
    assert_eq!(*seen.lock().unwrap(), [3, 3]);
    assert!(t.in_graveyard(P1, "Wasteland") && t.in_graveyard(P2, "Strip Mine"));
    assert!(t.on_battlefield(citadel));
    let offered = asked_since(&t, from)
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        });
    let offered: Vec<Vec<Entity>> = offered.collect();
    assert_eq!(offered, lands.map(|l| vec![o(l)]));
}

#[test]
fn tempt_with_immortality_returns_your_extra_cards_together() {
    cr!("608.2f", "707.5");
    interp!("choices-for-each-player-made-in-turn");
    ruling!(
        "Tempt with Immortality",
        "Then, the effect happens again for you a number of times equal to the number of opponents who accepted."
    );
    supported("Tempt with Immortality");
    // The Clone returned for the second opponent who accepted enters with the Giant returned
    // for the first, so it can't copy it.
    let mut t = TestGame::new(3);
    let first = t.graveyard(P0, "Grizzly Bears");
    let giant = t.graveyard(P0, "Hill Giant");
    let clone = t.graveyard(P0, "Clone");
    let ogres = [P1, P2].map(|p| {
        t.answer_yes(p, true);
        t.graveyard(p, "Gray Ogre")
    });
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
    let [first, giant, clone] = [first, giant, clone].map(|c| t.g.current(c));
    for c in [first, giant, clone] {
        assert!(t.on_battlefield(c), "{}", t.dump_log());
    }
    let chosen: Vec<Vec<Entity>> = asked_since(&t, from)
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates),
            _ => None,
        })
        .collect();
    // What the Clone may copy: the creatures there before both returned, the opponents'
    // among them, not the Giant returning with it.
    let last = chosen.last().expect("what to copy");
    for c in [first, lions, t.g.current(ogres[0]), t.g.current(ogres[1])] {
        assert!(last.contains(&o(c)), "{last:?}");
    }
    assert!(!last.contains(&o(giant)), "{last:?}");
}

#[test]
fn tempt_with_discoverys_extra_lands_are_found_first_then_enter_together() {
    cr!("608.2f", "701.23h", "603.2c");
    interp!("tempt-with-discoverys-extra-lands-in-one-search");
    ruling!(
        "Tempt with Discovery",
        "Then, the effect happens again for you a number of times equal to the number of opponents who accepted."
    );
    supported("Tempt with Discovery");
    let mut t = TestGame::new(3);
    t.custom(
        P0,
        custom_card(
            "Homeland Watch",
            "Enchantment",
            "{1}",
            None,
            "Whenever one or more lands you control enter, you gain 1 life.",
        ),
        Zone::Battlefield,
    );
    let mine: Vec<ObjectId> = (0..4).map(|_| t.library_top(P0, "Mountain")).collect();
    for p in [P1, P2] {
        t.library_top(p, "Forest");
        t.answer_yes(p, true);
    }
    for c in &mine[..3] {
        t.answer_choose(P0, &[o(*c)]);
    }
    let spell = t.hand(P0, "Tempt with Discovery");
    mana(&mut t, P0, ManaType::G, 4);
    t.cast(P0, spell).go();
    t.resolve_all();
    let entered = |c: &ObjectId| t.on_battlefield(t.g.current(*c));
    assert_eq!(mine.iter().filter(|c| entered(c)).count(), 3);
    // The first land alone, then the two for the opponents who searched, together.
    assert_eq!(t.life(P0), 22, "{}", t.dump_log());
}
