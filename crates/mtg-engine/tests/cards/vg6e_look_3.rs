//! verified-gap-6 (chunk 3): triggered abilities that look at, reveal or exile the top cards of
//! a library, third part: when damage is dealt, permanents enter or die, day and night change,
//! players attack, and spells are cast.

use super::vg6e_common::*;

/// Whoever attacks in P1's next turn, nothing triggers.
#[track_caller]
fn they_attack(t: &mut TestGame, a: ObjectId) {
    next_main(t, P1);
    attack_as(t, &[(a, pl(P0))], 0);
    end_combat(t);
}

#[test]
fn vg6e_exile_top_when_damage_is_dealt() {
    cases(&[
        // "Whenever a modified creature you control deals combat damage to a player, exile the
        // top card of your library. You may play that card this turn."
        ("Araña, Heart of the Spider", |_, n| {
            cr!("700.9", "510.2");
            ruling!(
                "Araña, Heart of the Spider",
                "no matter who controls the Equipment"
            );
            ruling!(
                "Araña, Heart of the Spider",
                "does not cause a creature you control to be"
            );
            ruling!(
                "Araña, Heart of the Spider",
                "no matter what kind of counter it is"
            );
            let t = &mut three();
            t.battlefield(P0, n);
            let v = [
                "Grizzly Bears",
                "Watchwolf",
                "Craw Wurm",
                "Memnite",
                "Hill Giant",
            ];
            let v = v.map(|c| t.battlefield(P0, c));
            let theirs = t.battlefield(P1, "Hill Giant");
            for i in [v[1], theirs] {
                plus(t, i, 1);
            }
            let sword = t.battlefield(P1, "Bonesplitter");
            attach(t, sword, v[2]);
            let (mine, other) = (t.battlefield(P0, "Pacifism"), t.battlefield(P1, "Pacifism"));
            attach(t, mine, v[3]);
            attach(t, other, v[4]);
            deals(t, v[0], pl(P1), 2, true, 0);
            deals(t, v[4], pl(P1), 2, true, 0);
            deals(t, theirs, pl(P2), 2, true, 0);
            deals(t, v[1], pl(P1), 2, false, 0);
            deals(t, v[1], obj(theirs), 1, true, 0);
            let jace = t.battlefield(P1, "Jace Beleren");
            deals(t, v[1], obj(jace), 1, true, 0);
            for (i, p) in [(v[1], P1), (v[2], P2), (v[3], P0)] {
                deals(t, i, pl(p), 1, true, 1);
                exiles_top(t, false, Until::EndOfTurn, &[]);
            }
            add(t, v[0], "stun", 1);
            deals(t, v[0], pl(P1), 2, true, 1);
            exiles_top(t, false, Until::EndOfTurn, &[]);
            next_main(t, P1);
            deals(t, v[0], pl(P2), 2, true, 1);
        }),
        // "Whenever a source you control deals damage to you, exile the top card of your library.
        // You may play it until the end of your next turn. This ability triggers only once each
        // turn."
        ("Stick, Fearless Mentor", |t, n| {
            cr!("603.2", "120.3a");
            t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Hill Giant");
            deals(t, theirs, pl(P0), 3, false, 0);
            deals(t, theirs, pl(P0), 3, true, 0);
            deals(t, bear, pl(P1), 2, true, 0);
            deals(t, bear, obj(theirs), 2, false, 0);
            deals(t, bear, obj(bear), 1, false, 0);
            deals(t, ring, pl(P0), 3, false, 1);
            exiles_top(t, false, Until::EndOfYourNextTurn, &[]);
            deals(t, bear, pl(P0), 3, false, 0);
            next_main(t, P1);
            deals(t, bear, pl(P0), 2, true, 1);
            exiles_top(t, false, Until::EndOfYourNextTurn, &[]);
            deals(t, bear, pl(P0), 2, true, 0);
            my_next(t);
            cast_n(t, P0, "Shock", &[pl(P0)], 0);
            t.resolve();
            stacked(t, 1, "a spell P0 controlled dealt damage to P0");
        }),
    ]);
}

