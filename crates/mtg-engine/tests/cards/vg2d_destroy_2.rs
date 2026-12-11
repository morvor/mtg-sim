//! verified-gap-2 (chunk D): activated abilities that destroy a target permanent, with
//! costs that sacrifice, tap or discard other things, remove counters, or with activation
//! restrictions. Each row checks the target put into its owner's graveyard (CR 701.8a),
//! a decoy for each target restriction and each cost's filter, and each restriction
//! refused with a control activation that differs only in it.

use super::vg2d_common::*;
use mtg_engine::mana::{Mana, ManaType};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2d_destroy_target_restrictions() {
    cr!("602.2", "701.8a", "115.1c");
    let rows: &[Row] = &[
        ("Southern Paladin", || {
            // "{W}{W}, {T}: Destroy target red permanent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Southern Paladin");
            pay(&mut t, P0, "WW");
            let giant = t.battlefield(P1, "Hill Giant");
            let harvest = t.battlefield(P1, "Shivan Harvest");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            destroys(
                &mut t,
                P0,
                s,
                "red permanent",
                giant,
                &[harvest],
                &[bear, stone],
            );
            assert!(is_tapped(&t, s));
        }),
        ("Rats of Rath", || {
            // "{B}: Destroy target artifact, creature, or land you control." Each of the
            // three; nothing of P1's, and not P0's enchantment.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rats of Rath");
            pay(&mut t, P0, "BBB");
            let stone = t.battlefield(P0, "Mind Stone");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let land = t.battlefield(P0, "Forest");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let their_stone = t.battlefield(P1, "Mind Stone");
            let their_bear = t.battlefield(P1, "Grizzly Bears");
            let their_land = t.battlefield(P1, "Forest");
            let decoys = [anthem, their_stone, their_bear, their_land];
            destroys(
                &mut t,
                P0,
                s,
                "you control",
                stone,
                &[bear, land, s],
                &decoys,
            );
            destroys(&mut t, P0, s, "you control", bear, &[land], &decoys);
            destroys(&mut t, P0, s, "you control", land, &[s], &decoys);
        }),
        ("Stalking Assassin", || {
            // "{3}{B}, {T}: Destroy target tapped creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stalking Assassin");
            pay(&mut t, P0, "3B");
            let tapped = t.battlefield(P1, "Hill Giant");
            tap1(&mut t, tapped);
            let untapped = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            tap1(&mut t, stone);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target tapped",
                tapped,
                &[],
                &[untapped, stone],
            );
        }),
        ("Chandler", || {
            // "{R}{R}{R}, {T}: Destroy target artifact creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chandler");
            pay(&mut t, P0, "RRR");
            let memnite = t.battlefield(P1, "Memnite");
            let stone = t.battlefield(P1, "Mind Stone");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(
                &mut t,
                P0,
                s,
                "artifact creature",
                memnite,
                &[],
                &[stone, bear],
            );
        }),
        ("Joven", || {
            // "{R}{R}{R}, {T}: Destroy target noncreature artifact."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Joven");
            pay(&mut t, P0, "RRR");
            let stone = t.battlefield(P1, "Mind Stone");
            let memnite = t.battlefield(P1, "Memnite");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(
                &mut t,
                P0,
                s,
                "noncreature artifact",
                stone,
                &[],
                &[memnite, bear],
            );
        }),
        ("Plaguebearer", || {
            // "{X}{X}{B}: Destroy target nonblack creature with mana value X."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Plaguebearer");
            pay(&mut t, P0, "4B");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let corpse = t.battlefield(P1, "Walking Corpse");
            let ogre = t.battlefield(P1, "Gray Ogre");
            let goblin = t.battlefield(P1, "Raging Goblin");
            let stone = t.battlefield(P1, "Mind Stone");
            x_is(&mut t, P0, 2);
            destroys(
                &mut t,
                P0,
                s,
                "mana value x",
                bear,
                &[],
                &[corpse, ogre, goblin, stone],
            );
            assert_eq!(untapped_lands(&t, P0), 0, "{{X}}{{X}}{{B}} with X = 2");
        }),
        ("Dogged Hunter", || {
            // "{T}: Destroy target creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dogged Hunter");
            let tok = token(&mut t, P1, "Grizzly Bears");
            let card_bear = t.battlefield(P1, "Grizzly Bears");
            let treasure = predef(&mut t, P1, "Treasure");
            act(&mut t, P0, s, "creature token", &[ob(tok)]).expect("activating");
            offers(&t, P0, &[tok], &[card_bear, treasure]);
            t.resolve_all();
            token_gone(&t, tok);
            kept(&t, &[card_bear, treasure]);
        }),
        ("Predator, Flagship", || {
            // "{5}, {T}: Destroy target creature with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Predator, Flagship");
            pay(&mut t, P0, "5");
            let drake = t.battlefield(P1, "Wind Drake");
            let bear = t.battlefield(P1, "Coral Merfolk");
            // An uncrewed Vehicle with flying isn't a creature.
            let copter = t.battlefield(P1, "Smuggler's Copter");
            destroys(&mut t, P0, s, "with flying", drake, &[], &[bear, copter]);
        }),
        ("Dauthi Cutthroat", || {
            // "{1}{B}, {T}: Destroy target creature with shadow."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dauthi Cutthroat");
            pay(&mut t, P0, "1B");
            let shade = t.battlefield(P1, "Soltari Lancer");
            let squire = t.battlefield(P1, "Squire");
            destroys(&mut t, P0, s, "with shadow", shade, &[s], &[squire]);
        }),
        ("Spinal Villain", || {
            // "{T}: Destroy target blue creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spinal Villain");
            let drake = t.battlefield(P1, "Coral Merfolk");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let shoreline = t.battlefield(P1, "Flooded Shoreline");
            destroys(
                &mut t,
                P0,
                s,
                "blue creature",
                drake,
                &[],
                &[bear, shoreline],
            );
        }),
        ("Dwarven Demolition Team", || {
            // "{T}: Destroy target Wall."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dwarven Demolition Team");
            let wall = t.battlefield(P1, "Wall of Stone");
            let giant = t.battlefield(P1, "Hill Giant");
            destroys(&mut t, P0, s, "target wall", wall, &[], &[giant]);
        }),
        ("King Suleiman", || {
            // "{T}: Destroy target Djinn or Efreet."
            for want in ["Serendib Djinn", "Serendib Efreet"] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "King Suleiman");
                let target = t.battlefield(P1, want);
                let elemental = t.battlefield(P1, "Air Elemental");
                destroys(&mut t, P0, s, "djinn or efreet", target, &[], &[elemental]);
            }
        }),
        ("Intrepid Hero", || {
            // "{T}: Destroy target creature with power 4 or greater."
            ruling!(
                "Intrepid Hero",
                "The power of the creature is checked on activation and on resolution."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Intrepid Hero");
            let angel = t.battlefield(P1, "Serra Angel");
            let giant = t.battlefield(P1, "Hill Giant");
            // An uncrewed Vehicle (printed 4/3) isn't a creature: no power (CR 208.3).
            let freighter = t.battlefield(P1, "Renegade Freighter");
            destroys(
                &mut t,
                P0,
                s,
                "power 4 or greater",
                angel,
                &[],
                &[giant, freighter],
            );
            // Its power drops to 3 before the ability resolves: it isn't destroyed.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Intrepid Hero");
            let angel = t.battlefield(P1, "Serra Angel");
            act(&mut t, P0, s, "power 4 or greater", &[ob(angel)]).expect("activating");
            add_counters(&mut t, angel, "-1/-1", 1);
            t.resolve_all();
            kept(&t, &[angel]);
            assert_eq!(t.pt(angel), (3, 3));
        }),
        ("Ethersworn Adjudicator", || {
            // "{1}{W}{B}, {T}: Destroy target creature or enchantment."
            for ench in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Ethersworn Adjudicator");
                pay(&mut t, P0, "1WB");
                let bear = t.battlefield(P1, "Grizzly Bears");
                let anthem = t.battlefield(P1, "Glorious Anthem");
                let stone = t.battlefield(P1, "Mind Stone");
                let land = t.battlefield(P1, "Forest");
                let (target, also) = if ench { (anthem, bear) } else { (bear, anthem) };
                destroys(
                    &mut t,
                    P0,
                    s,
                    "creature or enchantment",
                    target,
                    &[also],
                    &[stone, land],
                );
            }
        }),
        ("Rathi Assassin", || {
            // "{1}{B}{B}, {T}: Destroy target tapped nonblack creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rathi Assassin");
            pay(&mut t, P0, "1BB");
            let target = t.battlefield(P1, "Grizzly Bears");
            let black = t.battlefield(P1, "Walking Corpse");
            let stone = t.battlefield(P1, "Mind Stone");
            tap_all(&mut t, &[target, black, stone]);
            let untapped = t.battlefield(P1, "Grizzly Bears");
            destroys(
                &mut t,
                P0,
                s,
                "tapped nonblack",
                target,
                &[],
                &[black, untapped, stone],
            );
        }),
        ("Vraska the Unseen", || {
            // "−3: Destroy target nonland permanent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vraska the Unseen");
            let stone = t.battlefield(P1, "Mind Stone");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P1, "Forest");
            destroys(&mut t, P0, s, "nonland permanent", stone, &[bear], &[land]);
            assert_eq!(t.counters(s, "loyalty"), 2, "5 - 3");
        }),
        ("Nicol Bolas, Planeswalker", || {
            // "+3: Destroy target noncreature permanent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nicol Bolas, Planeswalker");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let land = t.battlefield(P1, "Forest");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let memnite = t.battlefield(P1, "Memnite");
            destroys(
                &mut t,
                P0,
                s,
                "noncreature permanent",
                anthem,
                &[land],
                &[bear, memnite],
            );
            assert_eq!(t.counters(s, "loyalty"), 8, "5 + 3");
        }),
        ("Gideon Jura", || {
            // "−2: Destroy target tapped creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gideon Jura");
            let tapped = t.battlefield(P1, "Hill Giant");
            tap1(&mut t, tapped);
            let untapped = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            tap1(&mut t, stone);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target tapped",
                tapped,
                &[],
                &[untapped, stone],
            );
            assert_eq!(t.counters(s, "loyalty"), 4, "6 - 2");
        }),
        ("Nissa, Ascended Animist", || {
            // "−1: Destroy target artifact or enchantment." Each half in its own game.
            for ench in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Nissa, Ascended Animist");
                let stone = t.battlefield(P1, "Mind Stone");
                let anthem = t.battlefield(P1, "Glorious Anthem");
                let bear = t.battlefield(P1, "Grizzly Bears");
                let (target, also) = if ench {
                    (anthem, stone)
                } else {
                    (stone, anthem)
                };
                destroys(
                    &mut t,
                    P0,
                    s,
                    "destroy target artifact or enchantment",
                    target,
                    &[also],
                    &[bear],
                );
                assert_eq!(t.counters(s, "loyalty"), 6, "7 - 1");
            }
        }),
        ("Zacama, Primal Calamity", || {
            // "{2}{G}: Destroy target artifact or enchantment."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zacama, Primal Calamity");
            pay(&mut t, P0, "2G2G");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(
                &mut t,
                P0,
                s,
                "destroy target artifact or enchantment",
                stone,
                &[anthem],
                &[bear],
            );
            destroys(
                &mut t,
                P0,
                s,
                "destroy target artifact or enchantment",
                anthem,
                &[],
                &[bear],
            );
            assert_eq!(untapped_lands(&t, P0), 0);
        }),
        ("Tetsuo Umezawa", || {
            // "{U}{B}{B}{R}, {T}: Destroy target tapped or blocking creature." A tapped
            // creature, then (in another game) an untapped blocking one.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tetsuo Umezawa");
            pay(&mut t, P0, "UBBR");
            let tapped = t.battlefield(P1, "Hill Giant");
            tap1(&mut t, tapped);
            let idle = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            tap1(&mut t, stone);
            destroys(
                &mut t,
                P0,
                s,
                "tapped or blocking",
                tapped,
                &[],
                &[idle, stone],
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tetsuo Umezawa");
            pay(&mut t, P0, "UBBR");
            let att = t.battlefield(P0, "Grizzly Bears");
            let blocker = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[att], &[(blocker, att)]);
            assert!(!is_tapped(&t, blocker));
            destroys(&mut t, P0, s, "tapped or blocking", blocker, &[], &[idle]);
        }),
        ("Knight of Dusk", || {
            // "{B}{B}: Destroy target creature blocking this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Knight of Dusk");
            let other = t.battlefield(P0, "Grizzly Bears");
            pay(&mut t, P0, "BB");
            let b1 = t.battlefield(P1, "Hill Giant");
            let b2 = t.battlefield(P1, "Gray Ogre");
            let idle = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[s, other], &[(b1, s), (b2, other)]);
            destroys(&mut t, P0, s, "blocking", b1, &[], &[b2, idle]);
        }),
        ("Cromat", || {
            // "{W}{B}: Destroy target creature blocking or blocked by Cromat." Blocking
            // Cromat, then (in another game) blocked by it.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cromat");
            let other = t.battlefield(P0, "Grizzly Bears");
            pay(&mut t, P0, "WB");
            let b1 = t.battlefield(P1, "Hill Giant");
            let b2 = t.battlefield(P1, "Gray Ogre");
            let idle = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[s, other], &[(b1, s), (b2, other)]);
            destroys(&mut t, P0, s, "blocking or blocked", b1, &[], &[b2, idle]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cromat");
            pay(&mut t, P0, "WB");
            let a1 = t.battlefield(P1, "Hill Giant");
            let a2 = t.battlefield(P1, "Gray Ogre");
            let a3 = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P0, "Wall of Wood");
            // a2 is blocked too, but not by Cromat; a3 isn't blocked.
            p0_blocks(&mut t, &[a1, a2, a3], &[(s, a1), (other, a2)]);
            destroys(&mut t, P0, s, "blocking or blocked", a1, &[], &[a2, a3]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_destroy_damage_dealt() {
    cr!("602.2", "701.8a", "120.1");
    let rows: &[Row] = &[
        ("Ogre Siegebreaker", || {
            // "{2}{B}{R}: Destroy target creature that was dealt damage this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ogre Siegebreaker");
            pay(&mut t, P0, "2BR");
            let pinger = t.battlefield(P0, "Prodigal Sorcerer");
            let hurt = t.battlefield(P1, "Hill Giant");
            let fine = t.battlefield(P1, "Hill Giant");
            // A planeswalker dealt damage this turn isn't a creature.
            let walker = t.battlefield(P1, "Vraska the Unseen");
            hit(&mut t, pinger, ob(hurt), 1);
            hit(&mut t, pinger, ob(walker), 1);
            destroys(
                &mut t,
                P0,
                s,
                "dealt damage this turn",
                hurt,
                &[],
                &[fine, walker],
            );
            // Next turn, the damage was dealt last turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ogre Siegebreaker");
            let pinger = t.battlefield(P0, "Prodigal Sorcerer");
            let hurt = t.battlefield(P1, "Hill Giant");
            hit(&mut t, pinger, ob(hurt), 1);
            p0_next_main(&mut t);
            pay(&mut t, P0, "2BR");
            assert!(
                refused(&mut t, P0, s, "dealt damage this turn", &[ob(hurt)]),
                "dealt damage last turn"
            );
        }),
        ("Spear of Heliod", || {
            // "{1}{W}{W}, {T}: Destroy target creature that dealt damage to you this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spear of Heliod");
            pay(&mut t, P0, "1WW");
            let mine = t.battlefield(P0, "Siege Mastodon");
            let hitter = t.battlefield(P1, "Grizzly Bears");
            let earlier = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Grizzly Bears");
            let idle = t.battlefield(P1, "Grizzly Bears");
            // A noncreature source that dealt damage to P0.
            let rod = t.battlefield(P1, "Mind Stone");
            hit(&mut t, hitter, pl(P0), 2);
            hit(&mut t, earlier, pl(P0), 1);
            hit(&mut t, rod, pl(P0), 1);
            hit(&mut t, other, ob(mine), 2);
            destroys(
                &mut t,
                P0,
                s,
                "dealt damage to you",
                hitter,
                &[earlier],
                &[other, idle, rod],
            );
            assert_eq!(t.life(P0), 16);
            // Next turn, it dealt the damage last turn.
            p0_next_main(&mut t);
            assert!(
                refused(&mut t, P0, s, "dealt damage to you", &[ob(earlier)]),
                "it dealt damage to P0 last turn"
            );
            kept(&t, &[earlier]);
        }),
        ("Giltspire Avenger", || {
            // "{T}: Destroy target creature that dealt damage to you this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Giltspire Avenger");
            let mine = t.battlefield(P0, "Siege Mastodon");
            let hitter = t.battlefield(P1, "Hill Giant");
            let earlier = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Hill Giant");
            let rod = t.battlefield(P1, "Mind Stone");
            hit(&mut t, hitter, pl(P0), 3);
            hit(&mut t, earlier, pl(P0), 1);
            hit(&mut t, rod, pl(P0), 1);
            hit(&mut t, other, ob(mine), 3);
            destroys(
                &mut t,
                P0,
                s,
                "dealt damage to you",
                hitter,
                &[earlier],
                &[other, idle, rod],
            );
            // Next turn, it dealt the damage last turn.
            p0_next_main(&mut t);
            assert!(
                refused(&mut t, P0, s, "dealt damage to you", &[ob(earlier)]),
                "it dealt damage to P0 last turn"
            );
            kept(&t, &[earlier]);
        }),
        ("Otherworldly Escort", || {
            // "{1}{W}, {T}, Remove a charge counter from this creature: Destroy target
            // creature that dealt damage to you this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Otherworldly Escort");
            pay(&mut t, P0, "1W");
            let mine = t.battlefield(P0, "Siege Mastodon");
            // Another permanent of P0's with a charge counter: not "from this creature".
            let cannon = with_counters(&mut t, P0, "Lux Cannon", "charge", 1);
            let hitter = t.battlefield(P1, "Hill Giant");
            let earlier = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P1, "Hill Giant");
            let rod = t.battlefield(P1, "Mind Stone");
            hit(&mut t, hitter, pl(P0), 3);
            hit(&mut t, earlier, pl(P0), 1);
            hit(&mut t, rod, pl(P0), 1);
            hit(&mut t, other, ob(mine), 3);
            assert!(
                refused(&mut t, P0, s, "dealt damage to you", &[ob(hitter)]),
                "no charge counter on the Escort"
            );
            add_counters(&mut t, s, "charge", 1);
            destroys(
                &mut t,
                P0,
                s,
                "dealt damage to you",
                hitter,
                &[earlier],
                &[other, rod],
            );
            assert_eq!(t.counters(s, "charge"), 0);
            has_counters(&t, cannon, &[("charge", 1)]);
            // Next turn, it dealt the damage last turn.
            p0_next_main(&mut t);
            add_counters(&mut t, s, "charge", 1);
            assert!(
                refused(&mut t, P0, s, "dealt damage to you", &[ob(earlier)]),
                "it dealt damage to P0 last turn"
            );
            kept(&t, &[earlier]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_destroy_with_other_costs() {
    cr!("602.2", "701.8a", "118.3", "701.21a");
    let rows: &[Row] = &[
        ("Aura Fracture", || {
            // "Sacrifice a land: Destroy target enchantment."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aura Fracture");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let mine = t.battlefield(P0, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let stone = t.battlefield(P1, "Mind Stone");
            let their_land = t.battlefield(P1, "Island");
            assert!(
                refused(&mut t, P0, s, "target enchantment", &[ob(anthem)]),
                "no land to sacrifice"
            );
            let land = t.battlefield(P0, "Forest");
            choose(&mut t, P0, &[land]);
            destroys(&mut t, P0, s, "target enchantment", anthem, &[s], &[stone]);
            chose_among(&t, land, &[land], &[bear, mine, their_land]);
            in_yard(&t, land, P0);
        }),
        ("Stronghold Assassin", || {
            // "{T}, Sacrifice a creature: Destroy target nonblack creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stronghold Assassin");
            let fodder = t.battlefield(P0, "Llanowar Elves");
            let mine = t.battlefield(P0, "Mind Stone");
            let target = t.battlefield(P1, "Hill Giant");
            let black = t.battlefield(P1, "Walking Corpse");
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[fodder]);
            destroys(&mut t, P0, s, "nonblack", target, &[], &[black, stone]);
            chose_among(&t, fodder, &[fodder], &[mine, target, black]);
            in_yard(&t, fodder, P0);
        }),
        ("Elvish Skysweeper", || {
            // "{4}{G}, Sacrifice a creature: Destroy target creature with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elvish Skysweeper");
            pay(&mut t, P0, "4G");
            let fodder = t.battlefield(P0, "Grizzly Bears");
            let mine = t.battlefield(P0, "Mind Stone");
            let drake = t.battlefield(P1, "Wind Drake");
            let merfolk = t.battlefield(P1, "Coral Merfolk");
            let copter = t.battlefield(P1, "Smuggler's Copter");
            choose(&mut t, P0, &[fodder]);
            destroys(&mut t, P0, s, "with flying", drake, &[], &[merfolk, copter]);
            chose_among(&t, fodder, &[fodder, s], &[mine, merfolk]);
            in_yard(&t, fodder, P0);
        }),
        ("Army Ants", || {
            // "{T}, Sacrifice a land: Destroy target land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Army Ants");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let target = t.battlefield(P1, "Island");
            let their_bear = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "destroy target land", &[ob(target)]),
                "no land to sacrifice"
            );
            let land = t.battlefield(P0, "Forest");
            choose(&mut t, P0, &[land]);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target land",
                target,
                &[],
                &[their_bear],
            );
            chose_among(&t, land, &[land], &[bear, s, target]);
            in_yard(&t, land, P0);
        }),
        ("Seismic Mage", || {
            // "{2}{R}, {T}, Discard a card: Destroy target land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Seismic Mage");
            pay(&mut t, P0, "2R");
            let land = t.battlefield(P1, "Island");
            let bear = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "destroy target land", &[ob(land)]),
                "no card to discard"
            );
            let c = t.hand(P0, "Lightning Bolt");
            destroys(&mut t, P0, s, "destroy target land", land, &[], &[bear]);
            in_yard(&t, c, P0);
        }),
        ("Viashino Heretic", || {
            // "{1}{R}, {T}: Destroy target artifact. This creature deals damage to that
            // artifact's controller equal to the artifact's mana value." The artifact is
            // P0's, controlled by P1: P1 is dealt the damage, P0 gets the card.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Viashino Heretic");
            pay(&mut t, P0, "1R");
            let stone = owned_by(&mut t, P0, P1, "Mind Stone");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(
                &mut t,
                P0,
                s,
                "destroy target artifact",
                stone,
                &[],
                &[bear],
            );
            in_yard(&t, stone, P0);
            lives(&t, &[20, 18]);
        }),
        ("Nullmage Shepherd", || {
            // "Tap four untapped creatures you control: Destroy target artifact or
            // enchantment." Summoning-sick creatures can pay it (no {T} symbol, CR 302.6).
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nullmage Shepherd");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let tapped = t.battlefield(P0, "Grizzly Bears");
            tap1(&mut t, tapped);
            let mine = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            assert!(
                refused(&mut t, P0, s, "destroy target", &[ob(stone)]),
                "three untapped creatures"
            );
            let sick = t.battlefield_sick(P0, "Grizzly Bears");
            choose(&mut t, P0, &[s, a, b, sick]);
            destroys(&mut t, P0, s, "destroy target", stone, &[anthem], &[theirs]);
            chose_among(&t, sick, &[s, a, b, sick], &[tapped, mine, theirs]);
            assert!(all_tapped(&t, &[s, a, b, sick]));
            assert!(!is_tapped(&t, theirs));
        }),
        ("Savaen Elves", || {
            // "{G}{G}, {T}: Destroy target Aura attached to a land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Savaen Elves");
            pay(&mut t, P0, "GG");
            let land = t.battlefield(P1, "Forest");
            let growth = t.battlefield(P1, "Wild Growth");
            attach(&mut t, growth, land);
            let bear = t.battlefield(P1, "Grizzly Bears");
            let pacifism = t.battlefield(P1, "Pacifism");
            attach(&mut t, pacifism, bear);
            let anthem = t.battlefield(P1, "Glorious Anthem");
            destroys(
                &mut t,
                P0,
                s,
                "attached to a land",
                growth,
                &[],
                &[pacifism, anthem],
            );
        }),
        ("Pentarch Paladin", || {
            // "As this creature enters, choose a color." / "{W}{W}, {T}: Destroy target
            // permanent of the chosen color." Red chosen.
            let mut t = TestGame::new(2);
            option(&mut t, P0, 3);
            let s = t.enter(P0, "Pentarch Paladin");
            t.g.objects[s.0 as usize].summoning_sick = false;
            pay(&mut t, P0, "WW");
            let giant = t.battlefield(P1, "Hill Giant");
            let harvest = t.battlefield(P1, "Shivan Harvest");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let angel = t.battlefield(P1, "Serra Angel");
            destroys(
                &mut t,
                P0,
                s,
                "chosen color",
                giant,
                &[harvest],
                &[bear, angel],
            );
        }),
        ("Stingmoggie", || {
            // "{3}{R}, Remove a +1/+1 counter from this creature: Destroy target artifact
            // or land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stingmoggie");
            pay(&mut t, P0, "3R3R");
            let stone = t.battlefield(P1, "Mind Stone");
            let land = t.battlefield(P1, "Island");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            // Another creature of P0's with +1/+1 counters: not "from this creature".
            let other = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 2);
            assert!(
                refused(&mut t, P0, s, "artifact or land", &[ob(stone)]),
                "no counter on Stingmoggie"
            );
            add_counters(&mut t, s, "+1/+1", 3);
            destroys(
                &mut t,
                P0,
                s,
                "artifact or land",
                stone,
                &[land],
                &[bear, anthem],
            );
            destroys(
                &mut t,
                P0,
                s,
                "artifact or land",
                land,
                &[],
                &[bear, anthem],
            );
            has_counters(&t, s, &[("+1/+1", 1)]);
            has_counters(&t, other, &[("+1/+1", 2)]);
        }),
        ("Dust Bowl", || {
            // "{3}, {T}, Sacrifice a land: Destroy target nonbasic land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dust Bowl");
            pay(&mut t, P0, "3");
            let fodder = t.battlefield(P0, "Forest");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let target = t.battlefield(P1, "Strip Mine");
            let basic = t.battlefield(P1, "Island");
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[fodder]);
            destroys(&mut t, P0, s, "nonbasic land", target, &[], &[basic, stone]);
            chose_among(&t, fodder, &[fodder], &[bear, basic]);
            in_yard(&t, fodder, P0);
        }),
        ("Devout Witness", || {
            // "{1}{W}, {T}, Discard a card: Destroy target artifact or enchantment."
            for ench in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Devout Witness");
                pay(&mut t, P0, "1W");
                let stone = t.battlefield(P1, "Mind Stone");
                let anthem = t.battlefield(P1, "Glorious Anthem");
                let bear = t.battlefield(P1, "Grizzly Bears");
                assert!(
                    refused(&mut t, P0, s, "destroy target", &[ob(stone)]),
                    "no card to discard"
                );
                let c = t.hand(P0, "Lightning Bolt");
                let (target, also) = if ench {
                    (anthem, stone)
                } else {
                    (stone, anthem)
                };
                destroys(&mut t, P0, s, "destroy target", target, &[also], &[bear]);
                in_yard(&t, c, P0);
            }
        }),
        ("Blaster Mage", || {
            // "{R}, {T}, Discard a card: Destroy target Wall."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Blaster Mage");
            pay(&mut t, P0, "R");
            let wall = t.battlefield(P1, "Wall of Wood");
            let bear = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "target wall", &[ob(wall)]),
                "no card to discard"
            );
            let c = t.hand(P0, "Lightning Bolt");
            destroys(&mut t, P0, s, "target wall", wall, &[], &[bear]);
            in_yard(&t, c, P0);
        }),
        ("Font of Agonies", || {
            // "{1}{B}, Remove four blood counters from this enchantment: Destroy target
            // creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Font of Agonies");
            pay(&mut t, P0, "1B");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            add_counters(&mut t, s, "blood", 3);
            // Another Font of P0's with four: not "from this enchantment".
            let other = with_counters(&mut t, P0, "Font of Agonies", "blood", 4);
            assert!(
                refused(&mut t, P0, s, "destroy target creature", &[ob(bear)]),
                "three blood counters"
            );
            add_counters(&mut t, s, "blood", 2);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target creature",
                bear,
                &[],
                &[stone],
            );
            has_counters(&t, s, &[("blood", 1)]);
            has_counters(&t, other, &[("blood", 4)]);
        }),
        ("Woodripper", || {
            // "{1}, Remove a fade counter from this creature: Destroy target artifact."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Woodripper");
            pay(&mut t, P0, "1");
            let stone = t.battlefield(P1, "Mind Stone");
            let bear = t.battlefield(P1, "Grizzly Bears");
            // Another creature of P0's with fade counters: not "from this creature".
            let other = with_counters(&mut t, P0, "Woodripper", "fade", 2);
            assert!(
                refused(&mut t, P0, s, "destroy target artifact", &[ob(stone)]),
                "no fade counter on this Woodripper"
            );
            add_counters(&mut t, s, "fade", 2);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target artifact",
                stone,
                &[],
                &[bear],
            );
            has_counters(&t, s, &[("fade", 1)]);
            has_counters(&t, other, &[("fade", 2)]);
        }),
        ("Lux Cannon", || {
            // "{T}, Remove three charge counters from this artifact: Destroy target
            // permanent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lux Cannon");
            let land = t.battlefield(P1, "Forest");
            let bear = t.battlefield(P1, "Grizzly Bears");
            add_counters(&mut t, s, "charge", 2);
            // Another Cannon of P0's with three: not "from this artifact".
            let other = with_counters(&mut t, P0, "Lux Cannon", "charge", 3);
            assert!(
                refused(&mut t, P0, s, "destroy target permanent", &[ob(land)]),
                "two charge counters"
            );
            add_counters(&mut t, s, "charge", 1);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target permanent",
                land,
                &[bear],
                &[],
            );
            has_counters(&t, s, &[]);
            has_counters(&t, other, &[("charge", 3)]);
            assert!(is_tapped(&t, s));
        }),
        ("Earthblighter", || {
            // "{2}{B}, {T}, Sacrifice a Goblin: Destroy target land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Earthblighter");
            pay(&mut t, P0, "2B");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let target = t.battlefield(P1, "Island");
            let their_gob = t.battlefield(P1, "Raging Goblin");
            assert!(
                refused(&mut t, P0, s, "destroy target land", &[ob(target)]),
                "no Goblin"
            );
            let gob = t.battlefield(P0, "Raging Goblin");
            choose(&mut t, P0, &[gob]);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target land",
                target,
                &[],
                &[their_gob],
            );
            chose_among(&t, gob, &[gob], &[bear, s, their_gob]);
            in_yard(&t, gob, P0);
        }),
        ("Shivan Harvest", || {
            // "{1}{R}, Sacrifice a creature: Destroy target nonbasic land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shivan Harvest");
            pay(&mut t, P0, "1R");
            let mine = t.battlefield(P0, "Mind Stone");
            let target = t.battlefield(P1, "Strip Mine");
            let basic = t.battlefield(P1, "Island");
            assert!(
                refused(&mut t, P0, s, "nonbasic land", &[ob(target)]),
                "no creature"
            );
            let bear = t.battlefield(P0, "Grizzly Bears");
            let their_stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[bear]);
            destroys(
                &mut t,
                P0,
                s,
                "nonbasic land",
                target,
                &[],
                &[basic, their_stone],
            );
            chose_among(&t, bear, &[bear], &[mine]);
            in_yard(&t, bear, P0);
        }),
        ("Scarblade Elite", || {
            // "{T}, Exile an Assassin card from your graveyard: Destroy target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scarblade Elite");
            let other = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Royal Assassin");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "destroy target creature", &[ob(bear)]),
                "no Assassin card in P0's graveyard"
            );
            let ass = t.graveyard(P0, "Royal Assassin");
            choose(&mut t, P0, &[ass]);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target creature",
                bear,
                &[],
                &[stone],
            );
            chose_among(&t, ass, &[ass], &[other, theirs]);
            exiled(&t, ass);
            in_yard(&t, other, P0);
        }),
        ("Steelbane Hydra", || {
            // "{2}{G}, Remove a +1/+1 counter from this creature: Destroy target artifact
            // or enchantment."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Steelbane Hydra");
            pay(&mut t, P0, "2G2G");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bear = t.battlefield(P1, "Grizzly Bears");
            // Another creature of P0's with +1/+1 counters: not "from this creature".
            let other = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 2);
            assert!(
                refused(&mut t, P0, s, "destroy target artifact", &[ob(stone)]),
                "no counter on the Hydra"
            );
            add_counters(&mut t, s, "+1/+1", 3);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target artifact",
                stone,
                &[anthem],
                &[bear],
            );
            destroys(
                &mut t,
                P0,
                s,
                "destroy target artifact",
                anthem,
                &[],
                &[bear],
            );
            has_counters(&t, s, &[("+1/+1", 1)]);
            has_counters(&t, other, &[("+1/+1", 2)]);
        }),
        ("Quagmire Druid", || {
            // "{G}, {T}, Sacrifice a creature: Destroy target enchantment."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Quagmire Druid");
            pay(&mut t, P0, "G");
            let fodder = t.battlefield(P0, "Grizzly Bears");
            let mine = t.battlefield(P0, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[fodder]);
            destroys(&mut t, P0, s, "target enchantment", anthem, &[], &[stone]);
            chose_among(&t, fodder, &[fodder], &[mine]);
            in_yard(&t, fodder, P0);
        }),
        ("Keldon Arsonist", || {
            // "{1}, Sacrifice two lands: Destroy target land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Keldon Arsonist");
            t.g.player_mut(P0).mana_pool.add(Mana::new(ManaType::C));
            let f = t.battlefield(P0, "Forest");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let target = t.battlefield(P1, "Island");
            assert!(
                refused(&mut t, P0, s, "destroy target land", &[ob(target)]),
                "one land"
            );
            let i = t.battlefield(P0, "Island");
            let their_bear = t.battlefield(P1, "Grizzly Bears");
            choose(&mut t, P0, &[f, i]);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target land",
                target,
                &[],
                &[their_bear],
            );
            chose_among(&t, f, &[f, i], &[bear, target]);
            in_yard(&t, f, P0);
            in_yard(&t, i, P0);
        }),
        ("Miracle Worker", || {
            // "{T}: Destroy target Aura attached to a creature you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Miracle Worker");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let aura = t.battlefield(P1, "Pacifism");
            attach(&mut t, aura, bear);
            let their_bear = t.battlefield(P1, "Grizzly Bears");
            let their_aura = t.battlefield(P1, "Pacifism");
            attach(&mut t, their_aura, their_bear);
            let land = t.battlefield(P0, "Forest");
            let growth = t.battlefield(P0, "Wild Growth");
            attach(&mut t, growth, land);
            // An Equipment attached to a creature P0 controls isn't an Aura.
            let sword = t.battlefield(P0, "Bonesplitter");
            attach(&mut t, sword, bear);
            destroys(
                &mut t,
                P0,
                s,
                "attached to a creature you control",
                aura,
                &[],
                &[their_aura, growth, sword],
            );
        }),
        ("Shinewend", || {
            // "{1}{W}, Remove a +1/+1 counter from this creature: Destroy target
            // enchantment."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shinewend");
            pay(&mut t, P0, "1W");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let stone = t.battlefield(P1, "Mind Stone");
            let other = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            assert!(
                refused(&mut t, P0, s, "target enchantment", &[ob(anthem)]),
                "no counter on Shinewend"
            );
            add_counters(&mut t, s, "+1/+1", 2);
            destroys(&mut t, P0, s, "target enchantment", anthem, &[], &[stone]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            has_counters(&t, other, &[("+1/+1", 1)]);
        }),
        ("Attrition", || {
            // "{B}, Sacrifice a creature: Destroy target nonblack creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Attrition");
            pay(&mut t, P0, "B");
            let mine = t.battlefield(P0, "Mind Stone");
            let target = t.battlefield(P1, "Grizzly Bears");
            let black = t.battlefield(P1, "Walking Corpse");
            assert!(
                refused(&mut t, P0, s, "nonblack", &[ob(target)]),
                "no creature to sacrifice"
            );
            let fodder = t.battlefield(P0, "Llanowar Elves");
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[fodder]);
            destroys(&mut t, P0, s, "nonblack", target, &[], &[black, stone]);
            chose_among(&t, fodder, &[fodder], &[mine, black]);
            in_yard(&t, fodder, P0);
        }),
        ("Krark-Clan Engineers", || {
            // "{R}, Sacrifice two artifacts: Destroy target artifact."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Krark-Clan Engineers");
            pay(&mut t, P0, "R");
            let a = t.battlefield(P0, "Mind Stone");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let target = t.battlefield(P1, "Mind Stone");
            let their_bear = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "destroy target artifact", &[ob(target)]),
                "one artifact"
            );
            let b = t.battlefield(P0, "Sol Ring");
            choose(&mut t, P0, &[a, b]);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target artifact",
                target,
                &[],
                &[their_bear],
            );
            chose_among(&t, a, &[a, b], &[bear, s, target]);
            in_yard(&t, a, P0);
            in_yard(&t, b, P0);
        }),
        ("Hopeful Initiate", || {
            // "{2}{W}, Remove two +1/+1 counters from among creatures you control: Destroy
            // target artifact or enchantment."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Hopeful Initiate", "+1/+1", 1);
            pay(&mut t, P0, "2W");
            let theirs = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 2);
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let stone = t.battlefield(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "destroy target", &[ob(anthem)]),
                "one counter among P0's creatures"
            );
            let bear = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            destroys(&mut t, P0, s, "destroy target", anthem, &[stone], &[theirs]);
            no_counters(&t, &[s, bear]);
            has_counters(&t, theirs, &[("+1/+1", 2)]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_destroy_timing_restrictions() {
    cr!("602.2", "602.5", "701.8a");
    let rows: &[Row] = &[
        ("King's Assassin", || {
            // "{T}: Destroy target tapped creature. Activate only during your turn, before
            // attackers are declared."
            let mut t = TestGame::new(2);
            let a1 = t.battlefield(P0, "King's Assassin");
            let a2 = t.battlefield(P0, "King's Assassin");
            let att = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            tap_all(&mut t, &[x, y, stone]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, a1, "destroy target tapped", &[ob(x)]),
                "not P0's turn"
            );
            p0_main(&mut t);
            destroys(
                &mut t,
                P0,
                a1,
                "destroy target tapped",
                x,
                &[y],
                &[idle, stone],
            );
            attacking(&mut t, &[att]);
            assert!(
                refused(&mut t, P0, a2, "destroy target tapped", &[ob(y)]),
                "attackers declared"
            );
            kept(&t, &[y]);
        }),
        ("Stone Catapult", || {
            // "{T}: Destroy target tapped nonblack creature. Activate only during your
            // turn, before attackers are declared."
            ruling!(
                "Stone Catapult",
                "the ability can only be activated before the beginning of the declare attackers step"
            );
            let mut t = TestGame::new(2);
            let c1 = t.battlefield(P0, "Stone Catapult");
            let c2 = t.battlefield(P0, "Stone Catapult");
            let target = t.battlefield(P1, "Grizzly Bears");
            let black = t.battlefield(P1, "Walking Corpse");
            let later = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            tap_all(&mut t, &[target, black, later, stone]);
            let untapped = t.battlefield(P1, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, c1, "tapped nonblack", &[ob(target)]),
                "not P0's turn"
            );
            t.set_step(P0, Step::BeginningOfCombat);
            destroys(
                &mut t,
                P0,
                c1,
                "tapped nonblack",
                target,
                &[later],
                &[black, untapped, stone],
            );
            t.set_step(P0, Step::DeclareAttackers);
            assert!(
                refused(&mut t, P0, c2, "tapped nonblack", &[ob(later)]),
                "the declare attackers step has begun"
            );
            // An additional combat phase's beginning of combat isn't before the first
            // declare attackers step.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Stone Catapult");
            let att = t.battlefield(P0, "Grizzly Bears");
            let target = t.battlefield(P1, "Grizzly Bears");
            tap1(&mut t, target);
            t.lands(P0, "Mountain", 4);
            attacking(&mut t, &[att]);
            t.advance_to(P0, Step::PostcombatMain);
            let ra = t.hand(P0, "Relentless Assault");
            t.cast(P0, ra).go();
            t.resolve_all();
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(
                refused(&mut t, P0, c, "tapped nonblack", &[ob(target)]),
                "the second combat phase"
            );
            kept(&t, &[target]);
        }),
        ("Gate to Phyrexia", || {
            // "Sacrifice a creature: Destroy target artifact. Activate only during your
            // upkeep and only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gate to Phyrexia");
            let f1 = t.battlefield(P0, "Grizzly Bears");
            let f2 = t.battlefield(P0, "Grizzly Bears");
            let mine = t.battlefield(P0, "Mind Stone");
            let land = t.battlefield(P0, "Forest");
            let a1 = t.battlefield(P1, "Mind Stone");
            let a2 = t.battlefield(P1, "Sol Ring");
            let bear = t.battlefield(P1, "Grizzly Bears");
            choose(&mut t, P0, &[f1]);
            assert!(
                refused(&mut t, P0, s, "destroy target artifact", &[ob(a1)]),
                "P0's main phase"
            );
            t.set_step(P1, Step::Upkeep);
            choose(&mut t, P0, &[f1]);
            assert!(
                refused(&mut t, P0, s, "destroy target artifact", &[ob(a1)]),
                "P1's upkeep"
            );
            t.set_step(P0, Step::Upkeep);
            choose(&mut t, P0, &[f1]);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target artifact",
                a1,
                &[a2, mine],
                &[bear],
            );
            chose_among(&t, f1, &[f1, f2], &[mine, land, bear]);
            in_yard(&t, f1, P0);
            choose(&mut t, P0, &[f2]);
            assert!(
                refused(&mut t, P0, s, "destroy target artifact", &[ob(a2)]),
                "once each turn"
            );
            kept(&t, &[f2, a2]);
            // P0's next upkeep: once again.
            next_turn(&mut t);
            upkeep_of(&mut t, P0);
            choose(&mut t, P0, &[f2]);
            destroys(
                &mut t,
                P0,
                s,
                "destroy target artifact",
                a2,
                &[mine],
                &[bear],
            );
            in_yard(&t, f2, P0);
        }),
    ];
    run_rows(rows);
}
