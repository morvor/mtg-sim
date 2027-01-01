//! How permanents enter the battlefield, and what they are once there: what Wizards' rules team
//! answered on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p023_common::enter_copying;
use crate::r_p108_common::{obj, tokens_with};
use crate::r_s01_common::{supported, tokens};
use crate::r_s02_common::destroy;
use crate::r_s06_common::{activate_containing, has_kw};
use crate::r_s25_common::cast_new;
use crate::wizards_common::*;
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, FaceState};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3k5bo4pjdke2k (Matt Tabak, Aug 19, 2023):
/// Chaotic Transformation exiles permanents and puts others onto the battlefield; it transforms
/// nothing.
#[test]
fn chaotic_transformation_transforms_nothing() {
    cr!("701.27a", "712.11");
    supported("Chaotic Transformation");
    let mut t = game_of(2);
    let delver = t.battlefield(P1, "Delver of Secrets");
    t.library_top(P1, "Village Ironsmith");
    cast_new(&mut t, P0, "Chaotic Transformation", &[obj(delver)]);
    t.resolve_all();
    assert!(t.in_exile("Delver of Secrets"));
    // A double-faced card found enters with its front face up.
    let found = t.named_on_battlefield("Village Ironsmith");
    assert_eq!(found.len(), 1);
    assert_eq!(t.obj(found[0]).face, FaceState::Front);
    assert!(!t
        .g
        .turn_events
        .iter()
        .any(|e| matches!(e, Event::Transformed { .. })));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lb5wgydxrc23 (Matt Tabak, Nov 17, 2024): an
/// Aura that would be a creature on the battlefield can enchant nothing, so it can't enter: it stays
/// where it is, or goes from the stack to its owner's graveyard.
#[test]
fn an_aura_that_would_be_a_creature_cant_enter() {
    cr!("303.4d", "303.4f", "303.4g", "614.12");
    interp!("aura-judged-as-it-would-be-on-the-battlefield");
    for name in ["Animate Dead", "Mycosynth Lattice", "March of the Machines"] {
        supported(name);
    }
    for machines in [false, true] {
        let board = |t: &mut TestGame| {
            // Every permanent is an artifact, and each noncreature artifact a creature.
            if machines {
                t.battlefield(P1, "Mycosynth Lattice");
                t.battlefield(P1, "March of the Machines");
            }
            rich(t, P0);
        };
        // From the stack.
        let mut t = game_of(2);
        board(&mut t);
        let bears = t.graveyard(P0, "Grizzly Bears");
        let aura = t.hand(P0, "Animate Dead");
        t.cast_with(P0, aura, &[obj(bears)]).unwrap();
        t.resolve_all();
        let on = t.named_on_battlefield("Animate Dead").len();
        assert_eq!(on, usize::from(!machines));
        assert_eq!(t.in_graveyard(P0, "Animate Dead"), machines);
        assert_eq!(t.in_graveyard(P0, "Grizzly Bears"), machines);
        assert_eq!(entered(&t, "Animate Dead"), usize::from(!machines));
        // From the graveyard, with a creature card there it could enchant.
        let mut t = game_of(2);
        board(&mut t);
        t.graveyard(P0, "Grizzly Bears");
        let aura = t.graveyard(P0, "Animate Dead");
        let replenish = t.hand(P0, "Replenish");
        t.cast(P0, replenish).go();
        t.resolve_all();
        assert_eq!(t.g.is_live(aura), machines, "it stayed in the graveyard");
        assert_eq!(entered(&t, "Animate Dead"), usize::from(!machines));
    }
}

/// How many permanents with this name have entered the battlefield this turn.
fn entered(t: &TestGame, name: &str) -> usize {
    t.g.turn_events
        .iter()
        .filter(|e| {
            matches!(e, Event::ZoneChange { new, to: object::Zone::Battlefield, .. }
                if t.g.obj(*new).chars.name == name)
        })
        .count()
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ldynz5cpsk2s (Matt Tabak, Dec 23, 2024):
/// Kaito dies during his controller's turn, a creature, and Valkyrie's Call returns him. With the
/// loyalty counters he enters with he is a creature then, so he gains Angel.
#[test]
fn kaito_returned_by_valkyries_call_on_your_turn_is_a_ninja_angel() {
    cr!("205.3d", "611.2e", "306.5b");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    supported("Kaito, Bane of Nightmares");
    let mut t = game_of(2);
    t.battlefield(P0, "Valkyrie's Call");
    let kaito = t.enter(P0, "Kaito, Bane of Nightmares");
    assert!(t.obj_now(kaito).is(CardType::Creature));
    destroy(&mut t, kaito);
    t.resolve_all();
    let kaito = t.named_on_battlefield("Kaito, Bane of Nightmares")[0];
    assert_eq!(t.counters(kaito, "loyalty"), 4);
    assert!(has_kw(&t, kaito, KeywordKind::Flying));
    assert_eq!(t.pt(kaito), (4, 5));
    let types = |t: &mut TestGame| ["Ninja", "Angel"].map(|s| is_a(t, kaito, s));
    assert_eq!(types(&mut t), [true, true]);
    // He's no creature, and so no Angel, during other players' turns.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(types(&mut t), [false, false]);
    t.advance_to(P0, Step::Upkeep);
    assert_eq!(types(&mut t), [true, true]);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lhrbk6nbxc2p (Matt Tabak, Feb 9, 2025):
/// Thunderous Velocipede looks at the mana value of the permanent as it enters: a copy has the
/// copied one's, and {X} is 0.
#[test]
fn thunderous_velocipede_looks_at_the_mana_value_on_the_battlefield() {
    cr!("614.12", "202.3e", "707.2");
    supported("Thunderous Velocipede");
    supported("Auton Soldier");
    supported("Feral Hydra");
    let mut t = game_of(2);
    t.battlefield(P0, "Thunderous Velocipede");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let soldier = enter_copying(&mut t, P0, "Auton Soldier", bears);
    assert_eq!(t.obj(soldier).chars.name, "Grizzly Bears");
    assert_eq!(t.counters(soldier, "+1/+1"), 1);
    // As itself it's a 0/0 with mana value 6.
    t.answer_yes(P0, false);
    t.answer_choose(P0, &[]);
    let itself = t.enter(P0, "Auton Soldier");
    t.settle();
    assert_eq!(t.counters(itself, "+1/+1"), 3);
    rich(&mut t, P0);
    let hydra = t.hand(P0, "Feral Hydra");
    t.cast(P0, hydra).x(7).go();
    t.resolve_all();
    let hydra = t.named_on_battlefield("Feral Hydra")[0];
    assert_eq!(t.counters(hydra, "+1/+1"), 7 + 1);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lkgxplh4n22s (Matt Tabak, Mar 15, 2025): an
/// Overlord that entered without time counters because of Dress Down stays a creature once Dress
/// Down is gone, though it has impending again.
#[test]
fn an_overlord_without_time_counters_stays_a_creature_once_dress_down_is_gone() {
    cr!("702.176a", "614.12", "603.4");
    supported("Overlord of the Hauntwoods");
    let mut t = game_of(2);
    let dress_down = t.battlefield(P1, "Dress Down");
    rich(&mut t, P0);
    let overlord = t.hand(P0, "Overlord of the Hauntwoods");
    t.cast(P0, overlord)
        .method(CastMethod::Keyword(KeywordKind::Impending))
        .go();
    t.resolve_all();
    let overlord = t.g.current(overlord);
    assert!(!has_kw(&t, overlord, KeywordKind::Impending));
    destroy(&mut t, dress_down);
    t.g.recompute();
    assert!(has_kw(&t, overlord, KeywordKind::Impending));
    assert!(t.obj(overlord).is(CardType::Creature));
    assert_eq!((t.pt(overlord), t.counters(overlord, "time")), ((6, 5), 0));
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    assert!(t.obj(overlord).is(CardType::Creature));
    assert!(tokens(&t, P0).is_empty(), "it didn't trigger as it entered");
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m2knkbdxdk2l (Matt Tabak, Oct 6, 2025):
/// what stops being a creature loses its creature types.
#[test]
fn a_permanent_that_stops_being_a_creature_has_no_creature_types() {
    cr!("205.1a", "702.151b", "702.176a");
    supported("Purphoros, God of the Forge");
    supported("Lizard Blades");
    let mut t = game_of(2);
    // An Overlord with time counters.
    rich(&mut t, P0);
    let overlord = t.hand(P0, "Overlord of the Hauntwoods");
    t.cast(P0, overlord)
        .method(CastMethod::Keyword(KeywordKind::Impending))
        .go();
    t.resolve_all();
    for s in ["Avatar", "Horror"] {
        assert!(!is_a(&mut t, overlord, s));
    }
    let overlord = t.g.current(overlord);
    t.g.remove_counters(obj(overlord), "time", 4);
    for s in ["Avatar", "Horror"] {
        assert!(is_a(&mut t, overlord, s));
    }
    // A God whose devotion is too low.
    let purphoros = t.battlefield(P0, "Purphoros, God of the Forge");
    assert!(!is_a(&mut t, purphoros, "God"));
    for _ in 0..2 {
        // {R}{R}
        t.battlefield(P0, "Ash Zealot");
    }
    assert!(is_a(&mut t, purphoros, "God"));
    // A creature attached by reconfigure keeps its artifact type.
    let blades = t.battlefield(P0, "Lizard Blades");
    assert!(is_a(&mut t, blades, "Lizard"));
    assert!(t.g.attach(blades, obj(overlord)));
    assert!(!is_a(&mut t, blades, "Lizard") && is_a(&mut t, blades, "Equipment"));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3mdygctooss2q (Matt Tabak, Feb 3, 2026):
/// "Creatures played by your opponents" are only those cast (or played as a land).
#[test]
fn uphill_battle_leaves_creatures_that_werent_played_untapped() {
    cr!("614.12", "701.18a");
    supported("Uphill Battle");
    let mut t = game_of(2);
    t.set_step(P1, Step::PrecombatMain);
    t.battlefield(P0, "Uphill Battle");
    let cast = cast_new(&mut t, P1, "Grizzly Bears", &[]);
    t.resolve_all();
    assert!(t.obj_now(cast).tapped);
    let giant = t.graveyard(P1, "Hill Giant");
    cast_new(&mut t, P1, "Reanimate", &[obj(giant)]);
    t.resolve_all();
    let giant = t.named_on_battlefield("Hill Giant")[0];
    assert!(!t.obj(giant).tapped && t.obj(giant).controller == P1);
    cast_new(&mut t, P1, "Raise the Alarm", &[]);
    t.resolve_all();
    let soldiers = tokens(&t, P1);
    assert_eq!(soldiers.len(), 2);
    assert!(soldiers.iter().all(|s| !t.obj(*s).tapped));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3mi5evxxsyk2p (Matt Tabak, Mar 28, 2026): the
/// returned Valkyrie's Call isn't a creature, so it doesn't gain Angel, even if it later becomes one.
#[test]
fn an_animated_valkyries_call_returned_by_itself_never_becomes_an_angel() {
    cr!("205.3d", "611.2e", "603.10a");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    supported("Zur, Eternal Schemer");
    let mut t = game_of(2);
    let zur = t.battlefield(P0, "Zur, Eternal Schemer");
    let call = t.battlefield(P0, "Valkyrie's Call");
    rich(&mut t, P0);
    let animate = |t: &mut TestGame, call: ObjectId| {
        t.activate(P0, zur, 0, &[obj(call)]).unwrap();
        t.resolve_all();
        assert!(t.obj_now(call).is(CardType::Creature));
    };
    animate(&mut t, call);
    assert_eq!(t.pt(call), (5, 5));
    destroy(&mut t, call);
    t.resolve_all();
    let back = t.named_on_battlefield("Valkyrie's Call");
    assert_eq!(back.len(), 1);
    let back = back[0];
    assert_ne!(back, call);
    assert!(!t.obj(back).is(CardType::Creature));
    assert_eq!(t.counters(back, "+1/+1"), 1);
    animate(&mut t, back);
    assert_eq!(t.pt(back), (6, 6));
    assert!(has_kw(&t, back, KeywordKind::Flying));
    assert!(!is_a(&mut t, back, "Angel"));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3mmfnbl65s22k (Matt Tabak, May 22, 2026):
/// Grist is judged as it would be on the battlefield, no creature.
#[test]
fn grist_enters_untapped_under_authority_of_the_consuls() {
    cr!("614.12", "603.6a");
    supported("Grist, the Hunger Tide");
    supported("Authority of the Consuls");
    let mut t = game_of(2);
    t.battlefield(P1, "Authority of the Consuls");
    let grist = cast_new(&mut t, P0, "Grist, the Hunger Tide", &[]);
    assert!(t.obj(grist).is(CardType::Creature), "on the stack");
    t.resolve_all();
    let grist = t.g.current(grist);
    assert!(t.on_battlefield(grist));
    assert!(!t.obj(grist).is(CardType::Creature) && !t.obj(grist).tapped);
    assert_eq!(t.life(P1), 20);
    // A creature enters tapped, and P1 gains 1 life.
    let bears = cast_new(&mut t, P0, "Grizzly Bears", &[]);
    t.resolve_all();
    assert!(t.obj_now(bears).tapped);
    assert_eq!(t.life(P1), 21);
}
