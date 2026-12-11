//! Structure-coverage tests (item `verified-gap-3`, round 2): instants and sorceries that
//! deal damage — fixed, counted, conditional, mass and modal — each alone keeping a
//! round-trip card from being verified. Each case casts its card and checks the damage and
//! every rider, with a decoy for every target restriction and every "each" filter, and the
//! false case of every condition.

use super::vg3_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

use KeywordKind as K;

fn kw(t: &TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.obj_now(id).has_keyword(k)
}

fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

fn lives(t: &TestGame) -> (i32, i32) {
    (t.life(P0), t.life(P1))
}

/// Casts `name` from P0's hand choosing `modes`, one target per slot, and resolves it.
fn cast_modes(t: &mut TestGame, name: &str, modes: &[usize], targets: &[Entity]) {
    let c = pay(t, P0, name);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).modes(modes).go();
    t.resolve_all();
}

/// P0 attacks P1 with `attackers` (P1 blocking with `blocks`), stopping in the declare
/// blockers step (or declare attackers step if there are no blocks) with P0 to act.
fn in_combat(t: &mut TestGame, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &a);
    if blocks.is_empty() {
        t.advance_to(P0, Step::DeclareAttackers);
    } else {
        block(t, P1, blocks);
        t.advance_to(P0, Step::DeclareBlockers);
    }
    t.resolve_all();
}

