//! Structure-coverage tests (item `verified-gap-3`, round 2): triggered abilities that deal
//! damage, and triggers on a creature dealing (combat) damage — each alone keeping a
//! round-trip card from being verified. Each case provokes its trigger, checks the damage
//! and its riders, and provokes a near miss for every qualifier; every "may" is declined
//! once and every target restriction gets a decoy.

use super::vg3_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

fn kw(t: &TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.obj_now(id).has_keyword(k)
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

fn mode(t: &mut TestGame, i: usize) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![i]));
}

fn yes_no_asked(t: &TestGame) -> bool {
    t.asked()
        .iter()
        .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::YesNo { .. }))
}

fn lives(t: &TestGame) -> (i32, i32) {
    (t.life(P0), t.life(P1))
}

/// P1 casts `name` during its own turn (aimed at `targets`); it resolves.
fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity]) {
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(t, P1, name, targets);
}

fn p1_upkeep(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
}

/// P0 attacks P1 with `a`, which P1 blocks with `bl`; combat runs to its end.
fn blocked(t: &mut TestGame, a: ObjectId, bl: ObjectId) {
    t.attack(&[(a, pl(P1))], &[(bl, a)]);
    t.resolve_all();
}

/// P1 attacks P0 with `a` (in P1's turn); combat runs to its end.
fn p1_attacks(t: &mut TestGame, a: &[ObjectId]) {
    t.set_step(P1, Step::PrecombatMain);
    let v: Vec<_> = a.iter().map(|c| (*c, pl(P0))).collect();
    t.attack(&v, &[]);
    t.resolve_all();
}

#[test]
fn damage_at_beginning_and_end_of_steps() {
    cr!("503.1a", "513.1a", "603.2", "120.3");
    cases(&[
        // "At the beginning of your upkeep, this enchantment deals 1 damage to each
        // creature and each player."
        ("Festering Evil", |t, n| {
            t.battlefield(P0, n);
            p1_upkeep(t);
            assert_eq!(lives(t), (20, 20), "an opponent's upkeep");
            let e = t.battlefield(P1, "Llanowar Elves");
            let b = t.battlefield(P0, "Grizzly Bears");
            p0_upkeep(t);
            assert_eq!(lives(t), (19, 19));
            assert!(!t.on_battlefield(e));
            assert_eq!(damage(t, b), 1);
        }),
        // "At the beginning of your upkeep, you may have this creature deal 1 damage to
        // target player or planeswalker."
        ("Kyren Sniper", |t, n| {
            let c = t.battlefield(P0, n);
            p1_upkeep(t);
            assert!(!yes_no_asked(t), "an opponent's upkeep");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            p0_upkeep(t);
            assert!(!offered(t).contains(&obj(c)), "a player or planeswalker");
            assert!(offered(t).contains(&obj(pw)), "a planeswalker");
            assert_eq!(lives(t), (20, 19));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_targets(P0, &[pl(P1)]);
            t2.answer_yes(P0, false);
            p0_upkeep(&mut t2);
            assert_eq!(lives(&t2), (20, 20), "declined");
        }),
        // "At the beginning of your end step, this enchantment deals 5 damage to each
        // planeswalker."
        ("Flame Blitz", |t, n| {
            t.set_step(P1, Step::PrecombatMain);
            t.battlefield(P0, n);
            let a = t.battlefield(P1, "Ajani Goldmane");
            let u = t.battlefield(P1, "Ugin, the Spirit Dragon");
            let b = t.battlefield(P1, "Craw Wurm");
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(t.on_battlefield(a), "an opponent's end step");
            assert_eq!(t.counters(u, "loyalty"), 7);
            p0_end(t);
            assert!(!t.on_battlefield(a));
            assert_eq!(t.counters(u, "loyalty"), 2, "5 damage");
            assert_eq!(damage(t, b), 0, "planeswalkers only");
            assert_eq!(lives(t), (20, 20));
        }),
        // "At the beginning of your upkeep, this creature deals 2 damage to each other
        // creature you control."
        ("Cinder Giant", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            p1_upkeep(t);
            assert!(t.on_battlefield(b), "an opponent's upkeep");
            p0_upkeep(t);
            assert!(!t.on_battlefield(b));
            assert_eq!(damage(t, g), 2);
            assert_eq!(
                (damage(t, c), damage(t, theirs)),
                (0, 0),
                "other; you control"
            );
        }),
        // "At the beginning of each player's upkeep, if there are four or more basic land
        // types among lands that player controls, this artifact deals 3 damage to that
        // player."
        ("Mask of Intolerance", |t, n| {
            t.battlefield(P0, n);
            for l in ["Plains", "Island", "Swamp", "Mountain"] {
                t.battlefield(P1, l);
            }
            for l in ["Plains", "Island", "Swamp", "Swamp"] {
                t.battlefield(P0, l);
            }
            p1_upkeep(t);
            assert_eq!(lives(t), (20, 17));
            p0_upkeep(t);
            assert_eq!(lives(t), (20, 17), "three basic land types");
        }),
    ]);
}

