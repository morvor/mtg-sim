//! "Whenever [a player] attacks [players or permanents] ..." triggers for each player who
//! attacks them (CR 508.3e, 603.2c): with shared team turns both opponents, or you and your
//! teammate, attack at once (CR 805.10a). "That player" is the one whose attack triggered
//! the ability, whatever becomes of the attacking creatures.

use crate::r506_common::*;
use crate::r601_audit_common::supported;
use mtg_engine::decision::Decision;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A Two-Headed Giant game (P0 and P1, whose turn it is, against P2 and P3).
fn thg() -> TestGame {
    TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]))
}

fn planeswalker(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let w = t.battlefield(p, name);
    t.g.obj_mut(w).counters.insert("loyalty".into(), 5);
    w
}

/// A creature of `p`'s that attacks `whom`.
fn attacker(t: &mut TestGame, p: PlayerId, whom: Entity) -> (ObjectId, Entity) {
    (t.battlefield(p, "Raging Goblin"), whom)
}

/// The attack is declared; returns how many abilities triggered.
fn attacks(t: &mut TestGame, attackers: &[(ObjectId, Entity)]) -> usize {
    t.set_step(P0, Step::BeginningOfCombat);
    declare(t, attackers);
    go_to(t, Step::DeclareAttackers);
    t.settle();
    t.stack_len()
}

fn life_lost(t: &TestGame, p: PlayerId) -> u32 {
    t.g.history.life_lost.get(&p).copied().unwrap_or(0) as u32
}

/// How many Gold tokens each player controls.
fn golds_of(t: &TestGame) -> [usize; 4] {
    [P0, P1, P2, P3].map(|p| {
        t.permanents()
            .filter(|o| o.controller == p && o.chars.has_subtype("Gold"))
            .count()
    })
}

/// Whether someone was asked which player "the attacking player" is since the `from`th
/// decision.
fn asked_which_attacker(t: &TestGame, from: usize) -> bool {
    t.asked()[from..].iter().any(|(_, d)| {
        matches!(d, Decision::ChooseEntities { candidates, .. }
            if candidates.contains(&Entity::Player(P0)) || candidates.contains(&Entity::Player(P1)))
    })
}

#[test]
fn an_attacked_planeswalkers_ability_triggers_for_each_opponent_who_attacks_it() {
    cr!("603.2c", "805.10a", "805.10c");
    ruling!(
        "Oath of Kaya",
        "the last ability of Oath of Kaya triggers once for each of those attacked planeswalkers"
    );
    // "Whenever an opponent attacks a planeswalker you control with one or more creatures,
    // Oath of Kaya deals 2 damage to that player and you gain 2 life."
    supported("Oath of Kaya");
    let run = |plan: &dyn Fn(Entity, Entity) -> (Vec<Entity>, Vec<Entity>)| {
        let mut t = thg();
        t.battlefield(P2, "Oath of Kaya");
        let jace = Entity::Object(planeswalker(&mut t, P2, "Jace Beleren"));
        let ajani = Entity::Object(planeswalker(&mut t, P2, "Ajani Goldmane"));
        let (first, second) = plan(jace, ajani);
        let mut v: Vec<(ObjectId, Entity)> = Vec::new();
        for (p, targets) in [(P0, first), (P1, second)] {
            for e in targets {
                v.push(attacker(&mut t, p, e));
            }
        }
        let n = attacks(&mut t, &v);
        let from = t.asked().len();
        t.resolve_all();
        assert!(!asked_which_attacker(&t, from));
        (n, life_lost(&t, P0), life_lost(&t, P1))
    };
    let p3 = Entity::Player(P3);
    // Only one opponent attacks it, the other one a teammate.
    assert_eq!(run(&|jace, _| (vec![jace], vec![p3])), (1, 2, 0));
    assert_eq!(run(&|jace, _| (vec![p3], vec![jace])), (1, 0, 2));
    // Both opponents attack it: once for each, however many creatures they attack with.
    assert_eq!(run(&|jace, _| (vec![jace, jace], vec![jace])), (2, 2, 2));
    // Each planeswalker each opponent attacks.
    assert_eq!(
        run(&|jace, ajani| (vec![jace, ajani], vec![ajani, p3])),
        (3, 4, 2)
    );
}

