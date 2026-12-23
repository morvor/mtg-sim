//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when a creature
//! attacks, isn't blocked, becomes blocked, becomes tapped, enters, deals damage or is dealt
//! damage, and deal or prevent damage (or replace the creature's own combat damage). Each
//! case provokes its trigger, checks the damage exactly, and provokes a near miss for every
//! qualifier.

use super::vg4e_common::*;
use mtg_engine::*;

const BLOCKS: Step = Step::DeclareBlockers;
const ATTACKS: Step = Step::DeclareAttackers;

/// P0's `c`, attacking P1 in P0's next turn, isn't kept from dealing combat damage anymore:
/// the "may" of its unblocked trigger is declined.
fn next_turn_it_hits(t: &mut TestGame, c: ObjectId, n: i32) {
    let life = t.life(P1);
    let asked = yes_asked(t, P0);
    t.answer_yes(P0, false);
    swing_next_turn(t, &[c]);
    assert_eq!(yes_asked(t, P0), asked + 1, "declined");
    assert_eq!(t.life(P1), life - n, "it deals its combat damage");
}

#[test]
fn attacks_and_isnt_blocked_instead_of_combat_damage() {
    cr!("509.1h", "509.3g", "510.1a", "603.5", "118.12");
    cases(&[
        // "Whenever this creature attacks and isn't blocked, you may gain control of target
        // artifact defending player controls. If you do, this creature assigns no combat
        // damage this turn."
        ("Kukemssa Pirates", |t, n| {
            cr!("508.5a", "611.2a");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            let gnomes = t.battlefield(P1, "Bottle Gnomes");
            let no = [
                obj(t.battlefield(P1, "Glorious Anthem")),
                obj(t.battlefield(P0, "Sol Ring")),
                obj(t.battlefield(P2, "Sol Ring")),
            ];
            t.answer_targets(P0, &[obj(ring)]);
            t.answer_yes(P0, true);
            let v = [(c, pl(P1)), (bears, pl(P1))];
            assert_eq!(attack_to(t, &v, &[], BLOCKS), 1);
            offers(t, &[obj(ring), obj(gnomes)], &no);
            t.resolve_all();
            assert_eq!(t.obj_now(ring).controller, P0);
            at(t, P0, Step::EndOfCombat);
            assert_eq!(lives(t), [20, 18, 20], "only the Bears dealt damage");
            // Only this turn; the control lasts.
            next_turn_it_hits(t, c, 2);
            assert_eq!(t.obj_now(ring).controller, P0, "no duration");
            assert_eq!(t.obj_now(gnomes).controller, P1, "declined");
            // Blocked.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Stone");
            t.battlefield(P1, "Sol Ring");
            assert_eq!(attack_to(&mut t, &[(c, pl(P1))], &[(w, c)], BLOCKS), 0);
            at(&mut t, P0, Step::EndOfCombat);
            assert_eq!(damage(&t, w), 2);
            // No artifact to gain control of: it deals its combat damage.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let ring = t.battlefield(P1, "Sol Ring");
            t.answer_yes(P0, true);
            assert_eq!(attack_to(&mut t, &[(c, pl(P1))], &[], BLOCKS), 1);
            exile_it(&mut t, ring);
            at(&mut t, P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 18, "the target is gone");
            let (mut t, c) = two_opponents(n);
            t.answer_yes(P0, true);
            only_p2(&mut t, c);
        }),
        // "Whenever this creature attacks and isn't blocked, you may have it deal damage
        // equal to its power to target creature. If you do, this creature assigns no combat
        // damage this turn."
        ("Dwarven Vigilantes", |t, n| {
            cr!("608.2h");
            let c = with_p1p1(t, P0, n, 1);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Ancient Brontodon");
            let ring = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            let v = [(c, pl(P1)), (bears, pl(P1))];
            assert_eq!(attack_to(t, &v, &[], BLOCKS), 1);
            offers(
                t,
                &[obj(b), obj(bears), obj(c)],
                &[obj(ring), pl(P1), pl(P0)],
            );
            // Its power as the ability resolves.
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            at(t, P0, Step::EndOfCombat);
            assert_eq!(damage(t, b), 4, "2/2 with two +1/+1 counters");
            assert_eq!(noncombat_by(t, c, obj(b)), 4);
            assert_eq!(t.life(P1), 18, "only the Bears dealt combat damage");
            next_turn_it_hits(t, c, 4);
            assert_eq!(damage(t, b), 0, "declined");
            // Blocked.
            my_next_main(t);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[(b, c)], BLOCKS), 0);
        }),
        // "Whenever this creature attacks and isn't blocked, you may put the top creature
        // card of defending player's graveyard onto the battlefield under your control. If
        // you do, this creature assigns no combat damage this turn."
        ("Bone Dancer", |t, n| {
            cr!("110.2a", "404.2", "508.5a");
            ruling!(
                "Bone Dancer",
                "The “top” card of your graveyard is the card that was put there most recently."
            );
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let deep = t.graveyard(P1, "Craw Wurm");
            let g = t.graveyard(P1, "Hill Giant");
            t.graveyard(P1, "Lightning Bolt");
            t.graveyard(P2, "Air Elemental");
            t.graveyard(P0, "Air Elemental");
            t.answer_yes(P0, true);
            let v = [(c, pl(P1)), (bears, pl(P1))];
            assert_eq!(attack_to(t, &v, &[], BLOCKS), 1);
            at(t, P0, Step::EndOfCombat);
            assert!(t.on_battlefield(g), "the top creature card");
            assert_eq!((t.obj_now(g).controller, t.obj_now(g).owner), (P0, P1));
            assert!(!tapped(t, g) && !t.obj_now(g).face_down);
            assert_eq!(lives(t), [20, 18, 20], "only the Bears dealt damage");
            assert!(t.named_on_battlefield("Air Elemental").is_empty());
            next_turn_it_hits(t, c, 2);
            assert_eq!(t.zone(deep), Zone::Graveyard(P1), "declined");
            my_next_main(t);
            let w = t.battlefield(P1, "Wall of Stone");
            assert_eq!(
                attack_to(t, &[(c, pl(P1))], &[(w, c)], BLOCKS),
                0,
                "blocked"
            );
            // No creature card there: you can't, so it deals its damage.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            t.graveyard(P1, "Lightning Bolt");
            t.answer_yes(P0, true);
            swing(&mut t, &[c]);
            assert_eq!(t.life(P1), 18);
            let (mut t, c) = two_opponents(n);
            t.answer_yes(P0, true);
            only_p2(&mut t, c);
        }),
    ]);
}

