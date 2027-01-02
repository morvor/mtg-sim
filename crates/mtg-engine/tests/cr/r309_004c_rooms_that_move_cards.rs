//! CR 309.4c: the room abilities that draw and cast (Mad Wizard's Lair, the last room of
//! Dungeon of the Mad Mage), discard and sacrifice (Oubliette, of Tomb of Annihilation), and
//! put a creature card found in the library onto the battlefield (Throne of the Dead Three,
//! the last room of Undercity).

use crate::r300_common::*;
use mtg_engine::ability::*;
use mtg_engine::decision::Answer;
use mtg_engine::dungeons;
use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::reveal;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const MAD_MAGE: &str = "Dungeon of the Mad Mage";
const TOMB: &str = "Tomb of Annihilation";
const UNDERCITY: &str = "Undercity";

/// The name of a room of the dungeon `d` and its effect, if its ability compiles.
fn room(o: &mtg_engine::object::GameObject, room: usize) -> Option<(String, String)> {
    let mark = format!("{}{room}>", dungeons::ROOM);
    let card = o.card.as_ref()?;
    let texts = card.front().chars.abilities.iter().filter_map(|a| {
        let AbilityKind::Triggered(t) = &a.kind else {
            return None;
        };
        matches!(&t.trigger, TriggerCond::Custom(n) if n.starts_with(&mark)).then_some(&a.text)
    });
    let texts: Vec<_> = texts.collect();
    let [text] = texts.as_slice() else {
        return None;
    };
    let (name, effect) = text.split_once(" — ")?;
    Some((name.to_string(), effect.to_string()))
}

/// A game of `n` players where P0 owns this dungeon card outside the game.
fn owning(n: usize, dungeon: &str) -> TestGame {
    let mut t = TestGame::new(n);
    let card = (*mtg_engine::card::card(dungeon)).clone();
    t.custom(P0, card, Zone::Outside(P0));
    t
}

/// P0 ventures into the dungeon they own, along the arrow that leads to the room `to`.
fn venture_to(t: &mut TestGame, to: &str) {
    let name = |t: &TestGame, d: ObjectId, r: usize| room(t.obj(d), r).unwrap().0;
    let at = dungeons::marker(&t.g, P0);
    let dungeon = at.map_or_else(|| t.g.player(P0).sideboard[0], |(d, _)| d);
    if let Some((d, at)) = at {
        let rooms = dungeons::rooms(t.obj(d));
        let leads = rooms.iter().find(|(i, _)| *i == at).unwrap().1.clone();
        if leads.len() > 1 {
            let i = leads.iter().position(|l| name(t, d, *l) == to).unwrap();
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
        }
    }
    if t.obj(dungeon).chars.name == UNDERCITY {
        let e = mtg_engine::kwa::venture::venture_into(UNDERCITY);
        run_effect(t, P0, None, e, &[]);
    } else {
        keyword_action(t, P0, KeywordAction::Venture, 1);
    }
    let (d, r) = dungeons::marker(&t.g, P0).unwrap();
    assert_eq!(name(t, d, r), to);
}

fn names(t: &TestGame, ids: &[ObjectId]) -> Vec<String> {
    let mut v: Vec<String> = ids
        .iter()
        .map(|o| t.obj(*o).chars.name.to_string())
        .collect();
    v.sort();
    v
}

/// Resolves the room's ability, and says what objects P0 chose among meanwhile (each choice's
/// candidates, and the least and the most that could be chosen).
fn resolve_room(t: &mut TestGame) -> Vec<(Vec<String>, u32, u32)> {
    t.settle();
    let from = t.asked().len();
    t.resolve();
    t.offered_since(from)
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } => {
                assert_eq!(p, P0);
                let ids: Vec<ObjectId> = candidates.iter().filter_map(|e| e.object()).collect();
                Some((names(t, &ids), min, max))
            }
            _ => None,
        })
        .collect()
}

/// The names of the cards revealed this turn since the first `from` events, and whether P0's
/// library was shuffled.
fn revealed(t: &TestGame, from: usize) -> (Vec<String>, bool) {
    let events = &t.g.turn_events[from..];
    let ids = events.iter().filter_map(|e| match e {
        Event::Custom { name, obj, .. } if name.as_str() == reveal::REVEALED => *obj,
        _ => None,
    });
    let shuffled = events
        .iter()
        .any(|e| matches!(e, Event::Shuffled { player, .. } if *player == P0));
    (names(t, &ids.collect::<Vec<_>>()), shuffled)
}