#[test]
fn an_attack_on_you_and_your_planeswalkers_triggers_once_for_each_attacking_opponent() {
    cr!("603.2c", "805.10a", "805.10c");
    // "Whenever an opponent attacks you and/or one or more planeswalkers you control, exile
    // the top card of that player's library."
    supported("Cunning Rhetoric");
    let run = |plan: &dyn Fn(Entity) -> (Vec<Entity>, Vec<Entity>)| {
        let mut t = thg();
        t.battlefield(P2, "Cunning Rhetoric");
        let jace = Entity::Object(planeswalker(&mut t, P2, "Jace Beleren"));
        for p in [P0, P1] {
            t.library_top(p, "Forest");
        }
        let (first, second) = plan(jace);
        let mut v: Vec<(ObjectId, Entity)> = Vec::new();
        for (p, targets) in [(P0, first), (P1, second)] {
            for e in targets {
                v.push(attacker(&mut t, p, e));
            }
        }
        let n = attacks(&mut t, &v);
        let from = t.asked().len();
        t.resolve_all();
        assert!(!asked_which_attacker(&t, from));
        let mut owners: Vec<PlayerId> = t.g.exile.iter().map(|o| t.obj(*o).owner).collect();
        owners.sort();
        (n, owners)
    };
    let (p2, p3) = (Entity::Player(P2), Entity::Player(P3));
    // P1 attacks only the teammate: it's P0's card.
    assert_eq!(run(&|jace| (vec![jace], vec![p3])), (1, vec![P0]));
    assert_eq!(run(&|_| (vec![p3], vec![p2])), (1, vec![P1]));
    // Once for a player who attacks both.
    assert_eq!(run(&|jace| (vec![p2, jace], vec![p3])), (1, vec![P0]));
    // Once for each of two players.
    assert_eq!(run(&|jace| (vec![p2, jace], vec![jace])), (2, vec![P0, P1]));

    // "Whenever an opponent attacks one or more planeswalkers you control, put a loyalty
    // counter on each planeswalker you control."
    let mila = "Mila, Crafty Companion // Lukka, Wayward Bonder";
    supported(mila);
    ruling!(
        "Mila, Crafty Companion // Lukka, Wayward Bonder",
        "Mila’s first ability triggers only once no matter how many creatures are attacking"
    );
    for both in [false, true] {
        let mut t = thg();
        t.battlefield(P2, mila);
        let jace = planeswalker(&mut t, P2, "Jace Beleren");
        let ajani = planeswalker(&mut t, P2, "Ajani Goldmane");
        let mut v = vec![
            attacker(&mut t, P0, Entity::Object(jace)),
            attacker(&mut t, P0, Entity::Object(jace)),
            attacker(&mut t, P0, Entity::Object(ajani)),
        ];
        let theirs = if both { Entity::Object(ajani) } else { p2 };
        v.push(attacker(&mut t, P1, theirs));
        let n = if both { 2 } else { 1 };
        assert_eq!(attacks(&mut t, &v), n);
        t.resolve_all();
        for w in [jace, ajani] {
            assert_eq!(t.obj(w).counters.get("loyalty"), Some(&(5 + n as u32)));
        }
    }
}