#[test]
fn damage_when_it_attacks() {
    cr!("508.1m", "508.3a", "603.2", "120.3");
    cases(&[
        // "Flying, haste. Whenever this creature attacks while saddled, it deals 2 damage to
        // any target. Saddle 3."
        ("Dracosaur Auxiliary", |t, n| {
            cr!("702.171a", "702.171b");
            ruling!(
                "Dracosaur Auxiliary",
                "will trigger only if that creature was saddled when it was declared as an attacker"
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            // Saddled in this turn only.
            let r = t.battlefield(P0, "Hill Giant");
            t.answer_choose(P0, &[obj(r)]);
            act(t, P0, c, "saddle", &[]).expect("saddle 3");
            t.resolve_all();
            assert!(tapped(t, r));
            t.answer_targets(P0, &[obj(b.theirs)]);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[], ATTACKS), 1);
            b.any_target(t);
            at(t, P0, Step::EndOfCombat);
            assert_eq!(damage(t, b.theirs), 2);
            assert_eq!(t.life(P1), 16);
            my_next_main(t);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[], ATTACKS), 0);
            assert_eq!(aims(t, P0), 1, "not saddled anymore");
            // Another creature attacks while it's saddled.
            my_next_main(t);
            t.answer_choose(P0, &[obj(r)]);
            act(t, P0, c, "saddle", &[]).expect("saddle 3");
            t.resolve_all();
            let o = t.battlefield(P0, "Hill Giant");
            assert_eq!(attack_to(t, &[(o, pl(P1))], &[], ATTACKS), 0);
        }),
        // "Whenever this creature attacks, defending player may pay {U}. If that player does,
        // prevent all combat damage that would be dealt by this creature this turn."
        ("Mtenda Lion", |t, n| {
            cr!("508.5a", "615.1a", "118.12");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let i = t.battlefield(P2, "Island");
            t.battlefield(P1, "Island");
            t.answer_yes(P2, true);
            combat(t, &[(c, pl(P2)), (bears, pl(P2))], &[]);
            assert_eq!(
                (yes_asked(t, P2), yes_asked(t, P1)),
                (1, 0),
                "defending player"
            );
            assert!(tapped(t, i), "{{U}} was paid");
            assert_eq!(lives(t), [20, 20, 18], "only the Bears' damage");
            hits_player(t, c, P2, 1);
            assert_eq!(t.life(P2), 17, "only combat damage is prevented");
            t.g.deal_damage(c, pl(P0), 1, true);
            assert_eq!(t.life(P0), 20, "all of it");
            // The next turn: declined.
            my_next_main(t);
            t.answer_yes(P2, false);
            combat(t, &[(c, pl(P2))], &[]);
            assert_eq!(yes_asked(t, P2), 2);
            assert_eq!(lives(t), [20, 20, 15]);
            // Blocked: the damage it would deal to the blocker is prevented too.
            my_next_main(t);
            let w = t.battlefield(P2, "Wall of Stone");
            t.answer_yes(P2, true);
            combat(t, &[(c, pl(P2))], &[(w, c)]);
            assert_eq!((yes_asked(t, P2), damage(t, w)), (3, 0));
            another_attacks(t);
            // {U} can't be paid with other mana.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let f = t.battlefield(P1, "Forest");
            t.answer_yes(P1, true);
            swing(&mut t, &[c]);
            assert_eq!((t.life(P1), tapped(&t, f)), (18, false));
        }),
        // "Whenever this creature attacks, if you control a Chandra planeswalker, this
        // creature deals 2 damage to any target."
        ("Karplusan Hound", |_, n| {
            cr!("603.4");
            let game = |chandra: Option<(PlayerId, &str)>| {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                let b = board(&mut t);
                let p = chandra.map(|(p, w)| t.battlefield(p, w));
                t.answer_targets(P0, &[obj(b.theirs)]);
                let k = attack_to(&mut t, &[(c, pl(P1))], &[], ATTACKS);
                (t, b, p, k)
            };
            const CH: &str = "Chandra, Novice Pyromancer";
            assert_eq!(game(None).3, 0);
            assert_eq!(game(Some((P1, CH))).3, 0, "an opponent's Chandra");
            assert_eq!(game(Some((P0, "Sarkhan Vol"))).3, 0, "not a Chandra");
            let (mut t, b, _, k) = game(Some((P0, CH)));
            assert_eq!(k, 1);
            b.any_target(&t);
            t.resolve_all();
            assert_eq!(damage(&t, b.theirs), 2);
            another_attacks(&mut t);
            // The Chandra is gone as it resolves.
            let (mut t, b, p, k) = game(Some((P0, CH)));
            assert_eq!(k, 1);
            exile_it(&mut t, p.unwrap());
            t.resolve_all();
            assert_eq!(damage(&t, b.theirs), 0);
        }),
        // "Whenever this creature attacks, it deals 1 damage to target creature an opponent
        // controls."
        ("Fire-Omen Crane", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let p2s = t.battlefield(P2, "Ancient Brontodon");
            t.answer_targets(P0, &[obj(p2s)]);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[], ATTACKS), 1);
            offers(
                t,
                &[obj(b.theirs), obj(p2s)],
                &[obj(b.mine), obj(c), obj(b.walker), obj(b.ring), pl(P1)],
            );
            t.resolve_all();
            assert_eq!((damage(t, p2s), damage(t, b.theirs)), (1, 0));
            another_attacks(t);
        }),
        // "Whenever this creature attacks, it deals 1 damage to target creature defending
        // player controls. If that creature is a Zombie, this creature deals 2 damage to it
        // instead."
        ("Purifying Dragon", |t, n| {
            cr!("508.5a", "608.2c");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let z = t.battlefield(P1, "Rotting Mastodon");
            let p2s = t.battlefield(P2, "Rotting Mastodon");
            t.answer_targets(P0, &[obj(b.theirs)]);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[], ATTACKS), 1);
            offers(
                t,
                &[obj(b.theirs), obj(z)],
                &[obj(b.mine), obj(p2s), obj(b.walker), pl(P1)],
            );
            t.resolve_all();
            assert_eq!(damage(t, b.theirs), 1, "not a Zombie");
            my_next_main(t);
            t.answer_targets(P0, &[obj(z)]);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[], ATTACKS), 1);
            t.resolve_all();
            assert_eq!(damage(t, z), 2, "a Zombie: 2 instead");
            assert_eq!(damage(t, b.theirs), 0);
            another_attacks(t);
            let (mut t, c) = two_opponents(n);
            only_p2(&mut t, c);
        }),
        // "Void Shields — Protection from mana value 3 or less. Gatling Blaster — Whenever
        // this Vehicle attacks, it deals 5 damage to each opponent. Crew 4."
        ("Reaver Titan", |t, n| {
            cr!("702.122a", "702.16f");
            ruling!(
                "Reaver Titan",
                "Reaver Titan can't be blocked by creatures with mana value 3 or less."
            );
            *t = TestGame::new(3);
            let v = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Craw Wurm");
            let small = t.battlefield(P1, "Trained Armodon");
            let big = t.battlefield(P1, "Rotting Mastodon");
            crew(t, v, &[g]);
            combat(t, &[(v, pl(P1))], &[(big, v)]);
            assert_eq!(
                lives(t),
                [20, 15, 15],
                "each opponent, though it was blocked"
            );
            assert_eq!(noncombat_by(t, v, pl(P2)), 5);
            another_attacks(t);
            my_next_main(t);
            t.g.objects[g.0 as usize].tapped = false;
            crew(t, v, &[g]);
            t.attack(&[(v, pl(P1))], &[(small, v)]);
            t.resolve_all();
            assert_eq!(lives(t), [20, 0, 10], "it couldn't be blocked: 5 and 10");
        }),
        // "Vigilance, haste. Whenever Eivor attacks, it deals damage equal to the number of
        // Equipment you control to each opponent."
        ("Eivor, Battle-Ready", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Stone");
            t.battlefield(P1, "Bonesplitter");
            t.battlefield(P0, "Sol Ring");
            for e in ["Bonesplitter", "Leonin Scimitar", "Bonesplitter"] {
                t.battlefield(P0, e);
            }
            combat(t, &[(c, pl(P1))], &[(w, c)]);
            assert_eq!(lives(t), [20, 17, 17], "three Equipment of yours");
            assert_eq!(noncombat_by(t, c, pl(P1)), 3);
            another_attacks(t);
            assert!(t.on_battlefield(c));
        }),
        // "Bushido 1. Whenever this creature attacks, you may have it deal 1 damage to each
        // creature defending player controls."
        ("Ronin Cliffrider", |t, n| {
            cr!("508.5a", "603.5");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let second = t.battlefield(P1, "Hill Giant");
            let p2s = t.battlefield(P2, "Hill Giant");
            t.answer_yes(P0, true);
            combat(t, &[(c, pl(P1))], &[]);
            let all = [b.theirs, second, b.mine, c, p2s];
            assert_eq!(all.map(|x| damage(t, x)), [1, 1, 0, 0, 0]);
            assert_eq!(lives(t), [20, 18, 20], "creatures only");
            assert_eq!(t.counters(b.walker, "loyalty"), 4);
            my_next_main(t);
            t.answer_yes(P0, false);
            combat(t, &[(c, pl(P1))], &[]);
            assert_eq!(yes_asked(t, P0), 2);
            assert_eq!(all.map(|x| damage(t, x)), [0; 5], "declined");
            another_attacks(t);
            let (mut t, c) = two_opponents(n);
            t.answer_yes(P0, true);
            only_p2(&mut t, c);
        }),
    ]);
}

