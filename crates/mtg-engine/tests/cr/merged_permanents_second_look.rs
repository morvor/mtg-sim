//! A second look at the cards of a merged or melded permanent (CR 713.8, 731.3): boards where
//! the permanent and the cards it became must be told apart.

use crate::r105_util::card_from_text;
use crate::r601_audit_common::can_cast;
use crate::r614_audit_common::{cast, cast_resolve, obj, supported};
use crate::r730_merging::{mutate_with, soldier_token};
use mtg_engine::card::card;
use mtg_engine::decision::Answer;
use mtg_engine::game::Variant;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

pub fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// A Gemrazer (mana value 4) merged with `card` of `p`, on top of it or under it.
pub fn merged(t: &mut TestGame, p: PlayerId, card: &str, on_top: bool) -> ObjectId {
    let host = t.battlefield(p, card);
    let (active, step) = (t.g.turn.active, t.g.turn.step);
    t.set_step(p, Step::PrecombatMain);
    mutate_with(t, p, "Gemrazer", host, on_top);
    t.set_step(active, step);
    host
}

/// `cards` melded into `back` under `p`'s control.
pub fn melded(t: &mut TestGame, p: PlayerId, cards: [&str; 2], back: &str) -> ObjectId {
    let [a, b] = cards.map(|c| t.exile(p, c));
    let one = merge::meld(&mut t.g, a, b, card(back), p).expect("meld");
    t.g.recompute();
    t.g.flush_events();
    t.resolve_all();
    one
}

pub const RATS: [&str; 2] = ["Graf Rats", "Midnight Scavengers"];

fn dies(t: &mut TestGame, o: ObjectId) {
    t.g.destroy(o, None);
    t.settle();
    t.resolve_all();
}

// --- "The exiled creature" of a cost -----------------------------------------------------------

/// The mana Food Chain ("Exile a creature you control: Add X mana of any one color, where X is 1
/// plus the exiled creature's mana value. ...") makes from `creature`.
fn food_chain(t: &mut TestGame, creature: ObjectId) -> usize {
    let chain = t.battlefield(P0, "Food Chain");
    t.answer_choose(P0, &[obj(creature)]);
    t.activate(P0, chain, 0, &[]).expect("activate Food Chain");
    assert!(!t.on_battlefield(creature), "{}", t.dump_log());
    t.g.player(P0).mana_pool.total()
}

#[test]
fn the_exiled_creatures_mana_value_is_what_it_was_on_the_battlefield() {
    cr!("608.2h", "202.3b", "713.8c", "731.2b", "731.3c", "707.2", "708.2a");
    // (The same words: "the exiled creature, not the exiled card".)
    ruling!(
        "Curie, Emergent Intelligence",
        "Curie's last ability refers to the exiled creature, not the exiled card."
    );
    supported("Food Chain");
    // Gemrazer (mana value 4) merged with Grizzly Bears (2): the permanent has the mana value of
    // the component on top, whatever both cards' are in exile.
    for (on_top, mana) in [(true, 5), (false, 3)] {
        let mut t = main_phase();
        let one = merged(&mut t, P0, "Grizzly Bears", on_top);
        assert_eq!(food_chain(&mut t, one), mana, "on top: {on_top}");
        assert!(t.in_exile("Grizzly Bears") && t.in_exile("Gemrazer"));
    }
    // Chittering Host's mana value is that of both cards' front faces: 2 and 5.
    let mut t = main_phase();
    let host = melded(&mut t, P0, RATS, "Chittering Host");
    assert_eq!(food_chain(&mut t, host), 8);
    // A Clone (mana value 4) that is a copy of Craw Wurm (6).
    let mut t = main_phase();
    let wurm = t.battlefield(P0, "Craw Wurm");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(wurm)]);
    let clone = t.enter(P0, "Clone");
    t.resolve_all();
    assert_eq!(t.g.obj(clone).chars.name, "Craw Wurm");
    assert_eq!(food_chain(&mut t, clone), 7);
    // A face-down Exalted Angel (6) had none.
    let mut t = main_phase();
    let angel = t.battlefield(P0, "Exalted Angel");
    assert!(facedown::turn_face_down(&mut t.g, angel));
    assert_eq!(food_chain(&mut t, angel), 1);
}

#[test]
fn a_payment_planned_with_a_merged_creature_counts_its_mana_value() {
    cr!("605.3a", "601.2g", "731.2b", "731.3c");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // With Grizzly Bears (mana value 2) on top of Gemrazer (4), Food Chain makes three mana:
    // enough for Centaur Courser ({2}{G}), not for Giant Spider ({3}{G}).
    for (on_top, spider) in [(false, false), (true, true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Food Chain");
        let one = merged(&mut t, P0, "Grizzly Bears", on_top);
        let four = t.hand(P0, "Giant Spider");
        assert_eq!(can_cast(&mut t, P0, four, CastMethod::Normal), spider);
        let three = t.hand(P0, "Centaur Courser");
        assert!(can_cast(&mut t, P0, three, CastMethod::Normal));
        t.cast(P0, three).go();
        assert!(!t.on_battlefield(one));
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Centaur Courser").len(), 1);
    }
}

// --- "The exiled card" of an ability granted to a token ----------------------------------------

/// The Bat tokens Timothar made, in the order they were made.
fn bats(t: &TestGame) -> Vec<ObjectId> {
    let all = t.g.battlefield.iter().copied();
    let mut v: Vec<ObjectId> = all
        .filter(|o| t.g.obj(*o).chars.name == "Bat Token")
        .collect();
    v.sort();
    v
}

/// `bat` attacks P1 and connects.
fn connects(t: &mut TestGame, bat: ObjectId) {
    t.g.obj_mut(bat).summoning_sick = false;
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(bat, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(bat), "{}", t.dump_log());
}

#[test]
fn timothars_bat_returns_each_card_of_the_vampire_exiled_for_it() {
    cr!("607.2a", "713.8c", "731.3c");
    ruling!(
        "Timothar, Baron of Bats",
        "The ability of each Bat token you create refers only to the card you exile during the resolution of the ability that created that token."
    );
    ruling!(
        "Fang, Fearless l'Cie",
        "If an effect moves a melded permanent to a new zone and then affects \"that card,\" it affects both cards."
    );
    supported("Timothar, Baron of Bats");
    // "Whenever another nontoken Vampire you control dies, you may pay {1} and exile it. If you
    // do, create a 1/1 black Bat creature token with flying. It gains "When this token deals
    // combat damage to a player, sacrifice it and return the exiled card to the battlefield
    // tapped."": a Vampire merged with a Gemrazer in either order (with Maskwood Nexus, each
    // creature is a Vampire), and a Chittering Host.
    for case in 0..3 {
        let mut t = main_phase();
        t.battlefield(P0, "Timothar, Baron of Bats");
        t.lands(P0, "Swamp", 2);
        let (one, cards) = match case {
            2 => (melded(&mut t, P0, RATS, "Chittering Host"), RATS),
            _ => {
                let one = merged(&mut t, P0, "Vampire Nighthawk", case == 0);
                (one, ["Vampire Nighthawk", "Gemrazer"])
            }
        };
        t.battlefield(P0, "Maskwood Nexus");
        t.answer_yes(P0, true);
        dies(&mut t, one);
        assert!(cards.iter().all(|c| t.in_exile(c)), "{}", t.dump_log());
        // Another Vampire's Bat is about that one's card alone.
        let child = t.battlefield(P0, "Child of Night");
        t.answer_yes(P0, true);
        dies(&mut t, child);
        let v = bats(&t);
        assert_eq!(v.len(), 2, "{}", t.dump_log());
        connects(&mut t, v[0]);
        for c in cards {
            let back = t.named_on_battlefield(c);
            assert_eq!(back.len(), 1, "case {case}: {c}\n{}", t.dump_log());
            assert!(t.g.obj(back[0]).tapped);
        }
        assert!(t.in_exile("Child of Night"));
        connects(&mut t, v[1]);
        assert_eq!(t.named_on_battlefield("Child of Night").len(), 1);
    }
}

// --- An ability a card gives itself ------------------------------------------------------------

/// The live objects named `name` in exile.
fn exiled(t: &TestGame, name: &str) -> Vec<ObjectId> {
    let all = t.g.exile.iter().copied();
    all.filter(|o| t.g.obj(*o).chars.name == name).collect()
}

#[test]
fn each_card_of_a_merged_cosima_gains_the_ability() {
    cr!("731.3c", "201.5b", "400.7");
    ruling!(
        "Cosima, God of the Voyage // The Omenkeel",
        "While the triggered ability Cosima gains is resolving, if you don't put a voyage counter on Cosima, you'll immediately return it to the battlefield and draw cards equal to the number of voyage counters Cosima had on it in exile."
    );
    supported("Cosima, God of the Voyage // The Omenkeel");
    // "At the beginning of your upkeep, you may exile Cosima. If you do, it gains "Whenever a
    // land you control enters, if Cosima is exiled, you may put a voyage counter on it. If you
    // don't, return Cosima to the battlefield with X +1/+1 counters on it and draw X cards,
    // where X is the number of voyage counters on it.""
    let cards = ["Cosima, God of the Voyage", "Gemrazer"];
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        for _ in 0..4 {
            t.library_top(P0, "Craw Wurm");
        }
        merged(&mut t, P0, cards[0], on_top);
        t.answer_yes(P0, true);
        t.set_step(P0, Step::Untap);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        let [a, b] = cards.map(|c| exiled(&t, c)[..].to_vec());
        assert_eq!((a.len(), b.len()), (1, 1), "{}", t.dump_log());
        // A land: a counter on each. Another: each returns with a counter, and a card for each.
        t.answer_yes(P0, true).answer_yes(P0, true);
        t.enter(P0, "Forest");
        t.resolve_all();
        for o in [a[0], b[0]] {
            assert_eq!(t.counters(o, "voyage"), 1, "{}", t.dump_log());
        }
        let hand = t.hand_size(P0);
        t.answer_yes(P0, false).answer_yes(P0, false);
        t.enter(P0, "Forest");
        t.resolve_all();
        for c in cards {
            let back = t.named_on_battlefield(c);
            assert_eq!(back.len(), 1, "{c}: {}", t.dump_log());
            assert_eq!(t.counters(back[0], "+1/+1"), 1);
        }
        assert_eq!(t.hand_size(P0), hand + 2);
    }
}

