//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-11, the last
//! eight), in our own words: cards exiled instead of being put into a graveyard, a discarded
//! card that's shuffled away, regeneration, and choosing modes (CR 616, 700–701).

use crate::r_p206_common::empty_pool;
use crate::r_s21_common::castable;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use crate::rulesguru_rg11a_common::{library, prefer, shuffles};
use crate::rulesguru_rg12a_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

const ADVENTURE: CastMethod = CastMethod::Half(1);

#[test]
fn cards_milled_into_exile_can_still_be_put_into_the_hand() {
    cr!("616.1", "701.17a", "701.17c", "716.3d");
    rulesguru!(6477);
    for own in [true, false] {
        let mut t = game(&["Leyline of the Void", "Picklock Prankster // Free the Fae"]);
        t.battlefield(P1, "Leyline of the Void");
        // An instant, a Faerie, and two cards that are neither.
        let names = ["Grizzly Bears", "Lightning Bolt", "Forest", "Scryb Sprites"];
        let milled = crate::r_s01_common::stack_library(&mut t, P0, &names);
        prefer(
            &mut t,
            P0,
            &[if own {
                "Adventure"
            } else {
                "Leyline of the Void"
            }],
        );
        let card = t.hand(P0, "Picklock Prankster // Free the Fae");
        add_mana(&mut t, P0, "UC");
        t.cast(P0, card).method(ADVENTURE).go();
        let from = t.asked().len();
        t.answer_choose_moved(P0, &[o(milled[3])]);
        t.resolve();
        // All four went to exile; the two that fit could be chosen there.
        let offered = choices(&t, P0, from);
        assert_eq!(offered.len(), 1, "{offered:?}");
        let mut names: Vec<String> = offered[0]
            .iter()
            .filter_map(|e| e.object())
            .map(|c| t.g.obj(c).chars.name.to_string())
            .collect();
        names.sort();
        assert_eq!(names, ["Lightning Bolt", "Scryb Sprites"]);
        let zones = milled.iter().map(|c| t.zone(*c)).collect::<Vec<_>>();
        let (exile, hand) = (Zone::Exile, Zone::Hand(P0));
        assert_eq!(zones, [exile, exile, exile, hand]);
        // The spell is exiled by its own rule or by the Leyline, as P0 chooses, and only its
        // own rule lets them cast the creature later.
        assert_eq!(replacements(&t, P0, from).len(), 1);
        assert_eq!(t.zone(card), Zone::Exile);
        assert_eq!(t.graveyard_size(P0), 0);
        add_mana(&mut t, P0, "UC");
        assert_eq!(castable(&mut t, P0, card), own);
    }
}