#[test]
fn spell_damage_targeted() {
    cr!("608.2", "120.3", "115.1");
    cases(&[
        // "Flame Wave deals 4 damage to target player or planeswalker and each creature
        // that player or that planeswalker's controller controls."
        ("Flame Wave", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(!offered(t).contains(&obj(a)), "a player or planeswalker");
            assert_eq!(lives(t), (20, 16));
            assert!(!t.on_battlefield(a) && !t.on_battlefield(w));
            assert_eq!(damage(t, mine), 0, "that player's creatures");
            // A planeswalker: it and its controller's creatures (not the player).
            let mut t2 = TestGame::new(2);
            let u = t2.battlefield(P1, "Ugin, the Spirit Dragon");
            let g = t2.battlefield(P1, "Ancient Brontodon");
            let mine = t2.battlefield(P0, "Ancient Brontodon");
            cast_resolve(&mut t2, P0, n, &[obj(u)]);
            assert_eq!(t2.counters(u, "loyalty"), 3);
            assert_eq!((damage(&t2, g), damage(&t2, mine)), (4, 0));
            assert_eq!(lives(&t2), (20, 20));
        }),
        // "Pinpoint Avalanche deals 4 damage to target creature. The damage can't be
        // prevented."
        ("Pinpoint Avalanche", |t, n| {
            let w = t.battlefield(P1, "Ancient Brontodon");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, "Mending Hands", &[obj(w)]);
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&pl(P1)), "a creature");
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(damage(t, w), 4, "the shield doesn't prevent it");
        }),
        // "Tendrils of Corruption deals X damage to target creature and you gain X life,
        // where X is the number of Swamps you control."
        ("Tendrils of Corruption", |t, n| {
            t.lands(P0, "Swamp", 2);
            let s = t.battlefield(P1, "Swamp");
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(s)), "a creature");
            assert_eq!(
                damage(t, w),
                3,
                "three Swamps you control (one paid for it)"
            );
            assert_eq!(lives(t), (23, 20));
        }),
        // "Skred deals damage to target creature equal to the number of snow permanents
        // you control."
        ("Skred", |t, n| {
            t.lands(P0, "Snow-Covered Mountain", 2);
            let s = t.battlefield(P1, "Snow-Covered Mountain");
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(s)), "a creature");
            assert_eq!(damage(t, w), 2);
        }),
        // "Thermal Blast deals 3 damage to target creature. Threshold — ... 5 damage
        // instead if there are seven or more cards in your graveyard."
        ("Thermal Blast", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            for _ in 0..6 {
                t.graveyard(P0, "Grizzly Bears");
            }
            for _ in 0..7 {
                t.graveyard(P1, "Grizzly Bears");
            }
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(damage(t, w), 3, "six cards in your graveyard");
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Ancient Brontodon");
            for _ in 0..7 {
                t2.graveyard(P0, "Grizzly Bears");
            }
            cast_resolve(&mut t2, P0, n, &[obj(w)]);
            assert_eq!(damage(&t2, w), 5, "threshold: 5");
        }),
        // "Spiraling Embers deals damage to any target equal to the number of cards in
        // your hand."
        ("Spiraling Embers", |t, n| {
            for _ in 0..3 {
                t.hand(P0, "Grizzly Bears");
            }
            t.hand(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(lives(t), (20, 17));
        }),
        // "Razor Rings deals 4 damage to target attacking or blocking creature. You gain
        // life equal to the excess damage dealt this way."
        ("Razor Rings", |t, n| {
            ruling!("Razor Rings", "Excess damage has been dealt to a creature if the damage dealt to it is greater than lethal damage.");
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Grizzly Bears");
            let home = t.battlefield(P1, "Grizzly Bears");
            declare(t, &[(a, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(home)), "attacking or blocking");
            assert!(!t.on_battlefield(a));
            assert_eq!(t.life(P0), 22, "2 excess");
            // A blocking creature.
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Hill Giant");
            let bl = t2.battlefield(P1, "Keepers of the Faith");
            in_combat(&mut t2, &[a], &[(bl, a)]);
            cast_resolve(&mut t2, P0, n, &[obj(bl)]);
            assert!(!t2.on_battlefield(bl));
            assert_eq!(t2.life(P0), 21, "4 to a 2/3: 1 excess");
        }),
        // "Cerebral Vortex: Target player draws two cards, then Cerebral Vortex deals
        // damage to that player equal to the number of cards they've drawn this turn."
        ("Cerebral Vortex", |t, n| {
            t.g.draw_cards(P1, 1);
            t.g.draw_cards(P0, 1);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.hand_size(P1), 3);
            assert_eq!(lives(t), (20, 17), "three drawn this turn");
            let mut t2 = TestGame::new(2);
            t2.g.draw_cards(P1, 2);
            next_turn(&mut t2);
            cast_resolve(&mut t2, P0, n, &[pl(P1)]);
            assert_eq!(t2.hand_size(P1), 4);
            assert_eq!(
                lives(&t2),
                (20, 18),
                "drawn in an earlier turn: not counted"
            );
        }),
        // "Target creature gets +2/+0 until end of turn. Burning Cloak deals 2 damage to
        // that creature."
        ("Burning Cloak", |t, n| {
            let w = t.battlefield(P0, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(w), (8, 4));
            assert_eq!(damage(t, w), 2);
            next_turn(t);
            assert_eq!(t.pt(w), (6, 4), "until end of turn");
        }),
        // "Crushing Pain deals 6 damage to target creature that was dealt damage this
        // turn."
        ("Crushing Pain", |t, n| {
            let a = t.battlefield(P1, "Gigantosaurus");
            let fresh = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, "Lightning Bolt", &[obj(a)]);
            let pw = t.battlefield(P1, "Ajani Goldmane");
            cast_resolve(t, P0, "Lightning Bolt", &[obj(pw)]);
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(fresh)), "dealt damage this turn");
            assert!(!offered(t).contains(&obj(pw)), "a creature");
            assert_eq!(damage(t, a), 9, "3, then 6");
            // Dealt damage in an earlier turn: no legal target.
            next_turn(t);
            let c = pay(t, P0, n);
            assert!(
                t.cast(P0, c).target(obj(a)).try_go().is_err(),
                "an earlier turn"
            );
        }),
        // "Torrent of Fire deals damage to any target equal to the greatest mana value
        // among permanents you control."
        ("Torrent of Fire", |t, n| {
            t.battlefield(P0, "Craw Wurm");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Hornet Queen");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(lives(t), (20, 14), "6, not the opponent's 7");
        }),
        // "Weight of Spires deals damage to target creature equal to the number of
        // nonbasic lands that creature's controller controls."
        ("Weight of Spires", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let gates = t.lands(P1, "Azorius Guildgate", 2);
            t.battlefield(P1, "Plains");
            t.lands(P0, "Azorius Guildgate", 3);
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(gates[0])), "a creature");
            assert_eq!(damage(t, w), 2);
        }),
        // "Divine Retribution deals damage to target attacking creature equal to the
        // number of attacking creatures."
        ("Divine Retribution", |t, n| {
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P1, "Grizzly Bears");
            let home = t.battlefield(P1, "Grizzly Bears");
            declare(t, &[(a, pl(P0)), (b, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(home)), "attacking");
            assert_eq!(damage(t, a), 2);
        }),
        // "Summary Judgment deals 3 damage to target tapped creature. Addendum — If you
        // cast this spell during your main phase, it deals 5 damage instead."
        ("Summary Judgment", |t, n| {
            let w = t.battlefield(P1, "Ancient Brontodon");
            let untapped = t.battlefield(P1, "Craw Wurm");
            t.g.tap(w);
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(untapped)), "tapped");
            assert_eq!(damage(t, w), 5, "main phase: 5");
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Craw Wurm");
            t2.g.tap(w);
            t2.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t2, P0, n, &[obj(w)]);
            assert_eq!(damage(&t2, w), 3, "not your main phase");
        }),
        // "Ribbons of Night deals 4 damage to target creature and you gain 4 life. If {U}
        // was spent to cast this spell, draw a card."
        ("Ribbons of Night", |t, n| {
            let w = t.battlefield(P1, "Ancient Brontodon");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(damage(t, w), 4);
            assert_eq!((t.life(P0), t.hand_size(P0)), (24, 0), "no {{U}} spent");
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Craw Wurm");
            t2.battlefield(P0, "Swamp");
            t2.battlefield(P0, "Island");
            t2.lands(P0, "Wastes", 3);
            let c = t2.hand(P0, n);
            t2.cast(P0, c).target(obj(w)).go();
            t2.resolve_all();
            assert_eq!((t2.life(P0), t2.hand_size(P0)), (24, 1), "{{U}} spent");
        }),
        // "Target creature you control gets +1/+0 and gains vigilance until end of turn.
        // It deals damage equal to its power to target creature an opponent controls."
        ("Diplomatic Relations", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b), obj(w)]);
            let ch = target_choices(t, P0);
            assert!(!ch[0].contains(&obj(theirs)), "you control");
            assert!(!ch[1].contains(&obj(b)), "an opponent controls");
            assert_eq!(t.pt(b), (3, 2));
            assert!(kw(t, b, K::Vigilance));
            assert_eq!(damage(t, w), 3);
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2));
        }),
        // "Volcanic Spite deals 3 damage to target creature, planeswalker, or battle. You
        // may put a card from your hand on the bottom of your library. If you do, draw a
        // card."
        ("Volcanic Spite", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let f = t.battlefield(P1, "Forest");
            let h = t.hand(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(h)]);
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&pl(P1)));
            assert!(offered(t).contains(&obj(pw)), "a planeswalker");
            assert!(!offered(t).contains(&obj(f)), "not a land");
            assert_eq!(damage(t, w), 3);
            assert_eq!(t.g.player(P0).library[0], t.g.current(h), "on the bottom");
            assert_eq!(t.hand_size(P0), 1, "drew");
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Craw Wurm");
            t2.hand(P0, "Grizzly Bears");
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, n, &[obj(w)]);
            assert!(t2.in_hand(P0, "Grizzly Bears"), "declined");
            assert_eq!(t2.hand_size(P0), 1);
        }),
        // "Blazing Salvo deals 3 damage to target creature unless that creature's
        // controller has Blazing Salvo deal 5 damage to them."
        ("Blazing Salvo", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_yes(P1, true);
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!((damage(t, w), t.life(P1)), (0, 15));
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Craw Wurm");
            t2.answer_yes(P1, false);
            cast_resolve(&mut t2, P0, n, &[obj(w)]);
            assert_eq!((damage(&t2, w), t2.life(P1)), (3, 20));
        }),
        // "Piercing Light deals 2 damage to target attacking or blocking creature. Scry
        // 1."
        ("Piercing Light", |t, n| {
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Grizzly Bears");
            let home = t.battlefield(P1, "Grizzly Bears");
            declare(t, &[(a, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(home)));
            assert!(!t.on_battlefield(a));
            assert_eq!(scries(t), vec![1]);
            // A blocking creature; exactly 2 damage.
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Grizzly Bears");
            let bl = t2.battlefield(P1, "Ancient Brontodon");
            in_combat(&mut t2, &[a], &[(bl, a)]);
            cast_resolve(&mut t2, P0, n, &[obj(bl)]);
            assert_eq!(damage(&t2, bl), 2);
        }),
        // "Rending Flame deals 5 damage to target creature or planeswalker. If that
        // permanent is a Spirit, Rending Flame also deals 2 damage to that permanent's
        // controller."
        ("Rending Flame", |t, n| {
            let s = t.battlefield(P1, "Raging Poltergeist");
            cast_resolve(t, P0, n, &[obj(s)]);
            assert!(!t.on_battlefield(s));
            assert_eq!(lives(t), (20, 18));
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Gigantosaurus");
            let pw = t2.battlefield(P1, "Ajani Goldmane");
            let r = t2.battlefield(P1, "Sol Ring");
            cast_resolve(&mut t2, P0, n, &[obj(w)]);
            assert!(offered(&t2).contains(&obj(pw)), "a planeswalker");
            assert!(!offered(&t2).contains(&pl(P1)));
            assert!(
                !offered(&t2).contains(&obj(r)),
                "a creature or planeswalker"
            );
            assert_eq!(damage(&t2, w), 5);
            assert_eq!(lives(&t2), (20, 20), "not a Spirit");
        }),
        // "Tweeze deals 3 damage to any target. You may discard a card. If you do, draw a
        // card."
        ("Tweeze", |t, n| {
            let h = t.hand(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(h)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(lives(t), (20, 17));
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            assert_eq!(t.hand_size(P0), 1);
            let mut t2 = TestGame::new(2);
            t2.hand(P0, "Grizzly Bears");
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, n, &[pl(P1)]);
            assert!(t2.in_hand(P0, "Grizzly Bears"), "declined");
        }),
        // "Giant's Ire deals 4 damage to target player or planeswalker. If you control a
        // Giant, draw a card."
        ("Giant's Ire", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(offered(t).contains(&obj(pw)), "a planeswalker");
            assert!(!offered(t).contains(&obj(g)), "not a creature");
            assert_eq!(
                (t.life(P1), t.hand_size(P0)),
                (16, 0),
                "an opponent's Giant"
            );
            t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!((t.life(P1), t.hand_size(P0)), (12, 1));
        }),
        // "Hexgold Slash deals 2 damage to target creature. If that creature has toxic,
        // Hexgold Slash deals 4 damage to that creature instead."
        ("Hexgold Slash", |t, n| {
            etb(t, P1, "Goliath Hatchery");
            let tox = all_tokens(t, P1)[0];
            t.g.add_counters(obj(tox), "+1/+1", 2, None);
            let g = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(tox)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(damage(t, tox), 4, "toxic: 4");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert_eq!(damage(t, g), 2);
        }),
        // "Broadside Barrage deals 5 damage to target creature or planeswalker. Draw a
        // card, then discard a card."
        ("Broadside Barrage", |t, n| {
            let w = t.battlefield(P1, "Gigantosaurus");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let r = t.battlefield(P1, "Sol Ring");
            let top = t.library_top(P0, "Hill Giant");
            t.answer_choose(P0, &[obj(top)]);
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&pl(P1)));
            assert!(!offered(t).contains(&obj(r)), "a creature or planeswalker");
            assert!(offered(t).contains(&obj(pw)), "a planeswalker");
            assert_eq!(damage(t, w), 5);
            assert_eq!(t.hand_size(P0), 0, "drew, then discarded");
            assert!(t.in_graveyard(P0, "Hill Giant"));
        }),
        // "Slaying Fire deals 3 damage to any target. Adamant — If at least three red mana
        // was spent to cast this spell, it deals 4 damage instead."
        ("Slaying Fire", |t, n| {
            t.lands(P0, "Mountain", 3);
            let c = t.hand(P0, n);
            t.cast(P0, c).target(pl(P1)).go();
            t.resolve_all();
            assert_eq!(t.life(P1), 16, "adamant");
            let mut t2 = TestGame::new(2);
            cast_resolve(&mut t2, P0, n, &[pl(P1)]);
            assert_eq!(t2.life(P1), 17, "one red mana");
        }),
        // "Explosive Welcome deals 5 damage to any target and 3 damage to any other
        // target. Add {R}{R}{R}."
        ("Explosive Welcome", |t, n| {
            let w = t.battlefield(P1, "Gigantosaurus");
            cast_resolve(t, P0, n, &[pl(P1), obj(w)]);
            let ch = target_choices(t, P0);
            assert!(!ch[1].contains(&pl(P1)), "any other target");
            assert_eq!(t.life(P1), 15, "5 to the first target");
            assert_eq!(damage(t, w), 3, "3 to the other");
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 3);
        }),
        // "Galvanize deals 3 damage to target creature. If you've drawn two or more cards
        // this turn, Galvanize deals 5 damage to that creature instead."
        ("Galvanize", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            t.g.draw_cards(P0, 1);
            t.g.draw_cards(P1, 2);
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(damage(t, w), 3, "one card drawn");
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Ancient Brontodon");
            t2.g.draw_cards(P0, 2);
            cast_resolve(&mut t2, P0, n, &[obj(w)]);
            assert_eq!(damage(&t2, w), 5, "two drawn: 5");
            // Drawn in an earlier turn: 3.
            next_turn(&mut t2);
            t2.advance_to(P0, Step::PrecombatMain);
            let w = t2.battlefield(P1, "Ancient Brontodon");
            cast_resolve(&mut t2, P0, n, &[obj(w)]);
            assert_eq!(
                damage(&t2, w),
                3,
                "one card drawn this turn (the draw step)"
            );
        }),
        // "Burning Hands deals 2 damage to target creature or planeswalker. If that
        // permanent is green, Burning Hands deals 6 damage instead."
        ("Burning Hands", |t, n| {
            let w = t.battlefield(P1, "Ancient Brontodon");
            let g = t.battlefield(P1, "Hill Giant");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(offered(t).contains(&obj(pw)), "a planeswalker");
            assert!(!offered(t).contains(&obj(f)), "a creature or planeswalker");
            assert_eq!(damage(t, w), 6, "green: 6");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert_eq!(damage(t, g), 2);
        }),
        // "Profane Prayers deals X damage to any target and you gain X life, where X is
        // the number of Clerics on the battlefield."
        ("Profane Prayers", |t, n| {
            t.battlefield(P0, "Keepers of the Faith");
            t.battlefield(P1, "Keepers of the Faith");
            t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(lives(t), (22, 18));
        }),
        // "Starfall deals 3 damage to target creature. If that creature is an enchantment,
        // Starfall deals 3 damage to that creature's controller."
        ("Starfall", |t, n| {
            let e = t.battlefield(P1, "Forgeborn Oreads");
            let a = t.battlefield(P1, "Glorious Anthem");
            cast_resolve(t, P0, n, &[obj(e)]);
            assert!(
                !offered(t).contains(&obj(a)),
                "a creature (not an enchantment)"
            );
            assert!(!t.on_battlefield(e));
            assert_eq!(lives(t), (20, 17));
            let g = t.battlefield(P1, "Ancient Brontodon");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert_eq!(damage(t, g), 3);
            assert_eq!(lives(t), (20, 17), "not an enchantment");
        }),
        // "Singe deals 1 damage to target creature. That creature becomes black until end
        // of turn."
        ("Singe", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(damage(t, w), 1);
            let cs: Vec<Color> = t.obj_now(w).chars.colors.iter().collect();
            assert_eq!(
                cs,
                vec![Color::Black],
                "becomes black (not black and green)"
            );
            next_turn(t);
            assert!(
                t.obj_now(w).chars.colors.contains(Color::Green),
                "until end of turn"
            );
        }),
        // "Domain — Tribal Flames deals X damage to any target, where X is the number of
        // basic land types among lands you control."
        ("Tribal Flames", |t, n| {
            for l in ["Plains", "Island", "Island"] {
                t.battlefield(P0, l);
            }
            t.battlefield(P1, "Swamp");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.life(P1), 17, "Plains, Island and the Mountain that paid");
        }),
        // "Target creature deals damage equal to its power to itself. If that creature is
        // attacking, Wisecrack deals 2 damage to that creature's controller."
        ("Wisecrack", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(!t.on_battlefield(g));
            assert_eq!(t.life(P1), 20, "not attacking");
            let mut t2 = TestGame::new(2);
            t2.set_step(P1, Step::PrecombatMain);
            let a = t2.battlefield(P1, "Grizzly Bears");
            declare(&mut t2, &[(a, pl(P0))]);
            t2.advance_to(P1, Step::DeclareAttackers);
            cast_resolve(&mut t2, P0, n, &[obj(a)]);
            assert!(!t2.on_battlefield(a));
            assert_eq!(t2.life(P1), 18, "attacking");
        }),
        // "Feedback Bolt deals damage to target player or planeswalker equal to the number
        // of artifacts you control."
        ("Feedback Bolt", |t, n| {
            t.lands(P0, "Sol Ring", 2);
            t.battlefield(P1, "Sol Ring");
            let g = t.battlefield(P1, "Hill Giant");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(offered(t).contains(&obj(pw)) && !offered(t).contains(&obj(g)));
            assert_eq!(t.life(P1), 18);
        }),
        // "Kabira Takedown deals damage equal to the number of creatures you control to
        // target creature or planeswalker."
        ("Kabira Takedown // Kabira Plateau", |t, n| {
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&pl(P1)));
            assert!(offered(t).contains(&obj(pw)) && !offered(t).contains(&obj(f)));
            assert_eq!(damage(t, w), 2);
        }),
        // "Feast of Flesh deals X damage to target creature and you gain X life, where X
        // is 1 plus the number of cards named Feast of Flesh in all graveyards."
        ("Feast of Flesh", |t, n| {
            t.graveyard(P0, n);
            t.graveyard(P1, n);
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(
                damage(t, w),
                3,
                "1 plus two (it's on the stack as it resolves)"
            );
            assert_eq!(t.life(P0), 23);
        }),
        // "Cackling Flames deals 3 damage to any target. Hellbent — ... 5 damage instead
        // if you have no cards in hand."
        ("Cackling Flames", |t, n| {
            t.hand(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.life(P1), 17);
            let mut t2 = TestGame::new(2);
            t2.hand(P1, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[pl(P1)]);
            assert_eq!(t2.life(P1), 15, "hellbent");
        }),
        // "Target creature with flying loses flying until end of turn. Crash Landing deals
        // damage to that creature equal to the number of Forests you control."
        ("Crash Landing", |t, n| {
            ruling!(
                "Crash Landing",
                "Crash Landing can't target a creature without flying just to deal damage to it."
            );
            let f = t.battlefield(P1, "Sunspire Griffin");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(b)), "with flying");
            assert_eq!(damage(t, f), 2, "two Forests (one paid)");
            assert!(!kw(t, f, K::Flying));
            next_turn(t);
            assert!(kw(t, f, K::Flying), "until end of turn");
        }),
        // "Vertigo deals 2 damage to target creature with flying. That creature loses
        // flying until end of turn."
        ("Vertigo", |t, n| {
            let f = t.battlefield(P1, "Sunspire Griffin");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(b)), "with flying");
            assert_eq!(damage(t, f), 2);
            assert!(!kw(t, f, K::Flying));
            next_turn(t);
            assert!(kw(t, f, K::Flying), "until end of turn");
        }),
        // "Lightning Dart deals 1 damage to target creature. If that creature is white or
        // blue, Lightning Dart deals 4 damage to it instead."
        ("Lightning Dart", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let u = t.battlefield(P1, "Air Elemental");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(damage(t, w), 1);
            cast_resolve(t, P0, n, &[obj(u)]);
            assert!(!t.on_battlefield(u), "blue: 4 to a 4/4");
            let mut t2 = TestGame::new(2);
            let s2 = t2.battlefield(P1, "Serra Angel");
            t2.g.add_counters(obj(s2), "+1/+1", 1, None);
            cast_resolve(&mut t2, P0, n, &[obj(s2)]);
            assert_eq!(damage(&t2, s2), 4, "white: 4");
        }),
        // "This spell costs {1} less to cast if you control a Vampire. Neonate's Rush
        // deals 1 damage to target creature and 1 damage to its controller. Draw a card."
        ("Neonate's Rush", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(damage(t, w), 1);
            assert_eq!((t.life(P1), t.hand_size(P0)), (19, 1));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, "Voldaren Epicure");
            t2.battlefield(P0, "Mountain");
            t2.battlefield(P0, "Wastes");
            let c = t2.hand(P0, n);
            let w = t2.battlefield(P1, "Craw Wurm");
            assert!(
                t2.cast(P0, c).target(obj(w)).try_go().is_ok(),
                "{{1}}{{R}} with a Vampire"
            );
        }),
    ]);
}