#[test]
fn damage_on_entering_casting_and_events() {
    cr!("603.2", "603.6a", "120.3", "601.2i");
    cases(&[
        // "Flurry — Whenever you cast your second spell each turn, this creature deals 2
        // damage to each opponent and you gain 2 life."
        ("Cori Mountain Stalwart", |t, n| {
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.life(P1), 20, "the first spell");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!((t.life(P0), t.life(P1), t.life(PlayerId(2))), (22, 18, 18));
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.life(P1), 18, "the third spell");
            // The next turn (an opponent's): its first and second spells of yours.
            next_turn(t);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(t.life(PlayerId(2)), 18, "the next turn's first spell");
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(
                (t.life(P0), t.life(P1), t.life(PlayerId(2))),
                (24, 10, 16),
                "the next turn's second spell"
            );
            // An opponent's second spell.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t2, P1, "Grizzly Bears", &[]);
            cast_resolve(&mut t2, P1, "Grizzly Bears", &[]);
            assert_eq!(lives(&t2), (20, 20), "an opponent's spells");
        }),
        // "Whenever an opponent casts a Spirit or Arcane spell, Ishi-Ishi deals 2 damage
        // to that player."
        ("Ishi-Ishi, Akki Crackshot", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Raging Poltergeist", &[]);
            p1_casts(t, "Grizzly Bears", &[]);
            assert_eq!(lives(t), (20, 20), "your own Spirit; not Spirit or Arcane");
            p1_casts(t, "Raging Poltergeist", &[]);
            assert_eq!(lives(t), (20, 18));
            p1_casts(t, "Ethereal Haze", &[]);
            assert_eq!(lives(t), (20, 16), "an Arcane spell");
        }),
        // "When this creature enters, it deals 5 damage to target creature an opponent
        // controls that was dealt damage this turn."
        ("Unsparing Boltcaster", |t, n| {
            let w = t.battlefield(P1, "Ancient Brontodon");
            let fresh = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Craw Wurm");
            cast_resolve(t, P0, "Lightning Bolt", &[obj(w)]);
            cast_resolve(t, P0, "Lightning Bolt", &[obj(mine)]);
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(fresh)), "dealt damage this turn");
            assert!(!offered(t).contains(&obj(mine)), "an opponent controls");
            assert_eq!(damage(t, w), 8, "3, then 5");
            assert_eq!(damage(t, fresh), 0);
            // Dealt damage in an earlier turn: not a legal target.
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Ancient Brontodon");
            cast_resolve(&mut t2, P0, "Lightning Bolt", &[obj(w)]);
            next_turn(&mut t2);
            t2.advance_to(P0, Step::PrecombatMain);
            etb(&mut t2, P0, n);
            assert!(
                target_choices(&t2, P0).len() == 1,
                "no legal target: no target choice"
            );
            assert_eq!(damage(&t2, w), 0);
        }),
        // "When Tinybones enters, each opponent discards a card. Whenever a player
        // discards one or more cards, Tinybones deals 1 damage to each opponent."
        ("Tinybones, Pocket Nuisance", |t, n| {
            t.hand(P1, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert_eq!(t.hand_size(P1), 1);
            assert_eq!(lives(t), (20, 19), "an opponent discarded");
            let c = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, c, None);
            t.resolve_all();
            assert_eq!(lives(t), (20, 18), "you discarded: still each opponent");
        }),
        // "Constellation — Whenever this creature or another enchantment you control
        // enters, this creature deals 1 damage to any target."
        ("Forgeborn Oreads", |t, n| {
            ruling!("Forgeborn Oreads", "Enchantments with other card types, such as enchantment creatures, will also cause constellation abilities to trigger.");
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, n);
            assert_eq!(lives(t), (20, 19));
            etb(t, P1, "Glorious Anthem");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(lives(t), (20, 19), "an opponent's; not an enchantment");
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, "Glorious Anthem");
            assert_eq!(lives(t), (20, 18));
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, "Nyx-Fleece Ram");
            assert_eq!(lives(t), (20, 17), "an enchantment creature");
        }),
        // "When Dong Zhou enters, target creature an opponent controls deals damage equal
        // to its power to that player."
        ("Dong Zhou, the Tyrant", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(mine)), "an opponent controls");
            assert_eq!(lives(t), (20, 14));
        }),
        // "Whenever you cast an Elf spell, you may have this creature deal 2 damage to
        // target creature with flying."
        ("Lys Alana Bowmaster", |t, n| {
            t.battlefield(P0, n);
            let bird = t.battlefield(P1, "Serra Angel");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            p1_casts(t, "Llanowar Elves", &[]);
            assert!(
                !yes_no_asked(t),
                "not an Elf spell; an opponent's Elf spell"
            );
            t.set_step(P0, Step::PrecombatMain);
            t.answer_targets(P0, &[obj(bird)]);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Llanowar Elves", &[]);
            assert!(!offered(t).contains(&obj(b)), "with flying");
            assert_eq!(damage(t, bird), 2);
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let bird = t2.battlefield(P1, "Birds of Paradise");
            t2.answer_targets(P0, &[obj(bird)]);
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, "Llanowar Elves", &[]);
            assert!(t2.on_battlefield(bird), "declined");
            assert_eq!(damage(&t2, bird), 0);
        }),
        // "When enchanted creature dies, this Aura deals 3 damage to that creature's
        // controller."
        ("Impending Doom", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (5, 5));
            let other = t.battlefield(P1, "Grizzly Bears");
            kill(t, other);
            assert_eq!(lives(t), (20, 20), "not the enchanted creature");
            kill(t, b);
            assert_eq!(lives(t), (20, 17));
        }),
        // "Whenever another Goblin you control is put into a graveyard from the
        // battlefield, you may have this enchantment deal 1 damage to target player or
        // planeswalker."
        ("Boggart Shenanigans", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Swab Goblin");
            kill(t, b);
            kill(t, theirs);
            assert!(!yes_no_asked(t), "not a Goblin; an opponent's Goblin");
            let g = t.battlefield(P0, "Swab Goblin");
            let x = t.battlefield(P1, "Grizzly Bears");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            kill(t, g);
            assert!(offered(t).contains(&obj(pw)), "a planeswalker");
            assert!(!offered(t).contains(&obj(x)), "a player or planeswalker");
            assert_eq!(lives(t), (20, 19));
            let g = t.battlefield(P0, "Swab Goblin");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, false);
            kill(t, g);
            assert_eq!(lives(t), (20, 19), "declined");
            t.clear_answers();
            let s = t.named_on_battlefield(n)[0];
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            kill(t, s);
            assert_eq!(lives(t), (20, 19), "another: not itself (a Kindred Goblin)");
        }),
        // "Whenever another creature you control dies, it deals damage equal to its power
        // to target player or planeswalker."
        ("Stalking Vengeance", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Craw Wurm");
            kill(t, theirs);
            assert_eq!(lives(t), (20, 20), "an opponent's creature");
            let w = t.battlefield(P0, "Craw Wurm");
            t.answer_targets(P0, &[pl(P1)]);
            kill(t, w);
            assert!(!offered(t).contains(&obj(c)), "a player or planeswalker");
            assert_eq!(lives(t), (20, 14));
            t.answer_targets(P0, &[pl(P1)]);
            kill(t, c);
            t.clear_answers();
            assert_eq!(lives(t), (20, 14), "another: not itself");
        }),
        // "When you cycle this card, you may have it deal 1 damage to any target."
        ("Solar Blast", |t, n| {
            let c = t.hand(P0, n);
            t.battlefield(P0, "Wastes");
            t.lands(P0, "Mountain", 2);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            super::structure_activated_2::act(t, P0, c, "cycling", &[]).expect("cycling");
            t.resolve_all();
            assert_eq!(lives(t), (20, 19));
            assert_eq!(t.hand_size(P0), 1, "drew a card");
            let mut t2 = TestGame::new(2);
            let c = t2.hand(P0, n);
            t2.battlefield(P0, "Wastes");
            t2.lands(P0, "Mountain", 2);
            t2.answer_targets(P0, &[pl(P1)]);
            t2.answer_yes(P0, false);
            super::structure_activated_2::act(&mut t2, P0, c, "cycling", &[]).expect("cycling");
            t2.resolve_all();
            assert_eq!(lives(&t2), (20, 20), "declined");
        }),
        // "Whenever another Villain and/or artifact you control enters, this creature
        // deals 1 damage to target opponent."
        ("HYDRA Assault Robot", |t, n| {
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, n);
            t.clear_answers();
            assert_eq!(
                lives(t),
                (20, 20),
                "another: not itself (an artifact Villain)"
            );
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(
                lives(t),
                (20, 20),
                "an opponent's artifact; not a Villain or artifact"
            );
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, "Sol Ring");
            assert!(!offered(t).contains(&pl(P0)), "an opponent");
            assert_eq!(lives(t), (20, 19));
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, "Minotaur, Roxxon CEO");
            assert_eq!(lives(t), (20, 18), "a nonartifact Villain");
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, "Titanium Man");
            assert_eq!(lives(t), (20, 17), "an artifact Villain: once");
        }),
        // "Blood Chalice — Whenever another creature you control dies, this creature
        // deals 1 damage to any target."
        ("Sanguinary Priest", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            kill(t, theirs);
            assert_eq!(lives(t), (20, 20), "an opponent's creature");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P1)]);
            kill(t, b);
            assert_eq!(lives(t), (21, 19), "1 damage, and lifelink");
            t.answer_targets(P0, &[pl(P1)]);
            kill(t, c);
            t.clear_answers();
            assert_eq!(lives(t), (21, 19), "another: not itself");
        }),
        // "Whenever you cast a multicolored spell, this enchantment deals X damage to any
        // target, where X is the number of colors that spell is."
        ("Mana Cannons", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(lives(t), (20, 17), "a monocolored spell: the Bolt only");
            let h = pay(t, P0, "Lightning Helix");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.cast(P0, h).go();
            t.resolve_all();
            assert_eq!(lives(t), (23, 12), "2 from the Cannons, 3 from the Helix");
            p1_casts(t, "Lightning Helix", &[pl(P0)]);
            assert_eq!(lives(t), (20, 15), "an opponent's spell: the Helix only");
        }),
        // "Whenever a creature is dealt damage, this enchantment deals that much damage to
        // that creature's controller."
        ("Repercussion", |t, n| {
            t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, "Lightning Bolt", &[obj(w)]);
            assert_eq!(lives(t), (20, 17));
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(lives(t), (20, 14), "a player dealt damage: no trigger");
        }),
        // "Landfall — Whenever a land you control enters, Koth deals 1 damage to each
        // opponent. If that land is a Mountain, add {R}."
        ("Koth, the Geomancer", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Mountain");
            assert_eq!(lives(t), (20, 20), "an opponent's land");
            etb(t, P0, "Forest");
            assert_eq!(lives(t), (20, 19));
            assert_eq!(
                t.g.player(P0).mana_pool.count(ManaType::R),
                0,
                "not a Mountain"
            );
            etb(t, P0, "Mountain");
            assert_eq!(lives(t), (20, 18));
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 1);
        }),
        // "Whenever an opponent casts a creature spell, this enchantment deals 2 damage to
        // that player unless they pay {2}."
        ("Soul Barrier", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(lives(t), (20, 20), "your own spell");
            t.answer_yes(P1, true);
            p1_casts(t, "Grizzly Bears", &[]);
            assert_eq!(lives(t), (20, 18), "can't pay: no mana left");
            t.clear_answers();
            p1_casts(t, "Lightning Bolt", &[pl(P0)]);
            assert_eq!(lives(t), (17, 18), "not a creature spell");
            t.lands(P1, "Wastes", 2);
            t.answer_yes(P1, true);
            p1_casts(t, "Grizzly Bears", &[]);
            assert_eq!(lives(t), (17, 18), "paid {{2}}");
            t.lands(P1, "Wastes", 2);
            t.answer_yes(P1, false);
            p1_casts(t, "Grizzly Bears", &[]);
            assert_eq!(lives(t), (17, 16), "able to pay, declined");
            assert_eq!(untapped(t, P1, "Wastes"), 2, "it could have paid {{2}}");
        }),
        // "Whenever you discard one or more cards, Spider-Man deals that much damage to
        // any target."
        ("Spider-Man, New Champion", |t, n| {
            t.battlefield(P0, n);
            let theirs = t.hand(P1, "Grizzly Bears");
            t.g.discard(P1, theirs, None);
            t.resolve_all();
            assert_eq!(lives(t), (20, 20), "an opponent discarded");
            assert!(
                target_choices(t, P0).is_empty(),
                "an opponent discarded: no trigger"
            );
            let a = t.hand(P0, "Grizzly Bears");
            let b = t.hand(P0, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P1)]);
            t.g.discard_together(&[(P0, a), (P0, b)], None);
            t.resolve_all();
            assert_eq!(lives(t), (20, 18));
        }),
        // "Bio-Plasmic Scream — Whenever you cast a creature spell with mana value 5 or
        // greater, this creature deals 5 damage to any target."
        ("Screamer-Killer", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(lives(t), (20, 20), "mana value 2");
            t.answer_targets(P0, &[pl(P1)]);
            cast_resolve(t, P0, "Spined Wurm", &[]);
            assert_eq!(lives(t), (20, 15), "mana value 5");
            cast_resolve(t, P0, "Overwhelming Forces", &[pl(P1)]);
            assert_eq!(lives(t), (20, 15), "a noncreature spell");
            p1_casts(t, "Spined Wurm", &[]);
            assert_eq!(lives(t), (20, 15), "an opponent's spell");
            assert_eq!(target_choices(t, P0).len(), 2, "no other trigger");
        }),
        // "When this creature enters, it deals 5 damage to target opponent unless that
        // player sacrifices a creature of their choice."
        ("Demanding Dragon", |t, n| {
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, n);
            assert_eq!(lives(t), (20, 15), "no creature to sacrifice");
            assert!(!target_choices(t, P0)[0].contains(&pl(P0)), "an opponent");
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            let r = t2.battlefield(P1, "Sol Ring");
            t2.answer_targets(P0, &[pl(P1)]);
            t2.answer_yes(P1, true);
            t2.answer_choose(P1, &[obj(b)]);
            etb(&mut t2, P0, n);
            assert!(!last_offered(&t2).contains(&obj(r)), "a creature");
            assert!(!t2.on_battlefield(b));
            assert_eq!(lives(&t2), (20, 20), "sacrificed instead");
            let mut t3 = TestGame::new(2);
            let b = t3.battlefield(P1, "Grizzly Bears");
            t3.answer_targets(P0, &[pl(P1)]);
            t3.answer_yes(P1, false);
            etb(&mut t3, P0, n);
            assert!(t3.on_battlefield(b), "declined to sacrifice");
            assert_eq!(lives(&t3), (20, 15));
        }),
        // "When this Aura enters, it deals 1 damage to enchanted creature. Enchanted
        // creature gets +3/+0 and has trample."
        ("Tilonalli's Crown", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(damage(t, b), 1);
            assert_eq!(t.pt(b), (5, 2));
            assert!(kw(t, b, K::Trample));
        }),
        // "Whenever enchanted creature becomes tapped, this Aura deals 3 damage to that
        // creature's controller unless that player pays {3}."
        ("Seizures", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let other = t.battlefield(P1, "Grizzly Bears");
            t.g.tap(other);
            t.resolve_all();
            assert_eq!(lives(t), (20, 20), "not the enchanted creature");
            t.g.tap(b);
            t.resolve_all();
            assert_eq!(lives(t), (20, 17), "can't pay: no mana");
            t.g.untap(b);
            t.lands(P1, "Wastes", 3);
            t.answer_yes(P1, true);
            t.g.tap(b);
            t.resolve_all();
            assert_eq!(lives(t), (20, 17), "paid {{3}}");
            assert_eq!(untapped(t, P1, "Wastes"), 0);
            t.g.untap(b);
            t.lands(P1, "Wastes", 3);
            t.answer_yes(P1, false);
            t.g.tap(b);
            t.resolve_all();
            assert_eq!(lives(t), (20, 14), "able to pay, declined");
            assert_eq!(untapped(t, P1, "Wastes"), 3);
        }),
        // "Whenever an opponent draws a card, if you control a red permanent, you may have
        // this creature deal 1 damage to that player."
        ("Kederekt Parasite", |t, n| {
            ruling!("Kederekt Parasite", "the ability won't trigger at all unless you control a permanent of the specified color");
            t.battlefield(P0, n);
            t.battlefield(P1, "Swab Goblin");
            t.g.draw_cards(P1, 1);
            t.resolve_all();
            assert!(
                !yes_no_asked(t),
                "no red permanent you control (only the opponent's)"
            );
            t.battlefield(P0, "Swab Goblin");
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert!(!yes_no_asked(t), "you drew");
            t.answer_yes(P0, true);
            t.g.draw_cards(P1, 1);
            t.resolve_all();
            assert_eq!(lives(t), (20, 19));
            t.answer_yes(P0, false);
            t.g.draw_cards(P1, 1);
            t.resolve_all();
            assert_eq!(lives(t), (20, 19), "declined");
        }),
    ]);
}

