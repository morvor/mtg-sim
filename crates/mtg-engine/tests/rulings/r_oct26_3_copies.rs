//! Rulings item rulings-oct26-3 — tokens that are copies: Mirror Universe Intrusion,
//! Replicator, Tasha Yar, Out of Time and Troubling Tribbles.

use crate::r_oct26_1_common::{e, named, plus1};
use crate::r_oct26_3_common::*;
use crate::r_p020_common::entered_as_riftwatcher;
use crate::r_p021_common::{assert_printed, dressed_giant, red};
use crate::r_p023_common::{assert_wolf, dressed_wolf, wolf_token};
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s04_common::{add_mana, next_upkeep, top_of_stack};
use crate::r_s05_common::enter;
use crate::r_s06_common::{attach_new, attached_to, has_kw};
use crate::r_s08_common::is_tapped;
use crate::r_s10_common::attacking;
use crate::r_s17_common::{become_copy, token_copy};
use crate::r_s25_common::{
    abilities_from, cast_new, lands_for_cost, legendary, name_now, targets_of,
};
use crate::r_s26_common::{dress_up, fresh, modify_until_eot, new_tokens};
use crate::r_s27_common::{prodigy_copy_has_x_0, prodigy_x3};
use crate::r_s29_common::put_counters;
use mtg_engine::ability::Modification;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// ---------------------------------------------------------------------------------------
// Mirror Universe Intrusion
// ---------------------------------------------------------------------------------------

#[test]
fn mirror_universe_intrusion_copies_whats_printed_with_menace() {
    cr!("707.2", "707.9a", "702.33d");
    ruling!(
        "Mirror Universe Intrusion",
        "Each token created by Mirror Universe Intrusion copies exactly what was printed on the original creature and nothing else, with the listed exception (unless that creature is copying something else or is a token; see below). It doesn't copy whether that creature is tapped or untapped, whether it has any counters on it or Auras and Equipment attached to it, or any non-copy effects that have changed its power, toughness, types, color, and so on."
    );
    supported("Mirror Universe Intrusion");
    for kicked in [false, true] {
        let mut t = TestGame::new(2);
        // P1's creatures, tapped, equipped, with counters, +3/+3 and green-blue.
        let giant = dressed_giant(&mut t, P1);
        t.g.tap(giant);
        let angel = t.battlefield(P1, "Serra Angel");
        dress_up(&mut t, angel);
        attach_new(&mut t, P1, "Unholy Strength", e(angel));
        t.battlefield(P0, "Craw Wurm");
        lands_for_cost(&mut t, P0, "Mirror Universe Intrusion");
        if kicked {
            t.lands(P0, "Island", 5);
            t.lands(P0, "Swamp", 1);
        }
        let card = t.hand(P0, "Mirror Universe Intrusion");
        // Kicked, it targets an opponent, not a creature.
        let target = if kicked { FOE } else { e(giant) };
        t.cast(P0, card).kicked(kicked).target(target).go();
        assert_eq!(targets_of(&t, top_of_stack(&t)), vec![target]);
        t.resolve_all();
        let made = tokens(&t, P0);
        assert_eq!(made.len(), if kicked { 2 } else { 1 });
        for token in made {
            let (colors, pt) = match name_now(&t, token).as_str() {
                "Hill Giant" => (red(), (3, 3)),
                _ => (ColorSet::single(Color::White), (4, 4)),
            };
            let name = name_now(&t, token);
            assert_printed(&t, token, &name, colors, Some(pt), true);
            assert!(has_kw(&t, token, KeywordKind::Menace), "{name}");
            // "except it has menace": the angel's own keywords are still there.
            assert_eq!(
                has_kw(&t, token, KeywordKind::Flying) && has_kw(&t, token, KeywordKind::Vigilance),
                name == "Serra Angel"
            );
        }
        assert_eq!(named(&t, P0, "Hill Giant").len(), 1);
        assert_eq!(named(&t, P0, "Serra Angel").len(), usize::from(kicked));
        // Menace is part of what a copy of the token copies (CR 707.9a).
        let token = named(&t, P0, "Hill Giant")[0];
        let copy = token_copy(&mut t, P0, token)[0];
        assert!(has_kw(&t, copy, KeywordKind::Menace));
    }
}

