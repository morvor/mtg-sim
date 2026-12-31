//! verified-gap-6 (chunk 3): triggered abilities that look at or reveal the top cards of a
//! library, second part: at the beginning of a step, permanents that enter with a target, a
//! condition or a kicker, cards revealed from the top (all of a number, or until one of a
//! kind), scry first, and permanents that transform, exploit or enter besides the source.

use super::vg6e_common::*;

/// "Look at the top `n` cards of your library. Put one of them into your hand and the rest
/// `rest`".
const fn one_of(n: usize, rest: Rest) -> Look<'static> {
    Look {
        take: (1, 1),
        show: Show::None,
        rest,
        ..may_take(n)
    }
}

/// "Reveal the top `n` cards of your library. ... `take` cards from among them into your hand
/// ... the rest on the bottom of your library in a random order."
const fn revealing(n: usize, take: (u32, u32)) -> Look<'static> {
    Look {
        take,
        show: Show::All,
        ..may_take(n)
    }
}

#[test]
fn vg6e_look_at_a_step() {
    cr!("603.2b");
    cases(&[
        // "At the beginning of combat on your turn, look at the top five cards of your library.
        // You may put a creature card from among them onto the battlefield. Put the rest on the
        // bottom of your library in a random order."
        ("Web of Life and Destiny", |t, n| {
            t.battlefield(P0, n);
            let l = Look {
                to: To::Field,
                show: Show::None,
                ..may_take(5)
            };
            let yes = ["Grizzly Bears", "Memnite", "Dryad Arbor", "Craw Wurm"];
            let no = [
                "Forest",
                "Smuggler's Copter",
                "Tarfire",
                "Jace Beleren",
                "Sol Ring",
            ];
            looks(t, &l, &yes, &no, |t| {
                mine_only(t, Step::BeginningOfCombat, 1);
                None
            });
        }),
        // "Raid — At the beginning of your end step, if you attacked this turn, reveal the top
        // card of your library and put that card into your hand. You lose life equal to the
        // card's mana value."
        ("Ruin Raider", |t, n| {
            cr!("603.4", "202.3");
            ruling!(
                "Ruin Raider",
                "based on the combined mana cost of its two halves"
            );
            ruling!("Ruin Raider", "doesn't have a mana cost");
            ruling!("Ruin Raider", "X is considered to be 0");
            ruling!("Ruin Raider", "wasn't on the battlefield when you attacked");
            ruling!("Ruin Raider", "doesn't have to still be on the battlefield");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, n);
            // P1 attacked, in P1's turn; P0 didn't.
            next_main(t, P1);
            let giant = t.battlefield(P1, "Hill Giant");
            attack_as(t, &[(giant, pl(P0))], 0);
            trigger_at(t, P1, Step::End, 0);
            trigger_at(t, P0, Step::End, 0);
            goes(t, r, Zone::Hand(P0), 0);
            my_next(t);
            attack_p1(t, &[bear]);
            // In another player's end step (of the same turn, by a jump), nothing.
            let f = &mut fork(t);
            f.battlefield(P0, n);
            jump(f, P1);
            trigger_at(f, P1, Step::End, 0);
            t.battlefield(P0, n);
            dying(t, bear, 0);
            trigger_at(t, P0, Step::End, 1);
            let want = ["Fire // Ice@L0 -> H0", "P0 life -4"];
            tops(t, &["Fire // Ice", "Shock"], &[], &want, &["Fire // Ice"]);
            trigger_at(t, P1, Step::End, 0);
            for (c, lost) in [("Blaze", 1), ("Forest", 0), ("Craw Wurm", 6)] {
                my_next(t);
                let m = t.battlefield(P0, "Savannah Lions");
                attack_p1(t, &[m]);
                trigger_at(t, P0, Step::End, 1);
                let (a, b) = (format!("{c}@L0 -> H0"), format!("P0 life -{lost}"));
                let want = if lost > 0 { vec![&a, &b] } else { vec![&a] };
                let want: Vec<&str> = want.iter().map(|x| x.as_str()).collect();
                tops(t, &[c, "Shock"], &[], &want, &[c]);
            }
        }),
        // "At the beginning of your end step, you may reveal the top card of your library. If
        // you do, each opponent loses life equal to that card's mana value."
        ("Baneful Omen", |_, n| {
            cr!("202.3", "118.12");
            let t = &mut three();
            t.battlefield(P0, n);
            for (c, yes, lost) in [
                ("Hill Giant", true, 4),
                ("Hill Giant", false, 0),
                ("Forest", true, 0),
                ("Fire // Ice", true, 4),
            ] {
                mine_only(t, Step::End, 1);
                let l = [1, 2].map(|p| format!("P{p} life -{lost}"));
                let l: Vec<&str> = l.iter().map(|x| x.as_str()).collect();
                let want = if lost > 0 { &l[..] } else { &[] };
                let seen = if yes { &[c][..] } else { &[] };
                tops(t, &[c, "Shock"], &[yes], want, seen);
                on_top(t, c);
            }
        }),
        // "At the beginning of your end step, you may sacrifice a creature. If you do, look at
        // the top X cards of your library, where X is that creature's mana value. You may put a
        // creature card from among them onto the battlefield. Put the rest on the bottom of your
        // library in a random order."
        ("Industrial Advancement", |t, n| {
            cr!("118.12", "608.2h");
            t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Savannah Lions");
            let mine = [
                t.battlefield(P0, "Grizzly Bears"),
                token(t, P0),
                lent(t, "Savannah Lions"),
            ];
            let l = Look {
                to: To::Field,
                show: Show::None,
                ..may_take(4)
            };
            let four = ["Forest", "Watchwolf", "Tarfire", "Dryad Arbor", "Watchwolf"];
            for (names, hits, take) in [
                (four, vec![1, 3], vec![1]),
                (four, vec![1, 3], vec![]),
                (
                    ["Forest", "Shock", "Sol Ring", "Island", "Watchwolf"],
                    vec![],
                    vec![],
                ),
            ] {
                let giant = t.battlefield(P0, "Hill Giant");
                mine_only(t, Step::End, 1);
                let mut mine = objs(&mine);
                mine.push(obj(giant));
                mine.extend(t.named_on_battlefield("Watchwolf").iter().map(|i| obj(*i)));
                let x = More {
                    yes: 1,
                    before: Some((mine, vec![obj(giant)], (1, 1))),
                    ..More::default()
                };
                let also = ["Hill Giant@0 -> G0"];
                look1_more(t, &names, &hits, &take, &l, &also, &x);
            }
            mine_only(t, Step::End, 1);
            declined(t);
            // X is 0.
            let m = t.battlefield(P0, "Memnite");
            mine_only(t, Step::End, 1);
            let mut mine = objs(&mine);
            mine.push(obj(m));
            mine.extend(t.named_on_battlefield("Watchwolf").iter().map(|i| obj(*i)));
            let x = More {
                yes: 1,
                before: Some((mine, vec![obj(m)], (1, 1))),
                ..More::default()
            };
            let l = Look { n: 0, ..l };
            look1_more(t, &["Watchwolf"], &[], &[], &l, &["Memnite@0 -> G0"], &x);
        }),
        // "At the beginning of your upkeep, you may look at the top three cards of your library,
        // then put them back in any order."
        ("Mirri's Guile", |t, n| {
            t.battlefield(P0, n);
            mine_only(t, Step::Upkeep, 1);
            reorders(t, P0, 3, true, &[]);
            mine_only(t, Step::Upkeep, 1);
            let lib = all_of(t, P0);
            declined(t);
            assert_eq!(all_of(t, P0), lib);
        }),
    ]);
}

