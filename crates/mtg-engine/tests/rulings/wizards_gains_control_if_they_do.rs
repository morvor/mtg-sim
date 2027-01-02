//! "That player gains control of Kain. If they do, ..." (Kain, Traitorous Dragoon) and "target
//! opponent gains control of Yes Man. When they do, ..." ask whether that player got control they
//! didn't have. Jess Dunks, May 24 and 27, 2026
//! (https://bsky.app/profile/wotcjess.bsky.social/post/3mmmlrgioqk2c and .../3mmsmi5oidc2q): "The
//! "If they do" here is looking for that player to actually gain control of Kain from another
//! player".

use crate::r_s01_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn library(t: &mut TestGame) {
    for _ in 0..8 {
        t.library_top(P0, "Island");
    }
}

/// Whether each of P0's Treasures is tapped.
fn treasures(t: &TestGame) -> Vec<bool> {
    (t.g.permanents_controlled_by(P0).into_iter())
        .filter(|o| t.obj_now(*o).chars.has_subtype("Treasure"))
        .map(|o| t.obj_now(o).tapped)
        .collect()
}

#[test]
fn kains_second_trigger_finds_that_player_controlling_kain_already() {
    cr!("603.2d", "608.2c", "613.1b");
    interp!("gains-control-if-they-do-needs-a-change-of-control");
    // Felix Five-Boots makes Kain's ability trigger an additional time.
    supported("Kain, Traitorous Dragoon");
    supported("Felix Five-Boots");
    let mut t = TestGame::new(2);
    let kain = t.battlefield(P0, "Kain, Traitorous Dragoon");
    t.battlefield(P0, "Felix Five-Boots");
    library(&mut t);
    let hand = t.hand_size(P0);
    t.set_step(P0, Step::PrecombatMain);
    t.attack(&[(kain, Entity::Player(P1))], &[]);
    let damaged = t.life(P1);
    t.resolve_all();
    // Kain has dealt 2 damage. The first ability gives P1 control: two cards, two tapped
    // Treasures, 2 life lost. The second finds that P1 controls Kain, so P0 gets nothing more.
    assert_eq!((damaged, t.life(P1)), (18, 18), "{}", t.dump_log());
    assert_eq!(t.obj_now(kain).controller, P1);
    assert_eq!(t.hand_size(P0), hand + 2, "{}", t.dump_log());
    assert_eq!(treasures(&t), [true, true]);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn yes_man_given_twice_to_one_opponent_pays_once() {
    cr!("603.12", "613.1b");
    interp!("gains-control-if-they-do-needs-a-change-of-control");
    ruling!(
        "Yes Man, Personal Securitron",
        "that effect is part of a reflexive triggered ability that triggers only if the target opponent gains control of Yes Man."
    );
    // "{T}: Target opponent gains control of Yes Man. When they do, you draw two cards and put a
    // quest counter on Yes Man." Activated twice, untapped in between, both times at P1.
    supported("Yes Man, Personal Securitron");
    let mut t = TestGame::new(2);
    let yes_man = t.battlefield(P0, "Yes Man, Personal Securitron");
    library(&mut t);
    let hand = t.hand_size(P0);
    t.set_step(P0, Step::PrecombatMain);
    for _ in 0..2 {
        t.activate(P0, yes_man, 0, &[Entity::Player(P1)]).unwrap();
        t.g.untap(yes_man);
    }
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert_eq!(t.obj_now(yes_man).controller, P1);
    assert_eq!(t.hand_size(P0), hand + 2, "{}", t.dump_log());
    assert_eq!(t.counters(yes_man, "quest"), 1);
}
