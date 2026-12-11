//! Structure-coverage tests (item `verified-gap-3`): more triggered abilities — equipment
//! and aura triggers, "enters or leaves", sacrifice and "sacrifice it unless" triggers,
//! landfall, beginning-of-combat, end-step and cast triggers — each alone keeping a
//! round-trip card from being verified. Each case provokes its trigger (and, where cheap,
//! a near miss) and checks the result, with a decoy for every target restriction.

use super::structure_activated_2::act;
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

/// Puts the Equipment `name` onto P0's battlefield attached to a new Grizzly Bears;
/// returns (equipment, bears).
fn equipped(t: &mut TestGame, name: &str) -> (ObjectId, ObjectId) {
    let b = t.battlefield(P0, "Grizzly Bears");
    let e = t.battlefield(P0, name);
    assert!(t.g.attach(e, obj(b)));
    t.g.recompute();
    (e, b)
}

fn go_combat(t: &mut TestGame) {
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
}

#[test]
fn equipment_aura_and_leaves_triggers() {
    cr!("603.2", "603.6c", "603.10a");
    cases(&[
        // "Whenever equipped creature attacks, you may mill two cards."
        ("Shard of Broken Glass", |t, n| {
            let (_, b) = equipped(t, n);
            t.answer_yes(P0, true);
            attack_p1(t, &[b]);
            assert_eq!(t.graveyard_size(P0), 2);
            assert_eq!(t.life(P1), 17, "+1/+0");
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let (_, b) = equipped(&mut t2, n);
            t2.answer_yes(P0, false);
            attack_p1(&mut t2, &[b]);
            assert_eq!(t2.graveyard_size(P0), 0, "declined");
        }),
        // "Whenever equipped creature dies, each opponent loses 1 life."
        ("Lead Pipe", |t, n| {
            let (_, b) = equipped(t, n);
            let o = t.battlefield(P0, "Grizzly Bears");
            kill(t, o);
            assert_eq!(t.life(P1), 20, "not equipped");
            kill(t, b);
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
        }),
        // "Whenever equipped creature attacks, each opponent loses 1 life."
        ("Drossclaw", |t, n| {
            let (_, b) = equipped(t, n);
            attack_p1(t, &[b]);
            assert_eq!(
                t.life(P1),
                20 - 1 - 3,
                "1 from the trigger, 3 combat (+1/+0)"
            );
        }),
        // "Whenever equipped creature attacks, tap up to one target creature."
        ("Baseball Bat", |t, n| {
            let (_, b) = equipped(t, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(theirs)]);
            attack_p1(t, &[b]);
            assert!(tapped(t, theirs));
            assert_eq!(t.life(P1), 17, "+1/+1");
        }),
        // "When this creature enters or leaves the battlefield, create a Food token."
        ("Brandywine Farmer", |t, n| {
            let c = etb(t, P0, n);
            assert_eq!(tokens(t, P0, "Food").len(), 1);
            kill(t, c);
            assert_tokens(t, P0, 2, "Food", None, &[], CardType::Artifact);
        }),
        // "When this creature dies, exile it and create ten tapped Treasure tokens."
        ("Ancient Adamantoise", |t, n| {
            let c = dies(t, n);
            assert_eq!(t.zone(c), Zone::Exile);
            let ts = assert_tokens(t, P0, 10, "Treasure", None, &[], CardType::Artifact);
            assert!(ts.iter().all(|x| tapped(t, *x)));
        }),
        // "When this creature leaves the battlefield, exile target card from a
        // graveyard."
        ("Offalsnout", |t, n| {
            let c = t.battlefield(P0, n);
            let g = t.graveyard(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(g)]);
            t.g.move_object(
                c,
                Zone::Hand(P0),
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            t.resolve_all();
            assert_eq!(t.zone(g), Zone::Exile);
        }),
        // "Whenever a creature dies, put a +1/+1 counter on enchanted creature."
        ("Sadistic Glee", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, x);
            kill(t, y);
            kill(t, r);
            assert_eq!(t.counters(b, "+1/+1"), 2, "two creatures, not the Sol Ring");
        }),
        // "When you sacrifice ~, draw two cards." (Ordeal of Thassa)
        ("Ordeal of Thassa", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let o = t.named_on_battlefield(n)[0];
            ruling!(
                "Ordeal of Thassa",
                "If you sacrifice the Ordeal in some other way, its last ability will trigger."
            );
            t.g.sacrifice(o, P0);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 2);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[obj(b)]);
            let o = t2.named_on_battlefield(n)[0];
            kill(&mut t2, o);
            assert_eq!(t2.hand_size(P0), 0, "destroyed, not sacrificed");
        }),
        // "When you sacrifice ~, it deals 3 damage to any target."
        ("Ordeal of Purphoros", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let o = t.named_on_battlefield(n)[0];
            ruling!(
                "Ordeal of Purphoros",
                "If you sacrifice the Ordeal in some other way, its last ability will trigger."
            );
            t.answer_targets(P0, &[pl(P1)]);
            t.g.sacrifice(o, P0);
            t.resolve_all();
            assert_eq!(t.life(P1), 17);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[obj(b)]);
            let o = t2.named_on_battlefield(n)[0];
            t2.answer_targets(P0, &[pl(P1)]);
            kill(&mut t2, o);
            assert_eq!(t2.life(P1), 20, "destroyed, not sacrificed");
        }),
        // "When you sacrifice ~, target player discards two cards."
        ("Ordeal of Erebos", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            for _ in 0..3 {
                t.hand(P1, "Grizzly Bears");
            }
            let o = t.named_on_battlefield(n)[0];
            ruling!(
                "Ordeal of Erebos",
                "If you sacrifice the Ordeal in some other way, its last ability will trigger."
            );
            t.answer_targets(P0, &[pl(P1)]);
            t.g.sacrifice(o, P0);
            t.resolve_all();
            assert_eq!(t.hand_size(P1), 1);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[obj(b)]);
            t2.hand(P1, "Grizzly Bears");
            let o = t2.named_on_battlefield(n)[0];
            t2.answer_targets(P0, &[pl(P1)]);
            kill(&mut t2, o);
            assert_eq!(t2.hand_size(P1), 1, "destroyed, not sacrificed");
        }),
        // "Whenever this creature or another artifact enters, put a charge counter on
        // this artifact."
        ("Serum Tank", |t, n| {
            let c = etb(t, P0, n);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.counters(c, "charge"), 2);
        }),
        // "Whenever this creature or another snow permanent you control enters, scry 1."
        ("Marit Lage's Slumber", |t, n| {
            etb(t, P0, n);
            assert_eq!(scries(t), vec![1]);
            etb(t, P0, "Forest");
            etb(t, P1, "Snow-Covered Forest");
            assert_eq!(scries(t), vec![1]);
            etb(t, P0, "Snow-Covered Forest");
            assert_eq!(scries(t), vec![1, 1]);
        }),
    ]);
}

