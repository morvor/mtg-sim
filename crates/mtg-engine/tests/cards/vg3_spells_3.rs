//! Structure-coverage tests (item `verified-gap-3`): instant and sorcery spell structures,
//! part 3 — X spells, mana rituals, additional costs, kicker riders, counterspells with
//! riders, pumps and mass effects. Each case casts its card and checks what it did, with a
//! decoy for every target restriction and every "each"/"all" filter.

use super::vg3_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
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

fn pool(t: &TestGame, ty: ManaType) -> usize {
    t.g.player(P0).mana_pool.count(ty)
}

/// Casts `name` with X = `x` (paid with `x` extra Wastes), one target per slot.
fn cast_x(t: &mut TestGame, name: &str, x: i64, targets: &[Entity]) {
    let c = pay(t, P0, name);
    t.lands(P0, "Wastes", x as usize);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).x(x).go();
    t.resolve_all();
}

fn cast_multi(t: &mut TestGame, name: &str, targets: &[Entity]) {
    let c = pay(t, P0, name);
    t.answer_targets(P0, targets);
    t.cast(P0, c).go();
    t.resolve_all();
}

/// P1 casts `name` (a Lightning Bolt aims at P0); it stays on the stack.
fn p1_spell(t: &mut TestGame, name: &str) -> ObjectId {
    t.set_step(P1, Step::PrecombatMain);
    let c = pay(t, P1, name);
    if name == "Lightning Bolt" {
        t.cast(P1, c).target(pl(P0)).go()
    } else {
        t.cast(P1, c).go()
    }
}

#[test]
fn spells_x_and_mana() {
    cr!("608.2", "107.3a", "106.4");
    cases(&[
        // "Destroy X target artifacts."
        ("By Force", |t, n| {
            let a = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Mind Stone");
            let c = t.battlefield(P1, "Sol Ring");
            cast_x(t, n, 2, &[obj(a), obj(b)]);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
            assert!(t.on_battlefield(c));
        }),
        // "Destroy target creature with mana value X."
        ("Disembowel", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            cast_x(t, n, 2, &[obj(b)]);
            assert!(!offered(t).contains(&obj(g)), "mana value 4, not X");
            assert!(!t.on_battlefield(b));
        }),
        // "All creatures get +X/-X until end of turn."
        ("Flowstone Slide", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let e = t.battlefield(P0, "Llanowar Elves");
            cast_x(t, n, 1, &[]);
            assert_eq!(t.pt(b), (3, 1));
            assert!(!t.on_battlefield(e), "a 1/1 became 2/0");
        }),
        // "Target player draws X cards and loses X life."
        ("Damnable Pact", |t, n| {
            cast_x(t, n, 2, &[pl(P1)]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 2));
            assert_eq!((t.life(P0), t.life(P1)), (20, 18));
        }),
        // "Target player mills X cards and you gain X life."
        ("Psychic Drain", |t, n| {
            cast_x(t, n, 3, &[pl(P1)]);
            assert_eq!(t.library_size(P1), 27);
            assert_eq!(t.life(P0), 23);
        }),
        // "Destroy each artifact with mana value X or less."
        ("Meltdown", |t, n| {
            let a = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P0, "Bonesplitter");
            let c = t.battlefield(P1, "Mind Stone");
            cast_x(t, n, 1, &[]);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
            assert!(t.on_battlefield(c), "mana value 2");
        }),
        // "Destroy all creatures with mana value X or less."
        ("Forced March", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Llanowar Elves");
            let c = t.battlefield(P1, "Hill Giant");
            cast_x(t, n, 2, &[]);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
            assert!(t.on_battlefield(c));
        }),
        // "Torch Breath deals X damage to target creature or planeswalker."
        ("Torch Breath", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            cast_x(t, n, 3, &[obj(g)]);
            assert!(!offered(t).contains(&pl(P1)));
            assert!(!t.on_battlefield(g));
        }),
        // "As an additional cost to cast this spell, sacrifice a creature. Add
        // {B}{B}{B}{B}."
        ("Culling the Weak", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(b)]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(b), Zone::Graveyard(P0));
            assert_eq!(pool(t, ManaType::B), 4);
        }),
        // "Destroy target Equipment. Add {G}."
        ("Turn to Dust", |t, n| {
            let e = t.battlefield(P1, "Bonesplitter");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(e)]);
            assert!(!offered(t).contains(&obj(r)));
            assert!(!t.on_battlefield(e));
            assert_eq!(pool(t, ManaType::G), 1);
        }),
        // "Add {R} for each card in your hand."
        ("Inner Fire", |t, n| {
            t.hand(P0, "Grizzly Bears");
            t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(pool(t, ManaType::R), 2);
        }),
        // "Add {R} for each Goblin on the battlefield."
        ("Brightstone Ritual", |t, n| {
            t.battlefield(P0, "Goblin Piker");
            t.battlefield(P1, "Raging Goblin");
            t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(pool(t, ManaType::R), 2);
        }),
        // "Add {B} for each creature card in your graveyard."
        ("Songs of the Damned", |t, n| {
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Hill Giant");
            t.graveyard(P0, "Forest");
            t.graveyard(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(pool(t, ManaType::B), 2);
        }),
        // "Add {R} for each artifact your opponents control."
        ("Dragon's Desire", |t, n| {
            t.battlefield(P1, "Sol Ring");
            t.battlefield(P1, "Mind Stone");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(pool(t, ManaType::R), 2);
        }),
        // "Add {R} for each tapped land your opponents control."
        ("Mana Geyser", |t, n| {
            let ls = t.lands(P1, "Forest", 3);
            t.g.tap(ls[0]);
            t.g.tap(ls[1]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(pool(t, ManaType::R), 2, "not P0's own tapped lands");
        }),
    ]);
}

