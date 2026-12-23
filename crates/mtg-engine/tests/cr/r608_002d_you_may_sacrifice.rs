//! CR 608.2d: "The player can't choose an option that's illegal or impossible": a player who
//! has nothing to sacrifice, or not enough of it (CR 118.3), isn't asked whether to follow
//! "you may sacrifice ...". ("If you do" is then false; "if you don't" is true.)

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// How many yes-or-no questions P0 was asked.
fn asked(t: &TestGame) -> usize {
    t.asked()
        .iter()
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// Brawl-Bash Ogre: "Menace. Whenever this creature attacks, you may sacrifice another
/// creature. If you do, this creature gets +2/+2 until end of turn."
#[test]
fn a_player_with_nothing_to_sacrifice_isnt_asked() {
    cr!("608.2d", "701.21a");
    let attack = |others: &[&str], suit: bool| {
        let mut t = TestGame::new(2);
        let ogre = t.battlefield(P0, "Brawl-Bash Ogre");
        // An opponent's creature and a noncreature permanent can't be sacrificed.
        t.battlefield(P1, "Grizzly Bears");
        t.battlefield(P0, "Sol Ring");
        let others: Vec<_> = others.iter().map(|n| t.battlefield(P0, n)).collect();
        if suit {
            // "Equipped creature ... can't be sacrificed."
            let suit = t.battlefield(P0, "Assault Suit");
            t.g.attach(suit, obj(others[0]));
        }
        t.answer_yes(P0, true);
        t.attack(&[(ogre, Entity::Player(P1))], &[]);
        let left = others.iter().filter(|o| t.on_battlefield(**o)).count();
        (asked(&t), left, t.pt(ogre))
    };
    assert_eq!(attack(&[], false), (0, 0, (3, 3)));
    assert_eq!(attack(&["Memnite"], true), (0, 1, (3, 3)));
    assert_eq!(attack(&["Memnite"], false), (1, 0, (5, 5)));
    assert_eq!(attack(&["Memnite", "Ornithopter"], true), (1, 1, (5, 5)));
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Response {
    Nothing,
    Dies,
    Stolen,
    Suited,
}

/// Impaler Shrike (3/1): "Flying. Whenever this creature deals combat damage to a player, you
/// may sacrifice it. If you do, draw three cards." Foot Chopper: "Whenever equipped creature
/// deals combat damage to a player, you may sacrifice it. If you do, draw cards equal to its
/// power." Trickster's Talisman: "Equipped creature gets +1/+1 and has "Whenever this creature
/// deals combat damage to a player, you may sacrifice Trickster's Talisman. If you do, create a
/// token that's a copy of this creature.""
#[test]
fn it_cant_be_sacrificed_once_it_is_gone_or_another_players_or_cant_be() {
    cr!("608.2d", "701.21a", "400.7");
    ruling!(
        "Trickster's Talisman",
        "that player will not be able to sacrifice Trickster's Talisman as the triggered ability \
         resolves as they don't control it"
    );
    let bears = "Grizzly Bears";
    for (name, equipment) in [
        ("Impaler Shrike", None),
        (bears, Some("Foot Chopper")),
        (bears, Some("Trickster's Talisman")),
    ] {
        let talisman = equipment == Some("Trickster's Talisman");
        for r in [
            Response::Nothing,
            Response::Dies,
            Response::Stolen,
            Response::Suited,
        ] {
            let mut t = TestGame::new(2);
            let creature = t.battlefield(P0, name);
            let equipment = equipment.map(|e| t.battlefield(P0, e));
            if let Some(e) = equipment {
                assert!(t.g.attach(e, obj(creature)));
                t.g.recompute();
            }
            // What is to be sacrificed.
            let it = equipment.filter(|_| talisman).unwrap_or(creature);
            let power = t.pt(creature).0;
            let attack = Answer::Attackers(vec![(creature, Entity::Player(P1))]);
            t.answer(P0, DecisionKind::Attackers, attack);
            t.advance_to(P0, Step::CombatDamage);
            t.settle();
            assert_eq!((t.life(P1), t.stack_len()), (20 - power, 1), "{name} {r:?}");
            match r {
                Response::Nothing => {}
                Response::Dies => {
                    t.g.destroy(it, None);
                }
                Response::Stolen => {
                    // "Untap target permanent and gain control of it until end of turn. ..."
                    t.lands(P1, "Mountain", 5);
                    let word = t.hand(P1, "Word of Seizing");
                    t.cast(P1, word).target(obj(it)).go();
                    t.resolve();
                    assert_eq!(t.obj(it).controller, P1);
                }
                Response::Suited => {
                    // "Equipped creature ... can't be sacrificed.": the creature, not the
                    // Talisman.
                    let suit = t.battlefield(P0, "Assault Suit");
                    assert!(t.g.attach(suit, obj(creature)));
                    t.g.recompute();
                }
            }
            let cards = t.hand_size(P0);
            t.answer_yes(P0, true);
            t.resolve_all();
            let drawn = (t.hand_size(P0) - cards) as i32;
            let copies = t.named_on_battlefield(name).len() as i32 - 1;
            let done = r == Response::Nothing || (talisman && r == Response::Suited);
            let want = match (done, talisman) {
                (true, true) => (1, 0, 1),
                (true, false) => (1, power, -1),
                (false, false) if r == Response::Dies => (0, 0, -1),
                (false, _) => (0, 0, 0),
            };
            assert_eq!((asked(&t), drawn, copies), want, "{name} {it:?} {r:?}");
            assert_eq!(t.on_battlefield(it), !done && r != Response::Dies, "{r:?}");
        }
    }
}