#[test]
fn sacrifice_unless_and_state_triggers() {
    cr!("603.2", "603.8", "118.12");
    cases(&[
        // "When this creature enters, sacrifice it unless you sacrifice a land."
        ("Scythe Tiger", |t, n| {
            let f = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Forest");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(f)]);
            let c = etb(t, P0, n);
            assert!(t.on_battlefield(c));
            assert_eq!(t.zone(f), Zone::Graveyard(P0));
            assert!(!last_offered(t).contains(&obj(theirs)), "a land I control");
            let mut t2 = TestGame::new(2);
            let c = etb(&mut t2, P0, n);
            assert_eq!(t2.zone(c), Zone::Graveyard(P0), "no land to sacrifice");
        }),
        // "When this creature enters, sacrifice it unless you sacrifice an artifact."
        ("Vulshok War Boar", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(r)]);
            let c = etb(t, P0, n);
            assert!(t.on_battlefield(c));
            assert_eq!(t.zone(r), Zone::Graveyard(P0));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P1, "Sol Ring");
            let c = etb(&mut t2, P0, n);
            assert_eq!(
                t2.zone(c),
                Zone::Graveyard(P0),
                "an opponent's artifact doesn't count"
            );
        }),
        // "When you control no other artifacts, sacrifice this creature."
        ("Synod Centurion", |t, n| {
            let c = t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Sol Ring");
            t.settle();
            t.resolve_all();
            assert!(t.on_battlefield(c));
            kill(t, r);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        }),
        // "When you control a creature with toughness 2 or less, sacrifice this
        // creature."
        ("Endangered Armodon", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            t.settle();
            t.resolve_all();
            assert!(t.on_battlefield(c), "an opponent's 2/2; a 3/3");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        }),
    ]);
}

