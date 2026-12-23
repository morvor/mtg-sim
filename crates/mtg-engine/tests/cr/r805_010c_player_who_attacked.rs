//! CR 508.3e, 805.10a: with shared team turns both members of the active team are attacking
//! players, but "whenever [a player] attacks [you]" triggers once for each player who does,
//! and "that player" (or "that attacking player") is that one, not a member of the
//! attacking team its controller chooses (as for "the attacking player" with nothing to
//! fix it, CR 805.10c). In these games P0 and P1 attack P2 and P3.

use super::r506_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn thg() -> TestGame {
    TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]))
}

fn life_lost(t: &TestGame, p: PlayerId) -> u32 {
    t.g.history.life_lost.get(&p).copied().unwrap_or(0)
}

/// Whether `p` was asked to choose between players.
fn asked_for_a_player(t: &TestGame, p: PlayerId) -> bool {
    t.asked().iter().any(|(q, d)| {
        *q == p
            && matches!(d, Decision::ChooseEntities { candidates, .. }
                if candidates.iter().any(|e| matches!(e, Entity::Player(_))))
    })
}

/// Creatures of the named controllers attack as given; what triggered has resolved.
fn attack(t: &mut TestGame, attackers: &[(PlayerId, Entity)]) {
    let decl: Vec<(ObjectId, Entity)> = attackers
        .iter()
        .map(|(p, e)| (t.battlefield(*p, "Grizzly Bears"), *e))
        .collect();
    t.set_step(P0, Step::BeginningOfCombat);
    declare(t, &decl);
    go_to(t, Step::DeclareAttackers);
    t.resolve_all();
}

/// P2 controls Emberwilde Captain and is the monarch; P0 holds three cards and P1 one.
fn captain() -> TestGame {
    let mut t = thg();
    t.enter(P2, "Emberwilde Captain");
    t.resolve_all();
    for _ in 0..3 {
        t.hand(P0, "Island");
    }
    t.hand(P1, "Island");
    t
}

#[test]
fn emberwilde_captain_damages_the_teammate_who_attacked() {
    cr!("508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    ruling!(
        "Emberwilde Captain",
        "The player who attacked you will be dealt damage"
    );
    // "Whenever an opponent attacks you while you're the monarch, this creature deals damage
    // to that player equal to the number of cards in their hand."
    let mut t = captain();
    attack(
        &mut t,
        &[(P1, Entity::Player(P2)), (P0, Entity::Player(P3))],
    );
    assert_eq!((life_lost(&t, P0), life_lost(&t, P1)), (0, 1));
    assert!(!asked_for_a_player(&t, P2), "P1 is the one who attacked P2");
}

#[test]
fn emberwilde_captain_triggers_for_each_teammate_who_attacked() {
    cr!("508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    ruling!(
        "Emberwilde Captain",
        "Emberwilde Captain's last ability triggers once for each player who attacks you"
    );
    let mut t = captain();
    attack(
        &mut t,
        &[
            (P0, Entity::Player(P2)),
            (P1, Entity::Player(P2)),
            (P1, Entity::Player(P2)),
        ],
    );
    assert_eq!((life_lost(&t, P0), life_lost(&t, P1)), (3, 1));
}

