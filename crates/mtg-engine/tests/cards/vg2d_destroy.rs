//! verified-gap-2 (chunk D): activated abilities that destroy a target permanent, with
//! mana, tap, sacrifice, discard and counter-removal costs. Each row checks the target was
//! put into its owner's graveyard (CR 701.8a), the decoys of each target restriction not
//! offered and left on the battlefield, each cost paid (with a decoy for its filter), and
//! each activation restriction refused with a control activation that differs only in it.

use super::vg2d_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2d_destroy_target_with_self_sacrifice() {
    cr!("602.2", "701.8a", "701.21a", "115.1c");
    let rows: &[Row] = &[
        ("Scavenger Folk", || {
            // "{G}, {T}, Sacrifice this creature: Destroy target artifact." The artifact is
            // owned by P1 and controlled by P0: it goes to P1's graveyard.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scavenger Folk");
            pay(&mut t, P0, "G");
            let stone = owned_by(&mut t, P1, P0, "Mind Stone");
            let ring = t.battlefield(P1, "Bonesplitter");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            destroys(
                &mut t,
                P0,
                s,
                "destroy target artifact",
                stone,
                &[ring],
                &[bear, anthem],
            );
            in_yard(&t, s, P0);
            assert_eq!(t.graveyard_size(P0), 1, "only the Folk in P0's graveyard");
        }),
        ("Capashen Unicorn", || {
            // "{1}{W}, {T}, Sacrifice this creature: Destroy target artifact or
            // enchantment." Each half, on its own Unicorn.
            let mut t = TestGame::new(2);
            let u1 = t.battlefield(P0, "Capashen Unicorn");
            let u2 = t.battlefield(P0, "Capashen Unicorn");
            pay(&mut t, P0, "1W1W");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let forest = t.battlefield(P1, "Forest");
            destroys(
                &mut t,
                P0,
                u1,
                "destroy target",
                stone,
                &[anthem],
                &[bear, forest],
            );
            destroys(
                &mut t,
                P0,
                u2,
                "destroy target",
                anthem,
                &[],
                &[bear, forest],
            );
            in_yard(&t, u1, P0);
            in_yard(&t, u2, P0);
        }),
        ("Goblin Digging Team", || {
            // "{T}, Sacrifice this creature: Destroy target Wall."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Digging Team");
            let wall = t.battlefield(P1, "Wall of Wood");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(&mut t, P0, s, "destroy target wall", wall, &[], &[bear]);
            in_yard(&t, s, P0);
        }),
        ("Banewhip Punisher", || {
            // "{B}, Sacrifice this creature: Destroy target creature that has a -1/-1
            // counter on it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Banewhip Punisher");
            pay(&mut t, P0, "B");
            let marked_one = with_counters(&mut t, P1, "Hill Giant", "-1/-1", 1);
            let plus = with_counters(&mut t, P1, "Hill Giant", "+1/+1", 1);
            let plain = t.battlefield(P1, "Hill Giant");
            let stone = with_counters(&mut t, P1, "Mind Stone", "-1/-1", 1);
            destroys(
                &mut t,
                P0,
                s,
                "-1/-1 counter on it",
                marked_one,
                &[],
                &[plus, plain, stone],
            );
            in_yard(&t, s, P0);
        }),
        ("Guerrilla Gorilla", || {
            // "Sacrifice this creature: Destroy target noncreature artifact or noncreature
            // enchantment. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let g1 = t.battlefield(P0, "Guerrilla Gorilla");
            let g2 = t.battlefield(P0, "Guerrilla Gorilla");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let memnite = t.battlefield(P1, "Memnite");
            let satyr = t.battlefield(P1, "Boon Satyr");
            let forest = t.battlefield(P1, "Forest");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, g1, "destroy target", &[ob(stone)]),
                "only as a sorcery"
            );
            kept(&t, &[g1]);
            p0_main(&mut t);
            destroys(
                &mut t,
                P0,
                g1,
                "destroy target",
                stone,
                &[anthem],
                &[memnite, satyr, forest],
            );
            destroys(
                &mut t,
                P0,
                g2,
                "destroy target",
                anthem,
                &[],
                &[memnite, satyr, forest],
            );
        }),
        ("Bounty Agent", || {
            // "{T}, Sacrifice this creature: Destroy target legendary permanent that's an
            // artifact, creature, or enchantment." Each of the three, in its own game.
            for want in [
                "Lunatic Pandora",
                "Starke of Rath",
                "Honden of Cleansing Fire",
            ] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Bounty Agent");
                let target = t.battlefield(P1, want);
                let land = t.battlefield(P1, "Pendelhaven");
                let walker = t.battlefield(P1, "Vraska the Unseen");
                let bear = t.battlefield(P1, "Grizzly Bears");
                let stone = t.battlefield(P1, "Mind Stone");
                destroys(
                    &mut t,
                    P0,
                    s,
                    "legendary permanent",
                    target,
                    &[],
                    &[land, walker, bear, stone],
                );
                in_yard(&t, s, P0);
            }
        }),
        ("Scrap Compactor", || {
            // "{6}, {T}, Sacrifice this artifact: Destroy target creature or Vehicle."
            for vehicle in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Scrap Compactor");
                pay(&mut t, P0, "6");
                let bear = t.battlefield(P1, "Grizzly Bears");
                let copter = t.battlefield(P1, "Smuggler's Copter");
                let stone = t.battlefield(P1, "Mind Stone");
                let forest = t.battlefield(P1, "Forest");
                let (target, also) = if vehicle {
                    (copter, bear)
                } else {
                    (bear, copter)
                };
                destroys(
                    &mut t,
                    P0,
                    s,
                    "creature or vehicle",
                    target,
                    &[also],
                    &[stone, forest],
                );
                in_yard(&t, s, P0);
            }
        }),
        ("Boggart Arsonists", || {
            // "{2}{R}, Sacrifice this creature: Destroy target Scarecrow or Plains."
            for plains in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Boggart Arsonists");
                pay(&mut t, P0, "2R");
                let crow = t.battlefield(P1, "Scuttlemutt");
                let pl = t.battlefield(P1, "Plains");
                let island = t.battlefield(P1, "Island");
                let memnite = t.battlefield(P1, "Memnite");
                let (target, also) = if plains { (pl, crow) } else { (crow, pl) };
                destroys(
                    &mut t,
                    P0,
                    s,
                    "scarecrow or plains",
                    target,
                    &[also],
                    &[island, memnite],
                );
            }
        }),
        ("Hearth Kami", || {
            // "{X}, Sacrifice this creature: Destroy target artifact with mana value X."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hearth Kami");
            pay(&mut t, P0, "2");
            let stone = t.battlefield(P1, "Mind Stone");
            let ring = t.battlefield(P1, "Sol Ring");
            let thopter = t.battlefield(P1, "Aetherjacket");
            let bear = t.battlefield(P1, "Grizzly Bears");
            x_is(&mut t, P0, 2);
            destroys(
                &mut t,
                P0,
                s,
                "mana value x",
                stone,
                &[],
                &[ring, thopter, bear],
            );
            assert_eq!(untapped_lands(&t, P0), 0, "X = 2 paid");
        }),
        ("Haazda Exonerator", || {
            // "{T}, Sacrifice this creature: Destroy target Aura."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Haazda Exonerator");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let aura = t.battlefield(P1, "Pacifism");
            attach(&mut t, aura, bear);
            let anthem = t.battlefield(P1, "Glorious Anthem");
            destroys(&mut t, P0, s, "target aura", aura, &[], &[anthem, bear]);
        }),
        ("Barbarian Riftcutter", || {
            // "{R}, Sacrifice this creature: Destroy target land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Barbarian Riftcutter");
            pay(&mut t, P0, "R");
            let land = t.battlefield(P1, "Island");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            destroys(&mut t, P0, s, "target land", land, &[], &[bear, stone]);
        }),
        ("Executioner's Capsule", || {
            // "{1}{B}, {T}, Sacrifice this artifact: Destroy target nonblack creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Executioner's Capsule");
            pay(&mut t, P0, "1B");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let zombie = t.battlefield(P1, "Walking Corpse");
            let stone = t.battlefield(P1, "Mind Stone");
            destroys(&mut t, P0, s, "nonblack", bear, &[], &[zombie, stone]);
            in_yard(&t, s, P0);
        }),
        ("Nosy Goblin", || {
            // "{T}, Sacrifice this creature: Destroy target face-down creature."
            ruling!(
                "Nosy Goblin",
                "If the target is turned face up before the ability resolves"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nosy Goblin");
            let fd = t.battlefield(P1, "Grizzly Bears");
            assert!(mtg_engine::facedown::turn_face_down(&mut t.g, fd));
            t.g.recompute();
            let up = t.battlefield(P1, "Grizzly Bears");
            destroys(&mut t, P0, s, "face-down", fd, &[], &[up]);
            // Turned face up in response: no longer a legal target, not destroyed.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nosy Goblin");
            let fd = t.battlefield(P1, "Grizzly Bears");
            assert!(mtg_engine::facedown::turn_face_down(&mut t.g, fd));
            t.g.recompute();
            act(&mut t, P0, s, "face-down", &[ob(fd)]).expect("activating");
            assert!(mtg_engine::facedown::turn_face_up(&mut t.g, fd, false));
            t.g.recompute();
            t.resolve_all();
            kept(&t, &[fd]);
            in_yard(&t, s, P0);
        }),
        ("Aetherjacket", || {
            // "{2}, {T}, Sacrifice this artifact: Destroy another target artifact.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aetherjacket");
            pay(&mut t, P0, "2");
            let stone = t.battlefield(P1, "Mind Stone");
            let bear = t.battlefield(P1, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "another target artifact", &[ob(stone)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "another target artifact", &[ob(stone)]).expect("activating");
            offers(&t, P0, &[stone], &[s, bear]);
            t.resolve_all();
            in_yard(&t, stone, P1);
            in_yard(&t, s, P0);
            kept(&t, &[bear]);
        }),
        ("Westfold Rider", || {
            // "Sacrifice this creature: Destroy target artifact or enchantment. Activate
            // only as a sorcery."
            let mut t = TestGame::new(2);
            let r1 = t.battlefield(P0, "Westfold Rider");
            let r2 = t.battlefield(P0, "Westfold Rider");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bear = t.battlefield(P1, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, r1, "destroy target", &[ob(stone)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            destroys(&mut t, P0, r1, "destroy target", stone, &[anthem], &[bear]);
            destroys(&mut t, P0, r2, "destroy target", anthem, &[], &[bear]);
        }),
        ("Nezumi Shadow-Watcher", || {
            // "Sacrifice this creature: Destroy target Ninja."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nezumi Shadow-Watcher");
            let ninja = t.battlefield(P1, "Ninja of the Deep Hours");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(&mut t, P0, s, "target ninja", ninja, &[], &[bear]);
        }),
        ("Fulminator Mage", || {
            // "Sacrifice this creature: Destroy target nonbasic land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fulminator Mage");
            let ruin = t.battlefield(P1, "Pendelhaven");
            let basic = t.battlefield(P1, "Forest");
            let stone = t.battlefield(P1, "Mind Stone");
            destroys(&mut t, P0, s, "nonbasic land", ruin, &[], &[basic, stone]);
        }),
        ("Nova Cleric", || {
            // "{2}{W}, {T}, Sacrifice this creature: Destroy all enchantments."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nova Cleric");
            pay(&mut t, P0, "2W");
            let mine = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Glorious Anthem");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let aura = owned_by(&mut t, P0, P1, "Pacifism");
            attach(&mut t, aura, bear);
            let satyr = t.battlefield(P1, "Boon Satyr");
            let stone = t.battlefield(P1, "Mind Stone");
            run(&mut t, P0, s, "destroy all enchantments", &[]);
            in_yard(&t, mine, P0);
            in_yard(&t, theirs, P1);
            in_yard(&t, aura, P0);
            in_yard(&t, satyr, P1);
            in_yard(&t, s, P0);
            kept(&t, &[bear, stone]);
        }),
        ("Orcish Settlers", || {
            // "{X}{X}{R}, {T}, Sacrifice this creature: Destroy X target lands."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Orcish Settlers");
            pay(&mut t, P0, "4R");
            let a = t.battlefield(P1, "Island");
            let b = t.battlefield(P1, "Forest");
            let c = t.battlefield(P1, "Plains");
            let bear = t.battlefield(P1, "Grizzly Bears");
            x_is(&mut t, P0, 2);
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "x target lands", &[]).expect("activating");
            offers(&t, P0, &[a, b, c], &[bear]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (2, 2), "exactly X = 2 targets");
            t.resolve_all();
            in_yard(&t, a, P1);
            in_yard(&t, b, P1);
            kept(&t, &[c, bear]);
            assert_eq!(untapped_lands(&t, P0), 0, "{{X}}{{X}}{{R}} with X = 2");
        }),
        ("Urn of Godfire", || {
            // "{6}, {T}, Sacrifice this artifact: Destroy target creature or enchantment."
            for ench in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Urn of Godfire");
                pay(&mut t, P0, "6");
                let bear = t.battlefield(P1, "Grizzly Bears");
                let anthem = t.battlefield(P1, "Glorious Anthem");
                let stone = t.battlefield(P1, "Mind Stone");
                let forest = t.battlefield(P1, "Forest");
                let (target, also) = if ench { (anthem, bear) } else { (bear, anthem) };
                destroys(
                    &mut t,
                    P0,
                    s,
                    "creature or enchantment",
                    target,
                    &[also],
                    &[stone, forest],
                );
            }
        }),
        ("Steel Wrecking Ball", || {
            // "{1}{R}, Discard this card: Destroy target artifact." (From the hand.)
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Steel Wrecking Ball");
            pay(&mut t, P0, "1R");
            let stone = t.battlefield(P1, "Mind Stone");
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
            in_yard(&t, s, P0);
        }),
        ("Curious Farm Animals", || {
            // "{2}, Sacrifice this creature: Destroy up to one target artifact or
            // enchantment."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Curious Farm Animals");
            pay(&mut t, P0, "2");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(&mut t, P0, s, "up to one target", anthem, &[stone], &[bear]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 1), "up to one");
            // With no target chosen, it's sacrificed and destroys nothing.
            let s2 = t.battlefield(P0, "Curious Farm Animals");
            pay(&mut t, P0, "2");
            t.answer_targets(P0, &[]);
            act(&mut t, P0, s2, "up to one target", &[]).expect("no target");
            t.resolve_all();
            in_yard(&t, s2, P0);
            kept(&t, &[stone, bear]);
        }),
        ("Strip Mine", || {
            // "{T}, Sacrifice this land: Destroy target land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Strip Mine");
            let land = t.battlefield(P1, "Forest");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(&mut t, P0, s, "destroy target land", land, &[], &[bear]);
            in_yard(&t, s, P0);
        }),
        ("Wasteland", || {
            // "{T}, Sacrifice this land: Destroy target nonbasic land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wasteland");
            let ruin = owned_by(&mut t, P1, P0, "Pendelhaven");
            let basic = t.battlefield(P1, "Forest");
            let stone = t.battlefield(P1, "Mind Stone");
            destroys(&mut t, P0, s, "nonbasic land", ruin, &[], &[basic, stone]);
        }),
        ("Encroaching Wastes", || {
            // "{4}, {T}, Sacrifice this land: Destroy target nonbasic land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Encroaching Wastes");
            pay(&mut t, P0, "4");
            let ruin = t.battlefield(P1, "Strip Mine");
            let basic = t.battlefield(P1, "Island");
            let stone = t.battlefield(P1, "Mind Stone");
            destroys(&mut t, P0, s, "nonbasic land", ruin, &[], &[basic, stone]);
            in_yard(&t, s, P0);
        }),
        ("Skyshooter", || {
            // "{T}, Sacrifice this creature: Destroy target attacking or blocking creature
            // with flying." An attacking flyer, then (on P1's attack) a blocking one.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skyshooter");
            let flyer = t.battlefield(P1, "Wind Drake");
            let walker = t.battlefield(P1, "Grizzly Bears");
            let home = t.battlefield(P1, "Wind Drake");
            t.set_step(P1, Step::PrecombatMain);
            declare(&mut t, &[(flyer, pl(P0)), (walker, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            destroys(
                &mut t,
                P0,
                s,
                "attacking or blocking",
                flyer,
                &[],
                &[walker, home],
            );
            // Blocking.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skyshooter");
            let att = t.battlefield(P0, "Grizzly Bears");
            let att2 = t.battlefield(P0, "Wind Drake");
            let blocker = t.battlefield(P1, "Wind Drake");
            let home = t.battlefield(P1, "Wind Drake");
            blocked(&mut t, &[att, att2], &[(blocker, att)]);
            destroys(
                &mut t,
                P0,
                s,
                "attacking or blocking",
                blocker,
                &[att2],
                &[home, att],
            );
        }),
        ("Mine Bearer", || {
            // "{T}, Sacrifice this creature: Destroy target attacking creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mine Bearer");
            let a = t.battlefield(P1, "Hill Giant");
            let home = t.battlefield(P1, "Hill Giant");
            t.set_step(P1, Step::PrecombatMain);
            declare(&mut t, &[(a, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            destroys(&mut t, P0, s, "attacking creature", a, &[], &[home]);
        }),
        ("Daraja Griffin", || {
            // "Sacrifice this creature: Destroy target black creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Daraja Griffin");
            let zombie = t.battlefield(P1, "Walking Corpse");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let gate = t.battlefield(P1, "Gate to Phyrexia");
            destroys(&mut t, P0, s, "black creature", zombie, &[], &[bear, gate]);
        }),
        ("Elvish Hexhunter", || {
            // "{G/W}, {T}, Sacrifice this creature: Destroy target enchantment." The hybrid
            // cost paid with white mana.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elvish Hexhunter");
            pay(&mut t, P0, "W");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let stone = t.battlefield(P1, "Mind Stone");
            destroys(&mut t, P0, s, "target enchantment", anthem, &[], &[stone]);
            assert_eq!(untapped_lands(&t, P0), 0, "the Plains paid {{G/W}}");
        }),
        ("Boggart Loggers", || {
            // "{2}{B}, Sacrifice this creature: Destroy target Treefolk or Forest."
            for forest in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Boggart Loggers");
                pay(&mut t, P0, "2B");
                let tree = t.battlefield(P1, "Ironroot Treefolk");
                let fo = t.battlefield(P1, "Forest");
                let island = t.battlefield(P1, "Island");
                let bear = t.battlefield(P1, "Grizzly Bears");
                let (target, also) = if forest { (fo, tree) } else { (tree, fo) };
                destroys(
                    &mut t,
                    P0,
                    s,
                    "treefolk or forest",
                    target,
                    &[also],
                    &[island, bear],
                );
            }
        }),
        ("Pus Kami", || {
            // "{B}, Sacrifice this creature: Destroy target nonblack creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pus Kami");
            pay(&mut t, P0, "B");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let zombie = t.battlefield(P1, "Walking Corpse");
            let stone = t.battlefield(P1, "Mind Stone");
            destroys(&mut t, P0, s, "nonblack", bear, &[], &[zombie, stone]);
            in_yard(&t, s, P0);
        }),
        ("Lunatic Pandora", || {
            // "{6}, {T}, Sacrifice this artifact: Destroy target nonland permanent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lunatic Pandora");
            pay(&mut t, P0, "6");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P1, "Forest");
            destroys(&mut t, P0, s, "nonland permanent", anthem, &[bear], &[land]);
        }),
        ("Bumbleflower's Sharepot", || {
            // "{5}, {T}, Sacrifice this artifact: Destroy target nonland permanent.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bumbleflower's Sharepot");
            pay(&mut t, P0, "5");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P1, "Forest");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "nonland permanent", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            destroys(&mut t, P0, s, "nonland permanent", bear, &[], &[land]);
        }),
    ];
    run_rows(rows);
}
