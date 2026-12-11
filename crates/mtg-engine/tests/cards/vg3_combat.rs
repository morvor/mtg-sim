//! Structure-coverage tests (item `verified-gap-3`): attack, block, becomes-blocked,
//! damage and is-dealt-damage triggered abilities, each alone keeping a round-trip card
//! from being verified. Each case runs a combat (or deals the damage) and checks what the
//! trigger did, with a decoy for every target restriction and every "each" filter.

use super::vg3_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// P1 attacks P0 with a `attacker` it controls; P0 blocks with `blocker`.
fn p1_attacks(t: &mut TestGame, attacker: &str, blocker: ObjectId) -> ObjectId {
    t.set_step(P1, Step::PrecombatMain);
    let a = t.battlefield(P1, attacker);
    t.attack(&[(a, pl(P0))], &[(blocker, a)]);
    t.resolve_all();
    a
}

/// P0 attacks P1 with `a`; P1 blocks it with `blocker`.
fn blocked_by(t: &mut TestGame, a: ObjectId, blocker: ObjectId) {
    t.attack(&[(a, pl(P1))], &[(blocker, a)]);
    t.resolve_all();
}

fn bolt(t: &mut TestGame, target: ObjectId) {
    cast_resolve(t, P0, "Lightning Bolt", &[obj(target)]);
}

