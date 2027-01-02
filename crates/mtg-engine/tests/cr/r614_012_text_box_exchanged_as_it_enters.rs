//! CR 614.12 and 701.12h: Deadpool, Trading Card ("As Deadpool enters, you may exchange his text
//! box and another creature's.") has the other creature's text box in time for what it says of
//! his own entering to apply, though the exchange is carried out only as he enters; and an
//! exchange of text boxes gives each object the text the other one had, with the changes made to
//! it. Matt Tabak, Apr 1, 2025 (https://bsky.app/profile/wotcmatt.bsky.social/post/3llrpz4yyyc22):
//! "DP will have his new text box in time for his own new enters abilities and possibly
//! additional enters replacements to apply."; May 9, 2025
//! (https://bsky.app/profile/wotcmatt.bsky.social/post/3loqwxgid6c2i), of Containment Priest's
//! effect applied first: "The event is complete." Nathan Long, Cranial Insertion, May 5, 2025
//! (https://www.cranial-insertion.com/article/4392), on Phyrexian Revoker, changed texts and two
//! Deadpools.

use crate::r614_audit_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::PLUS1;
use mtg_engine::*;

const DEADPOOL: &str = "Deadpool, Trading Card";

fn texts(t: &TestGame, o: ObjectId) -> String {
    let abilities = &t.obj_now(o).chars.abilities;
    let texts: Vec<&str> = abilities.iter().map(|a| a.text.as_str()).collect();
    texts.join(" | ")
}

fn has_deadpools(t: &TestGame, o: ObjectId) -> bool {
    texts(t, o).contains("you lose 3 life")
}

fn has_angels(t: &TestGame, o: ObjectId) -> bool {
    [KeywordKind::Flying, KeywordKind::Vigilance]
        .iter()
        .all(|k| t.obj_now(o).has_keyword(*k))
}

/// How often P0 was asked whether to exchange text boxes.
fn exchanges_asked(t: &TestGame) -> usize {
    asked_count(
        t,
        P0,
        |d| matches!(d, Decision::YesNo { prompt, .. } if prompt.contains("exchanges text boxes")),
    )
}

/// Deadpool enters under P0's control and exchanges his text box with `other`'s.
fn deadpool_exchanges_with(t: &mut TestGame, other: ObjectId) -> ObjectId {
    supported(DEADPOOL);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(other)]);
    let deadpool = t.enter(P0, DEADPOOL);
    t.g.recompute();
    deadpool
}

#[test]
fn deadpool_names_a_card_for_the_phyrexian_revoker_text_he_takes() {
    cr!("614.12", "612.5", "607.2d");
    interp!("text-box-exchanged-as-it-enters-counts-for-its-entering");
    // Phyrexian Revoker: "As this creature enters, choose a nonland card name. Activated abilities
    // of sources with the chosen name can't be activated."
    supported("Phyrexian Revoker");
    for (named, can) in [("Prodigal Sorcerer", false), ("Hill Giant", true)] {
        let mut t = TestGame::new(2);
        let revoker = t.battlefield(P1, "Phyrexian Revoker");
        let sorcerer = t.battlefield(P1, "Prodigal Sorcerer");
        t.answer(P0, DecisionKind::Name, Answer::Text(named.into()));
        let deadpool = deadpool_exchanges_with(&mut t, revoker);
        let name = |d: &Decision| matches!(d, Decision::NameCard { .. });
        assert_eq!(asked_count(&t, P0, name), 1, "{}", t.dump_log());
        assert!(!has_deadpools(&t, deadpool) && has_deadpools(&t, revoker));
        let pings = t.activate(P1, sorcerer, 0, &[Entity::Player(P1)]);
        assert_eq!(pings.is_ok(), can, "{named}");
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - i32::from(can));
        // The Revoker has Deadpool's text: P1 loses 3 life in P1's upkeep.
        t.advance_to(P1, Step::Draw);
        assert_eq!((t.life(P0), t.life(P1)), (20, 17 - i32::from(can)));
    }
}