#[test]
fn vg6e_look_saga() {
    cases(&[
        // "I — Scry 4, then you may reveal the top card of your library. If a planeswalker card
        // is revealed this way, put it into your hand."
        ("Urza Assembles the Titans", |t, n| {
            cr!("702.155a", "702.155b", "701.22a");
            let begin = |t: &mut TestGame, chapter: i64| {
                t.answer(P0, DecisionKind::Number, Answer::Number(chapter));
                let s = t.enter(P0, n);
                stacked(t, 1, "it entered");
                assert_eq!(t.counters(s, "lore"), chapter as u32);
                s
            };
            let names = ["Forest", "Shock", "Sol Ring", "Jace Beleren", "Divination"];
            let s = begin(t, 1);
            let want = ["Jace Beleren@L0 -> H0"];
            scry_tops(t, 4, 3, &names, &[true], &want, &["Jace Beleren"]);
            on_top(t, "Divination");
            vanish(t, s);
            let s = begin(t, 1);
            scry_tops(t, 4, 3, &names, &[false], &[], &[]);
            on_top(t, "Jace Beleren");
            vanish(t, s);
            let s = begin(t, 1);
            scry_tops(t, 4, 2, &names, &[true], &[], &["Sol Ring"]);
            on_top(t, "Sol Ring");
            vanish(t, s);
            begin(t, 2);
            let from = t.asked().len();
            t.resolve_all();
            let scry = |(_, d): &(PlayerId, Decision)| matches!(d, Decision::Scry { .. });
            assert!(!t.asked()[from..].iter().any(scry), "chapter II");
        }),
    ]);
}