// --- "Exile it and collect evidence" -----------------------------------------------------------

#[test]
fn no_card_exiled_with_lamplight_phoenix_is_evidence() {
    cr!("701.59b", "731.3c");
    ruling!(
        "Lamplight Phoenix",
        "You can't exile Lamplight Phoenix from your graveyard to pay the collect evidence cost of its triggered ability."
    );
    ruling!(
        "Lamplight Phoenix",
        "If you can't exile enough cards to meet or exceed the required mana value, you can't choose to collect evidence at all."
    );
    supported("Lamplight Phoenix");
    // "When this creature dies, you may exile it and collect evidence 4. If you do, return this
    // card to the battlefield tapped.": "it" is each card, so Gemrazer (mana value 4), exiled
    // with the Phoenix, can't be the evidence.
    let cards = ["Lamplight Phoenix", "Gemrazer"];
    for on_top in [true, false] {
        for wurm in [false, true] {
            let mut t = main_phase();
            if wurm {
                t.graveyard(P0, "Craw Wurm");
            }
            let one = merged(&mut t, P0, cards[0], on_top);
            t.answer_yes(P0, true);
            dies(&mut t, one);
            let case = format!("on top {on_top}, wurm {wurm}: {}", t.dump_log());
            for c in cards {
                let back = t.named_on_battlefield(c);
                assert_eq!(back.len(), usize::from(wurm), "{c} {case}");
                assert!(back.iter().all(|o| t.g.obj(*o).tapped), "{c} {case}");
                assert_eq!(t.in_graveyard(P0, c), !wurm, "{c} {case}");
            }
            assert_eq!(t.in_exile("Craw Wurm"), wurm, "{case}");
        }
    }
}

// --- What a cost returned ----------------------------------------------------------------------

#[test]
fn that_land_is_the_one_returned_even_if_its_card_went_to_the_command_zone() {
    cr!("118.11", "608.2h", "903.9b", "903.9c", "731.3");
    ruling!(
        "Wonderscape Sage",
        "Use the subtypes of the returned land as it last existed on the battlefield to determine whether or not you must discard a card."
    );
    supported("Wonderscape Sage");
    // "{T}, Return a land you control to its owner's hand: Draw a card. Then discard a card
    // unless that land had a nonbasic land type." With Ashaya, Soul of the Wild a commander is a
    // Forest, with an everything counter and Omo, Queen of Vesuva also a land of every other
    // type. Its owner puts it into the command zone instead: it was that land all the same.
    for everything in [true, false] {
        for on_top in [None, Some(true), Some(false)] {
            let mut t = main_phase();
            t.g.config.variant = Variant::Commander;
            for c in ["Ashaya, Soul of the Wild", "Omo, Queen of Vesuva"] {
                t.battlefield(P0, c);
            }
            let sage = t.battlefield(P0, "Wonderscape Sage");
            let land = t.battlefield(P0, "Isamaru, Hound of Konda");
            t.g.obj_mut(land).is_commander = true;
            if let Some(on_top) = on_top {
                mutate_with(&mut t, P0, "Gemrazer", land, on_top);
            }
            if everything {
                t.g.add_counters(obj(land), "everything", 1, None);
            }
            t.g.recompute();
            t.library_top(P0, "Craw Wurm");
            let hand = t.hand_size(P0);
            t.answer_choose(P0, &[obj(land)]).answer_yes(P0, true);
            t.activate(P0, sage, 0, &[]).expect("activate");
            t.resolve_all();
            let case = format!("{everything} {on_top:?}: {}", t.dump_log());
            let command = &t.g.command;
            let mut there = command.iter().filter(|o| t.g.obj(**o).is_commander);
            assert!(there.next().is_some(), "{case}");
            // The card drawn, and the other component.
            let more = 1 + usize::from(on_top.is_some());
            let discarded = usize::from(!everything);
            assert_eq!(t.hand_size(P0), hand + more - discarded, "{case}");
            assert_eq!(t.graveyard_size(P0), discarded, "{case}");
        }
    }
}

// --- What a later part of an effect finds ------------------------------------------------------

/// A creature that `card` of P0 became as Vadrok, Apex of Thunder, P0's commander, mutated onto it.
fn under_vadrok(t: &mut TestGame, card: &str) -> ObjectId {
    t.g.config.variant = Variant::Commander;
    let one = t.battlefield(P0, card);
    let vadrok = t.hand(P0, "Vadrok, Apex of Thunder");
    t.g.obj_mut(vadrok).is_commander = true;
    // Mutate {1}{W/U}{R}{R}.
    t.g.players[0].mana_pool.add_type(ManaType::R, 4);
    t.g.players[0].mana_pool.add_type(ManaType::U, 1);
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    let mutate = CastMethod::Keyword(KeywordKind::Mutate);
    t.cast(P0, vadrok).method(mutate).target(one).go();
    t.resolve_all();
    assert_eq!(t.obj(one).chars.name, "Vadrok, Apex of Thunder");
    one
}

/// P0's commander alone is in the command zone.
fn in_command_zone(t: &TestGame) -> bool {
    let there: Vec<_> = t.g.command.iter().map(|o| t.obj(*o)).collect();
    there.len() == 1 && there[0].is_commander
}

#[test]
fn each_card_is_found_though_the_first_went_to_the_command_zone() {
    cr!("400.7j", "603.7c", "607.2q", "731.3c", "903.9a");
    for card in [
        "Tawnos's Coffin",
        "Shifty Doppelganger",
        "Fear of Abduction",
    ] {
        supported(card);
    }
    // "Exile target creature and all Auras attached to it. Note the number and kind of counters
    // that were on that creature. When this artifact leaves the battlefield or becomes untapped,
    // return that exiled card to the battlefield under its owner's control tapped with the noted
    // number and kind of counters on it. If you do, return the other exiled cards to the
    // battlefield under their owner's control attached to that permanent."
    let mut t = main_phase();
    let one = under_vadrok(&mut t, "Grizzly Bears");
    t.g.add_counters(obj(one), types::counters::PLUS1, 2, None);
    let aura = t.battlefield(P0, "Holy Strength");
    t.g.attach(aura, obj(one));
    let coffin = t.battlefield(P1, "Tawnos's Coffin");
    t.lands(P1, "Swamp", 3);
    t.answer_yes(P0, true);
    t.activate(P1, coffin, 0, &[obj(one)]).expect("activate");
    t.resolve_all();
    assert!(in_command_zone(&t), "{}", t.dump_log());
    assert!(t.in_exile("Grizzly Bears") && t.in_exile("Holy Strength"));
    dies(&mut t, coffin);
    let [bears] = t.named_on_battlefield("Grizzly Bears")[..] else {
        panic!("not back: {}", t.dump_log());
    };
    assert!(t.obj(bears).tapped && t.counters(bears, types::counters::PLUS1) == 2);
    let [aura] = t.named_on_battlefield("Holy Strength")[..] else {
        panic!("not back: {}", t.dump_log());
    };
    assert_eq!(t.obj(aura).attached_to, Some(obj(bears)));
    assert!(in_command_zone(&t));

    // "{3}{U}, Exile this creature: You may put a creature card from your hand onto the
    // battlefield. If you do, that creature gains haste until end of turn. At the beginning of the
    // next end step, sacrifice that creature. If you do, return this card to the battlefield."
    let mut t = main_phase();
    let one = under_vadrok(&mut t, "Shifty Doppelganger");
    t.hand(P0, "Craw Wurm");
    t.lands(P0, "Island", 4);
    t.answer_yes(P0, true).answer_yes(P0, true);
    t.activate(P0, one, 0, &[]).expect("activate");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Craw Wurm").len(), 1);
    assert!(in_command_zone(&t), "{}", t.dump_log());
    assert!(t.in_exile("Shifty Doppelganger"));
    t.advance_to_step(Step::End);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Craw Wurm"));
    let back = t.named_on_battlefield("Shifty Doppelganger").len();
    assert_eq!(back, 1, "{}", t.dump_log());
    assert!(in_command_zone(&t));

    // "As an additional cost to cast this spell, exile a creature you control. ... When this
    // creature leaves the battlefield, put each card exiled with it into its owner's hand."
    let mut t = main_phase();
    let one = under_vadrok(&mut t, "Grizzly Bears");
    let fear = t.hand(P0, "Fear of Abduction");
    t.lands(P0, "Plains", 6);
    t.answer_choose(P0, &[obj(one)]).answer_yes(P0, true);
    t.cast(P0, fear).go();
    t.resolve_all();
    assert!(in_command_zone(&t) && t.in_exile("Grizzly Bears"));
    let fear = t.named_on_battlefield("Fear of Abduction")[0];
    dies(&mut t, fear);
    assert!(t.in_hand(P0, "Grizzly Bears"), "{}", t.dump_log());
}