#[test]
fn vg6e_look_when_something_enters_or_dies() {
    cases(&[
        // "Constellation — Whenever an enchantment you control enters, look at the top three
        // cards of your library. You may reveal a land card from among them and put that card
        // into your hand. Put the rest on the bottom of your library in a random order."
        ("Nessian Wanderer", |t, n| {
            cr!("603.6a", "207.2c");
            ruling!("Nessian Wanderer", "constellation abilities don’t trigger");
            ruling!("Nessian Wanderer", "Enchantments with other card types");
            t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            enters(t, P1, "Glorious Anthem", 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Hill Giant", 0);
            let s = cast_n(t, P0, "Rancor", &[obj(bear)], 0);
            vanish(t, bear);
            t.resolve();
            stacked(t, 0, "Rancor's target was illegal");
            assert_eq!(t.zone(s), Zone::Graveyard(P0));
            let yes = ["Forest", "Dryad Arbor", "Evolving Wilds"];
            let no = ["Grizzly Bears", "Rampant Growth", "Kazandu Mammoth"];
            let mut kinds = [
                "Glorious Anthem",
                "Courser of Kruphix",
                "Boggart Shenanigans",
            ]
            .into_iter()
            .cycle();
            looks(t, &may_take(3), &yes, &no, |t| {
                Some(enters_n(t, kinds.next().unwrap(), 1))
            });
        }),
        // "Whenever another Goblin, Orc, or Army you control dies, exile the top card of your
        // library. You may play it until the end of your next turn."
        ("The Great Goblin", |t, n| {
            cr!("700.4", "603.6c");
            ruling!(
                "The Great Goblin",
                "only if you have an available land play remaining"
            );
            let me = t.battlefield(P0, n);
            for c in [
                "Mogg Fanatic",
                "Tymora's Invoker",
                "Goblin Electromancer",
                "Woodland Changeling",
                "Boggart Shenanigans",
            ] {
                let c = t.battlefield(P0, c);
                die_n(t, c, 1);
                exiles_top(t, false, Until::EndOfYourNextTurn, &[]);
            }
            next_main(t, P1);
            let c = t.battlefield(P0, "Tymora's Invoker");
            die_n(t, c, 1);
            counter_top(t);
            // An Army token (its first counter triggers another ability of the Goblin's).
            t.enter(P0, "Aven Eternal");
            t.resolve_all();
            let army = *all_tokens(t, P0).last().expect("an Army");
            die_n(t, army, 1);
            exiles_top(t, false, Until::EndOfYourNextTurn, &[]);
            let theirs = t.battlefield(P1, "Mogg Fanatic");
            die_n(t, theirs, 0);
            let bear = t.battlefield(P0, "Grizzly Bears");
            die_n(t, bear, 0);
            let c = t.battlefield(P0, "Goblin Piker");
            goes(t, c, Zone::Hand(P0), 0);
            die_n(t, me, 0);
        }),
    ]);
}

#[test]
fn vg6e_look_when_day_and_night_change() {
    cases(&[
        // "Whenever day becomes night or night becomes day, look at the top four cards of your
        // library. You may reveal a creature card with mana value 3 or less from among them and
        // put it into your hand. Put the rest on the bottom of your library in any order."
        ("Gavony Dawnguard", |t, n| {
            cr!("732.1a", "732.2", "401.4");
            ruling!(
                "Gavony Dawnguard",
                "only triggers if it was already either day/night"
            );
            ruling!(
                "Gavony Dawnguard",
                "of the previous turn cast no spells during their turn"
            );
            ruling!(
                "Gavony Dawnguard",
                "cast two or more spells during their turn, it becomes day"
            );
            let g = t.enter(P0, n);
            stacked(t, 0, "it became day for the first time");
            assert_eq!(t.g.day, Some(true));
            trigger_at(t, P1, Step::Upkeep, 1);
            assert_eq!(t.g.day, Some(false), "P0 cast nothing");
            counter_top(t);
            next_main(t, P0);
            for _ in 0..2 {
                cast_resolve(t, P0, "Reach Through Mists", &[]);
            }
            trigger_at(t, P1, Step::Upkeep, 1);
            assert_eq!(t.g.day, Some(true), "P0 cast two spells");
            counter_top(t);
            vanish(t, g);
            t.battlefield(P0, n);
            let l = Look {
                rest: Rest::Any,
                ..may_take(4)
            };
            let yes = [
                "Watchwolf",
                "Memnite",
                "Dryad Arbor",
                "Gnarled Mass",
                "Amateur Hero",
            ];
            let no = [
                "Siege Rhino",
                "Shock",
                "Smuggler's Copter",
                "Forest",
                "Craw Wurm",
            ];
            looks(t, &l, &yes, &no, |t| {
                let day = t.g.day == Some(true);
                t.g.set_day(day);
                stacked(t, 0, "it stayed as it was");
                t.g.set_day(!day);
                stacked(t, 1, "day and night changed");
                None
            });
        }),
    ]);
}

#[test]
fn vg6e_look_when_players_attack() {
    cr!("508.3d");
    cases(&[
        // "Whenever equipped creature attacks, look at the top card of your library. If it's a
        // land card, you may put it onto the battlefield tapped."
        ("Explorer's Scope", |t, n| {
            cr!("508.3a", "301.5");
            let e = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Watchwolf");
            attack_as(t, &[(bear, pl(P1))], 0);
            end_combat(t);
            attach(t, e, bear);
            new_turn(t, &[]);
            attack_as(t, &[(other, pl(P1))], 0);
            end_combat(t);
            for (top, yes) in [
                ("Forest", Some(true)),
                ("Dryad Arbor", Some(true)),
                ("Forest", Some(false)),
                ("Kazandu Mammoth", None),
                ("Sol Ring", None),
            ] {
                new_turn(t, &[]);
                attack_as(t, &[(bear, pl(P1)), (other, pl(P1))], 1);
                let to = format!("{top}@L0 -> B0 tapped");
                let want = if yes == Some(true) {
                    vec![to.as_str()]
                } else {
                    vec![]
                };
                let answers: Vec<bool> = yes.into_iter().collect();
                tops(t, &[top, "Shock"], &answers, &want, &[]);
                on_top(t, if yes == Some(true) { "Shock" } else { top });
                end_combat(t);
            }
            // On an opponent's creature: "you" is still P0.
            let theirs = t.battlefield(P1, "Hill Giant");
            attach(t, e, theirs);
            next_main(t, P1);
            attack_as(t, &[(theirs, pl(P0))], 1);
            tops(
                t,
                &["Forest", "Shock"],
                &[true],
                &["Forest@L0 -> B0 tapped"],
                &[],
            );
        }),
        // "Whenever you attack while creatures you control have total power 8 or greater, exile
        // the top card of your library. You may play that card this turn."
        ("Kirk, Commanding Officer", |t, n| {
            ruling!(
                "Kirk, Commanding Officer",
                "it doesn't matter what the total power"
            );
            ruling!(
                "Kirk, Commanding Officer",
                "only if you have an available land play"
            );
            let k = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let lions = t.battlefield(P0, "Savannah Lions");
            let theirs = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, "Smuggler's Copter");
            attack_as(t, &[(bear, pl(P1)), (lions, pl(P1))], 0);
            end_combat(t);
            plus(t, lions, 1);
            new_turn(t, &[]);
            attack_as(t, &[(bear, pl(P1)), (lions, pl(P1))], 1);
            vanish(t, k);
            exiles_top(t, false, Until::EndOfTurn, &[]);
            end_combat(t);
            t.battlefield(P0, n);
            t.battlefield(P0, "Craw Wurm");
            they_attack(t, theirs);
            new_turn(t, &[]);
            attack_as(t, &[(bear, pl(P1))], 1);
            exiles_top(t, false, Until::EndOfTurn, &[]);
        }),
        // "Whenever you attack, look at the top four cards of your library. You may reveal a Hero
        // card from among them and put that card into your hand. Put the rest on the bottom of
        // your library in a random order."
        ("Director Nick Fury", |t, n| {
            t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let lions = t.battlefield(P0, "Savannah Lions");
            let theirs = t.battlefield(P1, "Hill Giant");
            they_attack(t, theirs);
            my_next(t);
            let yes = [
                "Amateur Hero",
                "Woodland Changeling",
                "Black Widow, Natasha Romanoff",
            ];
            let no = [
                "Hero of Bladehold",
                "Elite Vanguard",
                "Hero's Downfall",
                "Forest",
            ];
            looks(t, &may_take(4), &yes, &no, |t| {
                new_turn(t, &[bear, lions]);
                attack_as(t, &[(bear, pl(P1)), (lions, pl(P1))], 1);
                None
            });
        }),
        // "Whenever you attack, you may exile the top card of your library. If that card is a
        // Hero card, Daredevil gets +2/+1 until end of turn. You may play that card this turn."
        ("Daredevil, Man Without Fear", |t, n| {
            cr!("514.2");
            let d = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let lions = t.battlefield(P0, "Savannah Lions");
            let theirs = t.battlefield(P1, "Hill Giant");
            they_attack(t, theirs);
            my_next(t);
            let both = [(bear, pl(P1)), (lions, pl(P1))];
            attack_as(t, &both, 1);
            exiles_top(t, true, Until::EndOfTurn, &[]);
            end_combat(t);
            new_turn(t, &[]);
            attack_as(t, &both, 1);
            declined(t);
            end_combat(t);
            for hero in ["Amateur Hero", "Woodland Changeling"] {
                new_turn(t, &[]);
                attack_as(t, &both, 1);
                let c = t.library_top(P0, hero);
                let name = "Daredevil, Man Without Fear";
                let (x, up) = (format!("{hero}@L0 -> X"), format!("{name}@0 5/5"));
                res1_may(t, true, &[&x, &up]);
                t.advance_to(P0, Step::PostcombatMain);
                assert_eq!(t.pt(d), (5, 5), "until end of turn");
                assert!(playable(t, P0, c) && !later(t, c, P1, Step::Upkeep));
                over(t, d, (3, 4), &[K::Vigilance, K::Haste]);
            }
        }),
        // "Whenever you attack, look at the top six cards of your library. You may cast a spell
        // from among them with mana value less than or equal to the greatest power among
        // attacking creatures you control without paying its mana cost. Put the rest on the
        // bottom of your library in a random order."
        ("Cosmic Cube", |t, n| {
            cr!("608.2g", "202.3", "118.9");
            t.battlefield(P0, n);
            // (The greatest power among attackers is 3, the greatest toughness 4.)
            let bear = t.battlefield(P0, "Kraken Hatchling");
            let giant = lent(t, "Coral Commando");
            let idle = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Craw Wurm");
            they_attack(t, theirs);
            let one = [
                "Forest",
                "Siege Rhino",
                "Divination",
                "Watchwolf",
                "Craw Wurm",
                "Jace Beleren",
            ];
            let two = [
                "Blaze",
                "Forest",
                "Fire // Ice",
                "Memnite",
                "Siege Rhino",
                "Manalith",
            ];
            let three = [
                "Glorious Anthem",
                "Invasion of Ergamon",
                "Boggart Shenanigans",
                "Craw Wurm",
                "Siege Rhino",
                "Wastes",
            ];
            for (names, ok, pick) in [
                (one, [2, 3, 5].as_slice(), Some(2)),
                (two, &[0, 2, 3, 5], Some(0)),
                (three, &[0, 1, 2], None),
                (one, &[2, 3, 5], None),
            ] {
                new_turn(t, &[]);
                attack_as(t, &[(bear, pl(P1)), (giant, pl(P1))], 1);
                tap(t, idle);
                untap(t, giant);
                let run = |t: &mut TestGame| {
                    let ids: Vec<ObjectId> = names.iter().map(|c| t.library_top(P0, c)).collect();
                    let next = all_of(t, P0).into_iter().rev().nth(6).unwrap();
                    let picks: Vec<Entity> = pick.iter().map(|i| obj(ids[*i])).collect();
                    t.answer_choose(P0, &picks);
                    t.answer_targets(P0, &[pl(P1)]);
                    let (from, s) = (t.offered().len(), snap(t));
                    t.resolve();
                    t.clear_answers();
                    let (p, d) = t.offered()[from].clone();
                    let Decision::ChooseEntities {
                        candidates,
                        min,
                        max,
                        ..
                    } = d
                    else {
                        panic!("{d:?}")
                    };
                    let want: Vec<Entity> = ok.iter().map(|i| obj(ids[*i])).collect();
                    assert!(exactly(&candidates, &want), "{candidates:?} of {ids:?}");
                    assert_eq!((p, min, max), (P0, 0, 1));
                    let line = pick.map(|i| format!("{}@L0 -> S", names[i]));
                    s.diff(t, &line.iter().map(|x| x.as_str()).collect::<Vec<_>>());
                    let lib = all_of(t, P0);
                    assert_eq!(lib.last(), Some(&next), "the next card");
                    let gone = pick.map(|i| ids[i]);
                    let left = ids.iter().filter(|i| Some(**i) != gone);
                    let low = &lib[..6 - pick.is_some() as usize];
                    assert!(left.into_iter().all(|i| low.contains(i)), "at the bottom");
                    if let Some(i) = pick {
                        assert_eq!(t.obj_now(ids[i]).controller, P0, "P0 casts it");
                        // (X is 0, CR 107.3b.)
                        t.resolve();
                        assert_eq!(t.zone(ids[i]), Zone::Graveyard(P0), "it resolved");
                        assert_eq!(t.life(P1), 20);
                    }
                };
                run(&mut elsewhere(t));
                run(t);
                end_combat(t);
            }
        }),
    ]);
}