#[test]
fn vg6e_look_enters_and_a_condition() {
    cases(&[
        // "When this creature enters, exile up to one target creature card from a graveyard. If
        // a card is put into exile this way, look at the top three cards of your library, then
        // put one of those cards into your hand and the rest into your graveyard."
        ("Corpse Appraiser", |_, n| {
            cr!("115.6", "608.2b", "608.2c");
            let t = &mut three();
            t.battlefield(P1, "Watchwolf");
            t.graveyard(P0, "Shock");
            t.graveyard(P2, "Smuggler's Copter");
            t.graveyard(P2, "Forest");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let names = ["Forest", "Sol Ring", "Shock", "Divination"];
            let l = one_of(3, Rest::Yard);
            for take in 0..3 {
                let giant = t.graveyard(P2, "Hill Giant");
                let c = came_at(t, n, &[obj(giant)]);
                offered_n(t, (0, 1), &objs(&[bear, giant]));
                look1(t, &names, &[0, 1, 2], &[take], &l, &["Hill Giant@G2 -> X"]);
                vanish(t, c);
            }
            // No target, and one that's gone.
            t.answer_targets(P0, &[]);
            let c = came(t, n);
            res1(t, &[]);
            vanish(t, c);
            came_at(t, n, &[obj(bear)]);
            moves_only(t, bear, Zone::Hand(P0));
            res1(t, &[]);
        }),
        // "When this creature enters, if it was kicked, look at the top three cards of your
        // library. Put one of them into your hand and the rest on the bottom of your library in
        // any order."
        ("Vineshaper Prodigy", |t, n| {
            cr!("603.4", "401.4", "707.2", "707.10f");
            ruling!(
                "Vineshaper Prodigy",
                "without casting it, you can't kick it"
            );
            ruling!(
                "Vineshaper Prodigy",
                "the new permanent isn't kicked, even if"
            );
            ruling!("Vineshaper Prodigy", "the copy is also kicked");
            let kick = ["Island", "Wastes"];
            let yes = ["Forest", "Grizzly Bears", "Shock", "Sol Ring", "Divination"];
            looks(t, &one_of(3, Rest::Any), &yes, &[], |t| {
                Some(cast_kicked(t, n, &kick, &[], true, 1))
            });
            cast_kicked(t, n, &kick, &[], false, 0);
            enters(t, P0, n, 0);
            // A copy of the kicked permanent isn't kicked; one of the kicked spell is.
            let k = cast_kicked(t, n, &kick, &[], true, 1);
            t.resolve();
            cast_n(t, P0, "Cackling Counterpart", &[obj(k)], 0);
            t.resolve();
            stacked(t, 0, "a token copy entered");
            let c = pay(t, P0, n);
            t.lands(P0, "Island", 1);
            t.lands(P0, "Wastes", 1);
            let s = t.cast(P0, c).kicked(true).go();
            cast_n(t, P0, "Double Major", &[obj(s)], 0);
            t.resolve();
            assert_eq!(t.stack_len(), 2, "the spell and its copy");
            t.resolve();
            stacked(t, 2, "the copy became a token");
        }),
        // "When this creature enters, look at the top four cards of your library. You may reveal
        // a land card from among them and put it into your hand. Put the rest on the bottom of
        // your library in a random order. If you didn't put a card into your hand this way,
        // proliferate."
        ("Contagious Vorrac", |t, n| {
            cr!("701.34a");
            ruling!(
                "Contagious Vorrac",
                "including ones controlled by opponents"
            );
            ruling!(
                "Contagious Vorrac",
                "You don't have to choose every permanent or player"
            );
            let bear = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Watchwolf");
            plus(t, bear, 1);
            plus(t, giant, 1);
            t.g.add_counters(pl(P1), "poison", 1, None);
            let l = may_take(4);
            let hit = [
                "Grizzly Bears",
                "Forest",
                "Rampant Growth",
                "Dryad Arbor",
                "Forest",
            ];
            let miss = [
                "Kazandu Mammoth",
                "Sol Ring",
                "Rampant Growth",
                "Memnite",
                "Forest",
            ];
            for take in [1, 3] {
                let c = came(t, n);
                look1(t, &hit, &[1, 3], &[take], &l, &[]);
                vanish(t, c);
            }
            let all = vec![obj(bear), obj(giant), pl(P1)];
            for (k, (names, hits)) in [(hit, vec![1, 3]), (miss, vec![])].iter().enumerate() {
                let c = came(t, n);
                let x = More {
                    after: Some((all.clone(), vec![obj(giant), pl(P1)], (0, 3))),
                    ..More::default()
                };
                let also = [
                    format!("Hill Giant@1 +1/+1={}", k + 2),
                    format!("Hill Giant@1 {}/{}", k + 5, k + 5),
                    format!("P1 poison={}", k + 2),
                ];
                let also: Vec<&str> = also.iter().map(|x| x.as_str()).collect();
                look1_more(t, names, hits, &[], &l, &also, &x);
                vanish(t, c);
            }
        }),
        // "Domain — When this creature enters, look at the top X cards of your library, where X
        // is the number of basic land types among lands you control. You may put one of those
        // cards on top of your library. Put the rest on the bottom of your library in a random
        // order."
        ("Voda Sea Scavenger", |t, n| {
            cr!("305.6", "207.2c");
            ruling!("Voda Sea Scavenger", "not how many lands you control");
            ruling!("Voda Sea Scavenger", "don’t contribute to domain abilities");
            let yes = ["Forest", "Grizzly Bears", "Shock", "Sol Ring", "Divination"];
            let l = |n: usize| Look {
                to: To::Top,
                show: Show::None,
                yn: true,
                ..may_take(n)
            };
            t.battlefield(P1, "Mountain");
            t.battlefield(P0, "Forgotten Monument");
            // X is 0.
            let c = came(t, n);
            look1(t, &["Forest"], &[], &[], &l(0), &[]);
            vanish(t, c);
            for land in ["Forest", "Forest", "Tropical Island"] {
                t.battlefield(P0, land);
            }
            looks(t, &l(2), &yes, &[], |t| Some(came(t, n)));
            t.battlefield(P0, "Swamp");
            looks(t, &l(3), &yes, &[], |t| Some(came(t, n)));
        }),
    ]);
}