fn list(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn every_room_of_the_dungeons_players_venture_into_has_its_ability() {
    cr!("309.4c");
    for name in dungeons::STANDARD_DUNGEONS.into_iter().chain([UNDERCITY]) {
        let t = owning(2, name);
        let o = t.obj(t.g.player(P0).sideboard[0]);
        let rooms = dungeons::rooms(o);
        let printed = o.card.as_ref().unwrap().front().chars.rules_text.clone();
        assert!(rooms.len() >= 5, "{name}");
        for (i, _) in &rooms {
            let (room, effect) = room(o, *i).unwrap_or_else(|| panic!("{name}: room {i}"));
            assert!(
                printed.contains(&format!("{room} — {effect}")),
                "{name}: {room}"
            );
        }
    }
}

/// P0 goes through Dungeon of the Mad Mage to its last room, whose ability is on the stack.
fn to_mad_wizards_lair(t: &mut TestGame) {
    for to in [
        "Yawning Portal",
        "Dungeon Level",
        "Goblin Bazaar",
        "Lost Level",
        "Muiral's Graveyard",
        "Deep Mines",
    ] {
        venture_to(t, to);
        t.resolve_all();
    }
    // "You gain 1 life.", "Create a Treasure token.", "Create two 1/1 black Skeleton creature
    // tokens."; the scries left the library as it was.
    assert_eq!(t.life(P0), 21);
    assert_eq!(t.named_on_battlefield("Treasure Token").len(), 1);
    assert_eq!(t.named_on_battlefield("Skeleton Token").len(), 2);
    venture_to(t, "Mad Wizard's Lair");
}

#[test]
fn mad_wizards_lair_draws_three_cards_and_one_of_them_may_be_cast_free() {
    cr!("309.4c", "309.6", "309.7", "608.2g", "118.9", "701.20a");
    ruling!(
        "Nadaar, Selfless Paladin",
        "Once you resolve the last room ability of a dungeon, that dungeon is now completed and is removed from the game."
    );
    let mut t = owning(3, MAD_MAGE);
    // In P0's hand before, and below the three cards drawn.
    let dragon = t.hand(P0, "Shivan Dragon");
    let fourth = t.library_top(P0, "Air Elemental");
    let bolt = t.library_top(P0, "Lightning Bolt");
    let forest = t.library_top(P0, "Forest");
    let angel = t.library_top(P0, "Serra Angel");
    let hand = t.hand_size(P0);
    // In another player's turn, with no mana and an ability resolving: only this ability lets
    // P0 cast a creature spell now.
    t.set_step(P1, Step::PrecombatMain);
    to_mad_wizards_lair(&mut t);
    t.settle();
    let from = t.g.turn_events.len();
    t.answer_choose_moved(P0, &[Entity::Object(angel)]);
    // One of the cards drawn, or none: not the land card (it can't be cast), and not a card
    // that was in the hand before.
    assert_eq!(
        resolve_room(&mut t),
        [(list(&["Lightning Bolt", "Serra Angel"]), 0, 1)]
    );
    let drawn = ["Forest", "Lightning Bolt", "Serra Angel"];
    assert_eq!(revealed(&t, from), (list(&drawn), false));
    // The spell is on the stack; the room's ability has left it, so the dungeon is completed
    // and gone.
    assert_eq!(t.stack_len(), 1);
    assert_eq!(names(&t, &t.g.stack.clone()), ["Serra Angel"]);
    assert_eq!(dungeons::marker(&t.g, P0), None);
    assert_eq!(t.g.player(P0).dungeons_completed, 1);
    t.resolve_all();
    assert!(t.on_battlefield(angel));
    assert_eq!(t.obj_now(angel).controller, P0);
    // The other two stay in the hand, the fourth card in the library.
    assert_eq!(t.hand_size(P0), hand + 2);
    for c in [bolt, forest, dragon] {
        assert_eq!(t.zone(c), Zone::Hand(P0));
    }
    assert_eq!(t.zone(fourth), Zone::Library(P0));
    assert_eq!(t.named_on_battlefield("Treasure Token").len(), 1);
}

#[test]
fn mad_wizards_lair_lets_no_card_be_cast_later() {
    cr!("608.2g", "101.3");
    let mut t = owning(2, MAD_MAGE);
    let bolt = t.library_top(P0, "Lightning Bolt");
    let forest = t.library_top(P0, "Forest");
    let ornithopter = t.library_top(P0, "Ornithopter");
    t.set_step(P0, Step::PrecombatMain);
    to_mad_wizards_lair(&mut t);
    t.settle();
    // P0 casts none of them.
    t.answer_choose(P0, &[]);
    assert_eq!(
        resolve_room(&mut t),
        [(list(&["Lightning Bolt", "Ornithopter"]), 0, 1)]
    );
    assert_eq!(t.stack_len(), 0);
    for c in [bolt, forest, ornithopter] {
        assert_eq!(t.zone(c), Zone::Hand(P0));
    }
    // Once the ability has resolved, they're cast for their costs, like any other card.
    let treasure = t.named_on_battlefield("Treasure Token")[0];
    t.g.sacrifice(treasure, P0);
    t.settle();
    let now = t.g.current(bolt);
    assert!(t.cast(P0, now).target(P1).try_go().is_err());
    // Only land cards: nothing to choose, and they're drawn and revealed all the same.
    let mut t = owning(2, MAD_MAGE);
    for land in ["Forest", "Island", "Swamp"] {
        t.library_top(P0, land);
    }
    to_mad_wizards_lair(&mut t);
    let (hand, from) = (t.hand_size(P0), t.g.turn_events.len());
    assert_eq!(resolve_room(&mut t), []);
    let drawn = ["Forest", "Island", "Swamp"];
    assert_eq!(revealed(&t, from), (list(&drawn), false));
    assert_eq!((t.hand_size(P0), t.stack_len()), (hand + 3, 0));
}

/// P0 is in Tomb of Annihilation's first room ("Each player loses 1 life."), then moves on to
/// Oubliette, whose ability is on the stack.
fn to_oubliette(t: &mut TestGame) {
    venture_to(t, "Trapped Entry");
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (19, 19));
    venture_to(t, "Oubliette");
}