#[test]
fn spell_damage_mass_and_modal() {
    cr!("608.2", "120.3", "700.2a");
    cases(&[
        // "Syphon Soul deals 2 damage to each other player. You gain life equal to the
        // damage dealt this way."
        ("Syphon Soul", |t, n| {
            *t = TestGame::new(3);
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.life(P0), t.life(P1), t.life(PlayerId(2))), (24, 18, 18));
        }),
        // "Dogpile deals damage to any target equal to the number of attacking creatures
        // you control."
        ("Dogpile", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            in_combat(t, &[a, b], &[]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.life(P1), 18, "two attackers");
        }),
        // "Warpath deals 3 damage to each blocking creature and each blocked creature."
        ("Warpath", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let free = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            in_combat(t, &[a, free], &[(w, a)]);
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(a));
            assert_eq!(damage(t, w), 3);
            assert_eq!(
                (damage(t, free), damage(t, idle)),
                (0, 0),
                "unblocked; not blocking"
            );
        }),
        // "Hail Storm deals 2 damage to each attacking creature and 1 damage to you and
        // each creature you control."
        ("Hail Storm", |t, n| {
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Hill Giant");
            let home = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            declare(t, &[(a, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            cast_resolve(t, P0, n, &[]);
            assert_eq!((damage(t, a), damage(t, home), damage(t, mine)), (2, 0, 1));
            assert_eq!(lives(t), (19, 20));
        }),
        // "Choose one — • Slagstorm deals 3 damage to each creature. • Slagstorm deals 3
        // damage to each player."
        ("Slagstorm", |t, n| {
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Craw Wurm");
            cast_modes(t, n, &[0], &[]);
            assert!(!t.on_battlefield(a));
            assert_eq!(damage(t, b), 3);
            assert_eq!(lives(t), (20, 20));
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Hill Giant");
            cast_modes(&mut t2, n, &[1], &[]);
            assert_eq!(lives(&t2), (17, 17));
            assert_eq!(damage(&t2, a), 0);
        }),
        // "For each player, Incite Rebellion deals damage to that player and each creature
        // that player controls equal to the number of creatures they control."
        ("Incite Rebellion", |t, n| {
            let a = t.battlefield(P0, "Craw Wurm");
            t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(lives(t), (18, 19));
            assert_eq!((damage(t, a), damage(t, b)), (2, 1));
        }),
        // "Volcanic Spray deals 1 damage to each creature without flying and each player."
        ("Volcanic Spray", |t, n| {
            let e = t.battlefield(P1, "Llanowar Elves");
            let f = t.battlefield(P1, "Birds of Paradise");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(e));
            assert!(t.on_battlefield(f), "with flying");
            assert_eq!(lives(t), (19, 19));
        }),
        // "Wing Storm deals damage to each player equal to twice the number of creatures
        // that player controls with flying."
        ("Wing Storm", |t, n| {
            t.battlefield(P1, "Sunspire Griffin");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sunspire Griffin");
            t.battlefield(P0, "Sunspire Griffin");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(lives(t), (16, 18));
        }),
        // "Choose one — • Creatures you control get +1/+1 until end of turn. • This spell
        // deals 5 damage to target attacking creature."
        ("You Hear Something on Watch", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[0], &[]);
            assert_eq!((t.pt(b), t.pt(theirs)), ((3, 3), (2, 2)));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
            let mut t2 = TestGame::new(2);
            t2.set_step(P1, Step::PrecombatMain);
            let a = t2.battlefield(P1, "Ancient Brontodon");
            let home = t2.battlefield(P1, "Hill Giant");
            declare(&mut t2, &[(a, pl(P0))]);
            t2.advance_to(P1, Step::DeclareAttackers);
            cast_modes(&mut t2, n, &[1], &[obj(a)]);
            assert!(!offered(&t2).contains(&obj(home)), "attacking");
            assert_eq!(damage(&t2, a), 5);
        }),
        // "Choose one — • Midnight Charm deals 1 damage to target creature and you gain 1
        // life. • Target creature gains first strike until end of turn. • Tap target
        // creature."
        ("Midnight Charm", |t, n| {
            let e = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[0], &[obj(e)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(damage(t, e), 1);
            assert_eq!(t.life(P0), 21);
            let mut t3 = TestGame::new(2);
            let b = t3.battlefield(P0, "Grizzly Bears");
            cast_modes(&mut t3, n, &[1], &[obj(b)]);
            assert!(kw(&t3, b, K::FirstStrike));
            next_turn(&mut t3);
            assert!(!kw(&t3, b, K::FirstStrike), "until end of turn");
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t2, n, &[2], &[obj(b)]);
            assert!(t2.obj_now(b).tapped);
            assert_eq!(t2.life(P0), 20);
        }),
        // "Tectonic Hazard deals 1 damage to each opponent and each creature they control."
        ("Tectonic Hazard", |t, n| {
            *t = TestGame::new(3);
            let e = t.battlefield(P1, "Llanowar Elves");
            let e2 = t.battlefield(PlayerId(2), "Llanowar Elves");
            let mine = t.battlefield(P0, "Llanowar Elves");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(e) && !t.on_battlefield(e2));
            assert!(t.on_battlefield(mine));
            assert_eq!((t.life(P0), t.life(P1), t.life(PlayerId(2))), (20, 19, 19));
        }),
        // "Skyreaping deals damage to each creature with flying equal to your devotion to
        // green."
        ("Skyreaping", |t, n| {
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Llanowar Elves");
            let f = t.battlefield(P1, "Sunspire Griffin");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(damage(t, f), 1, "devotion 1: the Bears' {{G}}");
            assert_eq!(damage(t, b), 0, "without flying");
        }),
        // "Choose one — • Thunderbolt deals 3 damage to target player or planeswalker. •
        // Thunderbolt deals 4 damage to target creature with flying."
        ("Thunderbolt", |t, n| {
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let g = t.battlefield(P1, "Hill Giant");
            cast_modes(t, n, &[0], &[pl(P1)]);
            assert!(offered(t).contains(&obj(pw)) && !offered(t).contains(&obj(g)));
            assert_eq!(t.life(P1), 17);
            let mut t2 = TestGame::new(2);
            let f = t2.battlefield(P1, "Serra Angel");
            t2.g.add_counters(obj(f), "+1/+1", 1, None);
            let w = t2.battlefield(P1, "Craw Wurm");
            cast_modes(&mut t2, n, &[1], &[obj(f)]);
            assert!(!offered(&t2).contains(&obj(w)), "with flying");
            assert_eq!(damage(&t2, f), 4);
        }),
        // "Choose one — • 1 damage to each creature your opponents control. • 4 damage to
        // target creature."
        ("Iroh's Demonstration", |t, n| {
            let e = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Llanowar Elves");
            cast_modes(t, n, &[0], &[]);
            assert_eq!(damage(t, e), 1);
            assert!(t.on_battlefield(mine) && damage(t, mine) == 0);
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Ancient Brontodon");
            let r = t2.battlefield(P1, "Sol Ring");
            cast_modes(&mut t2, n, &[1], &[obj(w)]);
            assert!(!offered(&t2).contains(&obj(r)), "a creature");
            assert_eq!(damage(&t2, w), 4);
        }),
        // "Scouring Sands deals 1 damage to each creature your opponents control. Scry 1."
        ("Scouring Sands", |t, n| {
            let e = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Llanowar Elves");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(damage(t, e), 1);
            assert!(t.on_battlefield(mine) && damage(t, mine) == 0);
            assert_eq!(scries(t), vec![1]);
        }),
        // "Sulfurous Blast deals 2 damage to each creature and each player. If you cast
        // this spell during your main phase, ... 3 damage ... instead."
        ("Sulfurous Blast", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(g));
            assert_eq!(lives(t), (17, 17));
            let mut t2 = TestGame::new(2);
            let g = t2.battlefield(P1, "Hill Giant");
            t2.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t2, P0, n, &[]);
            assert_eq!(damage(&t2, g), 2, "not your main phase");
            assert_eq!(lives(&t2), (18, 18));
        }),
        // "Choose one — ... • Fever Charm deals 3 damage to target Wizard creature."
        ("Fever Charm", |t, n| {
            let w = t.battlefield(P1, "Tolarian Scholar");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.g.add_counters(obj(w), "+1/+1", 1, None);
            cast_modes(t, n, &[2], &[obj(w)]);
            assert!(!offered(t).contains(&obj(b)), "a Wizard");
            assert_eq!(damage(t, w), 3);
            let mut t3 = TestGame::new(2);
            let h = t3.battlefield_sick(P0, "Grizzly Bears");
            cast_modes(&mut t3, n, &[0], &[obj(h)]);
            assert!(kw(&t3, h, K::Haste));
            next_turn(&mut t3);
            assert!(!kw(&t3, h, K::Haste), "until end of turn");
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_modes(&mut t2, n, &[1], &[obj(b)]);
            assert_eq!(t2.pt(b), (4, 2));
            next_turn(&mut t2);
            assert_eq!(t2.pt(b), (2, 2));
        }),
    ]);
}