#[test]
fn deadpool_enters_with_the_counter_of_the_text_he_takes() {
    cr!("614.12", "614.1c", "612.5");
    interp!("text-box-exchanged-as-it-enters-counts-for-its-entering");
    // Servant of the Scale (0/0): "This creature enters with a +1/+1 counter on it."
    supported("Servant of the Scale");
    let mut t = TestGame::new(2);
    let servant = t.battlefield(P1, "Servant of the Scale");
    t.g.add_counters(obj(servant), PLUS1, 1, None);
    let deadpool = deadpool_exchanges_with(&mut t, servant);
    t.settle();
    assert_eq!(t.counters(deadpool, PLUS1), 1, "{}", t.dump_log());
    assert_eq!((t.pt(deadpool), t.pt(servant)), ((6, 4), (1, 1)));
    assert!(texts(&t, deadpool).contains("dies, put X +1/+1 counters"));
    assert!(!has_deadpools(&t, deadpool) && has_deadpools(&t, servant));
}

#[test]
fn deadpool_exiled_instead_of_entering_exchanges_nothing() {
    cr!("614.6", "616.1e", "701.12a");
    interp!("replaced-entry-does-nothing-as-it-enters");
    interp!("text-box-exchanged-as-it-enters-counts-for-its-entering");
    interp!("simultaneous-entries-ordered-by-controller");
    // Containment Priest: "If a nontoken creature would enter and it wasn't cast, exile it
    // instead." Whether P0 applies that first or Deadpool's effect, with the Grizzly Bears or the
    // Priest itself. (That it exiles him though he'd have its text box by then is the third entry's;
    // Matt Tabak, May 8, 2025, says he'd enter with it:
    // https://bsky.app/profile/wotcmatt.bsky.social/post/3lop3ouirbk2w.)
    supported("Containment Priest");
    supported("Reanimate");
    supported(DEADPOOL);
    for with_the_priest in [false, true] {
        let exiled = outcomes(|picks| {
            let mut t = TestGame::new(2);
            let priest = t.battlefield(P1, "Containment Priest");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let other = if with_the_priest { priest } else { bears };
            let text = texts(&t, other);
            let deadpool = t.graveyard(P0, DEADPOOL);
            pick_replacements(&mut t, P0, picks);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(other)]);
            cast_resolve(&mut t, P0, "Reanimate", &[obj(deadpool)]);
            assert_eq!(t.zone(deadpool), Zone::Exile, "{}", t.dump_log());
            assert_eq!(texts(&t, other), text);
            let exchanged = exchanges_asked(&t);
            (t, exchanged)
        });
        // Asked whether to exchange only when his effect is applied first.
        assert_eq!(exiled, [0, 1].into(), "{with_the_priest}");
    }
}

#[test]
fn deadpool_is_exiled_by_the_primeval_spawn_text_he_takes() {
    cr!("614.6", "614.12", "616.2");
    interp!("text-box-exchanged-as-it-enters-counts-for-its-entering");
    // Primeval Spawn: "If this creature would enter and it wasn't cast or no mana was spent to cast
    // it, exile it instead." With that text box Deadpool is exiled as Reanimate returns him, and
    // has exchanged nothing; cast for mana, he enters with it.
    supported("Primeval Spawn");
    for cast in [false, true] {
        let mut t = TestGame::new(2);
        let spawn = t.battlefield(P1, "Primeval Spawn");
        let text = texts(&t, spawn);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(spawn)]);
        let deadpool = if cast {
            cast_resolve(&mut t, P0, DEADPOOL, &[])
        } else {
            let card = t.graveyard(P0, DEADPOOL);
            cast_resolve(&mut t, P0, "Reanimate", &[obj(card)]);
            card
        };
        assert_eq!(exchanges_asked(&t), 1, "{}", t.dump_log());
        if cast {
            assert_eq!(t.zone(deadpool), Zone::Battlefield, "{}", t.dump_log());
            assert_eq!(texts(&t, deadpool), text);
            assert!(has_deadpools(&t, spawn));
        } else {
            assert_eq!(t.zone(deadpool), Zone::Exile, "{}", t.dump_log());
            assert_eq!(texts(&t, spawn), text);
        }
    }
}