#[test]
fn spells_removal_and_counters_part_3() {
    cr!("608.2", "115.1", "701.8a", "701.6a");
    cases(&[
        // "Exile all creatures and Spacecraft."
        ("Beyond the Quiet", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(a), Zone::Exile);
            assert_eq!(t.zone(b), Zone::Exile);
            assert!(t.on_battlefield(r));
        }),
        // "As an additional cost to cast this spell, sacrifice an artifact or creature.
        // Destroy target creature or Spacecraft."
        ("Embrace Oblivion", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_choose(P0, &[obj(r)]);
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.zone(r), Zone::Graveyard(P0));
            assert!(!t.on_battlefield(b));
        }),
        // "Destroy target creature with horsemanship."
        ("Trip Wire", |t, n| {
            let h = t.battlefield(P1, "Herald of Hoofbeats");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(h)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(h));
        }),
        // "Counter target spell. Create a Mutagen token."
        ("Ooze Spill", |t, n| {
            let b = p1_spell(t, "Lightning Bolt");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.life(P0), 20);
            assert_tokens(t, P0, 1, "Mutagen", None, &[], CardType::Artifact);
        }),
        // "As an additional cost to cast this spell, sacrifice a creature. Gain control of
        // target nonartifact, nonblack creature."
        ("Ritual of the Machine", |t, n| {
            let mine = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let k = t.battlefield(P1, "Dross Crocodile");
            let s = t.battlefield(P1, "Metallic Sliver");
            t.answer_choose(P0, &[obj(mine)]);
            cast_resolve(t, P0, n, &[obj(g)]);
            let ch = offered(t);
            assert!(!ch.contains(&obj(k)) && !ch.contains(&obj(s)));
            assert_eq!(t.zone(mine), Zone::Graveyard(P0));
            assert_eq!(t.obj_now(g).controller, P0);
        }),
        // "Kicker {U}. Destroy target tapped creature. If this spell was kicked, scry 2."
        ("Runic Shot", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            t.g.tap(b);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Island");
            t.cast(P0, c).target(b).kicked(true).go();
            t.resolve_all();
            assert!(!offered(t).contains(&obj(g)), "tapped");
            assert!(!t.on_battlefield(b));
            assert_eq!(scries(t), vec![2]);
        }),
        // "Destroy target nonblack creature that entered this turn."
        ("Cradle to Grave", |t, n| {
            let b = etb(t, P1, "Grizzly Bears");
            let k = etb(t, P1, "Dross Crocodile");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(k)), "nonblack");
            assert!(!t.on_battlefield(b));
        }),
        // "Counter target noncreature spell. Untap up to three lands."
        ("Unwind", |t, n| {
            let b = p1_spell(t, "Lightning Bolt");
            let c = pay(t, P0, n);
            t.cast(P0, c).target(b).go();
            let mine: Vec<_> = t
                .g
                .battlefield
                .iter()
                .copied()
                .filter(|id| t.obj_now(*id).controller == P0 && t.obj_now(*id).tapped)
                .collect();
            assert_eq!(mine.len(), 3);
            let es: Vec<_> = mine.iter().map(|l| obj(*l)).collect();
            t.answer_choose(P0, &es);
            t.resolve_all();
            assert_eq!(t.life(P0), 20);
            assert!(mine.iter().all(|l| !tapped(t, *l)));
        }),
        // "Counter target creature spell. Its controller loses 1 life."
        ("Psychic Barrier", |t, n| {
            let s = p1_spell(t, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(s)]);
            assert!(t.in_graveyard(P1, "Grizzly Bears"));
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
        }),
        // "Exile target nonland permanent. Its controller draws a card."
        ("Introduction to Annihilation", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(f)));
            assert_eq!(t.zone(r), Zone::Exile);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 1));
        }),
        // "Destroy target land. Create a 1/1 red Goblin creature token."
        ("Survey the Wreckage", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(f));
            assert_tokens(t, P0, 1, "Goblin", Some((1, 1)), &[Color::Red], CardType::Creature);
        }),
        // "Destroy target artifact or enchantment. Create a Junk token."
        ("Break Down", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(a));
            assert_tokens(t, P0, 1, "Junk", None, &[], CardType::Artifact);
        }),
        // "Return all artifacts and enchantments to their owners' hands."
        ("Reduce to Dreams", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let a = t.battlefield(P0, "Glorious Anthem");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(r), Zone::Hand(P1));
            assert_eq!(t.zone(a), Zone::Hand(P0));
            assert!(t.on_battlefield(b));
        }),
        // "Exile target creature. If you control an enchantment, scry 2."
        ("Taken by Nightmares", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.zone(b), Zone::Exile);
            assert!(scries(t).is_empty(), "no enchantment");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, "Glorious Anthem");
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[obj(b)]);
            assert_eq!(scries(&t2), vec![2]);
        }),
        // "Parasitic Grasp deals 3 damage to target [Human] creature. You gain 3 life."
        ("Parasitic Grasp", |t, n| {
            let h = t.battlefield(P1, "Elite Vanguard");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(h)]);
            assert!(!offered(t).contains(&obj(b)), "a Human");
            assert!(!t.on_battlefield(h));
            assert_eq!(t.life(P0), 23);
        }),
        // "Counter target spell and ~ deals 3 damage to target creature."
        ("Suffocating Blast", |t, n| {
            let s = p1_spell(t, "Lightning Bolt");
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(s), obj(g)]);
            assert_eq!(t.life(P0), 20);
            assert!(!t.on_battlefield(g));
        }),
        // "Destroy target artifact or land. Its controller loses 1 life."
        ("Victorious Destruction", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(f));
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
        }),
        // "Counter target spell. That spell's controller may draw a card."
        ("Vex", |t, n| {
            let s = p1_spell(t, "Lightning Bolt");
            t.answer_yes(P1, true);
            cast_resolve(t, P0, n, &[obj(s)]);
            assert_eq!(t.life(P0), 20);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 1));
        }),
        // "Put target artifact or creature on top of its owner's library."
        ("Run Aground", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(f)));
            assert_eq!(top(t, P1), t.g.current(b));
        }),
        // "Put target enchantment on the bottom of its owner's library."
        ("Mystic Repeal", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(r)));
            assert_eq!(t.g.player(P1).library[0], t.g.current(a));
        }),
        // "Return target creature to its owner's hand. You gain 2 life."
        ("Dramatic Rescue", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.zone(b), Zone::Hand(P1));
            assert_eq!(t.life(P0), 22);
        }),
        // "Destroy target creature with power 2 or less. Investigate."
        ("Foul Play", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(g)));
            assert!(!t.on_battlefield(b));
            assert_tokens(t, P0, 1, "Clue", None, &[], CardType::Artifact);
        }),
        // "Return target Goblin card from your graveyard to your hand."
        ("Boggart Birth Rite", |t, n| {
            let g = t.graveyard(P0, "Goblin Piker");
            let b = t.graveyard(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert!(!offered(t).contains(&obj(b)));
            assert_eq!(t.zone(g), Zone::Hand(P0));
        }),
        // "Destroy all creatures that dealt damage to you this turn."
        ("Retaliate", |t, n| {
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Grizzly Bears");
            let home = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P0))], &[]);
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(a));
            assert!(t.on_battlefield(home));
        }),
    ]);
}

