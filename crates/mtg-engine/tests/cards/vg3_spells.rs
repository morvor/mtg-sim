//! Structure-coverage tests (item `verified-gap-3`): instant and sorcery spell structures,
//! each alone keeping a round-trip card from being verified. Each case casts its card
//! (paid with basic lands for its mana cost) and checks what it did, with a decoy for every
//! target restriction (the candidates offered are checked) and every "each"/"all" filter.

use super::structure_activated_2::act;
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

/// Casts `name` with all of `targets` chosen for its one (multi-)target slot, and resolves.
fn cast_multi(t: &mut TestGame, name: &str, targets: &[Entity]) {
    let c = pay(t, P0, name);
    t.answer_targets(P0, targets);
    t.cast(P0, c).go();
    t.resolve_all();
}

/// P0 attacks P1 with `attackers`; P1 blocks as `blocks` says. Stops in the declare
/// blockers step with blocks declared.
fn p0_in_combat(t: &mut TestGame, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &a);
    if !blocks.is_empty() {
        block(t, P1, blocks);
    }
    t.advance_to(P0, Step::DeclareBlockers);
    t.resolve_all();
}

/// P1 attacks P0 with `attacker`; P0 blocks it with `blocker`. Stops in the declare
/// blockers step with blocks declared.
fn p1_in_combat(t: &mut TestGame, attacker: ObjectId, blocker: ObjectId) {
    t.set_step(P1, Step::PrecombatMain);
    declare(t, &[(attacker, pl(P0))]);
    block(t, P0, &[(blocker, attacker)]);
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

#[test]
fn spells_tap_untap_and_combat() {
    cr!("608.2", "608.2b", "701.26a", "611.2a", "611.2c");
    cases(&[
        // "Tap all creatures."
        ("Ensnare", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[]);
            assert!(tapped(t, a) && tapped(t, b));
            assert!(!tapped(t, r));
        }),
        // "Tap up to three target lands."
        ("Early Frost", |t, n| {
            let ls = t.lands(P1, "Forest", 3);
            let b = t.battlefield(P1, "Grizzly Bears");
            let extra = t.battlefield(P1, "Forest");
            cast_multi(t, n, &[obj(ls[0]), obj(ls[1]), obj(ls[2])]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(ls.iter().all(|l| tapped(t, *l)));
            assert!(!tapped(t, extra));
        }),
        // "Tap target artifact or creature. Draw a card."
        ("Mental Modulation", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(f)));
            assert!(tapped(t, r));
            assert_eq!(t.hand_size(P0), 1);
            ruling!(
                "Mental Modulation",
                "none of its effects will happen. You won"
            );
            let mut t2 = TestGame::new(2);
            let r = t2.battlefield(P1, "Sol Ring");
            cast_losing_target(&mut t2, n, r);
            assert_eq!(t2.hand_size(P0), 0, "no card");
        }),
        // "Tap target creature you don't control." (Overload not paid.)
        ("Blustersquall", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(mine)));
            assert!(tapped(t, b) && !tapped(t, other));
        }),
        // "Untap all nonland permanents you control."
        ("Dramatic Reversal", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            let f = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Sol Ring");
            for id in [r, b, f, theirs] {
                t.g.tap(id);
            }
            cast_resolve(t, P0, n, &[]);
            assert!(!tapped(t, r) && !tapped(t, b));
            assert!(tapped(t, f) && tapped(t, theirs));
        }),
        // "Tap up to three target creatures without flying."
        ("Tidal Surge", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let d = t.battlefield(P1, "Wind Drake");
            cast_multi(t, n, &[obj(a), obj(b)]);
            assert!(!offered(t).contains(&obj(d)), "without flying");
            assert!(tapped(t, a) && tapped(t, b) && !tapped(t, d));
        }),
        // "Nonartifact creatures can't block this turn."
        ("Ruthless Invasion", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let s = t.battlefield(P1, "Metallic Sliver");
            assert!(t.g.can_block_at_all(b));
            cast_resolve(t, P0, n, &[]);
            assert!(!t.g.can_block_at_all(b));
            assert!(t.g.can_block_at_all(s), "an artifact creature can block");
            // It changes the rules, not the creatures: one arriving later can't block either.
            let later = t.battlefield(P1, "Hill Giant");
            assert!(!t.g.can_block_at_all(later));
            next_turn(t);
            assert!(
                t.g.can_block_at_all(b) && t.g.can_block_at_all(later),
                "this turn only"
            );
        }),
        // "Destroy target blocking creature."
        ("Vanquish", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Wall of Stone");
            p0_in_combat(t, &[a], &[(w, a)]);
            cast_resolve(t, P0, n, &[obj(w)]);
            let ch = offered(t);
            assert!(!ch.contains(&obj(a)) && !ch.contains(&obj(home)));
            assert!(!t.on_battlefield(w));
        }),
        // "Blocking creatures get +0/+3 until end of turn."
        ("Piety", |t, n| {
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            p1_in_combat(t, a, b);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.pt(b), (2, 5));
            assert_eq!(t.pt(home), (2, 2));
            assert_eq!(t.pt(a), (3, 3));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
        }),
        // "Attacking creatures get +1/+1 until end of turn."
        ("Morale", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            p0_in_combat(t, &[a], &[]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.pt(a), (3, 3));
            assert_eq!(t.pt(home), (2, 2));
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 17);
            next_turn(t);
            assert_eq!(t.pt(a), (2, 2), "until end of turn");
        }),
        // "Target creature gains fear until end of turn."
        ("Shriek of Dread", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(t.obj_now(b).has_keyword(KeywordKind::Fear));
            assert!(!t.obj_now(o).has_keyword(KeywordKind::Fear));
            next_turn(t);
            assert!(!t.obj_now(b).has_keyword(KeywordKind::Fear));
        }),
        // "Target creature gains shroud until end of turn."
        ("Mage's Guile", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(t.obj_now(b).has_keyword(KeywordKind::Shroud));
            assert!(!t.obj_now(o).has_keyword(KeywordKind::Shroud));
            next_turn(t);
            assert!(
                !t.obj_now(b).has_keyword(KeywordKind::Shroud),
                "until end of turn"
            );
        }),
        // "Target creature gains trample until end of turn. Draw a card."
        ("Charge Through", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(t.obj_now(b).has_keyword(KeywordKind::Trample));
            assert_eq!(t.hand_size(P0), 1);
            next_turn(t);
            assert!(
                !t.obj_now(b).has_keyword(KeywordKind::Trample),
                "until end of turn"
            );
            ruling!(
                "Charge Through",
                "If the target becomes illegal before Charge Through resolves"
            );
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_losing_target(&mut t2, n, b);
            assert_eq!(t2.hand_size(P0), 0, "no card");
        }),
    ]);
}

