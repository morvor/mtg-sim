//! Copies, and Rooms that became creatures: what Wizards' rules team answered on Bluesky
//! (`docs/wizards-answers/index.tsv`).

use crate::r_p023_common::enter_copying;
use crate::r_p108_common::{obj, tokens_with};
use crate::r_s01_common::{supported, tokens};
use crate::r_s02_common::destroy;
use crate::r_s06_common::{activate_containing, has_kw};
use crate::r_s25_common::{cast_new, targets_of};
use crate::wizards_common::*;
use mtg_engine::decision::{Action, Answer, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Bottomless Pool ({U}: "When you unlock this door, return up to one target creature to its
/// owner's hand.") // Locker Room ({4}{U}: "Whenever one or more creatures you control deal combat
/// damage to a player, draw a card."), one `half` (0 left, 1 right) cast by P0 and unlocked, made a
/// creature by Zur, Eternal Schemer.
fn animated_room(t: &mut TestGame, half: u8) -> ObjectId {
    supported("Bottomless Pool");
    supported("Zur, Eternal Schemer");
    rich(t, P0);
    let card = t.hand(P0, "Bottomless Pool");
    let room = t.cast(P0, card).method(CastMethod::Half(half)).go();
    t.resolve_all();
    let room = t.g.current(room);
    assert_eq!(rooms::unlocked(&t.g, room), [half == 0, half == 1]);
    let zur = t.battlefield(P0, "Zur, Eternal Schemer");
    t.activate(P0, zur, 0, &[obj(room)]).unwrap();
    t.resolve_all();
    assert!(t.obj(room).is(CardType::Creature));
    assert_eq!(t.pt(room), if half == 0 { (1, 1) } else { (5, 5) });
    room
}

/// P0 casts Gemrazer ("Reach, trample; Whenever this creature mutates, destroy target artifact or
/// enchantment an opponent controls.") for its mutate cost and puts it on top of `onto`, or under it.
fn mutate(t: &mut TestGame, onto: ObjectId, on_top: bool) -> ObjectId {
    supported("Gemrazer");
    let gemrazer = t.hand(P0, "Gemrazer");
    rich(t, P0);
    t.cast(P0, gemrazer)
        .method(CastMethod::Keyword(KeywordKind::Mutate))
        .target(onto)
        .go();
    t.answer(
        P0,
        DecisionKind::Option,
        Answer::Index(if on_top { 0 } else { 1 }),
    );
    t.resolve_all();
    let merged = t.g.current(onto);
    assert!(merge::is_merged(&t.g, merged));
    merged
}

/// Parts of the texts of the two halves' abilities.
const POOL: &str = "unlock this door";
const LOCKER: &str = "deal combat damage to a player";

/// Whether the object has an ability with `text` in it now.
fn has_text(t: &mut TestGame, id: ObjectId, text: &str) -> bool {
    t.g.recompute();
    let abilities = &t.obj_now(id).chars.abilities;
    abilities.iter().any(|a| a.text.contains(text))
}

/// The halves (0 left, 1 right) P0 could pay to unlock on `id` now.
fn unlockable(t: &mut TestGame, id: ObjectId) -> Vec<usize> {
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    let mut v: Vec<usize> =
        t.g.legal_actions(P0)
            .into_iter()
            .filter_map(|a| match a {
                Action::Special(SpecialAction::Other { name, obj: Some(o) }) if o == id => {
                    name.strip_prefix(rooms::UNLOCK_ACTION)?.parse().ok()
                }
                _ => None,
            })
            .collect();
    v.sort();
    v
}

fn unlock(t: &mut TestGame, id: ObjectId, half: usize) {
    t.g.turn.priority = Some(P0);
    let action = SpecialAction::Other {
        name: format!("{}{half}", rooms::UNLOCK_ACTION),
        obj: Some(id),
    };
    t.g.perform_action(P0, Action::Special(action)).unwrap();
    t.g.recompute();
    t.settle();
}

/// Whether P0 can activate Keys to the House ("{3}, {T}, Sacrifice this artifact: Lock or unlock a
/// door of target Room you control.") targeting `id`; it's on the stack if so.
fn keys_target(t: &mut TestGame, id: ObjectId) -> bool {
    supported("Keys to the House");
    let keys = t.battlefield(P0, "Keys to the House");
    rich(t, P0);
    // (With another legal target, that one is chosen instead of an illegal one.)
    let ability = t.activate(P0, keys, 1, &[obj(id)]);
    no_mana(t, P0);
    matches!(ability, Ok(Some(a)) if targets_of(t, a) == [obj(id)])
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lazgfnlid22r (Matt Tabak, Nov 15, 2024): a
/// Machine God's Effigy that copies a Room that is a creature is only an artifact, with both halves
/// locked, but its controller may pay to unlock them.
#[test]
fn an_effigy_of_an_animated_room_is_a_nameless_artifact_with_two_locked_halves() {
    cr!("709.5", "709.5b", "709.5d", "709.5e", "707.9b", "205.1a");
    interp!("merged-permanent-with-a-room-has-its-halves");
    supported("Machine God's Effigy");
    let mut t = game_of(2);
    let room = animated_room(&mut t, 0);
    assert!(keys_target(&mut t, room));
    let mut t = game_of(2);
    let room = animated_room(&mut t, 0);
    let effigy = enter_copying(&mut t, P0, "Machine God's Effigy", room);
    assert!(!keys_target(&mut t, effigy));
    let c = &t.obj(effigy).chars;
    assert_eq!(
        (c.name.as_str(), c.mana_cost.is_none(), c.subtypes.len()),
        ("", true, 0)
    );
    assert!(t.obj(effigy).is(CardType::Artifact));
    assert!(!t.obj(effigy).is(CardType::Enchantment) && !t.obj(effigy).is(CardType::Creature));
    assert!(!is_a(&mut t, effigy, "Room"));
    assert_eq!(rooms::unlocked(&t.g, effigy), [false, false]);
    let texts: Vec<String> = t
        .obj(effigy)
        .chars
        .abilities
        .iter()
        .map(|a| a.text.to_string())
        .collect();
    assert_eq!(texts.len(), 1, "{texts:?}");
    assert!(has_activated(&mut t, effigy, "Add {U}"));
    // (The Keys' ability, whose target is the Room.)
    t.resolve_all();
    // Unlocking the left half for {U} gives it that half's name, mana cost and abilities.
    rich(&mut t, P0);
    assert_eq!(unlockable(&mut t, effigy), vec![0, 1]);
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[obj(giant)]);
    let before = mana(&t, P0);
    unlock(&mut t, effigy, 0);
    assert_eq!(mana(&t, P0), before - 1);
    t.resolve_all();
    assert!(t.in_hand(P1, "Hill Giant"));
    assert_eq!(t.obj(effigy).chars.name, "Bottomless Pool");
    assert_eq!(t.g.mana_value_of(effigy), 1);
    assert!(has_activated(&mut t, effigy, "Add {U}"));
    assert!(!is_a(&mut t, effigy, "Room"));
}

/// The doors of that Effigy aren't doors of a Room: Ghostly Dancers ("When this creature enters,
/// return an enchantment card from your graveyard to your hand or unlock a locked door of a Room you
/// control.") unlocks none of them, and Rampaging Soulrager ("This creature gets +3/+0 as long as
/// there are two or more unlocked doors among Rooms you control.") doesn't count them.
#[test]
fn the_doors_of_an_effigy_of_a_room_arent_doors_of_a_room() {
    cr!("709.5f", "709.5j", "707.9b", "205.1a");
    interp!("merged-permanent-with-a-room-has-its-halves");
    supported("Ghostly Dancers");
    supported("Rampaging Soulrager");
    for effigy in [false, true] {
        let mut t = game_of(2);
        let mut room = animated_room(&mut t, 0);
        if effigy {
            let copy = enter_copying(&mut t, P0, "Machine God's Effigy", room);
            t.g.destroy(room, None);
            room = copy;
        }
        assert_eq!(rooms::unlocked(&t.g, room), [!effigy, false]);
        // Unlock a door.
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        t.enter(P0, "Ghostly Dancers");
        t.resolve_all();
        assert_eq!(rooms::unlocked(&t.g, room), [!effigy, !effigy]);
        rich(&mut t, P0);
        t.answer_targets(P0, &[]);
        for half in unlockable(&mut t, room) {
            unlock(&mut t, room, half);
            t.resolve_all();
        }
        assert_eq!(rooms::unlocked(&t.g, room), [true, true]);
        // 1/4 by itself.
        let soulrager = t.battlefield(P0, "Rampaging Soulrager");
        assert_eq!(t.pt(soulrager), if effigy { (1, 4) } else { (4, 4) });
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3llp7xludpk2x (Matt Tabak, Mar 31, 2025): a
/// creature card mutated over an animated Room with a locked half. The merged permanent is no Room
/// and has the mana cost of the card on top, but its controller may still pay the mana cost printed
/// on the locked half to unlock it.
#[test]
fn the_locked_half_of_a_room_under_a_mutated_creature_can_be_unlocked() {
    cr!("702.140e", "709.5", "709.5e", "709.5h");
    interp!("merged-permanent-with-a-room-has-its-halves");
    let mut t = game_of(2);
    islands_on_top(&mut t, P0, 5);
    let room = animated_room(&mut t, 0);
    let merged = mutate(&mut t, room, true);
    assert_eq!(t.obj(merged).chars.name, "Gemrazer");
    assert_eq!(t.g.mana_value_of(merged), 4);
    assert!(!is_a(&mut t, merged, "Room"));
    assert!(!keys_target(&mut t, merged));
    assert!(has_text(&mut t, merged, POOL) && !has_text(&mut t, merged, LOCKER));
    // {4}{U} for Locker Room.
    rich(&mut t, P0);
    assert_eq!(unlockable(&mut t, merged), vec![1]);
    let before = mana(&t, P0);
    // "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, ..."
    supported("Gremlin Tamer");
    t.battlefield(P0, "Gremlin Tamer");
    unlock(&mut t, merged, 1);
    assert_eq!(t.stack_len(), 0, "it's no Room");
    assert_eq!(mana(&t, P0), before - 5);
    assert!(has_text(&mut t, merged, POOL) && has_text(&mut t, merged, LOCKER));
    assert_eq!(t.obj(merged).chars.name, "Gemrazer");
    assert_eq!(t.g.mana_value_of(merged), 4);
    assert_eq!(unlockable(&mut t, merged), Vec::<usize>::new());
}

/// Unlocks Bottomless Pool on `id`, whose locked halves are `locked`, for {U}: its ability triggers
/// and returns P1's Hill Giant.
fn unlock_the_pool(t: &mut TestGame, id: ObjectId, locked: &[usize]) {
    assert!(!has_text(t, id, POOL));
    let giant = t.battlefield(P1, "Hill Giant");
    rich(t, P0);
    assert_eq!(unlockable(t, id), locked);
    let before = mana(t, P0);
    t.answer_targets(P0, &[obj(giant)]);
    unlock(t, id, 0);
    assert_eq!((mana(t, P0), t.stack_len()), (before - 1, 1));
    t.resolve_all();
    assert!(t.in_hand(P1, "Hill Giant"));
    assert!(has_text(t, id, POOL));
}

/// The same with Locker Room unlocked and Bottomless Pool locked: "When you unlock this door"
/// triggers as the door under the mutated creature is unlocked. A Room on top of a mutated creature
/// is a Room as ever.
#[test]
fn the_door_of_a_room_in_a_merged_permanent_triggers_as_its_unlocked() {
    cr!("702.140e", "709.5e", "709.5h", "731.2a");
    interp!("merged-permanent-with-a-room-has-its-halves");
    for on_top in [true, false] {
        let mut t = game_of(2);
        islands_on_top(&mut t, P0, 5);
        let room = animated_room(&mut t, 1);
        let merged = mutate(&mut t, room, on_top);
        let name = if on_top { "Gemrazer" } else { "Locker Room" };
        assert_eq!(t.obj(merged).chars.name, name);
        assert_eq!(is_a(&mut t, merged, "Room"), !on_top);
        assert!(has_text(&mut t, merged, LOCKER) && has_text(&mut t, merged, "mutates"));
        unlock_the_pool(&mut t, merged, &[0]);
        let name = if on_top {
            "Gemrazer"
        } else {
            "Bottomless Pool // Locker Room"
        };
        assert_eq!(t.obj(merged).chars.name, name);
        assert_eq!(unlockable(&mut t, merged), Vec::<usize>::new());
    }
}

/// A token copy of that merged permanent has both halves too, locked (CR 709.5b, 709.5d), also once
/// another creature has mutated onto the token or under it.
#[test]
fn a_token_copy_of_a_creature_merged_with_a_room_has_two_locked_halves() {
    cr!("707.2", "709.5b", "709.5d", "731.2a", "702.140e");
    interp!("merged-permanent-with-a-room-has-its-halves");
    for onto in [None, Some(true), Some(false)] {
        let mut t = game_of(2);
        islands_on_top(&mut t, P0, 5);
        let room = animated_room(&mut t, 1);
        let merged = mutate(&mut t, room, true);
        cast_new(&mut t, P0, "Cackling Counterpart", &[obj(merged)]);
        t.resolve_all();
        let mut token = tokens(&t, P0)[0];
        if let Some(on_top) = onto {
            token = mutate(&mut t, token, on_top);
            assert_eq!(t.obj(token).is_token(), !on_top);
        }
        assert_eq!(t.obj(token).chars.name, "Gemrazer");
        let mutates = |a: &&mtg_engine::ability::Ability| a.text.contains("mutates");
        let n = t.obj(token).chars.abilities.iter().filter(mutates).count();
        assert_eq!(n, if onto.is_some() { 2 } else { 1 });
        assert!(!has_text(&mut t, token, LOCKER));
        unlock_the_pool(&mut t, token, &[0, 1]);
        assert_eq!(unlockable(&mut t, token), vec![1]);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lcisu4g4i22f (Matt Tabak, Dec 4, 2024):
/// Anikthea's token copy of a Room has no unlocked half, so no mana cost, and Starfield of Nyx makes
/// it a 0/0.
#[test]
fn a_token_copy_of_a_room_is_0_0_under_starfield_of_nyx() {
    cr!("709.5", "709.5d", "202.3a", "613.4b");
    supported("Starfield of Nyx");
    supported("Anikthea, Hand of Erebos");
    for starfield in [false, true] {
        let mut t = game_of(2);
        for _ in 0..4 {
            t.battlefield(P0, "Bearscape");
        }
        if starfield {
            t.battlefield(P0, "Starfield of Nyx");
        }
        let room = t.graveyard(P0, "Bottomless Pool");
        t.answer_targets(P0, &[obj(room)]);
        t.enter(P0, "Anikthea, Hand of Erebos");
        t.resolve();
        assert!(t.in_exile("Bottomless Pool // Locker Room"));
        if starfield {
            assert!(tokens(&t, P0).is_empty(), "put into the graveyard");
            let created =
                t.g.turn_events
                    .iter()
                    .any(|e| matches!(e, events::Event::TokenCreated { .. }));
            assert!(created);
        } else {
            let token = tokens(&t, P0)[0];
            assert_eq!(t.pt(token), (3, 3));
            assert_eq!(t.obj(token).chars.name, "");
            assert_eq!(t.g.mana_value_of(token), 0);
            assert!(is_a(&mut t, token, "Room") && is_a(&mut t, token, "Zombie"));
        }
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ljzzoekois2i (Matt Tabak, Mar 10, 2025), on a
/// copy of a creature spell that Zinnia gave offspring: "It doesn’t have offspring, so it doesn’t
/// have the enters trigger that would check to see if the cost was paid." So the token that
/// storm's copy becomes makes no token of its own.
#[test]
fn a_storm_copy_of_a_spell_given_offspring_has_no_offspring() {
    cr!("707.2", "707.10", "702.175a", "610.5");
    supported("Zinnia, Valley's Voice");
    supported("Stormscale Scion");
    let mut t = game_of(2);
    t.battlefield(P0, "Zinnia, Valley's Voice");
    cast_new(&mut t, P0, "Lightning Bolt", &[pl(P1)]);
    t.resolve_all();
    rich(&mut t, P0);
    let card = t.hand(P0, "Stormscale Scion");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    let before = mana(&t, P0);
    let scion = t.cast(P0, card).go();
    assert_eq!(mana(&t, P0), before - 8, "{{4}}{{R}}{{R}} and {{2}}");
    t.resolve_all();
    assert!(has_kw(&t, scion, KeywordKind::Offspring));
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 2, "storm's copy, and the card's offspring");
    for token in &made {
        assert_eq!(t.obj(*token).chars.name, "Stormscale Scion");
        assert!(!has_kw(&t, *token, KeywordKind::Offspring));
    }
    // Each Dragon gives the others +1/+1.
    let mut pts: Vec<(i32, i32)> = made.iter().map(|m| t.pt(*m)).collect();
    pts.sort();
    assert_eq!(pts, vec![(3, 3), (6, 6)]);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3mjzcyl7ksk2z (Matt Tabak, Apr 21, 2026):
/// paradigm copies the object that was the resolving spell, not the card's Oracle text. So if the
/// first Germination Practicum to resolve is the red copy Fork made, the later copies are red.
#[test]
fn paradigm_copies_the_object_that_resolved() {
    cr!("702.192a", "707.2", "707.10");
    supported("Germination Practicum");
    supported("Fork");
    for forked in [false, true] {
        let mut t = game_of(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let spell = cast_new(&mut t, P0, "Germination Practicum", &[]);
        if forked {
            cast_new(&mut t, P0, "Fork", &[obj(spell)]);
        }
        t.resolve_all();
        let n = if forked { 4 } else { 2 };
        assert_eq!(t.counters(bears, "+1/+1"), n);
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        // The triggered ability; the copy is cast.
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.resolve();
        assert_eq!(t.stack_len(), 1);
        let copy = *t.g.stack.last().unwrap();
        assert_eq!(t.obj(copy).chars.name, "Germination Practicum");
        let color = if forked { Color::Red } else { Color::Green };
        assert_eq!(t.obj(copy).chars.colors, ColorSet::single(color));
        t.resolve_all();
        assert_eq!(t.counters(bears, "+1/+1"), n + 2);
    }
}
