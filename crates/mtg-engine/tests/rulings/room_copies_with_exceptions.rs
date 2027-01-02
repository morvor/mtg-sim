//! A copy "except ..." of a Room (CR 709.5). A locked door takes its own name, mana cost and
//! rules text from the permanent. What the copy effect's exceptions gave it is of neither door
//! and part of its copiable values (CR 707.9b): Anikthea's Zombie is black and Absorbing Man is
//! named Absorbing Man whichever doors are unlocked, and so are their copies (CR 707.3).

use crate::r_s01_common::{give_mana_for, supported, tokens};
use crate::r_s26_common::new_tokens;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::rooms;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// White doors: "Creature spells you cast have convoke." ({3}{W}) and "Untap each creature you
/// control during each other player's untap step." ({2}{W}).
const THEATER: &str = "Dazzling Theater // Prop Room";
/// Black doors: "At the beginning of your end step, draw a card. ..." ({2}{B}) and "When you
/// unlock this door, create a 6/6 black Demon creature token with flying." ({3}{B}{B}).
const ANNEX: &str = "Unholy Annex // Ritual Chamber";

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn colors(list: &[Color]) -> ColorSet {
    list.iter()
        .fold(ColorSet::NONE, |all, c| all.union(ColorSet::single(*c)))
}

fn unlock(t: &mut TestGame, room: ObjectId, half: usize) {
    assert!(rooms::unlock(&mut t.g, room, half, P0));
    t.g.recompute();
}

/// A token that's a copy of the permanent (Cackling Counterpart).
fn counterpart(t: &mut TestGame, on: ObjectId) -> ObjectId {
    let before = tokens(t, P0);
    give_mana_for(t, P0, "Cackling Counterpart");
    let card = t.hand(P0, "Cackling Counterpart");
    t.cast(P0, card).target(on).go();
    t.resolve_all();
    let new = new_tokens(t, P0, &before);
    assert_eq!(new.len(), 1);
    new[0]
}

/// The name, mana value and colors the Room has with neither door, the left one and both
/// unlocked.
fn unlocking(t: &mut TestGame, room: ObjectId) -> Vec<(String, i64, ColorSet)> {
    let mut seen = Vec::new();
    for half in [None, Some(0), Some(1)] {
        if let Some(half) = half {
            unlock(t, room, half);
        }
        let c = t.obj_now(room).chars.clone();
        let cost = c
            .mana_cost
            .as_ref()
            .map_or(0, |m| i64::from(m.mana_value()));
        seen.push((c.name.to_string(), cost, c.colors));
    }
    seen
}

#[test]
fn anikthea_and_kayas_copies_of_a_room_have_their_color_whichever_doors_are_unlocked() {
    cr!("707.9b", "709.5", "709.5b", "707.3");
    interp!("room-copy-exceptions-belong-to-no-door");
    ruling!(
        "Anikthea, Hand of Erebos",
        "The token is a Zombie creature in addition to its other types and is black instead of its other colors. Its base power and toughness are 3/3. These are copiable values of the tokens that other effects may copy."
    );
    ruling!(
        "Kaya, Intangible Slayer",
        "the new token that's created copies the original characteristics of that token as stated by the effect that created that token, with the exceptions noted above"
    );
    for name in [
        THEATER,
        "Anikthea, Hand of Erebos",
        "Kaya, Intangible Slayer",
    ] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    // "Create a token that's a copy of that card, except it's a 3/3 black Zombie creature in
    // addition to its other types."
    let card = t.graveyard(P0, THEATER);
    t.answer_targets(P0, &[obj(card)]);
    t.enter(P0, "Anikthea, Hand of Erebos");
    t.resolve_all();
    let zombie = new_tokens(&t, P0, &[])[0];
    let copy = counterpart(&mut t, zombie);
    let black = colors(&[Color::Black]);
    for token in [zombie, copy] {
        assert_eq!(t.pt(token), (3, 3));
        let c = t.obj_now(token).chars.clone();
        assert!(c.has_subtype("Zombie") && c.has_subtype("Room"));
        assert_eq!(
            unlocking(&mut t, token),
            [
                (String::new(), 0, black),
                ("Dazzling Theater".to_string(), 4, black),
                ("Dazzling Theater // Prop Room".to_string(), 7, black),
            ]
        );
    }
    // Kaya: "Exile target creature or enchantment. If it wasn't an Aura, create a token that's
    // a copy of it, except it's a 1/1 white Spirit creature with flying in addition to its
    // other types." The new Room's doors are locked.
    let kaya = t.battlefield(P0, "Kaya, Intangible Slayer");
    let before = tokens(&t, P0);
    t.set_step(P0, Step::PrecombatMain);
    t.activate(P0, kaya, 2, &[obj(zombie)]).unwrap();
    t.resolve_all();
    let spirit = new_tokens(&t, P0, &before)[0];
    assert_eq!(t.pt(spirit), (1, 1));
    let c = t.obj_now(spirit).chars.clone();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Spirit"));
    assert!(c.has_keyword(KeywordKind::Flying));
    let white = colors(&[Color::White]);
    let seen = unlocking(&mut t, spirit);
    assert!(seen.iter().all(|(_, _, c)| *c == white), "{seen:?}");
}

