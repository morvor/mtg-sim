//! Permanents that transform or enter transformed, and Urza's Saga under Blood Moon: what Wizards'
//! rules team answered on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p023_common::clone_of;
use crate::r_p108_common::obj;
use crate::r_s01_common::{supported, tokens, triggers_on_stack};
use crate::r_s02_common::destroy;
use crate::r_s04_common::next_upkeep;
use crate::r_s06_common::activate_containing;
use crate::r_s25_common::{cast_new, name_now};
use crate::wizards_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, FaceState, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::LORE;
use mtg_engine::types::*;
use mtg_engine::*;

const SEPHIROTH: &str = "Sephiroth, Fabled SOLDIER // Sephiroth, One-Winged Angel";

fn emblems(t: &TestGame, p: PlayerId) -> usize {
    let command = t.g.command.iter().map(|id| t.obj(*id));
    command
        .filter(|o| o.kind == ObjKind::Emblem && o.controller == p)
        .count()
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3loym7n5g6k24 (Matt Tabak, May 12, 2025):
/// Sephiroth became a copy of Jace, Vryn's Prodigy, whose ability exiles him and returns him to the
/// battlefield transformed. Sephiroth, One-Winged Angel enters, rather than transforming ("Super
/// Nova — As this creature transforms into Sephiroth, One-Winged Angel, you get an emblem ..."), so
/// there is no emblem.
#[test]
fn sephiroth_returned_transformed_by_jaces_ability_gives_no_emblem() {
    cr!("701.27i", "712.11a", "400.7");
    supported(SEPHIROTH);
    let jace = "Jace, Vryn's Prodigy // Jace, Telepath Unbound";
    supported(jace);
    let mut t = game_of(2);
    let sephiroth = t.battlefield(P0, SEPHIROTH);
    let jace = t.battlefield(P1, jace);
    for _ in 0..5 {
        t.graveyard(P0, "Island");
    }
    islands_on_top(&mut t, P0, 3);
    // "Target creature you control gains hexproof until end of turn. Untap that creature. Until end
    // of turn, it becomes a copy of up to one other target creature."
    supported("Fleeting Reflection");
    cast_new(
        &mut t,
        P0,
        "Fleeting Reflection",
        &[obj(sephiroth), obj(jace)],
    );
    t.resolve_all();
    assert_eq!(name_now(&t, sephiroth), "Jace, Vryn's Prodigy");
    activate_containing(&mut t, P0, sephiroth, "exile ~").unwrap();
    t.resolve_all();
    let back = t.g.current(sephiroth);
    assert_ne!(back, sephiroth);
    assert!(t.on_battlefield(back), "{}", t.dump_log());
    assert_eq!(t.obj(back).face, FaceState::Back);
    assert_eq!(name_now(&t, back), "Sephiroth, One-Winged Angel");
    assert_eq!(emblems(&t, P0), 0);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqi3p4lmis2h (Matt Tabak, May 31, 2025): as
/// Sephiroth transforms ("... If this is the fourth time this ability has resolved this turn,
/// transform Sephiroth.") the emblem comes from a replacement effect, so nothing is put on the
/// stack to respond to or copy.
#[test]
fn sephiroths_emblem_doesnt_use_the_stack() {
    cr!("701.27i");
    supported(SEPHIROTH);
    let mut t = game_of(2);
    let sephiroth = t.battlefield(P0, SEPHIROTH);
    let others: Vec<ObjectId> = (0..4).map(|_| t.battlefield(P1, "Memnite")).collect();
    for (i, other) in others.into_iter().enumerate() {
        t.answer_targets(P0, &[pl(P1)]);
        destroy(&mut t, other);
        assert_eq!(t.stack_len(), 1);
        assert_eq!(emblems(&t, P0), 0);
        t.g.resolve_top();
        // Before anything else can be done:
        assert_eq!(emblems(&t, P0), usize::from(i == 3), "{i}");
        t.settle();
        assert_eq!(t.stack_len(), 0);
    }
    assert_eq!(name_now(&t, sephiroth), "Sephiroth, One-Winged Angel");
    // The emblem is there, though Sephiroth goes at once.
    destroy(&mut t, sephiroth);
    assert_eq!(t.stack_len(), 1, "the emblem's ability");
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqfuopcbo22o and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqfuxs6lus2o (Matt Tabak, May 30, 2025): once
/// its chapters I and II have resolved, Urza's Saga under Blood Moon stays as an enchantment land
/// with the types Saga and Mountain, the abilities it gave itself and "{T}: Add {R}."
#[test]
fn urzas_saga_keeps_both_abilities_it_gave_itself_under_blood_moon() {
    cr!("305.7", "613.1f", "715.3c", "704.5s");
    supported("Urza's Saga");
    supported("Blood Moon");
    for moon in [true, false] {
        let mut t = game_of(2);
        t.set_step(P0, Step::PrecombatMain);
        let saga = t.enter(P0, "Urza's Saga");
        t.resolve_all();
        next_upkeep(&mut t, P0);
        t.advance_to(P0, Step::PrecombatMain);
        t.resolve_all();
        assert_eq!(t.counters(saga, LORE), 2);
        if moon {
            t.battlefield(P1, "Blood Moon");
            t.settle();
        }
        // In the next turns it gets no lore counter and isn't sacrificed.
        for _ in 0..2 {
            next_upkeep(&mut t, P0);
            t.advance_to(P0, Step::PrecombatMain);
            t.resolve_all();
        }
        assert_eq!(t.on_battlefield(saga), moon);
        if !moon {
            continue;
        }
        assert_eq!(t.counters(saga, LORE), 2);
        for ty in [CardType::Enchantment, CardType::Land] {
            assert!(t.obj_now(saga).is(ty));
        }
        assert!(is_a(&mut t, saga, "Saga") && is_a(&mut t, saga, "Mountain"));
        assert!(!is_a(&mut t, saga, "Urza's"));
        assert!(has_activated(&mut t, saga, "Add {R}"));
        assert!(has_activated(&mut t, saga, "Add {C}"));
        // "{2}, {T}: Create a 0/0 colorless Construct artifact creature token with 'This token
        // gets +1/+1 for each artifact you control.'"
        rich(&mut t, P0);
        activate_containing(&mut t, P0, saga, "Construct").unwrap();
        t.resolve_all();
        let construct = tokens(&t, P0);
        assert_eq!(construct.len(), 1);
        assert_eq!(t.pt(construct[0]), (1, 1));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3mbzc3brscc2q (Matt Tabak, Jan 9, 2026): with
/// the ability of Ashling, Rekindled on the stack ("At the beginning of your first main phase, you
/// may pay {U}. If you do, transform Ashling."), Fleeting Reflection makes her a copy of Avatar Aang
/// until end of turn. She transforms, so Ashling, Rimebound is up, but she still is a copy of Avatar
/// Aang (not of Aang, Master of Elements) until the turn ends.
#[test]
fn ashling_copying_avatar_aang_transforms_and_is_still_avatar_aang_that_turn() {
    cr!("701.27a", "701.27c", "707.2", "707.8", "704.5j");
    let (ashling, aang) = (
        "Ashling, Rekindled // Ashling, Rimebound",
        "Avatar Aang // Aang, Master of Elements",
    );
    for name in [ashling, aang, "Fleeting Reflection"] {
        supported(name);
    }
    for pays in [true, false] {
        let mut t = TestGame::new(2);
        let ashling = t.battlefield(P0, ashling);
        let aang = t.battlefield(P0, aang);
        t.set_step(P0, Step::Draw);
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        assert_eq!(t.stack_len(), 1, "Ashling's ability");
        rich(&mut t, P0);
        // The legend rule: Ashling stays.
        t.answer_choose(P0, &[obj(ashling)]);
        cast_new(
            &mut t,
            P0,
            "Fleeting Reflection",
            &[obj(ashling), obj(aang)],
        );
        t.resolve();
        assert_eq!(name_now(&t, ashling), "Avatar Aang");
        assert!(t.on_battlefield(ashling) && t.zone(aang) == Zone::Graveyard(P0));
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P0, pays);
        t.resolve_all();
        let face = if pays {
            FaceState::Back
        } else {
            FaceState::Front
        };
        assert_eq!(t.obj_now(ashling).face, face, "{}", t.dump_log());
        assert_eq!(name_now(&t, ashling), "Avatar Aang");
        assert_eq!(t.pt(ashling), (4, 4));
        // Next turn.
        t.advance_to(P1, Step::Upkeep);
        t.recompute();
        let after = if pays {
            "Ashling, Rimebound"
        } else {
            "Ashling, Rekindled"
        };
        assert_eq!(name_now(&t, ashling), after);
        assert_eq!(t.pt(ashling), (1, 3));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lz2znwtgtc2p and replies (Matt Tabak, Sep 17,
/// 2025): entering transformed "should" just mean entering with the back face up; a card cast for its
/// disturb cost does. Corruption of Towashi: "Whenever a permanent you control transforms or a
/// permanent you control enters transformed, you may draw a card. Do this only once each turn." So
/// does a token that's a copy of a permanent with its back face up (707.8a), but not a Clone of it,
/// which isn't double-faced, nor an opponent's permanent.
#[test]
fn what_enters_with_its_back_face_up_enters_transformed() {
    cr!("701.27h", "702.146b", "707.8a", "712.10");
    interp!("mdfc-back-face-up-enters-transformed");
    for name in [
        "Corruption of Towashi",
        "Baithook Angler",
        "Cackling Counterpart",
        "Clone",
    ] {
        supported(name);
    }
    let eddie = "Eddie Brock // Venom, Lethal Protector";
    let towashi = || {
        let mut t = game_of(2);
        t.battlefield(P0, "Corruption of Towashi");
        rich(&mut t, P0);
        t
    };
    let draws = |t: &TestGame| triggers_on_stack(t, "enters transformed");
    // Disturb.
    let mut t = towashi();
    let card = t.graveyard(P0, "Baithook Angler // Hook-Haunt Drifter");
    let disturb = CastMethod::Keyword(KeywordKind::Disturb);
    t.cast(P0, card).method(disturb).go();
    t.resolve();
    assert_eq!(name_now(&t, card), "Hook-Haunt Drifter");
    assert_eq!(draws(&t), 1);
    // A modal double-faced card cast as its back face, then a token and a Clone that copy it. (P0
    // doesn't draw, so the ability can trigger again.)
    let mut t = towashi();
    let card = t.hand(P0, eddie);
    t.cast(P0, card).method(CastMethod::Half(1)).go();
    t.resolve();
    assert_eq!(name_now(&t, card), "Venom, Lethal Protector");
    assert_eq!(draws(&t), 1);
    t.answer_yes(P0, false);
    t.resolve_all();
    let venom = t.g.current(card);
    // (For the legend rule.)
    t.battlefield(P0, "Mirror Gallery");
    cast_new(&mut t, P0, "Cackling Counterpart", &[obj(venom)]);
    t.resolve();
    let token = tokens(&t, P0)[0];
    assert_eq!(name_now(&t, token), "Venom, Lethal Protector");
    assert_eq!(t.obj(token).face, FaceState::Back);
    assert_eq!(draws(&t), 1);
    t.answer_yes(P0, false);
    t.resolve_all();
    let clone = clone_of(&mut t, P0, venom);
    assert_eq!(name_now(&t, clone), "Venom, Lethal Protector");
    assert_eq!(draws(&t), 0);
    // An opponent's.
    let mut t = towashi();
    t.set_step(P1, Step::PrecombatMain);
    rich(&mut t, P1);
    let card = t.hand(P1, eddie);
    t.cast(P1, card).method(CastMethod::Half(1)).go();
    t.resolve();
    assert_eq!(name_now(&t, card), "Venom, Lethal Protector");
    assert_eq!(draws(&t), 0);
}