#[test]
fn attack_triggers() {
    cr!("508.1m", "508.2a", "509.1i", "603.2", "603.6a", "506.4");
    cases(&[
        // "Whenever this creature attacks, bolster 1."
        ("Dromoka Captain", |t, n| {
            let c = with_p1p1(t, P0, n, 1);
            let e = t.battlefield(P0, "Llanowar Elves");
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[c]);
            assert_eq!(t.counters(e, "+1/+1"), 1, "the least toughness");
            assert_eq!(t.counters(c, "+1/+1"), 1);
            assert_eq!(t.counters(b, "+1/+1"), 0);
            ruling!(
                "Dromoka Captain",
                "That could be the creature with the bolster ability"
            );
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            attack_p1(&mut t2, &[c]);
            assert_eq!(t2.counters(c, "+1/+1"), 1, "a 1/1: itself");
            assert_eq!(t2.counters(b, "+1/+1"), 0);
        }),
        // "Whenever this creature attacks or blocks, scry 2."
        ("Sapphire Dragon // Psionic Pulse", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!(scries(t), vec![2]);
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            p1_attacks(&mut t2, "Grizzly Bears", c);
            assert_eq!(scries(&t2), vec![2], "it blocked");
        }),
        // "Whenever this creature attacks, tap all artifacts."
        ("Roaring Slagwurm", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P0, "Sol Ring");
            let f = t.battlefield(P1, "Forest");
            attack_p1(t, &[c]);
            assert!(tapped(t, a) && tapped(t, b));
            assert!(!tapped(t, f));
        }),
        // "Whenever Hurska attacks, create a Food token."
        ("Hurska Sweet-Tooth", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact);
        }),
        // "Whenever you attack, you may mill a card."
        ("Madame Web, Clairvoyant", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            attack_p1(t, &[b]);
            assert_eq!((t.graveyard_size(P0), t.library_size(P0)), (1, 29));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.answer_yes(P0, false);
            attack_p1(&mut t2, &[b]);
            assert_eq!(t2.graveyard_size(P0), 0, "declined");
        }),
        // "Whenever this creature attacks or blocks, sacrifice a land."
        ("Lesser Gargadon", |t, n| {
            let c = t.battlefield(P0, n);
            t.lands(P0, "Forest", 2);
            t.battlefield(P1, "Forest");
            attack_p1(t, &[c]);
            assert_eq!(count_named(t, P0, "Forest"), 1);
            assert_eq!(count_named(t, P1, "Forest"), 1);
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.lands(P0, "Forest", 2);
            p1_attacks(&mut t2, "Grizzly Bears", c);
            assert_eq!(count_named(&t2, P0, "Forest"), 1, "it blocked");
        }),
        // "Whenever this creature attacks, untap target nonland permanent."
        ("Thistledown Players", |t, n| {
            let c = t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            let f = t.battlefield(P0, "Forest");
            t.g.tap(r);
            t.g.tap(f);
            t.answer_targets(P0, &[obj(r)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(f)), "nonland");
            assert!(!tapped(t, r));
        }),
        // "Whenever a creature attacks, this artifact deals 1 damage to it."
        ("Caltrops", |t, n| {
            t.battlefield(P1, n);
            let a = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Hill Giant");
            t.attack(&[(a, pl(P1))], &[]);
            assert_eq!(damage(t, a), 1);
            assert_eq!(damage(t, home), 0);
        }),
        // "Whenever a Bat you control attacks, you gain 1 life."
        ("Zoraline, Cosmos Caller", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_yes(P0, false);
            attack_p1(t, &[c, b]);
            assert_eq!(t.life(P0), 21, "only the Bat");
        }),
        // "Whenever this creature attacks, untap target creature or land."
        ("Civic Gardener", |t, n| {
            let c = t.battlefield(P0, n);
            let f = t.battlefield(P0, "Forest");
            let r = t.battlefield(P0, "Sol Ring");
            t.g.tap(f);
            t.g.tap(r);
            t.answer_targets(P0, &[obj(f)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(r)));
            assert!(!tapped(t, f));
        }),
        // "Whenever War Machine attacks, tap up to one target creature."
        ("War Machine, James Rhodes", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(r)));
            assert!(tapped(t, b));
        }),
        // "Whenever this creature attacks or blocks, sacrifice a creature."
        ("Daemogoth Titan", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_choose(P0, &[obj(b)]);
            attack_p1(t, &[c]);
            let ch = last_offered(t);
            assert!(
                ch.contains(&obj(b)) && ch.contains(&obj(c)),
                "a creature it controls"
            );
            assert!(!ch.contains(&obj(theirs)));
            assert_eq!(t.zone(b), Zone::Graveyard(P0));
            assert!(t.on_battlefield(c) && t.on_battlefield(theirs));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.answer_choose(P0, &[obj(b)]);
            p1_attacks(&mut t2, "Raging Goblin", c);
            assert_eq!(t2.zone(b), Zone::Graveyard(P0), "it blocked");
        }),
        // "Whenever this creature attacks, untap target artifact or creature."
        ("Cat-Owl", |t, n| {
            let c = t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            let f = t.battlefield(P0, "Forest");
            t.g.tap(r);
            t.g.tap(f);
            t.answer_targets(P0, &[obj(r)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(f)));
            assert!(!tapped(t, r));
        }),
        // "Whenever you attack, draw a card, then discard a card."
        ("Boosted Sloop", |t, n| {
            ruling!(
                "Boosted Sloop",
                "Attacking with any creature will cause the second ability to trigger"
            );
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.hand(P0, "Hill Giant");
            t.answer_choose(P0, &[obj(g)]);
            attack_p1(t, &[b]);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(t.zone(g), Zone::Graveyard(P0));
        }),
        // "Whenever this creature attacks, exile target card from a graveyard."
        ("Ashnod's Harvester", |t, n| {
            let c = t.battlefield(P0, n);
            let g = t.graveyard(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(g)]);
            attack_p1(t, &[c]);
            assert_eq!(t.zone(g), Zone::Exile);
        }),
        // "Whenever this creature attacks or blocks, each player mills a card."
        ("Tenured Oilcaster", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!((t.graveyard_size(P0), t.graveyard_size(P1)), (1, 1));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            p1_attacks(&mut t2, "Hill Giant", c);
            assert_eq!(
                (t2.graveyard_size(P0), t2.graveyard_size(P1)),
                (1, 1),
                "it blocked"
            );
        }),
        // "Whenever this creature attacks, each player creates a Treasure token."
        ("Marching Duodrone", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_tokens(t, P0, 1, "Treasure", None, &[], CardType::Artifact);
            assert_tokens(t, P1, 1, "Treasure", None, &[], CardType::Artifact);
        }),
        // "Whenever this creature attacks, each player gets two rad counters."
        ("Screeching Scorchbeast", |t, n| {
            let c = t.battlefield(P0, n);
            t.attack(&[(c, pl(P1))], &[]);
            for p in [P0, P1] {
                assert_eq!(t.g.player(p).counters.get("rad").copied(), Some(2));
            }
        }),
        // "Whenever this creature attacks, untap up to one other target creature."
        ("Triceraton Regenta", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(b);
            t.answer_targets(P0, &[obj(b)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(c)), "other");
            assert!(!tapped(t, b));
        }),
        // "Whenever this creature attacks, you may tap up to two target creatures."
        ("Cho-Arrim Bruiser", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let d = t.battlefield(P1, "Craw Wurm");
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(a), obj(b)]);
            attack_p1(t, &[c]);
            assert!(tapped(t, a) && tapped(t, b));
            assert!(!tapped(t, d));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let a = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_yes(P0, false);
            t2.answer_targets(P0, &[obj(a)]);
            attack_p1(&mut t2, &[c]);
            assert!(!tapped(&t2, a), "declined");
        }),
        // "Whenever Rhys attacks, you gain 1 life for each Elf you control."
        ("Rhys the Exiled", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Llanowar Elves");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Llanowar Elves");
            attack_p1(t, &[c]);
            assert_eq!(t.life(P0), 22);
        }),
        // "Whenever a creature attacks you, its controller loses 1 life."
        ("Hissing Miasma", |t, n| {
            t.battlefield(P0, n);
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P0)), (b, pl(P0))], &[]);
            assert_eq!(t.life(P1), 18, "1 per attacker");
            assert_eq!(t.life(P0), 16, "combat damage only");
        }),
        // "Rosarius — Whenever this creature attacks, it gains indestructible until end of
        // turn."
        ("Primaris Chaplain", |t, n| {
            let c = t.battlefield(P0, n);
            t.attack(&[(c, pl(P1))], &[]);
            assert!(t.obj_now(c).has_keyword(KeywordKind::Indestructible));
            next_turn(t);
            assert!(!t.obj_now(c).has_keyword(KeywordKind::Indestructible));
        }),
        // "Whenever this creature attacks, untap another target creature you control."
        ("Tenth District Veteran", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.g.tap(b);
            t.g.tap(theirs);
            t.answer_targets(P0, &[obj(b)]);
            attack_p1(t, &[c]);
            let ch = offered(t);
            assert!(!ch.contains(&obj(c)) && !ch.contains(&obj(theirs)));
            assert!(!tapped(t, b));
            // An attacker it untaps stays in combat.
            ruling!("Tenth District Veteran", "Untapping an attacking creature");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(b)]);
            attack_p1(&mut t2, &[c, b]);
            assert!(!tapped(&t2, b));
            assert_eq!(t2.life(P1), 16, "both dealt combat damage");
        }),
        // "Whenever this permanent enters or attacks, it deals 4 damage to any target."
        ("Overlord of the Boilerbilges", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Craw Wurm");
            t.answer_targets(P0, &[obj(b)]);
            attack_p1(t, &[c]);
            assert!(!t.on_battlefield(b));
            assert_eq!(t.life(P1), 15, "combat damage only");
            let mut t2 = TestGame::new(2);
            t2.answer_targets(P0, &[pl(P1)]);
            etb(&mut t2, P0, n);
            assert_eq!(t2.life(P1), 16, "it entered");
        }),
        // "Whenever this creature attacks, double the number of +1/+1 counters on it."
        ("Big Mother Mouser", |t, n| {
            ruling!("Big Mother Mouser", "To double the number of +1/+1 counters on a creature, put a number of +1/+1 counters on it equal to the number it already has.");
            let c = with_p1p1(t, P0, n, 2);
            attack_p1(t, &[c]);
            assert_eq!(t.counters(c, "+1/+1"), 4);
            assert_eq!(t.life(P1), 16);
        }),
        // "Whenever this creature attacks, target creature gets +0/+3 until end of turn."
        ("Burrenton Shield-Bearers", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            attack_p1(t, &[c]);
            assert_eq!(t.pt(b), (2, 5));
            assert_eq!(t.pt(c), (3, 3));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
        }),
        // "Whenever this creature attacks, exile up to one target card from a graveyard."
        ("Afterthought Sentry", |t, n| {
            let c = t.battlefield(P0, n);
            let g = t.graveyard(P1, "Grizzly Bears");
            let k = t.graveyard(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(g)]);
            attack_p1(t, &[c]);
            assert_eq!(t.zone(g), Zone::Exile);
            assert_eq!(t.zone(k), Zone::Graveyard(P1));
        }),
        // "Whenever a creature you control attacks alone, investigate."
        ("Agent 13, Sharon Carter", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[c, b]);
            assert!(all_tokens(t, P0).is_empty(), "not alone");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            attack_p1(&mut t2, &[b]);
            assert_tokens(&t2, P0, 1, "Clue", None, &[], CardType::Artifact);
        }),
        // "Whenever you attack, amass Goblins 2."
        ("Misty Mountains Raider", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[b]);
            let a = assert_tokens(
                t,
                P0,
                1,
                "Army",
                Some((2, 2)),
                &[Color::Black],
                CardType::Creature,
            );
            assert!(t.obj_now(a[0]).chars.has_subtype("Goblin"));
            assert_eq!(t.counters(a[0], "+1/+1"), 2);
        }),
        // "Whenever Sokka and at least one other creature attack, draw a card."
        ("Sokka, Lateral Strategist", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[c]);
            assert_eq!(t.hand_size(P0), 0, "alone");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let b2 = t2.battlefield(P0, "Grizzly Bears");
            attack_p1(&mut t2, &[c, b2]);
            assert_eq!(t2.hand_size(P0), 1);
            let _ = b;
        }),
    ]);
}

