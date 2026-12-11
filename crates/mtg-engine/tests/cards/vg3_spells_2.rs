//! Structure-coverage tests (item `verified-gap-3`): instant and sorcery spell structures,
//! part 2. Each case casts its card (paid with basic lands for its mana cost) and checks
//! what it did, with a decoy for every target restriction (the candidates offered are
//! checked) and every "each"/"all" filter.

use super::structure_activated_2::act;
use super::vg3_common::*;
use mtg_engine::decision::Decision;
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

fn cast_multi(t: &mut TestGame, name: &str, targets: &[Entity]) {
    let c = pay(t, P0, name);
    t.answer_targets(P0, targets);
    t.cast(P0, c).go();
    t.resolve_all();
}

/// P1 attacks P0 with `attackers`; P0 blocks as `blocks` says. Stops in the declare
/// blockers step with blocks declared.
fn p1_in_combat(t: &mut TestGame, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    t.set_step(P1, Step::PrecombatMain);
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P0))).collect();
    declare(t, &a);
    if !blocks.is_empty() {
        block(t, P0, blocks);
    }
    t.advance_to(P1, Step::DeclareBlockers);
    t.resolve_all();
}

/// P1 casts a Lightning Bolt at P0; it stays on the stack.
fn p1_bolt(t: &mut TestGame) -> ObjectId {
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let b = t.hand(P1, "Lightning Bolt");
    t.cast(P1, b).target(pl(P0)).go()
}

fn controlled(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| t.obj_now(**id).controller == p)
        .count()
}