#[test]
fn vg6e_look_at_a_players_library() {
    cases(&[
        // "When this creature enters, look at the top card of target opponent's library."
        ("Saheeli's Silverwing", |_, n| {
            let t = &mut three();
            came_at(t, n, &[pl(P2)]);
            only_players(t, &[P1, P2]);
            only_looks(t);
        }),
        // "When this creature enters, look at the top card of target player's library."
        ("Merfolk Observer", |_, n| {
            let t = &mut three();
            for p in [P0, P1] {
                came_at(t, n, &[pl(p)]);
                only_players(t, &[P0, P1, P2]);
                only_looks(t);
            }
        }),
        // As Merfolk Observer.
        ("Dewdrop Spy", |_, n| {
            let t = &mut three();
            for p in [P0, P2] {
                came_at(t, n, &[pl(p)]);
                only_players(t, &[P0, P1, P2]);
                only_looks(t);
            }
        }),
        // "When this creature enters, look at the top three cards of target player's library,
        // then put them back in any order."
        ("Architects of Will", |_, n| {
            let t = &mut three();
            for p in [P1, P0] {
                came_at(t, n, &[pl(p)]);
                only_players(t, &[P0, P1, P2]);
                reorders(t, p, 3, false, &[]);
            }
        }),
        // "When this creature enters, look at the top three cards of your library, then put them
        // back in any order. You may shuffle. Draw a card."
        ("Pondering Mage", |t, n| {
            cr!("701.24a", "121.1");
            let run = |t: &mut TestGame, shuffle: bool| {
                let ids = seed(t, P0, &["Island", "Forest", "Shock", "Sol Ring"]);
                // Top first: the Sol Ring, the Shock, the Forest. The Forest goes on top, then
                // the Sol Ring.
                let order = Answer::Indices(vec![2, 0, 1]);
                t.answer(P0, DecisionKind::Order, order);
                t.answer_yes(P0, shuffle);
                let (from, s) = (t.asked().len(), snap(t));
                let hand = hand_ids(t, P0).len();
                t.resolve();
                let asked: Vec<_> = t.asked().split_off(from);
                assert!(asked.iter().all(|(p, _)| *p == P0));
                assert!(matches!(asked[0].1, Decision::Order { .. }));
                assert!(matches!(asked[1].1, Decision::YesNo { .. }));
                assert_eq!(asked.len(), 2);
                if shuffle {
                    let v = s.changes(t);
                    assert!(v.contains(&"P0 shuffles".to_string()), "{v:?}");
                    assert_eq!(v.len(), 2, "and one card drawn: {v:?}");
                    assert_eq!(hand_ids(t, P0).len(), hand + 1);
                } else {
                    s.diff(t, &["Forest@L0 -> H0"]);
                    let lib = all_of(t, P0);
                    let want = [ids[0], ids[2], ids[3]];
                    assert_eq!(lib[lib.len() - 3..], want, "in P0's order");
                }
            };
            for shuffle in [false, true] {
                came(t, n);
                run(&mut elsewhere(t), shuffle);
                run(t, shuffle);
            }
        }),
    ]);
}