#[test]
fn spells_cards_life_pumps_and_mass() {
    cr!("608.2", "611.2a", "121.1", "119.3");
    cases(&[
        // "Draw a card for each attacking creature."
        ("Keep Watch", |t, n| {
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            declare(t, &[(a, pl(P0)), (b, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 2);
        }),
        // "Draw a card for each Bird on the battlefield."
        ("Airborne Aid", |t, n| {
            t.battlefield(P0, "Storm Crow");
            t.battlefield(P1, "Storm Crow");
            t.battlefield(P1, "Wind Drake");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 2);
        }),
        // "Target creature loses shadow until end of turn. Draw a card."
        ("Reality Anchor", |t, n| {
            let d = t.battlefield(P1, "Dauthi Ghoul");
            cast_resolve(t, P0, n, &[obj(d)]);
            assert!(!t.obj_now(d).has_keyword(KeywordKind::Shadow));
            assert_eq!(t.hand_size(P0), 1);
            next_turn(t);
            assert!(t.obj_now(d).has_keyword(KeywordKind::Shadow));
        }),
        // "Target player mills cards equal to your life total."
        ("Space-Time Anomaly", |t, n| {
            t.g.players[P0.idx()].life = 7;
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.library_size(P1), 23);
        }),
        // "Draw three cards. Adamant — If at least three blue mana was spent to cast this
        // spell, scry 3."
        ("Unexplained Vision", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 3);
            assert!(scries(t).is_empty(), "one blue mana");
            let mut t2 = TestGame::new(2);
            t2.lands(P0, "Island", 3);
            t2.lands(P0, "Wastes", 2);
            let c = t2.hand(P0, n);
            t2.cast(P0, c).go();
            t2.resolve_all();
            assert_eq!(scries(&t2), vec![3]);
        }),
        // "Draw a card for each creature you control [with flying]."
        ("Winged Portent", |t, n| {
            t.battlefield(P0, "Wind Drake");
            t.battlefield(P0, "Storm Crow");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Wind Drake");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 2);
        }),
        // "Create thirteen tapped 2/2 black Zombie creature tokens."
        ("Army of the Damned", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let zs = assert_tokens(t, P0, 13, "Zombie", Some((2, 2)), &[Color::Black], CardType::Creature);
            assert!(zs.iter().all(|z| tapped(t, *z)));
        }),
        // "You gain 2 life for each creature target player controls."
        ("Divine Congregation", |t, n| {
            for _ in 0..3 {
                t.battlefield(P1, "Grizzly Bears");
            }
            t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.life(P0), 26);
        }),
        // "Kicker {2}{U}. Draw two cards. If this spell was kicked, draw three cards
        // instead."
        ("Field Research", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 2);
            let mut t2 = TestGame::new(2);
            let c = pay(&mut t2, P0, n);
            t2.lands(P0, "Island", 1);
            t2.lands(P0, "Wastes", 2);
            t2.cast(P0, c).kicked(true).go();
            t2.resolve_all();
            assert_eq!(t2.hand_size(P0), 3);
        }),
        // "Green creatures and white creatures can't block this turn."
        ("Flash of Defiance", |t, n| {
            let g = t.battlefield(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Savannah Lions");
            let r = t.battlefield(P1, "Raging Goblin");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.g.can_block_at_all(g) && !t.g.can_block_at_all(w));
            assert!(t.g.can_block_at_all(r));
        }),
        // "Target creature gets +2/+2 until end of turn. Investigate."
        ("Auspicious Arrival", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (4, 4));
            assert_tokens(t, P0, 1, "Clue", None, &[], CardType::Artifact);
        }),
        // "You gain 2 life for each Mountain target opponent controls."
        ("Renewing Dawn", |t, n| {
            t.lands(P1, "Mountain", 2);
            t.battlefield(P0, "Mountain");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(offered(t), vec![pl(P1)]);
            assert_eq!(t.life(P0), 24);
        }),
        // "You draw two cards, lose 2 life, then create a Blood token."
        ("Pointed Discussion", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 2);
            assert_eq!(t.life(P0), 18);
            assert_tokens(t, P0, 1, "Blood", None, &[], CardType::Artifact);
        }),
        // "Green creatures you control get +1/+1 until end of turn. Nongreen creatures you
        // control get +1/+0 until end of turn."
        ("Battle Frenzy", |t, n| {
            let g = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Raging Goblin");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.pt(g), (3, 3));
            assert_eq!(t.pt(r), (2, 1));
            assert_eq!(t.pt(theirs), (2, 2));
        }),
        // "Support 2. Untap each creature you control with a +1/+1 counter on it."
        ("Unity of Purpose", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            t.g.tap(a);
            t.g.tap(b);
            cast_multi(t, n, &[obj(a)]);
            assert_eq!(t.counters(a, "+1/+1"), 1);
            assert!(!tapped(t, a));
            assert!(tapped(t, b), "no +1/+1 counter");
        }),
        // "Target creature gets +2/+0 and gains fear until end of turn."
        ("Breach", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (4, 2));
            assert!(t.obj_now(b).has_keyword(KeywordKind::Fear));
        }),
        // "Creatures you control gain indestructible until end of turn."
        ("Flawless Maneuver", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert!(t.obj_now(b).has_keyword(KeywordKind::Indestructible));
            assert!(!t.obj_now(theirs).has_keyword(KeywordKind::Indestructible));
        }),
        // "Create two 3/3 green Insect creature tokens. You gain 2 life."
        ("Rise of the Ants", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_tokens(t, P0, 2, "Insect", Some((3, 3)), &[Color::Green], CardType::Creature);
            assert_eq!(t.life(P0), 22);
        }),
        // "Artifact creatures you control gain flying until end of turn."
        ("Magnetic Flux", |t, n| {
            let s = t.battlefield(P0, "Metallic Sliver");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            cast_resolve(t, P0, n, &[]);
            assert!(t.obj_now(s).has_keyword(KeywordKind::Flying));
            assert!(!t.obj_now(b).has_keyword(KeywordKind::Flying));
            assert!(!t.obj_now(theirs).has_keyword(KeywordKind::Flying));
        }),
        // "Target creature gets +1/+1 and gains haste until end of turn."
        ("Maximize Velocity", |t, n| {
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (3, 3));
            assert!(t.obj_now(b).has_keyword(KeywordKind::Haste));
        }),
        // "Target creature gets +1/-1 and gains haste until end of turn."
        ("Flowstone Strike", |t, n| {
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (3, 1));
            assert!(t.obj_now(b).has_keyword(KeywordKind::Haste));
        }),
        // "Creatures target player controls get -2/-2 until end of turn."
        ("Arms of Hadar", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.pt(g), (1, 1));
            assert!(!t.on_battlefield(b));
            assert_eq!(t.pt(mine), (2, 2));
        }),
        // "Target creature gets +0/+5 and gains reach until end of turn."
        ("Shape the Sands", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (2, 7));
            assert!(t.obj_now(b).has_keyword(KeywordKind::Reach));
        }),
        // "Target creature gets -3/-3 until end of turn. You lose 3 life."
        ("Ulcerate", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert_eq!(t.pt(w), (3, 1));
            assert_eq!(t.life(P0), 17);
        }),
        // "Target creature gets +3/+3 until end of turn. You get {E}{E}."
        ("Highspire Infusion", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (5, 5));
            assert_eq!(t.g.player(P0).counters.get("energy").copied(), Some(2));
        }),
        // "Green creatures you control gain forestwalk until end of turn."
        ("Nature's Cloak", |t, n| {
            let g = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Raging Goblin");
            let blocker = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[]);
            declare(t, &[(g, pl(P1)), (r, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.resolve_all();
            assert!(!t.g.can_block(blocker, g));
            assert!(t.g.can_block(blocker, r));
        }),
        // "Prevent all damage that would be dealt to creatures this turn."
        ("Forfend", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            cast_resolve(t, P0, "Lightning Bolt", &[obj(b)]);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert!(t.on_battlefield(b));
            assert_eq!(damage(t, b), 0);
            assert_eq!(t.life(P1), 17, "players aren't protected");
        }),
        // "Put a +1/+1 counter and a lifelink counter on target creature."
        ("Unexpected Fangs", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.counters(b, "+1/+1"), 1);
            assert_eq!(t.counters(b, "lifelink"), 1);
            assert!(t.obj_now(b).has_keyword(KeywordKind::Lifelink));
        }),
    ]);
}