#[test]
fn block_and_blocked_triggers() {
    cr!("509.1i", "509.2a", "603.2");
    cases(&[
        // "Whenever this creature blocks, you may gain 4 life."
        ("Goldenglow Moth", |t, n| {
            let c = t.battlefield(P0, n);
            t.answer_yes(P0, true);
            p1_attacks(t, "Raging Goblin", c);
            assert_eq!(t.life(P0), 24);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            p1_attacks(&mut t2, "Raging Goblin", c);
            assert_eq!(t2.life(P0), 20, "declined");
        }),
        // "Whenever this creature blocks, you may draw a card."
        ("Psychic Membrane", |t, n| {
            let c = t.battlefield(P0, n);
            t.answer_yes(P0, true);
            p1_attacks(t, "Grizzly Bears", c);
            assert_eq!(t.hand_size(P0), 1);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            p1_attacks(&mut t2, "Grizzly Bears", c);
            assert_eq!(t2.hand_size(P0), 0, "declined");
        }),
        // "Whenever this creature blocks, it deals 1 damage to you."
        ("Horde Ambusher", |t, n| {
            let c = t.battlefield(P0, n);
            p1_attacks(t, "Raging Goblin", c);
            assert_eq!((t.life(P0), t.life(P1)), (19, 20));
        }),
        // "Whenever this creature blocks, put a -0/-1 counter on it."
        ("Shield Sphere", |t, n| {
            let c = t.battlefield(P0, n);
            p1_attacks(t, "Raging Goblin", c);
            assert_eq!(t.counters(c, "-0/-1"), 1);
            assert_eq!(t.pt(c), (0, 5));
        }),
        // "When this creature blocks, return it to its owner's hand."
        ("Zephyr Spirit", |t, n| {
            let c = t.battlefield(P0, n);
            p1_attacks(t, "Grizzly Bears", c);
            assert_eq!(t.zone(c), Zone::Hand(P0));
            assert_eq!(t.life(P0), 20, "the attacker stays blocked");
        }),
        // "Whenever this creature blocks, it gets +2/+0 until end of turn."
        ("Folk of An-Havva", |t, n| {
            let c = t.battlefield(P0, n);
            let a = p1_attacks(t, "Hill Giant", c);
            assert!(!t.on_battlefield(a), "3 damage killed the 3/3");
            // A 0-power attacker: it survives, and the bonus ends with the turn.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let a = p1_attacks(&mut t2, "Phyrexian Walker", c);
            assert!(!t2.on_battlefield(a), "3 damage killed the 0/3");
            assert_eq!(t2.pt(c), (3, 1));
            next_turn(&mut t2);
            assert_eq!(t2.pt(c), (1, 1), "until end of turn");
        }),
        // "Whenever this creature becomes blocked, it gets +2/+0 until end of turn."
        ("Deepwood Wolverine", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Stone");
            blocked_by(t, c, w);
            assert_eq!(damage(t, w), 3);
            assert_eq!(t.pt(c), (3, 1));
            next_turn(t);
            assert_eq!(t.pt(c), (1, 1), "until end of turn");
        }),
        // "Whenever a creature attacks or blocks, this enchantment deals 2 damage to it."
        ("Powerstone Minefield", |t, n| {
            t.battlefield(P1, n);
            let a = t.battlefield(P0, "Craw Wurm");
            let w = t.battlefield(P1, "Wall of Stone");
            let home = t.battlefield(P0, "Craw Wurm");
            blocked_by(t, a, w);
            assert_eq!(damage(t, a), 2, "it attacked");
            assert!(
                !t.on_battlefield(w),
                "2 when it blocked and 6 combat damage: lethal"
            );
            assert_eq!(damage(t, home), 0);
        }),
        // "Whenever this creature becomes blocked, defending player mills three cards."
        ("Flint Golem", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Stone");
            blocked_by(t, c, w);
            assert_eq!((t.graveyard_size(P1), t.graveyard_size(P0)), (3, 0));
        }),
        // "Whenever this creature becomes blocked by a creature, destroy that creature."
        ("Sylvan Basilisk", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Stone");
            let o = t.battlefield(P1, "Wall of Stone");
            blocked_by(t, c, w);
            assert!(!t.on_battlefield(w));
            assert!(t.on_battlefield(o));
        }),
    ]);
}