#[test]
fn deadpool_keeps_the_text_of_the_creature_he_devours_or_returns() {
    cr!("614.12", "701.12h", "702.82a");
    interp!("text-box-exchanged-as-it-enters-counts-for-its-entering");
    // Mycoloth: "Devour 2". Rescuer Sphinx: "As this creature enters, you may return a nonland
    // permanent you control to its owner's hand. If you do, this creature enters with a +1/+1
    // counter on it." That can be the very creature whose text box he takes: it's gone before he
    // enters, and he has it all the same.
    for (name, counters, zone) in [
        ("Mycoloth", 2, Zone::Graveyard(P0)),
        ("Rescuer Sphinx", 1, Zone::Hand(P0)),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        let other = t.battlefield(P0, name);
        let text = texts(&t, other);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(other)]);
        // (For the Sphinx's effect.)
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(other)]);
        let deadpool = t.enter(P0, DEADPOOL);
        t.settle();
        assert_eq!(t.zone(other), zone, "{name}: {}", t.dump_log());
        assert_eq!(t.counters(deadpool, PLUS1), counters, "{name}");
        assert_eq!(texts(&t, deadpool), text, "{name}");
        assert_eq!(exchanges_asked(&t), 1, "{name}");
    }
}

#[test]
fn another_deadpools_effect_applies_in_turn() {
    cr!("614.5", "616.1f", "616.2");
    interp!("text-box-exchanged-as-it-enters-counts-for-its-entering");
    // P0's Deadpool, or a Clone as a copy of P1's, exchanges with P1's. The effect in the text box
    // he gets isn't the one that was applied: he may exchange that text box with the Grizzly
    // Bears'.
    let game = || {
        let mut t = TestGame::new(2);
        t.answer_yes(P1, false);
        let theirs = t.enter(P1, DEADPOOL);
        let bears = t.battlefield(P1, "Grizzly Bears");
        (t, theirs, bears)
    };
    for name in [DEADPOOL, "Clone"] {
        let (mut t, theirs, bears) = game();
        if name == "Clone" {
            t.answer_choose(P0, &[obj(theirs)]);
        }
        for other in [theirs, bears] {
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(other)]);
        }
        let entering = t.enter(P0, name);
        t.settle();
        assert_eq!(exchanges_asked(&t), 2, "{name}: {}", t.dump_log());
        assert_eq!(texts(&t, entering), "", "{name}");
        assert!(has_deadpools(&t, theirs) && has_deadpools(&t, bears));
    }
    // Exchanging with P1's twice gives him back his own text box, whose effect has been applied.
    let (mut t, theirs, _) = game();
    for _ in 0..3 {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(theirs)]);
    }
    let deadpool = t.enter(P0, DEADPOOL);
    t.settle();
    assert_eq!(exchanges_asked(&t), 2, "{}", t.dump_log());
    assert!(has_deadpools(&t, deadpool) && has_deadpools(&t, theirs));
}

#[test]
fn a_text_box_that_has_him_enter_as_a_copy_is_still_exchanged_for_his_own() {
    cr!("616.2", "701.12h", "613.1a", "613.1c");
    interp!("text-box-exchanged-as-it-enters-counts-for-its-entering");
    // Quicksilver Gargantuan: "You may have this creature enter as a copy of any creature on the
    // battlefield, except it's 7/7." With its text box Deadpool enters as a copy of the Serra Angel,
    // over which he has that text box; the Gargantuan has the one he had, not the Angel's.
    supported("Quicksilver Gargantuan");
    let mut t = TestGame::new(2);
    let gargantuan = t.battlefield(P1, "Quicksilver Gargantuan");
    let text = texts(&t, gargantuan);
    let angel = t.battlefield(P1, "Serra Angel");
    t.answer_yes(P0, true);
    for other in [gargantuan, angel] {
        t.answer_choose(P0, &[obj(other)]);
    }
    let deadpool = t.enter(P0, DEADPOOL);
    t.settle();
    let name = |o: ObjectId| t.obj_now(o).chars.name.to_string();
    assert_eq!(name(deadpool), "Serra Angel", "{}", t.dump_log());
    assert_eq!(t.pt(deadpool), (7, 7));
    assert_eq!(texts(&t, deadpool), text);
    assert!(has_deadpools(&t, gargantuan) && !has_angels(&t, gargantuan));
    assert!(has_angels(&t, angel));
}

