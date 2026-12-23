//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when creatures
//! attack in numbers, when a player attacks, while a Mount is saddled, for an equipped
//! creature, and when a creature blocks, becomes blocked or isn't blocked; and abilities that
//! trigger when a creature attacks and grant keywords to every creature of a kind. Each case
//! gives every qualifier a near miss, checks exactly which creatures are affected, shows what
//! the keyword (or the change of control) does in combat, and that it's gone the next turn.

use super::vg4k_common::*;

/// "Battalion — Whenever this creature and at least two other creatures attack, this creature
/// gains [k] until end of turn", in a three-player game: neither it with one other creature
/// nor three others trigger it; it, a creature attacking another player and one attacking a
/// planeswalker do, and it doesn't matter that one is gone when the ability resolves.
/// Returns the creature (which has the keyword) and P1's Hill Giant and Suntail Hawk, in the
/// declare attackers step.
fn battalion(t: &mut TestGame, n: &str, pt: (i32, i32), k: K) -> [ObjectId; 3] {
    *t = TestGame::new(3);
    set_life(t, P1, 50);
    let c = t.battlefield(P0, n);
    let b = board(t);
    let ox = t.battlefield(P0, "Pillarfield Ox");
    let hawk = t.battlefield(P1, "Suntail Hawk");
    let walker = t.battlefield(P1, "Ajani Goldmane");
    attack_n(t, &[c, b.mine], 0);
    my_next(t);
    let other = t.battlefield(P0, "Hill Giant");
    attack_n(t, &[other, b.mine, ox], 0);
    my_next(t);
    attack_as(t, &[(c, pl(P1)), (b.mine, pl(P2)), (ox, obj(walker))], 1);
    is(t, c, pt, &[]);
    vanish(t, b.mine);
    t.resolve_all();
    is(t, c, pt, &[k]);
    is(t, ox, (2, 4), &[]);
    is(t, other, (3, 3), &[]);
    [c, b.theirs, hawk]
}

#[test]
fn it_attacks_with_at_least_two_others() {
    cr!("207.2c", "508.1m", "508.3a", "611.2a", "514.2");
    cases(&[
        // "Battalion — Whenever this creature and at least two other creatures attack, this
        // creature gains double strike until end of turn."
        ("Ordruun Veteran", |t, n| {
            cr!("702.4b");
            ruling!("Ordruun Veteran", "it doesn't matter how many creatures are still attacking when that ability resolves.");
            ruling!("Ordruun Veteran", "The three attacking creatures don't have to be attacking the same player, planeswalker, or battle.");
            let [c, _, _] = battalion(t, n, (3, 1), K::DoubleStrike);
            let life = t.life(P1);
            end_combat(t);
            assert_eq!(t.life(P1), life - 6);
            over(t, c, (3, 1), &[]);
        }),
        // "... gains first strike until end of turn."
        ("Wojek Halberdiers", |t, n| {
            cr!("702.7b");
            ruling!("Wojek Halberdiers", "it doesn't matter how many creatures are still attacking when that ability resolves.");
            ruling!("Wojek Halberdiers", "The three attacking creatures don't have to be attacking the same player, planeswalker, or battle.");
            let [c, giant, _] = battalion(t, n, (3, 2), K::FirstStrike);
            fight(t, &[(giant, c)]);
            assert!(!t.on_battlefield(giant));
            assert_eq!(damage(t, c), 0, "a 3/2 beats a 3/3");
            over(t, c, (3, 2), &[]);
        }),
        // "... gains flying until end of turn."
        ("Daring Skyjek", |t, n| {
            cr!("702.9b");
            ruling!("Daring Skyjek", "it doesn't matter how many creatures are still attacking when that ability resolves.");
            ruling!("Daring Skyjek", "The three attacking creatures don't have to be attacking the same player, planeswalker, or battle.");
            let [c, giant, hawk] = battalion(t, n, (3, 1), K::Flying);
            airborne(t, c, giant, hawk);
            over(t, c, (3, 1), &[]);
        }),
        // "... gains lifelink until end of turn."
        ("Boros Mastiff", |t, n| {
            cr!("702.15b");
            ruling!("Boros Mastiff", "it doesn't matter how many creatures are still attacking when that ability resolves.");
            ruling!("Boros Mastiff", "The three attacking creatures don't have to be attacking the same player, planeswalker, or battle.");
            let [c, _, _] = battalion(t, n, (2, 2), K::Lifelink);
            assert_eq!(t.life(P0), 20);
            end_combat(t);
            assert_eq!(t.life(P0), 22, "the Mastiff's 2, not the Ox's");
            over(t, c, (2, 2), &[]);
        }),
    ]);
}