#[test]
fn deals_damage_and_dealt_damage_triggers() {
    cr!("510.2", "603.2", "120.3a");
    cases(&[
        // "Whenever this creature deals combat damage to a player, scry 2."
        ("Windrider Patrol", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!(t.life(P1), 16);
            assert_eq!(scries(t), vec![2]);
        }),
        // "Whenever this creature deals combat damage to a player, amass Orcs 3."
        ("Corsairs of Umbar", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            let a = assert_tokens(
                t,
                P0,
                1,
                "Army",
                Some((3, 3)),
                &[Color::Black],
                CardType::Creature,
            );
            assert!(t.obj_now(a[0]).chars.has_subtype("Orc"));
        }),
        // "Whenever this creature deals combat damage, you gain that much life."
        ("Sunhome Enforcer", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Stone");
            blocked_by(t, c, w);
            assert_eq!(t.life(P0), 22, "damage to a creature counts too");
        }),
        // "Whenever this creature deals combat damage to a player, you mill two cards."
        ("Festerleech", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!((t.graveyard_size(P0), t.graveyard_size(P1)), (2, 0));
        }),
        // "When this creature deals combat damage, return it to its owner's hand."
        ("Leyline Phantom", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!(t.life(P1), 15);
            assert_eq!(t.zone(c), Zone::Hand(P0));
        }),
        // "Whenever this creature deals damage, you lose that much life."
        ("Emberwilde Caliph", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!((t.life(P0), t.life(P1)), (16, 16));
        }),
        // "Whenever this creature deals damage, create that many Blood tokens."
        ("Olivia's Attendants", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_tokens(t, P0, 6, "Blood", None, &[], CardType::Artifact);
        }),
        // "Whenever this creature deals damage, target player mills that many cards."
        ("Towering-Wave Mystic", |t, n| {
            let c = t.battlefield(P0, n);
            t.answer_targets(P0, &[pl(P1)]);
            attack_p1(t, &[c]);
            assert_eq!((t.graveyard_size(P1), t.graveyard_size(P0)), (2, 0));
        }),
        // "Whenever this creature deals damage to an opponent, that player mills a card."
        ("Reef Pirates", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!((t.graveyard_size(P1), t.graveyard_size(P0)), (1, 0));
        }),
        // "Whenever Niv-Mizzet deals damage to a player, you may draw a card."
        ("Niv-Mizzet, Dracogenius", |t, n| {
            let c = t.battlefield(P0, n);
            t.answer_yes(P0, true);
            attack_p1(t, &[c]);
            assert_eq!(t.hand_size(P0), 1);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            attack_p1(&mut t2, &[c]);
            assert_eq!(t2.life(P1), 15);
            assert_eq!(t2.hand_size(P0), 0, "declined");
        }),
        // "Whenever this creature is dealt damage, each opponent gains that much life."
        ("Grollub", |t, n| {
            let c = t.battlefield(P0, n);
            bolt(t, c);
            assert_eq!((t.life(P0), t.life(P1)), (20, 23));
        }),
        // "Whenever this creature is dealt damage, untap it."
        ("Deep-Slumber Titan", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            bolt(t, c);
            assert!(t.on_battlefield(c));
            assert!(!tapped(t, c));
        }),
        // "Enrage — Whenever this creature is dealt damage, untap target permanent."
        ("Cacophodon", |t, n| {
            let c = t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            t.g.tap(r);
            let b = pay(t, P0, "Lightning Bolt");
            t.cast(P0, b).target(c).go();
            t.answer_targets(P0, &[obj(r)]);
            t.resolve_all();
            assert!(!tapped(t, r));
        }),
        // "Whenever this creature is dealt damage, put that many +1/+1 counters on it."
        ("Hungering Hydra", |t, n| {
            let c = with_p1p1(t, P0, n, 4);
            bolt(t, c);
            assert_eq!(t.counters(c, "+1/+1"), 7);
            assert!(t.on_battlefield(c));
        }),
    ]);
}