#[test]
fn combat_and_turn_triggers() {
    cr!("603.2", "508.1m", "509.1i", "513.1", "702.26a");
    cases(&[
        // "Whenever this Vehicle enters or attacks, create a tapped Vibranium token."
        ("Vibranium Mining Mech", |t, n| {
            etb(t, P0, n);
            let v = assert_tokens(t, P0, 1, "Vibranium", None, &[], CardType::Artifact);
            assert!(tapped(t, v[0]));
            assert!(t.obj_now(v[0]).has_keyword(KeywordKind::Indestructible));
            // It attacks (crewed by a 2/2).
            let mut t2 = TestGame::new(2);
            let m = t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.answer_choose(P0, &[obj(b)]);
            act(&mut t2, P0, m, "crew", &[]).unwrap();
            t2.resolve_all();
            attack_p1(&mut t2, &[m]);
            assert_eq!(t2.life(P1), 14);
            let v = assert_tokens(&t2, P0, 1, "Vibranium", None, &[], CardType::Artifact);
            assert!(tapped(&t2, v[0]));
        }),
        // "Whenever this creature attacks, goad target creature an opponent controls."
        ("Taunting Kobold", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(mine)));
            assert_eq!(t.obj_now(b).goaded_by, vec![P0]);
        }),
        // "When this creature enters, tap target creature an opponent controls. Goad it."
        ("Oceanus Dragon", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(mine)));
            assert!(tapped(t, b));
            assert_eq!(t.obj_now(b).goaded_by, vec![P0]);
        }),
        // "At the beginning of each combat, tap up to one target creature."
        ("Timin, Youthful Geist", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            go_combat(t);
            assert!(tapped(t, b));
            // An opponent's combat too (P1's Bears untapped in its untap step).
            t.answer_targets(P0, &[obj(b)]);
            t.advance_to(P1, Step::BeginningOfCombat);
            assert!(!tapped(t, b));
            t.resolve_all();
            assert!(tapped(t, b), "each combat");
        }),
        // "At the beginning of combat on your turn, create a Treasure token."
        ("Luke Cage, Hero for Hire", |t, n| {
            t.battlefield(P0, n);
            go_combat(t);
            assert_tokens(t, P0, 1, "Treasure", None, &[], CardType::Artifact);
            t.advance_to(P1, Step::BeginningOfCombat);
            t.resolve_all();
            assert_eq!(all_tokens(t, P0).len(), 1, "an opponent's combat");
        }),
        // "Whenever this creature attacks, target creature gets +1/+0 until end of turn."
        ("Mayhem Patrol", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            attack_p1(t, &[c]);
            assert_eq!(t.pt(b), (3, 2));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
        }),
        // "At the beginning of your end step, untap all Merfolk you control."
        ("Merrow Commerce", |t, n| {
            t.battlefield(P0, n);
            let m = t.battlefield(P0, "Coral Merfolk");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Coral Merfolk");
            for id in [m, b, theirs] {
                t.g.tap(id);
            }
            p0_end(t);
            assert!(!tapped(t, m));
            assert!(tapped(t, b) && tapped(t, theirs));
            t.g.tap(m);
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(tapped(t, m), "an opponent's end step");
        }),
        // "Whenever a Gate you control enters, this creature can't be blocked this turn."
        ("Gateway Sneak", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Wood");
            etb(t, P1, "Azorius Guildgate");
            etb(t, P0, "Azorius Guildgate");
            t.attack(&[(c, pl(P1))], &[(w, c)]);
            assert_eq!(t.life(P1), 19, "it couldn't be blocked");
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            t.attack(&[(c, pl(P1))], &[(w, c)]);
            assert_eq!(t.life(P1), 19, "blocked next turn: this turn only");
        }),
        // "Whenever this creature blocks, it deals 1 damage to target attacking creature."
        ("Elite Javelineer", |t, n| {
            let c = t.battlefield(P0, n);
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Raging Goblin");
            let other = t.battlefield(P1, "Grizzly Bears");
            let idle = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(other)]);
            t.attack(&[(a, pl(P0)), (other, pl(P0))], &[(c, a)]);
            let ch = offered(t);
            assert!(
                ch.contains(&obj(a)) && !ch.contains(&obj(idle)),
                "an attacking creature"
            );
            assert_eq!(damage(t, other), 1);
        }),
        // "Whenever this creature deals damage to a Goblin or Orc, destroy that creature."
        ("East-Mark Cavalier", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Wood");
            t.attack(&[(c, pl(P1))], &[(w, c)]);
            assert!(t.on_battlefield(w), "not a Goblin or Orc");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let g = t2.battlefield(P1, "Goblin Piker");
            let _ = c;
            t2.g.add_counters(obj(g), "+1/+1", 2, None);
            t2.g.recompute();
            t2.attack(&[(c, pl(P1))], &[(g, c)]);
            t2.resolve_all();
            assert!(
                !t2.on_battlefield(g),
                "a 4/3 Goblin dealt 2 damage is destroyed"
            );
        }),
        // "Whenever this creature attacks, untap all creatures defending player
        // controls."
        ("Jangling Automaton", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(b);
            t.g.tap(mine);
            attack_p1(t, &[c]);
            assert!(!tapped(t, b));
            assert!(tapped(t, mine));
        }),
        // "Whenever this creature attacks, creatures with defender can't block this turn."
        ("Goblin Locksmith", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Wood");
            let b = t.battlefield(P1, "Grizzly Bears");
            declare(t, &[(c, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.resolve_all();
            assert!(!t.g.can_block(w, c));
            assert!(t.g.can_block(b, c));
            // Next turn another creature attacks: the Wall can block again.
            let o = t.battlefield(P0, "Grizzly Bears");
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            declare(t, &[(o, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.resolve_all();
            assert!(t.g.can_block(w, o), "this turn only");
        }),
        // "At the beginning of each end step, each player discards their hand."
        ("Sire of Insanity", |t, n| {
            t.battlefield(P0, n);
            t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            p0_end(t);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0));
            t.hand(P0, "Grizzly Bears");
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert_eq!(
                (t.hand_size(P0), t.hand_size(P1)),
                (0, 0),
                "an opponent's end step too"
            );
        }),
        // "Whenever this creature attacks, put a +1/+1 counter on each attacking
        // creature."
        ("Fangren Firstborn", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[c, a]);
            assert_eq!(t.counters(c, "+1/+1"), 1);
            assert_eq!(t.counters(a, "+1/+1"), 1);
            assert_eq!(t.counters(home, "+1/+1"), 0);
        }),
        // "Whenever this creature attacks, exile target card from an opponent's
        // graveyard."
        ("Disruptor Wanderglyph", |t, n| {
            let c = t.battlefield(P0, n);
            let g = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(g)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(mine)));
            assert_eq!(t.zone(g), Zone::Exile);
        }),
        // "Whenever this creature attacks, attacking Warriors get +1/+1 until end of turn."
        ("Blaring Captain", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Goblin Piker");
            let b = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Goblin Piker");
            attack_p1(t, &[c, w, b]);
            assert_eq!(t.pt(c), (3, 3));
            assert_eq!(t.pt(w), (3, 2));
            assert_eq!(t.pt(b), (2, 2));
            assert_eq!(t.pt(home), (2, 1));
            next_turn(t);
            assert_eq!(t.pt(w), (2, 1), "until end of turn");
        }),
        // "At the beginning of each player's upkeep, that player mills a card."
        ("Worry Beads", |t, n| {
            t.battlefield(P0, n);
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert_eq!((t.graveyard_size(P0), t.graveyard_size(P1)), (0, 1));
            p0_upkeep(t);
            assert_eq!(t.graveyard_size(P0), 1);
        }),
        // "Whenever this creature deals combat damage to a player, create a Mutagen
        // token."
        ("Roadkill Rodney", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_tokens(t, P0, 1, "Mutagen", None, &[], CardType::Artifact);
        }),
        // "Whenever this creature deals damage to an opponent, target player draws a
        // card."
        ("Saltwater Stalwart", |t, n| {
            let c = t.battlefield(P0, n);
            t.answer_targets(P0, &[pl(P0)]);
            attack_p1(t, &[c]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
        }),
        // "Whenever this creature attacks, each opponent loses 1 life and you gain 1
        // life."
        ("Sanguine Syphoner", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!((t.life(P0), t.life(P1)), (21, 18));
        }),
        // "At the beginning of your end step, untap each creature you control."
        ("Veteran Beastrider", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let f = t.battlefield(P0, "Forest");
            for id in [c, b, theirs, f] {
                t.g.tap(id);
            }
            p0_end(t);
            assert!(!tapped(t, c) && !tapped(t, b));
            assert!(tapped(t, theirs) && tapped(t, f));
            t.g.tap(b);
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(tapped(t, b), "an opponent's end step");
        }),
        // "At the beginning of your end step, untap target Merfolk you control."
        ("Deepchannel Duelist", |t, n| {
            t.battlefield(P0, n);
            let m = t.battlefield(P0, "Coral Merfolk");
            let theirs = t.battlefield(P1, "Coral Merfolk");
            t.g.tap(m);
            t.g.tap(theirs);
            t.answer_targets(P0, &[obj(m)]);
            p0_end(t);
            assert!(!offered(t).contains(&obj(theirs)));
            assert!(!tapped(t, m));
            t.g.tap(m);
            t.answer_targets(P0, &[obj(m)]);
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(tapped(t, m), "an opponent's end step");
        }),
        // "Whenever a creature with flying attacks you, this enchantment deals 4 damage to
        // it."
        ("Raking Canopy", |t, n| {
            t.battlefield(P0, n);
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Serra Angel");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(a, pl(P0)), (b, pl(P0))], &[]);
            assert!(!t.on_battlefield(a));
            assert_eq!(damage(t, b), 0);
            assert_eq!(t.life(P0), 18);
        }),
        // "At the beginning of your upkeep, all lands you control phase out."
        ("Taniwha", |t, n| {
            // It has phasing: phased out now, it phases in during P0's next untap step
            // (CR 702.26a) and its upkeep trigger then sees it.
            let c = t.battlefield(P0, n);
            t.g.objects[c.0 as usize].phased_out = true;
            let f = t.battlefield(P0, "Island");
            let theirs = t.battlefield(P1, "Island");
            p0_upkeep(t);
            assert!(!t.obj_now(c).phased_out);
            assert!(t.obj_now(f).phased_out);
            assert!(!t.obj_now(theirs).phased_out);
            // Phased in during an opponent's upkeep: nothing.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let f2 = t2.battlefield(P0, "Island");
            t2.advance_to(P1, Step::Upkeep);
            t2.resolve_all();
            assert!(!t2.obj_now(f2).phased_out, "an opponent's upkeep");
        }),
        // "At the beginning of your end step, this creature phases out."
        ("Crystal Golem", |t, n| {
            let c = t.battlefield(P0, n);
            p0_end(t);
            assert!(t.obj_now(c).phased_out);
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.set_step(P1, Step::PrecombatMain);
            t2.advance_to(P1, Step::End);
            t2.resolve_all();
            assert!(!t2.obj_now(c).phased_out, "an opponent's end step");
        }),
    ]);
}