#[test]
fn oubliette_discards_a_card_and_sacrifices_a_creature_an_artifact_and_a_land() {
    cr!("309.4c", "701.9b", "701.21a", "608.2c");
    let mut t = owning(2, TOMB);
    let shock = t.hand(P0, "Shock");
    let island = t.hand(P0, "Island");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let thopter = t.battlefield(P0, "Ornithopter");
    let ring = t.battlefield(P0, "Sol Ring");
    let (forest, mountain) = (t.battlefield(P0, "Forest"), t.battlefield(P0, "Mountain"));
    let anthem = t.battlefield(P0, "Glorious Anthem");
    // Another player's permanents and cards are of no use.
    for c in ["Hill Giant", "Mox Ruby", "Plains"] {
        t.battlefield(P1, c);
    }
    let theirs = t.hand_size(P1);
    to_oubliette(&mut t);
    // Of two cards, P0 discards the one they choose; of the permanents of each kind, they
    // sacrifice the one they choose, and one permanent isn't two of them.
    for c in [shock, thopter, ring, mountain] {
        t.answer_choose_moved(P0, &[Entity::Object(c)]);
    }
    let asked = resolve_room(&mut t);
    assert_eq!(
        asked,
        [
            (list(&["Island", "Shock"]), 1, 1),
            (list(&["Grizzly Bears", "Ornithopter"]), 1, 1),
            (list(&["Sol Ring"]), 1, 1),
            (list(&["Forest", "Mountain"]), 1, 1),
        ]
    );
    for c in [shock, thopter, ring, mountain] {
        assert_eq!(t.zone(c), Zone::Graveyard(P0));
    }
    assert_eq!(t.zone(island), Zone::Hand(P0));
    for c in [bears, forest, anthem] {
        assert!(t.on_battlefield(c));
    }
    assert_eq!(t.hand_size(P1), theirs);
    for c in ["Hill Giant", "Mox Ruby", "Plains"] {
        assert_eq!(t.named_on_battlefield(c).len(), 1);
    }
}

#[test]
fn oubliette_takes_as_much_as_it_can() {
    cr!("609.3");
    ruling!(
        "Catch // Release",
        "If you control an artifact creature, a nonartifact creature, and no other artifacts or creatures, you must sacrifice both permanents."
    );
    // An artifact creature, a creature, no other artifact and no land, and an empty hand.
    let mut t = owning(2, TOMB);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let thopter = t.battlefield(P0, "Ornithopter");
    to_oubliette(&mut t);
    assert_eq!(
        resolve_room(&mut t),
        [
            (list(&["Grizzly Bears"]), 1, 1),
            (list(&["Ornithopter"]), 1, 1)
        ]
    );
    for c in [bears, thopter] {
        assert_eq!(t.zone(c), Zone::Graveyard(P0));
    }
    // Only a land, and a card in hand.
    let mut t = owning(2, TOMB);
    let island = t.hand(P0, "Island");
    let forest = t.battlefield(P0, "Forest");
    to_oubliette(&mut t);
    resolve_room(&mut t);
    assert_eq!(t.zone(island), Zone::Graveyard(P0));
    assert_eq!(t.zone(forest), Zone::Graveyard(P0));
}