#[test]
fn spells_destroy_exile_and_bounce() {
    cr!("608.2", "115.1", "701.8a", "701.13a", "701.19c");
    cases(&[
        // "Exile all nonland permanents."
        ("Play of the Game", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(r), Zone::Exile);
            assert_eq!(t.zone(b), Zone::Exile);
            assert!(t.on_battlefield(f));
        }),
        // "Destroy all nontoken creatures."
        ("Hour of Reckoning", |t, n| {
            etb(t, P0, "Attended Knight");
            let tok = all_tokens(t, P0)[0];
            let k = t.named_on_battlefield("Attended Knight")[0];
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(k) && !t.on_battlefield(b));
            assert!(t.on_battlefield(tok));
        }),
        // "Destroy target land. Add {R}{R}."
        ("Seismic Spike", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(f));
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 2);
            assert_eq!(t.g.player(P0).mana_pool.total(), 2);
        }),
        // "Destroy target artifact. Scry 2."
        ("Tel-Jilad Justice", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(r));
            assert_eq!(scries(t), vec![2]);
        }),
        // "Destroy target nonsnow creature."
        ("Chill to the Bone", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let s = t.battlefield(P1, "Rime Tender");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(s)), "nonsnow");
            assert!(!t.on_battlefield(b));
        }),
        // "Destroy target creature. Surveil 1."
        ("Hour of Defeat", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!t.on_battlefield(b));
            assert_eq!(surveils(t), vec![1]);
        }),
        // "Exile up to three target enchantments."
        ("Barrier Breach", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let c = t.battlefield(P1, "Glorious Anthem");
            let r = t.battlefield(P1, "Sol Ring");
            cast_multi(t, n, &[obj(a), obj(c)]);
            assert!(!offered(t).contains(&obj(r)));
            assert_eq!(t.zone(a), Zone::Exile);
            assert_eq!(t.zone(c), Zone::Exile);
        }),
        // "Destroy target creature. You lose 2 life."
        ("Infernal Grasp", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!t.on_battlefield(b));
            assert_eq!((t.life(P0), t.life(P1)), (18, 20));
        }),
        // "Return all permanents to their owners' hands."
        ("Upheaval", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(b), Zone::Hand(P0));
            assert_eq!(t.zone(r), Zone::Hand(P1));
            assert_eq!(t.zone(f), Zone::Hand(P1));
            assert!(t.g.battlefield.is_empty());
        }),
        // "Exile target creature. Each player gains 3 life."
        ("Fall to Earth", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.zone(b), Zone::Exile);
            assert_eq!((t.life(P0), t.life(P1)), (23, 23));
        }),
        // "Destroy target artifact. It can't be regenerated."
        ("Oxidize", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            let jar = t.battlefield(P1, "Welding Jar");
            act(t, P1, jar, "regenerate", &[obj(r)]).unwrap();
            t.resolve_all();
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(r), "it can't be regenerated");
            // The same shield saves it from a destroy that allows regeneration.
            let mut t2 = TestGame::new(2);
            let r = t2.battlefield(P1, "Sol Ring");
            let jar = t2.battlefield(P1, "Welding Jar");
            act(&mut t2, P1, jar, "regenerate", &[obj(r)]).unwrap();
            t2.resolve_all();
            cast_resolve(&mut t2, P0, "Shatter", &[obj(r)]);
            assert!(t2.on_battlefield(r), "regenerated");
        }),
        // "Counter target spell you don't control."
        ("Counterflux", |t, n| {
            let theirs = p1_bolt(t);
            let mine = pay(t, P0, "Lightning Bolt");
            let mine = t.cast(P0, mine).target(pl(P1)).go();
            let c = pay(t, P0, n);
            t.cast(P0, c).target(theirs).go();
            let ch = offered(t);
            assert!(
                ch.contains(&obj(theirs)) && !ch.contains(&obj(mine)),
                "a spell I don't control"
            );
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Lightning Bolt"));
            assert_eq!((t.life(P0), t.life(P1)), (20, 17), "mine resolved");
        }),
    ]);
}