#[test]
fn vg6e_exile_top_when_a_spell_is_cast() {
    cr!("601.2i");
    cases(&[
        // "Whenever you cast a noncreature or Otter spell, you may exile the top card of your
        // library. Until end of turn, you may play that card. This ability triggers only once
        // each turn."
        ("Harnesser of Storms", |t, n| {
            ruling!(
                "Harnesser of Storms",
                "only during your main phase while the stack is empty"
            );
            t.battlefield(P0, n);
            turn_cast(t, P0, "Grizzly Bears", &[], 0);
            turn_cast(t, P1, "Divination", &[], 0);
            turn_cast(t, P1, "Thieving Otter", &[], 0);
            t.resolve_all();
            for c in [
                "Thieving Otter",
                "Sol Ring",
                "Divination",
                "Woodland Changeling",
            ] {
                turn_cast(t, P0, c, &[], 1);
                exiles_top(t, true, Until::EndOfTurn, &[]);
                t.resolve_all();
                turn_cast(t, P0, "Sol Ring", &[], 0);
                fresh(t);
            }
            // Once a turn, also if they don't.
            turn_cast(t, P0, "Sol Ring", &[], 1);
            declined(t);
            turn_cast(t, P0, "Sol Ring", &[], 0);
        }),
        // "Whenever you cast a noncreature spell, exile the top card of your library. Until your
        // next end step, you may play that card."
        ("Wiccan, Young Avenger", |t, n| {
            t.battlefield(P0, n);
            turn_cast(t, P0, "Grizzly Bears", &[], 0);
            turn_cast(t, P0, "Memnite", &[], 0);
            turn_cast(t, P1, "Sol Ring", &[], 0);
            t.resolve_all();
            for c in ["Sol Ring", "Divination"] {
                turn_cast(t, P0, c, &[], 1);
                exiles_top(t, false, Until::YourNextEndStep, &[]);
                t.resolve_all();
            }
            next_main(t, P1);
            super::vg4g_common::cast_n(t, P0, "Reach Through Mists", &[], 1);
            exiles_top(t, false, Until::YourNextEndStep, &[]);
            t.resolve_all();
            t.advance_to(P0, Step::End);
            super::vg4g_common::cast_n(t, P0, "Reach Through Mists", &[], 1);
            exiles_top(t, false, Until::YourNextEndStep, &[]);
        }),
        // "Whenever you cast a spell with mana value 4 or greater, you may exile the top card of
        // your library. If you do, you may play that card until you exile another card with this
        // creature."
        ("Superior Foes of Spider-Man", |t, n| {
            cr!("202.3e", "607.2a");
            ruling!(
                "Superior Foes of Spider-Man",
                "follow all normal timing rules"
            );
            let foes = t.battlefield(P0, n);
            turn_cast(t, P0, "Divination", &[], 0);
            turn_cast(t, P1, "Hill Giant", &[], 0);
            t.resolve_all();
            let blaze = |t: &mut TestGame, x: i64, n: usize| {
                t.resolve_all();
                jump(t, P0);
                let c = pay(t, P0, "Blaze");
                t.lands(P0, "Wastes", x as usize);
                t.cast(P0, c).x(x).target(pl(P1)).go();
                stacked(t, 1 + n, "Blaze");
            };
            blaze(t, 2, 0);
            t.resolve_all();
            blaze(t, 3, 1);
            declined(t);
            for c in ["Craw Wurm", "Heavyweight Demolisher", "Siege Rhino"] {
                turn_cast(t, P0, c, &[], 1);
                counter_top(t);
            }
            t.resolve_all();
            let exiled = |t: &mut TestGame, name: &str| {
                let c = t.library_top(P0, name);
                let line = format!("{name}@L0 -> X");
                let f = &mut elsewhere(t);
                res1_may(f, true, &[&line]);
                assert!(playable(f, P0, c) || name != "Shock");
                assert!(!playable(f, P1, c));
                res1_may(t, true, &[&line]);
                t.resolve_all();
                assert!(playable(t, P0, c) && !playable(t, P1, c));
                c
            };
            turn_cast(t, P0, "Hill Giant", &[], 1);
            let a = exiled(t, "Shock");
            assert!(later(t, a, P1, Step::End));
            my_next(t);
            my_next(t);
            assert!(playable(t, P0, a), "two turns later");
            turn_cast(t, P0, "Hill Giant", &[], 1);
            declined(t);
            t.resolve_all();
            assert!(playable(t, P0, a), "nothing was exiled");
            // Another one exiles a card.
            let second = t.battlefield(P0, n);
            vanish(t, foes);
            turn_cast(t, P0, "Hill Giant", &[], 1);
            let b = exiled(t, "Forest");
            assert!(playable(t, P0, a), "the first one hasn't exiled another");
            turn_cast(t, P0, "Hill Giant", &[], 1);
            let c = exiled(t, "Divination");
            assert!(playable(t, P0, a) && !playable(t, P0, b));
            let mana = [ManaType::C, ManaType::C, ManaType::U];
            costs(&broke(t), P0, c, &mana);
            assert!(!later(t, c, P0, Step::End), "a sorcery");
            vanish(t, second);
            my_next(t);
            assert!(playable(t, P0, a) && playable(t, P0, c));
            assert!(!playable(t, P0, b));
        }),
        // "Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+0 until
        // end of turn. If five or more mana was spent to cast that spell, exile the top card of
        // your library. You may play that card until the end of your next turn."
        ("Elemental Mascot", |t, n| {
            cr!("514.2", "207.2c");
            ruling!(
                "Elemental Mascot",
                "resolves before the spell that caused it to trigger"
            );
            ruling!(
                "Elemental Mascot",
                "even if that spell is countered or otherwise leaves"
            );
            ruling!(
                "Elemental Mascot",
                "only if you have an available land play remaining"
            );
            let m = t.battlefield(P0, n);
            turn_cast(t, P0, "Craw Wurm", &[], 0);
            turn_cast(t, P0, "Sol Ring", &[], 0);
            turn_cast(t, P1, "Divination", &[], 0);
            t.resolve_all();
            let blaze = |t: &mut TestGame, x: i64| {
                t.resolve_all();
                jump(t, P0);
                let c = pay(t, P0, "Blaze");
                t.lands(P0, "Wastes", x as usize);
                let s = t.cast(P0, c).x(x).target(pl(P1)).go();
                stacked(t, 2, "Blaze was cast");
                s
            };
            blaze(t, 3);
            res1(t, &["Elemental Mascot@0 2/4"]);
            t.resolve_all();
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.pt(m), (2, 4), "until end of turn");
            over(t, m, (1, 4), &[K::Flying, K::Vigilance]);
            fresh(t);
            let s = blaze(t, 4);
            vanish(t, s);
            exiles_top(
                t,
                false,
                Until::EndOfYourNextTurn,
                &["Elemental Mascot@0 2/4"],
            );
            fresh(t);
            // Five mana for a spell with mana value 1, and four for one with mana value 5.
            let lands = ["Mountain", "Wastes", "Wastes", "Wastes", "Wastes"];
            flashback_n(t, P0, "Firebolt", &lands, &[pl(P1)], 1);
            exiles_top(
                t,
                false,
                Until::EndOfYourNextTurn,
                &["Elemental Mascot@0 2/4"],
            );
            t.resolve_all();
            t.battlefield(P0, "Goblin Electromancer");
            turn_cast(t, P0, "Jace's Ingenuity", &[], 1);
            res1(t, &["Elemental Mascot@0 3/4"]);
            let e = t.named_on_battlefield("Goblin Electromancer")[0];
            vanish(t, e);
            fresh(t);
            blaze(t, 6);
            exiles_top(
                t,
                false,
                Until::EndOfYourNextTurn,
                &["Elemental Mascot@0 2/4"],
            );
        }),
    ]);
}