#[test]
fn a_regenerated_creature_neither_enters_nor_is_ever_in_the_graveyard() {
    cr!("614.8", "701.19a");
    rulesguru!(6670);
    let mut t = game(&[
        "Day of Judgment",
        "Ezuri, Renegade Leader",
        "Elvish Visionary",
        "Relic of Progenitus",
    ]);
    let relic = t.battlefield(P0, "Relic of Progenitus");
    let ezuri = t.battlefield(P1, "Ezuri, Renegade Leader");
    let visionary = t.battlefield(P1, "Elvish Visionary");
    let day = t.hand(P0, "Day of Judgment");
    cast_for(&mut t, P0, day, "WWCC", &[]);
    add_mana(&mut t, P1, "G");
    activate_containing_at(&mut t, P1, ezuri, "Regenerate", &[o(visionary)]).unwrap();
    t.resolve();
    let hand = t.hand_size(P1);
    t.resolve();
    t.settle();
    // The same object, tapped; nothing triggered.
    assert!(t.g.is_live(visionary) && t.obj_now(visionary).tapped);
    assert_eq!((t.stack_len(), t.hand_size(P1)), (0, hand));
    // As the spell leaves, only Ezuri is in the graveyard for the Relic to exile.
    assert_eq!(t.graveyard_size(P1), 1);
    activate_containing_at(&mut t, P0, relic, "Target player", &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert!(t.in_exile("Ezuri, Renegade Leader"));
    assert!(t.g.is_live(visionary));
}

#[test]
fn a_ring_bearer_is_still_snow() {
    cr!("205.4b", "701.54a", "701.54c");
    rulesguru!(6886);
    let mut t = game(&["Slip On the Ring", "Gutless Ghoul"]);
    let ghoul = t.battlefield(P0, "Gutless Ghoul");
    let other = t.battlefield(P0, "Grizzly Bears");
    let slip = t.hand(P0, "Slip On the Ring");
    cast_for(&mut t, P0, slip, "WC", &[o(ghoul)]);
    t.answer_choose_moved(P0, &[o(ghoul)]);
    let from = t.asked().len();
    t.resolve();
    let back = t.g.current(ghoul);
    assert_ne!(back, ghoul);
    assert_eq!(choices(&t, P0, from).len(), 1, "a creature to choose");
    assert_eq!(mtg_engine::kwa::ring::ring_bearer(&t.g, P0), Some(back));
    t.g.recompute();
    let supertypes = |t: &TestGame, id: ObjectId| {
        let s = t.obj_now(id).chars.supertypes;
        [Supertype::Snow, Supertype::Legendary].map(|x| s.contains(x))
    };
    assert_eq!(supertypes(&t, back), [true, true]);
    assert_eq!(supertypes(&t, other), [false, false]);
}

/// Legacy Weapon is revealed as it's shuffled away, so the card discarded was a nonland card;
/// a card Library of Leng puts on top of the library isn't, so what it was is undefined.
#[test]
fn a_nonland_card_revealed_and_shuffled_away_as_its_discarded_gives_the_counter() {
    cr!("701.9c", "701.50a");
    rulesguru!(7167);
    for (discarded, leng, counted) in [
        ("Legacy Weapon", false, 1),
        ("Forest", false, 0),
        ("Grizzly Bears", false, 1),
        ("Grizzly Bears", true, 0),
    ] {
        let mut t = game(&[
            "Legacy Weapon",
            "Library of Leng",
            "Norman Osborn // Green Goblin",
        ]);
        let norman = t.battlefield(P0, "Norman Osborn // Green Goblin");
        if leng {
            t.battlefield(P0, "Library of Leng");
        }
        let card = t.hand(P0, discarded);
        t.library_top(P0, "Mountain");
        t.answer_choose(P0, &[o(card)]);
        t.answer_yes(P0, true); // (put it on top of the library)
        fight(&mut t, &[(norman, Entity::Player(P1))], P1, &[]);
        t.resolve_all();
        assert_eq!(t.life(P1), 19);
        let hand = t.g.player(P0).hand.clone();
        assert_eq!(hand.len(), 1);
        assert_eq!(t.g.obj(hand[0]).chars.name.as_str(), "Mountain");
        let weapon = discarded == "Legacy Weapon";
        let library = library(&t, P0);
        assert_eq!(library.iter().any(|n| n == discarded), weapon || leng);
        assert!(!leng || library[0] == discarded);
        assert_eq!(shuffles(&t, P0), usize::from(weapon));
        assert_eq!(t.graveyard_size(P0), usize::from(!weapon && !leng));
        let counters = t.counters(norman, counters::PLUS1);
        assert_eq!(counters, counted, "{discarded}, Library of Leng {leng}");
    }
}

/// P0 resolves a spell with P1's Leyline of the Void and Dauthi Voidwalker on the
/// battlefield, and chooses the effect with `first` in its text for it. Returns the card
/// and the effects offered.
fn into_exile(
    t: &mut TestGame,
    name: &str,
    method: CastMethod,
    mana: &str,
    first: &'static str,
) -> (ObjectId, Vec<String>) {
    t.battlefield(P1, "Leyline of the Void");
    t.battlefield(P1, "Dauthi Voidwalker");
    prefer(t, P0, &[first]);
    let card = t.hand(P0, name);
    add_mana(t, P0, mana);
    t.cast(P0, card).method(method).go();
    let from = t.asked().len();
    t.resolve_all();
    assert_eq!(t.zone(card), Zone::Exile, "{first}");
    assert!(replacements(t, P1, from).is_empty());
    let mut asked = replacements(t, P0, from);
    assert_eq!(asked.len(), 1, "one choice: {asked:?}");
    (card, asked.remove(0))
}

#[test]
fn a_spells_controller_chooses_whether_its_exiled_with_a_void_counter() {
    cr!("608.2n", "616.1", "616.1e", "616.1f");
    rulesguru!(7233);
    for (first, void) in [("Leyline of the Void", 0), ("Dauthi Voidwalker", 1)] {
        let mut t = game(&[
            "Leyline of the Void",
            "Dauthi Voidwalker",
            "Distant Memories",
        ]);
        let wanted = t.library_top(P0, "Craw Wurm");
        t.answer_choose(P0, &[o(wanted)]);
        t.answer_yes(P1, false); // (not into P0's hand, so P0 draws)
        let (card, offered) = into_exile(
            &mut t,
            "Distant Memories",
            CastMethod::Normal,
            "UUCC",
            first,
        );
        assert_eq!(offered.len(), 2, "{offered:?}");
        assert_eq!(t.counters(card, "void"), void, "{first}");
        // The card searched for was exiled by the spell itself, not from a graveyard's way.
        assert_eq!(t.zone(wanted), Zone::Exile);
        assert_eq!(t.counters(wanted, "void"), 0);
        assert_eq!(t.hand_size(P0), 3);
    }
}

#[test]
fn an_adventure_spell_is_exiled_by_its_own_rule_or_by_one_of_the_opponents_effects() {
    cr!("616.1", "616.1e", "616.1f", "716.3d");
    rulesguru!(7419);
    for (first, void, on_an_adventure) in [
        ("Adventure", 0, true),
        ("Leyline of the Void", 0, false),
        ("Dauthi Voidwalker", 1, false),
    ] {
        let twice = "Twice Upon a Time // Unlikely Meeting";
        let mut t = game(&["Leyline of the Void", "Dauthi Voidwalker", twice]);
        // (The other half can be cast only with two Doctors.)
        t.battlefield(P0, "The Tenth Doctor");
        t.battlefield(P0, "The Eleventh Doctor");
        let (card, offered) = into_exile(&mut t, twice, ADVENTURE, "UCC", first);
        assert_eq!(offered.len(), 3, "{offered:?}");
        assert_eq!(t.counters(card, "void"), void, "{first}");
        empty_pool(&mut t, P0);
        add_mana(&mut t, P0, "UUCCCC");
        assert_eq!(castable(&mut t, P0, card), on_an_adventure, "{first}");
    }
}

#[test]
fn a_mode_cant_be_chosen_twice_for_two_targets() {
    cr!("700.2d");
    rulesguru!(7758);
    let mut t = game(&["Flame of Anor"]);
    t.battlefield(P0, "Prodigal Sorcerer");
    let giants = [0, 1].map(|_| t.battlefield(P1, "Hill Giant"));
    let flame = t.hand(P0, "Flame of Anor");
    add_mana(&mut t, P0, "URC");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![2, 2]));
    for g in giants {
        t.answer_targets(P0, &[o(g)]);
    }
    let from = t.asked().len();
    let cast = t.cast(P0, flame).try_go();
    let asked = t.asked();
    let (max, repeat) = asked[from..]
        .iter()
        .find_map(|(_, d)| match d {
            Decision::ChooseModes {
                max, allow_repeat, ..
            } => Some((*max, *allow_repeat)),
            _ => None,
        })
        .expect("modes to choose");
    assert_eq!((max, repeat), (2, false));
    if cast.is_ok() {
        t.resolve_all();
    }
    let dead = giants.iter().filter(|g| !t.g.is_live(**g)).count();
    assert!(dead <= 1, "the same mode was chosen twice");
}