#[test]
fn vg6e_reveal_top_cards() {
    cases(&[
        // "When this enchantment enters, reveal the top five cards of your library. Put a land
        // card from among them onto the battlefield tapped and the rest into your graveyard."
        ("Hit It!", |t, n| {
            ruling!("Hit It!", "you must put one onto the battlefield");
            let l = Look {
                to: To::Tapped,
                rest: Rest::Yard,
                ..revealing(5, (1, 1))
            };
            let yes = ["Forest", "Dryad Arbor", "Evolving Wilds"];
            let no = [
                "Grizzly Bears",
                "Rampant Growth",
                "Kazandu Mammoth",
                "Sol Ring",
            ];
            enter_looks(t, n, l, &yes, &no);
        }),
        // "When this creature enters, reveal the top four cards of your library. You may put a
        // land card from among them into your hand. Put the rest into your graveyard."
        ("Satyr Wayfinder", |t, n| {
            let l = Look {
                rest: Rest::Yard,
                ..revealing(4, (0, 1))
            };
            let yes = ["Forest", "Dryad Arbor", "Evolving Wilds"];
            let no = [
                "Grizzly Bears",
                "Rampant Growth",
                "Kazandu Mammoth",
                "Sol Ring",
            ];
            enter_looks(t, n, l, &yes, &no);
        }),
        // "When Torsten enters, reveal the top seven cards of your library. Put any number of
        // creature and/or land cards from among them into your hand and the rest on the bottom
        // of your library in a random order."
        ("Torsten, Founder of Benalia", |t, n| {
            let l = revealing(7, (0, 7));
            let yes = [
                "Forest",
                "Grizzly Bears",
                "Dryad Arbor",
                "Memnite",
                "Wastes",
            ];
            let no = [
                "Shock",
                "Smuggler's Copter",
                "Glorious Anthem",
                "Jace Beleren",
            ];
            enter_looks(t, n, l, &yes, &no);
            // Two of one kind, some of those there are.
            let c = came(t, n);
            let names = [
                "Forest",
                "Shock",
                "Wastes",
                "Grizzly Bears",
                "Memnite",
                "Sol Ring",
                "Island",
                "Forest",
            ];
            look1(t, &names, &[0, 2, 3, 4, 6], &[0, 2, 4], &l, &[]);
            vanish(t, c);
            came(t, n);
            let names = ["Forest"; 8];
            look1(
                t,
                &names,
                &[0, 1, 2, 3, 4, 5, 6],
                &[0, 1, 2, 3, 4, 5, 6],
                &l,
                &[],
            );
        }),
        // "When Muxus enters, reveal the top six cards of your library. Put all Goblin creature
        // cards with mana value 5 or less from among them onto the battlefield and the rest on
        // the bottom of your library in a random order."
        ("Muxus, Goblin Grandee", |t, n| {
            ruling!("Muxus, Goblin Grandee", "X is considered to be 0");
            let l = Look {
                to: To::Field,
                ..revealing(6, (99, 99))
            };
            let yes = [
                "Battle Squadron",
                "Mogg Fanatic",
                "Grenzo, Dungeon Warden",
                "Woodland Changeling",
            ];
            let no = [
                "Ponyback Brigade",
                "Boggart Shenanigans",
                "Grizzly Bears",
                "Forest",
                "Memnite",
            ];
            looks(t, &l, &yes, &no, |t| {
                for i in t.g.battlefield.clone() {
                    vanish(t, i);
                }
                Some(came(t, n))
            });
        }),
        // "When Adéwalé enters, reveal the top six cards of your library. Put an Assassin,
        // Pirate, or Vehicle card from among them into your hand and the rest on the bottom of
        // your library in a random order."
        ("Adéwalé, Breaker of Chains", |t, n| {
            let yes = [
                "Hired Poisoner",
                "Talas Merchant",
                "Smuggler's Copter",
                "Woodland Changeling",
            ];
            let no = [
                "Coral Merfolk",
                "Sol Ring",
                "Bonesplitter",
                "Forest",
                "Memnite",
            ];
            enter_looks(t, n, revealing(6, (1, 1)), &yes, &no);
        }),
    ]);
}

