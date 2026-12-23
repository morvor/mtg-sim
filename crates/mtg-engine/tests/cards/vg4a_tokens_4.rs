//! Structure-coverage tests (item `verified-gap-4`): "Whenever" abilities that create tokens —
//! when a permanent enters, attacks, deals combat damage, dies, connives or becomes a target.
//! Each case checks the tokens exactly (`vg4a_common::is_tok`), uses their abilities, and
//! provokes a near miss for every qualifier of the trigger.

use super::vg4a_common::*;
use mtg_engine::*;

/// Whether P0 controls as many tokens after `f` as before.
fn nothing(t: &mut TestGame, why: &str, f: impl FnOnce(&mut TestGame)) {
    let before = ntok(t, P0);
    f(t);
    t.resolve_all();
    assert_eq!(ntok(t, P0), before, "no token: {why}");
}

/// The near misses of "Whenever a [type] you control deals combat damage to a player": `good`
/// (P0's, of that type) deals noncombat damage to a player and combat damage to a creature,
/// `other` (P0's, of another type) deals combat damage to a player, and `theirs`, the
/// opponent's of that type, too. Ends in P0's next precombat main phase.
fn combat_damage_near_misses(t: &mut TestGame, good: ObjectId, other: &str, theirs: &str) {
    let other = t.battlefield(P0, other);
    let theirs = t.battlefield(P1, theirs);
    let wall = t.battlefield(P1, "Angelic Wall");
    // "A player" is any player: you as well.
    let mut f = fork(t);
    f.g.deal_damage(good, pl(P0), 1, true);
    f.settle();
    assert_eq!(f.stack_len(), 1, "combat damage to you");
    nothing(t, "noncombat damage", |t| {
        let life = t.life(P1);
        t.g.deal_damage(good, pl(P1), 1, false);
        assert_eq!(t.life(P1), life - 1);
    });
    nothing(t, "damage to a creature; another creature's damage", |t| {
        let life = t.life(P1);
        t.attack(&[(good, pl(P1)), (other, pl(P1))], &[(wall, good)]);
        assert_eq!(t.life(P1), life - t.pt(other).0, "one was blocked");
        assert!(damage(t, wall) > 0 || !t.on_battlefield(wall));
    });
    t.advance_to(P1, Step::PrecombatMain);
    nothing(t, "an opponent's creature", |t| {
        let life = t.life(P0);
        t.attack(&[(theirs, pl(P0))], &[]);
        assert!(t.life(P0) < life);
    });
    at(t, P0, Step::PrecombatMain);
}

/// The near misses of "Whenever a land you control enters": an opponent's land and a nonland
/// permanent.
fn landfall_near_misses(t: &mut TestGame) {
    nothing(t, "an opponent's land", |t| {
        etb(t, P1, "Forest");
    });
    assert_eq!(ntok(t, P1), 0);
    nothing(t, "not a land", |t| {
        etb(t, P0, "Sol Ring");
    });
}