#[test]
fn spell_damage_player_choices() {
    cr!("608.2", "120.3");
    cases(&[
        // "Target player discards two cards at random unless that player has Skullscorch
        // deal 4 damage to them."
        ("Skullscorch", |t, n| {
            for _ in 0..3 {
                t.hand(P1, "Grizzly Bears");
            }
            t.answer_yes(P1, true);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!((t.life(P1), t.hand_size(P1)), (16, 3));
            let mut t2 = TestGame::new(2);
            for _ in 0..3 {
                t2.hand(P1, "Grizzly Bears");
            }
            t2.answer_yes(P1, false);
            cast_resolve(&mut t2, P0, n, &[pl(P1)]);
            assert_eq!((t2.life(P1), t2.hand_size(P1)), (20, 1));
        }),
        // "Any player may have Book Burning deal 6 damage to them. If no one does, target
        // player mills six cards."
        ("Book Burning", |t, n| {
            t.answer_yes(P1, true);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.life(P1), 14);
            assert_eq!(t.library_size(P1), 30, "someone took the damage");
            let mut t2 = TestGame::new(2);
            t2.answer_yes(P0, false);
            t2.answer_yes(P1, false);
            cast_resolve(&mut t2, P0, n, &[pl(P1)]);
            assert_eq!(t2.library_size(P1), 24);
            assert_eq!(lives(&t2), (20, 20));
        }),
    ]);
}

#[test]
fn spell_damage_target_lost() {
    cr!("608.2b");
    cases(&[
        ("Tendrils of Corruption", |t, n| {
            ruling!(
                "Tendrils of Corruption",
                "the spell doesn't resolve. You don't gain X life."
            );
            let w = t.battlefield(P1, "Craw Wurm");
            cast_losing_target(t, n, w);
            assert_eq!(t.life(P0), 20);
        }),
        ("Broadside Barrage", |t, n| {
            ruling!(
                "Broadside Barrage",
                "You won’t get to draw a card and discard a card."
            );
            let w = t.battlefield(P1, "Craw Wurm");
            cast_losing_target(t, n, w);
            assert_eq!(t.library_size(P0), 30, "no draw");
        }),
    ]);
}