#[test]
fn spells_cards_and_life() {
    cr!("608.2", "121.1", "119.3", "701.9a", "601.2h");
    cases(&[
        // "Discard your hand."
        ("One with Nothing", |t, n| {
            t.hand(P0, "Grizzly Bears");
            t.hand(P0, "Hill Giant");
            t.hand(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 1));
            assert_eq!(t.graveyard_size(P0), 3, "two cards and the spell");
        }),
        // "Draw a card. Scry 2."
        ("Serum Visions", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(scries(t), vec![2]);
        }),
        // "Exile all graveyards."
        ("Morningtide", |t, n| {
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(a), Zone::Exile);
            assert_eq!(t.zone(b), Zone::Exile);
            assert!(t.in_graveyard(P0, n), "the spell itself goes there after");
        }),
        // "Draw a card. Investigate."
        ("Deduce", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 1);
            assert_tokens(t, P0, 1, "Clue", None, &[], CardType::Artifact);
        }),
        // "Target opponent draws a card. You gain 7 life."
        ("Bargain", |t, n| {
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(offered(t), vec![pl(P1)]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 1));
            assert_eq!((t.life(P0), t.life(P1)), (27, 20));
        }),
        // "Each player mills five cards."
        ("Chill of Foreboding", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.library_size(P0), t.library_size(P1)), (25, 25));
        }),
        // "As an additional cost to cast this spell, discard a card. Draw two cards.
        // Amass Zombies 1."
        ("Honor the God-Pharaoh", |t, n| {
            let g = t.hand(P0, "Hill Giant");
            t.answer_choose(P0, &[obj(g)]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(g), Zone::Graveyard(P0));
            assert_eq!(t.hand_size(P0), 2);
            let a = assert_tokens(
                t,
                P0,
                1,
                "Army",
                Some((1, 1)),
                &[Color::Black],
                CardType::Creature,
            );
            assert!(t.obj_now(a[0]).chars.has_subtype("Zombie"));
            ruling!(
                "Honor the God-Pharaoh",
                "you can't cast it without discarding a card"
            );
            let mut t2 = TestGame::new(2);
            let c = pay(&mut t2, P0, n);
            assert!(t2.cast(P0, c).try_go().is_err(), "no other card to discard");
            assert_eq!(t2.zone(c), Zone::Hand(P0));
        }),
        // "Target player discards their hand."
        ("Wit's End", |t, n| {
            for _ in 0..3 {
                t.hand(P1, "Grizzly Bears");
            }
            t.hand(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
        }),
        // "Each opponent gets a poison counter. Draw a card."
        ("Prologue to Phyresis", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.g.player(P1).counters.get("poison").copied(), Some(1));
            assert_eq!(t.g.player(P0).counters.get("poison").copied(), None);
            assert_eq!(t.hand_size(P0), 1);
        }),
        // "You draw three cards and gain 3 life."
        ("Voyage Home", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 3);
            assert_eq!(t.life(P0), 23);
        }),
        // "Create a 0/3 blue Crab creature token. Investigate."
        ("Hard Evidence", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let crabs = tokens(t, P0, "Crab");
            assert_eq!(crabs.len(), 1);
            assert_eq!(t.pt(crabs[0]), (0, 3));
            assert!(t.obj_now(crabs[0]).chars.colors.contains(Color::Blue));
            assert_eq!(tokens(t, P0, "Clue").len(), 1);
        }),
        // "As an additional cost to cast this spell, sacrifice an artifact or creature.
        // Draw two cards and create a Map token."
        ("Fanatical Offering", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            let f = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Sol Ring");
            t.answer_choose(P0, &[obj(r)]);
            cast_resolve(t, P0, n, &[]);
            let ch = last_offered(t);
            assert!(
                ch.contains(&obj(r)) && ch.contains(&obj(b)),
                "an artifact or creature"
            );
            assert!(!ch.contains(&obj(f)) && !ch.contains(&obj(theirs)));
            assert_eq!(t.zone(r), Zone::Graveyard(P0));
            assert!(t.on_battlefield(b));
            assert_eq!(t.hand_size(P0), 2);
            ruling!(
                "Fanatical Offering",
                "Map tokens are a kind of predefined token."
            );
            let m = assert_tokens(t, P0, 1, "Map", None, &[], CardType::Artifact);
            assert!(t
                .obj_now(m[0])
                .chars
                .abilities
                .iter()
                .any(|a| a.text.contains("Target creature you control explores")));
        }),
        // "Draw a card for each Island you control."
        ("Flow of Ideas", |t, n| {
            t.lands(P0, "Island", 2);
            t.battlefield(P1, "Island");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 3, "two Islands and the one that paid");
        }),
        // "Target player discards two cards. Scry 2."
        ("Fill with Fright", |t, n| {
            for _ in 0..3 {
                t.hand(P1, "Grizzly Bears");
            }
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.hand_size(P1), 1);
            assert_eq!(scries(t), vec![2]);
        }),
        // "Target opponent discards a card at random."
        ("Mind Knives", |t, n| {
            t.hand(P1, "Grizzly Bears");
            t.hand(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(offered(t), vec![pl(P1)]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
        }),
        // "Draw two cards, then sacrifice a permanent."
        ("Perilous Research", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Sol Ring");
            t.answer_choose(P0, &[obj(r)]);
            cast_resolve(t, P0, n, &[]);
            let ch = last_offered(t);
            assert!(ch.contains(&obj(r)) && ch.contains(&obj(b)));
            assert!(!ch.contains(&obj(theirs)), "a permanent I control");
            assert_eq!(t.hand_size(P0), 2);
            assert_eq!(t.zone(r), Zone::Graveyard(P0));
            assert!(t.on_battlefield(b));
        }),
        // "You gain 2 life for each Plains you control."
        ("Landbind Ritual", |t, n| {
            t.battlefield(P0, "Plains");
            t.battlefield(P1, "Plains");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.life(P0), 26, "three Plains (two paid for it)");
        }),
        // "Each player loses 2 life. You draw two cards."
        ("Crushing Disappointment", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.life(P0), t.life(P1)), (18, 18));
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (2, 0));
        }),
        // "Each player sacrifices a land of their choice."
        ("Tremble", |t, n| {
            t.lands(P1, "Forest", 2);
            t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(count_named(t, P1, "Forest"), 1);
            assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
            let mine =
                t.g.battlefield
                    .iter()
                    .filter(|id| t.obj_now(**id).controller == P0)
                    .count();
            assert_eq!(mine, 1, "one of the two lands that paid for it");
        }),
        // "Any number of target players each gain 6 life."
        ("Hunters' Feast", |t, n| {
            cast_multi(t, n, &[pl(P0), pl(P1)]);
            assert_eq!((t.life(P0), t.life(P1)), (26, 26));
        }),
        // "Target opponent loses 2 life. You gain 2 life." (Buyback not paid.)
        ("Brush with Death", |t, n| {
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(offered(t), vec![pl(P1)], "an opponent");
            assert_eq!((t.life(P0), t.life(P1)), (22, 18));
            assert!(t.in_graveyard(P0, n));
        }),
        // "Target player gains 7 life and draws two cards."
        ("Kiss of the Amesha", |t, n| {
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!((t.life(P0), t.life(P1)), (20, 27));
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 2));
        }),
        // "You gain life equal to target creature's power."
        ("Soul's Grace", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert_eq!(t.life(P0), 26);
        }),
        // "Draw two cards. ~ deals 2 damage to each player."
        ("Cast Away Doubt", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 2);
            assert_eq!((t.life(P0), t.life(P1)), (18, 18));
        }),
        // "You gain 2 life for each card in your graveyard."
        ("Ancestral Tribute", |t, n| {
            for _ in 0..3 {
                t.graveyard(P0, "Grizzly Bears");
            }
            t.graveyard(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.life(P0), 26);
        }),
    ]);
}