#[test]
fn a_color_in_addition_to_its_other_colors_adds_to_those_of_the_unlocked_doors() {
    cr!("707.9b", "709.5", "707.3", "202.2");
    interp!("room-copy-exceptions-belong-to-no-door");
    for name in [ANNEX, "Zur, Eternal Schemer", "The Jolly Balloon Man"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    let annex = t.battlefield(P0, ANNEX);
    unlock(&mut t, annex, 0);
    // "Target non-Aura enchantment you control becomes a creature in addition to its other
    // types and has base power and base toughness each equal to its mana value."
    let zur = t.battlefield(P0, "Zur, Eternal Schemer");
    t.lands(P0, "Plains", 2);
    t.activate(P0, zur, 0, &[obj(annex)]).unwrap();
    t.resolve_all();
    assert_eq!(t.pt(annex), (3, 3));
    assert_eq!(t.obj_now(annex).chars.colors, colors(&[Color::Black]));
    // "Create a token that's a copy of another target creature you control, except it's a 1/1
    // red Balloon creature in addition to its other colors and types and it has flying and
    // haste."
    let balloon_man = t.battlefield(P0, "The Jolly Balloon Man");
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Wastes", 1);
    t.activate(P0, balloon_man, 0, &[obj(annex)]).unwrap();
    t.resolve_all();
    let balloon = new_tokens(&t, P0, &[])[0];
    let copy = counterpart(&mut t, balloon);
    let (red, both) = (colors(&[Color::Red]), colors(&[Color::Black, Color::Red]));
    for token in [balloon, copy] {
        assert_eq!(t.pt(token), (1, 1));
        assert_eq!(
            unlocking(&mut t, token),
            [
                (String::new(), 0, red),
                ("Unholy Annex".to_string(), 3, both),
                (ANNEX.to_string(), 8, both),
            ]
        );
    }
}

/// `P0`'s Absorbing Man, a copy of the Annex as their first main phase begins.
fn absorbing_man(t: &mut TestGame) -> ObjectId {
    supported("Absorbing Man");
    let man = t.battlefield(P0, "Absorbing Man");
    let annex = t.battlefield(P0, ANNEX);
    // "Until your next turn, Absorbing Man becomes a copy of up to one target artifact,
    // non-Aura enchantment, or land, except his name is Absorbing Man, he's a legendary 4/4
    // Human Villain creature in addition to his other types, and he has vigilance."
    t.answer_targets(P0, &[obj(annex)]);
    t.set_step(P0, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    man
}

#[test]
fn a_copy_of_a_room_with_a_name_of_its_own_has_it_whichever_doors_are_unlocked() {
    cr!("707.9b", "709.5", "707.3");
    interp!("room-copy-exceptions-belong-to-no-door");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mirror Gallery");
    let man = absorbing_man(&mut t);
    let copy = counterpart(&mut t, man);
    let (none, black) = (ColorSet::NONE, colors(&[Color::Black]));
    for id in [man, copy] {
        let c = t.obj_now(id).chars.clone();
        assert!(c.has_subtype("Room") && c.has_subtype("Villain") && c.is_legendary());
        assert_eq!(t.pt(id), (4, 4));
        // The doors bring their mana cost, color and rules text, but no name.
        let draws = |t: &TestGame| {
            let c = &t.obj_now(id).chars;
            c.abilities.iter().any(|a| a.text.contains("draw a card"))
        };
        assert!(!draws(&t));
        let name = "Absorbing Man".to_string();
        assert_eq!(
            unlocking(&mut t, id),
            [
                (name.clone(), 0, none),
                (name.clone(), 3, black),
                (name, 8, black),
            ]
        );
        assert!(draws(&t));
    }
}

#[test]
fn sakashima_and_impossible_man_copying_a_room_keep_their_names() {
    cr!("707.9b", "709.5", "707.3");
    interp!("room-copy-exceptions-belong-to-no-door");
    for name in ["Sakashima the Impostor", "Impossible Man", THEATER] {
        supported(name);
    }
    // "{2}{U}: Impossible Man becomes a copy of another target permanent until end of turn,
    // except his name is Impossible Man."
    let mut t = TestGame::new(2);
    let theater = t.battlefield(P0, THEATER);
    let man = t.battlefield(P0, "Impossible Man");
    t.lands(P0, "Island", 3);
    t.activate(P0, man, 0, &[obj(theater)]).unwrap();
    t.resolve_all();
    assert!(!t.obj_now(man).is_creature());
    assert!(t.obj_now(man).chars.has_subtype("Room"));
    let seen = unlocking(&mut t, man);
    assert!(
        seen.iter().all(|(n, _, _)| n == "Impossible Man"),
        "{seen:?}"
    );
    // "You may have Sakashima the Impostor enter as a copy of any creature on the battlefield,
    // except its name is Sakashima the Impostor, it's legendary in addition to its other types,
    // and it has [an ability]." Of a black Zombie copy of a Room (Anikthea's).
    let mut t = TestGame::new(2);
    let card = t.graveyard(P0, THEATER);
    t.answer_targets(P0, &[obj(card)]);
    t.enter(P0, "Anikthea, Hand of Erebos");
    t.resolve_all();
    let zombie = new_tokens(&t, P0, &[])[0];
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(zombie)]);
    let sakashima = t.enter(P0, "Sakashima the Impostor");
    assert_eq!(t.pt(sakashima), (3, 3));
    let returns = |t: &TestGame| {
        let c = &t.obj_now(sakashima).chars;
        c.abilities.iter().any(|a| a.text.contains("owner's hand"))
    };
    assert!(returns(&t));
    let seen = unlocking(&mut t, sakashima);
    let black = colors(&[Color::Black]);
    let name = "Sakashima the Impostor";
    assert!(
        seen.iter().all(|(n, _, c)| n == name && *c == black),
        "{seen:?}"
    );
    assert!(returns(&t));
}