#[test]
fn that_card_is_the_one_exiled_not_the_commander_that_went_to_the_command_zone() {
    cr!("400.7j", "603.6c", "731.3c", "903.9a", "607.2a");
    ruling!(
        "Hofri Ghostforge",
        "When it leaves the battlefield, you return only that card to your graveyard, not any other"
    );
    ruling!(
        "Myrkul, Lord of Bones",
        "creates a copy of the card as it last existed in the graveyard"
    );
    for c in [
        "Hofri Ghostforge",
        "Myrkul, Lord of Bones",
        "The Master, Gallifrey's End",
    ] {
        supported(c);
    }
    // "Whenever another nontoken creature you control dies, exile it. If you do, create a token
    // that's a copy of that creature, except it's a Spirit in addition to its other types and it
    // has "When this token leaves the battlefield, return the exiled card to its owner's
    // graveyard.""
    let mut t = main_phase();
    t.battlefield(P0, "Hofri Ghostforge");
    let one = under_vadrok(&mut t, "Grizzly Bears");
    t.answer_yes(P0, true);
    dies(&mut t, one);
    assert!(in_command_zone(&t) && t.in_exile("Grizzly Bears"));
    let [spirit] = t.named_on_battlefield("Vadrok, Apex of Thunder")[..] else {
        panic!("no token: {}", t.dump_log());
    };
    dies(&mut t, spirit);
    assert!(t.in_graveyard(P0, "Grizzly Bears"), "{}", t.dump_log());
    assert!(in_command_zone(&t));

    // "Whenever another nontoken creature you control dies, you may exile it. If you do, create a
    // token that's a copy of that card, except it's an enchantment and loses all other card types."
    let mut t = main_phase();
    t.battlefield(P0, "Myrkul, Lord of Bones");
    let one = under_vadrok(&mut t, "Grizzly Bears");
    t.answer_yes(P0, true).answer_yes(P0, true);
    dies(&mut t, one);
    assert!(in_command_zone(&t) && t.in_exile("Grizzly Bears"));
    let [bears] = t.named_on_battlefield("Grizzly Bears")[..] else {
        panic!("no token: {}", t.dump_log());
    };
    assert!(t.obj(bears).is_token() && !t.obj(bears).is_creature());
    assert!(t.named_on_battlefield("Vadrok, Apex of Thunder").is_empty());

    // "Whenever a nontoken artifact creature you control dies, you may exile it. If you do, choose
    // an opponent with the most life among your opponents. That player faces a villainous choice —
    // They lose 4 life, or you create a token that's a copy of that card."
    let mut t = main_phase();
    t.g.config.variant = Variant::Commander;
    t.battlefield(P0, "The Master, Gallifrey's End");
    let traxos = t.battlefield(P0, "Traxos, Scourge of Kroog");
    t.g.obj_mut(traxos).is_commander = true;
    mutate_with(&mut t, P0, "Gemrazer", traxos, false);
    t.answer_yes(P0, true).answer_yes(P0, true);
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    dies(&mut t, traxos);
    assert!(in_command_zone(&t) && t.in_exile("Gemrazer"));
    let [copy] = t.named_on_battlefield("Gemrazer")[..] else {
        panic!("no token: {}", t.dump_log());
    };
    assert!(t.obj(copy).is_token());
    let traxos = t.named_on_battlefield("Traxos, Scourge of Kroog");
    assert!(traxos.is_empty() && t.life(P1) == 20);
}

#[test]
fn each_card_of_a_creature_that_died_this_turn_is_found_at_the_end_step() {
    cr!("713.8c", "731.3c", "603.10a", "700.4", "608.2h");
    supported("Krovikan Vampire");
    // "... if a creature dealt damage by this creature this turn died, put that card onto the
    // battlefield under your control. Sacrifice it when you lose control of this creature."
    type Board = fn(&mut TestGame) -> ObjectId;
    let boards: [(Board, &[&str]); 4] = [
        (
            |t| merged(t, P1, "Grizzly Bears", true),
            &["Gemrazer", "Grizzly Bears"],
        ),
        (
            |t| merged(t, P1, "Grizzly Bears", false),
            &["Gemrazer", "Grizzly Bears"],
        ),
        (|t| melded(t, P1, RATS, "Chittering Host"), &RATS),
        // Two creatures are one object each.
        (
            |t| {
                let also = t.battlefield(P1, "Hill Giant");
                let vampire = t.named_on_battlefield("Krovikan Vampire")[0];
                t.g.deal_damage(vampire, Entity::Object(also), 3, false);
                t.battlefield(P1, "Grizzly Bears")
            },
            &["Hill Giant", "Grizzly Bears"],
        ),
    ];
    for (board, cards) in boards {
        let mut t = main_phase();
        let vampire = t.battlefield(P0, "Krovikan Vampire");
        let one = board(&mut t);
        t.g.deal_damage(vampire, Entity::Object(one), 1, false);
        dies(&mut t, one);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        for c in cards {
            let there = t.named_on_battlefield(c);
            assert_eq!(there.len(), 1, "{c}: {}", t.dump_log());
            assert_eq!(t.obj(there[0]).controller, P0, "{c}");
        }
        dies(&mut t, vampire);
        for c in cards {
            assert!(t.in_graveyard(P1, c), "{c}: {}", t.dump_log());
        }
    }
    // A commander that its owner put into the command zone from the graveyard isn't that card any
    // more (CR 903.9a); the other card is.
    let mut t = main_phase();
    let vampire = t.battlefield(P1, "Krovikan Vampire");
    let one = under_vadrok(&mut t, "Grizzly Bears");
    t.g.deal_damage(vampire, Entity::Object(one), 1, false);
    dies(&mut t, one);
    assert!(in_command_zone(&t), "{}", t.dump_log());
    t.advance_to_step(Step::End);
    t.resolve_all();
    assert!(in_command_zone(&t), "{}", t.dump_log());
    let bears = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(bears.len(), 1, "{}", t.dump_log());
    assert_eq!(t.obj(bears[0]).controller, P1);
}