/// `src` deals `n` noncombat damage to `p`.
fn hits_player(t: &mut TestGame, src: ObjectId, p: PlayerId, n: u32) {
    t.g.deal_damage(src, pl(p), n, false);
    t.resolve_all();
}

#[test]
fn becomes_blocked_or_becomes_tapped() {
    cr!("509.3c", "603.2e", "615.1a");
    cases(&[
        // "Whenever this creature becomes blocked, clash with an opponent. If you win, this
        // creature deals 4 damage to each creature blocking it."
        ("Fire Juggler", |t, n| {
            cr!("701.30a", "701.30b", "701.30d");
            // P0 reveals `mine`, P1 `theirs`; two creatures block the Juggler, one blocks
            // another attacker, and one doesn't block.
            let run = |mine: &str, theirs: &str| {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                let bears = t.battlefield(P0, "Grizzly Bears");
                let x = [
                    t.battlefield(P1, "Wall of Stone"),
                    t.battlefield(P1, "Rotting Mastodon"),
                    t.battlefield(P1, "Wall of Stone"),
                    t.battlefield(P1, "Wall of Stone"),
                ];
                let a = t.library_top(P0, mine);
                let b = t.library_top(P1, theirs);
                t.answer_yes(P0, true);
                t.answer_yes(P1, false);
                let k = attack_to(
                    &mut t,
                    &[(c, pl(P1)), (bears, pl(P1))],
                    &[(x[0], c), (x[1], c), (x[2], bears)],
                    BLOCKS,
                );
                assert_eq!(k, 1, "blocked by two creatures: once");
                t.resolve_all();
                assert!(was_revealed(&t, a) && was_revealed(&t, b));
                assert_eq!(t.g.current(a), t.g.player(P0).library[0], "on the bottom");
                assert_eq!(t.g.current(b), top(&t, P1), "kept on top");
                assert_eq!(t.life(P1), 20);
                x.map(|y| damage(&t, y))
            };
            assert_eq!(run("Hill Giant", "Trained Armodon"), [4, 4, 0, 0]);
            assert_eq!(run("Trained Armodon", "Hill Giant"), [0; 4], "lost");
            assert_eq!(
                run("Hill Giant", "Giant Spider"),
                [0; 4],
                "a tie: no one wins"
            );
            let c = t.battlefield(P0, n);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[], BLOCKS), 0, "not blocked");
        }),
        // "Whenever this creature becomes blocked, prevent all combat damage that would be
        // dealt by it this turn."
        ("Ignoble Soldier", |t, n| {
            cr!("615.6", "611.2a");
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Wall of Stone");
            let w2 = t.battlefield(P1, "Wall of Stone");
            combat(t, &[(c, pl(P1)), (bears, pl(P1))], &[(w, c), (w2, bears)]);
            assert_eq!((damage(t, w), damage(t, w2)), (0, 2), "only by the Soldier");
            hits_player(t, c, P1, 1);
            assert_eq!(t.life(P1), 19, "only combat damage");
            swing_next_turn(t, &[c]);
            assert_eq!(t.life(P1), 16, "not blocked, another turn");
            // Another attacker becomes blocked, and it doesn't.
            my_next_main(t);
            let v = [(c, pl(P1)), (bears, pl(P1))];
            assert_eq!(attack_to(t, &v, &[(w2, bears)], BLOCKS), 0);
            at(t, P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 13);
            // With trample: the damage to the player is prevented too, whoever it is.
            my_next_main(t);
            let rage = t.battlefield(P0, "Primal Rage");
            let o = t.battlefield(P1, "Ornithopter");
            combat(t, &[(c, pl(P1))], &[(o, c)]);
            assert_eq!(fires(t, c, pl(P0), 1, true), 0);
            assert_eq!((t.on_battlefield(o), lives(t)), (true, vec![20, 13]));
            exile_it(t, rage);
            // Damage dealt to it isn't prevented.
            my_next_main(t);
            let g = t.battlefield(P1, "Hill Giant");
            combat(t, &[(c, pl(P1))], &[(g, c)]);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert_eq!(damage(t, g), 0);
        }),
        // "Whenever this creature becomes blocked, prevent all combat damage that would be
        // dealt this turn."
        ("Leery Fogbeast", |t, n| {
            cr!("615.6", "611.2a");
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            combat(t, &[(c, pl(P1)), (bears, pl(P1))], &[(g, c)]);
            assert_eq!((damage(t, c), damage(t, g)), (0, 0));
            assert!(t.on_battlefield(c) && t.on_battlefield(g));
            assert_eq!(t.life(P1), 20, "the unblocked Bears' damage too");
            t.g.deal_damage(bears, pl(P0), 1, true);
            assert_eq!(
                t.life(P0),
                20,
                "all combat damage, whoever would be dealt it"
            );
            hits_player(t, c, P1, 1);
            assert_eq!(t.life(P1), 19, "only combat damage");
            my_next_main(t);
            swing(t, &[c, bears]);
            assert_eq!(t.life(P1), 13, "unblocked, another turn: 4 and 2");
            // Another attacker becomes blocked, and it doesn't.
            my_next_main(t);
            let v = [(c, pl(P1)), (bears, pl(P1))];
            assert_eq!(attack_to(t, &v, &[(g, bears)], BLOCKS), 0);
            at(t, P0, Step::EndOfCombat);
            assert_eq!((t.life(P1), t.on_battlefield(bears)), (9, false));
        }),
        // "Reach, first strike. Trick Arrows — Whenever Hawkeye becomes tapped, you may pay
        // {1} up to three times. When you do, choose up to that many — • Net — Target
        // creature can't block this turn. • Explosive — Hawkeye deals 2 damage to target
        // player. • Boomerang — Discard a card, then draw a card."
        ("Hawkeye, Master Marksman", |t, n| {
            cr!("603.12", "603.12a", "700.2d", "509.1b", "115.1");
            // Taps Hawkeye with four mana available, pays `k` times and chooses `ms`.
            let run = |t: &mut TestGame, k: usize, ms: &[usize]| {
                t.lands(P0, "Wastes", 4);
                let free = untapped(t, P0, "Wastes");
                // Three times at most, though {1} could be paid once more.
                for _ in 0..if k == 3 { 4 } else { k } {
                    t.answer_yes(P0, true);
                }
                if k < 3 {
                    t.answer_yes(P0, false);
                }
                if k > 0 {
                    modes(t, ms);
                }
                let h = t.named_on_battlefield(n)[0];
                t.g.objects[h.0 as usize].tapped = false;
                t.g.tap(h);
                t.settle();
                assert_eq!(t.stack_len(), 1);
                t.resolve_all();
                t.clear_answers();
                let used = free - untapped(t, P0, "Wastes");
                assert_eq!(used, k, "{{1}} paid {k} times");
            };
            t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Stone");
            let w2 = t.battlefield(P1, "Wall of Stone");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            t.g.tap(bears);
            t.settle();
            assert_eq!(t.stack_len(), 0, "another creature becomes tapped");
            t.g.objects[bears.0 as usize].tapped = false;
            run(t, 0, &[]);
            assert_eq!((yes_asked(t, P0), modes_asked(t)), (1, 0), "declined");
            // Paid once: up to one mode.
            t.answer_targets(P0, &[pl(P1)]);
            run(t, 1, &[1]);
            assert_eq!(last_modes(t), (vec![0, 1, 2], 0, 1));
            assert_eq!(target_choices(t, P0).pop().unwrap(), [pl(P0), pl(P1)]);
            assert_eq!(lives(t), [20, 18]);
            // Paid three times: all three modes, in order.
            let pitch = t.hand(P0, "Memnite");
            t.hand(P0, "Island");
            t.hand(P1, "Island");
            let next = t.library_top(P0, "Forest");
            t.answer_choose(P0, &[obj(pitch)]);
            t.answer_targets(P0, &[obj(w)]);
            t.answer_targets(P0, &[pl(P1)]);
            run(t, 3, &[0, 1, 2]);
            assert_eq!(
                (last_modes(t).2, modes_asked(t)),
                (3, 2),
                "once for all three"
            );
            let c = &target_choices(t, P0)[1];
            assert!(c.contains(&obj(w)) && c.contains(&obj(bears)));
            assert!(!c.contains(&obj(ring)) && !c.contains(&pl(P1)));
            assert_eq!(bounds(t), [(1, 1); 3], "one target each");
            assert_eq!(lives(t), [20, 16]);
            assert_eq!(t.zone(pitch), Zone::Graveyard(P0));
            assert_eq!(hand_names(t, P0), ["Forest", "Island"], "one card");
            assert_eq!(t.zone(next), Zone::Hand(P0), "discard, then draw");
            only_you(t, 1);
            assert!(!blocks(t, bears, w), "it can't block this turn");
            let able = t.asked().into_iter().rev().find_map(|(_, d)| match d {
                Decision::DeclareBlockers { options } => Some(options),
                _ => None,
            });
            let able: Vec<ObjectId> = able.unwrap().into_iter().map(|o| o.0).collect();
            assert_eq!(able, [w2], "only the target can't");
            assert_eq!(t.life(P1), 14);
            my_next_main(t);
            assert!(blocks(t, bears, w), "it can again");
            // Attacking taps him; paid twice with no mode chosen: nothing happens.
            my_next_main(t);
            let h = t.named_on_battlefield(n)[0];
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            t.answer_yes(P0, false);
            modes(t, &[]);
            assert_eq!(attack_to(t, &[(h, pl(P1))], &[], ATTACKS), 1);
            t.resolve_all();
            assert_eq!(last_modes(t).2, 2, "up to that many");
            assert_eq!((t.life(P1), hand_names(t, P0).len()), (14, 2 + 2));
        }),
    ]);
}