#[test]
fn absorbing_man_keeps_his_unlocked_doors_as_he_becomes_another_room() {
    // The unlocked designations are the permanent's (709.5c), not part of what's copied or of
    // what a copy effect replaces: a door he unlocked as one Room is unlocked as the next one he
    // becomes, whose own doors may be locked.
    cr!("709.5", "709.5c", "707.2", "707.9b");
    interp!("room-copy-exceptions-belong-to-no-door");
    let mut t = TestGame::new(2);
    let man = absorbing_man(&mut t);
    let looks = |t: &TestGame| {
        let c = &t.obj_now(man).chars;
        let has = |text: &str| c.abilities.iter().any(|a| a.text.contains(text));
        let doors = [
            has("draw a card"),
            has("6/6 black Demon"),
            has("have convoke"),
            has("untap step"),
        ];
        let cost = c.mana_cost.as_ref().map_or(0, |m| m.mana_value());
        (c.name.to_string(), i64::from(cost), c.colors, doors)
    };
    let name = || "Absorbing Man".to_string();
    let none = [false; 4];
    assert_eq!(looks(&t), (name(), 0, ColorSet::NONE, none));
    unlock(&mut t, man, 0);
    let black = colors(&[Color::Black]);
    assert_eq!(looks(&t), (name(), 3, black, [true, false, false, false]));
    // On P0's next turn he becomes a copy of a Room with both doors locked.
    let theater = t.battlefield(P0, THEATER);
    t.advance_to(P1, Step::Upkeep);
    t.answer_targets(P0, &[obj(theater)]);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    t.g.recompute();
    assert!(t.obj_now(theater).chars.name.is_empty());
    let white = colors(&[Color::White]);
    assert_eq!(looks(&t), (name(), 4, white, [false, false, true, false]));
    // The other one is still locked, and can be unlocked.
    unlock(&mut t, man, 1);
    assert_eq!(looks(&t), (name(), 7, white, [false, false, true, true]));
}