#[test]
fn tokens_whenever_a_creature_deals_combat_damage_to_a_player() {
    cr!("603.2", "510.2", "510.3a", "111.1");
    cases(&[
        // "Whenever a Goblin you control deals combat damage to a player, you may create a 1/1
        // black Goblin Rogue creature token."
        ("Boggart Mob", |t, n| {
            cr!("603.5");
            let m = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Raging Goblin");
            combat_damage_near_misses(t, g, "Grizzly Bears", "Goblin Piker");
            assert_eq!(yes_asked(t, P0), 0);
            t.answer_yes(P0, false);
            attack_p1(t, &[g]);
            assert_eq!(yes_asked(t, P0), 1);
            no_tokens(t, "declined");
            my_next_main(t);
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            attack_p1(t, &[g, m]);
            made(t, P0, 2, "1/1 black Goblin Rogue creature");
        }),
        // "Whenever a Griffin you control deals combat damage to a player, create a 2/2 white
        // Griffin creature token with flying."
        ("Zeriam, Golden Wind", |t, n| {
            let z = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Griffin Sentinel");
            combat_damage_near_misses(t, g, "Grizzly Bears", "Griffin Sentinel");
            attack_p1(t, &[g]);
            made1(t, P0, "2/2 white Griffin creature with flying");
            my_next_main(t);
            attack_p1(t, &[z]);
            made(t, P0, 2, "2/2 white Griffin creature with flying");
        }),
        // "Whenever a Knight you control deals combat damage to a player, put a +1/+1 counter
        // on that creature and create a Blood token."
        ("Exsanguinator Cavalry", |t, n| {
            cr!("111.10g");
            let c = t.battlefield(P0, n);
            let k = t.battlefield(P0, "White Knight");
            combat_damage_near_misses(t, k, "Grizzly Bears", "White Knight");
            assert_eq!(t.counters(k, "+1/+1"), 0);
            attack_p1(t, &[k]);
            assert_eq!((t.counters(k, "+1/+1"), t.counters(c, "+1/+1")), (1, 0));
            let b = made1(t, P0, "Blood artifact +1");
            blood(t, b);
            my_next_main(t);
            attack_p1(t, &[c]);
            assert_eq!((t.counters(k, "+1/+1"), t.counters(c, "+1/+1")), (1, 1));
            assert_eq!(ntok(t, P0), 1, "itself");
        }),
        // "Whenever a Kraken, Leviathan, Octopus, or Serpent you control deals combat damage to
        // a player, create a 9/9 blue Kraken creature token."
        ("Spawning Kraken", |t, n| {
            let k = t.battlefield(P0, n);
            t.g.player_mut(P1).life = 200;
            t.battlefield(P1, "Island");
            let types = [
                t.battlefield(P0, "Slinn Voda, the Rising Deep"),
                t.battlefield(P0, "Giant Octopus"),
                t.battlefield(P0, "Vodalian Serpent"),
                k,
            ];
            combat_damage_near_misses(t, types[1], "Air Elemental", "Giant Octopus");
            for (i, c) in types.into_iter().enumerate() {
                attack_p1(t, &[c]);
                made(t, P0, i + 1, "9/9 blue Kraken creature");
                my_next_main(t);
            }
            // Two at once, one of them another Kraken: one token each.
            let token = all_tokens(t, P0)[0];
            attack_p1(t, &[types[0], token]);
            assert_eq!(ntok(t, P0), 6);
        }),
        // "Whenever a Saproling you control deals combat damage to a player, create that many
        // 1/1 green Saproling creature tokens."
        ("Shroofus Sproutsire", |t, n| {
            let s = t.battlefield(P0, n);
            modes(t, &[1]);
            etb(t, P0, "Saurian Symbiote");
            let g = made1(t, P0, "1/1 green Saproling creature");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            // The opponent's own Shroofus makes tokens for the opponent.
            combat_damage_near_misses(t, g, "Grizzly Bears", n);
            assert_eq!(ntok(t, P1), 1);
            t.g.add_counters(obj(g), "+1/+1", 2, None);
            attack_p1(t, &[g]);
            assert_eq!(ntok(t, P0), 1 + 3, "3 damage");
            my_next_main(t);
            attack_p1(t, &[s]);
            let ts = all_tokens(t, P0);
            assert_eq!(ts.len(), 5);
            for x in &ts[1..] {
                is_tok(t, P0, *x, "1/1 green Saproling creature");
            }
        }),
    ]);
}