#[test]
fn curse_of_shallow_graves_asks_the_player_who_attacked() {
    cr!("508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    // "Whenever a player attacks enchanted player with one or more creatures, that attacking
    // player may create a tapped 2/2 black Zombie creature token."
    let mut t = thg();
    let curse = t.battlefield(P3, "Curse of Shallow Graves");
    t.g.obj_mut(curse).attached_to = Some(Entity::Player(P2));
    t.answer_yes(P1, true);
    attack(&mut t, &[(P1, Entity::Player(P2))]);
    let zombies = t.named_on_battlefield("Zombie Token");
    assert_eq!(zombies.len(), 1);
    assert_eq!(t.obj_now(zombies[0]).controller, P1);
    assert!(!asked_for_a_player(&t, P3));
}

#[test]
fn archnemesis_moves_to_the_player_who_attacked() {
    cr!("508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    // "Whenever a player attacks you, you may attach this Aura to that player."
    let mut t = thg();
    let aura = t.battlefield(P2, "Archnemesis");
    t.g.obj_mut(aura).attached_to = Some(Entity::Player(P0));
    t.answer_yes(P2, true);
    attack(
        &mut t,
        &[(P1, Entity::Player(P2)), (P0, Entity::Player(P3))],
    );
    assert_eq!(t.obj_now(aura).attached_to, Some(Entity::Player(P1)));
}

#[test]
fn combat_calligraphers_inkling_goes_to_the_player_who_attacked() {
    cr!("508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    // Combat Calligrapher: "Whenever a player attacks one of your opponents, that attacking
    // player creates a tapped 2/1 white and black Inkling creature token with flying that's
    // attacking that opponent." P0 controls it; the teammate P1 attacks.
    let mut t = thg();
    t.battlefield(P0, "Combat Calligrapher");
    attack(&mut t, &[(P1, Entity::Player(P3))]);
    let inklings = t.named_on_battlefield("Inkling Token");
    assert_eq!(inklings.len(), 1);
    assert_eq!(t.obj_now(inklings[0]).controller, P1);
    assert!(!asked_for_a_player(&t, P0));
}

#[test]
fn jolene_triggers_once_for_each_player_who_attacked() {
    cr!("508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    // "Whenever a player attacks one or more of your opponents, that attacking player
    // creates a Treasure token. If you would create one or more Treasure tokens, instead
    // create those tokens plus an additional Treasure token." P0 controls Jolene: P1 gets
    // one Treasure for attacking both opponents, and P0 two for attacking one.
    let treasures = |t: &TestGame, p: PlayerId| {
        t.named_on_battlefield("Treasure Token")
            .into_iter()
            .filter(|o| t.obj_now(*o).controller == p)
            .count()
    };
    let mut t = thg();
    t.battlefield(P0, "Jolene, the Plunder Queen");
    attack(
        &mut t,
        &[(P1, Entity::Player(P2)), (P1, Entity::Player(P3))],
    );
    assert_eq!((treasures(&t, P0), treasures(&t, P1)), (0, 1));
    assert!(!asked_for_a_player(&t, P0));

    let mut t = thg();
    t.battlefield(P0, "Jolene, the Plunder Queen");
    attack(
        &mut t,
        &[
            (P0, Entity::Player(P2)),
            (P1, Entity::Player(P2)),
            (P1, Entity::Player(P3)),
        ],
    );
    assert_eq!((treasures(&t, P0), treasures(&t, P1)), (2, 1));
}

#[test]
fn cunning_rhetoric_exiles_from_the_library_of_the_player_who_attacked() {
    cr!("508.3b", "508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    // "Whenever an opponent attacks you and/or one or more planeswalkers you control, exile
    // the top card of that player's library."
    let mut t = thg();
    t.battlefield(P2, "Cunning Rhetoric");
    let walker = t.battlefield(P2, "Gideon Jura");
    let (a, b) = (t.library_size(P0), t.library_size(P1));
    attack(
        &mut t,
        &[
            (P1, Entity::Player(P2)),
            (P1, Entity::Object(walker)),
            (P0, Entity::Player(P3)),
        ],
    );
    assert_eq!((t.library_size(P0), t.library_size(P1)), (a, b - 1));

    let mut t = thg();
    t.battlefield(P2, "Cunning Rhetoric");
    let walker = t.battlefield(P2, "Gideon Jura");
    let (a, b) = (t.library_size(P0), t.library_size(P1));
    attack(
        &mut t,
        &[(P1, Entity::Player(P2)), (P0, Entity::Object(walker))],
    );
    assert_eq!((t.library_size(P0), t.library_size(P1)), (a - 1, b - 1));
}

#[test]
fn oath_of_kaya_damages_the_player_who_attacked_the_planeswalker() {
    cr!("508.3b", "508.3e", "805.10a");
    interp!("attacking-player-with-shared-team-turns");
    ruling!(
        "Oath of Kaya",
        "triggers once for each of those attacked planeswalkers"
    );
    // "Whenever an opponent attacks a planeswalker you control with one or more creatures,
    // Oath of Kaya deals 2 damage to that player and you gain 2 life."
    let mut t = thg();
    t.battlefield(P2, "Oath of Kaya");
    let gideon = t.battlefield(P2, "Gideon Jura");
    let jace = t.battlefield(P2, "Jace Beleren");
    attack(
        &mut t,
        &[
            (P0, Entity::Player(P2)),
            (P1, Entity::Object(gideon)),
            (P1, Entity::Object(gideon)),
            (P1, Entity::Object(jace)),
        ],
    );
    assert_eq!((life_lost(&t, P0), life_lost(&t, P1)), (0, 4));
}