#[test]
fn a_permanent_sacrificed_this_turn_had_the_types_it_had_on_the_battlefield() {
    cr!("608.2h", "701.21a", "731.2a", "205.2a");
    supported("Korvold, Gleeful Glutton");
    // "This spell costs {1} less to cast for each card type among permanents you've sacrificed
    // this turn."
    type Board = fn(&mut TestGame) -> ObjectId;
    let boards: [(Board, usize); 5] = [
        // An artifact creature card under a Gemrazer is part of a creature, on top of it of an
        // artifact creature.
        (|t| merged(t, P0, "Ornithopter", true), 1),
        (|t| merged(t, P0, "Ornithopter", false), 2),
        // An artifact creature that isn't what its card is.
        (
            |t| {
                let copied = t.battlefield(P1, "Ornithopter");
                a_copy(t, copied, false)
            },
            2,
        ),
        // A land that is also a creature.
        (
            |t| {
                let land = t.battlefield(P0, "Mutavault");
                t.lands(P0, "Forest", 1);
                t.activate(P0, land, 1, &[]).expect("animate it");
                t.resolve_all();
                land
            },
            2,
        ),
        (|t| t.battlefield(P0, "Mutavault"), 1),
    ];
    for (i, (board, types)) in boards.into_iter().enumerate() {
        let mut t = main_phase();
        let one = board(&mut t);
        t.g.sacrifice(one, P0);
        t.settle();
        let untapped = |t: &TestGame| {
            let lands = t.g.battlefield.iter().map(|o| t.obj(*o));
            lands.filter(|o| o.controller == P0 && !o.tapped).count()
        };
        assert_eq!(untapped(&t), 0, "{i}: {}", t.dump_log());
        // {5}{B}{R}{G}, less the types.
        t.lands(P0, "Swamp", 1);
        t.lands(P0, "Mountain", 1);
        t.lands(P0, "Forest", 5 - types);
        let korvold = t.hand(P0, "Korvold, Gleeful Glutton");
        assert!(!can_cast(&mut t, P0, korvold, CastMethod::Normal), "{i}");
        t.lands(P0, "Forest", 1);
        assert!(can_cast(&mut t, P0, korvold, CastMethod::Normal), "{i}");
    }
}

#[test]
fn an_ability_about_a_creature_that_has_left_finds_none_of_its_cards() {
    cr!("400.7", "400.7j", "713.8c", "731.3c");
    supported("Cowardice");
    supported("Slab Hammer");
    // "Whenever a creature becomes the target of a spell or ability, return that creature to its
    // owner's hand.": it died in response, so its cards stay in the graveyard, like the card of
    // any other creature.
    for made_of in [
        &["Grizzly Bears"][..],
        &["Gemrazer", "Grizzly Bears"],
        &["Grizzly Bears", "Gemrazer"],
        &RATS,
    ] {
        let mut t = main_phase();
        let creature = match made_of {
            [one] => t.battlefield(P0, one),
            ["Gemrazer", under] => merged(&mut t, P0, under, true),
            [over, "Gemrazer"] => merged(&mut t, P0, over, false),
            _ => melded(&mut t, P0, RATS, "Chittering Host"),
        };
        t.battlefield(P1, "Cowardice");
        cast(&mut t, P0, "Giant Growth", &[obj(creature)]);
        t.settle();
        assert_eq!(t.g.stack.len(), 2, "{made_of:?}: {}", t.dump_log());
        t.g.destroy(creature, None);
        t.resolve_all();
        for name in made_of {
            assert!(t.in_graveyard(P0, name), "{name}: {}", t.dump_log());
        }
        assert_eq!(t.hand_size(P0), 0, "{made_of:?}: {}", t.dump_log());
    }
    // "... you may return a land you control to its owner's hand. If you do, the creature gets
    // +2/+2 until end of turn.": the creature itself was the land. No card in the hand gets it.
    for merged_with in [false, true] {
        let mut t = main_phase();
        let arbor = match merged_with {
            false => t.battlefield(P0, "Dryad Arbor"),
            true => merged(&mut t, P0, "Dryad Arbor", false),
        };
        let hammer = t.battlefield(P0, "Slab Hammer");
        assert!(t.g.attach(hammer, obj(arbor)));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(arbor)]);
        t.attack(&[(arbor, Entity::Player(P1))], &[]);
        t.resolve_all();
        assert!(!t.g.is_live(arbor), "{}", t.dump_log());
        let hand = t.g.player(P0).hand.clone();
        assert_eq!(hand.len(), 1 + usize::from(merged_with));
        for card in hand {
            let name = t.g.obj(card).chars.name.to_string();
            let printed = if name == "Gemrazer" { (4, 4) } else { (1, 1) };
            assert_eq!(t.pt(card), printed, "{name}: {}", t.dump_log());
        }
        assert!(t.g.effects.is_empty(), "{:?}", t.g.effects);
    }
}

#[test]
fn the_source_is_found_again_after_an_instruction_about_something_else() {
    cr!("400.7j", "608.2c", "713.8c", "731.3c");
    // (No card of the pool has an instruction about something else between the two.)
    let traveler = card_from_text(
        "Restless Traveler",
        "{1}{U}",
        "Creature — Elemental",
        Some((2, 2)),
        "{1}: Exile this creature. Mill a card. Return this card to the battlefield under its owner's control.\n\
         {1}: Exile this creature. Mill a card. Put an ice counter on this creature.",
    );
    for (on_top, back) in [(true, true), (false, true), (true, false), (false, false)] {
        let mut t = main_phase();
        let one = t.custom(P0, traveler.clone(), object::Zone::Battlefield);
        t.settle();
        mutate_with(&mut t, P0, "Gemrazer", one, on_top);
        t.library_top(P0, "Craw Wurm");
        t.lands(P0, "Forest", 1);
        t.activate(P0, one, usize::from(!back), &[])
            .expect("activate");
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Craw Wurm"), "{}", t.dump_log());
        for name in ["Gemrazer", "Restless Traveler"] {
            let there = match back {
                true => t.named_on_battlefield(name),
                false => t.g.find_in_zone(object::Zone::Exile, name),
            };
            let case = format!("{name}, on top: {on_top}: {}", t.dump_log());
            assert_eq!(there.len(), 1, "{case}");
            assert_eq!(t.counters(there[0], "ice"), u32::from(!back), "{case}");
        }
    }
}

#[test]
fn no_card_of_a_permanent_put_back_by_its_own_ability_is_linked_to_it() {
    cr!("607.1d", "400.7", "731.3c");
    // "At the beginning of your end step, exile target creature you control, then return it to the
    // battlefield under its owner's control. ...": Y'shtola Rhul herself, a Gemrazer under her.
    // The creatures are new objects, not some that a permanent put onto the battlefield.
    for itself in [true, false] {
        let mut t = main_phase();
        let one = merged(&mut t, P0, "Y'shtola Rhul", false);
        let other = merged(&mut t, P0, "Grizzly Bears", false);
        let (target, cards) = if itself {
            (one, ["Y'shtola Rhul", "Gemrazer"])
        } else {
            (other, ["Grizzly Bears", "Gemrazer"])
        };
        t.answer_targets(P0, &[obj(target)]);
        t.advance_to_step(Step::End);
        t.resolve_all();
        assert!(!t.g.is_live(target), "{}", t.dump_log());
        for name in cards {
            let [back] = t.named_on_battlefield(name)[..] else {
                panic!("{name}: {}", t.dump_log());
            };
            assert_eq!(t.obj(back).created_by.is_none(), itself, "{name}");
        }
    }
}

// --- Face down in exile ------------------------------------------------------------------------

#[test]
fn the_cards_of_a_permanent_exiled_face_down_are_in_one_pile() {
    cr!("406.4", "713.8", "731.3");
    supported("Free-for-All");
    // "When this enchantment enters, exile all creatures face down.": P0, who can't look at
    // them, may then choose only that pile with Wasteland Strangler ("you may put a card an
    // opponent owns from exile into that player's graveyard"), not one of its cards.
    for case in 0..3 {
        let mut t = main_phase();
        t.battlefield(P1, "Craw Wurm");
        let cards = match case {
            2 => {
                melded(&mut t, P1, RATS, "Chittering Host");
                RATS
            }
            _ => {
                merged(&mut t, P1, "Grizzly Bears", case == 0);
                ["Grizzly Bears", "Gemrazer"]
            }
        };
        t.enter(P0, "Free-for-All");
        t.resolve_all();
        for c in cards.into_iter().chain(["Craw Wurm"]) {
            let there: Vec<ObjectId> = (t.g.exile.iter().copied())
                .filter(|o| t.g.obj(*o).card.as_ref().is_some_and(|d| *d.name == *c))
                .collect();
            assert_eq!(there.len(), 1, "{c} {}", t.dump_log());
            assert!(t.g.obj(there[0]).face_down, "{c}");
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.enter(P0, "Wasteland Strangler");
        t.resolve_all();
        let offered = t.offered_since(from);
        let choices = offered.iter().filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.len()),
            _ => None,
        });
        assert_eq!(choices.collect::<Vec<_>>(), [1], "{case} {offered:?}");
        assert_eq!(t.graveyard_size(P1), 1);
    }
}

// --- Ante --------------------------------------------------------------------------------------

