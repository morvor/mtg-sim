//! verified-gap-2 (chunk E): activated abilities that regenerate a permanent (target, this
//! creature, enchanted creature), and abilities that destroy with "it can't be regenerated"
//! or make a creature unable to be regenerated. Each regeneration row (through `regen`)
//! checks the shield: lethal damage doesn't destroy the creature, which becomes tapped, has
//! its damage removed and is removed from combat (CR 701.19c); it's used up; it ends with the
//! turn; "can't be regenerated" defeats it; with the decoys of each target restriction not
//! offered, each cost (with a decoy for its filter) and each activation restriction.

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vg2e_regenerate_target() {
    cr!("602.2", "701.19a", "701.19c", "704.5g", "115.1c", "514.2");
    let rows: &[Row] = &[
        ("Yavimaya Hollow", || {
            // "{G}, {T}: Regenerate target creature." (Ragnar, Niall Silvain: the same
            // structure.) P1's creature can be targeted; a noncreature can't.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Yavimaya Hollow");
                    pay(t, P0, "G");
                    let who = t.battlefield(P0, "Hill Giant");
                    let theirs = t.battlefield(P1, "Grizzly Bears");
                    let stone = t.battlefield(P0, "Mind Stone");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![theirs],
                        decoys: vec![stone, src],
                    }
                },
                "regenerate target creature",
            );
        }),
        ("Tel-Jilad Lifebreather", || {
            // "{G}, {T}, Sacrifice a Forest: Regenerate target creature." (Village Elder: the
            // same structure.) A Plains and P1's Forest can't be sacrificed.
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Tel-Jilad Lifebreather");
                    pay(t, P0, "G");
                    let f = t.battlefield(P0, "Forest");
                    t.battlefield(P0, "Plains");
                    t.battlefield(P1, "Forest");
                    choose(t, P0, &[f]);
                    let who = t.battlefield(P0, "Hill Giant");
                    let stone = t.battlefield(P0, "Mind Stone");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![],
                        decoys: vec![stone],
                    }
                },
                "sacrifice a forest",
            );
            let f = t.g.player(P0).graveyard[0];
            assert_eq!(t.obj_now(f).chars.name, "Forest", "sacrificed");
            let plains = t.named_on_battlefield("Plains")[0];
            let theirs = t
                .named_on_battlefield("Forest")
                .into_iter()
                .find(|id| t.obj_now(*id).controller == P1)
                .unwrap();
            chose_among_moved(&t, f, &[], &[plains, theirs]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Tel-Jilad Lifebreather");
            t.battlefield(P0, "Elvish Mystic");
            t.battlefield(P0, "Plains");
            t.battlefield(P1, "Forest");
            assert!(
                refused(&mut t, P0, src, "sacrifice a forest", &[ob(src)]),
                "no Forest"
            );
        }),
        ("Metallurgeon", || {
            // "{W}, {T}: Regenerate target artifact." (Loxodon Mender: the same structure.) A
            // noncreature artifact is offered; a creature that isn't an artifact isn't.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Metallurgeon");
                    pay(t, P0, "W");
                    let who = t.battlefield(P0, "Su-Chi");
                    let stone = t.battlefield(P1, "Mind Stone");
                    let bears = t.battlefield(P0, "Grizzly Bears");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![stone, src],
                        decoys: vec![bears],
                    }
                },
                "regenerate target artifact",
            );
        }),
        ("Rushwood Herbalist", || {
            // "{G}, {T}, Discard a card: Regenerate target creature." (Medicine Bag: the
            // same structure.) Refused with an empty hand.
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Rushwood Herbalist");
                    pay(t, P0, "G");
                    t.hand(P0, "Shock");
                    let who = t.battlefield(P0, "Hill Giant");
                    let stone = t.battlefield(P0, "Mind Stone");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![],
                        decoys: vec![stone],
                    }
                },
                "discard a card",
            );
            assert!(t.in_graveyard(P0, "Shock"), "discarded");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Rushwood Herbalist");
            pay(&mut t, P0, "G");
            t.hand(P1, "Shock");
            assert!(
                refused(&mut t, P0, src, "discard a card", &[ob(src)]),
                "no card"
            );
        }),
        ("Swarmyard", || {
            // "{T}: Regenerate target Insect, Rat, Spider, or Squirrel." Each of the four is
            // offered and regenerated in turn; a Bear isn't offered.
            for (who, others) in [
                (
                    "Nantuko Husk",
                    ["Typhoid Rats", "Giant Spider", "Squirrel Mob"],
                ),
                (
                    "Typhoid Rats",
                    ["Nantuko Husk", "Giant Spider", "Squirrel Mob"],
                ),
                (
                    "Giant Spider",
                    ["Nantuko Husk", "Typhoid Rats", "Squirrel Mob"],
                ),
                (
                    "Squirrel Mob",
                    ["Nantuko Husk", "Typhoid Rats", "Giant Spider"],
                ),
            ] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Swarmyard");
                let w = t.battlefield(P0, who);
                let o: Vec<ObjectId> = others.iter().map(|n| t.battlefield(P1, n)).collect();
                let bears = t.battlefield(P0, "Grizzly Bears");
                act(&mut t, P0, src, "regenerate target", &[ob(w)]).unwrap();
                offers(&t, P0, &[w], &[bears]);
                offers(&t, P0, &o, &[src]);
                t.resolve_all();
                assert!(!destroy(&mut t, w, false), "{who} regenerated");
                assert!(is_tapped(&t, w));
            }
            regen(
                |t| {
                    let src = t.battlefield(P0, "Swarmyard");
                    let who = t.battlefield(P0, "Giant Spider");
                    let bears = t.battlefield(P0, "Grizzly Bears");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![],
                        decoys: vec![bears],
                    }
                },
                "regenerate target",
            );
        }),
        ("Fanatical Devotion", || {
            // "Sacrifice a creature: Regenerate target creature." The noncreature can't be
            // sacrificed.
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Fanatical Devotion");
                    let fodder = t.battlefield(P0, "Grizzly Bears");
                    t.battlefield(P0, "Mind Stone");
                    choose(t, P0, &[fodder]);
                    let who = t.battlefield(P0, "Hill Giant");
                    let ring = t.battlefield(P1, "Sol Ring");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![],
                        decoys: vec![ring],
                    }
                },
                "sacrifice a creature",
            );
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "sacrificed");
            let b = t.g.player(P0).graveyard[0];
            let stone = t.named_on_battlefield("Mind Stone")[0];
            chose_among_moved(&t, b, &[], &[stone]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Fanatical Devotion");
            t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, src, "sacrifice a creature", &[ob(theirs)]),
                "no creature of P0's"
            );
        }),
        ("Clockwork Gnomes", || {
            // "{3}, {T}: Regenerate target artifact creature." A creature that isn't an
            // artifact and an artifact that isn't a creature aren't offered.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Clockwork Gnomes");
                    pay(t, P0, "3");
                    let who = t.battlefield(P0, "Su-Chi");
                    let bears = t.battlefield(P0, "Grizzly Bears");
                    let stone = t.battlefield(P0, "Mind Stone");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![src],
                        decoys: vec![bears, stone],
                    }
                },
                "regenerate target artifact creature",
            );
        }),
        ("Jhoira's Toolbox", || {
            // "{2}: Regenerate target artifact creature."
            regen(
                |t| {
                    let src = t.battlefield(P0, "Jhoira's Toolbox");
                    pay(t, P0, "2");
                    let who = t.battlefield(P0, "Su-Chi");
                    let bears = t.battlefield(P0, "Grizzly Bears");
                    let stone = t.battlefield(P0, "Mind Stone");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![src],
                        decoys: vec![bears, stone],
                    }
                },
                "regenerate target artifact creature",
            );
        }),
        ("Horror of Horrors", || {
            // "Sacrifice a Swamp: Regenerate target black creature." A green creature and a
            // black noncreature (an enchantment) aren't offered; a Plains and P1's Swamp
            // can't be sacrificed.
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Horror of Horrors");
                    let s = t.battlefield(P0, "Swamp");
                    t.battlefield(P0, "Plains");
                    t.battlefield(P1, "Swamp");
                    choose(t, P0, &[s]);
                    let who = t.battlefield(P0, "Walking Corpse");
                    let theirs = t.battlefield(P1, "Bog Wraith");
                    let bears = t.battlefield(P0, "Grizzly Bears");
                    let arena = t.battlefield(P0, "Phyrexian Arena");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![theirs],
                        decoys: vec![bears, arena],
                    }
                },
                "sacrifice a swamp",
            );
            let s = t.g.player(P0).graveyard[0];
            assert_eq!(t.obj_now(s).chars.name, "Swamp", "sacrificed");
            let plains = t.named_on_battlefield("Plains")[0];
            let theirs = t.named_on_battlefield("Swamp")[0];
            chose_among_moved(&t, s, &[], &[plains, theirs]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Horror of Horrors");
            t.battlefield(P0, "Plains");
            t.battlefield(P1, "Swamp");
            let c = t.battlefield(P0, "Walking Corpse");
            assert!(
                refused(&mut t, P0, src, "sacrifice a swamp", &[ob(c)]),
                "no Swamp"
            );
        }),
        ("Elephant Graveyard", || {
            // "{T}: Regenerate target Elephant." A non-Elephant isn't offered.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Elephant Graveyard");
                    let who = t.battlefield(P0, "Trained Armodon");
                    let theirs = t.battlefield(P1, "Trained Armodon");
                    let bears = t.battlefield(P0, "Grizzly Bears");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![theirs],
                        decoys: vec![bears],
                    }
                },
                "regenerate target elephant",
            );
        }),
        ("Herbal Poultice", || {
            // "{3}, Sacrifice this artifact: Regenerate target creature."
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Herbal Poultice");
                    pay(t, P0, "3");
                    let who = t.battlefield(P0, "Hill Giant");
                    let stone = t.battlefield(P0, "Mind Stone");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![],
                        decoys: vec![stone, src],
                    }
                },
                "regenerate target creature",
            );
            assert!(t.in_graveyard(P0, "Herbal Poultice"), "sacrificed");
        }),
        ("Mad Auntie", || {
            // "{T}: Regenerate another target Goblin." Not itself; another Mad Auntie is
            // offered; a non-Goblin isn't.
            ruling!("Mad Auntie", "It can target a different Mad Auntie.");
            regen(
                |t| {
                    let src = t.battlefield(P0, "Mad Auntie");
                    let who = t.battlefield(P0, "Goblin Piker");
                    let other = t.battlefield(P0, "Mad Auntie");
                    let bears = t.battlefield(P0, "Grizzly Bears");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![other],
                        decoys: vec![src, bears],
                    }
                },
                "another target goblin",
            );
        }),
        ("Ezuri, Renegade Leader", || {
            // "{G}: Regenerate another target Elf." Not Ezuri itself; a non-Elf isn't
            // offered.
            ruling!(
                "Ezuri, Renegade Leader",
                "Ezuri's first ability can't affect itself"
            );
            regen(
                |t| {
                    let src = t.battlefield(P0, "Ezuri, Renegade Leader");
                    pay(t, P0, "G");
                    let who = t.battlefield(P0, "Elvish Warrior");
                    let theirs = t.battlefield(P1, "Llanowar Elves");
                    let bears = t.battlefield(P0, "Grizzly Bears");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![theirs],
                        decoys: vec![src, bears],
                    }
                },
                "another target elf",
            );
        }),
        ("Sporeback Troll", || {
            // "{1}{G}: Regenerate target creature with a +1/+1 counter on it." Without a
            // counter, with a -1/-1 counter, or a noncreature with a +1/+1 counter: not
            // offered.
            regen(
                |t| {
                    let src = with_counters(t, P0, "Sporeback Troll", "+1/+1", 2);
                    pay(t, P0, "1G");
                    let who = with_counters(t, P0, "Hill Giant", "+1/+1", 1);
                    let plain = t.battlefield(P0, "Hill Giant");
                    let minus = with_counters(t, P0, "Craw Wurm", "-1/-1", 1);
                    let stone = with_counters(t, P0, "Mind Stone", "+1/+1", 1);
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![src],
                        decoys: vec![plain, minus, stone],
                    }
                },
                "with a +1/+1 counter",
            );
        }),
        ("Vital Splicer", || {
            // "{1}: Regenerate target Golem you control." P1's Golem and P0's non-Golem
            // aren't offered.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Vital Splicer");
                    pay(t, P0, "1");
                    let who = t.battlefield(P0, "Iron Golem");
                    let theirs = t.battlefield(P1, "Iron Golem");
                    let bears = t.battlefield(P0, "Grizzly Bears");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![],
                        decoys: vec![theirs, bears, src],
                    }
                },
                "golem you control",
            );
        }),
        ("Accursed Duneyard", || {
            // "{2}, {T}: Regenerate target Shade, Skeleton, Specter, Spirit, Vampire, Wraith,
            // or Zombie." Each of the seven is offered; a Bear isn't.
            let kinds = [
                "Shade of Trokair",
                "Drudge Skeletons",
                "Hypnotic Specter",
                "Accursed Spirit",
                "Sengir Vampire",
                "Bog Wraith",
                "Walking Corpse",
            ];
            for who in kinds {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Accursed Duneyard");
                pay(&mut t, P0, "2");
                let w = t.battlefield(P0, who);
                let bears = t.battlefield(P0, "Grizzly Bears");
                act(&mut t, P0, src, "regenerate target", &[ob(w)]).unwrap();
                offers(&t, P0, &[w], &[bears]);
                t.resolve_all();
                assert!(!destroy(&mut t, w, false), "{who} regenerated");
                assert!(is_tapped(&t, w));
            }
            regen(
                |t| {
                    let src = t.battlefield(P0, "Accursed Duneyard");
                    pay(t, P0, "2");
                    let who = t.battlefield(P0, "Bog Wraith");
                    let bears = t.battlefield(P0, "Grizzly Bears");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![],
                        decoys: vec![bears],
                    }
                },
                "regenerate target",
            );
        }),
        ("Trolls of Tel-Jilad", || {
            // "{1}{G}: Regenerate target green creature." A red creature and a green
            // noncreature (an enchantment) aren't offered.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Trolls of Tel-Jilad");
                    pay(t, P0, "1G");
                    let who = t.battlefield(P0, "Craw Wurm");
                    let theirs = t.battlefield(P1, "Grizzly Bears");
                    let giant = t.battlefield(P0, "Hill Giant");
                    let library = t.battlefield(P0, "Sylvan Library");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![theirs, src],
                        decoys: vec![giant, library],
                    }
                },
                "green creature",
            );
        }),
        ("Savage Thallid", || {
            // "Sacrifice a Saproling: Regenerate target Fungus." A non-Fungus isn't offered;
            // a creature that isn't a Saproling can't be sacrificed.
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Savage Thallid");
                    let sap = t.battlefield(P0, "Saproling");
                    t.battlefield(P0, "Grizzly Bears");
                    t.battlefield(P1, "Saproling");
                    choose(t, P0, &[sap]);
                    let who = t.battlefield(P0, "Thallid");
                    let giant = t.battlefield(P0, "Hill Giant");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![src],
                        decoys: vec![giant],
                    }
                },
                "sacrifice a saproling",
            );
            assert_eq!(
                t.named_on_battlefield("Saproling").len(),
                1,
                "P0's Saproling sacrificed, P1's left"
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Savage Thallid");
            let sap = t.battlefield(P0, "Saproling");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Saproling");
            choose(&mut t, P0, &[sap]);
            run(&mut t, P0, src, "sacrifice a saproling", &[ob(src)]);
            chose_among_moved(&t, sap, &[sap], &[bears, theirs, src]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Savage Thallid");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Saproling");
            assert!(
                refused(&mut t, P0, src, "saproling", &[ob(src)]),
                "no Saproling"
            );
        }),
        ("Suture Spirit", || {
            // "{W/B}{W/B}{W/B}: Regenerate target creature." Paid with white, black, or both.
            for lands in ["WWW", "BBB", "WBW"] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Suture Spirit");
                let paid = pay(&mut t, P0, lands);
                let w = t.battlefield(P1, "Hill Giant");
                run(&mut t, P0, src, "regenerate target creature", &[ob(w)]);
                assert!(all_tapped(&t, &paid), "{lands}");
                assert!(!destroy(&mut t, w, false), "regenerated");
            }
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Suture Spirit");
            pay(&mut t, P0, "WWU");
            let w = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, src, "regenerate", &[ob(w)]),
                "blue can't pay"
            );
            regen(
                |t| {
                    let src = t.battlefield(P0, "Suture Spirit");
                    pay(t, P0, "WBB");
                    let who = t.battlefield(P0, "Hill Giant");
                    let stone = t.battlefield(P0, "Mind Stone");
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: true,
                        also: vec![src],
                        decoys: vec![stone],
                    }
                },
                "regenerate target creature",
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_regenerate_self_or_enchanted() {
    cr!("602.2", "701.19a", "701.19c", "704.5g", "514.2");
    let rows: &[Row] = &[
        ("Scavenging Ghoul", || {
            // "Remove a corpse counter from this creature: Regenerate this creature." (Feral
            // Thallid: the same structure.) Refused with the counters on another permanent.
            let t = regen(
                |t| {
                    let src = with_counters(t, P0, "Scavenging Ghoul", "corpse", 2);
                    Regen {
                        p: P0,
                        src,
                        who: src,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "remove a corpse counter",
            );
            let g = t.g.player(P0).graveyard[0];
            assert_eq!(t.obj_now(g).chars.name, "Scavenging Ghoul");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Scavenging Ghoul");
            let other = with_counters(&mut t, P0, "Scavenging Ghoul", "corpse", 3);
            assert!(
                refused(&mut t, P0, src, "remove a corpse", &[]),
                "on the other one"
            );
            add_counters(&mut t, src, "corpse", 2);
            run(&mut t, P0, src, "remove a corpse", &[]);
            has_counters(&t, src, &[("corpse", 1)]);
            has_counters(&t, other, &[("corpse", 3)]);
        }),
        ("Numai Outcast", || {
            // "{B}, Pay 5 life: Regenerate this creature." (Sentry of the Underworld: the
            // same structure.) At 4 life it can't be paid.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Numai Outcast");
                    pay(t, P0, "B");
                    Regen {
                        p: P0,
                        src,
                        who: src,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "pay 5 life",
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Numai Outcast");
            pay(&mut t, P0, "B");
            t.g.players[0].life = 4;
            assert!(refused(&mut t, P0, src, "pay 5 life", &[]), "4 life");
            t.g.players[0].life = 5;
            run(&mut t, P0, src, "pay 5 life", &[]);
            assert_eq!(t.life(P0), 0, "paid 5 life");
        }),
        ("Zombie Musher", || {
            // "{S}: Regenerate this creature." (Rimebound Dead: the same structure.) Mana
            // from a snow Swamp pays; from a Swamp that isn't snow it can't.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Zombie Musher");
                    t.battlefield(P0, "Snow-Covered Swamp");
                    Regen {
                        p: P0,
                        src,
                        who: src,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "regenerate ~",
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Zombie Musher");
            t.battlefield(P0, "Swamp");
            assert!(refused(&mut t, P0, src, "regenerate", &[]), "no snow mana");
        }),
        ("Krosan Avenger", || {
            // "Threshold — {1}{G}: Regenerate this creature. Activate only if there are seven
            // or more cards in your graveyard." Six (and seven in P1's): refused.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Krosan Avenger");
                    pay(t, P0, "1G");
                    fill_yard(t, P0, 7);
                    Regen {
                        p: P0,
                        src,
                        who: src,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "regenerate ~",
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Krosan Avenger");
            pay(&mut t, P0, "1G");
            fill_yard(&mut t, P0, 6);
            fill_yard(&mut t, P1, 7);
            assert!(refused(&mut t, P0, src, "regenerate", &[]), "six");
            fill_yard(&mut t, P0, 1);
            assert!(!refused(&mut t, P0, src, "regenerate", &[]), "seven");
        }),
        ("Odious Trow", || {
            // "{1}{B/G}: Regenerate this creature." Black or green pays the hybrid.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Odious Trow");
                    pay(t, P0, "1B");
                    Regen {
                        p: P0,
                        src,
                        who: src,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "regenerate ~",
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Odious Trow");
            let paid = pay(&mut t, P0, "1G");
            run(&mut t, P0, src, "regenerate", &[]);
            assert!(all_tapped(&t, &paid), "green pays");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Odious Trow");
            pay(&mut t, P0, "1R");
            assert!(refused(&mut t, P0, src, "regenerate", &[]), "red can't");
        }),
        ("Woodwraith Strangler", || {
            // "Exile a creature card from your graveyard: Regenerate this creature." A
            // noncreature card and P1's creature card can't be exiled.
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Woodwraith Strangler");
                    let card = t.graveyard(P0, "Grizzly Bears");
                    t.graveyard(P0, "Shock");
                    t.graveyard(P1, "Hill Giant");
                    choose(t, P0, &[card]);
                    Regen {
                        p: P0,
                        src,
                        who: src,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "exile a creature card",
            );
            assert!(t.in_exile("Grizzly Bears"), "exiled");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Woodwraith Strangler");
            let card = t.graveyard(P0, "Grizzly Bears");
            let shock = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Hill Giant");
            choose(&mut t, P0, &[card]);
            run(&mut t, P0, src, "exile a creature card", &[]);
            chose_among_moved(&t, card, &[card], &[shock, theirs]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Woodwraith Strangler");
            t.graveyard(P0, "Shock");
            t.graveyard(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, src, "exile a creature", &[]),
                "none of P0's"
            );
        }),
        ("Uktabi Wildcats", || {
            // "{G}, Sacrifice a Forest: Regenerate this creature." (It's */* for the Forests
            // P0 controls.) A Plains can't be sacrificed.
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Uktabi Wildcats");
                    t.lands(P0, "Forest", 3);
                    t.battlefield(P0, "Plains");
                    Regen {
                        p: P0,
                        src,
                        who: src,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "sacrifice a forest",
            );
            assert_eq!(
                t.g.player(P0)
                    .graveyard
                    .iter()
                    .filter(|c| t.obj_now(**c).chars.name == "Forest")
                    .count(),
                1,
                "one Forest sacrificed"
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Uktabi Wildcats");
            t.battlefield(P0, "Elvish Mystic");
            t.battlefield(P0, "Plains");
            t.battlefield(P1, "Forest");
            assert!(
                refused(&mut t, P0, src, "sacrifice a forest", &[]),
                "no Forest of P0's"
            );
            let f = t.battlefield(P0, "Forest");
            assert_eq!(t.pt(src), (1, 1), "*/* for P0's one Forest");
            run(&mut t, P0, src, "sacrifice a forest", &[]);
            assert!(
                t.in_graveyard(P0, "Forest"),
                "the Forest that paid {{G}} sacrificed"
            );
            let _ = f;
        }),
        ("Rootwater Alligator", || {
            // "Sacrifice a Forest: Regenerate this creature." A Plains and P1's Forest can't
            // be sacrificed.
            regen(
                |t| {
                    let src = t.battlefield(P0, "Rootwater Alligator");
                    let f = t.battlefield(P0, "Forest");
                    choose(t, P0, &[f]);
                    t.battlefield(P0, "Plains");
                    t.battlefield(P1, "Forest");
                    Regen {
                        p: P0,
                        src,
                        who: src,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "sacrifice a forest",
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Rootwater Alligator");
            let plains = t.battlefield(P0, "Plains");
            let theirs = t.battlefield(P1, "Forest");
            assert!(
                refused(&mut t, P0, src, "sacrifice a forest", &[]),
                "no Forest of P0's"
            );
            let f = t.battlefield(P0, "Forest");
            choose(&mut t, P0, &[f]);
            run(&mut t, P0, src, "sacrifice a forest", &[]);
            chose_among_moved(&t, f, &[f], &[plains, theirs]);
        }),
        ("Sea Troll", || {
            // "{U}: Regenerate this creature. Activate only if this creature blocked or was
            // blocked by a blue creature this turn." Each half; blocked by a creature that
            // isn't blue, or before any block: refused; the next turn: refused.
            let mut t = TestGame::new(2);
            let troll = t.battlefield(P0, "Sea Troll");
            pay(&mut t, P0, "UU");
            let b = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, troll, "regenerate", &[]),
                "no block yet"
            );
            blocked(&mut t, &[troll], &[(b, troll)]);
            assert!(
                refused(&mut t, P0, troll, "regenerate", &[]),
                "blocked by green"
            );
            let mut t = TestGame::new(2);
            let troll = t.battlefield(P0, "Sea Troll");
            pay(&mut t, P0, "U");
            let b = t.battlefield(P1, "Wind Drake");
            blocked(&mut t, &[troll], &[(b, troll)]);
            run(&mut t, P0, troll, "regenerate", &[]);
            fight_out(&mut t);
            assert!(
                t.on_battlefield(troll),
                "was blocked by a blue creature: regenerated"
            );
            assert!(is_tapped(&t, troll));
            let mut t = TestGame::new(2);
            let troll = t.battlefield(P0, "Sea Troll");
            pay(&mut t, P0, "UU");
            let a = t.battlefield(P1, "Coral Merfolk");
            p0_blocks(&mut t, &[a], &[(troll, a)]);
            run(&mut t, P0, troll, "regenerate", &[]);
            assert!(
                !is_tapped(&t, troll) && in_combat(&t, troll),
                "blocking, untapped"
            );
            let g = p1_source(&mut t);
            hit(&mut t, g, ob(troll), 1);
            assert!(
                t.on_battlefield(troll),
                "blocked a blue creature: regenerated"
            );
            assert!(is_tapped(&t, troll), "tapped");
            assert_eq!(t.obj_now(troll).damage, 0, "damage removed");
            assert!(!in_combat(&t, troll), "removed from combat");
            t.advance_to(P0, Step::Upkeep);
            assert!(
                refused(&mut t, P0, troll, "regenerate", &[]),
                "not the next turn"
            );
        }),
        ("Fortitude", || {
            // "Sacrifice a Forest: Regenerate enchanted creature." A Plains and P1's Forest
            // can't be sacrificed; another creature isn't regenerated.
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Fortitude");
                    let who = t.battlefield(P0, "Hill Giant");
                    attach(t, src, who);
                    let f = t.battlefield(P0, "Forest");
                    t.battlefield(P0, "Plains");
                    t.battlefield(P1, "Forest");
                    choose(t, P0, &[f]);
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "sacrifice a forest",
            );
            let f =
                t.g.player(P0)
                    .graveyard
                    .iter()
                    .copied()
                    .find(|c| t.obj_now(*c).chars.name == "Forest")
                    .expect("sacrificed");
            let plains = t.named_on_battlefield("Plains")[0];
            chose_among_moved(&t, f, &[], &[plains]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Fortitude");
            let who = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Craw Wurm");
            attach(&mut t, src, who);
            t.battlefield(P0, "Forest");
            run(&mut t, P0, src, "sacrifice a forest", &[]);
            assert!(destroy(&mut t, other, false), "only the enchanted creature");
            assert!(!destroy(&mut t, who, false), "regenerated");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Fortitude");
            let who = t.battlefield(P0, "Hill Giant");
            attach(&mut t, src, who);
            t.battlefield(P0, "Plains");
            t.battlefield(P1, "Forest");
            assert!(
                refused(&mut t, P0, src, "sacrifice a forest", &[]),
                "no Forest of P0's"
            );
        }),
        ("Dark Privilege", || {
            // "Enchanted creature gets +1/+1. Sacrifice a creature: Regenerate enchanted
            // creature." The noncreature can't be sacrificed.
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Dark Privilege");
                    let who = t.battlefield(P0, "Hill Giant");
                    attach(t, src, who);
                    let fodder = t.battlefield(P0, "Grizzly Bears");
                    t.battlefield(P0, "Mind Stone");
                    choose(t, P0, &[fodder]);
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "sacrifice a creature",
            );
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "sacrificed");
            let b =
                t.g.player(P0)
                    .graveyard
                    .iter()
                    .copied()
                    .find(|c| t.obj_now(*c).chars.name == "Grizzly Bears")
                    .unwrap();
            let stone = t.named_on_battlefield("Mind Stone")[0];
            chose_among_moved(&t, b, &[], &[stone]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Dark Privilege");
            let who = t.battlefield(P0, "Hill Giant");
            attach(&mut t, src, who);
            assert_eq!(t.pt(who), (4, 4), "+1/+1");
            let other = t.battlefield(P0, "Craw Wurm");
            choose(&mut t, P0, &[other]);
            run(&mut t, P0, src, "sacrifice a creature", &[]);
            assert!(
                !destroy(&mut t, who, false),
                "the enchanted creature regenerated"
            );
        }),
        ("Soul Channeling", || {
            // "Pay 2 life: Regenerate enchanted creature." P0 pays; another creature isn't
            // regenerated; enchanting P1's creature, P0 still pays and it regenerates.
            let t = regen(
                |t| {
                    let src = t.battlefield(P0, "Soul Channeling");
                    let who = t.battlefield(P0, "Hill Giant");
                    attach(t, src, who);
                    Regen {
                        p: P0,
                        src,
                        who,
                        target: false,
                        also: vec![],
                        decoys: vec![],
                    }
                },
                "pay 2 life",
            );
            assert_eq!(t.life(P0), 18, "P0 paid 2 life");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Soul Channeling");
            let who = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Craw Wurm");
            attach(&mut t, src, who);
            run(&mut t, P0, src, "pay 2 life", &[]);
            assert!(destroy(&mut t, other, false), "only the enchanted creature");
            assert!(!destroy(&mut t, who, false), "regenerated");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Soul Channeling");
            let who = t.battlefield(P1, "Hill Giant");
            attach(&mut t, src, who);
            run(&mut t, P0, src, "pay 2 life", &[]);
            lives(&t, &[18, 20]);
            assert!(!destroy(&mut t, who, false), "P1's creature regenerated");
        }),
    ];
    run_rows(rows);
}