#[test]
fn deals_combat_damage_to_a_creature() {
    cr!("510.2", "510.3a", "603.2", "120.3e");
    // The only event is combat damage dealt by it to a creature.
    fn only(n: &str) {
        for (what, combat, k) in [
            ("creature", true, 1),
            ("creature", false, 0),
            ("player", true, 0),
            ("planeswalker", true, 0),
            ("another's", true, 0),
        ] {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P1, "Wall of Stone");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let to = match what {
                "player" => pl(P1),
                "planeswalker" => obj(pw),
                _ => obj(w),
            };
            let src = if what == "another's" { g } else { c };
            assert_eq!(fires(&mut t, src, to, 1, combat), k, "{what}, {combat}");
        }
    }
    cases(&[
        // "Whenever this creature deals combat damage to a creature, that creature's
        // controller loses that much life."
        ("Flayed Nim", |t, n| {
            cr!("119.3");
            only(n);
            *t = TestGame::new(3);
            let c = with_p1p1(t, P0, n, 1);
            let w = t.battlefield(P1, "Wall of Stone");
            combat(t, &[(c, pl(P1))], &[(w, c)]);
            assert_eq!(damage(t, w), 3);
            assert_eq!(lives(t), [20, 17, 20], "3 damage: P1 loses 3 life");
            // As a blocker; the creature died: its last controller.
            t.g.objects[c.0 as usize].tapped = false;
            jump(t, P2);
            let a = t.battlefield(P2, "Grizzly Bears");
            combat(t, &[(a, pl(P0))], &[(c, a)]);
            assert!(!t.on_battlefield(a));
            assert_eq!(lives(t), [20, 17, 17]);
        }),
        // "Whenever this creature deals combat damage to a creature, you gain 2 life unless
        // that creature's controller pays {2}."
        ("Soul Charmer", |_, n| {
            cr!("118.12a");
            only(n);
            for (lands, pays, life) in [(2, true, 20), (2, false, 22), (1, true, 22)] {
                let mut t = TestGame::new(3);
                let c = t.battlefield(P0, n);
                let w = t.battlefield(P2, "Wall of Stone");
                let ls = t.lands(P2, "Wastes", lands);
                t.lands(P0, "Wastes", 2);
                t.lands(P1, "Wastes", 2);
                t.answer_yes(P1, true);
                t.answer_yes(P2, pays);
                combat(&mut t, &[(c, pl(P2))], &[(w, c)]);
                assert_eq!(lives(&t), [life, 20, 20], "{lands} lands, pays: {pays}");
                assert_eq!(yes_asked(&t, P2), (lands == 2) as usize, "P2 decides");
                let used = ls.iter().filter(|l| tapped(&t, **l)).count();
                assert_eq!(used, if life == 20 { 2 } else { 0 });
            }
        }),
    ]);
}