fn ante_game() -> TestGame {
    let config = game::GameConfig {
        ante: true,
        ..Default::default()
    };
    let mut t = TestGame::with_config(2, config);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The owners of the cards named `name` in `p`'s graveyard.
fn owners_there(t: &TestGame, p: PlayerId, name: &str) -> Vec<PlayerId> {
    let all = t.g.player(p).graveyard.iter();
    let named = all.filter(|o| t.g.obj(**o).chars.name == name);
    named.map(|o| t.g.obj(*o).owner).collect()
}

#[test]
fn ownership_of_each_card_of_a_merged_permanent_is_exchanged() {
    cr!("407.3", "731.3c", "108.3", "903.9a");
    for card in ["Tempest Efreet", "Timmerian Fiends", "Bronze Tablet"] {
        supported(card);
    }
    // "... Exchange ownership of the revealed card and Tempest Efreet. Put the revealed card
    // into your hand and Tempest Efreet from anywhere into that player's graveyard."
    for on_top in [true, false] {
        let mut t = ante_game();
        let giant = t.hand(P1, "Hill Giant");
        let one = merged(&mut t, P0, "Tempest Efreet", on_top);
        t.answer_yes(P1, false);
        t.activate(P0, one, 0, &[Entity::Player(P1)])
            .expect("activate");
        t.resolve_all();
        assert_eq!(t.g.obj(t.g.current(giant)).owner, P0);
        assert!(t.in_hand(P0, "Hill Giant"));
        for c in ["Tempest Efreet", "Gemrazer"] {
            assert_eq!(owners_there(&t, P1, c), [P1], "{c} {}", t.dump_log());
        }
    }
    // "... exchange ownership of that artifact and this creature. Put the artifact card into
    // your graveyard and this creature from anywhere into that player's graveyard.": an
    // Ornithopter on top of a Gemrazer.
    let mut t = ante_game();
    let thopter = merged(&mut t, P1, "Ornithopter", false);
    let fiends = t.battlefield(P0, "Timmerian Fiends");
    t.lands(P0, "Swamp", 3);
    t.answer_yes(P1, false);
    t.activate(P0, fiends, 0, &[obj(thopter)])
        .expect("activate");
    t.resolve_all();
    for c in ["Ornithopter", "Gemrazer"] {
        assert_eq!(owners_there(&t, P0, c), [P0], "{c} {}", t.dump_log());
    }
    assert_eq!(owners_there(&t, P1, "Timmerian Fiends"), [P1]);
    // The first card may have been put into the command zone before the ability resolves (CR
    // 903.9a).
    let mut t = ante_game();
    t.hand(P1, "Hill Giant");
    let one = under_vadrok(&mut t, "Tempest Efreet");
    t.answer_yes(P0, true).answer_yes(P1, false);
    t.activate(P0, one, 0, &[Entity::Player(P1)])
        .expect("activate");
    t.resolve_all();
    assert!(t.in_hand(P0, "Hill Giant"), "{}", t.dump_log());
    assert_eq!(owners_there(&t, P1, "Tempest Efreet"), [P1]);
    // "Exile this artifact and target nontoken permanent an opponent owns. ... Otherwise, that
    // player owns this card and you own the other exiled card."
    let mut t = ante_game();
    let bears = merged(&mut t, P1, "Grizzly Bears", true);
    let tablet = t.battlefield(P0, "Bronze Tablet");
    t.g.obj_mut(tablet).tapped = false;
    t.lands(P0, "Island", 4);
    t.answer_yes(P1, false);
    t.activate(P0, tablet, 0, &[obj(bears)]).expect("activate");
    t.resolve_all();
    for (c, p) in [
        ("Grizzly Bears", P0),
        ("Gemrazer", P0),
        ("Bronze Tablet", P1),
    ] {
        let there = exiled(&t, c);
        assert_eq!(there.len(), 1, "{c} {}", t.dump_log());
        assert_eq!(t.g.obj(there[0]).owner, p, "{c}");
    }
}

// --- A reversed action -------------------------------------------------------------------------

/// The cards of `p`'s library, from the bottom: their names.
fn library(t: &TestGame, p: PlayerId) -> Vec<String> {
    let cards = t.g.player(p).library.iter();
    let names = cards.map(|o| t.g.obj(*o).chars.name.to_string());
    names.collect()
}

#[test]
fn a_merged_permanent_shuffled_away_in_a_reversed_action_left_once() {
    cr!("734.1", "731.3", "731.3d", "713.8");
    interp!("illegal-action-reversal-restores-libraries");
    // A Darksteel Colossus on top of a Gemrazer, or the melded Chittering Host, is put into its
    // owner's library in an action that is then reversed: both cards stay there, in the order
    // the attempt gave the library, and each moved there once.
    for case in 0..3 {
        let mut t = main_phase();
        let cards = match case {
            2 => RATS,
            _ => ["Darksteel Colossus", "Gemrazer"],
        };
        let one = match case {
            2 => melded(&mut t, P0, RATS, "Chittering Host"),
            _ => merged(&mut t, P0, "Darksteel Colossus", false),
        };
        let size = t.library_size(P0);
        let before = t.g.clone();
        if case == 0 {
            // "If Darksteel Colossus would be put into a graveyard from anywhere, reveal
            // Darksteel Colossus and shuffle it into its owner's library instead."
            t.g.sacrifice(one, P0);
        } else {
            let to = object::Zone::Library(P0);
            t.g.move_object(one, to, events::MoveCause::Effect, Some(P0));
        }
        let attempt = library(&t, P0);
        assert_eq!(attempt.len(), size + 2, "{}", t.dump_log());
        let events = before.turn_events.len();
        t.g.roll_back(before);
        assert!(!t.on_battlefield(one), "case {case}: {}", t.dump_log());
        assert_eq!(library(&t, P0), attempt, "case {case}");
        t.g.flush_events();
        let moved = t.g.turn_events[events..].iter().filter(|e| {
            matches!(e, events::Event::ZoneChange { to: object::Zone::Library(p), .. } if *p == P0)
        });
        assert_eq!(moved.count(), 2, "case {case}");
        for c in cards {
            assert_eq!(attempt.iter().filter(|n| *n == c).count(), 1, "{c}");
        }
    }
}

#[test]
fn a_merged_commander_kept_from_a_library_in_a_reversed_action_left_all_the_same() {
    cr!("734.1", "903.9b", "903.9c", "731.3");
    interp!("illegal-action-reversal-restores-libraries");
    // P0's commander Isamaru, merged with a Gemrazer, would be put into P0's library in an action
    // that is then reversed: P0 put Isamaru into the command zone instead, Gemrazer went to the
    // library. The card in the library stays there, so the permanent has left the battlefield.
    for on_top in [true, false] {
        let mut t = main_phase();
        t.g.config.variant = Variant::Commander;
        let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
        t.g.obj_mut(isamaru).is_commander = true;
        mutate_with(&mut t, P0, "Gemrazer", isamaru, on_top);
        let before = t.g.clone();
        t.answer_yes(P0, true);
        let to = object::Zone::Library(P0);
        t.g.move_object(isamaru, to, events::MoveCause::Effect, Some(P0));
        let attempt = library(&t, P0);
        assert_eq!(attempt.iter().filter(|n| *n == "Gemrazer").count(), 1);
        t.g.roll_back(before);
        let case = format!("on top: {on_top}: {}", t.dump_log());
        assert!(!t.on_battlefield(isamaru), "{case}");
        assert_eq!(library(&t, P0), attempt, "{case}");
        let command: Vec<_> = t.g.command.iter().map(|o| t.obj(*o)).collect();
        assert_eq!(command.len(), 1, "{case}");
        assert!(command[0].is_commander && command[0].chars.name == "Isamaru, Hound of Konda");
    }
}

// --- A merged permanent sacrificed for mana for a cost that exiles a card from the graveyard ---

#[test]
fn a_card_of_a_merged_creature_sacrificed_for_mana_is_exiled_for_the_same_cost() {
    cr!("602.2b", "601.2g", "601.2h", "731.3", "713.8", "400.3");
    interp!("default-cost-helpers");
    for name in ["Vault Robber", "Blood Pet", "Phyrexian Altar"] {
        supported(name);
    }
    // Vault Robber: "{1}, {T}, Exile a creature card from your graveyard: Create a Treasure
    // token." P0's graveyard is empty and P0 has no other mana than from "Sacrifice this
    // creature: Add {B}." (Blood Pet, merged with a Gemrazer) or "Sacrifice a creature: Add one
    // mana of any color." (Phyrexian Altar, for a Chittering Host).
    for case in 0..3 {
        let mut t = main_phase();
        let robber = t.battlefield(P0, "Vault Robber");
        let (one, cards) = match case {
            2 => {
                t.battlefield(P0, "Phyrexian Altar");
                (melded(&mut t, P0, RATS, "Chittering Host"), RATS)
            }
            _ => {
                let one = merged(&mut t, P0, "Blood Pet", case == 0);
                (one, ["Blood Pet", "Gemrazer"])
            }
        };
        t.activate(P0, robber, 0, &[])
            .expect("activate Vault Robber");
        t.resolve_all();
        let case = format!("case {case}: {}", t.dump_log());
        assert!(!t.on_battlefield(one), "{case}");
        assert_eq!(t.named_on_battlefield("Treasure Token").len(), 1, "{case}");
        let exiled: Vec<bool> = cards.iter().map(|c| t.in_exile(c)).collect();
        assert_eq!(exiled.iter().filter(|x| **x).count(), 1, "{case}");
        for (c, exiled) in cards.iter().zip(exiled) {
            assert_eq!(t.in_graveyard(P0, c), !exiled, "{c}: {case}");
        }
    }
}

// --- "Exile them, then meld them" ---------------------------------------------------------------

/// To the beginning of P0's combat, when Graf Rats's ability triggers: "if you both own and
/// control this creature and a creature named Midnight Scavengers, exile them, then meld them
/// into Chittering Host."
fn to_combat(t: &mut TestGame) {
    t.advance_to_step(Step::BeginningOfCombat);
    t.settle();
    t.resolve_all();
}

/// `creature` becomes a copy of `copied` until end of turn (Cytoshape: "Choose a nonlegendary
/// creature on the battlefield. Target creature becomes a copy of that creature ...").
pub fn cytoshape(t: &mut TestGame, creature: ObjectId, copied: ObjectId) {
    t.lands(P0, "Breeding Pool", 3);
    let spell = t.hand(P0, "Cytoshape");
    t.answer_choose(P0, &[obj(copied)]);
    t.cast(P0, spell).target(creature).go();
    t.resolve_all();
    let name = |o: ObjectId| t.obj(o).chars.name.clone();
    assert_eq!(name(creature), name(copied));
}

fn the_cards_of(t: &TestGame, permanent: ObjectId) -> Vec<String> {
    let cards = merge::physical_components(&t.g, permanent);
    let name = |c: &ObjectId| t.obj(*c).card.as_ref().expect("a card").name.to_string();
    let mut names: Vec<String> = cards.iter().map(name).collect();
    names.sort();
    names
}

#[test]
fn each_card_exiled_to_meld_can_be_melded() {
    cr!("701.42a", "701.42c", "713.8c", "731.3c", "702.140e", "201.5");
    interp!("any-meld-pair-among-the-exiled-cards-melds");
    supported("Graf Rats");
    supported("Cytoshape");
    // Gemrazer merged with Graf Rats, on top of it or under it: three cards are exiled, and
    // Gemrazer stays in exile.
    for on_top in [true, false] {
        let mut t = main_phase();
        merged(&mut t, P0, "Graf Rats", on_top);
        t.battlefield(P0, "Midnight Scavengers");
        to_combat(&mut t);
        let host = t.named_on_battlefield("Chittering Host");
        assert_eq!(host.len(), 1, "on top: {on_top}: {}", t.dump_log());
        assert_eq!(the_cards_of(&t, host[0]), RATS);
        assert!(t.in_exile("Gemrazer"));
        assert_eq!(t.g.exile.len(), 1);
    }
    // One Chittering Host is a copy of Graf Rats, another a copy of Midnight Scavengers: four
    // cards are exiled, and one of each is melded.
    let mut t = main_phase();
    let hosts = RATS.map(|_| melded(&mut t, P0, RATS, "Chittering Host"));
    for (host, name) in hosts.into_iter().zip(RATS) {
        let theirs = t.battlefield(P1, name);
        cytoshape(&mut t, host, theirs);
    }
    to_combat(&mut t);
    let host = t.named_on_battlefield("Chittering Host");
    assert_eq!(host.len(), 1, "{}", t.dump_log());
    assert_eq!(the_cards_of(&t, host[0]), RATS);
    assert_eq!(t.g.exile.len(), 2);
    assert!(RATS.iter().all(|name| t.in_exile(name)));
}

#[test]
fn the_cards_exiled_decide_what_they_meld_into() {
    cr!("701.42a", "701.42b", "701.42c", "707.2");
    interp!("any-meld-pair-among-the-exiled-cards-melds");
    let angels = ["Bruna, the Fading Light", "Gisela, the Broken Blade"];
    // Gisela is a copy of Graf Rats, and Bruna of Midnight Scavengers: in exile they are a meld
    // pair, that of Brisela.
    let mut t = main_phase();
    for (card, name) in [(angels[1], RATS[0]), (angels[0], RATS[1])] {
        let angel = t.battlefield(P0, card);
        let theirs = t.battlefield(P1, name);
        cytoshape(&mut t, angel, theirs);
    }
    to_combat(&mut t);
    let brisela = t.named_on_battlefield("Brisela, Voice of Nightmares");
    assert_eq!(brisela.len(), 1, "{}", t.dump_log());
    assert_eq!(the_cards_of(&t, brisela[0]), angels);
    assert!(t.g.exile.is_empty());
    // Gisela as a copy of Graf Rats, and a Midnight Scavengers: no pair, so both stay in exile.
    let mut t = main_phase();
    let gisela = t.battlefield(P0, angels[1]);
    let theirs = t.battlefield(P1, RATS[0]);
    cytoshape(&mut t, gisela, theirs);
    t.battlefield(P0, RATS[1]);
    to_combat(&mut t);
    assert!(
        t.in_exile(angels[1]) && t.in_exile(RATS[1]),
        "{}",
        t.dump_log()
    );
}

#[test]
fn a_meld_ability_means_its_own_object_whatever_its_name() {
    cr!("201.5b", "701.42a", "701.42c", "205.1a");
    ruling!(
        "Necrotic Ooze",
        "treat Necrotic Ooze's version of that ability as though it referenced Necrotic Ooze by name instead"
    );
    interp!("any-meld-pair-among-the-exiled-cards-melds");
    supported("Necrotic Ooze");
    supported("Urza, Lord Protector");
    let stones = "The Mightstone and Weakstone";
    // "{7}: If you both own and control Urza, Lord Protector and an artifact named The
    // Mightstone and Weakstone, exile them, then meld them into Urza, Planeswalker."
    let urzas_ability = |t: &mut TestGame, on: ObjectId| {
        t.lands(P0, "Wastes", 7);
        t.activate(P0, on, 0, &[]).expect("activate");
        t.resolve_all();
    };
    // Necrotic Ooze has the ability of the Urza in the graveyard, and it means the Ooze: the Ooze
    // is exiled with the artifact, and they can't be melded.
    let mut t = main_phase();
    t.graveyard(P0, "Urza, Lord Protector");
    let ooze = t.battlefield(P0, "Necrotic Ooze");
    t.battlefield(P0, stones);
    urzas_ability(&mut t, ooze);
    assert!(
        t.in_exile("Necrotic Ooze") && t.in_exile(stones),
        "{}",
        t.dump_log()
    );
    // The partner has to be an artifact: Song of the Dryads makes it a Forest land.
    let mut t = main_phase();
    let urza = t.battlefield(P0, "Urza, Lord Protector");
    let land = t.battlefield(P0, stones);
    let song = t.battlefield(P0, "Song of the Dryads");
    t.g.attach(song, obj(land));
    urzas_ability(&mut t, urza);
    assert!(
        t.on_battlefield(urza) && t.on_battlefield(land),
        "{}",
        t.dump_log()
    );
}

// --- A melded permanent that other cards merged with -------------------------------------------

#[test]
fn a_melded_permanent_others_merged_with_has_its_mana_value_and_mutations() {
    cr!("202.3c", "713.5c", "731.2", "731.2a", "702.140c", "702.140e");
    interp!("mana-value-of-a-merged-permanent-is-that-of-its-topmost-component");
    supported("Porcuparrot");
    supported("Feed the Swarm");
    // Cards mutated onto a Chittering Host in turn, on top of it or under it: how many times it
    // has mutated, and its mana value (Chittering Host's is that of its two cards, 2 and 5; the
    // others' is 4).
    let cases: [(&[(&str, bool)], i32, i32); 4] = [
        (&[("Porcuparrot", false)], 1, 7),
        (&[("Porcuparrot", false), ("Gemrazer", false)], 2, 7),
        (&[("Porcuparrot", false), ("Gemrazer", true)], 2, 4),
        (&[("Porcuparrot", true), ("Gemrazer", false)], 2, 4),
    ];
    for (mutations, times, mana_value) in cases {
        let mut t = main_phase();
        let host = melded(&mut t, P0, RATS, "Chittering Host");
        for (card, on_top) in mutations {
            t.g.players[0].mana_pool.add_type(ManaType::R, 3);
            mutate_with(&mut t, P0, card, host, *on_top);
        }
        // Porcuparrot: "{T}: This creature deals X damage to any target, where X is the number of
        // times this creature has mutated."
        t.activate(P0, host, 0, &[Entity::Player(P1)])
            .expect("activate");
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - times, "{mutations:?}");
        // "Destroy target creature or enchantment an opponent controls. You lose life equal to
        // that permanent's mana value."
        t.set_step(P1, Step::PrecombatMain);
        cast_resolve(&mut t, P1, "Feed the Swarm", &[obj(host)]);
        assert_eq!(t.graveyard_size(P0), 2 + mutations.len());
        assert_eq!(t.life(P1), 20 - times - mana_value, "{mutations:?}");
    }
}

