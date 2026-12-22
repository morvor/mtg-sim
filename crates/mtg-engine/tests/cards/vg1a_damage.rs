//! verified-gap-1 (half A): activated abilities that deal damage, one row per real card,
//! over many costs, target kinds ("any target", "target creature with flying", "target
//! player or planeswalker", ...) and groups ("each creature without flying", "each
//! creature and each player", ...). Each row checks the cost, who was dealt how much
//! damage (CR 120.3), and that the target choice was restricted as the text says.

use super::structure_activated_2::{act, next_turn, target_choices};
use super::vg1a_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Damage marked on `id` (it must still be on the battlefield).
fn dmg(t: &TestGame, id: ObjectId) -> u32 {
    assert!(
        t.on_battlefield(id),
        "{} is still on the battlefield",
        t.obj_now(id).chars.name
    );
    t.obj_now(id).damage
}

/// The candidates of the last target choice P0 was asked.
fn last_choice(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("a target choice")
}

/// Activates `src`'s ability containing `text` targeting a new Craw Wurm (6/4) of P1's,
/// resolves it, and returns the Wurm. The choice must have offered players too when
/// `any_target`, and never offered them otherwise.
fn at_wurm(t: &mut TestGame, src: ObjectId, text: &str, any_target: bool) -> ObjectId {
    let w = t.battlefield(P1, "Craw Wurm");
    act(t, P0, src, text, &[Entity::Object(w)]).expect("activating");
    let c = last_choice(t);
    assert!(c.contains(&Entity::Object(w)));
    assert_eq!(
        c.contains(&Entity::Player(P1)),
        any_target,
        "players offered"
    );
    t.resolve_all();
    w
}

/// Activates `src`'s ability containing `text` targeting P1, resolves it, and returns
/// P1's life lost.
fn at_p1(t: &mut TestGame, src: ObjectId, text: &str) -> i32 {
    let before = t.life(P1);
    act(t, P0, src, text, &[Entity::Player(P1)]).expect("activating");
    assert!(last_choice(t).contains(&Entity::Player(P1)));
    t.resolve_all();
    before - t.life(P1)
}

/// Fliers and nonfliers on both sides: (P0 Ornithopter 0/2 flier, P1 Wind Drake 2/2
/// flier, P0 Grizzly Bears 2/2, P1 Craw Wurm 6/4).
fn board(t: &mut TestGame) -> [ObjectId; 4] {
    [
        t.battlefield(P0, "Ornithopter"),
        t.battlefield(P1, "Wind Drake"),
        t.battlefield(P0, "Grizzly Bears"),
        t.battlefield(P1, "Craw Wurm"),
    ]
}

/// The damage marked on each of `ids` (0 for one that died: use `died` for those).
fn marks(t: &TestGame, ids: &[ObjectId]) -> Vec<u32> {
    ids.iter()
        .map(|id| {
            if t.on_battlefield(*id) {
                t.obj_now(*id).damage
            } else {
                99
            }
        })
        .collect()
}

/// The last target choice P0 was asked offered players only ("target player or
/// planeswalker" with no planeswalker on the battlefield): no creature.
fn players_only(t: &TestGame) {
    let c = last_choice(t);
    assert!(
        c.iter().all(|e| matches!(e, Entity::Player(_))),
        "only players offered: {c:?}"
    );
}

fn yard(t: &mut TestGame, p: PlayerId, n: usize) {
    for _ in 0..n {
        t.graveyard(p, "Doom Blade");
    }
}

fn x(t: &mut TestGame, n: i64) {
    t.answer(P0, DecisionKind::X, Answer::Number(n));
}