#[test]
fn spells_removal_part_2() {
    cr!("608.2", "608.2b", "115.1", "701.8a", "701.13a", "701.19c");
    cases(&[
        // "Return target tapped creature to its owner's hand. Draw a card."
        ("Galestrike", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            t.g.tap(b);
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(g)), "tapped");
            assert_eq!(t.zone(b), Zone::Hand(P1));
            assert_eq!(t.hand_size(P0), 1);
            ruling!("Galestrike", "If the target creature is an illegal target by the time Galestrike tries to resolve, the spell doesn't resolve. You don't draw a card.");
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.g.tap(b);
            cast_losing_target(&mut t2, n, b);
            assert_eq!(t2.hand_size(P0), 0, "no card");
        }),
        // "Destroy target attacking creature. You gain 3 life."
        ("Silverstrike", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let home = t.battlefield(P1, "Grizzly Bears");
            p1_in_combat(t, &[a], &[]);
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(home)), "attacking");
            assert!(!t.on_battlefield(a));
            assert_eq!(t.life(P0), 23);
        }),
        // "Destroy target creature or planeswalker. Surveil 2."
        ("Pile On", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(r)));
            assert!(!t.on_battlefield(b));
            assert_eq!(surveils(t), vec![2]);
        }),
        // "Return target creature to its owner's hand. Scry 1."
        ("Voyage's End", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.zone(b), Zone::Hand(P1));
            assert_eq!(scries(t), vec![1]);
        }),
        // "Return all green permanents to their owners' hands."
        ("Hibernation", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let e = t.battlefield(P0, "Llanowar Elves");
            let g = t.battlefield(P1, "Raging Goblin");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(b), Zone::Hand(P1));
            assert_eq!(t.zone(e), Zone::Hand(P0));
            assert!(t.on_battlefield(g) && t.on_battlefield(f));
        }),
        // "Destroy target land. Its controller discards a card."
        ("Desecrated Earth", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.hand(P1, "Hill Giant");
            t.hand(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(f));
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
            ruling!("Desecrated Earth", "the entire spell doesn");
            let mut t2 = TestGame::new(2);
            let f = t2.battlefield(P1, "Forest");
            t2.hand(P1, "Hill Giant");
            cast_losing_target(&mut t2, n, f);
            assert_eq!(t2.hand_size(P1), 1, "no discard");
        }),
        // "Put target enchantment on top of its owner's library."
        ("Aura Extraction", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(r)));
            assert_eq!(top(t, P1), t.g.current(a));
        }),
        // "Exile up to two target artifacts and/or enchantments."
        ("Sylvan Reclamation", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_multi(t, n, &[obj(a), obj(r)]);
            assert!(!offered(t).contains(&obj(b)));
            assert_eq!(t.zone(a), Zone::Exile);
            assert_eq!(t.zone(r), Zone::Exile);
        }),
        // "Destroy target artifact. Its controller loses 1 life."
        ("Glissa's Scorn", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(r));
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
        }),
        // "Destroy all green creatures. They can't be regenerated."
        ("Perish", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let e = t.battlefield(P0, "Llanowar Elves");
            let g = t.battlefield(P1, "Raging Goblin");
            cast_resolve(t, P1, "Regenerate", &[obj(b)]);
            cast_resolve(t, P0, n, &[]);
            assert!(
                !t.on_battlefield(b) && !t.on_battlefield(e),
                "they can't be regenerated"
            );
            assert!(t.on_battlefield(g));
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_resolve(&mut t2, P1, "Regenerate", &[obj(b)]);
            t2.g.destroy(b, None);
            assert!(t2.on_battlefield(b), "the shield works on a plain destroy");
        }),
        // "Destroy target attacking creature with power 3 or less."
        ("Terashi's Verdict", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let home = t.battlefield(P1, "Grizzly Bears");
            p1_in_combat(t, &[a, w], &[]);
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(w)), "power 6");
            assert!(!offered(t).contains(&obj(home)), "not attacking");
            assert!(!t.on_battlefield(a));
        }),
        // "Return all artifacts you control to their owner's hand."
        ("Retract", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(r), Zone::Hand(P0));
            assert!(t.on_battlefield(theirs) && t.on_battlefield(b));
        }),
        // "Return all creatures you control to their owner's hand."
        ("Part the Veil", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(b), Zone::Hand(P0));
            assert!(t.on_battlefield(theirs) && t.on_battlefield(r));
        }),
        // "Put three -1/-1 counters on target creature with flying."
        ("Stinging Shot", |t, n| {
            let a = t.battlefield(P1, "Serra Angel");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(b)), "flying");
            assert_eq!(t.counters(a, "-1/-1"), 3);
            assert_eq!(t.pt(a), (1, 1));
        }),
        // "Destroy each nonland artifact with mana value 4 or less."
        ("Granulate", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let w = t.battlefield(P1, "Wurmcoil Engine");
            let s = t.battlefield(P0, "Metallic Sliver");
            let seat = t.battlefield(P1, "Seat of the Synod");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(r) && !t.on_battlefield(s));
            assert!(t.on_battlefield(w), "mana value 6");
            assert!(t.on_battlefield(seat), "an artifact land");
        }),
        // "Destroy target artifact or land. It can't be regenerated."
        ("Pillage", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            let jar = t.battlefield(P1, "Welding Jar");
            act(t, P1, jar, "regenerate", &[obj(r)]).unwrap();
            t.resolve_all();
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(r), "it can't be regenerated");
        }),
        // "Destroy target creature or land. It can't be regenerated."
        ("Fissure", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(r)));
            assert!(!t.on_battlefield(f));
            let mut t2 = TestGame::new(2);
            let g = t2.battlefield(P1, "Hill Giant");
            cast_resolve(&mut t2, P1, "Regenerate", &[obj(g)]);
            cast_resolve(&mut t2, P0, n, &[obj(g)]);
            assert!(!t2.on_battlefield(g), "it can't be regenerated");
        }),
        // "Exile target creature, Vehicle, or nonbasic land. Scry 1."
        ("Ray of Ruin", |t, n| {
            let c = t.battlefield(P1, "Tranquil Cove");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(c)]);
            assert!(!offered(t).contains(&obj(f)), "basic");
            assert_eq!(t.zone(c), Zone::Exile);
            assert_eq!(scries(t), vec![1]);
        }),
        // "Put target artifact on the bottom of its owner's library."
        ("Natural Obsolescence", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(b)));
            assert_eq!(t.g.player(P1).library[0], t.g.current(r));
        }),
        // "Put target creature or land on top of its owner's library."
        ("Temporal Eddy", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(r)));
            assert_eq!(top(t, P1), t.g.current(b));
        }),
        // "Target player exiles all land cards from their graveyard."
        ("Mudhole", |t, n| {
            let f = t.graveyard(P1, "Forest");
            let b = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Forest");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.zone(f), Zone::Exile);
            assert_eq!(t.zone(b), Zone::Graveyard(P1));
            assert_eq!(t.zone(mine), Zone::Graveyard(P0));
        }),
        // "Return target green card from your graveyard to your hand."
        ("Revive", |t, n| {
            let b = t.graveyard(P0, "Grizzly Bears");
            let g = t.graveyard(P0, "Raging Goblin");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(g)), "green");
            assert_eq!(t.zone(b), Zone::Hand(P0));
        }),
    ]);
}