#[test]
fn deadpool_gets_the_text_exchange_of_words_gave_the_creature() {
    cr!("701.12h", "612.5", "613.1c");
    ruling!(
        "Exchange of Words",
        "Similarly, further changes to either creature’s text box won’t change the other’s text box."
    );
    // The Grizzly Bears have the Serra Angel's text as Deadpool exchanges with them.
    supported("Exchange of Words");
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P1, "Serra Angel");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[obj(angel), obj(bears)]);
    let words = t.enter(P0, "Exchange of Words");
    t.resolve_all();
    assert!(has_angels(&t, bears) && !has_angels(&t, angel));
    let deadpool = deadpool_exchanges_with(&mut t, bears);
    assert!(has_angels(&t, deadpool), "{}", texts(&t, deadpool));
    assert!(!has_deadpools(&t, deadpool));
    assert!(has_deadpools(&t, bears) && !has_angels(&t, bears));
    assert_eq!(texts(&t, angel), "");
    // Once Exchange of Words is gone, the Angel has its own text; the later exchange stays.
    t.g.exile_object(words, None).unwrap();
    t.g.recompute();
    assert!(has_angels(&t, angel) && has_angels(&t, deadpool));
    assert!(has_deadpools(&t, bears) && !has_angels(&t, bears));
}

#[test]
fn deadpool_gets_the_word_magical_hack_changed() {
    cr!("701.12h", "612.1", "612.5");
    // Bog Wraith: "Swampwalk", made mountainwalk by Magical Hack.
    supported("Magical Hack");
    supported("Bog Wraith");
    let mut t = TestGame::new(2);
    let wraith = t.battlefield(P1, "Bog Wraith");
    // "Swamp" among the five types, then "Mountain" among the other four.
    for i in [2, 2] {
        t.answer(P0, DecisionKind::Option, Answer::Index(i));
    }
    cast_resolve(&mut t, P0, "Magical Hack", &[obj(wraith)]);
    let walks = |t: &TestGame, o: ObjectId| -> Vec<String> {
        let chars = &t.obj_now(o).chars;
        let walks = chars.keywords().filter(|k| k.kind == KeywordKind::Landwalk);
        walks.map(|k| format!("{:?}", k.filter)).collect()
    };
    let mountain = vec!["Some(Subtype(\"Mountain\"))".to_string()];
    assert_eq!(walks(&t, wraith), mountain);
    let deadpool = deadpool_exchanges_with(&mut t, wraith);
    assert_eq!(walks(&t, deadpool), mountain);
    assert!(walks(&t, wraith).is_empty() && has_deadpools(&t, wraith));
}

#[test]
fn granted_abilities_arent_exchanged() {
    cr!("612.3", "612.5", "701.12h");
    ruling!(
        "Exchange of Words",
        "ability stickers (and other granted abilities) aren’t part of the rules text that get exchanged"
    );
    // Levitation: "Creatures you control have flying."
    supported("Levitation");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Levitation");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let deadpool = deadpool_exchanges_with(&mut t, bears);
    assert_eq!(texts(&t, deadpool), "");
    assert!(has_deadpools(&t, bears) && t.obj_now(bears).has_keyword(KeywordKind::Flying));
}

#[test]
fn two_deadpools_entering_together_exchange_one_after_the_other() {
    cr!("614.12", "701.12h", "612.5");
    interp!("text-box-exchanged-as-it-enters-counts-for-its-entering");
    // Saw in Half: "Destroy target creature. If that creature dies this way, its controller creates
    // two tokens that are copies of that creature, ..." Both choose the Serra Angel: the first has
    // its text, the second the text the first gave it, which is Deadpool's. (Mirror Gallery: "The
    // "legend rule" doesn't apply.")
    supported("Saw in Half");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mirror Gallery");
    let angel = t.battlefield(P1, "Serra Angel");
    t.answer_yes(P0, false);
    let deadpool = t.enter(P0, DEADPOOL);
    for _ in 0..2 {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(angel)]);
    }
    cast_resolve(&mut t, P0, "Saw in Half", &[obj(deadpool)]);
    let tokens = t.named_on_battlefield(DEADPOOL);
    assert_eq!(tokens.len(), 2, "{}", t.dump_log());
    let angels = tokens.iter().filter(|o| has_angels(&t, **o)).count();
    let own = tokens.iter().filter(|o| has_deadpools(&t, **o)).count();
    assert_eq!((angels, own), (1, 1), "{}", t.dump_log());
    assert!(has_deadpools(&t, angel) && !has_angels(&t, angel));
}