#[test]
fn you_attack_or_an_equipped_or_saddled_creature_does() {
    cr!("508.1m", "611.2a", "514.2");
    cases(&[
        // "When this creature enters, you take the initiative. Whenever you attack, target
        // attacking Cleric, Rogue, Warrior, or Wizard gains protection from creatures until end
        // of turn. It explores."
        ("Seasoned Dungeoneer", |t, n| {
            cr!("508.3d", "603.3d", "701.44a", "702.16b", "702.16e", "702.16f");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let cleric = t.battlefield(P0, "Cabal Evangel");
            let rogue = t.battlefield(P0, "Bane Alley Blackguard");
            let wizard = t.battlefield(P0, "Fugitive Wizard");
            let home = t.battlefield(P0, "Goblin Piker");
            let warrior = t.battlefield(P1, "Goblin Piker");
            // One ability for all the attackers; the Bears aren't of those types.
            let f = t.library_top(P0, "Forest");
            aim(t, cleric);
            attack_n(t, &[c, b.mine, cleric, rogue, wizard], 1);
            only_targets(t, &[c, cleric, rogue, wizard]);
            t.resolve_all();
            assert_eq!(t.zone(f), Zone::Hand(P0), "a land: to the hand");
            is(t, cleric, (2, 2), &[]);
            assert_eq!(
                have(t, K::Protection, [c, b.mine, cleric, rogue, home]),
                [false, false, true, false, false]
            );
            assert!(
                !legal_block(t, &[(b.theirs, cleric)]) && !legal_block(t, &[(warrior, cleric)])
            );
            assert!(legal_block(t, &[(b.theirs, rogue)]));
            hits(t, b.theirs, obj(cleric), 1);
            assert_eq!(damage(t, cleric), 0, "from a creature: prevented");
            assert!(
                aimable(t, P1, "Shock", cleric, P0),
                "a spell isn't a creature"
            );
            end_combat(t);
            t.advance_to(P1, Step::Upkeep);
            assert!(!kw(t, cleric, K::Protection));
            // Another player's attack; an attack without any of the four types.
            next_main(t, P1);
            attack_n(t, &[warrior], 0);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            // It needn't attack itself. A nonland card: a counter, and to the graveyard.
            my_next(t);
            let x = t.library_top(P0, "Memnite");
            aim(t, wizard);
            attack_n(t, &[wizard, home, b.mine], 1);
            only_targets(t, &[wizard, home]);
            may(t, true);
            t.resolve_all();
            is(t, wizard, (2, 2), &[]);
            assert_eq!(t.zone(x), Zone::Graveyard(P0));
            assert!(kw(t, wizard, K::Protection));
            is(t, c, (3, 4), &[]);
        }),
        // "Whenever equipped creature attacks or blocks, it and Zombies you control gain
        // deathtouch until end of turn. Whenever equipped creature deals combat damage to a
        // player, create that many 2/2 black Zombie creature tokens."
        ("Wand of Orcus", |t, n| {
            cr!("301.5", "508.3a", "509.3a", "611.2c", "702.2b");
            let w = t.battlefield(P0, n);
            let b = board(t);
            let z = t.battlefield(P0, "Walking Corpse");
            let other = t.battlefield(P0, "Hill Giant");
            let p1z = t.battlefield(P1, "Scathe Zombies");
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let wurm = t.battlefield(P1, "Craw Wurm");
            attack_n(t, &[b.mine, z], 0);
            my_next(t);
            attach(t, w, b.mine);
            attack_n(t, &[z, other], 0);
            fight(t, &[(ox, other)]);
            my_next(t);
            attack_n(t, &[b.mine], 1);
            t.resolve_all();
            let late = t.battlefield(P0, "Walking Corpse");
            let all = [b.mine, z, other, p1z, late];
            assert_eq!(
                have(t, K::Deathtouch, all),
                [true, true, false, false, false]
            );
            fight(t, &[(wurm, b.mine)]);
            assert!(!t.on_battlefield(wurm), "2 damage to a 6/4");
            assert!(all_tokens(t, P0).is_empty());
            // Blocking: another creature, then the equipped one.
            attach(t, w, other);
            next_turn(t);
            assert_eq!(have(t, K::Deathtouch, [z, late]), [false, false]);
            let wurm = t.battlefield(P1, "Craw Wurm");
            next_main(t, P1);
            attack_n(t, &[wurm], 0);
            block_n(t, &[(late, wurm)], 0);
            end_combat(t);
            assert!(t.on_battlefield(wurm) && !t.on_battlefield(late));
            next_main(t, P1);
            attack_n(t, &[wurm], 0);
            block_n(t, &[(other, wurm)], 1);
            t.resolve_all();
            assert_eq!(have(t, K::Deathtouch, [other, z, p1z]), [true, true, false]);
            end_combat(t);
            assert!(!t.on_battlefield(wurm));
            t.advance_to(P0, Step::Upkeep);
            assert!(!kw(t, z, K::Deathtouch));
        }),
        // "Whenever this creature attacks while saddled, creatures you control gain trample
        // until end of turn. Saddle 1."
        ("Drover Grizzly", |t, n| {
            cr!("508.3a", "702.171a", "702.171b", "702.19b", "611.2c");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            ruling!(
                "Drover Grizzly",
                "Creatures with saddle can attack or block as normal even if they aren’t saddled."
            );
            attack_n(t, &[c], 0);
            my_next(t);
            saddle(t, c, &[ox]);
            // Another creature's attack.
            attack_n(t, &[b.mine], 0);
            my_next(t);
            ruling!("Drover Grizzly", "will trigger only if that creature was saddled when it was declared as an attacker.");
            saddle(t, c, &[ox]);
            attack_n(t, &[c, b.mine], 1);
            t.resolve_all();
            let late = t.battlefield(P0, "Savannah Lions");
            assert_eq!(
                have(t, K::Trample, [c, b.mine, ox, b.theirs, late, b.ring]),
                [true, true, true, false, false, false]
            );
            let m = t.battlefield(P1, "Memnite");
            assert_eq!(
                trampled(t, b.mine, m, 1),
                4 + 1,
                "the Grizzly's 4, 1 of the Bears' 2"
            );
            over(t, c, (4, 2), &[]);
            is(t, ox, (2, 4), &[]);
            my_next(t);
            ruling!(
                "Drover Grizzly",
                "It won’t stop being saddled until the turn ends or it leaves the battlefield."
            );
            attack_n(t, &[c], 0);
        }),
        // "Whenever this creature attacks while saddled, it gains indestructible until end of
        // turn. Untap all creatures you control. Saddle 4."
        ("Unswerving Sloth", |t, n| {
            cr!("508.3a", "702.171a", "702.171b", "702.12b", "701.26b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let wurm = t.battlefield(P0, "Craw Wurm");
            tap(t, b.mine);
            tap(t, b.theirs);
            tap(t, b.ring);
            attack_n(t, &[c], 0);
            ruling!(
                "Unswerving Sloth",
                "Creatures with saddle can attack or block as normal even if they aren’t saddled."
            );
            assert!(tapped(t, c));
            my_next(t);
            saddle(t, c, &[wurm]);
            attack_n(t, &[b.mine], 0);
            my_next(t);
            for x in [b.mine, b.theirs, b.ring] {
                tap(t, x);
            }
            ruling!("Unswerving Sloth", "will trigger only if that creature was saddled when it was declared as an attacker.");
            saddle(t, c, &[wurm]);
            attack_n(t, &[c], 1);
            assert!(tapped(t, c) && tapped(t, wurm));
            t.resolve_all();
            assert_eq!([c, wurm, b.mine].map(|x| tapped(t, x)), [false; 3]);
            assert_eq!([b.theirs, b.ring].map(|x| tapped(t, x)), [true; 2]);
            is(t, c, (5, 5), &[K::Indestructible]);
            is(t, wurm, (6, 4), &[]);
            assert!(t.g.is_attacking(c));
            cant_be_destroyed(t, c);
            over(t, c, (5, 5), &[]);
            t.g.destroy(c, None);
            assert!(!t.on_battlefield(c), "until end of turn");
        }),
    ]);
}

#[test]
fn it_blocks_becomes_blocked_or_isnt_blocked() {
    cr!("509.3a", "603.2");
    cases(&[
        // "Shadow. Whenever this creature attacks and isn't blocked, you may sacrifice it. If
        // you do, gain control of target creature. (This effect lasts indefinitely.)"
        ("Thalakos Deceiver", |t, n| {
            cr!("509.3g", "603.3d", "118.12", "613.1b", "611.2a", "702.28b");
            let b = board(t);
            let sh = t.battlefield(P1, "Soltari Foot Soldier");
            let c = t.battlefield(P0, n);
            attack_n(t, &[c, b.mine], 0);
            assert!(!legal_block(t, &[(b.theirs, c)]) && !legal_block(t, &[(sh, b.mine)]));
            // Blocked (the Bears aren't).
            block_n(t, &[(sh, c)], 0);
            vanish(t, c);
            let c = t.battlefield(P0, n);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            blocks_n(t, &[], 0);
            my_next(t);
            attack_n(t, &[c], 0);
            ruling!(
                "Thalakos Deceiver",
                "(2) no creatures are declared to block it."
            );
            aim(t, b.theirs);
            blocks_n(t, &[], 1);
            only_targets(t, &[c, b.mine, b.theirs, sh]);
            may(t, false);
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 1);
            assert!(t.on_battlefield(c));
            assert_eq!(whose(t, b.theirs), P1);
            // It has left the battlefield: there's nothing to sacrifice, so no choice.
            my_next(t);
            attack_n(t, &[c], 0);
            aim(t, b.theirs);
            blocks_n(t, &[], 1);
            vanish(t, c);
            may(t, true);
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 1);
            t.clear_answers();
            assert_eq!(whose(t, b.theirs), P1);
            let c = t.battlefield(P0, n);
            my_next(t);
            attack_n(t, &[c], 0);
            aim(t, b.theirs);
            blocks_n(t, &[], 1);
            may(t, true);
            t.resolve_all();
            assert!(t.in_graveyard(P0, n));
            assert_eq!(whose(t, b.theirs), P0);
            // It lasts: P0 attacks with it on their next turn.
            next_main(t, P1);
            assert_eq!(whose(t, b.theirs), P0);
            my_next(t);
            let life = t.life(P1);
            swing(t, P1, &[b.theirs]);
            assert_eq!(t.life(P1), life - 3);
        }),
        // "Whenever this creature attacks or blocks, flip a coin at end of combat. If you lose
        // the flip, an opponent gains control of this creature."
        ("Fickle Efreet", |t, n| {
            cr!("508.3a", "511.2", "603.7a", "705.2", "613.1b", "611.2a");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            attack_n(t, &[b.mine], 0);
            end_combat(t);
            // It attacks: P0 wins the flip.
            my_next(t);
            // (One coin, though a second one would be lost.)
            t.g.dice.loaded_coins.extend([true, false]);
            attacks(t, &[c], 1);
            t.advance_to(P0, Step::CombatDamage);
            stacked(t, 0, "not before the end of combat");
            assert_eq!(t.g.dice.loaded_coins.len(), 2);
            t.advance_to(P0, Step::EndOfCombat);
            stacked(t, 1, "the end of combat");
            t.resolve_all();
            assert_eq!(t.g.dice.loaded_coins.len(), 1);
            assert_eq!(coin_flippers(t), [P0]);
            assert_eq!(whose(t, c), P0);
            // Another combat of that turn.
            t.g.dice.loaded_coins.clear();
            jump(t, P0);
            attack_n(t, &[b.mine], 0);
            t.advance_to(P0, Step::EndOfCombat);
            stacked(t, 0, "it triggered already");
            // Another creature blocks.
            next_main(t, P1);
            untap(t, b.mine);
            attack_n(t, &[b.theirs], 0);
            block_n(t, &[(b.mine, b.theirs)], 0);
            // It blocks: P0 loses the flip.
            next_main(t, P1);
            untap(t, c);
            let m = t.battlefield(P1, "Memnite");
            attack_n(t, &[m], 0);
            block_n(t, &[(c, m)], 1);
            t.resolve_all();
            t.g.dice.loaded_coins.push_back(false);
            t.advance_to(P1, Step::EndOfCombat);
            stacked(t, 1, "the end of combat");
            t.answer_choose(P0, &[pl(P2)]);
            t.resolve_all();
            let o = last_offered(t);
            assert!(exactly(&o, &[pl(P1), pl(P2)]), "an opponent: {o:?}");
            assert_eq!(whose(t, c), P2);
            // It lasts, and it's P2's "opponent" now.
            next_main(t, P2);
            assert_eq!(whose(t, c), P2);
            t.g.dice.loaded_coins.push_back(false);
            attack_as(t, &[(c, pl(P1))], 1);
            t.resolve_all();
            t.answer_choose(P2, &[pl(P0)]);
            end_combat(t);
            assert_eq!(whose(t, c), P0);
        }),
        // "Vigilance. Whenever this creature blocks or becomes blocked by a white creature, this
        // creature gains first strike until end of turn."
        ("Ghost Hounds", |t, n| {
            cr!("509.3b", "509.3d", "702.7b", "611.2a", "514.2");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let m = t.battlefield(P1, "Memnite");
            let lion = t.battlefield(P1, "Savannah Lions");
            // Becomes blocked by another color; another creature is blocked by a white one.
            attack_n(t, &[c, b.mine], 0);
            block_n(t, &[(m, c), (lion, b.mine)], 0);
            vanish(t, lion);
            let lion = t.battlefield(P1, "Savannah Lions");
            my_next(t);
            assert!(
                !t.on_battlefield(c),
                "without first strike against the Memnite"
            );
            let c = t.battlefield(P0, n);
            attack_n(t, &[c], 0);
            block_n(t, &[(lion, c)], 1);
            is(t, c, (1, 1), &[K::Vigilance]);
            t.resolve_all();
            is(t, c, (1, 1), &[K::Vigilance, K::FirstStrike]);
            is(t, lion, (2, 1), &[]);
            end_combat(t);
            assert!(!t.on_battlefield(lion));
            assert_eq!(damage(t, c), 0, "a 1/1 beats a 2/1");
            over(t, c, (1, 1), &[K::Vigilance]);
            // It blocks a red creature, then a white one.
            next_main(t, P1);
            let guard = t.battlefield(P0, "Wall of Stone");
            attack_n(t, &[b.theirs], 0);
            block_n(t, &[(c, b.theirs), (guard, b.theirs)], 0);
            vanish(t, b.theirs);
            // Another creature blocks a white one.
            next_main(t, P1);
            let lion = t.battlefield(P1, "Savannah Lions");
            attack_n(t, &[lion], 0);
            block_n(t, &[(guard, lion)], 0);
            next_main(t, P1);
            attack_n(t, &[lion], 0);
            block_n(t, &[(c, lion)], 1);
            t.resolve_all();
            is(t, c, (1, 1), &[K::Vigilance, K::FirstStrike]);
            end_combat(t);
            assert!(t.on_battlefield(c) && !t.on_battlefield(lion));
        }),
        // "Whenever this creature blocks or becomes blocked, target opponent gains control of
        // it. (This removes this creature from combat.)"
        ("Goblin Cadets", |t, n| {
            cr!("509.3c", "603.3d", "506.4", "613.1b", "611.2a");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let ox2 = t.battlefield(P1, "Pillarfield Ox");
            // Not blocked.
            swing(t, P1, &[c]);
            assert_eq!((lives(t), whose(t, c)), (vec![20, 18, 20], P0));
            my_next(t);
            // Blocked by two creatures: once.
            attack_n(t, &[c], 0);
            t.answer_targets(P0, &[pl(P2)]);
            block_n(t, &[(ox, c), (ox2, c)], 1);
            assert!(exactly(&last_targets(t), &[pl(P1), pl(P2)]), "opponents");
            t.resolve_all();
            assert_eq!(whose(t, c), P2);
            assert!(!t.g.is_attacking(c), "removed from combat");
            end_combat(t);
            assert_eq!((damage(t, ox), damage(t, ox2)), (0, 0));
            assert!(t.on_battlefield(c));
            // It lasts; it blocks for P2, whose opponents are P0 and P1.
            next_main(t, P1);
            assert_eq!(whose(t, c), P2);
            untap(t, c);
            untap(t, ox);
            attack_as(t, &[(ox, pl(P2))], 0);
            t.answer_targets(P2, &[pl(P1)]);
            block_n(t, &[(c, ox)], 1);
            let o = target_choices(t, P2).pop().expect("P2's choice");
            assert!(exactly(&o, &[pl(P0), pl(P1)]));
            t.resolve_all();
            assert_eq!(whose(t, c), P1);
            end_combat(t);
            assert_eq!(damage(t, ox), 0);
            assert_eq!(t.life(P2), 20, "the Ox stays blocked");
        }),
        // "Whenever this creature blocks or becomes blocked, you may pay {1}{G}. If you do, this
        // creature gains first strike until end of turn. Otherwise, each creature blocking or
        // blocked by this creature gains first strike until end of turn."
        ("Spitting Slug", |t, n| {
            cr!("509.3c", "118.12", "608.2c", "702.7b", "611.2a", "514.2");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let ls = [t.battlefield(P0, "Forest"), t.battlefield(P0, "Wastes")];
            let lion = t.battlefield(P1, "Savannah Lions");
            let idle = t.battlefield(P1, "Memnite");
            // P1 could pay too.
            t.lands(P1, "Forest", 4);
            // Not blocked; another creature is.
            attack_n(t, &[c, b.mine], 0);
            block_n(t, &[(idle, b.mine)], 0);
            my_next(t);
            let all = |t: &TestGame| have(t, K::FirstStrike, [c, b.theirs, lion, b.mine]);
            let idle = t.battlefield(P1, "Memnite");
            // Declined: each of the two blockers.
            attack_n(t, &[c, b.mine], 0);
            block_n(t, &[(b.theirs, c), (idle, b.mine), (lion, c)], 1);
            may(t, false);
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 1);
            assert_eq!(all(t), [false, true, true, false]);
            assert!(!kw(t, idle, K::FirstStrike), "it blocks another creature");
            end_combat(t);
            assert!(!t.on_battlefield(c), "5 damage first");
            assert_eq!((damage(t, b.theirs), damage(t, lion)), (0, 0));
            over(t, b.theirs, (3, 3), &[]);
            is(t, lion, (2, 1), &[]);
            // Paid: only the Slug.
            my_next(t);
            let c = t.battlefield(P0, n);
            tap(t, b.ring);
            attack_n(t, &[c], 0);
            block_n(t, &[(lion, c)], 1);
            may(t, true);
            t.resolve_all();
            assert!(ls.iter().all(|l| tapped(t, *l)));
            assert_eq!(have(t, K::FirstStrike, [c, lion]), [true, false]);
            end_combat(t);
            assert!(!t.on_battlefield(lion));
            assert_eq!(damage(t, c), 0);
            over(t, c, (2, 4), &[]);
            // It blocks, and P0 can't pay: the creature blocked by it.
            next_main(t, P1);
            let lion = t.battlefield(P1, "Savannah Lions");
            attack_n(t, &[lion, b.theirs], 0);
            for l in t.g.battlefield.clone() {
                if t.obj(l).is(CardType::Land) {
                    tap(t, l);
                }
            }
            block_n(t, &[(c, lion)], 1);
            t.resolve_all();
            assert_eq!(
                have(t, K::FirstStrike, [c, lion, b.theirs]),
                [false, true, false]
            );
            t.clear_answers();
            // It blocks, and P0 pays.
            next_main(t, P1);
            ls.iter().for_each(|l| untap(t, *l));
            let lion = t.battlefield(P1, "Savannah Lions");
            attack_n(t, &[lion], 0);
            block_n(t, &[(c, lion)], 1);
            may(t, true);
            t.resolve_all();
            assert_eq!(have(t, K::FirstStrike, [c, lion]), [true, false]);
            assert_eq!(asked_yes(t, P1), 0);
        }),
    ]);
}