#[test]
fn tokens_whenever_a_permanent_dies_connives_or_is_targeted() {
    cr!("603.2", "111.1");
    cases(&[
        // "Whenever a Clue you control is put into a graveyard from the battlefield, create a
        // 1/1 white and black Spirit creature token with flying. This ability triggers only
        // once each turn."
        ("Teysa, Opulent Oligarch", |t, n| {
            cr!("603.10a");
            ruling!(
                "Teysa, Opulent Oligarch",
                "If an effect refers to a Clue, it means any Clue artifact, not just a Clue artifact token."
            );
            t.battlefield(P0, n);
            for p in [P0, P0, P0, P1] {
                etb(t, p, "Thraben Inspector");
            }
            cast_resolve(t, P0, "Strike It Rich", &[]);
            let spirits = |t: &TestGame| tokens(t, P0, "Spirit");
            let clues = tokens(t, P0, "Clue");
            let theirs = tokens(t, P1, "Clue")[0];
            let tr = tokens(t, P0, "Treasure")[0];
            kill(t, theirs);
            kill(t, tr);
            bounce(t, clues[0]);
            assert!(spirits(t).is_empty(), "theirs, not a Clue, not a graveyard");
            t.lands(P0, "Wastes", 2);
            act(t, P0, clues[1], "draw a card", &[]).expect("the Clue's ability");
            t.resolve_all();
            assert_eq!(spirits(t).len(), 1);
            is_tok(
                t,
                P0,
                spirits(t)[0],
                "1/1 white and black Spirit creature with flying",
            );
            kill(t, clues[2]);
            assert_eq!(spirits(t).len(), 1, "once each turn");
            next_turn(t);
            let w = t.battlefield(P0, "Wrench");
            kill(t, w);
            assert_eq!((spirits(t).len(), ntok(t, P1)), (2, 0), "another turn");
        }),
        // "Whenever a creature an opponent controls dies, you gain 1 life and create a Blood
        // token."
        ("Kamber, the Plunderer", |t, n| {
            cr!("700.4", "111.10g");
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            nothing(t, "yours; exiled; not a creature", |t| {
                let mine = t.battlefield(P0, "Grizzly Bears");
                let ex = t.battlefield(P1, "Grizzly Bears");
                let ring = t.battlefield(P1, "Sol Ring");
                kill(t, mine);
                exile_it(t, ex);
                kill(t, ring);
            });
            assert_eq!(t.life(P0), 20);
            for (k, p) in [P1, P2].into_iter().enumerate() {
                let c = t.battlefield(p, "Grizzly Bears");
                kill(t, c);
                assert_eq!(t.life(P0), 21 + k as i32);
                assert_eq!((t.life(P1), t.life(P2)), (20, 20), "you gain it");
                made(t, P0, k + 1, "Blood artifact +1");
            }
            let b = all_tokens(t, P0)[0];
            blood(t, b);
        }),
        // "Whenever a creature an opponent controls with a counter on it dies, you create a
        // tapped Treasure token."
        ("Village Pillagers", |t, n| {
            cr!("700.4", "603.10a", "122.1");
            t.battlefield(P0, n);
            nothing(t, "no counter; yours; exiled; not a creature", |t| {
                let ring = t.battlefield(P1, "Sol Ring");
                t.g.add_counters(obj(ring), "charge", 1, None);
                kill(t, ring);
                let bare = t.battlefield(P1, "Hill Giant");
                kill(t, bare);
                let mine = t.battlefield(P0, "Hill Giant");
                let ex = t.battlefield(P1, "Hill Giant");
                t.g.add_counters(obj(mine), "charge", 1, None);
                t.g.add_counters(obj(ex), "charge", 1, None);
                kill(t, mine);
                exile_it(t, ex);
            });
            let c = t.battlefield(P1, "Hill Giant");
            t.g.add_counters(obj(c), "charge", 1, None);
            kill(t, c);
            let x = made1(t, P0, "tapped Treasure artifact +1");
            assert_eq!(ntok(t, P1), 0);
            treasure(t, x);
            // -1/-1 counters that kill it count.
            let c = t.battlefield(P1, "Grizzly Bears");
            t.g.add_counters(obj(c), "-1/-1", 2, None);
            t.resolve_all();
            assert!(!t.on_battlefield(c));
            assert_eq!(ntok(t, P0), 1);
        }),
        // "This creature enters tapped. Life Drain — Whenever a creature dealt damage by this
        // creature this turn dies, create a tapped 2/2 black Zombie creature token and exile
        // that card."
        ("Wight", |t, n| {
            cr!("700.4", "603.10a", "608.2c");
            const ZOMBIE: &str = "tapped 2/2 black Zombie creature";
            let w = t.battlefield(P0, n);
            let s = t.battlefield(P0, "Prodigal Sorcerer");
            nothing(t, "undamaged; damaged by another source", |t| {
                let a = t.battlefield(P1, "Hill Giant");
                let b = t.battlefield(P1, "Hill Giant");
                t.g.deal_damage(s, obj(b), 1, false);
                kill(t, a);
                kill(t, b);
                assert_eq!(gy(t, P1).len(), 2);
            });
            nothing(t, "a planeswalker", |t| {
                let j = t.battlefield(P1, "Jace Beleren");
                t.g.deal_damage(w, obj(j), 1, false);
                kill(t, j);
                assert_eq!(gy(t, P1).len(), 3);
            });
            let c = t.battlefield(P1, "Hill Giant");
            t.g.deal_damage(w, obj(c), 1, false);
            next_turn(t);
            nothing(t, "damaged last turn", |t| kill(t, c));
            t.advance_to(P0, Step::PrecombatMain);
            // Any player's creature.
            let c = t.battlefield(P0, "Hill Giant");
            t.g.deal_damage(w, obj(c), 1, false);
            kill(t, c);
            made1(t, P0, ZOMBIE);
            assert_eq!(t.zone(c), Zone::Exile);
            assert!(!t.obj_now(c).face_down);
            // In combat, with the Wight dying at the same time.
            let g = t.battlefield(P1, "Hill Giant");
            t.attack(&[(w, pl(P1))], &[(g, w)]);
            t.resolve_all();
            assert!(!t.on_battlefield(w) && t.in_graveyard(P0, n));
            made(t, P0, 2, ZOMBIE);
            assert_eq!(t.zone(g), Zone::Exile);
            assert_eq!(ntok(t, P1), 0);
        }),
        // "Whenever Ultron attacks, he connives. Whenever a creature you control connives, you
        // may pay {1}. If you do, create a 2/2 colorless Robot Villain artifact creature token."
        ("Ultron, Unlimited", |t, n| {
            cr!("701.50a", "118.12", "603.5");
            const ROBOT: &str = "2/2 Robot Villain artifact creature";
            let u = t.battlefield(P0, n);
            let l = t.battlefield(P0, "Wastes");
            t.lands(P1, "Wastes", 3);
            nothing(t, "an opponent's creature connives", |t| {
                t.answer_yes(P0, true);
                etb(t, P1, "Raffine's Informant");
            });
            // It isn't a creature any more when it connives.
            nothing(t, "not a creature", |t| {
                let c = t.enter(P0, "Raffine's Informant");
                t.settle();
                let stars = t.battlefield(P1, "One with the Stars");
                assert!(t.g.attach(stars, obj(c)));
                t.g.recompute();
                assert!(!t.obj_now(c).chars.is_creature());
                let l = t.library_size(P0);
                t.resolve_all();
                assert_eq!(t.library_size(P0), l - 1, "it connived");
            });
            t.clear_answers();
            assert_eq!(yes_asked(t, P0), 0);
            t.answer_yes(P0, false);
            etb(t, P0, "Raffine's Informant");
            assert_eq!(yes_asked(t, P0), 1);
            assert!(!tapped(t, l));
            no_tokens(t, "declined");
            t.answer_yes(P0, true);
            etb(t, P0, "Raffine's Informant");
            assert!(tapped(t, l), "paid {{1}}");
            made1(t, P0, ROBOT);
            // Ultron himself, attacking.
            t.lands(P0, "Wastes", 1);
            t.answer_yes(P0, true);
            attack_p1(t, &[u]);
            made(t, P0, 2, ROBOT);
            assert_eq!(yes_asked(t, P1), 0, "you may pay");
        }),
        // "Whenever a Wolf or Werewolf you control becomes the target of an instant or sorcery
        // spell, create a 2/2 green Wolf creature token."
        ("Silverfur Partisan", |t, n| {
            cr!("115.1", "603.3");
            let s = t.battlefield(P0, n);
            let wolf = t.battlefield(P0, "Russet Wolves");
            let were = t.battlefield(P0, "Village Messenger // Moonrise Intruder");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Russet Wolves");
            nothing(t, "not a Wolf; an opponent's Wolf", |t| {
                cast_resolve(t, P0, "Giant Growth", &[obj(bears)]);
                cast_resolve(t, P0, "Giant Growth", &[obj(theirs)]);
            });
            nothing(t, "an Aura spell; an ability", |t| {
                cast_resolve(t, P0, "Holy Strength", &[obj(wolf)]);
                let p = t.battlefield(P0, "Prodigal Sorcerer");
                act(t, P0, p, "deals 1 damage", &[obj(wolf)]).expect("the ability");
            });
            // An opponent's instant; the token comes first.
            let c = pay(t, P1, "Giant Growth");
            t.cast(P1, c).target(wolf).go();
            t.resolve();
            made1(t, P0, "2/2 green Wolf creature");
            assert_eq!((t.stack_len(), ntok(t, P1)), (1, 0));
            t.resolve_all();
            // A sorcery targeting a Werewolf; itself.
            cast_resolve(t, P0, "Reckless Charge", &[obj(were)]);
            made(t, P0, 2, "2/2 green Wolf creature");
            cast_resolve(t, P0, "Giant Growth", &[obj(s)]);
            made(t, P0, 3, "2/2 green Wolf creature");
        }),
    ]);
}