#[test]
fn a_merged_permanent_topped_by_a_back_face_has_its_mana_value() {
    cr!("202.3a", "202.3b", "731.2a", "731.2i");
    interp!("mana-value-of-a-merged-permanent-is-that-of-its-topmost-component");
    supported("Feed the Swarm");
    // Ravager of the Fells, the back face of Huntmaster of the Fells ({2}{R}{G}), with a Dreamtail
    // Heron ({4}{U}) under it or on top.
    for on_top in [false, true] {
        let mut t = main_phase();
        let hunter = t.battlefield(P0, "Huntmaster of the Fells");
        assert!(dfc::transform(&mut t.g, hunter));
        t.settle();
        t.resolve_all();
        let life = t.life(P1);
        mutate_with(&mut t, P0, "Dreamtail Heron", hunter, on_top);
        let name = if on_top {
            "Dreamtail Heron"
        } else {
            "Ravager of the Fells"
        };
        assert_eq!(t.obj(hunter).chars.name, name);
        t.set_step(P1, Step::PrecombatMain);
        cast_resolve(&mut t, P1, "Feed the Swarm", &[obj(hunter)]);
        assert!(!t.on_battlefield(hunter));
        assert_eq!(t.life(P1), life - if on_top { 5 } else { 4 });
    }
}

