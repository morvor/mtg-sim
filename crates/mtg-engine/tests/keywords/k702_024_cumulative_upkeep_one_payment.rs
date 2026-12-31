//! CR 702.24a: a cumulative upkeep is one cost, paid at once for all the age counters. What it
//! has one player gain, create or get is one event, though a player or permanent is chosen for
//! each age counter (register `a-costs-instructions-are-separate-events`,
//! `for-each-tokens-counters-life-one-event`; Wall of Shards with Archangel of Thune is in
//! `tests/rulings/no_mercy_combat_and_permanents.rs`).

use crate::common_k702_011_017::assert_supported;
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