#[test]
fn deals_damage_to_an_opponent_or_to_anything() {
    cr!("603.2", "120.3", "510.3a");
    cases(&[
        // "Flying. Whenever this creature deals combat damage to an opponent, target player
        // mills four cards."
        ("Mindscour Dragon", |t, n| {
            cr!("701.17a", "115.1");
            only_combat_damage(OPPONENT, &|| {
                let mut t = TestGame::new(3);
                let c = t.battlefield(P0, n);
                (t, c)
            });
            let c = t.battlefield(P0, n);
            t.answer_targets(P0, &[pl(P0)]);
            assert_eq!(connect(t, &[c]), 1);
            assert_eq!(target_choices(t, P0)[0], [pl(P0), pl(P1)]);
            assert_eq!(target_bounds(t), (1, 1));
            t.resolve_all();
            assert_eq!((gy(t, P0).len(), gy(t, P1).len()), (4, 0));
            my_next_main(t);
            t.answer_targets(P0, &[pl(P1)]);
            swing(t, &[c]);
            assert_eq!((gy(t, P0).len(), gy(t, P1).len()), (4, 4));
        }),
        // "Whenever this creature deals combat damage to defending player, it deals damage
        // equal to its power to each blocking creature."
        ("Electryte", |t, n| {
            cr!("608.2h");
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let elf = t.battlefield(P0, "Llanowar Elves");
            let w = t.battlefield(P1, "Wall of Stone");
            let w2 = t.battlefield(P1, "Wall of Stone");
            let idle = t.battlefield(P1, "Wall of Stone");
            let k = connect_with(
                t,
                &[(c, pl(P1)), (bears, pl(P1)), (elf, pl(P1))],
                &[(w, bears), (w2, elf)],
            );
            assert_eq!(k, 1);
            // Its power as the ability resolves.
            t.g.add_counters(obj(c), "+1/+1", 2, None);
            t.resolve_all();
            assert_eq!(t.life(P1), 17);
            assert_eq!(
                [w, w2, idle, c, bears, elf].map(|x| damage(t, x)),
                [2 + 5, 1 + 5, 0, 0, 0, 0]
            );
            // Blocked: no damage to the defending player.
            my_next_main(t);
            let k = connect_with(t, &[(c, pl(P1)), (bears, pl(P1))], &[(w, c), (w2, bears)]);
            assert_eq!(k, 0);
            // Noncombat damage to the defending player, and another attacker's damage.
            my_next_main(t);
            attack_to(t, &[(c, pl(P1)), (bears, pl(P1))], &[(w, bears)], BLOCKS);
            assert_eq!(fires(t, c, pl(P1), 1, false), 0);
            assert_eq!(fires(t, elf, pl(P1), 1, true), 0);
            assert_eq!(fires(t, c, pl(P0), 1, true), 0, "not the defending player");
            let mut t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            attack_to(&mut t, &[(c, pl(P2))], &[], BLOCKS);
            assert_eq!(fires(&mut t, c, pl(P1), 1, true), 0, "the other opponent");
            assert_eq!(
                fires(&mut t, c, pl(P2), 1, true),
                1,
                "the player it attacks"
            );
        }),
        // "Prowess. {R/W}: first strike. Whenever Aisha deals combat damage, you may cast a
        // sorcery spell from your hand with mana value less than or equal to that damage
        // without paying its mana cost."
        ("Aisha of Sparks and Smoke", |t, n| {
            cr!("118.9", "601.3e", "702.108a");
            let hand = |t: &mut TestGame| {
                let four = t.hand(P0, "Concentrate");
                let no = [
                    t.hand(P0, "Tidings"),
                    t.hand(P0, "Lightning Bolt"),
                    t.hand(P0, "Memnite"),
                ];
                let gy = t.graveyard(P0, "Divination");
                (four, no, gy)
            };
            // Blocked by two creatures: 4 damage in all, one trigger.
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Stone");
            let w2 = t.battlefield(P1, "Wall of Stone");
            let (four, no, old) = hand(t);
            let less = t.hand(P0, "Divination");
            let theirs = t.hand(P1, "Divination");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![3, 1]));
            let k = connect_with(t, &[(c, pl(P1))], &[(w, c), (w2, c)]);
            assert_eq!((damage(t, w), damage(t, w2)), (3, 1));
            assert_eq!(k, 1);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(four)]);
            t.resolve();
            t.settle();
            // Not the Tidings (mana value 5), an instant, a creature, or the graveyard's.
            offered_choice(
                t,
                &[obj(four), obj(less)],
                &[no[0], no[1], no[2], old, theirs].map(obj),
            );
            assert_eq!((yes_asked(t, P0), choice_max(t, P0)), (1, 1), "a spell");
            assert_eq!(t.g.obj(t.g.stack[0]).chars.name.as_str(), "Concentrate");
            assert_eq!(t.stack_len(), 2, "and prowess: it was cast");
            t.resolve_all();
            assert_eq!(t.pt(c), (5, 3));
            assert_eq!(t.zone(four), Zone::Graveyard(P0));
            assert_eq!(t.hand_size(P0), 4 + 3, "Concentrate drew three cards");
            assert!(no.iter().all(|x| t.zone(*x) == Zone::Hand(P0)));
            assert_eq!(t.zone(old), Zone::Graveyard(P0), "from your hand");
            // 3 damage isn't enough for it; nothing else fits, so nothing is cast. Then
            // combat damage to a player, declined; noncombat damage doesn't count.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let (four, ..) = hand(&mut t);
            assert_eq!(fires(&mut t, c, pl(P1), 4, false), 0, "noncombat");
            let g = t.battlefield(P0, "Hill Giant");
            assert_eq!(fires(&mut t, g, pl(P1), 4, true), 0, "another creature's");
            assert_eq!(fires(&mut t, c, pl(P1), 3, true), 1);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(four)]);
            t.resolve_all();
            t.clear_answers();
            assert_eq!(t.zone(four), Zone::Hand(P0), "mana value 4 > 3");
            assert_eq!((t.hand_size(P0), t.stack_len()), (4, 0), "nothing was cast");
            assert_eq!(connect(&mut t, &[c]), 1);
            let q = yes_asked(&t, P0);
            t.answer_yes(P0, false);
            t.answer_choose(P0, &[]);
            t.resolve_all();
            t.clear_answers();
            assert_eq!(yes_asked(&t, P0), q + 1);
            assert_eq!(t.zone(four), Zone::Hand(P0), "declined");
            assert_eq!(t.life(P1), 20 - 4 - 4 - 3 - 4);
        }),
        // "{T}: This creature deals 1 damage to target creature with flying. Whenever this
        // creature deals damage to a creature, tap that creature and it doesn't untap during
        // its controller's next untap step."
        ("Matsu-Tribe Sniper", |t, n| {
            cr!("502.3", "701.26a", "611.2a");
            let c = t.battlefield(P0, n);
            let f = t.battlefield(P1, "Air Elemental");
            let other = t.battlefield(P1, "Air Elemental");
            act(t, P0, c, "1 damage", &[obj(f)]).expect("{T}");
            t.resolve();
            t.settle();
            assert_eq!((damage(t, f), tapped(t, f), t.stack_len()), (1, false, 1));
            t.resolve_all();
            assert!(tapped(t, f) && !tapped(t, other), "that creature");
            t.g.tap(other);
            at(t, P1, Step::Upkeep);
            assert!(tapped(t, f) && !tapped(t, other), "its next untap step");
            at(t, P0, Step::Upkeep);
            at(t, P1, Step::Upkeep);
            assert!(!tapped(t, f), "only the next one");
            // Combat damage too; not damage to a player or a planeswalker, or another
            // creature's damage.
            assert_eq!(fires(t, c, pl(P1), 1, true), 0);
            let pw = t.battlefield(P1, "Ajani Goldmane");
            assert_eq!(fires(t, c, obj(pw), 1, true), 0);
            assert_eq!(fires(t, other, obj(f), 1, false), 0);
            my_next_main(t);
            let w = t.battlefield(P1, "Wall of Stone");
            combat(t, &[(c, pl(P1))], &[(w, c)]);
            assert!(tapped(t, w));
        }),
        // "Trample. Whenever this creature deals damage to an opponent, you draw a card and
        // that opponent discards a card."
        ("Fungal Shambler", |t, n| {
            cr!("701.9b", "121.1");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Stone");
            let g = t.battlefield(P0, "Hill Giant");
            t.hand(P2, "Memnite");
            let pitch = t.hand(P2, "Forest");
            t.hand(P1, "Forest");
            assert_eq!(fires(t, c, pl(P0), 1, false), 0, "you aren't an opponent");
            assert_eq!(fires(t, c, obj(w), 1, true), 0, "a creature");
            assert_eq!(fires(t, g, pl(P2), 1, true), 0, "another creature's damage");
            t.answer_choose(P2, &[obj(pitch)]);
            combat(t, &[(c, pl(P2))], &[]);
            assert_eq!(offered_names(t, P2), ["Forest", "Memnite"], "they choose");
            let sizes = |t: &TestGame| [P0, P1, P2].map(|p| t.hand_size(p));
            assert_eq!(sizes(t), [1, 1, 1], "that opponent");
            assert_eq!(t.zone(pitch), Zone::Graveyard(P2));
            assert_eq!(fires(t, c, pl(P1), 1, false), 1, "noncombat damage too");
            t.resolve_all();
            assert_eq!(sizes(t), [2, 0, 1]);
        }),
        // "Whenever this creature deals damage to an opponent, you may draw a card. If you
        // do, discard a card. {1}{U}: +2/-2 until end of turn."
        ("Surge Mare", |t, n| {
            cr!("603.5", "118.12");
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Stone");
            let g = t.battlefield(P0, "Hill Giant");
            assert_eq!(fires(t, c, pl(P0), 1, false), 0, "you aren't an opponent");
            assert_eq!(fires(t, c, obj(w), 1, true), 0, "a creature");
            assert_eq!(fires(t, g, pl(P1), 1, true), 0, "another creature's damage");
            t.lands(P0, "Island", 2);
            act(t, P0, c, "+2/-2", &[]).expect("{1}{U}");
            t.resolve_all();
            let old = t.hand(P0, "Memnite");
            t.hand(P1, "Island");
            t.library_top(P0, "Forest");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(old)]);
            swing(t, &[c]);
            only_you(t, 1);
            assert_eq!(t.life(P1), 17);
            assert_eq!(offered_names(t, P0), ["Forest", "Memnite"], "drawn first");
            assert_eq!(hand_names(t, P0), ["Forest"]);
            assert_eq!(t.zone(old), Zone::Graveyard(P0));
            // Noncombat damage too: declined.
            assert_eq!(fires(t, c, pl(P1), 1, false), 1);
            t.answer_yes(P0, false);
            t.resolve_all();
            assert_eq!(yes_asked(t, P0), 2);
            assert_eq!((hand_names(t, P0).len(), gy(t, P0).len()), (1, 1));
            let mut t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            assert_eq!(fires(&mut t, c, pl(P2), 1, false), 1, "any opponent");
        }),
    ]);
}