#[test]
fn that_player_is_the_one_who_attacked_whatever_becomes_of_the_attacking_creature() {
    cr!("508.3e", "603.2", "805.10c");
    interp!("that-opponent-fixed-as-it-triggers");
    ruling!(
        "Emberwilde Captain",
        "The player who attacked you will be dealt damage"
    );
    // P0 (one card in hand) attacks P2, the monarch, and P1 (two) only P3. Before Emberwilde
    // Captain's ability resolves, P0's creature dies, or P1 gains control of it.
    supported("Emberwilde Captain");
    for (answer, by) in [("Murder", P3), ("Blind with Anger", P1)] {
        supported(answer);
        let mut t = thg();
        t.enter(P2, "Emberwilde Captain");
        t.resolve_all();
        t.lands(by, "Swamp", 3);
        t.lands(by, "Mountain", 4);
        for p in [P0, P1] {
            t.g.players[p.idx()].hand.clear();
        }
        t.hand(P0, "Island");
        let spell = t.hand(by, answer);
        t.hand(P1, "Island");
        t.hand(P1, "Island");
        let a = attacker(&mut t, P0, Entity::Player(P2));
        let b = attacker(&mut t, P1, Entity::Player(P3));
        assert_eq!(attacks(&mut t, &[a, b]), 1);
        t.answer_targets(by, &[Entity::Object(a.0)]);
        t.cast(by, spell).go();
        t.resolve();
        assert!(!t.g.is_attacking(a.0), "{answer}");
        if by == P1 {
            assert_eq!(t.obj_now(a.0).controller, P1);
        }
        let from = t.asked().len();
        t.resolve_all();
        assert!(!asked_which_attacker(&t, from));
        assert_eq!((life_lost(&t, P0), life_lost(&t, P1)), (1, 0), "{answer}");
    }
}

#[test]
fn an_attack_on_a_battle_you_protect_isnt_an_attack_on_you() {
    cr!("508.3b", "508.3e", "310.9b", "805.10a");
    // P0 attacks a Siege that P2 protects, and P1 attacks P2, their planeswalker or only
    // their teammate. "Whenever an opponent attacks you while you're the monarch" (Emberwilde
    // Captain, damage equal to the cards in that player's hand), "... a planeswalker you
    // control" (Oath of Kaya, 2 damage) and "... you and/or one or more planeswalkers you
    // control" (Cunning Rhetoric, that player's top card) see P1's attack alone, as does
    // "Whenever enchanted player is attacked" (P3's Curse of Opulence, a Gold for P3 and
    // each opponent attacking that player).
    for (whom, triggers, lost, exiled, golds) in [
        ("P2", 3, 3, 1, [0, 1, 0, 1]),
        ("Jace", 2, 2, 1, [0; 4]),
        ("P3", 0, 0, 0, [0; 4]),
    ] {
        let mut t = thg();
        t.enter(P2, "Emberwilde Captain");
        t.resolve_all();
        for name in ["Oath of Kaya", "Cunning Rhetoric"] {
            t.battlefield(P2, name);
        }
        let curse = t.battlefield(P3, "Curse of Opulence");
        t.g.attach(curse, Entity::Player(P2));
        let jace = planeswalker(&mut t, P2, "Jace Beleren");
        let siege = t.battlefield(P0, "Invasion of Azgol");
        t.g.obj_mut(siege).counters.insert("defense".into(), 4);
        set_protector(&mut t, siege, P2);
        for (p, cards) in [(P0, 1), (P1, 3)] {
            t.g.players[p.idx()].hand.clear();
            for _ in 0..cards {
                t.hand(p, "Island");
            }
            t.library_top(p, "Forest");
        }
        let theirs = match whom {
            "P2" => Entity::Player(P2),
            "P3" => Entity::Player(P3),
            _ => Entity::Object(jace),
        };
        let a = attacker(&mut t, P0, Entity::Object(siege));
        let b = attacker(&mut t, P1, theirs);
        assert_eq!(attacks(&mut t, &[a, b]), triggers, "{whom}");
        assert_eq!(attack_target(&t, a.0), Some(Entity::Object(siege)));
        assert_eq!(attack_target(&t, b.0), Some(theirs));
        t.resolve_all();
        assert_eq!((life_lost(&t, P0), life_lost(&t, P1)), (0, lost), "{whom}");
        let owners: Vec<PlayerId> = t.g.exile.iter().map(|o| t.obj(*o).owner).collect();
        assert_eq!(owners, vec![P1; exiled], "{whom}");
        assert_eq!(golds_of(&t), golds, "{whom}");
    }
}