#[test]
fn vg6e_look_when_a_spell_is_cast() {
    cr!("601.2i", "401.4");
    cases(&[
        // "Heroic — Whenever you cast a spell that targets this creature, look at the top three
        // cards of your library. You may reveal an enchantment card from among them and put it
        // into your hand. Put the rest on the bottom of your library in any order."
        ("Meletis Astronomer", |t, n| {
            cr!("603.2c", "707.10");
            ruling!(
                "Meletis Astronomer",
                "when a copy of a spell is created on the stack"
            );
            ruling!(
                "Meletis Astronomer",
                "resolve before the spell that caused them"
            );
            ruling!(
                "Meletis Astronomer",
                "will trigger only once per spell, even if"
            );
            let a = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            cast_n(t, P0, "Giant Growth", &[obj(bear)], 0);
            cast_n(t, P1, "Giant Growth", &[obj(a)], 0);
            t.resolve_all();
            let sword = t.battlefield(P0, "Bonesplitter");
            t.lands(P0, "Wastes", 1);
            act(t, P0, sword, "equip", &[obj(a)]).expect("equip");
            stacked(t, 1, "an ability targets it");
            t.resolve_all();
            casts_first(t, "Seeds of Strength", &[obj(a), obj(a), obj(bear)], 1);
            counter_top(t);
            t.resolve_all();
            // A copy of a spell that targets it.
            let s = cast_n(t, P0, "Giant Growth", &[obj(a)], 1);
            counter_top(t);
            cast_n(t, P0, "Twincast", &[obj(s)], 0);
            t.resolve();
            stacked(t, 2, "the copy was created");
            t.resolve_all();
            let l = Look {
                rest: Rest::Any,
                ..may_take(3)
            };
            let yes = ["Glorious Anthem", "Pacifism", "Courser of Kruphix"];
            let no = ["Forest", "Grizzly Bears", "Sol Ring", "Shock"];
            looks(t, &l, &yes, &no, |t| {
                t.resolve_all();
                casts_first(t, "Giant Growth", &[obj(a)], 1);
                None
            });
        }),
        // "Whenever you cast a Spirit or Arcane spell, reveal the top three cards of your
        // library. Put all land cards revealed this way into your hand and the rest on the
        // bottom of your library in any order."
        ("Elder Pine of Jukai", |t, n| {
            t.battlefield(P0, n);
            turn_cast(t, P0, "Grizzly Bears", &[], 0);
            turn_cast(t, P0, "Divination", &[], 0);
            turn_cast(t, P1, "Reach Through Mists", &[], 0);
            turn_cast(t, P1, "Wandering Ones", &[], 0);
            t.resolve_all();
            let l = Look {
                rest: Rest::Any,
                show: Show::All,
                take: (99, 99),
                ..may_take(3)
            };
            let yes = ["Forest", "Dryad Arbor", "Wastes"];
            let no = ["Grizzly Bears", "Rampant Growth", "Kazandu Mammoth"];
            let mut kinds = ["Wandering Ones", "Reach Through Mists"]
                .into_iter()
                .cycle();
            looks(t, &l, &yes, &no, |t| {
                turn_cast(t, P0, kinds.next().unwrap(), &[], 1);
                None
            });
            // All three, two, or none.
            for (names, hits) in [
                (["Forest", "Wastes", "Island", "Forest"], vec![0, 1, 2]),
                (["Forest", "Shock", "Island", "Forest"], vec![0, 2]),
                (["Memnite", "Shock", "Sol Ring", "Forest"], vec![]),
            ] {
                turn_cast(t, P0, "Reach Through Mists", &[], 1);
                look1(t, &names, &hits, &hits, &l, &[]);
            }
        }),
        // "Magecraft — Whenever you cast or copy an instant or sorcery spell, look at the top
        // three cards of your library. You may reveal a land card from among them and put that
        // card into your hand. Put the rest on the bottom of your library in any order."
        ("Quandrix Apprentice", |t, n| {
            cr!("707.10");
            ruling!(
                "Quandrix Apprentice",
                "this will also cause the magecraft ability to trigger"
            );
            t.battlefield(P0, n);
            turn_cast(t, P0, "Grizzly Bears", &[], 0);
            turn_cast(t, P0, "Sol Ring", &[], 0);
            turn_cast(t, P1, "Shock", &[pl(P0)], 0);
            // P1 copies P0's spell; and P0 a creature spell of theirs.
            let s = turn_cast(t, P0, "Divination", &[], 1);
            cast_n(t, P1, "Twincast", &[obj(s)], 0);
            t.resolve();
            stacked(t, 3, "P1 copied the spell");
            t.resolve_all();
            let s = turn_cast(t, P0, "Grizzly Bears", &[], 0);
            cast_n(t, P0, "Double Major", &[obj(s)], 1);
            counter_top(t);
            t.resolve();
            stacked(t, 2, "a creature spell was copied");
            t.resolve_all();
            let l = Look {
                rest: Rest::Any,
                ..may_take(3)
            };
            let yes = ["Forest", "Dryad Arbor", "Wastes"];
            let no = ["Grizzly Bears", "Rampant Growth", "Kazandu Mammoth"];
            let mut k = 0;
            looks(t, &l, &yes, &no, |t| {
                t.resolve_all();
                jump(t, P0);
                k += 1;
                if k % 3 == 0 {
                    let s = match k % 2 {
                        0 => cast_n(t, P0, "Divination", &[], 1),
                        _ => cast_n(t, P0, "Shock", &[pl(P1)], 1),
                    };
                    counter_top(t);
                    cast_n(t, P0, "Twincast", &[obj(s)], 1);
                    counter_top(t);
                    t.resolve();
                    stacked(t, 3, "the spell was copied");
                } else {
                    let c = if k % 3 == 1 {
                        "Reach Through Mists"
                    } else {
                        "Divination"
                    };
                    turn_cast(t, P0, c, &[], 1);
                }
                None
            });
        }),
        // "Whenever you cast your first spell during each opponent's turn, look at the top two
        // cards of your library. Put one of those cards into your hand and the other into your
        // graveyard."
        ("Nymris, Oona's Trickster", |_, n| {
            use super::vg4g_common::cast_n;
            let t = &mut three();
            t.battlefield(P0, n);
            cast_n(t, P0, "Reach Through Mists", &[], 0);
            let l = Look {
                take: (1, 1),
                show: Show::None,
                rest: Rest::Yard,
                ..may_take(2)
            };
            let yes = ["Forest", "Grizzly Bears", "Shock", "Sol Ring", "Divination"];
            let mut who = [P1, P2].into_iter().cycle();
            looks(t, &l, &yes, &[], |t| {
                let p = who.next().unwrap();
                next_main(t, p);
                cast_n(t, p, "Shock", &[pl(P0)], 0);
                cast_n(t, P0, "Reach Through Mists", &[], 1);
                None
            });
            t.resolve_all();
            cast_n(t, P0, "Reach Through Mists", &[], 0);
            my_next(t);
            cast_n(t, P0, "Reach Through Mists", &[], 0);
        }),
        // "Whenever you commit a crime, look at the top five cards of your library. You may put a
        // land card from among them onto the battlefield tapped. Put the rest on the bottom of
        // your library in a random order. This ability triggers only once each turn."
        ("Freestrider Lookout", |t, n| {
            cr!("700.13");
            ruling!(
                "Freestrider Lookout",
                "at least one card in an opponent’s graveyard"
            );
            ruling!(
                "Freestrider Lookout",
                "doesn’t have to have resolved yet or at all"
            );
            t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            let tim = t.battlefield(P0, "Prodigal Sorcerer");
            cast_n(t, P0, "Giant Growth", &[obj(bear)], 0);
            turn_cast(t, P0, "Divination", &[], 0);
            turn_cast(t, P1, "Shock", &[pl(P0)], 0);
            t.resolve_all();
            let l = Look {
                to: To::Tapped,
                show: Show::None,
                ..may_take(5)
            };
            let yes = ["Forest", "Dryad Arbor", "Evolving Wilds", "Wastes"];
            let no = [
                "Grizzly Bears",
                "Rampant Growth",
                "Kazandu Mammoth",
                "Sol Ring",
            ];
            let mut k = 0;
            looks(t, &l, &yes, &no, |t| {
                fresh(t);
                t.resolve_all();
                match k % 5 {
                    0 => drop(cast_n(t, P0, "Shock", &[pl(P1)], 1)),
                    1 => drop(cast_n(t, P0, "Giant Growth", &[obj(giant)], 1)),
                    2 => {
                        untap(t, tim);
                        act(t, P0, tim, "damage", &[pl(P1)]).expect("its ability");
                        stacked(t, 2, "the ability targets P1");
                    }
                    3 => {
                        let c = t.graveyard(P1, "Forest");
                        cast_n(t, P0, "Coffin Purge", &[obj(c)], 1);
                    }
                    _ => {
                        let s = cast_n(t, P1, "Reach Through Mists", &[], 0);
                        cast_n(t, P0, "Counterspell", &[obj(s)], 1);
                    }
                }
                k += 1;
                None
            });
            t.resolve_all();
            cast_n(t, P0, "Shock", &[pl(P1)], 0);
        }),
    ]);
}