#[test]
fn tokens_whenever_a_creature_attacks() {
    cr!("508.3a", "603.2", "111.1");
    cases(&[
        // "Whenever a creature you control that's enchanted or equipped attacks, create a Junk
        // token."
        ("Dogmeat, Ever Loyal", |t, n| {
            cr!("111.10t");
            t.battlefield(P0, n);
            let plain = t.battlefield(P0, "Grizzly Bears");
            let ench = t.battlefield(P0, "Grizzly Bears");
            let equipped = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            for (a, to) in [
                ("Holy Strength", ench),
                ("Bonesplitter", equipped),
                ("Holy Strength", theirs),
            ] {
                let a = t.battlefield(P1, a);
                assert!(t.g.attach(a, obj(to)));
            }
            t.g.recompute();
            nothing(t, "neither enchanted nor equipped", |t| {
                attack_p1(t, &[plain])
            });
            t.advance_to(P1, Step::PrecombatMain);
            nothing(t, "an opponent's", |t| t.attack(&[(theirs, pl(P0))], &[]));
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[ench]);
            made1(t, P0, "Junk artifact +1");
            my_next_main(t);
            attack_p1(t, &[equipped, ench, plain]);
            let js = made(t, P0, 3, "Junk artifact +1");
            t.advance_to(P0, Step::PostcombatMain);
            junk(t, js[0]);
        }),
        // "Whenever a creature you control with haste attacks, create a tapped Treasure token."
        ("Ognis, the Dragon's Lash", |t, n| {
            let o = t.battlefield(P0, n);
            let plain = t.battlefield(P0, "Grizzly Bears");
            let goblin = t.battlefield(P0, "Raging Goblin");
            let theirs = t.battlefield(P1, "Raging Goblin");
            nothing(t, "no haste", |t| attack_p1(t, &[plain]));
            t.advance_to(P1, Step::PrecombatMain);
            nothing(t, "an opponent's", |t| t.attack(&[(theirs, pl(P0))], &[]));
            assert_eq!(ntok(t, P1), 0);
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[goblin, plain]);
            let x = made1(t, P0, "tapped Treasure artifact +1");
            treasure(t, x);
            my_next_main(t);
            // Haste an effect gave; itself.
            cast_resolve(t, P0, "Reckless Charge", &[obj(plain)]);
            attack_p1(t, &[plain, o]);
            made(t, P0, 2, "tapped Treasure artifact +1");
        }),
        // "When J. Jonah Jameson enters, suspect up to one target creature. Whenever a creature
        // you control with menace attacks, create a Treasure token."
        ("J. Jonah Jameson", |t, n| {
            cr!("701.60c");
            let plain = t.battlefield(P0, "Grizzly Bears");
            let brute = t.battlefield(P0, "Boggart Brute");
            let theirs = t.battlefield(P1, "Alley Strangler");
            t.battlefield(P0, n);
            nothing(t, "no menace", |t| attack_p1(t, &[plain]));
            t.advance_to(P1, Step::PrecombatMain);
            nothing(t, "an opponent's", |t| t.attack(&[(theirs, pl(P0))], &[]));
            assert_eq!(ntok(t, P1), 0);
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[brute, plain]);
            let x = made1(t, P0, "Treasure artifact +1");
            treasure(t, x);
            // A suspected creature has menace.
            my_next_main(t);
            let j = t.named_on_battlefield(n)[0];
            exile_it(t, j);
            t.answer_targets(P0, &[obj(plain)]);
            etb(t, P0, n);
            attack_p1(t, &[plain]);
            made1(t, P0, "Treasure artifact +1");
        }),
    ]);
}