/// P0 goes through Undercity to a room before its last one.
fn to_catacombs(t: &mut TestGame) {
    for to in ["Secret Entrance", "Lost Well", "Stash", "Catacombs"] {
        venture_to(t, to);
        t.resolve_all();
    }
    // "Create a Treasure token.", "Create a 4/1 black Skeleton creature token with menace."
    assert_eq!(t.named_on_battlefield("Treasure Token").len(), 1);
    assert_eq!(t.named_on_battlefield("Skeleton Token").len(), 1);
}

#[test]
fn throne_of_the_dead_three_finds_a_creature_among_ten_cards() {
    cr!("309.4c", "122.1a", "702.11b", "611.2a", "701.24a");
    let mut t = owning(2, UNDERCITY);
    t.set_step(P0, Step::PrecombatMain);
    to_catacombs(&mut t);
    // The eleventh card from the top isn't revealed.
    let dragon = t.library_top(P0, "Shivan Dragon");
    for c in [
        "Forest",
        "Shock",
        "Sol Ring",
        "Glorious Anthem",
        "Counterspell",
        "Forest",
        "Island",
    ] {
        t.library_top(P0, c);
    }
    let bears = t.library_top(P0, "Grizzly Bears");
    let angel = t.library_top(P0, "Serra Angel");
    t.library_top(P0, "Mox Ruby");
    venture_to(&mut t, "Throne of the Dead Three");
    t.settle();
    let (library, from) = (t.library_size(P0), t.g.turn_events.len());
    t.answer_choose_moved(P0, &[Entity::Object(angel)]);
    // They choose one of the creature cards, not whether to.
    assert_eq!(
        resolve_room(&mut t),
        [(list(&["Grizzly Bears", "Serra Angel"]), 1, 1)]
    );
    let top = [
        "Counterspell",
        "Forest",
        "Forest",
        "Glorious Anthem",
        "Grizzly Bears",
        "Island",
        "Mox Ruby",
        "Serra Angel",
        "Shock",
        "Sol Ring",
    ];
    // The other cards stay in the library, which is shuffled.
    assert_eq!(revealed(&t, from), (list(&top), true));
    assert_eq!(t.library_size(P0), library - 1);
    for c in [bears, dragon] {
        assert_eq!(t.zone(c), Zone::Library(P0));
    }
    // Serra Angel, 4/4, with three +1/+1 counters and hexproof.
    assert!(t.on_battlefield(angel));
    assert_eq!(t.obj_now(angel).controller, P0);
    assert_eq!(t.counters(angel, "+1/+1"), 3);
    assert_eq!(t.pt(angel), (7, 7));
    assert_eq!(t.g.player(P0).dungeons_completed, 1);
    // Hexproof until P0's next turn: until then an opponent can't target the Angel.
    let angel = t.g.current(angel);
    t.lands(P1, "Mountain", 2);
    let shocks = [t.hand(P1, "Shock"), t.hand(P1, "Shock")];
    let shock = |t: &mut TestGame, turn: PlayerId, step: Step, i: usize| {
        t.advance_to(turn, step);
        let from = t.asked().len();
        t.cast(P1, shocks[i]).target(P0).go();
        t.resolve_all();
        let offered = t
            .offered_since(from)
            .into_iter()
            .find_map(|(_, d)| match d {
                Decision::ChooseTargets { candidates, .. } => Some(candidates),
                _ => None,
            });
        offered.unwrap().contains(&Entity::Object(angel))
    };
    assert!(!shock(&mut t, P1, Step::End, 0));
    assert!(shock(&mut t, P0, Step::Upkeep, 1));
    // The counters stay.
    assert_eq!(t.pt(angel), (7, 7));
}

#[test]
fn throne_of_the_dead_three_without_a_creature_card_only_shuffles() {
    cr!("609.3", "701.24a");
    let mut t = owning(2, UNDERCITY);
    to_catacombs(&mut t);
    t.library_top(P0, "Shivan Dragon");
    for _ in 0..10 {
        t.library_top(P0, "Shock");
    }
    venture_to(&mut t, "Throne of the Dead Three");
    let (library, from) = (t.library_size(P0), t.g.turn_events.len());
    let permanents = t.g.battlefield.len();
    assert_eq!(resolve_room(&mut t), []);
    assert_eq!(revealed(&t, from), (list(&["Shock"; 10]), true));
    assert_eq!(t.library_size(P0), library);
    assert_eq!(t.g.battlefield.len(), permanents);
}