#[test]
fn spells_counters_sacrifices_and_cards() {
    cr!("608.2", "701.6a", "701.21a", "121.1");
    cases(&[
        // "Counter target spell. Its controller draws a card. Draw a card."
        ("Dream Fracture", |t, n| {
            let b = p1_bolt(t);
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(t.in_graveyard(P1, "Lightning Bolt"));
            assert_eq!(t.life(P0), 20);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 1));
        }),
        // "Counter target spell. Its controller discards a card."
        ("Dismal Failure", |t, n| {
            t.hand(P1, "Hill Giant");
            t.hand(P0, "Hill Giant");
            let b = p1_bolt(t);
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.life(P0), 20);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
        }),
        // "Each player sacrifices a permanent of their choice."
        ("Crack the Earth", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_choose(P0, &[obj(r)]);
            cast_resolve(t, P0, n, &[]);
            let mine: Vec<Entity> = t
                .asked()
                .into_iter()
                .filter_map(|(p, d)| match d {
                    Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates),
                    _ => None,
                })
                .flatten()
                .collect();
            assert!(
                mine.contains(&obj(r)) && !mine.contains(&obj(b)),
                "P0 chooses among its own"
            );
            assert_eq!(t.zone(r), Zone::Graveyard(P0));
            assert_eq!(t.zone(b), Zone::Graveyard(P1));
            assert_eq!(controlled(t, P0), 1, "the Mountain that paid stays");
        }),
        // "Target player sacrifices a permanent of their choice."
        ("Misguided Rage", |t, n| {
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(controlled(t, P1), 1);
            assert!(t.on_battlefield(mine));
            assert_eq!(t.graveyard_size(P1), 1);
        }),
        // "Each player sacrifices an enchantment of their choice."
        ("Simplify", |t, n| {
            let a = t.battlefield(P0, "Glorious Anthem");
            let b = t.battlefield(P1, "Glorious Anthem");
            let bears = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
            assert!(t.on_battlefield(bears));
        }),
        // "You draw two cards, lose 2 life, then mill two cards."
        ("Funeral Rites", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 2);
            assert_eq!(t.life(P0), 18);
            assert_eq!(t.library_size(P0), 26);
            assert_eq!(t.graveyard_size(P0), 3, "two milled and the spell");
        }),
        // "Target opponent discards two cards. You mill two cards."
        ("Rakshasa's Secret", |t, n| {
            for _ in 0..3 {
                t.hand(P1, "Grizzly Bears");
            }
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(offered(t), vec![pl(P1)], "an opponent");
            assert_eq!(t.hand_size(P1), 1);
            assert_eq!(t.library_size(P0), 28);
            assert_eq!(t.library_size(P1), 30);
        }),
        // "You draw two cards, then each other player draws a card."
        ("Words of Wisdom", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (2, 1));
        }),
        // "You gain 2 life, draw two cards, then discard two cards."
        ("Faithful Mending", |t, n| {
            t.hand(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.life(P0), 22);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(t.graveyard_size(P0), 3, "two discarded and the spell");
        }),
        // "Target player discards a card for each Swamp you control."
        ("Mind Sludge", |t, n| {
            t.battlefield(P0, "Swamp");
            t.battlefield(P1, "Swamp");
            for _ in 0..3 {
                t.hand(P1, "Grizzly Bears");
            }
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.hand_size(P1), 1, "two Swamps (one paid for it)");
        }),
    ]);
}

