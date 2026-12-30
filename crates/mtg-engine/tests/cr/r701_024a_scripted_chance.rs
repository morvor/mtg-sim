//! What is left to chance in a scripted game ([`Agent::chance`]): the agent of the player it
//! happens to may say how it turns out, and only what could have happened is taken from it.

use mtg_engine::decision::{Agent, Answer, Chance, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;
use std::sync::{Arc, Mutex};

/// Answers what is left to chance with `says`, and nothing else.
struct Loaded {
    says: fn(&Game, &Chance) -> Option<Answer>,
}

impl Agent for Loaded {
    fn decide(&mut self, _: &Game, _: PlayerId, _: &Decision) -> Answer {
        Answer::Default
    }

    fn chance(&mut self, g: &Game, _: PlayerId, c: &Chance) -> Option<Answer> {
        (self.says)(g, c)
    }
}

fn entities(v: impl Iterator<Item = ObjectId>) -> Option<Answer> {
    Some(Answer::Entities(v.map(Entity::Object).collect()))
}

/// The library is in the order said, the top card first; an order that leaves a card out isn't
/// one of that library (CR 701.24a).
#[test]
fn a_stacked_shuffle() {
    cr!("701.24a");
    let shuffled = |says: fn(&Game, &Chance) -> Option<Answer>| {
        let mut t = TestGame::new(2);
        let soldier = t.battlefield(P0, "Soldier of Fortune");
        t.battlefield(P0, "Mountain");
        let mut sorted = t.g.player(P1).library.clone();
        sorted.sort_unstable();
        t.activate(P0, soldier, 0, &[Entity::Player(P1)]).unwrap();
        t.g.set_agent(P1, Box::new(Loaded { says }));
        t.resolve();
        let top_first: Vec<ObjectId> = t.g.player(P1).library.iter().rev().copied().collect();
        (sorted, top_first)
    };
    let (sorted, library) = shuffled(|_, c| match c {
        Chance::Shuffle { library } => {
            let mut v = library.clone();
            v.sort_unstable();
            entities(v.into_iter())
        }
        _ => None,
    });
    assert_eq!(library, sorted);
    let (sorted, mut library) = shuffled(|_, c| match c {
        Chance::Shuffle { library } => entities(library.iter().skip(1).copied()),
        _ => None,
    });
    library.sort_unstable();
    assert_eq!(library, sorted, "no card is lost");
}

/// The die shows the number said, if it has that many sides (CR 706.2).
#[test]
fn a_loaded_die() {
    cr!("706.2");
    let drawn = |says: fn(&Game, &Chance) -> Option<Answer>| {
        let mut t = TestGame::new(2);
        (0..4).for_each(|_| {
            t.battlefield(P0, "Island");
        });
        let spell = t.hand(P0, "Contact Other Plane");
        t.cast(P0, spell).go();
        t.g.set_agent(P0, Box::new(Loaded { says }));
        t.resolve();
        t.hand_size(P0)
    };
    // "20 | Scry 3, then draw three cards", "1-9 | Draw two cards."
    assert_eq!(
        drawn(|_, c| matches!(c, Chance::Die { sides: 20 }).then_some(Answer::Number(20))),
        3
    );
    assert_eq!(
        drawn(|_, c| matches!(c, Chance::Die { sides: 20 }).then_some(Answer::Number(1))),
        2
    );
    let n = drawn(|_, _| Some(Answer::Number(21)));
    assert!(n == 2 || n == 3, "rolled as if nothing had been said: {n}");
}

/// A coin comes up as said (CR 705.1); the player calls it by default, so what they win is
/// the same as what it shows or the opposite, never both.
#[test]
fn a_loaded_coin() {
    cr!("705.1");
    let kept = |says: fn(&Game, &Chance) -> Option<Answer>| {
        let mut t = TestGame::new(2);
        (0..3).for_each(|_| {
            t.battlefield(P0, "Mountain");
        });
        let spell = t.hand(P0, "Molten Birth");
        t.cast(P0, spell).go();
        t.g.set_agent(P0, Box::new(Loaded { says }));
        t.resolve();
        t.hand_size(P0) == 1
    };
    let heads = kept(|_, c| matches!(c, Chance::Coin).then_some(Answer::Bool(true)));
    let tails = kept(|_, c| matches!(c, Chance::Coin).then_some(Answer::Bool(false)));
    assert_ne!(heads, tails);
}

/// Cards discarded at random are those said, as many as the effect takes (CR 701.9b).
#[test]
fn a_random_discard() {
    cr!("701.9b");
    let mut t = TestGame::new(2);
    (0..2).for_each(|_| {
        t.battlefield(P0, "Swamp");
    });
    let spell = t.hand(P0, "Hymn to Tourach");
    let hand = ["Shock", "Forest", "Island", "Plains"].map(|n| t.hand(P1, n));
    t.cast(P0, spell).target(P1).go();
    t.g.set_agent(
        P1,
        Box::new(Loaded {
            says: |g, c| match c {
                Chance::Pick { from, n: 2 } => {
                    let named = |e: &&Entity| {
                        let o = e.object();
                        o.is_some_and(|o| ["Forest", "Plains"].contains(&&*g.obj(o).chars.name))
                    };
                    Some(Answer::Entities(
                        from.iter().filter(named).copied().collect(),
                    ))
                }
                _ => None,
            },
        }),
    );
    t.resolve();
    assert_eq!(t.g.player(P1).hand, vec![hand[0], hand[2]]);
}

/// "On the bottom of your library in a random order": the order said, the bottom card first.
#[test]
fn a_random_order_on_the_bottom() {
    cr!("701.20a");
    let mut t = TestGame::new(2);
    let bag = t.battlefield(P0, "Bag of Tricks");
    (0..5).for_each(|_| {
        t.battlefield(P0, "Forest");
    });
    // From the bottom up: the d8 shows a 2, so the Bears end the reveal.
    for n in ["Grizzly Bears", "Swamp", "Plains", "Island"] {
        t.library_top(P0, n);
    }
    t.activate(P0, bag, 0, &[]).unwrap();
    t.g.set_agent(
        P0,
        Box::new(Loaded {
            says: |g, c| match c {
                Chance::Die { sides: 8 } => Some(Answer::Number(2)),
                Chance::Bottom { cards } => {
                    let mut v = cards.clone();
                    v.sort_by_key(|o| g.obj(*o).chars.name.clone());
                    entities(v.into_iter())
                }
                _ => None,
            },
        }),
    );
    t.resolve();
    let library = &t.g.player(P0).library;
    let names: Vec<&str> = library
        .iter()
        .take(3)
        .map(|o| &*t.g.obj(*o).chars.name)
        .collect();
    assert_eq!(names, ["Island", "Plains", "Swamp"]);
    let bears =
        t.g.battlefield
            .iter()
            .any(|o| &*t.g.obj(*o).chars.name == "Grizzly Bears");
    assert!(bears);
}

/// Where a scripted game says which sources a player taps, no others pay for the spell, and
/// one that can't be paid for with them isn't cast (CR 601.2g, 118.3a).
#[test]
fn mana_from_the_sources_said() {
    cr!("601.2g", "118.3a");
    let mut t = TestGame::new(2);
    let [first, second] = ["Mountain", "Mountain"].map(|n| t.battlefield(P0, n));
    let shock = t.hand(P0, "Shock");
    let from = Arc::new(Mutex::new([(P0, vec![second])].into_iter().collect()));
    t.g.special.mana_from = Some(from.clone());
    t.cast(P0, shock).target(P1).go();
    assert!(t.g.obj(second).tapped && !t.g.obj(first).tapped);
    let another = t.hand(P0, "Shock");
    assert!(
        t.cast(P0, another).target(P1).try_go().is_err(),
        "the other Mountain isn't one of them"
    );
    from.lock().unwrap().insert(P0, vec![first]);
    assert_eq!(t.g.obj(another).zone, Zone::Hand(P0));
    t.cast(P0, another).target(P1).go();
    assert!(t.g.obj(first).tapped);
}