#[test]
fn tokens_whenever_a_land_enters() {
    cr!("603.2", "603.6a", "111.1");
    cases(&[
        // "Whenever a Desert you control enters, create two 1/1 red, green, and white Sand
        // Warrior creature tokens."
        ("Hazezon, Shaper of Sand", |t, n| {
            t.battlefield(P0, n);
            nothing(t, "not a Desert; an opponent's Desert", |t| {
                etb(t, P0, "Forest");
                etb(t, P1, "Desert");
            });
            assert_eq!(ntok(t, P1), 0);
            etb(t, P0, "Desert");
            made(t, P0, 2, "1/1 red, green, and white Sand Warrior creature");
            // Played from the graveyard.
            let d = t.graveyard(P0, "Desert");
            t.play_land(P0, d).expect("Hazezon lets you play it");
            t.resolve_all();
            assert_eq!(ntok(t, P0), 4);
        }),
        // "Landfall — Whenever a land you control enters, choose one — • Create a 1/1 white Kor
        // Ally creature token. • Creatures you control get +1/+1 until end of turn."
        ("Retreat to Emeria", |t, n| {
            cr!("700.2b", "611.2c");
            ruling!(
                "Retreat to Emeria",
                "It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control."
            );
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            landfall_near_misses(t);
            assert_eq!(modes_asked(t), 0);
            modes(t, &[0]);
            let f = t.hand(P0, "Forest");
            t.play_land(P0, f).expect("a land play");
            t.resolve_all();
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            let k = made1(t, P0, "1/1 white Kor Ally creature");
            assert_eq!(t.pt(b), (2, 2), "one mode");
            modes(t, &[1]);
            etb(t, P0, "Forest");
            assert_eq!([b, k, theirs].map(|x| t.pt(x)), [(3, 3), (2, 2), (2, 2)]);
            assert_eq!(ntok(t, P0), 1, "one mode");
            let late = etb(t, P0, "Grizzly Bears");
            assert_eq!(t.pt(late), (2, 2), "creatures you controlled then");
            act(t, P0, copter, "crew", &[]).expect("crew 1");
            t.resolve_all();
            assert_eq!(t.pt(copter), (3, 3), "it wasn't a creature");
            next_turn(t);
            assert_eq!([b, k].map(|x| t.pt(x)), [(2, 2), (1, 1)]);
        }),
        // "Landfall — Whenever a land you control enters, create a 0/2 red Dragon Egg creature
        // token with defender and 'When this token dies, create a 2/2 red Dragon creature token
        // with flying and "{R}: This token gets +1/+0 until end of turn."'"
        ("Nesting Dragon", |t, n| {
            cr!("700.4", "111.3");
            t.battlefield(P0, n);
            landfall_near_misses(t);
            etb(t, P0, "Forest");
            let e = made1(t, P0, "0/2 red Dragon Egg creature with defender +1");
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            assert_eq!(ntok(t, P0), 1, "another creature died");
            bounce(t, e);
            no_tokens(t, "it left without dying");
            etb(t, P0, "Forest");
            let e = made1(t, P0, "0/2 red Dragon Egg creature with defender +1");
            kill(t, e);
            let d = made1(t, P0, "2/2 red Dragon creature with flying +1");
            t.lands(P0, "Mountain", 1);
            act(t, P0, d, "gets +1/+0", &[]).expect("{R}");
            assert!(act(t, P0, d, "gets +1/+0", &[]).is_err(), "{{R}} each time");
            t.resolve_all();
            assert_eq!(t.pt(d), (3, 2));
            next_turn(t);
            assert_eq!(t.pt(d), (2, 2), "until end of turn");
        }),
        // "Landfall — Whenever a land you control enters, create a 1/1 green Minion creature
        // token named Moloid with 'Whenever this token attacks, you may mill a card.'"
        ("Mole Man, Moloid Master", |t, n| {
            cr!("603.5", "701.17a");
            let m = t.battlefield(P0, n);
            landfall_near_misses(t);
            etb(t, P0, "Forest");
            let k = made1(t, P0, "1/1 green Minion creature +1 named Moloid");
            my_next_main(t);
            t.answer_yes(P0, false);
            attack_p1(t, &[k]);
            assert_eq!((yes_asked(t, P0), gy(t, P0).len()), (1, 0), "declined");
            my_next_main(t);
            let (l, l1) = (t.library_size(P0), t.library_size(P1));
            t.answer_yes(P0, true);
            attack_p1(t, &[k, m]);
            assert_eq!(yes_asked(t, P0), 2, "only the token's attack");
            assert_eq!((t.library_size(P0), gy(t, P0).len()), (l - 1, 1));
            assert_eq!(t.library_size(P1), l1);
            only_asked(t, P0);
        }),
        // "Landfall — Whenever a land you control enters, create a 2/2 colorless Robot artifact
        // creature token."
        ("Eusocial Engineering", |t, n| {
            t.battlefield(P0, n);
            landfall_near_misses(t);
            etb(t, P0, "Forest");
            made1(t, P0, "2/2 Robot artifact creature");
            etb(t, P0, "Desert");
            made(t, P0, 2, "2/2 Robot artifact creature");
        }),
    ]);
}