#[test]
fn vg1a_damage_abilities() {
    cr!("602.2", "118.3", "120.3a", "120.3e", "115.1", "115.4", "602.1b");
    let rows: &[Row] = &[
        ("Thorn Thallid", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thorn Thallid");
            add_counters(&mut t, s, "spore", 2);
            assert!(
                act(&mut t, P0, s, "damage", &[Entity::Player(P1)]).is_err(),
                "two"
            );
            t.clear_answers();
            add_counters(&mut t, s, "spore", 1);
            let w = at_wurm(&mut t, s, "damage", true);
            assert_eq!(dmg(&t, w), 1);
            assert_eq!(t.counters(s, "spore"), 0);
        }),
        ("Ancient Hydra", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ancient Hydra");
            add_counters(&mut t, s, "fade", 2);
            pay(&mut t, P0, "1");
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert_eq!(t.counters(s, "fade"), 1);
        }),
        ("Icatian Javelineers", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Icatian Javelineers");
            add_counters(&mut t, s, "javelin", 1);
            let w = at_wurm(&mut t, s, "damage", true);
            assert_eq!(dmg(&t, w), 1);
            assert_eq!(t.counters(s, "javelin"), 0);
            assert!(t.obj_now(s).tapped);
        }),
        ("Fanatical Firebrand", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fanatical Firebrand");
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert!(t.in_graveyard(P0, "Fanatical Firebrand"));
        }),
        ("Goblin Firestarter", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Firestarter");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                act(&mut t, P0, s, "damage", &[Entity::Player(P1)]).is_err(),
                "your turn"
            );
            t.clear_answers();
            t.set_step(P0, Step::PrecombatMain);
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert!(t.in_graveyard(P0, "Goblin Firestarter"));
        }),
        ("Bloodfire Dwarf", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bloodfire Dwarf");
            pay(&mut t, P0, "R");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(
                marks(&t, &b),
                vec![0, 0, 1, 1],
                "each creature without flying"
            );
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
        }),
        ("Sawblade Scamp", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sawblade Scamp");
            add_counters(&mut t, s, "oil", 1);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
            assert_eq!(t.counters(s, "oil"), 0);
        }),
        ("Conductor of Cacophony", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Conductor of Cacophony");
            add_counters(&mut t, s, "+1/+1", 2);
            pay(&mut t, P0, "B");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![1, 1, 1, 1]);
            assert_eq!(dmg(&t, s), 0, "each other creature");
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
            assert_eq!(t.counters(s, "+1/+1"), 1);
        }),
        ("Spitting Hydra", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spitting Hydra");
            add_counters(&mut t, s, "+1/+1", 4);
            pay(&mut t, P0, "1R");
            let w = at_wurm(&mut t, s, "damage", false);
            assert_eq!(dmg(&t, w), 1);
            assert_eq!(t.pt(s), (3, 3));
        }),
        ("Twinshot Sniper", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Twinshot Sniper");
            pay(&mut t, P0, "1R");
            assert_eq!(at_p1(&mut t, s, "discard ~"), 2);
            assert!(t.in_graveyard(P0, "Twinshot Sniper"));
        }),
        ("Barbarian Ring", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Barbarian Ring");
            pay(&mut t, P0, "R");
            yard(&mut t, P0, 6);
            assert!(
                act(&mut t, P0, s, "2 damage", &[Entity::Player(P1)]).is_err(),
                "six cards"
            );
            t.clear_answers();
            yard(&mut t, P0, 1);
            assert_eq!(at_p1(&mut t, s, "2 damage"), 2);
            assert!(t.in_graveyard(P0, "Barbarian Ring"));
        }),
        ("Downdraft", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Downdraft");
            let b = board(&mut t);
            act(&mut t, P0, s, "2 damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(
                marks(&t, &b),
                vec![99, 99, 0, 0],
                "each creature with flying"
            );
            assert!(t.in_graveyard(P0, "Downdraft"));
        }),
        ("Bloodfire Kavu", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bloodfire Kavu");
            pay(&mut t, P0, "R");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![99, 99, 99, 2], "each creature");
            assert_eq!(t.life(P1), 20);
        }),
        ("Viridian Scout", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Viridian Scout");
            pay(&mut t, P0, "2G");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[Entity::Object(b[1])]).unwrap();
            let c = last_choice(&t);
            assert!(c.contains(&Entity::Object(b[0])) && !c.contains(&Entity::Object(b[3])));
            t.resolve_all();
            assert!(!t.on_battlefield(b[1]), "2 damage to the 2/2 flier");
        }),
        ("Goblin Skycutter", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Skycutter");
            let w = t.battlefield(P1, "Serra Angel");
            t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "damage", &[Entity::Object(w)]).unwrap();
            assert_eq!(last_choice(&t), vec![Entity::Object(w)], "only the flier");
            t.resolve_all();
            assert_eq!(dmg(&t, w), 2);
            assert!(!t.obj_now(w).has_keyword(keywords::KeywordKind::Flying));
            next_turn(&mut t);
            assert!(t.obj_now(w).has_keyword(keywords::KeywordKind::Flying));
        }),
        ("Exploding Barrel", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Exploding Barrel");
            add_counters(&mut t, s, "pressure", 3);
            pay(&mut t, P0, "4");
            assert!(
                act(&mut t, P0, s, "20 damage", &[]).is_err(),
                "costs {{5}} with 3 counters"
            );
            t.clear_answers();
            add_counters(&mut t, s, "pressure", 1);
            let w = t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "20 damage", &[Entity::Object(w)]).unwrap();
            assert!(!last_choice(&t).contains(&Entity::Player(P1)));
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Craw Wurm") && t.in_graveyard(P0, "Exploding Barrel"));
        }),
        ("Blockbuster", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Blockbuster");
            pay(&mut t, P0, "1R");
            let b = board(&mut t);
            t.g.tap(b[3]);
            t.g.tap(b[0]);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![99, 0, 0, 3], "each tapped creature");
            assert_eq!((t.life(P0), t.life(P1)), (17, 17), "and each player");
        }),
        ("Trumpeting Carnosaur", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Trumpeting Carnosaur");
            pay(&mut t, P0, "2R");
            let w = at_wurm(&mut t, s, "3 damage", false);
            assert_eq!(dmg(&t, w), 3);
            assert!(t.in_graveyard(P0, "Trumpeting Carnosaur"));
        }),
        ("Silver Bolt", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Silver Bolt");
            pay(&mut t, P0, "3");
            let w = at_wurm(&mut t, s, "3 damage", false);
            assert_eq!(dmg(&t, w), 3, "not a Werewolf: not destroyed");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Silver Bolt");
            pay(&mut t, P0, "3");
            // A 1/5 Werewolf survives 3 damage but is destroyed.
            let ww = t.battlefield(P1, "Hanweir Watchkeep");
            act(&mut t, P0, s, "3 damage", &[Entity::Object(ww)]).unwrap();
            t.resolve_all();
            assert!(
                t.in_graveyard(P1, "Hanweir Watchkeep"),
                "a Werewolf dealt damage this way is destroyed"
            );
        }),
        ("Emberwilde Augur", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Emberwilde Augur");
            assert!(
                act(&mut t, P0, s, "3 damage", &[Entity::Player(P1)]).is_err(),
                "upkeep"
            );
            t.clear_answers();
            t.set_step(P0, Step::Upkeep);
            t.battlefield(P1, "Craw Wurm");
            assert_eq!(at_p1(&mut t, s, "3 damage"), 3);
            players_only(&t);
        }),
        ("Immersturm Skullcairn", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Immersturm Skullcairn");
            pay(&mut t, P0, "1BRR");
            t.hand(P1, "Grizzly Bears");
            assert_eq!(at_p1(&mut t, s, "3 damage"), 3);
            assert!(
                t.in_graveyard(P1, "Grizzly Bears"),
                "that player discards a card"
            );
        }),
        ("Ghost-Lit Raider", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Ghost-Lit Raider");
            pay(&mut t, P0, "3R");
            let w = at_wurm(&mut t, s, "4 damage", false);
            assert!(!t.on_battlefield(w), "4 damage to a 6/4");
        }),
        ("Mouth of Ronom", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mouth of Ronom");
            pay(&mut t, P0, "4");
            t.battlefield(P0, "Snow-Covered Swamp");
            let w = at_wurm(&mut t, s, "4 damage", false);
            assert!(!t.on_battlefield(w));
            assert!(t.in_graveyard(P0, "Mouth of Ronom"));
        }),
        ("Ill-Gotten Inheritance", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ill-Gotten Inheritance");
            pay(&mut t, P0, "5B");
            act(&mut t, P0, s, "4 damage", &[Entity::Player(P1)]).unwrap();
            assert_eq!(last_choice(&t), vec![Entity::Player(P1)], "target opponent");
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (24, 16));
        }),
        ("Bloodfire Colossus", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bloodfire Colossus");
            pay(&mut t, P0, "R");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![99, 99, 99, 99]);
            assert_eq!((t.life(P0), t.life(P1)), (14, 14));
        }),
        ("Sunset Strikemaster", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sunset Strikemaster");
            pay(&mut t, P0, "2R");
            let a = t.battlefield(P1, "Serra Angel");
            t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "6 damage", &[Entity::Object(a)]).unwrap();
            assert_eq!(last_choice(&t), vec![Entity::Object(a)]);
            t.resolve_all();
            assert!(!t.on_battlefield(a));
        }),
        ("Myojin of Roaring Blades", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myojin of Roaring Blades");
            add_counters(&mut t, s, "indestructible", 1);
            let a = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P1, "Serra Angel");
            t.answer_targets(
                P0,
                &[Entity::Object(a), Entity::Object(b), Entity::Player(P1)],
            );
            act(&mut t, P0, s, "7 damage", &[]).unwrap();
            t.resolve_all();
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
            assert_eq!(t.life(P1), 13);
            assert_eq!(t.counters(s, "indestructible"), 0);
        }),
        ("Auntie Blyte, Bad Influence", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Auntie Blyte, Bad Influence");
            add_counters(&mut t, s, "+1/+1", 3);
            pay(&mut t, P0, "1R");
            x(&mut t, 2);
            assert_eq!(at_p1(&mut t, s, "x damage"), 2);
            assert_eq!(t.counters(s, "+1/+1"), 1);
        }),
        ("Talon of Pain", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Talon of Pain");
            add_counters(&mut t, s, "charge", 3);
            pay(&mut t, P0, "3");
            x(&mut t, 3);
            assert_eq!(at_p1(&mut t, s, "x damage"), 3);
            assert_eq!(t.counters(s, "charge"), 0);
        }),
        ("Pain Kami", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pain Kami");
            pay(&mut t, P0, "3R");
            x(&mut t, 3);
            let w = at_wurm(&mut t, s, "x damage", false);
            assert_eq!(dmg(&t, w), 3);
            assert!(t.in_graveyard(P0, "Pain Kami"));
        }),
        ("Extremis Elite", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Extremis Elite");
            pay(&mut t, P0, "4R");
            assert_eq!(at_p1(&mut t, s, "1 damage"), 1);
            assert_eq!(t.counters(s, "+1/+1"), 2);
        }),
        ("Surtland Frostpyre", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Surtland Frostpyre");
            pay(&mut t, P0, "2UUR");
            let b = board(&mut t);
            act(&mut t, P0, s, "2 damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![99, 99, 99, 2]);
            assert_eq!(super::structure_seed_common::scries(&t), vec![2]);
        }),
        ("Denethor, Stone Seer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Denethor, Stone Seer");
            pay(&mut t, P0, "3R");
            let w = t.battlefield(P1, "Craw Wurm");
            act(
                &mut t,
                P0,
                s,
                "3 damage",
                &[Entity::Player(P0), Entity::Object(w)],
            )
            .unwrap();
            t.resolve_all();
            assert_eq!(dmg(&t, w), 3);
            assert_eq!(t.g.monarch, Some(P0), "becomes the monarch");
        }),
        ("Brothers of Fire", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Brothers of Fire");
            pay(&mut t, P0, "1RR");
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert_eq!(t.life(P0), 19, "and 1 damage to you");
        }),
        ("Granger Guildmage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Granger Guildmage");
            pay(&mut t, P0, "R");
            let w = at_wurm(&mut t, s, "damage", true);
            assert_eq!(dmg(&t, w), 1);
            assert_eq!(t.life(P0), 19);
        }),
        ("Goblin Bombardment", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Bombardment");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert!(!t.on_battlefield(b));
        }),
        ("Hecatomb", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hecatomb");
            t.battlefield(P0, "Island");
            assert!(
                act(&mut t, P0, s, "damage", &[Entity::Player(P1)]).is_err(),
                "no Swamp"
            );
            t.clear_answers();
            let sw = t.battlefield(P0, "Swamp");
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert!(t.obj_now(sw).tapped);
        }),
        ("Reckless Assault", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Reckless Assault");
            pay(&mut t, P0, "1");
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert_eq!(t.life(P0), 18);
        }),
        ("Rath's Edge", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rath's Edge");
            pay(&mut t, P0, "4");
            let l = t.battlefield(P0, "Forest");
            t.answer_choose(P0, &[Entity::Object(l)]);
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert!(!t.on_battlefield(l) && t.on_battlefield(s));
        }),
        ("Kris Mage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kris Mage");
            pay(&mut t, P0, "R");
            t.hand(P0, "Forest");
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Screams of the Damned", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Screams of the Damned");
            pay(&mut t, P0, "1B");
            t.graveyard(P0, "Doom Blade");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            assert!(t.in_exile("Doom Blade"));
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![1, 1, 1, 1]);
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
        }),
        ("Whirling Catapult", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Whirling Catapult");
            pay(&mut t, P0, "2");
            let lib = t.library_size(P0);
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            assert_eq!(t.library_size(P0), lib - 2, "exiled the top two");
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![1, 1, 0, 0]);
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
        }),
        ("Squallmonger", || {
            // Any player may activate it.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Squallmonger");
            t.lands(P1, "Wastes", 2);
            let b = board(&mut t);
            act(&mut t, P1, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![1, 1, 0, 0]);
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg1a_damage_abilities_2() {
    cr!("602.2", "118.3", "120.3a", "120.3e", "115.1", "606.3", "606.4", "602.5d");
    let rows: &[Row] = &[
        ("Spitting Spider", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spitting Spider");
            let l = t.battlefield(P0, "Forest");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            assert!(!t.on_battlefield(l));
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![1, 1, 0, 0], "each creature with flying");
            assert_eq!(dmg(&t, s), 0, "it has reach, not flying");
        }),
        ("Scattershot Archer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scattershot Archer");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![1, 1, 0, 0]);
            assert_eq!(t.life(P1), 20);
        }),
        ("Warmonger", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Warmonger");
            t.lands(P1, "Wastes", 2);
            let b = board(&mut t);
            act(&mut t, P1, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(
                marks(&t, &b),
                vec![0, 0, 1, 1],
                "each creature without flying"
            );
            assert_eq!(dmg(&t, s), 1);
            assert_eq!((t.life(P0), t.life(P1)), (19, 19), "and each player");
        }),
        ("Krark-Clan Shaman", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Krark-Clan Shaman");
            let b = board(&mut t);
            t.answer_choose(P0, &[Entity::Object(b[0])]);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            assert!(!t.on_battlefield(b[0]), "sacrificed an artifact");
            t.resolve_all();
            assert_eq!(marks(&t, &b[1..]), vec![0, 1, 1]);
            assert!(!t.on_battlefield(s), "a 1/1 without flying");
        }),
        ("Magma Vein", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Magma Vein");
            pay(&mut t, P0, "R");
            let l = t.battlefield(P0, "Forest");
            t.answer_choose(P0, &[Entity::Object(l)]);
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            assert!(!t.on_battlefield(l));
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![0, 0, 1, 1]);
        }),
        ("Subterranean Spirit", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Subterranean Spirit");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![0, 0, 1, 1]);
            assert_eq!(dmg(&t, s), 0, "protection from red prevents its own damage");
        }),
        ("Fire Ants", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fire Ants");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![0, 0, 1, 1]);
            assert_eq!(dmg(&t, s), 0, "each other creature");
        }),
        ("Wojek Embermage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wojek Embermage");
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P0, "Grizzly Bears");
            let d = t.battlefield(P1, "Wind Drake");
            act(&mut t, P0, s, "damage", &[Entity::Object(w)]).unwrap();
            t.resolve_all();
            assert_eq!(
                marks(&t, &[w, g, d]),
                vec![1, 1, 0],
                "and each other green creature"
            );
        }),
        ("Rakdos Ickspitter", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rakdos Ickspitter");
            let w = at_wurm(&mut t, s, "damage", false);
            assert_eq!(dmg(&t, w), 1);
            assert_eq!(t.life(P1), 19, "its controller loses 1 life");
        }),
        ("Opportunist", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Opportunist");
            let w = t.battlefield(P1, "Craw Wurm");
            let h = t.battlefield(P1, "Hill Giant");
            t.g.objects[h.0 as usize].damage = 1;
            let shock = t.hand(P0, "Shock");
            pay(&mut t, P0, "R");
            t.cast(P0, shock).target(w).go();
            t.resolve_all();
            act(&mut t, P0, s, "damage", &[Entity::Object(w)]).unwrap();
            let c = last_choice(&t);
            assert!(c.contains(&Entity::Object(w)));
            assert!(
                !c.contains(&Entity::Object(h)),
                "Hill Giant wasn't dealt damage"
            );
            t.resolve_all();
            assert_eq!(dmg(&t, w), 3);
        }),
        ("Dwarven Scorcher", || {
            // The creature's controller chooses: take 2 damage, or the creature takes 1.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dwarven Scorcher");
            let w = t.battlefield(P1, "Craw Wurm");
            t.answer_yes(P1, true);
            act(&mut t, P0, s, "damage", &[Entity::Object(w)]).unwrap();
            t.resolve_all();
            assert_eq!((dmg(&t, w), t.life(P1)), (0, 18));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dwarven Scorcher");
            let w = t.battlefield(P1, "Craw Wurm");
            t.answer_yes(P1, false);
            act(&mut t, P0, s, "damage", &[Entity::Object(w)]).unwrap();
            t.resolve_all();
            assert_eq!((dmg(&t, w), t.life(P1)), (1, 20));
        }),
        ("Grapeshot Catapult", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grapeshot Catapult");
            let a = t.battlefield(P1, "Serra Angel");
            t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "damage", &[Entity::Object(a)]).unwrap();
            assert_eq!(
                last_choice(&t),
                vec![Entity::Object(a)],
                "only creatures with flying"
            );
            t.resolve_all();
            assert_eq!(dmg(&t, a), 1);
        }),
        ("Task Mage Assembly", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Task Mage Assembly");
            let w = t.battlefield(P1, "Craw Wurm");
            t.lands(P1, "Wastes", 2);
            assert!(
                act(&mut t, P1, s, "damage", &[Entity::Object(w)]).is_err(),
                "only as a sorcery"
            );
            t.clear_answers();
            t.set_step(P1, Step::PrecombatMain);
            act(&mut t, P1, s, "damage", &[Entity::Object(w)]).unwrap();
            t.resolve_all();
            assert_eq!(dmg(&t, w), 1, "any player may activate it");
        }),
        ("Bjorna, Nightfall Alchemist", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bjorna, Nightfall Alchemist");
            let o = t.battlefield(P0, "Mind Stone");
            let w = at_wurm(&mut t, s, "goad", false);
            assert!(!t.on_battlefield(o));
            assert_eq!(dmg(&t, w), 1);
            assert!(!t.obj_now(w).goaded_by.is_empty(), "goaded");
        }),
        ("Stun Sniper", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stun Sniper");
            pay(&mut t, P0, "1");
            let w = at_wurm(&mut t, s, "damage", false);
            assert_eq!(dmg(&t, w), 1);
            assert!(t.obj_now(w).tapped, "tap that creature");
        }),
        ("Deadeye Duelist", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Deadeye Duelist");
            pay(&mut t, P0, "1");
            t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "damage", &[Entity::Player(P1)]).unwrap();
            assert_eq!(last_choice(&t), vec![Entity::Player(P1)], "target opponent");
            t.resolve_all();
            assert_eq!(t.life(P1), 19);
        }),
        ("Kyren Negotiations", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kyren Negotiations");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Craw Wurm");
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert!(t.obj_now(b).tapped);
            assert!(
                !last_choice(&t)
                    .iter()
                    .any(|e| matches!(e, Entity::Object(_))),
                "no creature"
            );
        }),
        ("Scorched Rusalka", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scorched Rusalka");
            pay(&mut t, P0, "R");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[Entity::Object(b)]);
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            players_only(&t);
            assert!(!t.on_battlefield(b));
        }),
        ("Pyroclastic Elemental", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pyroclastic Elemental");
            pay(&mut t, P0, "1RR");
            t.battlefield(P1, "Craw Wurm");
            assert_eq!(at_p1(&mut t, s, "damage"), 1);
            assert!(last_choice(&t)
                .iter()
                .all(|e| matches!(e, Entity::Player(_))));
        }),
        ("Skirk Fire Marshal", || {
            ruling!(
                "Skirk Fire Marshal",
                "with the appropriate creature type (including this creature)"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skirk Fire Marshal");
            for _ in 0..3 {
                t.battlefield(P0, "Raging Goblin");
            }
            assert!(
                act(&mut t, P0, s, "10 damage", &[]).is_err(),
                "four Goblins"
            );
            t.clear_answers();
            t.battlefield(P0, "Raging Goblin");
            let w = t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "10 damage", &[]).unwrap();
            assert!(
                t.obj_now(s).tapped,
                "tapped itself as one of the five Goblins"
            );
            t.resolve_all();
            assert!(!t.on_battlefield(w));
            assert_eq!((t.life(P0), t.life(P1)), (10, 10));
            assert!(t.on_battlefield(s), "protection from red");
        }),
        ("Hatchet Bully", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hatchet Bully");
            pay(&mut t, P0, "2R");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[Entity::Object(b)]);
            assert_eq!(at_p1(&mut t, s, "2 damage"), 2);
            assert_eq!(t.counters(b, "-1/-1"), 1);
        }),
        ("Molten Vortex", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Molten Vortex");
            pay(&mut t, P0, "R");
            t.hand(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, s, "damage", &[Entity::Player(P1)]).is_err(),
                "no land card"
            );
            t.clear_answers();
            t.hand(P0, "Forest");
            let w = at_wurm(&mut t, s, "damage", true);
            assert_eq!(dmg(&t, w), 2);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Arc-Slogger", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Arc-Slogger");
            pay(&mut t, P0, "R");
            let lib = t.library_size(P0);
            assert_eq!(at_p1(&mut t, s, "damage"), 2);
            assert_eq!(t.library_size(P0), lib - 10, "exiled the top ten");
        }),
        ("Skirsdag Cultist", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skirsdag Cultist");
            pay(&mut t, P0, "R");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[Entity::Object(b)]);
            assert_eq!(at_p1(&mut t, s, "damage"), 2);
            assert!(!t.on_battlefield(b));
        }),
        ("Tar Pitcher", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tar Pitcher");
            let g = t.battlefield(P0, "Raging Goblin");
            t.answer_choose(P0, &[Entity::Object(g)]);
            assert_eq!(at_p1(&mut t, s, "damage"), 2);
            assert!(!t.on_battlefield(g));
        }),
        ("Orcish Mechanics", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Orcish Mechanics");
            let o = t.battlefield(P0, "Mind Stone");
            assert_eq!(at_p1(&mut t, s, "damage"), 2);
            assert!(!t.on_battlefield(o));
        }),
        ("Chainflinger", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chainflinger");
            pay(&mut t, P0, "2R");
            yard(&mut t, P0, 7);
            assert_eq!(at_p1(&mut t, s, "seven or more"), 2);
        }),
        ("Rockcaster Platoon", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rockcaster Platoon");
            pay(&mut t, P0, "4G");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![99, 99, 0, 0]);
            assert_eq!((t.life(P0), t.life(P1)), (18, 18));
        }),
        ("Fire Nation Archers", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fire Nation Archers");
            pay(&mut t, P0, "5");
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (20, 18));
            let tok = super::structure_seed_common::subtype_ids(&t, P0, "Soldier");
            assert_eq!(tok.len(), 1);
            assert_eq!(t.pt(tok[0]), (2, 2));
        }),
        ("Zealot of the God-Pharaoh", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zealot of the God-Pharaoh");
            pay(&mut t, P0, "4R");
            t.battlefield(P1, "Craw Wurm");
            assert_eq!(at_p1(&mut t, s, "damage"), 2);
            assert_eq!(
                last_choice(&t),
                vec![Entity::Player(P1)],
                "an opponent (no planeswalker)"
            );
        }),
        ("Tymaret, the Murder King", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tymaret, the Murder King");
            pay(&mut t, P0, "1R");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(at_p1(&mut t, s, "2 damage"), 2);
            players_only(&t);
            assert!(!t.on_battlefield(b) && t.on_battlefield(s));
        }),
        ("Gruul Guildmage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gruul Guildmage");
            pay(&mut t, P0, "3R");
            let l = t.battlefield(P0, "Forest");
            t.answer_choose(P0, &[Entity::Object(l)]);
            assert_eq!(at_p1(&mut t, s, "2 damage"), 2);
            players_only(&t);
            assert!(!t.on_battlefield(l));
        }),
        ("Fodder Tosser", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fodder Tosser");
            t.hand(P0, "Forest");
            t.battlefield(P1, "Craw Wurm");
            assert_eq!(at_p1(&mut t, s, "damage"), 2);
            players_only(&t);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Heartwood Giant", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Heartwood Giant");
            t.battlefield(P0, "Island");
            assert!(
                act(&mut t, P0, s, "damage", &[Entity::Player(P1)]).is_err(),
                "no Forest"
            );
            t.clear_answers();
            let f = t.battlefield(P0, "Forest");
            assert_eq!(at_p1(&mut t, s, "damage"), 2);
            players_only(&t);
            assert!(!t.on_battlefield(f));
        }),
        ("Shauku's Minion", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shauku's Minion");
            pay(&mut t, P0, "BR");
            let a = t.battlefield(P1, "Serra Angel");
            t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "damage", &[Entity::Object(a)]).unwrap();
            assert_eq!(
                last_choice(&t),
                vec![Entity::Object(a)],
                "only white creatures"
            );
            t.resolve_all();
            assert_eq!(dmg(&t, a), 2);
        }),
        ("Dynavolt Tower", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dynavolt Tower");
            t.g.players[0].counters.insert("energy".into(), 4);
            assert!(
                act(&mut t, P0, s, "damage", &[Entity::Player(P1)]).is_err(),
                "four energy"
            );
            t.clear_answers();
            t.g.players[0].counters.insert("energy".into(), 6);
            assert_eq!(at_p1(&mut t, s, "damage"), 3);
            assert_eq!(t.g.player(P0).counters.get("energy").copied(), Some(1));
        }),
        ("Crackleburr", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crackleburr");
            pay(&mut t, P0, "RR");
            let a = t.battlefield(P0, "Raging Goblin");
            let b = t.battlefield(P0, "Mons's Goblin Raiders");
            t.answer_choose(P0, &[Entity::Object(a), Entity::Object(b)]);
            assert_eq!(at_p1(&mut t, s, "3 damage"), 3);
            assert!(t.obj_now(a).tapped && t.obj_now(b).tapped);
        }),
        ("Infected Vermin", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Infected Vermin");
            pay(&mut t, P0, "3B");
            yard(&mut t, P0, 7);
            let w = t.battlefield(P1, "Craw Wurm");
            act(&mut t, P0, s, "3 damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(dmg(&t, w), 3);
            assert_eq!((t.life(P0), t.life(P1)), (17, 17));
        }),
        ("Chandra, Awakened Inferno", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chandra, Awakened Inferno");
            let w = t.battlefield(P1, "Craw Wurm");
            let e = t.battlefield(P1, "Air Elemental");
            act(&mut t, P0, s, "-3:", &[]).unwrap();
            t.resolve_all();
            assert_eq!(
                marks(&t, &[w, e]),
                vec![3, 0],
                "each non-Elemental creature"
            );
            assert_eq!(t.counters(s, "loyalty"), 3);
            assert!(
                act(&mut t, P0, s, "+2:", &[]).is_err(),
                "one loyalty ability of a permanent each turn"
            );
        }),
        ("Molten-Tail Masticore", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Molten-Tail Masticore");
            pay(&mut t, P0, "4");
            t.graveyard(P0, "Grizzly Bears");
            assert_eq!(at_p1(&mut t, s, "4 damage"), 4);
            assert!(t.in_exile("Grizzly Bears"));
        }),
        ("Hammerfist Giant", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hammerfist Giant");
            let b = board(&mut t);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(marks(&t, &b), vec![0, 0, 99, 99]);
            assert!(!t.on_battlefield(s), "it has no flying either");
            assert_eq!((t.life(P0), t.life(P1)), (16, 16));
        }),
        ("Chandra, Flame's Fury", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chandra, Flame's Fury");
            let w = at_wurm(&mut t, s, "-2:", false);
            assert!(!t.on_battlefield(w));
            assert_eq!(t.life(P1), 18, "2 damage to that creature's controller");
        }),
        ("Fodder Cannon", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fodder Cannon");
            pay(&mut t, P0, "4");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[Entity::Object(b)]);
            let w = at_wurm(&mut t, s, "4 damage", false);
            assert!(!t.on_battlefield(w) && !t.on_battlefield(b));
        }),
        ("Ajani, Outland Chaperone", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ajani, Outland Chaperone");
            let w = t.battlefield(P1, "Craw Wurm");
            let u = t.battlefield(P1, "Hill Giant");
            t.g.tap(w);
            act(&mut t, P0, s, "-2:", &[Entity::Object(w)]).unwrap();
            let c = last_choice(&t);
            assert!(
                c.contains(&Entity::Object(w)) && !c.contains(&Entity::Object(u)),
                "tapped"
            );
            t.resolve_all();
            assert!(!t.on_battlefield(w));
        }),
        ("Aetherflux Reservoir", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aetherflux Reservoir");
            assert!(
                act(&mut t, P0, s, "50 damage", &[Entity::Player(P1)]).is_err(),
                "20 life"
            );
            t.clear_answers();
            t.g.players[0].life = 55;
            act(&mut t, P0, s, "50 damage", &[Entity::Player(P1)]).unwrap();
            assert_eq!(t.life(P0), 5);
            t.resolve_all();
            assert!(t.has_lost(P1));
        }),
        ("Pyre-Sledge Arsonist", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pyre-Sledge Arsonist");
            pay(&mut t, P0, "1");
            let bomb = t.battlefield(P0, "Goblin Bombardment");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Elvish Mystic");
            t.answer_choose(P0, &[Entity::Object(a)]);
            act(&mut t, P0, bomb, "damage", &[Entity::Player(P1)]).unwrap();
            t.answer_choose(P0, &[Entity::Object(b)]);
            act(&mut t, P0, bomb, "damage", &[Entity::Player(P1)]).unwrap();
            t.resolve_all();
            assert_eq!(
                at_p1(&mut t, s, "x damage"),
                2,
                "two permanents sacrificed this turn"
            );
        }),
        ("Knollspine Invocation", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Knollspine Invocation");
            pay(&mut t, P0, "3");
            t.hand(P0, "Hill Giant");
            t.hand(P0, "Gray Ogre");
            x(&mut t, 3);
            assert_eq!(at_p1(&mut t, s, "damage"), 3);
            assert!(
                t.in_graveyard(P0, "Gray Ogre"),
                "the card with mana value 3"
            );
            assert!(t.in_hand(P0, "Hill Giant"));
        }),
        ("Latulla, Keldon Overseer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Latulla, Keldon Overseer");
            pay(&mut t, P0, "2R");
            t.hand(P0, "Forest");
            t.hand(P0, "Island");
            x(&mut t, 2);
            assert_eq!(at_p1(&mut t, s, "damage"), 2);
            assert_eq!(t.hand_size(P0), 0);
        }),
        ("Sparksmith", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sparksmith");
            t.battlefield(P1, "Raging Goblin");
            t.battlefield(P0, "Grizzly Bears");
            let w = at_wurm(&mut t, s, "damage", false);
            assert_eq!(dmg(&t, w), 2, "two Goblins on the battlefield");
            assert_eq!(t.life(P0), 18);
        }),
        ("Wormwood Dryad", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wormwood Dryad");
            pay(&mut t, P0, "GB");
            act(&mut t, P0, s, "forestwalk", &[]).unwrap();
            t.resolve_all();
            assert_eq!(walks(&t, s), vec!["forestwalk"]);
            assert_eq!(t.life(P0), 19);
            act(&mut t, P0, s, "swampwalk", &[]).unwrap();
            t.resolve_all();
            assert_eq!(walks(&t, s), vec!["forestwalk", "swampwalk"]);
            assert_eq!(t.life(P0), 18);
            next_turn(&mut t);
            assert!(walks(&t, s).is_empty(), "until end of turn");
        }),
        ("Penregon Strongbull", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Penregon Strongbull");
            pay(&mut t, P0, "1");
            let o = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "damage", &[]).unwrap();
            assert!(!t.on_battlefield(o));
            t.resolve_all();
            assert_eq!(t.pt(s), (3, 4));
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
        }),
        ("Goblin Cratermaker", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Cratermaker");
            pay(&mut t, P0, "1");
            let o = t.battlefield(P1, "Mind Stone");
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            act(&mut t, P0, s, "choose one", &[Entity::Object(o)]).unwrap();
            t.resolve_all();
            assert!(
                t.in_graveyard(P1, "Mind Stone"),
                "destroy target colorless nonland"
            );
        }),
        ("Dwarven Driller", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dwarven Driller");
            let l = t.battlefield(P1, "Forest");
            t.answer_yes(P1, false);
            act(&mut t, P0, s, "destroy", &[Entity::Object(l)]).unwrap();
            t.resolve_all();
            assert!(!t.on_battlefield(l));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dwarven Driller");
            let l = t.battlefield(P1, "Forest");
            t.answer_yes(P1, true);
            act(&mut t, P0, s, "destroy", &[Entity::Object(l)]).unwrap();
            t.resolve_all();
            assert!(t.on_battlefield(l));
            assert_eq!(t.life(P1), 18, "took 2 damage instead");
        }),
        ("Ral, Caller of Storms", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ral, Caller of Storms");
            add_counters(&mut t, s, "loyalty", 4);
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "-7:", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 7);
            assert!(!t.on_battlefield(w) && t.on_battlefield(mine));
        }),
        ("Atreus, Impulsive Son", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Atreus, Impulsive Son");
            pay(&mut t, P0, "3");
            t.g.players[0].counters.insert("experience".into(), 2);
            act(&mut t, P0, s, "damage", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "drew two, discarded one");
            assert_eq!(t.graveyard_size(P0), 1);
            assert_eq!(t.life(P1), 18);
        }),
    ];
    run_rows(rows);
}