#[test]
fn a_teammates_attack_isnt_yours() {
    cr!("508.3e", "805.10a");
    // "Whenever you attack a player or planeswalker with one or more creatures with power 1
    // or less, draw a card."
    supported("Rigo, Streetwise Mentor");
    let run = |mine: Vec<Entity>, theirs: Vec<Entity>| {
        let mut t = thg();
        t.battlefield(P0, "Rigo, Streetwise Mentor");
        let mut v = Vec::new();
        for e in mine {
            v.push(attacker(&mut t, P0, e));
        }
        for e in theirs {
            v.push(attacker(&mut t, P1, e));
        }
        attacks(&mut t, &v)
    };
    let (p2, p3) = (Entity::Player(P2), Entity::Player(P3));
    assert_eq!(run(vec![], vec![p2]), 0);
    assert_eq!(run(vec![p2, p2], vec![p2, p3]), 1);
    assert_eq!(run(vec![p2, p3], vec![p2]), 2);
}

#[test]
fn each_player_who_attacks_one_or_more_opponents_is_that_attacking_player() {
    cr!("508.3e", "603.2c", "805.10a", "805.10c");
    // "Whenever a player attacks one or more of your opponents, that attacking player
    // creates a Treasure token." (Jolene's controller creates an additional one.)
    supported("Jolene, the Plunder Queen");
    let (p2, p3) = (Entity::Player(P2), Entity::Player(P3));
    for (mine, theirs, treasures) in [
        (vec![p2, p3], vec![], (2, 0)),
        (vec![], vec![p2], (0, 1)),
        (vec![p2, p3], vec![p2, p3], (2, 1)),
    ] {
        let mut t = thg();
        t.battlefield(P0, "Jolene, the Plunder Queen");
        let mut v = Vec::new();
        for (p, targets) in [(P0, mine), (P1, theirs)] {
            for e in targets {
                v.push(attacker(&mut t, p, e));
            }
        }
        attacks(&mut t, &v);
        let from = t.asked().len();
        t.resolve_all();
        assert!(!asked_which_attacker(&t, from));
        let count = |p: PlayerId| {
            t.permanents()
                .filter(|o| o.controller == p && o.chars.has_subtype("Treasure"))
                .count()
        };
        assert_eq!((count(P0), count(P1)), treasures);
    }
}

#[test]
fn opponents_being_attacked_together_is_one_event_whoever_attacks_them() {
    cr!("508.3b", "603.2c", "805.10a");
    // "Whenever one or more of your opponents are attacked, up to one target attacking
    // creature gets +X/+X until end of turn, where X is the number of cards in your hand."
    supported("Party Dude");
    let mut t = thg();
    let dude = t.battlefield(P0, "Party Dude");
    mtg_engine::classes::set_level(&mut t.g, dude, 3);
    let v = [
        attacker(&mut t, P0, Entity::Player(P2)),
        attacker(&mut t, P0, Entity::Player(P3)),
        attacker(&mut t, P1, Entity::Player(P2)),
    ];
    assert_eq!(attacks(&mut t, &v), 1);
}

#[test]
fn an_attacked_players_curse_triggers_once_whoever_attacks_them() {
    cr!("508.3b", "603.2c", "805.10a");
    ruling!(
        "Curse of Opulence",
        "Each Curse's ability triggers only once, no matter how many creatures are attacking the enchanted player."
    );
    // "Whenever enchanted player is attacked, create a Gold token. Each opponent attacking
    // that player does the same."
    supported("Curse of Opulence");
    let (p2, p3) = (Entity::Player(P2), Entity::Player(P3));
    // Of the enchanted P2's teammate, or of an attacking player.
    for (controller, theirs, golds) in [
        (P3, p2, [1, 1, 0, 1]),
        (P3, p3, [1, 0, 0, 1]),
        (P0, p2, [1, 0, 0, 0]),
    ] {
        let mut t = thg();
        let curse = t.battlefield(controller, "Curse of Opulence");
        t.g.attach(curse, p2);
        let v = [attacker(&mut t, P0, p2), attacker(&mut t, P1, theirs)];
        assert_eq!(attacks(&mut t, &v), 1);
        t.resolve_all();
        assert_eq!(golds_of(&t), golds);
    }
}
