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
    cr!("602.2", "118.3", "120.3a", "120.3e", "115.1", "115.4");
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
            assert_eq!(at_p1(&mut t, s, "3 damage"), 3);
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