#[test]
fn either_card_of_a_melded_component_may_be_the_commander() {
    cr!("903.3b", "903.3c", "903.9b", "903.9c", "731.3");
    // P0's commander is one of the two cards of the Chittering Host that Gemrazer mutates onto.
    // Returned to P0's hand, it is put into the command zone instead, and only that card.
    for commander in RATS {
        for on_top in [true, false] {
            let mut t = main_phase();
            t.g.config.variant = Variant::Commander;
            let cards = RATS.map(|c| t.exile(P0, c));
            let which = RATS
                .iter()
                .position(|c| *c == commander)
                .expect("one of them");
            t.g.obj_mut(cards[which]).is_commander = true;
            let [a, b] = cards;
            let host = merge::meld(&mut t.g, a, b, card("Chittering Host"), P0).expect("meld");
            t.settle();
            t.resolve_all();
            mutate_with(&mut t, P0, "Gemrazer", host, on_top);
            assert!(t.obj(host).is_commander);
            t.answer_yes(P0, true);
            cast_resolve(&mut t, P1, "Unsummon", &[obj(host)]);
            let case = format!("{commander}, on top: {on_top}: {}", t.dump_log());
            assert_eq!(t.g.command.len(), 1, "{case}");
            let there = t.obj(t.g.command[0]);
            assert!(
                there.is_commander && there.chars.name == commander,
                "{case}"
            );
            for c in RATS.into_iter().chain(["Gemrazer"]) {
                assert_eq!(t.in_hand(P0, c), c != commander, "{c}: {case}");
            }
        }
    }
}

// --- Merging with a copy ----------------------------------------------------------------------

/// Name, power and toughness of `o`, and which of flying and reach it has.
fn seen(t: &TestGame, o: ObjectId) -> (String, (i32, i32), [bool; 2]) {
    let c = t.obj(o);
    let has = [KeywordKind::Flying, KeywordKind::Reach].map(|k| c.has_keyword(k));
    (c.chars.name.to_string(), t.pt(o), has)
}

fn is(name: &str, pt: (i32, i32), flying_reach: [bool; 2]) -> (String, (i32, i32), [bool; 2]) {
    (name.to_string(), pt, flying_reach)
}

/// A permanent of P0 that is a copy of `copied`: a Clone, or a token.
fn a_copy(t: &mut TestGame, copied: ObjectId, token: bool) -> ObjectId {
    if token {
        cast_resolve(t, P0, "Cackling Counterpart", &[obj(copied)]);
    } else {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(copied)]);
        cast_resolve(t, P0, "Clone", &[]);
    }
    let copy = *t.g.battlefield.last().expect("the copy");
    assert_ne!(copy, copied);
    assert_eq!(t.obj(copy).chars.name, t.obj(copied).chars.name);
    copy
}

#[test]
fn a_creature_merges_with_what_a_copy_has_become() {
    cr!("731.2a", "613.2a", "613.7", "702.140e", "707.2");
    ruling!(
        "True Polymorph",
        "True Polymorph causes the first target permanent to copy the printed values of the second target permanent, including any copy and mutate effects that have been applied to it."
    );
    // Gemrazer (4/4, reach) mutates onto a permanent that is a copy of Wind Drake (2/2, flying).
    // The merging is a copiable effect as recent as the time they merged: on top, it is a
    // Gemrazer that flies; under it, a Wind Drake with Gemrazer's abilities.
    let merged_as = |on_top| match on_top {
        true => is("Gemrazer", (4, 4), [true, true]),
        false => is("Wind Drake", (2, 2), [true, true]),
    };
    for (on_top, token) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut t = main_phase();
        let drake = t.battlefield(P0, "Wind Drake");
        let copy = a_copy(&mut t, drake, token);
        mutate_with(&mut t, P0, "Gemrazer", copy, on_top);
        assert_eq!(seen(&t, copy), merged_as(on_top), "token: {token}");
        // A copy of it is a copy of all that.
        let giant = t.battlefield(P0, "Hill Giant");
        cast_resolve(&mut t, P0, "True Polymorph", &[obj(giant), obj(copy)]);
        assert_eq!(seen(&t, giant), merged_as(on_top), "token: {token}");
    }
    // The Bears are a copy of Wind Drake only until end of turn: Gemrazer merged with them.
    for on_top in [true, false] {
        let mut t = main_phase();
        let drake = t.battlefield(P0, "Wind Drake");
        let bears = t.battlefield(P0, "Grizzly Bears");
        cytoshape(&mut t, bears, drake);
        mutate_with(&mut t, P0, "Gemrazer", bears, on_top);
        assert_eq!(seen(&t, bears), merged_as(on_top));
        t.advance_to(P1, Step::Upkeep);
        let after = match on_top {
            true => is("Gemrazer", (4, 4), [false, true]),
            false => is("Grizzly Bears", (2, 2), [false, true]),
        };
        assert_eq!(seen(&t, bears), after);
        // The other way around: what became a copy after they merged is only that copy, until the
        // turn ends.
        t.set_step(P0, Step::PrecombatMain);
        cytoshape(&mut t, bears, drake);
        assert_eq!(seen(&t, bears), is("Wind Drake", (2, 2), [true, false]));
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(seen(&t, bears), after);
    }
}

#[test]
fn what_a_creature_became_as_it_entered_is_older_than_what_merged_with_it() {
    cr!("731.2a", "613.2a", "613.7", "702.140e", "707.8a", "707.9d");
    supported("Primal Clay");
    supported("Hour of Eternity");
    // Primal Clay: "As this creature enters, it becomes your choice of a 3/3 artifact creature, a
    // 2/2 artifact creature with flying, or ..." The second.
    for on_top in [true, false] {
        let mut t = main_phase();
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        let clay = cast_resolve(&mut t, P0, "Primal Clay", &[]);
        let clay = t.g.current(clay);
        mutate_with(&mut t, P0, "Gemrazer", clay, on_top);
        let expected = match on_top {
            true => is("Gemrazer", (4, 4), [true, true]),
            false => is("Primal Clay", (2, 2), [true, true]),
        };
        assert_eq!(seen(&t, clay), expected);
    }
    // Hour of Eternity: "... create a token that's a copy of that card, except it's a 4/4 black
    // Zombie." The token isn't as big as Katilda, Dawnhart Martyr's own ability makes her (the
    // number of permanents you control that are Spirits and/or enchantments), and neither is the
    // Gemrazer that merges with it.
    for on_top in [true, false] {
        let mut t = main_phase();
        let katilda = t.graveyard(P0, "Katilda, Dawnhart Martyr");
        t.g.players[0].mana_pool.add_type(ManaType::U, 5);
        let hour = t.hand(P0, "Hour of Eternity");
        t.cast(P0, hour).x(1).target(katilda).go();
        t.resolve_all();
        let token = *t.g.battlefield.last().expect("the token");
        assert_eq!(t.pt(token), (4, 4));
        mutate_with(&mut t, P0, "Gemrazer", token, on_top);
        let name = if on_top {
            "Gemrazer"
        } else {
            "Katilda, Dawnhart Martyr"
        };
        assert_eq!(seen(&t, token), is(name, (4, 4), [true, true]));
    }
}