#[test]
fn vg6e_reveal_after_scrying() {
    cr!("701.22a", "701.20a");
    cases(&[
        // "When this creature enters, scry 1, then reveal the top card of your library. This
        // creature gets -X/-X until end of turn, where X is that card's mana value."
        ("Putrid Cyclops", |t, n| {
            cr!("202.3", "514.2");
            let c = t.enter(P0, n);
            stacked(t, 1, "it entered");
            let names = ["Hill Giant", "Watchwolf", "Shock"];
            let want = ["Putrid Cyclops@0 1/1"];
            scry_tops(t, 1, 1, &names, &[], &want, &["Watchwolf"]);
            on_top(t, "Watchwolf");
            t.advance_to(P0, Step::End);
            assert_eq!(t.pt(c), (1, 1));
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(t.pt(c), (3, 3));
            vanish(t, c);
            let c = came(t, n);
            let names = ["Mogg Fanatic", "Watchwolf"];
            let want = ["Putrid Cyclops@0 2/2"];
            scry_tops(t, 1, 0, &names, &[], &want, &["Mogg Fanatic"]);
            vanish(t, c);
            came(t, n);
            scry_tops(t, 1, 0, &["Forest", "Shock"], &[], &[], &["Forest"]);
        }),
        // "When this creature enters, scry 2, then reveal the top card of your library. If it's a
        // creature card, put it into your hand."
        ("Llanowar Empath", |t, n| {
            came(t, n);
            let names = ["Hill Giant", "Shock", "Watchwolf", "Memnite"];
            let want = ["Watchwolf@L0 -> H0"];
            scry_tops(t, 2, 2, &names, &[], &want, &["Watchwolf"]);
            on_top(t, "Memnite");
            for (c, creature) in [
                ("Dryad Arbor", true),
                ("Smuggler's Copter", false),
                ("Forest", false),
                ("Memnite", true),
            ] {
                came(t, n);
                let want = format!("{c}@L0 -> H0");
                let want = if creature {
                    vec![want.as_str()]
                } else {
                    vec![]
                };
                scry_tops(t, 2, 1, &["Watchwolf", c, "Shock"], &[], &want, &[c]);
                on_top(t, if creature { "Shock" } else { c });
            }
        }),
    ]);
}