#[test]
fn landfall_cast_and_other_event_triggers() {
    cr!("603.2", "601.2i", "119.3");
    cases(&[
        // "Whenever an Equipment you control enters, you may draw a card."
        ("Puresteel Paladin", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            etb(t, P0, "Sol Ring");
            etb(t, P1, "Bonesplitter");
            assert_eq!(t.hand_size(P0), 0);
            t.answer_yes(P0, true);
            etb(t, P0, "Bonesplitter");
            assert_eq!(t.hand_size(P0), 1);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, "Bonesplitter");
            assert_eq!(t2.hand_size(P0), 0, "declined");
        }),
        // "When this enchantment enters, create a Blood token for each opponent you have."
        ("Arterial Alchemy", |t, n| {
            etb(t, P0, n);
            assert_tokens(t, P0, 1, "Blood", None, &[], CardType::Artifact);
            let mut t3 = TestGame::new(3);
            etb(&mut t3, P0, n);
            assert_tokens(&t3, P0, 2, "Blood", None, &[], CardType::Artifact);
        }),
        // "Whenever you cast a spell during an opponent's turn, surveil 2."
        ("Unwelcome Sprite", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert!(surveils(t).is_empty(), "my turn");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(surveils(t), vec![2]);
        }),
        // "Whenever a creature with shadow dies, put a +1/+1 counter on this creature."
        ("Dauthi Ghoul", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            kill(t, b);
            let s = t.battlefield(P1, "Dauthi Ghoul");
            kill(t, s);
            assert_eq!(t.counters(c, "+1/+1"), 1);
        }),
        // "Whenever you cast a spell with mana value 4 or greater, untap this creature."
        ("Spider Manifestation", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert!(tapped(t, c));
            cast_resolve(t, P0, "Hill Giant", &[]);
            assert!(!tapped(t, c));
        }),
        // "Whenever you cast a spell, add {R} and put a +1/+1 counter on ~."
        ("The Vision and Scarlet Witch", |t, n| {
            let c = t.battlefield(P0, n);
            let b = pay(t, P0, "Lightning Bolt");
            t.cast(P0, b).target(pl(P1)).go();
            t.settle();
            t.resolve();
            assert_eq!(t.counters(c, "+1/+1"), 1);
            assert_eq!(
                t.g.player(P0)
                    .mana_pool
                    .count(mtg_engine::mana::ManaType::R),
                1
            );
        }),
        // "Whenever this creature becomes the target of a spell you control, draw a
        // card."
        ("Stormchaser Drake", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, "Giant Growth", &[obj(b)]);
            assert_eq!(t.hand_size(P0), 0);
            cast_resolve(t, P0, "Giant Growth", &[obj(c)]);
            assert_eq!(t.hand_size(P0), 1);
            // An opponent's spell targeting it: no card.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t2, P1, "Lightning Bolt", &[obj(c)]);
            assert!(!t2.on_battlefield(c));
            assert_eq!(t2.hand_size(P0), 0, "an opponent's spell");
        }),
        // "At the beginning of your upkeep, exile a card from your graveyard."
        ("Decaying Soil", |t, n| {
            t.battlefield(P0, n);
            let g = t.graveyard(P0, "Grizzly Bears");
            let k = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            t.answer_choose(P0, &[obj(g)]);
            p0_upkeep(t);
            let ch = last_offered(t);
            assert!(ch.contains(&obj(g)) && ch.contains(&obj(k)) && !ch.contains(&obj(theirs)));
            assert_eq!(t.zone(g), Zone::Exile);
            assert_eq!(t.zone(k), Zone::Graveyard(P0), "one card");
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
        }),
        // "Whenever a creature you control with defender enters, draw a card."
        ("Arcades, the Strategist", |t, n| {
            t.battlefield(P0, n);
            etb(t, P0, "Grizzly Bears");
            etb(t, P1, "Wall of Wood");
            assert_eq!(t.hand_size(P0), 0);
            etb(t, P0, "Wall of Wood");
            assert_eq!(t.hand_size(P0), 1);
        }),
        // "Whenever another creature you control enters, you may gain 1 life."
        ("Suture Priest", |t, n| {
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert_eq!(t.life(P0), 20, "itself");
            t.clear_answers();
            // An opponent's creature: only its other ability (declined) triggers.
            t.answer_yes(P0, false);
            etb(t, P1, "Grizzly Bears");
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            t.answer_yes(P0, true);
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.life(P0), 21);
        }),
        // "When this creature enters, destroy target Island or Swamp an opponent
        // controls."
        ("Marshdrinker Giant", |t, n| {
            let i = t.battlefield(P1, "Island");
            let f = t.battlefield(P1, "Forest");
            let mine = t.battlefield(P0, "Swamp");
            t.answer_targets(P0, &[obj(i)]);
            etb(t, P0, n);
            let ch = offered(t);
            assert!(!ch.contains(&obj(f)) && !ch.contains(&obj(mine)));
            assert!(!t.on_battlefield(i));
        }),
        // "Seismic Takedown — Whenever you cast a noncreature spell, tap target creature
        // or land."
        ("Quake, Agent of S.H.I.E.L.D.", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, "Llanowar Elves", &[]);
            assert!(target_choices(t, P0).is_empty(), "a creature spell");
            let c = pay(t, P0, "Lightning Bolt");
            t.cast(P0, c).target(pl(P1)).go();
            t.answer_targets(P0, &[obj(b)]);
            t.resolve_all();
            assert!(!offered(t).contains(&obj(r)));
            assert!(tapped(t, b));
        }),
        // "When this creature enters, you gain 1 life for each other creature you
        // control."
        ("Speakeasy Server", |t, n| {
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert_eq!(t.life(P0), 22);
        }),
        // "Whenever one or more tokens you control enter, you may draw a card."
        ("Mister Fantastic, Reed Richards", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            etb(t, P1, "Attended Knight");
            assert_eq!(t.hand_size(P0), 0);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Deduce", &[]);
            assert_eq!(t.hand_size(P0), 2, "Deduce's draw and the Clue's trigger");
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, "Deduce", &[]);
            assert_eq!(t2.hand_size(P0), 1, "declined: Deduce's draw only");
        }),
        // "When this creature enters, create a 1/2 green Spider creature token with
        // reach."
        ("Twin-Silk Spider", |t, n| {
            etb(t, P0, n);
            let s = assert_tokens(
                t,
                P0,
                1,
                "Spider",
                Some((1, 2)),
                &[Color::Green],
                CardType::Creature,
            );
            assert!(t.obj_now(s[0]).has_keyword(KeywordKind::Reach));
        }),
        // "When this creature enters, return target card from your graveyard to your
        // hand."
        ("Timeless Witness", |t, n| {
            let g = t.graveyard(P0, "Sol Ring");
            let theirs = t.graveyard(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(g)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(theirs)));
            assert_eq!(t.zone(g), Zone::Hand(P0));
        }),
        // "Whenever you cast an artifact spell, you may untap target creature."
        ("Mirran Spy", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(b);
            cast_resolve(t, P0, "Llanowar Elves", &[]);
            assert!(target_choices(t, P0).is_empty(), "not an artifact spell");
            let c = pay(t, P0, "Sol Ring");
            t.cast(P0, c).go();
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(b)]);
            t.resolve_all();
            assert!(!tapped(t, b));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.g.tap(b);
            let c = pay(&mut t2, P0, "Sol Ring");
            t2.cast(P0, c).go();
            t2.answer_yes(P0, false);
            t2.answer_targets(P0, &[obj(b)]);
            t2.resolve_all();
            assert!(tapped(&t2, b), "declined");
        }),
        // "When this creature enters, draw cards equal to the number of opponents you
        // have."
        ("Inspired Sphinx", |t, n| {
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1);
            let mut t3 = TestGame::new(3);
            etb(&mut t3, P0, n);
            assert_eq!(t3.hand_size(P0), 2, "two opponents");
        }),
        // "Whenever you cast a colorless spell, this enchantment deals 1 damage to any
        // target."
        ("Molten Nursery", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.life(P1), 20);
            let c = pay(t, P0, "Sol Ring");
            t.cast(P0, c).go();
            t.answer_targets(P0, &[pl(P1)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 19);
        }),
        // "When this creature enters, you may destroy target creature with power 1 or
        // less."
        ("Bala Ged Scorpion", |t, n| {
            let e = t.battlefield(P1, "Llanowar Elves");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(e)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)), "power 2");
            assert!(!t.on_battlefield(e));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let e = t2.battlefield(P1, "Llanowar Elves");
            t2.answer_targets(P0, &[obj(e)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(e), "declined");
        }),
        // "Whenever you sacrifice another creature, you gain 1 life and scry 1."
        ("Fleshtaker", |t, n| {
            t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            t.g.sacrifice(r, P0);
            t.resolve_all();
            assert_eq!(t.life(P0), 20);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.sacrifice(b, P0);
            t.resolve_all();
            assert_eq!(t.life(P0), 21);
            assert_eq!(scries(t), vec![1]);
        }),
        // "Whenever you cast a white spell, this creature loses defender until end of
        // turn."
        ("Loyal Gyrfalcon", |t, n| {
            let c = t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert!(t.obj_now(c).has_keyword(KeywordKind::Defender));
            cast_resolve(t, P0, "Savannah Lions", &[]);
            assert!(!t.obj_now(c).has_keyword(KeywordKind::Defender));
            next_turn(t);
            assert!(t.obj_now(c).has_keyword(KeywordKind::Defender));
        }),
        // "Landfall — Whenever a land you control enters, target player mills three
        // cards."
        ("Hedron Crab", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Forest");
            assert_eq!(t.graveyard_size(P1), 0);
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, "Forest");
            assert_eq!(t.graveyard_size(P1), 3);
        }),
        // "When this creature enters, it deals 2 damage to target opponent or
        // planeswalker."
        ("Cinder Hellion", |t, n| {
            t.battlefield(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert_eq!(offered(t), vec![pl(P1)]);
            assert_eq!(t.life(P1), 18);
        }),
        // "Landfall — Whenever a land you control enters, each opponent mills three
        // cards."
        ("Ruin Crab", |t, n| {
            t.battlefield(P0, n);
            etb(t, P0, "Forest");
            assert_eq!((t.graveyard_size(P1), t.graveyard_size(P0)), (3, 0));
        }),
        // "Whenever an opponent loses life, that player mills that many cards."
        ("Mindcrank", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(t.library_size(P1), 27);
            assert_eq!(t.library_size(P0), 30);
        }),
        // "When this enchantment enters, put an impostor counter on each creature you
        // control."
        ("Illicit Masquerade", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert_eq!(t.counters(b, "impostor"), 1);
            assert_eq!(t.counters(theirs, "impostor"), 0);
        }),
    ]);
}