#[test]
fn enters_or_attacks_and_is_dealt_damage() {
    cr!("603.2", "603.6a", "508.3a", "120.3");
    cases(&[
        // "Whenever this creature enters or attacks, if you have no cards in hand, this
        // creature deals 2 damage to any target."
        ("Bloodhall Priest", |t, n| {
            cr!("603.4");
            ruling!(
                "Bloodhall Priest",
                "If you have a card in hand at the moment the trigger condition occurs, Bloodhall Priest’s ability won’t trigger"
            );
            let b = board(t);
            t.hand(P1, "Memnite");
            t.answer_targets(P0, &[obj(b.theirs)]);
            let c = t.enter(P0, n);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            b.any_target(t);
            t.resolve_all();
            assert_eq!(damage(t, b.theirs), 2);
            assert_eq!(noncombat_by(t, c, obj(b.theirs)), 2);
            // Attacking.
            let c = t.g.current(c);
            t.g.objects[c.0 as usize].summoning_sick = false;
            t.answer_targets(P0, &[pl(P1)]);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[], ATTACKS), 1);
            // A card in hand as it resolves.
            ruling!(
                "Bloodhall Priest",
                "If you have a card in hand as the ability resolves, it has no effect."
            );
            let m = t.hand(P0, "Memnite");
            t.resolve_all();
            assert_eq!(t.life(P1), 20);
            exile_it(t, m);
            at(t, P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 16);
            my_next_main(t);
            for h in hand_ids(t, P0) {
                exile_it(t, h);
            }
            t.answer_targets(P0, &[pl(P1)]);
            swing(t, &[c]);
            assert_eq!(t.life(P1), 16 - 2 - 4, "attacking, with no cards in hand");
            // Another creature enters, and attacks, with no cards in hand.
            my_next_main(t);
            for h in hand_ids(t, P0) {
                exile_it(t, h);
            }
            another_enters(t);
            let o = t.battlefield(P0, "Hill Giant");
            assert_eq!(attack_to(t, &[(o, pl(P1))], &[], ATTACKS), 0);
            // A card in hand as it enters or attacks: no trigger.
            my_next_main(t);
            assert!(t.hand_size(P0) > 0);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[], ATTACKS), 0);
            t.enter(P0, n);
            t.settle();
            assert_eq!(t.stack_len(), 0);
        }),
        // "Flying. Whenever Skysovereign enters or attacks, it deals 3 damage to target
        // creature or planeswalker an opponent controls. Crew 3."
        ("Skysovereign, Consul Flagship", |t, n| {
            cr!("702.122a");
            *t = TestGame::new(3);
            let b = board(t);
            let p2s = t.battlefield(P2, "Ancient Brontodon");
            let my_walker = t.battlefield(P0, "Sarkhan Vol");
            t.answer_targets(P0, &[obj(b.walker)]);
            let c = t.enter(P0, n);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            let no = [
                obj(b.mine),
                obj(my_walker),
                obj(b.ring),
                obj(b.forest),
                pl(P1),
            ];
            offers(t, &[obj(b.walker), obj(b.theirs), obj(p2s)], &no);
            t.resolve_all();
            assert_eq!(t.counters(b.walker, "loyalty"), 1, "4 - 3");
            let c = t.g.current(c);
            t.g.objects[c.0 as usize].summoning_sick = false;
            ruling!(
                "Skysovereign, Consul Flagship",
                "Any untapped creature you control can be tapped to pay a crew cost, even one that just came under your control."
            );
            let g = t.battlefield_sick(P0, "Hill Giant");
            crew(t, c, &[g]);
            t.answer_targets(P0, &[obj(p2s)]);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[], ATTACKS), 1);
            t.resolve_all();
            assert_eq!((damage(t, p2s), damage(t, b.theirs)), (3, 0));
            another_enters(t);
            another_attacks(t);
        }),
        // "Enrage — Whenever this creature is dealt damage, it deals 5 damage to target
        // creature an opponent controls."
        ("Needletooth Raptor", |t, n| {
            cr!("603.10", "608.2h");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let p2s = t.battlefield(P2, "Ancient Brontodon");
            assert_eq!(fires(t, c, obj(b.mine), 1, false), 0, "it deals damage");
            assert_eq!(
                fires(t, b.mine, obj(b.theirs), 1, false),
                0,
                "another creature"
            );
            t.answer_targets(P0, &[obj(p2s)]);
            assert_eq!(fires(t, b.mine, obj(c), 1, false), 1);
            offers(
                t,
                &[obj(b.theirs), obj(p2s)],
                &[obj(b.mine), obj(c), obj(b.walker), pl(P1)],
            );
            t.resolve_all();
            assert_eq!(damage(t, p2s), 5);
            // Several sources at the same time, lethal damage.
            ruling!(
                "Needletooth Raptor",
                "the enrage ability triggers only once"
            );
            ruling!(
                "Needletooth Raptor",
                "If lethal damage is dealt to a creature with an enrage ability, that ability triggers."
            );
            t.answer_targets(P0, &[obj(b.theirs)]);
            let already = damage(t, b.theirs);
            combat(t, &[(c, pl(P1))], &[]);
            assert_eq!(aims(t, P0), 1, "not dealt damage");
            my_next_main(t);
            t.clear_answers();
            t.answer_targets(P0, &[obj(b.theirs)]);
            let e = t.battlefield(P1, "Grizzly Bears");
            let e2 = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(connect_with(t, &[(c, pl(P1))], &[(e, c), (e2, c)]), 1);
            assert!(!t.on_battlefield(c));
            t.resolve_all();
            assert_eq!((already, damage(t, b.theirs)), (1, 5));
        }),
        // "Whenever this creature is dealt damage, it deals that much damage to each player."
        ("Coalhauler Swine", |t, n| {
            cr!("120.3a");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P1, "Hill Giant");
            let e = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(fires(t, a, obj(c), 3, false), 1);
            t.resolve_all();
            assert_eq!(lives(t), [17, 17, 17], "each player");
            assert_eq!(noncombat_by(t, c, pl(P0)), 3, "dealt by the Swine");
            assert_eq!(fires(t, c, obj(a), 1, false), 0, "it deals damage");
            my_next_main(t);
            // Dealt damage by two creatures at once: all of it, once.
            let k = connect_with(t, &[(c, pl(P1))], &[(a, c), (e, c)]);
            assert_eq!(k, 1);
            assert!(!t.on_battlefield(c), "lethal damage");
            t.resolve_all();
            assert_eq!(lives(t), [12, 12, 12], "3 + 2");
        }),
    ]);
}