#[test]
fn vg6e_reveal_until() {
    cr!("701.20a");
    cases(&[
        // "Temporal Foresight — When this creature enters, reveal cards from the top of your
        // library until you reveal a nonland card with mana value 3 or greater. Exile that card
        // with three time counters on it. If it doesn't have suspend, it gains suspend. Put the
        // rest of the revealed cards on the bottom of your library in a random order."
        ("Sibylline Soothsayer", |t, n| {
            cr!("702.62a", "702.62b");
            ruling!(
                "Sibylline Soothsayer",
                "Cards exiled with suspend are exiled face up"
            );
            ruling!(
                "Sibylline Soothsayer",
                "Instead, as the second triggered ability resolves"
            );
            let l = Look {
                to: To::As("X time=3"),
                ..may_take(0)
            };
            let x = More::default();
            let c = came(t, n);
            let rest = ["Forest", "Grizzly Bears", "Blaze", "Dryad Arbor"];
            reveals_until(t, &rest, "Divination", &l, &x);
            vanish(t, c);
            let d = t.g.exile.iter().copied();
            let d = d.filter(|i| t.obj(*i).chars.name == "Divination").last();
            let d = d.expect("the exiled card");
            assert_eq!(instances(t, d, K::Suspend), 1, "it gained suspend");
            let f = &mut fork(t);
            for left in [2, 1] {
                mine_only(f, Step::Upkeep, 1);
                res_here(f, &[&format!("Divination@X time={left}")]);
            }
            mine_only(f, Step::Upkeep, 1);
            f.resolve();
            stacked(f, 1, "the last time counter was removed");
            f.answer_yes(P0, true);
            let hand = f.hand_size(P0);
            f.resolve_all();
            assert_eq!(f.hand_size(P0), hand + 2, "it was cast");
            assert_eq!(f.zone(d), Zone::Graveyard(P0));
            // The first one revealed, of each type; and one that has suspend itself.
            for found in [
                "Hill Giant",
                "Manalith",
                "Glorious Anthem",
                "Jace Beleren",
                "Jace's Ingenuity",
                "Invasion of Zendikar",
            ] {
                let c = came(t, n);
                reveals_until(t, &[], found, &l, &x);
                vanish(t, c);
            }
            came(t, n);
            reveals_until(t, &["Lay of the Land"], "Rift Bolt", &l, &x);
            let r = t.g.exile.iter().copied();
            let r = r.filter(|i| t.obj(*i).chars.name == "Rift Bolt").last();
            assert_eq!(instances(t, r.unwrap(), K::Suspend), 1, "it had suspend");
        }),
        // "Whenever a commander you control enters or attacks, put a +1/+1 counter on it, then
        // reveal cards from the top of your library until you reveal a land card. Put that card
        // onto the battlefield tapped and the rest on the bottom of your library in a random
        // order."
        ("Janice Rand, Essential Aide", |t, n| {
            cr!("903.3d");
            ruling!(
                "Janice Rand, Essential Aide",
                "any commander you control, not only your"
            );
            let j = t.battlefield(P0, n);
            let l = |a: &'static [&'static str]| Look {
                to: To::Tapped,
                then: a,
                ..may_take(0)
            };
            let x = More::default();
            let isa = t.command(P0, "Isamaru, Hound of Konda");
            crown(t, isa);
            put_in(t, isa, 1);
            let rest = ["Shock", "Kazandu Mammoth", "Sol Ring"];
            let also = &[
                "Isamaru, Hound of Konda@0 +1/+1=1",
                "Isamaru, Hound of Konda@0 3/3",
            ];
            reveals_until(t, &rest, "Dryad Arbor", &l(also), &x);
            // One another player owns: P1's commander attacks for P0.
            let theirs = lent(t, "Craw Wurm");
            crown(t, theirs);
            let bear = t.battlefield(P0, "Grizzly Bears");
            my_next(t);
            attack_as(t, &[(theirs, pl(P1)), (bear, pl(P1))], 1);
            let also = &["Craw Wurm@0 +1/+1=1", "Craw Wurm@0 7/5"];
            reveals_until(t, &["Grizzly Bears"], "Forest", &l(also), &x);
            end_combat(t);
            my_next(t);
            attack_as(t, &[(bear, pl(P1)), (j, pl(P1))], 0);
            end_combat(t);
            // Herself; without tapping, too; and in another player's turn.
            my_next(t);
            life_is(t, P1, 20);
            crown(t, j);
            attack_as(t, &[(j, pl(P1))], 1);
            end_combat(t);
            let angel = t.command(P0, "Serra Angel");
            crown(t, angel);
            next_main(t, P1);
            let angel = put_in(t, angel, 1);
            t.resolve_all();
            my_next(t);
            life_is(t, P1, 20);
            attack_as(t, &[(angel, pl(P1))], 1);
            end_combat(t);
            // Not a commander, and a commander an opponent controls.
            enters(t, P0, "Isamaru, Hound of Konda", 0);
            let c = t.command(P1, "Hill Giant");
            crown(t, c);
            let c = put_in(t, c, 0);
            next_main(t, P1);
            attack_as(t, &[(c, pl(P0))], 0);
        }),
        // "Whenever a creature you control dies, you may pay {1}. If you do, reveal cards from the
        // top of your library until you reveal a creature card. Put that card into your hand and
        // the rest into your graveyard."
        ("Foster", |t, n| {
            cr!("118.12", "700.4");
            t.battlefield(P0, n);
            let l = Look {
                rest: Rest::Yard,
                then: &["Wastes@0 tapped"],
                ..may_take(0)
            };
            let x = More {
                yes: 1,
                ..More::default()
            };
            let bear = t.battlefield(P0, "Grizzly Bears");
            t.lands(P1, "Wastes", 2);
            next_main(t, P1);
            die_n(t, bear, 1);
            // P0 can't pay.
            res1(t, &[]);
            for (rest, found) in [
                (&["Forest", "Smuggler's Copter", "Shock"][..], "Dryad Arbor"),
                (&[], "Memnite"),
            ] {
                let c = t.battlefield(P0, "Hill Giant");
                t.lands(P0, "Wastes", 1);
                die_n(t, c, 1);
                reveals_until(t, rest, found, &l, &x);
            }
            t.lands(P0, "Wastes", 1);
            let c = t.battlefield(P0, "Hill Giant");
            die_n(t, c, 1);
            declined(t);
            let theirs = t.battlefield(P1, "Hill Giant");
            die_n(t, theirs, 0);
            let ring = t.battlefield(P0, "Sol Ring");
            die_n(t, ring, 0);
            for z in [Zone::Hand(P0), Zone::Exile] {
                let c = t.battlefield(P0, "Hill Giant");
                goes(t, c, z, 0);
            }
        }),
        // "Landfall — Whenever a land you control enters, draw a card. Then if this is the first
        // time this ability has resolved this turn, reveal cards from the top of your library
        // until you reveal a creature card. Put that card onto the battlefield and the rest on
        // the bottom of your library in a random order."
        ("Nissa, Leyline Tamer", |t, n| {
            t.battlefield(P0, n);
            let l = Look {
                to: To::Field,
                then: &["Sol Ring@L0 -> H0"],
                ..may_take(0)
            };
            let x = More {
                above: Some("Sol Ring"),
                ..More::default()
            };
            enters(t, P1, "Forest", 0);
            enters(t, P0, "Sol Ring", 0);
            for (rest, found) in [
                (
                    &["Forest", "Smuggler's Copter", "Shock"][..],
                    "Grizzly Bears",
                ),
                (&[], "Memnite"),
            ] {
                // Two at once: only the first to resolve reveals cards.
                let c =
                    t.g.create_card_object(mtg_engine::card::card("Wastes"), P0, Zone::Nowhere);
                put_in(t, c, 1);
                enters_n(t, "Forest", 1);
                assert_eq!(t.stack_len(), 2);
                reveals_until(t, rest, found, &l, &x);
                let next = ["Watchwolf", "Craw Wurm", "Shock"];
                tops(t, &next, &[], &["Watchwolf@L0 -> H0"], &[]);
                on_top(t, "Craw Wurm");
                enters_n(t, "Forest", 1);
                tops(t, &next, &[], &["Watchwolf@L0 -> H0"], &[]);
                // Another turn: P1's.
                next_main(t, P1);
            }
        }),
    ]);
}