#[test]
fn spells_life_tokens_and_pumps() {
    cr!("608.2", "608.2b", "611.2a", "119.3", "111.1");
    cases(&[
        // "Target player untaps all basic lands they control."
        ("Early Harvest", |t, n| {
            let f = t.battlefield(P0, "Forest");
            let c = t.battlefield(P0, "Tranquil Cove");
            let theirs = t.battlefield(P1, "Forest");
            for id in [f, c, theirs] {
                t.g.tap(id);
            }
            cast_resolve(t, P0, n, &[pl(P0)]);
            assert!(!tapped(t, f));
            assert!(tapped(t, c), "nonbasic");
            assert!(tapped(t, theirs));
        }),
        // "Nonartifact creatures get -1/-1 until end of turn."
        ("Stench of Decay", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let s = t.battlefield(P1, "Metallic Sliver");
            let g = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.pt(b), (1, 1));
            assert_eq!(t.pt(g), (2, 2));
            assert_eq!(t.pt(s), (1, 1));
            next_turn(t);
            assert_eq!(t.pt(g), (3, 3));
        }),
        // "You gain 1 life for each Forest on the battlefield."
        ("Fruition", |t, n| {
            t.lands(P1, "Forest", 2);
            t.battlefield(P1, "Island");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.life(P0), 23, "three Forests (one paid for it)");
        }),
        // "Creatures you control gain shroud until end of turn."
        ("Tortoise Formation", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert!(t.obj_now(b).has_keyword(KeywordKind::Shroud));
            assert!(!t.obj_now(theirs).has_keyword(KeywordKind::Shroud));
            next_turn(t);
            assert!(
                !t.obj_now(b).has_keyword(KeywordKind::Shroud),
                "until end of turn"
            );
        }),
        // "Target creature without flying can't block this turn."
        ("Ground Rift", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let d = t.battlefield(P1, "Wind Drake");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(d)), "without flying");
            assert!(!t.g.can_block_at_all(b));
            assert!(t.g.can_block_at_all(d));
            next_turn(t);
            assert!(t.g.can_block_at_all(b), "this turn only");
        }),
        // "Create a 1/1 white Knight creature token with banding."
        ("Errand of Duty", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let k = assert_tokens(
                t,
                P0,
                1,
                "Knight",
                Some((1, 1)),
                &[Color::White],
                CardType::Creature,
            );
            assert!(t.obj_now(k[0]).has_keyword(KeywordKind::Banding));
        }),
        // "Blocking creatures gain first strike until end of turn."
        ("Ambush", |t, n| {
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Craw Wurm");
            let home = t.battlefield(P0, "Grizzly Bears");
            p1_in_combat(t, &[a], &[(b, a)]);
            cast_resolve(t, P0, n, &[]);
            assert!(t.obj_now(b).has_keyword(KeywordKind::FirstStrike));
            assert!(!t.obj_now(home).has_keyword(KeywordKind::FirstStrike));
            assert!(!t.obj_now(a).has_keyword(KeywordKind::FirstStrike));
            next_turn(t);
            assert!(t.on_battlefield(b));
            assert!(
                !t.obj_now(b).has_keyword(KeywordKind::FirstStrike),
                "until end of turn"
            );
        }),
        // "Attacking creatures gain first strike until end of turn."
        ("Headlong Rush", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            declare(t, &[(a, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.resolve_all();
            cast_resolve(t, P0, n, &[]);
            assert!(t.obj_now(a).has_keyword(KeywordKind::FirstStrike));
            assert!(!t.obj_now(home).has_keyword(KeywordKind::FirstStrike));
            next_turn(t);
            assert!(
                !t.obj_now(a).has_keyword(KeywordKind::FirstStrike),
                "until end of turn"
            );
        }),
        // "Create three tapped Powerstone tokens. You gain 3 life."
        ("Fallaji Excavation", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let ps = assert_tokens(t, P0, 3, "Powerstone", None, &[], CardType::Artifact);
            assert!(ps.iter().all(|p| tapped(t, *p)));
            assert_eq!(t.life(P0), 23);
        }),
        // "Create a 2/2 blue Djinn Monk creature token with flying." (Rebound: exiled.)
        ("Ojutai's Summons", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let d = assert_tokens(
                t,
                P0,
                1,
                "Djinn",
                Some((2, 2)),
                &[Color::Blue],
                CardType::Creature,
            );
            assert!(t.obj_now(d[0]).chars.has_subtype("Monk"));
            assert!(t.obj_now(d[0]).has_keyword(KeywordKind::Flying));
            assert!(t.in_exile(n), "rebound");
        }),
        // "Target creature you control gets +2/+0 until end of turn." (Overload not paid.)
        ("Dynacharge", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(theirs)));
            assert_eq!(t.pt(b), (4, 2));
            assert_eq!(t.pt(o), (2, 2));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
        }),
        // "You gain 2 life for each creature card in your graveyard."
        ("Gnaw to the Bone", |t, n| {
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Hill Giant");
            t.graveyard(P0, "Forest");
            t.graveyard(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.life(P0), 24);
        }),
        // "Target creature you control gets +2/+2 until end of turn." (Overload not paid.)
        ("Stirring Address", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(theirs)));
            assert_eq!(t.pt(b), (4, 4));
            assert_eq!(t.pt(theirs), (2, 2));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
        }),
        // "Target creature gains trample and haste until end of turn. Draw a card."
        ("Impolite Entrance", |t, n| {
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(t.obj_now(b).has_keyword(KeywordKind::Trample));
            assert!(t.obj_now(b).has_keyword(KeywordKind::Haste));
            assert_eq!(t.hand_size(P0), 1);
            next_turn(t);
            assert!(
                !t.obj_now(b).has_keyword(KeywordKind::Trample),
                "until end of turn"
            );
            assert!(!t.obj_now(b).has_keyword(KeywordKind::Haste));
            ruling!("Impolite Entrance", "You won't draw a card.");
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_losing_target(&mut t2, n, b);
            assert_eq!(t2.hand_size(P0), 0, "no card");
        }),
    ]);
}
