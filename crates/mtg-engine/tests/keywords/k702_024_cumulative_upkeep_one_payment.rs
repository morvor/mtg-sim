//! CR 702.24a: a cumulative upkeep is one cost, paid at once for all the age counters. What it
//! has one player gain, create or get is one event, though a player or permanent is chosen for
//! each age counter, and "draw a card" or "flip a coin" for three of them is drawing or flipping
//! three (register `a-costs-instructions-are-separate-events`,
//! `for-each-tokens-counters-life-one-event`,
//! `drawing-once-for-each-age-counter-is-drawing-multiple-cards`; Wall of Shards with Archangel
//! of Thune is in `tests/rulings/no_mercy_combat_and_permanents.rs`).

use crate::common_k702_011_017::assert_supported;
use mtg_engine::events::Event;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's `name` with `age` age counters after the one its next upkeep adds; P0 pays, choosing
/// `choices` in turn. Returns whether it's still there.
fn pay(t: &mut TestGame, name: &str, age: u32, choices: &[Entity]) -> bool {
    assert_supported(name);
    let it = t.battlefield(P0, name);
    if age > 1 {
        t.g.add_counters(Entity::Object(it), "age", age - 1, None);
    }
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.answer_yes(P0, true);
    for c in choices {
        t.answer_choose(P0, &[*c]);
    }
    t.resolve_all();
    t.on_battlefield(it)
}

#[test]
fn counters_chosen_for_each_age_counter_are_one_placement_on_each_creature() {
    cr!("702.24a", "118.1", "614.5", "614.1a");
    interp!("a-costs-instructions-are-separate-events");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Sheltering Ancient",
        "you can also choose the same creature multiple times"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Hardened Scales");
    let bears = [0, 1].map(|_| t.battlefield(P1, "Grizzly Bears"));
    let [a, b] = bears.map(Entity::Object);
    assert!(pay(&mut t, "Sheltering Ancient", 3, &[a, b, a]));
    assert_eq!(bears.map(|o| t.counters(o, "+1/+1")), [3, 2]);
}

#[test]
fn tokens_chosen_for_each_age_counter_are_one_creation_for_each_player() {
    cr!("702.24a", "118.1", "614.5", "111.2");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Varchild's War-Riders",
        "you can put the Survivor tokens onto the battlefield under the control of different players"
    );
    let mut t = TestGame::new(3);
    for p in [P1, P2] {
        t.battlefield(p, "Peregrin Took");
    }
    let [a, b] = [P1, P2].map(Entity::Player);
    assert!(pay(&mut t, "Varchild's War-Riders", 3, &[a, b, a]));
    let of = |p: PlayerId, name: &str| {
        let all = t.named_on_battlefield(name).into_iter();
        all.filter(|o| t.obj_now(*o).controller == p).count()
    };
    let made = [P1, P2].map(|p| (of(p, "Survivor Token"), of(p, "Food Token")));
    assert_eq!(made, [(2, 1), (1, 1)], "{}", t.dump_log());
}

#[test]
fn a_creature_that_cant_get_counters_isnt_chosen_for_any_age_counter() {
    cr!("118.3", "702.24a", "122.1");
    ruling!(
        "Tatterkite",
        "You can't pay a cost that includes putting a counter on Tatterkite."
    );
    for (age, bears) in [(1, false), (3, false), (3, true)] {
        let mut t = TestGame::new(2);
        let kite = Entity::Object(t.battlefield(P1, "Tatterkite"));
        let bears = bears.then(|| t.battlefield(P1, "Grizzly Bears"));
        let kept = pay(&mut t, "Sheltering Ancient", age, &[kite; 3]);
        assert_eq!(kept, bears.is_some(), "{age}: {}", t.dump_log());
        if let Some(bears) = bears {
            assert_eq!(t.counters(bears, "+1/+1"), age);
        }
    }
}

#[test]
fn an_opponent_who_cant_gain_life_isnt_chosen_to_gain_it() {
    cr!("119.7", "118.3", "702.24a");
    ruling!(
        "Stigma Lasher",
        "If a cost includes having that player gain life"
    );
    for players in [3, 2] {
        let mut t = TestGame::new(players);
        let lasher = t.battlefield(P0, "Stigma Lasher");
        t.g.deal_damage(lasher, Entity::Player(P1), 2, false);
        t.g.flush_events();
        t.settle();
        t.resolve_all();
        assert!(t.g.cant_gain_life(P1));
        // P0 would choose P1, who can't be chosen.
        let asked = [Entity::Player(P1), Entity::Player(P1)];
        let kept = pay(&mut t, "Wall of Shards", 2, &asked);
        assert_eq!(kept, players == 3, "{}", t.dump_log());
        assert_eq!(t.life(P1), 18);
        if kept {
            assert_eq!(t.life(P2), 22);
        }
    }
}