#[test]
fn spells_damage_and_counters() {
    cr!("608.2", "608.2b", "120.3a", "122.1");
    cases(&[
        // "Put two -1/-1 counters on each creature."
        ("Darkness Descends", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P0, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.counters(g, "-1/-1"), 2);
            assert_eq!(t.pt(g), (1, 1));
            assert_eq!(t.pt(w), (4, 2));
            assert_eq!(t.counters(r, "-1/-1"), 0);
        }),
        // "~ deals 3 damage to each nontoken creature."
        ("Incandescent Aria", |t, n| {
            etb(t, P0, "Attended Knight");
            let tok = all_tokens(t, P0)[0];
            let k = t.named_on_battlefield("Attended Knight")[0];
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(k));
            assert_eq!(damage(t, w), 3);
            assert_eq!(damage(t, tok), 0);
            assert!(t.on_battlefield(tok));
        }),
        // "~ deals 3 damage to any target. Proliferate."
        ("Volt Charge", |t, n| {
            let mine = with_p1p1(t, P0, "Grizzly Bears", 1);
            let theirs = with_p1p1(t, P1, "Grizzly Bears", 1);
            t.answer_choose(P0, &[obj(mine)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.life(P1), 17);
            assert_eq!(t.counters(mine, "+1/+1"), 2);
            assert_eq!(t.counters(theirs, "+1/+1"), 1, "not chosen");
            ruling!(
                "Volt Charge",
                "won't resolve and none of its effects will happen. You won't proliferate."
            );
            let mut t2 = TestGame::new(2);
            let mine = with_p1p1(&mut t2, P0, "Grizzly Bears", 1);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_choose(P0, &[obj(mine)]);
            cast_losing_target(&mut t2, n, b);
            assert_eq!(t2.counters(mine, "+1/+1"), 1, "no proliferate");
        }),
        // "~ deals 2 damage to each nonartifact creature."
        ("Whipflare", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let s = t.battlefield(P1, "Metallic Sliver");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(b));
            assert!(t.on_battlefield(s));
            assert_eq!(damage(t, s), 0);
            assert_eq!(t.life(P1), 20);
        }),
    ]);
}