#[test]
fn prevents_damage_or_goads() {
    cr!("615.1a", "611.2a", "603.2");
    cases(&[
        // "Constellation — Whenever this creature or another enchantment you control enters,
        // prevent all damage that would be dealt to target creature this turn."
        ("Harvestguard Alseids", |t, n| {
            cr!("603.6a", "615.6", "115.1");
            ruling!(
                "Harvestguard Alseids",
                "Enchantments with other card types, such as enchantment creatures, will also cause constellation abilities to trigger."
            );
            let mine = t.battlefield(P0, "Ancient Brontodon");
            let theirs = t.battlefield(P1, "Ancient Brontodon");
            let ring = t.battlefield(P1, "Sol Ring");
            let src = t.battlefield(P1, "Prodigal Sorcerer");
            t.answer_targets(P0, &[obj(theirs)]);
            let c = t.enter(P0, n);
            t.settle();
            assert_eq!(t.stack_len(), 1, "itself");
            offers(t, &[obj(mine), obj(theirs), obj(c)], &[obj(ring), pl(P0)]);
            t.resolve_all();
            for (to, combat, n) in [(theirs, false, 0), (theirs, true, 0), (mine, false, 2)] {
                assert_eq!(fires(t, src, obj(to), 2, combat), 0);
                assert_eq!(damage(t, to), n, "all damage to the target");
            }
            t.g.deal_damage(theirs, pl(P1), 1, false);
            assert_eq!(t.life(P1), 19, "damage dealt by it isn't prevented");
            // Other enchantments: yours, with another card type or not; not an opponent's.
            t.enter(P0, "Glorious Anthem");
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            t.enter(P0, "Nyx-Fleece Ram");
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            t.enter(P1, "Glorious Anthem");
            t.enter(P0, "Grizzly Bears");
            t.settle();
            assert_eq!(t.stack_len(), 0, "an opponent's; not an enchantment");
            next_turn(t);
            t.g.deal_damage(src, obj(theirs), 2, false);
            assert_eq!(damage(t, theirs), 2, "only that turn");
        }),
        // "Menace. Equipped creature gets +2/+2 and has menace. Whenever this creature or
        // equipped creature deals combat damage to a player, goad each creature that player
        // controls. Reconfigure {4}."
        ("Komainu Battle Armor", |t, n| {
            cr!("701.15a", "701.15b", "702.151a");
            plain_trigger(n);
            only_combat_damage(PLAYER, &|| {
                let mut t = TestGame::new(2);
                let e = t.battlefield(P0, n);
                let c = t.battlefield(P0, "Grizzly Bears");
                attach(&mut t, e, c);
                (t, c)
            });
            *t = TestGame::new(3);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Grizzly Bears");
            let theirs = [
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P1, "Craw Wurm"),
            ];
            let p2s = t.battlefield(P2, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            let goaded = |t: &TestGame, x: ObjectId| t.obj_now(x).goaded_by.clone();
            // The Armor itself.
            swing(t, &[e]);
            assert_eq!(t.life(P1), 18);
            for x in theirs {
                assert_eq!(goaded(t, x), [P0]);
            }
            for x in [p2s, c, e, ring] {
                assert!(goaded(t, x).is_empty(), "only creatures P1 controls");
            }
            // P1's creatures must attack, and not P0: no attack is declared.
            t.advance_to(P1, Step::EndOfCombat);
            t.resolve_all();
            assert_eq!(lives(t), [20, 18, 11], "3 and 6 damage to P2");
            at(t, P0, Step::PrecombatMain);
            assert!(goaded(t, theirs[0]).is_empty(), "until your next turn");
            // The equipped creature.
            t.lands(P0, "Wastes", 4);
            act(t, P0, e, "reconfigure", &[obj(c)]).expect("reconfigure {4}");
            t.resolve_all();
            assert_eq!(t.pt(c), (4, 4));
            assert!(kw(t, c, K::Menace) && !t.obj_now(e).chars.is_creature());
            combat(t, &[(c, pl(P2))], &[]);
            assert_eq!(lives(t), [20, 18, 7]);
            assert_eq!(goaded(t, p2s), [P0]);
            assert!(goaded(t, theirs[0]).is_empty(), "that player's");
        }),
        // "You may exert this creature as it attacks. When you do, prevent all combat damage
        // that would be dealt to it this turn."
        ("Oketra's Avenger", |t, n| {
            cr!("701.43a", "701.43d", "508.1g", "603.12");
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let g2 = t.battlefield(P1, "Hill Giant");
            t.answer_yes(P0, true);
            let v = [(c, pl(P1)), (bears, pl(P1))];
            ruling!(
                "Oketra's Avenger",
                "Any abilities that trigger on exerting an attacking creature will resolve before blockers are declared."
            );
            assert_eq!(attack_to(t, &v, &[], ATTACKS), 1);
            t.resolve_all();
            block(t, P1, &[(g, c), (g2, bears)]);
            at(t, P0, Step::EndOfCombat);
            assert!(t.on_battlefield(c) && damage(t, c) == 0, "prevented");
            assert!(!t.on_battlefield(g), "it dealt its damage");
            assert!(!t.on_battlefield(bears), "only damage to it");
            // Exerted: it doesn't untap during your next untap step, but the one after.
            my_next_main(t);
            assert!(tapped(t, c));
            my_next_main(t);
            assert!(!tapped(t, c));
            // Not exerted: no trigger, and the prevention doesn't last.
            t.answer_yes(P0, false);
            assert_eq!(attack_to(t, &[(c, pl(P1))], &[], ATTACKS), 0);
            assert_eq!(yes_asked(t, P0), 2);
            block(t, P1, &[(g2, c)]);
            at(t, P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 20, "it was blocked");
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            // Noncombat damage isn't prevented.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            t.answer_yes(P0, true);
            swing(&mut t, &[c]);
            cast_resolve(&mut t, P1, "Lightning Bolt", &[obj(c)]);
            assert!(!t.on_battlefield(c));
        }),
    ]);
}