#[test]
fn mirror_universe_intrusion_copies_a_token_and_a_copy() {
    cr!("111.3", "707.2", "707.3", "707.9a");
    ruling!(
        "Mirror Universe Intrusion",
        "If a copied creature is a token, the token that's created copies the original characteristics of that token as stated by the effect that created that token, with the listed exception."
    );
    ruling!(
        "Mirror Universe Intrusion",
        "If a copied creature is copying something else, then the token enters as whatever that creature copied, with the listed exception."
    );
    for kicked in [false, true] {
        for of_token in [false, true] {
            if kicked && of_token {
                continue;
            }
            // P1's Wolf token and their Grizzly Bears that copy P0's Serra Angel, both
            // changed in the ways a copy doesn't copy.
            let mut t = TestGame::new(2);
            let angel = t.battlefield(P0, "Serra Angel");
            let bears = t.battlefield(P1, "Grizzly Bears");
            become_copy(&mut t, bears, angel);
            dress_up(&mut t, bears);
            let wolf = dressed_wolf(&mut t, P1);
            lands_for_cost(&mut t, P0, "Mirror Universe Intrusion");
            if kicked {
                t.lands(P0, "Island", 5);
                t.lands(P0, "Swamp", 1);
            }
            let card = t.hand(P0, "Mirror Universe Intrusion");
            let target = match (kicked, of_token) {
                (true, _) => FOE,
                (_, true) => e(wolf),
                _ => e(bears),
            };
            t.cast(P0, card).kicked(kicked).target(target).go();
            t.resolve_all();
            let (wolves, angels) = (named(&t, P0, "Wolf"), tokens(&t, P0));
            let angels: Vec<ObjectId> = (angels.into_iter())
                .filter(|i| !wolves.contains(i))
                .collect();
            assert_eq!(wolves.len(), usize::from(kicked || of_token));
            assert_eq!(angels.len(), usize::from(kicked || !of_token));
            for w in wolves {
                assert_wolf(&t, w, true, true);
                assert!(fresh(&t, w) && has_kw(&t, w, KeywordKind::Menace));
            }
            for a in angels {
                let white = ColorSet::single(Color::White);
                assert_printed(&t, a, "Serra Angel", white, Some((4, 4)), true);
                for k in [
                    KeywordKind::Flying,
                    KeywordKind::Vigilance,
                    KeywordKind::Menace,
                ] {
                    assert!(has_kw(&t, a, k), "{k:?}");
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Replicator: "Create a tapped token that's a copy of target token you control."
// ---------------------------------------------------------------------------------------

/// P0's Replicator copies the token `of`, and what triggers resolves. Returns the new token.
fn replicate(t: &mut TestGame, of: ObjectId) -> ObjectId {
    supported("Replicator");
    let replicator = t.battlefield(P0, "Replicator");
    add_mana(t, P0, ManaType::C, 2);
    let before = t.g.battlefield.clone();
    t.activate(P0, replicator, 0, &[e(of)]).unwrap();
    t.resolve_all();
    let made = new_tokens(t, P0, &before);
    assert_eq!(made.len(), 1);
    assert!(is_tapped(t, made[0]));
    made[0]
}

#[test]
fn replicator_copies_what_the_token_copies() {
    cr!("707.2", "707.3", "107.3m", "202.3");
    ruling!(
        "Replicator",
        "If the original token is copying something else, then the new token enters as whatever that token copied. If it's copying something with {X} in its mana cost, X is 0."
    );
    // A token created as a copy of a card.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let token = token_copy(&mut t, P0, giant)[0];
    let copy = replicate(&mut t, token);
    assert_printed(&t, copy, "Hill Giant", red(), Some((3, 3)), false);
    // An exception to a copy is copied as well: Mirror Universe Intrusion's Hill Giant with
    // menace.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    cast_new(&mut t, P0, "Mirror Universe Intrusion", &[e(giant)]);
    t.resolve_all();
    let token = tokens(&t, P0)[0];
    let copy = replicate(&mut t, token);
    assert_printed(&t, copy, "Hill Giant", red(), Some((3, 3)), false);
    assert!(has_kw(&t, copy, KeywordKind::Menace));
    // A Wolf token that has become a copy of a card, until end of turn (Cytoshape).
    let mut t = TestGame::new(2);
    let wolf = wolf_token(&mut t, P0);
    let angel = t.battlefield(P1, "Serra Angel");
    t.answer_targets(P0, &[e(wolf)]);
    t.answer_choose(P0, &[e(angel)]);
    cast_new(&mut t, P0, "Cytoshape", &[]);
    t.resolve_all();
    assert_eq!(name_now(&t, wolf), "Serra Angel");
    let copy = replicate(&mut t, wolf);
    t.advance_to(P1, Step::Upkeep);
    assert_wolf(&t, wolf, true, true);
    let white = ColorSet::single(Color::White);
    assert_printed(&t, copy, "Serra Angel", white, Some((4, 4)), false);
    // A copy of Ingenious Prodigy ({X}{U}, "enters with X +1/+1 counters on it"), whatever
    // counters the token has.
    let mut t = TestGame::new(2);
    let prodigy = prodigy_x3(&mut t, P0);
    let token = token_copy(&mut t, P0, prodigy)[0];
    put_counters(&mut t, token, counters::PLUS1, 3);
    let copy = replicate(&mut t, token);
    prodigy_copy_has_x_0(&t, copy);
    // Even a token that a copy of the spell became (CR 707.10f), for which X is 3.
    let mut t = TestGame::new(2);
    supported("Double Major");
    t.lands(P0, "Island", 1);
    t.lands(P0, "Wastes", 3);
    let card = t.hand(P0, "Ingenious Prodigy");
    let spell = t.cast(P0, card).x(3).go();
    cast_new(&mut t, P0, "Double Major", &[e(spell)]);
    t.resolve_all();
    let token = tokens(&t, P0)[0];
    assert_eq!(plus1(&t, token), 3);
    let copy = replicate(&mut t, token);
    prodigy_copy_has_x_0(&t, copy);
}

#[test]
fn replicators_token_has_and_uses_the_enters_abilities() {
    cr!("707.5", "603.6a", "614.1c", "614.12a");
    ruling!(
        "Replicator",
        "If the target token had any \"When [this token] enters\" abilities, the new token also has those abilities, and they'll trigger when it's created. Similarly, any \"As [this token] enters\" or \"[This token] enters with\" abilities that the token has copied will also work."
    );
    // Aven Riftwatcher: vanishing 3 (enters with three time counters) and "When this
    // creature enters or leaves the battlefield, you gain 2 life."
    let mut t = TestGame::new(2);
    let bird = t.battlefield(P1, "Aven Riftwatcher");
    let token = token_copy(&mut t, P0, bird)[0];
    t.resolve_all();
    let life = t.life(P0);
    let copy = replicate(&mut t, token);
    entered_as_riftwatcher(&t, copy);
    assert_eq!(t.life(P0), life + 2);
    // Adaptive Automaton: "As this creature enters, choose a creature type."
    supported("Adaptive Automaton");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let automaton = t.battlefield(P1, "Adaptive Automaton");
    crate::r_s24_common::choose_creature_type(&mut t, P0, "Goblin");
    let token = token_copy(&mut t, P0, automaton)[0];
    assert_eq!(t.pt(bears), (2, 2));
    crate::r_s24_common::choose_creature_type(&mut t, P0, "Bear");
    let copy = replicate(&mut t, token);
    assert_eq!(t.pt(bears), (3, 3));
    assert!(t.obj(copy).chars.has_subtype("Bear") && !t.obj(copy).chars.has_subtype("Goblin"));
    assert!(t.obj(token).chars.has_subtype("Goblin") && !t.obj(token).chars.has_subtype("Bear"));
}

#[test]
fn replicator_copies_the_tokens_original_characteristics() {
    cr!("707.2", "111.3");
    ruling!(
        "Replicator",
        "The token copies the original characteristics of the target token as stated by the effect that created it (unless that token is copying something else; see below). It doesn't copy whether that token is tapped or untapped, whether it has any counters on it, or any Auras or Equipment attached to it, or any non-copy effects that have changed its types, color, power and toughness, and so on. Notably, the token you create won't be attacking, even if the original token is."
    );
    let mut t = TestGame::new(2);
    let wolf = dressed_wolf(&mut t, P0);
    attach_new(&mut t, P0, "Unholy Strength", e(wolf));
    attach_new(&mut t, P0, "Bonesplitter", e(wolf));
    crate::r_p023_common::unsick(&mut t, wolf);
    attack_with(&mut t, &[(wolf, FOE)]);
    assert!(attacking(&t, wolf));
    let copy = replicate(&mut t, wolf);
    assert_wolf(&t, copy, true, true);
    let green = ColorSet::single(Color::Green);
    assert_printed(&t, copy, "Wolf", green, Some((2, 2)), false);
    assert!(attacking(&t, wolf) && !attacking(&t, copy));
    // An untapped original: the new one is tapped all the same.
    let mut t = TestGame::new(2);
    let wolf = wolf_token(&mut t, P0);
    assert!(!is_tapped(&t, wolf));
    replicate(&mut t, wolf);
    // A nontoken permanent, or another player's token, isn't a legal target.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = wolf_token(&mut t, P1);
    let replicator = t.battlefield(P0, "Replicator");
    add_mana(&mut t, P0, ManaType::C, 2);
    for target in [bears, theirs] {
        assert!(t.activate(P0, replicator, 0, &[e(target)]).is_err());
        t.clear_answers();
    }
}

// ---------------------------------------------------------------------------------------
// Tasha Yar, Out of Time
// ---------------------------------------------------------------------------------------

#[test]
fn tasha_yars_token_copies_the_printed_card() {
    cr!("707.2", "400.7", "400.7j");
    ruling!(
        "Tasha Yar, Out of Time",
        "The token created by Tasha Yar's last ability copies exactly what is printed on the original card and nothing else. It doesn't copy information about the object that card was before it was put into that graveyard or before it was exiled."
    );
    let tasha = "Tasha Yar, Out of Time";
    supported(tasha);
    supported("Maskwood Nexus");
    supported("Painter's Servant");
    // How Tasha Yar was before she died: as she came; with counters, +3/+3 and green-blue;
    // as a copy of Serra Angel. And the card in the graveyard, which Maskwood Nexus
    // ("creature cards you own that aren't on the battlefield") and Painter's Servant change.
    for (before, changed_card) in [(0, false), (1, false), (2, false), (0, true)] {
        let mut t = TestGame::new(2);
        let card = t.battlefield(P0, tasha);
        match before {
            1 => {
                dress_up(&mut t, card);
                attach_new(&mut t, P0, "Unholy Strength", e(card));
            }
            2 => {
                let angel = t.battlefield(P1, "Serra Angel");
                become_copy(&mut t, card, angel);
                assert_eq!(name_now(&t, card), "Serra Angel");
            }
            _ => {}
        }
        dies(&mut t, card);
        t.resolve_all();
        let card = t.g.current(card);
        assert_eq!(t.zone(card), Zone::Graveyard(P0));
        let changers: Vec<ObjectId> = if changed_card {
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            let servant = t.enter(P0, "Painter's Servant");
            vec![servant, t.battlefield(P0, "Maskwood Nexus")]
        } else {
            vec![]
        };
        t.g.recompute();
        assert_eq!(t.obj(card).chars.has_subtype("Bear"), changed_card);
        assert_eq!(t.obj(card).chars.colors != red(), changed_card);
        add_mana(&mut t, P0, ManaType::R, 3);
        t.activate(P0, card, 0, &[]).unwrap();
        assert_eq!(t.zone(card), Zone::Exile);
        for c in changers {
            dies(&mut t, c);
        }
        t.resolve_all();
        let made = tokens(&t, P0);
        assert_eq!(made.len(), 1);
        let token = made[0];
        assert_printed(&t, token, tasha, red(), Some((2, 1)), true);
        assert!(legendary(&t, token) && has_kw(&t, token, KeywordKind::Haste));
        let types: Vec<&str> = t
            .obj(token)
            .chars
            .subtypes
            .iter()
            .map(|s| s.as_str())
            .collect();
        assert_eq!(types, ["Human", "Officer"]);
        // "Sacrifice it at the beginning of the next end step."
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(!t.on_battlefield(token));
    }
}

// ---------------------------------------------------------------------------------------
// Troubling Tribbles: "At the beginning of your upkeep, create a token that's a copy of this
// creature."
// ---------------------------------------------------------------------------------------

const TRIBBLES: &str = "Troubling Tribbles";

/// P0's Troubling Tribbles with its ability on the stack, in P0's upkeep.
fn tribbles_in_upkeep() -> (TestGame, ObjectId) {
    supported(TRIBBLES);
    let mut t = TestGame::new(2);
    let tribbles = t.battlefield(P0, TRIBBLES);
    next_upkeep(&mut t, P0);
    assert_eq!(abilities_from(&t, tribbles).len(), 1);
    (t, tribbles)
}

#[test]
fn tribbles_that_left_are_copied_as_they_last_were() {
    cr!("608.2h", "707.2");
    ruling!(
        "Troubling Tribbles",
        "If Troubling Tribbles leaves the battlefield before its last ability resolves, the token will still enter as a copy of Troubling Tribbles, using its copiable values from when it was last on the battlefield."
    );
    for zone in [0, 1, 2] {
        let (mut t, tribbles) = tribbles_in_upkeep();
        put_counters(&mut t, tribbles, counters::PLUS1, 2);
        match zone {
            0 => dies(&mut t, tribbles),
            1 => {
                cast_new(&mut t, P1, "Unsummon", &[e(tribbles)]);
                t.resolve();
            }
            _ => {
                // It was a copy of Hill Giant as it left: that's what was copiable then.
                let giant = t.battlefield(P1, "Hill Giant");
                become_copy(&mut t, tribbles, giant);
                dies(&mut t, tribbles);
                // The card in the graveyard is Troubling Tribbles again.
                assert_eq!(name_now(&t, tribbles), TRIBBLES);
            }
        }
        assert!(!t.on_battlefield(tribbles));
        t.resolve_all();
        let made = tokens(&t, P0);
        assert_eq!(made.len(), 1);
        if zone == 2 {
            assert_printed(&t, made[0], "Hill Giant", red(), Some((3, 3)), true);
        } else {
            let white = ColorSet::single(Color::White);
            assert_printed(&t, made[0], TRIBBLES, white, Some((0, 1)), true);
        }
    }
    // A token that ceased to exist is looked up the same way.
    let (mut t, tribbles) = tribbles_in_upkeep();
    t.resolve_all();
    let token = tokens(&t, P0)[0];
    dies(&mut t, tribbles);
    next_upkeep(&mut t, P0);
    assert_eq!(abilities_from(&t, token).len(), 1);
    dies(&mut t, token);
    assert!(tokens(&t, P0).is_empty());
    t.resolve_all();
    assert_eq!(named(&t, P0, TRIBBLES).len(), 1);
}

#[test]
fn tribbles_that_became_a_copy_are_copied_as_that() {
    cr!("707.2", "707.2b", "707.3", "113.7a");
    ruling!(
        "Troubling Tribbles",
        "In the unusual case where Troubling Tribbles becomes a copy of something else while its last ability is on the stack but before it resolves, the token will enter as a copy of whatever Troubling Tribbles is copying."
    );
    let (mut t, tribbles) = tribbles_in_upkeep();
    let giant = t.battlefield(P1, "Hill Giant");
    dress_up(&mut t, giant);
    // "Choose a nonlegendary creature on the battlefield. Target creature becomes a copy of
    // that creature until end of turn."
    t.answer_targets(P1, &[e(tribbles)]);
    t.answer_choose(P1, &[e(giant)]);
    cast_new(&mut t, P1, "Cytoshape", &[]);
    t.resolve();
    assert_eq!(name_now(&t, tribbles), "Hill Giant");
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_printed(&t, made[0], "Hill Giant", red(), Some((3, 3)), true);
    // Tribbles again next turn; the token stays a Hill Giant.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(name_now(&t, tribbles), TRIBBLES);
    assert_eq!(name_now(&t, made[0]), "Hill Giant");
}

#[test]
fn tribbles_turned_face_down_are_copied_as_a_face_down_creature() {
    cr!("707.2", "708.2", "708.2a");
    // Ixidron enters with the ability on the stack: "turn all other nontoken creatures face
    // down". The copiable values are then a 2/2 creature's without a name or abilities.
    let (mut t, tribbles) = tribbles_in_upkeep();
    enter(&mut t, P1, "Ixidron");
    assert_eq!(t.pt(tribbles), (2, 2));
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_printed(&t, made[0], "", ColorSet::NONE, Some((2, 2)), true);
    assert!(t.obj(made[0]).chars.abilities.is_empty());
}

#[test]
fn tribbles_tokens_make_more_tribbles() {
    cr!("707.2", "707.2a");
    ruling!(
        "Troubling Tribbles",
        "The token copy is born pregnant . . . that is, it will have Troubling Tribbles's abilities, including the ability that creates token copies of itself."
    );
    let (mut t, tribbles) = tribbles_in_upkeep();
    t.resolve_all();
    for n in [2, 4, 8] {
        let all = named(&t, P0, TRIBBLES);
        assert_eq!(all.len(), n);
        // Each has the ability: twice as many a turn later.
        next_upkeep(&mut t, P0);
        assert_eq!(t.stack_len(), n);
        for id in &all {
            assert_eq!(abilities_from(&t, *id).len(), 1);
        }
        t.resolve_all();
    }
    // "This creature can't block": the tokens neither.
    let token = tokens(&t, P0)[0];
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    attack_with(&mut t, &[(bears, YOU)]);
    for id in [tribbles, token] {
        assert!(!crate::r_s21_common::legal_blocks(
            &mut t,
            P0,
            &[(id, bears)]
        ));
    }
}

#[test]
fn tribbles_tokens_copy_only_whats_printed() {
    cr!("707.2");
    ruling!(
        "Troubling Tribbles",
        "The tokens don't copy whether Troubling Tribbles is tapped or untapped, whether it has any counters on it or Auras attached to it, or any non-copy effects that have changed its types, color, and so on."
    );
    let (mut t, tribbles) = tribbles_in_upkeep();
    // Tapped, with two +1/+1 counters, +3/+3, green-blue, an artifact, and enchanted.
    dress_up(&mut t, tribbles);
    modify_until_eot(
        &mut t,
        tribbles,
        vec![Modification::AddTypes(vec![CardType::Artifact])],
    );
    let aura = attach_new(&mut t, P0, "Unholy Strength", e(tribbles));
    assert!(is_tapped(&t, tribbles) && t.obj(tribbles).is(CardType::Artifact));
    assert_eq!(t.pt(tribbles), (7, 7));
    t.resolve_all();
    let token = tokens(&t, P0)[0];
    let white = ColorSet::single(Color::White);
    assert_printed(&t, token, TRIBBLES, white, Some((0, 1)), true);
    assert!(fresh(&t, token) && !t.obj(token).is(CardType::Artifact));
    assert_eq!(attached_to(&t, aura), Some(e(tribbles)));
}