#[test]
fn a_deadpool_entering_with_another_takes_the_text_as_the_first_left_it() {
    cr!("614.12", "701.12h");
    interp!("text-box-exchanged-as-it-enters-counts-for-its-entering");
    // Two tokens, both choosing a Servant of the Scale: only the first enters with the counter its
    // text box gives; the second has Deadpool's text box from the first (whose effect P0 doesn't
    // apply in turn).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mirror Gallery");
    let servant = t.battlefield(P1, "Servant of the Scale");
    t.g.add_counters(obj(servant), PLUS1, 1, None);
    t.answer_yes(P0, false);
    let deadpool = t.enter(P0, DEADPOOL);
    for _ in 0..2 {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(servant)]);
    }
    cast_resolve(&mut t, P0, "Saw in Half", &[obj(deadpool)]);
    let tokens = t.named_on_battlefield(DEADPOOL);
    let mut with: Vec<(u32, bool)> = (tokens.iter())
        .map(|o| (t.counters(*o, PLUS1), has_deadpools(&t, *o)))
        .collect();
    with.sort();
    assert_eq!(with, [(0, true), (1, false)], "{}", t.dump_log());
    assert!(has_deadpools(&t, servant));
}

#[test]
fn abilities_a_copy_exception_added_go_with_the_text_box() {
    cr!("612.3", "701.12h", "707.9a");
    // Heat Shimmer: "Create a token that's a copy of target creature, except it has haste and "At
    // the beginning of the end step, exile this token."" Copying P1's Deadpool: what the exception
    // adds is part of the token's copiable text, so the Grizzly Bears it exchanges with get it and
    // are exiled. Matt Tabak, Apr 29, 2025
    // (https://bsky.app/profile/wotcmatt.bsky.social/post/3lnyemel2nc2h).
    supported("Heat Shimmer");
    let mut t = TestGame::new(2);
    t.answer_yes(P1, false);
    let theirs = t.enter(P1, DEADPOOL);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears)]);
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Heat Shimmer", &[obj(theirs)]);
    let token = (t.named_on_battlefield(DEADPOOL).into_iter())
        .find(|o| *o != theirs)
        .expect("the token");
    assert_eq!(texts(&t, token), "", "{}", t.dump_log());
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Haste) && has_deadpools(&t, bears));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Exile, "{}", t.dump_log());
    assert!(t.on_battlefield(token));
}

#[test]
fn a_clone_that_wasnt_cast_copies_before_containment_priest_exiles_it() {
    cr!("616.1c", "614.6");
    // The order isn't P0's to choose: the effect that makes it a copy is applied first. Jess Dunks,
    // Mar 24, 2026 (https://bsky.app/profile/wotcjess.bsky.social/post/3mht4on325k2w).
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Containment Priest");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let clone = t.graveyard(P0, "Clone");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears)]);
    cast_resolve(&mut t, P0, "Reanimate", &[obj(clone)]);
    assert!(replacement_choices(&t).is_empty());
    assert_eq!(asked_count(&t, P0, is_entities), 1);
    assert_eq!(t.zone(clone), Zone::Exile, "{}", t.dump_log());
    assert_eq!(t.obj_now(clone).chars.name.as_str(), "Clone");
}

#[test]
fn a_text_exchange_outlasts_the_copy_effect_it_came_from() {
    cr!("701.12h", "612.5", "611.2a", "613.1c");
    interp!("as-enters-choice-outlasts-the-copy-effect");
    // Cursed Mirror ("As this artifact enters, you may have it become a copy of any creature on the
    // battlefield until end of turn, except it has haste.") as a copy of P1's Deadpool exchanges with
    // the Grizzly Bears. Once it's a copy no more, it still has the Bears' empty text box (Matt
    // Tabak, May 2, 2025: https://bsky.app/profile/wotcmatt.bsky.social/post/3lo7wtupbqs2g), and
    // the Bears Deadpool's ("Kind of a guess though", the same day:
    // https://bsky.app/profile/wotcmatt.bsky.social/post/3lo7xykjrqs2g).
    supported("Cursed Mirror");
    let mut t = TestGame::new(2);
    t.answer_yes(P1, false);
    let theirs = t.enter(P1, DEADPOOL);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    for other in [theirs, bears] {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(other)]);
    }
    let mirror = t.enter(P0, "Cursed Mirror");
    t.settle();
    assert_eq!(t.obj_now(mirror).chars.name.as_str(), DEADPOOL);
    assert!(!has_deadpools(&t, mirror) && has_deadpools(&t, bears));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.obj_now(mirror).chars.name.as_str(), "Cursed Mirror");
    assert!(!t.obj_now(mirror).is_creature());
    assert_eq!(texts(&t, mirror), "", "{}", t.dump_log());
    assert!(has_deadpools(&t, bears));
}