#[test]
fn it_attacks_and_attacking_creatures_gain_a_keyword() {
    cr!("508.3a", "611.2a", "611.2c", "514.2");
    cases(&[
        // "Whenever this creature attacks, attacking creatures gain trample until end of turn."
        ("Fangren Pathcutter", |t, n| {
            cr!("702.19b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            let m = t.battlefield(P1, "Memnite");
            attack_n(t, &[b.mine], 0);
            end_combat(t);
            my_next(t);
            attacks(t, &[c, b.mine], 1);
            is(t, c, (4, 6), &[K::Trample]);
            is(t, b.mine, (2, 2), &[K::Trample]);
            are(t, &[(home, (3, 3)), (b.theirs, (3, 3))]);
            assert_eq!(trampled(t, b.mine, m, 1), 5, "4 and 1 of 2");
            is(t, c, (4, 6), &[K::Trample]);
            is(t, b.mine, (2, 2), &[K::Trample]);
            over(t, c, (4, 6), &[]);
            is(t, b.mine, (2, 2), &[]);
        }),
        // "Flying. Whenever War Machine attacks, attacking modified creatures you control gain
        // double strike until end of turn. (Equipment, Auras you control, and counters are
        // modifications.)"
        ("War Machine, Avenging Arsenal", |t, n| {
            cr!("700.9", "702.4b");
            set_life(t, P1, 50);
            let c = t.battlefield(P0, n);
            let [equipped, counter, enchanted, cursed, plain, home] =
                ["Hill Giant"; 6].map(|x| t.battlefield(P0, x));
            let e = t.battlefield(P0, "Bonesplitter");
            attach(t, e, equipped);
            with_p1p1_on(t, counter, 1);
            with_p1p1_on(t, home, 1);
            let a = t.battlefield(P0, "Unholy Strength");
            attach(t, a, enchanted);
            let a = t.battlefield(P1, "Unholy Strength");
            attach(t, a, cursed);
            attack_n(t, &[equipped], 0);
            end_combat(t);
            assert_eq!(t.life(P1), 45);
            my_next(t);
            attacks(t, &[c, equipped, counter, enchanted, cursed, plain], 1);
            assert_eq!(
                have(t, K::DoubleStrike, [equipped, counter, enchanted]),
                [true; 3]
            );
            assert_eq!(
                have(t, K::DoubleStrike, [c, cursed, plain, home]),
                [false; 4]
            );
            end_combat(t);
            assert_eq!(t.life(P1), 45 - 2 * (5 + 4 + 5) - (3 + 5 + 3));
            // It keeps it when it's neither attacking nor modified any more.
            vanish(t, e);
            is(t, equipped, (3, 3), &[K::DoubleStrike]);
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(
                have(t, K::DoubleStrike, [equipped, counter, enchanted]),
                [false; 3]
            );
            // Itself, modified.
            my_next(t);
            with_p1p1_on(t, c, 1);
            attacks(t, &[c], 1);
            is(t, c, (4, 6), &[K::Flying, K::DoubleStrike]);
            assert!(!kw(t, equipped, K::DoubleStrike), "not attacking");
        }),
        // "Whenever Dáin attacks, each equipped attacking creature gains double strike until end
        // of turn."
        ("Dáin Ironfoot", |t, n| {
            cr!("301.5", "702.4b");
            let c = t.battlefield(P0, n);
            let [mine, theirs_eq, aura, home] = ["Grizzly Bears"; 4].map(|x| t.battlefield(P0, x));
            let axe = t.battlefield(P0, "Bonesplitter");
            attach(t, axe, mine);
            let s = t.battlefield(P1, "Leonin Scimitar");
            attach(t, s, theirs_eq);
            let a = t.battlefield(P0, "Holy Strength");
            attach(t, a, aura);
            let s = t.battlefield(P0, "Leonin Scimitar");
            attach(t, s, home);
            attack_n(t, &[mine], 0);
            end_combat(t);
            my_next(t);
            let life = t.life(P1);
            attacks(t, &[c, mine, theirs_eq, aura], 1);
            assert_eq!(have(t, K::DoubleStrike, [mine, theirs_eq]), [true; 2]);
            assert_eq!(have(t, K::DoubleStrike, [c, aura, home]), [false; 3]);
            set_life(t, P1, life + 20);
            end_combat(t);
            assert_eq!(t.life(P1), life + 20 - 2 * (4 + 3) - (1 + 3));
            over(t, mine, (4, 2), &[]);
            is(t, theirs_eq, (3, 3), &[]);
            my_next(t);
            attach(t, axe, c);
            attacks(t, &[c, mine], 1);
            is(t, c, (3, 4), &[K::DoubleStrike]);
            is(t, mine, (2, 2), &[]);
        }),
        // "Flying. Whenever you draw a card, put a +1/+1 counter on target creature. Whenever
        // Iron Man attacks, other attacking modified creatures gain flying until end of turn."
        ("Iron Man, Armored Avenger", |t, n| {
            cr!("700.9", "702.9b");
            set_life(t, P1, 50);
            let c = t.battlefield(P0, n);
            with_p1p1_on(t, c, 1);
            let [equipped, counter, enchanted, cursed, plain, home] =
                ["Hill Giant"; 6].map(|x| t.battlefield(P0, x));
            let e = t.battlefield(P0, "Bonesplitter");
            attach(t, e, equipped);
            with_p1p1_on(t, counter, 1);
            with_p1p1_on(t, home, 1);
            let a = t.battlefield(P0, "Unholy Strength");
            attach(t, a, enchanted);
            let a = t.battlefield(P1, "Unholy Strength");
            attach(t, a, cursed);
            let wall = t.battlefield(P1, "Wall of Stone");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            attacks(t, &[c, equipped, counter, enchanted, cursed, plain], 1);
            assert_eq!(
                have(t, K::Flying, [equipped, counter, enchanted]),
                [true; 3]
            );
            assert_eq!(have(t, K::Flying, [cursed, plain, home]), [false; 3]);
            assert_eq!(instances(t, c, K::Flying), 1, "others");
            for x in [equipped, counter, enchanted] {
                airborne(t, x, wall, hawk);
            }
            assert!(legal_block(t, &[(wall, cursed)]) && legal_block(t, &[(wall, plain)]));
            end_combat(t);
            assert_eq!(
                have(t, K::Flying, [equipped, counter, enchanted]),
                [true; 3],
                "not only while they attack"
            );
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(
                have(t, K::Flying, [equipped, counter, enchanted]),
                [false; 3]
            );
            // Another creature attacks.
            my_next(t);
            attack_n(t, &[equipped, counter], 0);
        }),
    ]);
}

#[test]
fn it_attacks_and_creatures_you_control_gain_a_keyword() {
    cr!("508.3a", "611.2a", "611.2c", "514.2");
    cases(&[
        // "Whenever this creature attacks, Warrior creatures you control gain menace until end
        // of turn."
        ("Blood-Chin Rager", |t, n| {
            cr!("702.111b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let w = t.battlefield(P0, "Goblin Piker");
            let p1w = t.battlefield(P1, "Goblin Piker");
            // (A Warrior, but not a creature.)
            let core = t.battlefield(P0, "Firdoch Core");
            attack_n(t, &[w], 0);
            my_next(t);
            attacks(t, &[c, b.mine], 1);
            let late = t.battlefield(P0, "Goblin Piker");
            is(t, c, (2, 2), &[K::Menace]);
            is(t, w, (2, 1), &[K::Menace]);
            are(t, &[(b.mine, (2, 2)), (p1w, (2, 1)), (late, (2, 1))]);
            assert!(!kw(t, core, K::Menace));
            menacing(t, c, b.theirs, p1w);
            assert!(legal_block(t, &[(b.theirs, b.mine)]));
            over(t, c, (2, 2), &[]);
            is(t, w, (2, 1), &[]);
        }),
        // "Whenever this creature attacks, creatures you control gain deathtouch until end of
        // turn."
        ("Company Commander", |t, n| {
            cr!("702.2b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            let wurm = t.battlefield(P1, "Craw Wurm");
            attack_n(t, &[b.mine], 0);
            my_next(t);
            attacks(t, &[c, b.mine], 1);
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(have(t, K::Deathtouch, [c, b.mine, home]), [true; 3]);
            assert_eq!(have(t, K::Deathtouch, [late, wurm, b.ring]), [false; 3]);
            fight(t, &[(wurm, b.mine)]);
            assert!(!t.on_battlefield(wurm), "2 damage to a 6/4");
            over(t, c, (2, 4), &[]);
            is(t, home, (3, 3), &[]);
        }),
        // "Haste. Whenever this creature attacks, creatures you control gain first strike and
        // deathtouch until end of turn."
        ("Ankle Shanker", |t, n| {
            cr!("702.7b", "702.2b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            let wurm = t.battlefield(P1, "Craw Wurm");
            attack_n(t, &[b.mine], 0);
            my_next(t);
            attacks(t, &[c, b.mine], 1);
            let late = t.battlefield(P0, "Hill Giant");
            is(t, c, (2, 2), &[K::Haste, K::FirstStrike, K::Deathtouch]);
            is(t, home, (3, 3), &[K::FirstStrike, K::Deathtouch]);
            are(t, &[(late, (3, 3)), (wurm, (6, 4))]);
            assert!(!kw(t, b.ring, K::FirstStrike) && !kw(t, b.ring, K::Deathtouch));
            fight(t, &[(wurm, b.mine)]);
            assert!(!t.on_battlefield(wurm));
            assert_eq!(damage(t, b.mine), 0, "it died before dealing damage");
            over(t, c, (2, 2), &[K::Haste]);
            is(t, b.mine, (2, 2), &[]);
        }),
        // "Undying. Whenever this creature attacks, creatures you control gain menace until end
        // of turn."
        ("Pyreheart Wolf", |t, n| {
            cr!("702.111b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            let m = t.battlefield(P1, "Memnite");
            attack_n(t, &[b.mine], 0);
            my_next(t);
            attacks(t, &[c, b.mine], 1);
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(have(t, K::Menace, [c, b.mine, home]), [true; 3]);
            assert_eq!(have(t, K::Menace, [late, b.theirs, b.ring]), [false; 3]);
            menacing(t, c, b.theirs, m);
            menacing(t, b.mine, b.theirs, m);
            over(t, c, (1, 1), &[]);
            is(t, home, (3, 3), &[]);
        }),
        // "Flying. Whenever Vulture attacks, other Villains you control gain flying until end of
        // turn."
        ("Vulture, Scheming Scavenger", |t, n| {
            cr!("702.9b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let v = t.battlefield(P0, "Doom's Servo-Guards");
            let home = t.battlefield(P0, "A.I.M. Synthoids");
            let p1v = t.battlefield(P1, "A.I.M. Synthoids");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            attack_n(t, &[v], 0);
            my_next(t);
            attacks(t, &[c, v, b.mine], 1);
            let late = t.battlefield(P0, "A.I.M. Synthoids");
            assert_eq!(have(t, K::Flying, [v, home]), [true; 2]);
            assert_eq!(have(t, K::Flying, [b.mine, p1v, late]), [false; 3]);
            assert_eq!(instances(t, c, K::Flying), 1, "others");
            airborne(t, v, b.theirs, hawk);
            assert!(legal_block(t, &[(b.theirs, b.mine)]));
            over(t, v, (2, 2), &[]);
            is(t, home, (1, 3), &[]);
        }),
        // "Double strike. Whenever this creature attacks, other creatures you control gain
        // double strike until end of turn."
        ("Goring Ceratops", |t, n| {
            cr!("702.4b");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let home = t.battlefield(P0, "Hill Giant");
            attack_n(t, &[b.mine], 0);
            end_combat(t);
            assert_eq!(t.life(P1), 18);
            my_next(t);
            attacks(t, &[c, b.mine], 1);
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(have(t, K::DoubleStrike, [b.mine, home]), [true; 2]);
            assert_eq!(
                have(t, K::DoubleStrike, [b.theirs, late, b.ring]),
                [false; 3]
            );
            assert_eq!(instances(t, c, K::DoubleStrike), 1, "others");
            end_combat(t);
            assert_eq!(t.life(P1), 18 - 6 - 4);
            over(t, b.mine, (2, 2), &[]);
            is(t, home, (3, 3), &[]);
        }),
    ]);
}