#[test]
fn a_coin_for_each_age_counter_is_flipping_that_many_at_once() {
    cr!("702.24a", "705.1", "705.2");
    interp!("a-costs-instructions-are-separate-events");
    ruling!(
        "Karplusan Minotaur",
        "you either flip a number of coins equal to the number of age counters on it"
    );
    ruling!(
        "Edgar, King of Figaro",
        "If an effect tells you to flip multiple coins at once and you haven't flipped one or more coins already during that turn"
    );
    assert_supported("Edgar, King of Figaro");
    // Edgar makes P0 win the first flips of the turn: all three, which would come up tails.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Edgar, King of Figaro");
    t.g.dice.loaded_coins.extend([false, false, false]);
    assert!(pay(&mut t, "Karplusan Minotaur", 3, &[]));
    let flips = t.turn_events.iter().chain(&t.g.events);
    let won: Vec<bool> = flips
        .filter_map(|e| match e {
            Event::CoinFlipped { won, heads, .. } => Some(*won && *heads),
            _ => None,
        })
        .collect();
    assert_eq!(won, [true, true, true], "{}", t.dump_log());
}

#[test]
fn a_card_drawn_for_each_age_counter_is_drawing_that_many() {
    cr!("702.24a", "121.2", "614.6");
    interp!("drawing-once-for-each-age-counter-is-drawing-multiple-cards");
    ruling!(
        "Alms Collector",
        "watches for one “draw” that instructs a player to draw multiple cards"
    );
    assert_supported("Alms Collector");
    // P1's Alms Collector replaces drawing two or more cards with one for each of them.
    for age in [1, 3] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Alms Collector");
        assert!(pay(&mut t, "Psychic Vortex", age, &[]));
        let hands = [P0, P1].map(|p| t.hand_size(p));
        // (P1 drew a card in their own turn before.)
        let drawn = [1, 1 + usize::from(age > 1)];
        assert_eq!(hands, drawn, "{age}: {}", t.dump_log());
    }
}

#[test]
fn the_cards_put_back_for_all_age_counters_leave_the_graveyard_at_once() {
    cr!("702.24a", "603.2c", "401.4");
    interp!("a-costs-instructions-are-separate-events");
    ruling!(
        "Jötun Grunt",
        "you may choose a different graveyard for each age counter"
    );
    ruling!(
        "Desecrated Tomb",
        "no matter how many cards left your graveyard"
    );
    assert_supported("Desecrated Tomb");
    // The third age counter needs two cards of one graveyard too: six cards, five of them P0's
    // or three of each player's, aren't enough.
    for (ours, theirs) in [(4, 2), (5, 1), (3, 3)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Desecrated Tomb");
        let cards: Vec<ObjectId> = (0..ours).map(|_| t.graveyard(P0, "Memnite")).collect();
        let others: Vec<ObjectId> = (0..theirs).map(|_| t.graveyard(P1, "Craw Wurm")).collect();
        let library = t.library_size(P0);
        let choices = [&cards[..2], &others[..], &cards[2..]];
        let payable = choices.iter().all(|two| two.len() == 2);
        let it = t.battlefield(P0, "Jötun Grunt");
        assert_supported("Jötun Grunt");
        t.g.add_counters(Entity::Object(it), "age", 2, None);
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        t.answer_yes(P0, true);
        for two in choices {
            let two: Vec<Entity> = two.iter().map(|c| Entity::Object(*c)).collect();
            t.answer_choose(P0, &two);
        }
        t.resolve_all();
        assert_eq!(t.on_battlefield(it), payable, "{}", t.dump_log());
        // (The Giant itself goes to the graveyard when it's sacrificed.)
        let left = if payable { (0, 0) } else { (ours + 1, theirs) };
        assert_eq!((t.graveyard_size(P0), t.graveyard_size(P1)), left);
        let put_back = if payable { ours } else { 0 };
        assert_eq!(t.library_size(P0), library + put_back, "{}", t.dump_log());
        let bats = t.named_on_battlefield("Bat Token");
        assert_eq!(bats.len(), usize::from(payable), "{}", t.dump_log());
    }
}