#[test]
fn damage_in_combat() {
    cr!("508.1m", "509.1h", "510.2", "603.2", "120.3");
    cases(&[
        // "Whenever this creature deals damage to a player, tap target land that player
        // controls. That land doesn't untap during its controller's next untap step."
        ("Mana Skimmer", |t, n| {
            let c = t.battlefield(P0, n);
            let f = t.battlefield(P1, "Forest");
            let mine = t.battlefield(P0, "Forest");
            t.answer_targets(P0, &[obj(f)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(mine)), "that player controls");
            assert!(tapped(t, f));
            t.advance_to(P1, Step::PrecombatMain);
            assert!(
                tapped(t, f),
                "doesn't untap in its controller's next untap step"
            );
            t.advance_to(P1, Step::Upkeep);
            assert!(!tapped(t, f), "untaps the one after");
        }),
        // "Whenever enchanted creature deals damage to you, this Aura deals that much
        // damage to that creature's controller."
        ("Backfire", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(w)]);
            let other = t.battlefield(P1, "Grizzly Bears");
            p1_attacks(t, &[w, other]);
            assert_eq!(lives(t), (12, 14), "6 back, not the unenchanted Bears' 2");
            // Damage to a creature, not to you: no trigger.
            next_turn(t);
            t.advance_to(P1, Step::PrecombatMain);
            let bl = t.battlefield(P0, "Ancient Brontodon");
            t.attack(&[(w, pl(P0))], &[(bl, w)]);
            t.resolve_all();
            assert_eq!(damage(t, bl), 6);
            assert_eq!(lives(t), (12, 14), "dealt damage to a creature");
        }),
        // "Whenever this creature becomes blocked, it deals 2 damage to each attacking
        // creature and each blocking creature."
        ("Goblin Swine-Rider", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(c, pl(P1)), (b, pl(P1))], &[(w, c)]);
            t.resolve_all();
            assert!(!t.on_battlefield(b) && !t.on_battlefield(c));
            assert_eq!(damage(t, w), 2);
            assert_eq!(damage(t, idle), 0, "not blocking");
            assert_eq!(lives(t), (20, 20));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            attack_p1(&mut t2, &[c]);
            assert!(t2.on_battlefield(c), "unblocked: no trigger");
            assert_eq!(lives(&t2), (20, 19));
        }),
        // "Whenever this creature deals combat damage to a player, it deals 1 damage to
        // each creature that player controls."
        ("Shockmaw Dragon", |t, n| {
            let c = t.battlefield(P0, n);
            let e = t.battlefield(P1, "Llanowar Elves");
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Llanowar Elves");
            attack_p1(t, &[c]);
            assert!(!t.on_battlefield(e));
            assert_eq!(damage(t, b), 1);
            assert!(t.on_battlefield(mine));
            assert_eq!(damage(t, c), 0);
        }),
        // "Whenever this creature deals combat damage to a creature, that creature's
        // controller loses 2 life unless they pay {2}."
        ("Death Charmer", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            t.answer_yes(P1, true);
            blocked(t, c, w);
            assert_eq!(lives(t), (20, 18), "can't pay");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let w = t2.battlefield(P1, "Craw Wurm");
            t2.lands(P1, "Wastes", 2);
            t2.answer_yes(P1, true);
            blocked(&mut t2, c, w);
            assert_eq!(lives(&t2), (20, 20), "paid {{2}}");
            let mut t4 = TestGame::new(2);
            let c = t4.battlefield(P0, n);
            let w = t4.battlefield(P1, "Craw Wurm");
            t4.lands(P1, "Wastes", 2);
            t4.answer_yes(P1, false);
            blocked(&mut t4, c, w);
            assert_eq!(lives(&t4), (20, 18), "able to pay, declined");
            let mut t3 = TestGame::new(2);
            let c = t3.battlefield(P0, n);
            attack_p1(&mut t3, &[c]);
            assert_eq!(
                lives(&t3),
                (20, 18),
                "combat damage to a player: no trigger"
            );
        }),
        // "Whenever this creature deals damage, choose one — • Each player loses 1 life.
        // • Each player gains 1 life."
        ("Putrid Warrior", |t, n| {
            let c = t.battlefield(P0, n);
            mode(t, 0);
            attack_p1(t, &[c]);
            assert_eq!(lives(t), (19, 17));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            mode(&mut t2, 1);
            attack_p1(&mut t2, &[c]);
            assert_eq!(lives(&t2), (21, 19));
        }),
        // "Whenever enchanted creature attacks, it deals 2 damage to any target."
        ("Extra Arms", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let e = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(e)]);
            attack_p1(t, &[b, other]);
            assert_eq!(damage(t, e), 2);
            assert_eq!(lives(t), (20, 16), "one trigger: the enchanted creature");
        }),
        // "Whenever a creature you control becomes blocked, this enchantment deals 1
        // damage to any target."
        ("Close Quarters", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[b]);
            assert_eq!(lives(t), (20, 18), "unblocked");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            let w = t2.battlefield(P1, "Craw Wurm");
            t2.answer_targets(P0, &[pl(P1)]);
            blocked(&mut t2, b, w);
            assert_eq!(lives(&t2), (20, 19));
            // An opponent's creature becoming blocked: no trigger.
            let mut t3 = TestGame::new(2);
            t3.battlefield(P0, n);
            let bl = t3.battlefield(P0, "Craw Wurm");
            t3.set_step(P1, Step::PrecombatMain);
            let a = t3.battlefield(P1, "Grizzly Bears");
            t3.attack(&[(a, pl(P0))], &[(bl, a)]);
            t3.resolve_all();
            assert!(target_choices(&t3, P0).is_empty(), "a creature you control");
            assert_eq!(lives(&t3), (20, 20));
        }),
        // "Battalion — Whenever this creature and at least two other creatures attack,
        // this creature deals 1 damage to any target."
        ("Bomber Corps", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P1)]);
            attack_p1(t, &[c, a]);
            t.clear_answers();
            assert_eq!(lives(t), (20, 17), "one other attacker: combat damage only");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let a = t2.battlefield(P0, "Grizzly Bears");
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.answer_targets(P0, &[pl(P1)]);
            attack_p1(&mut t2, &[c, a, b]);
            assert_eq!(lives(&t2), (20, 14));
            let mut t3 = TestGame::new(2);
            t3.battlefield(P0, n);
            let a = t3.battlefield(P0, "Grizzly Bears");
            let b = t3.battlefield(P0, "Grizzly Bears");
            let d = t3.battlefield(P0, "Grizzly Bears");
            attack_p1(&mut t3, &[a, b, d]);
            assert!(target_choices(&t3, P0).is_empty(), "it didn't attack");
            assert_eq!(lives(&t3), (20, 14));
        }),
        // "Whenever Titanium Man attacks, choose one — • Titanium Man gains flying until
        // end of turn. • Titanium Man deals 1 damage to any target."
        ("Titanium Man", |t, n| {
            let c = t.battlefield(P0, n);
            mode(t, 0);
            attack_p1(t, &[c]);
            assert!(kw(t, c, K::Flying));
            assert_eq!(lives(t), (20, 17));
            next_turn(t);
            assert!(!kw(t, c, K::Flying), "until end of turn");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            mode(&mut t2, 1);
            t2.answer_targets(P0, &[pl(P1)]);
            attack_p1(&mut t2, &[c]);
            assert!(!kw(&t2, c, K::Flying));
            assert_eq!(lives(&t2), (20, 16));
        }),
        // "Whenever Zhang Liao deals damage to an opponent, that opponent discards a
        // card."
        ("Zhang Liao, Hero of Hefei", |t, n| {
            let c = t.battlefield(P0, n);
            t.hand(P1, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            attack_p1(t, &[c]);
            assert_eq!(t.hand_size(P1), 1);
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.hand(P1, "Grizzly Bears");
            let bl = t2.battlefield(P1, "Ancient Brontodon");
            blocked(&mut t2, c, bl);
            assert_eq!(damage(&t2, bl), 3);
            assert_eq!(t2.hand_size(P1), 1, "damage to a creature");
        }),
        // "Whenever this creature becomes blocked, you may have it deal 1 damage to any
        // target."
        ("Karplusan Wolverine", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            blocked(t, c, w);
            assert_eq!(lives(t), (20, 19));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let w = t2.battlefield(P1, "Craw Wurm");
            t2.answer_targets(P0, &[pl(P1)]);
            t2.answer_yes(P0, false);
            blocked(&mut t2, c, w);
            assert_eq!(lives(&t2), (20, 20), "declined");
        }),
        // "Whenever this creature deals damage to a creature, this creature deals 3 damage
        // to that creature's controller and 3 damage to you."
        ("Bellowing Fiend", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!(lives(t), (20, 17), "damage to a player: no trigger");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let b = t2.battlefield(P1, "Birds of Paradise");
            blocked(&mut t2, c, b);
            assert!(!t2.on_battlefield(b));
            assert_eq!(lives(&t2), (17, 17));
        }),
        // "Whenever this creature deals combat damage to a player, you may sacrifice it.
        // If you do, this creature deals 3 damage to that player."
        ("Furnace Scamp", |t, n| {
            let c = t.battlefield(P0, n);
            t.answer_yes(P0, true);
            attack_p1(t, &[c]);
            assert_eq!(lives(t), (20, 16));
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            attack_p1(&mut t2, &[c]);
            assert_eq!(lives(&t2), (20, 19), "declined");
            assert!(t2.on_battlefield(c));
        }),
        // "Whenever enchanted creature deals damage, this Aura deals that much damage to
        // that creature."
        ("Guilty Conscience", |t, n| {
            let w = t.battlefield(P1, "Keepers of the Faith");
            cast_resolve(t, P0, n, &[obj(w)]);
            let other = t.battlefield(P1, "Grizzly Bears");
            p1_attacks(t, &[w, other]);
            assert_eq!(t.life(P0), 16);
            assert_eq!(damage(t, w), 2, "dealt 2, so 2 to itself");
            assert_eq!(damage(t, other), 0, "not enchanted");
        }),
        // "Whenever this creature deals combat damage to a player, reveal the top card of
        // your library and put that card into your hand. You gain life equal to its mana
        // value."
        ("Augury Adept", |t, n| {
            let c = t.battlefield(P0, n);
            t.library_top(P0, "Craw Wurm");
            attack_p1(t, &[c]);
            assert!(t.in_hand(P0, "Craw Wurm"));
            assert_eq!(lives(t), (26, 18));
        }),
        // "Whenever this creature deals combat damage to a player, untap target creature
        // or land."
        ("Initiate's Companion", |t, n| {
            let c = t.battlefield(P0, n);
            let f = t.battlefield(P0, "Forest");
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(f);
            t.g.tap(r);
            t.g.tap(b);
            t.answer_targets(P0, &[obj(f)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(r)), "a creature or land");
            assert!(offered(t).contains(&obj(b)), "a creature");
            assert!(!tapped(t, f));
        }),
        // "Whenever this creature deals combat damage to a player, you gain 1 life and draw
        // a card."
        ("Jeskai Shrinekeeper", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!((t.life(P0), t.hand_size(P0)), (21, 1));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let b = t2.battlefield(P1, "Birds of Paradise");
            blocked(&mut t2, c, b);
            assert!(!t2.on_battlefield(b));
            assert_eq!((t2.life(P0), t2.hand_size(P0)), (20, 0), "blocked");
        }),
        // "Whenever this creature deals combat damage to a player, you may sacrifice it.
        // If you do, draw three cards."
        ("Impaler Shrike", |t, n| {
            let c = t.battlefield(P0, n);
            t.answer_yes(P0, true);
            attack_p1(t, &[c]);
            assert_eq!(t.hand_size(P0), 3);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            attack_p1(&mut t2, &[c]);
            assert_eq!(t2.hand_size(P0), 0, "declined");
            assert!(t2.on_battlefield(c));
        }),
        // "Whenever this creature deals combat damage to a player, you gain 1 life for each
        // artifact that player controls."
        ("Emissary of Hope", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Sol Ring");
            t.battlefield(P1, "Sol Ring");
            t.battlefield(P0, "Sol Ring");
            attack_p1(t, &[c]);
            assert_eq!(lives(t), (22, 18));
        }),
        // "Whenever this creature deals combat damage to a player, untap up to one target
        // creature."
        ("Zephyr Winder", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            t.g.tap(b);
            t.g.tap(r);
            t.answer_targets(P0, &[obj(b)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(!tapped(t, b));
        }),
        // "Whenever Black Widow deals combat damage to an opponent, you and that player
        // each draw two cards."
        ("Black Widow, Intel Expert", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (2, 2));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let bl = t2.battlefield(P1, "Ancient Brontodon");
            blocked(&mut t2, c, bl);
            assert_eq!(damage(&t2, bl), 3);
            assert_eq!(
                (t2.hand_size(P0), t2.hand_size(P1)),
                (0, 0),
                "damage to a creature"
            );
        }),
        // "Whenever a Goblin deals combat damage to a player, that player discards a card."
        ("Cabal Slaver", |t, n| {
            t.battlefield(P0, n);
            t.hand(P1, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[b]);
            assert_eq!(t.hand_size(P1), 2, "not a Goblin");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.hand(P1, "Grizzly Bears");
            t2.hand(P1, "Grizzly Bears");
            let g = t2.battlefield(P0, "Swab Goblin");
            attack_p1(&mut t2, &[g]);
            assert_eq!(t2.hand_size(P1), 1);
        }),
    ]);
}