#[test]
fn vg6e_look_other_events() {
    cases(&[
        // "When this artifact enters, you may look at the top four cards of your library. If you
        // do, reveal up to one land card from among them, then put that card on top of your
        // library and the rest on the bottom in a random order."
        ("Planar Atlas", |t, n| {
            let l = Look {
                to: To::Top,
                may: true,
                ..may_take(4)
            };
            let yes = ["Forest", "Dryad Arbor", "Evolving Wilds"];
            let no = [
                "Grizzly Bears",
                "Rampant Growth",
                "Kazandu Mammoth",
                "Sol Ring",
            ];
            enter_looks(t, n, l, &yes, &no);
        }),
        // "When this creature exploits a creature, look at the top four cards of your library.
        // Put one of them into your hand and the rest into your graveyard."
        ("Gurmag Drowner", |t, n| {
            cr!("702.110a", "702.110b");
            ruling!(
                "Gurmag Drowner",
                "You can sacrifice the creature with exploit"
            );
            ruling!(
                "Gurmag Drowner",
                "you won’t get any bonus from the creature with exploit"
            );
            let l = one_of(4, Rest::Yard);
            let yes = ["Forest", "Grizzly Bears", "Shock", "Sol Ring", "Divination"];
            looks(t, &l, &yes, &[], |t| {
                let bear = t.battlefield(P0, "Grizzly Bears");
                let c = came(t, n);
                t.answer_choose(P0, &[obj(bear)]);
                t.resolve();
                assert!(!t.on_battlefield(bear));
                stacked(t, 1, "it exploited a creature");
                Some(c)
            });
            // Itself.
            let c = came(t, n);
            t.answer_choose(P0, &[obj(c)]);
            t.resolve();
            stacked(t, 1, "it exploited itself");
            let names = ["Forest", "Shock", "Sol Ring", "Island", "Wastes"];
            look1(t, &names, &[0, 1, 2, 3], &[2], &l, &[]);
            // None; and one while it isn't there any more.
            let c = came(t, n);
            t.answer_choose(P0, &[]);
            t.resolve();
            stacked(t, 0, "nothing was sacrificed");
            vanish(t, c);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let c = came(t, n);
            moves_only(t, c, Zone::Hand(P0));
            t.answer_choose(P0, &[obj(bear)]);
            t.resolve();
            assert!(!t.on_battlefield(bear));
            stacked(t, 0, "it wasn't there to exploit it");
            // Another creature exploits one, and one dies otherwise.
            t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            t.enter(P0, "Qarsi Sadist");
            t.answer_choose(P0, &[obj(bear)]);
            t.resolve();
            stacked(t, 1, "only the Sadist exploited a creature");
            t.resolve_all();
            let bear = t.battlefield(P0, "Grizzly Bears");
            sacs(t, P0, bear, 0);
        }),
        // "When this creature transforms into Skyclave Invader, look at the top card of your
        // library. If it's a land card, you may put it onto the battlefield. If you don't put the
        // card onto the battlefield, put it into your hand."
        ("Skyclave Aerialist // Skyclave Invader", |t, n| {
            cr!("701.27a", "603.2");
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Delver of Secrets");
            assert!(mtg_engine::dfc::transform(&mut t.g, other));
            stacked(t, 0, "another creature transformed");
            t.lands(P0, "Wastes", 4);
            t.lands(P0, "Forest", 1);
            act(t, P0, c, "transform", &[]).expect("its ability");
            t.resolve();
            assert_eq!(t.obj_now(c).chars.name, "Skyclave Invader");
            stacked(t, 1, "it transformed");
            for (top, yes, z) in [
                ("Forest", &[true][..], "B0"),
                ("Dryad Arbor", &[true], "B0"),
                ("Forest", &[false], "H0"),
                ("Kazandu Mammoth", &[], "H0"),
                ("Watchwolf", &[], "H0"),
            ] {
                let f = &mut fork(t);
                tops(
                    f,
                    &[top, "Wastes"],
                    yes,
                    &[&format!("{top}@L0 -> {z}")],
                    &[],
                );
                on_top(f, "Wastes");
            }
            t.resolve_all();
            let other = t.battlefield(P0, "Delver of Secrets");
            assert!(mtg_engine::dfc::transform(&mut t.g, other));
            stacked(t, 0, "another creature transformed");
            // Back again, and entering with that face up.
            assert!(mtg_engine::dfc::transform(&mut t.g, c));
            stacked(t, 0, "it transformed into Skyclave Aerialist");
            back_face(t, P0, n);
            stacked(t, 0, "one was put there with its back face up");
        }),
    ]);
}