#[test]
fn a_merged_permanent_with_a_copy_of_a_flip_card_flips() {
    cr!("731.2h", "731.2a", "710.2", "707.3", "110.5c");
    // Akki Lavarunner: "Haste. Whenever this creature deals damage to an opponent, flip it.", the
    // legendary Tok-Tok, Volcano Born: "Protection from red. ..."
    let sides = |t: &TestGame, o: ObjectId| {
        let has = |k| t.obj(o).has_keyword(k);
        (has(KeywordKind::Haste), has(KeywordKind::Protection))
    };
    let attacks = |t: &mut TestGame, o: ObjectId| {
        t.g.obj_mut(o).summoning_sick = false;
        t.attack(&[(o, Entity::Player(P1))], &[]);
        t.resolve_all();
        assert!(t.obj(o).flipped, "{}", t.dump_log());
    };
    // Gemrazer merged with a copy of the flip card: a token, and a Clone.
    for (on_top, token) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut t = main_phase();
        let akki = t.battlefield(P0, "Akki Lavarunner");
        let copy = a_copy(&mut t, akki, token);
        mutate_with(&mut t, P0, "Gemrazer", copy, on_top);
        assert_eq!(sides(&t, copy), (true, false));
        attacks(&mut t, copy);
        let case = format!("on top: {on_top}, token: {token}");
        assert_eq!(sides(&t, copy), (false, true), "{case}");
        let name = if on_top {
            "Gemrazer"
        } else {
            "Tok-Tok, Volcano Born"
        };
        assert_eq!(t.obj(copy).chars.name, name, "{case}");
        assert!(t.obj(copy).has_keyword(KeywordKind::Reach), "{case}");
    }
    // A merged permanent that becomes a copy of the flip card flips too, and stays flipped: it is
    // Gemrazer again from the next turn on, and Tok-Tok when it copies Akki Lavarunner once more.
    let mut t = main_phase();
    let akki = t.battlefield(P0, "Akki Lavarunner");
    let one = merged(&mut t, P0, "Grizzly Bears", true);
    cytoshape(&mut t, one, akki);
    attacks(&mut t, one);
    assert_eq!(t.obj(one).chars.name, "Tok-Tok, Volcano Born");
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.obj(one).chars.name, "Gemrazer");
    assert!(t.obj(one).flipped);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Breeding Pool", 3);
    let spell = t.hand(P0, "Cytoshape");
    t.answer_choose(P0, &[obj(akki)]);
    t.cast(P0, spell).target(one).go();
    t.resolve_all();
    assert_eq!(t.obj(one).chars.name, "Tok-Tok, Volcano Born");
}

#[test]
fn a_copy_of_a_flipped_permanent_keeps_what_the_flip_card_was_given() {
    cr!("707.3", "707.9b", "110.5b", "710.2", "731.2a", "731.2h");
    ruling!(
        "Vesuvan Doppelganger",
        "of that card but use the unflipped side. In the second case, if it ever meets the flip conditions of its new ability, it will flip and used the flipped side of what it is copying."
    );
    supported("Vesuvan Doppelganger");
    let upkeep = |t: &TestGame, o: ObjectId| {
        let abilities = t.obj(o).chars.abilities.iter();
        let texts = abilities.map(|a| a.text.as_str());
        let of_the_doppelganger = |a: &&str| a.starts_with("At the beginning of your upkeep");
        texts.filter(of_the_doppelganger).count()
    };
    let side = |t: &TestGame, o: ObjectId| {
        let has = [KeywordKind::Haste, KeywordKind::Protection].map(|k| t.obj(o).has_keyword(k));
        (t.obj(o).chars.name.to_string(), t.pt(o), has)
    };
    let normal = ("Akki Lavarunner".to_string(), (1, 1), [true, false]);
    let flipped = ("Tok-Tok, Volcano Born".to_string(), (2, 2), [false, true]);
    // A flipped Akki Lavarunner with a Gemrazer under it, or a flipped Vesuvan Doppelganger that
    // copied one: a Clone of it isn't flipped, so it's Akki Lavarunner, with the abilities of
    // Gemrazer or the Doppelganger's, until it flips.
    for merged_with in [true, false] {
        let mut t = main_phase();
        let akki = t.battlefield(P0, "Akki Lavarunner");
        let one = if merged_with {
            mutate_with(&mut t, P0, "Gemrazer", akki, false);
            akki
        } else {
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(akki)]);
            cast_resolve(&mut t, P0, "Vesuvan Doppelganger", &[]);
            *t.g.battlefield.last().expect("the Doppelganger")
        };
        let given = |t: &TestGame, o: ObjectId| match merged_with {
            true => usize::from(t.obj(o).has_keyword(KeywordKind::Reach)),
            false => upkeep(t, o),
        };
        assert_eq!((side(&t, one), given(&t, one)), (normal.clone(), 1));
        assert!(flip::flip(&mut t.g, one));
        t.g.recompute();
        assert_eq!((side(&t, one), given(&t, one)), (flipped.clone(), 1));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(one)]);
        cast_resolve(&mut t, P0, "Clone", &[]);
        let copy = *t.g.battlefield.last().expect("the Clone");
        let colors = t.obj(one).chars.colors;
        assert_eq!((side(&t, copy), given(&t, copy)), (normal.clone(), 1));
        assert_eq!(t.obj(copy).chars.colors, colors);
        // (The legend rule is another matter.)
        t.g.move_object(one, object::Zone::Exile, events::MoveCause::Effect, None);
        assert!(flip::flip(&mut t.g, copy));
        t.g.recompute();
        assert_eq!((side(&t, copy), given(&t, copy)), (flipped.clone(), 1));
        assert_eq!(t.obj(copy).chars.colors, colors);
    }
}

#[test]
fn a_token_turned_face_down_is_turned_face_up_again() {
    cr!("708.8", "708.2a", "110.5");
    ruling!(
        "Cyber Conversion",
        "If, for any reason, the face-down creature is turned face up, the effect making it a Cyberman ends."
    );
    supported("Cyber Conversion");
    supported("Skirk Alarmist");
    let mut t = main_phase();
    let soldier = soldier_token(&mut t, P0);
    cast_resolve(&mut t, P0, "Cyber Conversion", &[obj(soldier)]);
    assert!(t.obj(soldier).face_down);
    assert_eq!(t.pt(soldier), (2, 2));
    let alarmist = t.battlefield(P0, "Skirk Alarmist");
    t.activate(P0, alarmist, 0, &[obj(soldier)])
        .expect("activate");
    t.resolve_all();
    assert!(!t.obj(soldier).face_down);
    assert_eq!(
        (t.obj(soldier).chars.name.as_str(), t.pt(soldier)),
        ("Soldier", (1, 1))
    );
}

#[test]
fn a_copy_of_a_mutating_spell_with_an_exception_is_only_a_component() {
    cr!("702.140c", "702.140e", "702.140f", "731.2a", "731.2d", "707.10");
    ruling!(
        "Lithoform Engine",
        "If a permanent spell is copied, new targets can't be chosen for it, if it has any (perhaps because it's an Aura or a mutating creature spell)."
    );
    supported("Double Major");
    // Double Major: "Copy target creature spell you control, except it isn't legendary if the spell
    // is legendary." The copy of a Gemrazer mutating onto Wind Drake merges with it first.
    for on_top in [true, false] {
        let mut t = main_phase();
        let drake = t.battlefield(P0, "Wind Drake");
        t.g.players[0].mana_pool.add_type(ManaType::G, 3);
        let gemrazer = t.hand(P0, "Gemrazer");
        t.cast(P0, gemrazer)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(drake)
            .go();
        let spell = *t.g.stack.last().expect("the spell");
        cast(&mut t, P0, "Double Major", &[obj(spell)]);
        t.resolve();
        t.answer(
            P0,
            DecisionKind::Option,
            Answer::Index(usize::from(!on_top)),
        );
        t.resolve();
        assert_eq!(t.g.stack.iter().filter(|s| **s == spell).count(), 1);
        let expected = match on_top {
            true => is("Gemrazer", (4, 4), [true, true]),
            false => is("Wind Drake", (2, 2), [true, true]),
        };
        assert_eq!(seen(&t, drake), expected, "{}", t.dump_log());
        assert_eq!(t.obj(drake).is_token(), on_top);
        // Then the original, under it.
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        t.resolve_all();
        assert_eq!(seen(&t, drake), expected, "{}", t.dump_log());
        assert_eq!(merge::physical_components(&t.g, drake).len(), 3);
    }
}
