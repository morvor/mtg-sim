//! verified-gap-6 (chunk 3): triggered abilities that look at, reveal or exile the top cards of
//! a library, fourth part: commanders, permanents that attack, become tapped or a target or deal
//! damage, and abilities with two trigger events.

use super::vg6e_common::*;

#[test]
fn vg6e_look_when_commanders_enter_or_attack() {
    cases(&[
        // "Whenever your commander enters or attacks, look at the top six cards of your library.
        // You may reveal a legendary creature card from among them and put it into your hand. Put
        // the rest on the bottom of your library in a random order."
        ("Search for Dagger", |t, n| {
            cr!("903.3", "508.3a", "603.6a");
            t.battlefield(P0, n);
            let isa = t.command(P0, "Isamaru, Hound of Konda");
            crown(t, isa);
            let theirs = t.command(P1, "Hill Giant");
            crown(t, theirs);
            let theirs = put_in(t, theirs, 0);
            enters(t, P0, "Rorix Bladewing", 0);
            let bear = t.battlefield(P0, "Grizzly Bears");
            next_main(t, P1);
            attack_as(t, &[(theirs, pl(P0))], 0);
            end_combat(t);
            my_next(t);
            attack_as(t, &[(bear, pl(P1))], 0);
            end_combat(t);
            let yes = ["Rorix Bladewing", "Donatello, Turtle Techie"];
            let no = [
                "Grizzly Bears",
                "The Regalia",
                "Jace Beleren",
                "Forest",
                "Memnite",
                "Barad-dûr",
            ];
            let mut on = isa;
            looks(t, &may_take(6), &yes, &no, |t| {
                if t.zone(on) == Zone::Battlefield {
                    new_turn(t, &[]);
                    let cur = t.g.current(on);
                    // (Not [`attack_as`]: another player's commander isn't "your" one.)
                    super::vg4h_common::attack_as(t, &[(cur, pl(P1)), (bear, pl(P1))], 1);
                } else {
                    on = put_in(t, on, 1);
                }
                None
            });
        }),
    ]);
}

#[test]
fn vg6e_look_when_it_attacks() {
    cases(&[
        // "Whenever this creature attacks and isn't blocked, look at the top card of defending
        // player's library. You may put that card on the bottom of that player's library."
        ("Coral Fighters", |_, n| {
            cr!("509.3g", "701.20e");
            ruling!(
                "Coral Fighters",
                "put onto the battlefield attacking rather than having been"
            );
            let t = &mut three();
            let c = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let wall = t.battlefield(P2, "Wall of Stone");
            unblocked_though_not_declared(t, n, bear, P2);
            attack_as(t, &[(c, pl(P2)), (bear, pl(P2))], 0);
            block_n(t, &[(wall, c)], 0);
            end_combat(t);
            for (p, down) in [(P2, true), (P1, true), (P2, false)] {
                new_turn(t, &[]);
                attack_as(t, &[(c, pl(p)), (bear, pl(P1))], 0);
                t.advance_to(P0, Step::DeclareBlockers);
                stacked(t, 1, "it wasn't blocked");
                let run = |t: &mut TestGame| {
                    let x = t.library_top(p, "Sol Ring");
                    let mut lib = all_of(t, p);
                    t.answer_yes(P0, down);
                    let (from, events) = (t.offered().len(), t.g.turn_events.len());
                    let s = snap(t);
                    t.resolve();
                    s.diff(t, &[]);
                    let d = t.offered().split_off(from);
                    let yn = matches!(d[..], [(P0, Decision::YesNo { .. })]);
                    assert!(yn, "{d:?}");
                    assert_eq!(shown(t, events), vec![], "only P0 sees it");
                    if down {
                        lib.rotate_right(1);
                        lib[0] = t.g.current(x);
                    }
                    assert_eq!(all_of(t, p), lib);
                };
                run(&mut elsewhere(t));
                run(t);
                end_combat(t);
            }
        }),
        // "Whenever Kirk attacks while creatures you control have total power 8 or greater, exile
        // the top card of your library. You may play that card this turn."
        ("Kirk, Enterprising Captain", |t, n| {
            cr!("508.3a");
            ruling!(
                "Kirk, Enterprising Captain",
                "it doesn't matter what the total power"
            );
            ruling!(
                "Kirk, Enterprising Captain",
                "only if you have an available land play"
            );
            let k = t.battlefield(P0, n);
            t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, "Smuggler's Copter");
            let lions = t.battlefield(P0, "Savannah Lions");
            let elite = t.battlefield(P0, "Llanowar Elves");
            attack_as(t, &[(k, pl(P1)), (lions, pl(P1))], 0);
            end_combat(t);
            plus(t, elite, 1);
            new_turn(t, &[]);
            attack_as(t, &[(k, pl(P1))], 1);
            vanish(t, elite);
            exiles_top(t, false, Until::EndOfTurn, &[]);
            end_combat(t);
            t.battlefield(P0, "Craw Wurm");
            new_turn(t, &[]);
            attack_as(t, &[(lions, pl(P1))], 0);
        }),
        // "Delirium — Whenever this creature attacks, if there are four or more card types among
        // cards in your graveyard, look at the top card of your library. If it's a land card, you
        // may put it onto the battlefield. If you don't put the card onto the battlefield, put it
        // into your hand."
        ("Wickerfolk Thresher", |t, n| {
            cr!("508.3a", "603.4", "205.2a");
            let w = t.battlefield(P0, n);
            for c in ["Memnite", "Shock", "Giant Growth"] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Forest");
            t.graveyard(P1, "Divination");
            attack_as(t, &[(w, pl(P1))], 0);
            end_combat(t);
            let land = t.graveyard(P0, "Forest");
            for (top, yes, z) in [
                ("Forest", &[true][..], "B0"),
                ("Dryad Arbor", &[true], "B0"),
                ("Forest", &[false], "H0"),
                ("Kazandu Mammoth", &[], "H0"),
                ("Watchwolf", &[], "H0"),
            ] {
                new_turn(t, &[]);
                attack_as(t, &[(w, pl(P1))], 1);
                tops(
                    t,
                    &[top, "Wastes"],
                    yes,
                    &[&format!("{top}@L0 -> {z}")],
                    &[],
                );
                on_top(t, "Wastes");
                end_combat(t);
            }
            new_turn(t, &[]);
            let bear = t.battlefield(P0, "Grizzly Bears");
            new_turn(t, &[]);
            attack_as(t, &[(bear, pl(P1))], 0);
            end_combat(t);
            new_turn(t, &[]);
            attack_as(t, &[(w, pl(P1))], 1);
            // (P0 may have discarded others.)
            assert_eq!(t.zone(land), Zone::Graveyard(P0));
            {
                let f = &mut fork(t);
                f.graveyard(P0, "Sol Ring");
                tops(
                    f,
                    &["Watchwolf", "Wastes"],
                    &[],
                    &["Watchwolf@L0 -> H0"],
                    &[],
                );
            }
            for i in gy(t, P0) {
                vanish(t, i);
            }
            res1(t, &[]);
        }),
        // "Coven — Whenever Sigarda attacks, if you control three or more creatures with
        // different powers, look at the top five cards of your library. You may reveal a Human
        // creature card from among them and put it into your hand. Put the rest on the bottom of
        // your library in a random order."
        ("Sigarda, Champion of Light", |t, n| {
            cr!("508.3a", "603.4");
            ruling!(
                "Sigarda, Champion of Light",
                "at the time the ability tries to resolve"
            );
            ruling!(
                "Sigarda, Champion of Light",
                "aren't three creatures with different powers"
            );
            let s = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            // 4, 2 and 2: two different powers.
            t.battlefield(P0, "Savannah Lions");
            t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, "Smuggler's Copter");
            attack_as(t, &[(s, pl(P1))], 0);
            end_combat(t);
            let elf = t.battlefield(P0, "Llanowar Elves");
            new_turn(t, &[]);
            attack_as(t, &[(s, pl(P1))], 1);
            vanish(t, elf);
            res1(t, &[]);
            end_combat(t);
            for c in ["Llanowar Elves", "Craw Wurm"] {
                t.battlefield(P0, c);
            }
            let yes = ["Elite Vanguard", "Woodland Changeling", "Delver of Secrets"];
            let no = [
                "Human Frailty",
                "Llanowar Elves",
                "Forest",
                "Memnite",
                "Shock",
            ];
            attack_looks(t, s, may_take(5), &yes, &no);
            new_turn(t, &[]);
            attack_as(t, &[(bear, pl(P1))], 0);
        }),
        // "Whenever Jet attacks, look at the top five cards of your library. You may put a
        // creature card with mana value 3 or less from among them onto the battlefield tapped and
        // attacking. Put the rest on the bottom of your library in a random order."
        ("Jet, Rebel Leader", |t, n| {
            cr!("508.4");
            let j = t.battlefield(P0, n);
            let l = Look {
                to: To::Attacking,
                show: Show::None,
                ..may_take(5)
            };
            let yes = ["Watchwolf", "Memnite", "Dryad Arbor", "Gnarled Mass"];
            let no = [
                "Siege Rhino",
                "Shock",
                "Smuggler's Copter",
                "Forest",
                "Craw Wurm",
            ];
            attack_looks(t, j, l, &yes, &no);
        }),
        // "Whenever Ashe attacks, look at the top five cards of your library. You may reveal an
        // artifact card from among them and put it into your hand. Put the rest on the bottom of
        // your library in a random order."
        ("Ashe, Princess of Dalmasca", |t, n| {
            let a = t.battlefield(P0, n);
            let yes = ["Sol Ring", "Memnite", "Smuggler's Copter"];
            let no = [
                "Forest",
                "Grizzly Bears",
                "Glorious Anthem",
                "Shock",
                "Jace Beleren",
            ];
            attack_looks(t, a, may_take(5), &yes, &no);
        }),
        // "Whenever this creature attacks, look at the top four cards of your library. You may
        // reveal a Cleric card, a Rogue card, a Warrior card, and/or a Wizard card from among
        // them and put those cards into your hand. Put the rest on the bottom of your library in
        // a random order."
        ("Harper Recruiter", |t, n| {
            let a = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            attack_as(t, &[(bear, pl(P1))], 0);
            let (cl, ro, wa, wi) = (
                "Cabal Evangel",
                "Triton Shorethief",
                "Coral Commando",
                "Fugitive Wizard",
            );
            // (A Cleric and Wizard is either.)
            let both = "Wandering Mage";
            for (names, hits, most, take) in [
                ([cl, ro, wa, wi], vec![0, 1, 2, 3], 4, vec![0, 1, 2, 3]),
                ([cl, both, "Forest", cl], vec![0, 1, 3], 2, vec![0, 1]),
                ([both, "Shock", wi, "Memnite"], vec![0, 2], 2, vec![0, 2]),
                ([cl, "Forest", cl, "Shock"], vec![0, 2], 1, vec![2]),
                ([ro, ro, wa, wa], vec![0, 1, 2, 3], 2, vec![1, 2]),
                ([ro, "Grizzly Bears", wa, wi], vec![0, 2, 3], 3, vec![]),
                (
                    ["Memnite", "Forest", "Shock", "Elite Vanguard"],
                    vec![],
                    0,
                    vec![],
                ),
            ] {
                new_turn(t, &[]);
                attack_as(t, &[(a, pl(P1))], 1);
                let l = Look {
                    take: (0, most),
                    ..may_take(4)
                };
                let mut names = names.to_vec();
                names.push(cl);
                look1(t, &names, &hits, &take, &l, &[]);
                end_combat(t);
            }
            // Two Rogues can't both be taken.
            new_turn(t, &[]);
            attack_as(t, &[(a, pl(P1))], 1);
            let v = [ro, "Forest", ro, "Shock"].map(|c| t.library_top(P0, c));
            t.answer_choose(P0, &[obj(v[0]), obj(v[2])]);
            t.resolve();
            let got = v.iter().filter(|i| t.zone(**i) == Zone::Hand(P0)).count();
            assert!(got <= 1, "one Rogue card at most");
        }),
        // "Whenever Master Piandao attacks, look at the top four cards of your library. You may
        // reveal an Ally, Equipment, or Lesson card from among them and put it into your hand.
        // Put the rest on the bottom of your library in a random order."
        ("Master Piandao", |t, n| {
            let a = t.battlefield(P0, n);
            let yes = [
                "Expedition Envoy",
                "Bonesplitter",
                "Inkling Summoning",
                "Woodland Changeling",
            ];
            let no = [
                "Sol Ring",
                "Elite Vanguard",
                "Divination",
                "Smuggler's Copter",
            ];
            attack_looks(t, a, may_take(4), &yes, &no);
        }),
        // "Whenever this creature attacks, look at the top six cards of your library. You may
        // reveal a Dragon card from among them and put it into your hand. Put the rest on the
        // bottom of your library in a random order."
        ("Kolaghan Warmonger", |t, n| {
            let a = t.battlefield(P0, n);
            let yes = ["Rorix Bladewing", "Chardalyn Dragon", "Woodland Changeling"];
            let no = [
                "Serra Angel",
                "Forest",
                "Shock",
                "Memnite",
                "Goliath Sphinx",
            ];
            attack_looks(t, a, may_take(6), &yes, &no);
        }),
        // "Whenever The Regalia attacks, reveal cards from the top of your library until you
        // reveal a land card. Put that card onto the battlefield tapped and the rest on the bottom
        // of your library in a random order."
        ("The Regalia", |t, n| {
            cr!("508.3a", "702.122a", "701.20a");
            let v = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            attack_as(t, &[(bear, pl(P1))], 0);
            end_combat(t);
            let l = Look {
                to: To::Tapped,
                ..may_take(0)
            };
            for (rest, found) in [
                (&["Shock", "Kazandu Mammoth", "Sol Ring"][..], "Dryad Arbor"),
                (&[], "Forest"),
            ] {
                new_turn(t, &[]);
                crew(t, v, &[bear]);
                attack_as(t, &[(v, pl(P1))], 1);
                reveals_until(t, rest, found, &l, &More::default());
                end_combat(t);
            }
        }),
    ]);
}

#[test]
fn vg6e_look_when_it_becomes_tapped_or_a_target() {
    cases(&[
        // "Whenever this creature becomes tapped, look at the top card of your library. If it's a
        // land card, you may reveal it and put it into your hand. If you don't put the card into
        // your hand, you may put it into your graveyard."
        ("Traveling Botanist", |t, n| {
            cr!("603.2e", "701.26a");
            let b = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(bear);
            stacked(t, 0, "another creature became tapped");
            for (top, yes, z, seen) in [
                ("Forest", &[true][..], "H0", true),
                ("Dryad Arbor", &[true], "H0", true),
                ("Forest", &[false, true], "G0", false),
                ("Forest", &[false, false], "", false),
                ("Kazandu Mammoth", &[true], "G0", false),
                ("Watchwolf", &[false], "", false),
            ] {
                t.g.untap(b);
                stacked(t, 0, "it became untapped");
                t.g.tap(b);
                stacked(t, 1, "it became tapped");
                t.g.tap(b);
                stacked(t, 1, "it was tapped already");
                let line = format!("{top}@L0 -> {z}");
                let want = if z.is_empty() {
                    vec![]
                } else {
                    vec![line.as_str()]
                };
                let seen = if seen { &[top][..] } else { &[] };
                tops(t, &[top, "Wastes"], yes, &want, seen);
                on_top(t, if z.is_empty() { top } else { "Wastes" });
            }
            new_turn(t, &[]);
            attack_as(t, &[(b, pl(P1))], 1);
        }),
        // "Valiant — Whenever this creature becomes the target of a spell or ability you control
        // for the first time each turn, exile the top card of your library. Until end of turn, you
        // may play that card."
        ("Emberheart Challenger", |t, n| {
            cr!("603.2e", "115.1");
            ruling!(
                "Emberheart Challenger",
                "resolve before the spell or ability that caused"
            );
            ruling!(
                "Emberheart Challenger",
                "If you create a copy of a spell on the stack and"
            );
            ruling!(
                "Emberheart Challenger",
                "only during your main phase while the stack is empty"
            );
            let e = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let sword = t.battlefield(P0, "Bonesplitter");
            let aim = |t: &mut TestGame, at: ObjectId, n: usize| {
                t.resolve_all();
                t.lands(P0, "Wastes", 1);
                act(t, P0, sword, "equip", &[obj(at)]).expect("equip");
                stacked(t, 1 + n, "it was targeted");
            };
            aim(t, bear, 0);
            // An opponent's spell doesn't count, not even as the first time.
            t.resolve_all();
            super::vg4g_common::cast_n(t, P1, "Giant Growth", &[obj(e)], 0);
            aim(t, e, 1);
            exiles_top(t, false, Until::EndOfTurn, &[]);
            aim(t, e, 0);
            fresh(t);
            // A spell (prowess triggers as well), and in P1's turn.
            next_main(t, P1);
            super::vg4g_common::cast_n(t, P0, "Giant Growth", &[obj(e)], 2);
            t.resolve_all();
            super::vg4g_common::cast_n(t, P0, "Giant Growth", &[obj(e)], 1);
            fresh(t);
            // A copy of a spell.
            let s = super::vg4g_common::cast_n(t, P0, "Giant Growth", &[obj(bear)], 1);
            t.resolve();
            let c = pay(t, P0, "Twincast");
            t.answer_targets(P0, &[obj(s)]);
            t.cast(P0, c).go();
            stacked(t, 3, "prowess");
            t.resolve();
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(e)]);
            t.resolve();
            stacked(t, 3, "the copy targets it");
            exiles_top(t, false, Until::EndOfTurn, &[]);
        }),
        // "Valiant — Whenever this creature becomes the target of a spell or ability you control
        // for the first time each turn, look at the top five cards of your library. You may reveal
        // a creature card with mana value 3 or less from among them. You may put it onto the
        // battlefield if it's your turn. If you don't put it onto the battlefield, put it into your
        // hand. Put the rest on the bottom of your library in a random order."
        ("Whiskervale Forerunner", |t, n| {
            ruling!(
                "Whiskervale Forerunner",
                "resolve before the spell or ability that caused"
            );
            let w = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let hits = [
                "Forest",
                "Gnarled Mass",
                "Shock",
                "Dryad Arbor",
                "Memnite",
                "Watchwolf",
            ];
            let miss = [
                "Siege Rhino",
                "Shock",
                "Smuggler's Copter",
                "Forest",
                "Sol Ring",
                "Memnite",
            ];
            use super::vg4g_common::cast_n;
            cast_n(t, P0, "Giant Growth", &[obj(bear)], 0);
            for (turn, names, take, answer, to) in [
                (P0, hits, vec![1], Some(true), To::Field),
                (P0, hits, vec![3], Some(false), To::Hand),
                (P0, hits, vec![], None, To::Hand),
                (P0, miss, vec![], None, To::Hand),
                (P1, hits, vec![4], None, To::Hand),
                (P1, hits, vec![], None, To::Hand),
            ] {
                next_main(t, turn);
                cast_n(t, P1, "Giant Growth", &[obj(w)], 0);
                t.resolve_all();
                cast_n(t, P0, "Giant Growth", &[obj(w)], 1);
                let yes = if names == hits { &[1, 3, 4][..] } else { &[] };
                let l = Look { to, ..may_take(5) };
                look_yn(t, &names, yes, &take, &l, answer);
                t.resolve_all();
                cast_n(t, P0, "Giant Growth", &[obj(w)], 0);
                t.resolve_all();
            }
        }),
    ]);
}

#[test]
fn vg6e_look_when_it_deals_damage() {
    cases(&[
        // "Whenever Spinneret and Spiderling deals 4 or more damage, exile the top card of your
        // library. Until the end of your next turn, you may play that card."
        ("Spinneret and Spiderling", |t, n| {
            cr!("120.3a", "603.2");
            ruling!("Spinneret and Spiderling", "follow all normal timing rules");
            let s = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let wall = t.battlefield(P1, "Wall of Stone");
            deals(t, s, pl(P1), 3, true, 0);
            deals(t, bear, pl(P1), 4, true, 0);
            for (to, k, combat) in [(pl(P1), 4, true), (obj(wall), 5, false), (pl(P0), 4, false)] {
                deals(t, s, to, k, combat, 1);
                exiles_top(t, false, Until::EndOfYourNextTurn, &[]);
                next_main(t, if t.g.turn.active == P0 { P1 } else { P0 });
            }
        }),
        // "Whenever Reno and Rude deals combat damage to a player, exile the top card of that
        // player's library. Then you may sacrifice another creature or artifact. If you do, you may
        // play the exiled card this turn, and mana of any type can be spent to cast it."
        ("Reno and Rude", |_, n| {
            cr!("118.12", "510.2");
            ruling!(
                "Reno and Rude",
                "only if you have an available land play remaining"
            );
            let t = &mut three();
            let r = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Hill Giant");
            deals(t, bear, pl(P1), 2, true, 0);
            deals(t, r, pl(P1), 2, false, 0);
            deals(t, r, obj(theirs), 2, true, 0);
            for (p, sac) in [(P2, Some(ring)), (P1, None), (P1, Some(bear)), (P0, None)] {
                deals(t, r, pl(p), 2, true, 1);
                let c = t.library_top(p, "Shock");
                let mine: Vec<Entity> = [bear, ring]
                    .into_iter()
                    .filter(|i| t.on_battlefield(*i))
                    .map(obj)
                    .collect();
                t.answer_yes(P0, sac.is_some());
                if let Some(i) = sac {
                    t.answer_choose(P0, &[obj(i)]);
                }
                let (from, s) = (t.offered().len(), snap(t));
                t.resolve();
                let mut want = vec![format!("Shock@L{} -> X", p.0)];
                if let Some(i) = sac {
                    want.push(format!("{}@0 -> G0", t.obj(i).chars.name));
                }
                s.diff(t, &want.iter().map(|x| x.as_str()).collect::<Vec<_>>());
                let d = t.offered().split_off(from);
                assert!(d.iter().all(|(q, _)| *q == P0), "{d:?}");
                // (Without anything to sacrifice there's no choice.)
                let asked = !mine.is_empty() as usize + sac.is_some() as usize;
                assert_eq!(d.len(), asked);
                assert!(d.is_empty() || matches!(d[0].1, Decision::YesNo { .. }));
                if sac.is_some() {
                    let Decision::ChooseEntities {
                        candidates,
                        min,
                        max,
                        ..
                    } = &d[1].1
                    else {
                        panic!("{d:?}")
                    };
                    assert!(exactly(candidates, &mine), "{candidates:?}");
                    assert_eq!((*min, *max), (1, 1));
                }
                // With a Forest's or Wastes' mana.
                for land in ["Forest", "Wastes"] {
                    let f = &mut fork(t);
                    assert!(!playable_as_is(f, P0, c), "no mana");
                    f.lands(P0, land, 1);
                    assert_eq!(playable_as_is(f, P0, c), sac.is_some(), "with a {land}");
                    f.lands(p, land, 1);
                    assert!(p == P0 || !playable_as_is(f, p, c), "not its owner");
                }
                if sac.is_some() {
                    assert!(playable(t, P0, c) && !later(t, c, P1, Step::Upkeep));
                }
            }
            // A land.
            t.clear_answers();
            t.battlefield(P0, "Memnite");
            deals(t, r, pl(P1), 2, true, 1);
            let c = t.library_top(P1, "Forest");
            t.answer_yes(P0, true);
            t.resolve();
            let c = t.g.current(c);
            t.play_land(P0, c).expect("it's played");
            assert_eq!(whose(t, c), P0);
        }),
        // "Whenever this Vehicle deals combat damage to a player, look at the top card of your
        // library. If it's a permanent card, you may put it onto the battlefield. If you don't put
        // it onto the battlefield, put it into your hand."
        ("N'Yami-Class Mother Ship", |_, n| {
            cr!("110.4", "510.2");
            let t = &mut three();
            let v = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            deals(t, bear, pl(P1), 2, true, 0);
            deals(t, v, pl(P1), 2, false, 0);
            deals(t, v, obj(giant), 2, true, 0);
            let mut who = [P1, P2, P0].into_iter().cycle();
            for (top, yes, z) in [
                ("Forest", &[true][..], "B0"),
                ("Watchwolf", &[true], "B0"),
                ("Mirri's Guile", &[true], "B0"),
                ("Memnite", &[false], "H0"),
                ("Shock", &[], "H0"),
                ("Divination", &[], "H0"),
            ] {
                deals(t, v, pl(who.next().unwrap()), 2, true, 1);
                let line = format!("{top}@L0 -> {z}");
                tops(t, &[top, "Wastes"], yes, &[&line], &[]);
                on_top(t, "Wastes");
            }
        }),
        // "Whenever Weatherlight deals combat damage to a player, look at the top five cards of
        // your library. You may reveal a historic card from among them and put it into your hand.
        // Put the rest on the bottom of your library in a random order."
        ("Weatherlight", |_, n| {
            cr!("700.6", "510.2");
            ruling!("Weatherlight", "or the Saga subtype");
            let t = &mut three();
            let v = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            deals(t, bear, pl(P1), 2, true, 0);
            deals(t, v, pl(P1), 2, false, 0);
            deals(t, v, obj(giant), 2, true, 0);
            let yes = [
                "Sol Ring",
                "Isamaru, Hound of Konda",
                "History of Benalia",
                "Memnite",
            ];
            let no = [
                "Forest",
                "Grizzly Bears",
                "Glorious Anthem",
                "Shock",
                "Divination",
            ];
            let mut who = [P1, P2, P0].into_iter().cycle();
            looks(t, &may_take(5), &yes, &no, |t| {
                deals(t, v, pl(who.next().unwrap()), 2, true, 1);
                None
            });
        }),
        // "Whenever Dragonlord Ojutai deals combat damage to a player, look at the top three
        // cards of your library. Put one of them into your hand and the rest on the bottom of
        // your library in any order."
        ("Dragonlord Ojutai", |_, n| {
            cr!("401.4", "510.2");
            let t = &mut three();
            let v = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            deals(t, bear, pl(P1), 2, true, 0);
            deals(t, v, pl(P1), 2, false, 0);
            deals(t, v, obj(giant), 2, true, 0);
            deals(t, v, pl(P0), 2, true, 1);
            counter_top(t);
            let l = Look {
                take: (1, 1),
                show: Show::None,
                rest: Rest::Any,
                ..may_take(3)
            };
            let yes = ["Forest", "Grizzly Bears", "Shock", "Sol Ring", "Divination"];
            let mut who = [P1, P2, P0].into_iter().cycle();
            looks(t, &l, &yes, &[], |t| {
                deals(t, v, pl(who.next().unwrap()), 2, true, 1);
                None
            });
        }),
    ]);
}

#[test]
fn vg6e_look_with_two_events() {
    cases(&[
        // "Whenever Carth enters or a planeswalker you control dies, look at the top seven cards
        // of your library. You may reveal a planeswalker card from among them and put it into your
        // hand. Put the rest on the bottom of your library in a random order."
        ("Carth the Lion", |t, n| {
            cr!("700.4", "603.6c");
            let l = may_take(7);
            let yes = ["Jace Beleren", "Karn Liberated"];
            let no = [
                "Forest",
                "Grizzly Bears",
                "Isamaru, Hound of Konda",
                "Shock",
                "Sol Ring",
            ];
            enter_looks(t, n, l, &yes, &no);
            let me = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            die_n(t, bear, 0);
            let theirs = t.battlefield(P1, "Jace Beleren");
            die_n(t, theirs, 0);
            enters(t, P0, "Karn Liberated", 0);
            let k = t.named_on_battlefield("Karn Liberated")[0];
            goes(t, k, Zone::Exile, 0);
            looks(t, &l, &yes, &no, |t| {
                let j = t.battlefield(P0, "Jace Beleren");
                die_n(t, j, 1);
                None
            });
            die_n(t, me, 0);
        }),
        // "Whenever Ureni enters or attacks, look at the top eight cards of your library. You may
        // put a Dragon creature card from among them onto the battlefield. Put the rest on the
        // bottom of your library in a random order."
        ("Ureni of the Unwritten", |t, n| {
            let l = Look {
                to: To::Field,
                show: Show::None,
                ..may_take(8)
            };
            let yes = ["Rorix Bladewing", "Chardalyn Dragon", "Woodland Changeling"];
            let no = [
                "Serra Angel",
                "Forest",
                "Shock",
                "Memnite",
                "Goliath Sphinx",
                "Crib Swap",
            ];
            let clear = |t: &mut TestGame| {
                for c in ["Rorix Bladewing", "Chardalyn Dragon", "Woodland Changeling"] {
                    for i in t.named_on_battlefield(c) {
                        vanish(t, i);
                    }
                }
            };
            looks(t, &l, &yes, &no, |t| {
                clear(t);
                Some(came(t, n))
            });
            clear(t);
            let u = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            attack_as(t, &[(bear, pl(P1))], 0);
            looks(t, &l, &yes, &no, |t| {
                clear(t);
                new_turn(t, &[u]);
                attack_as(t, &[(u, pl(P1))], 1);
                None
            });
        }),
        // "Whenever Boromir enters or attacks, look at the top six cards of your library. You may
        // reveal a Human or artifact card from among them and put it into your hand. Put the rest
        // on the bottom of your library in a random order."
        ("Boromir, Gondor's Hope", |t, n| {
            let yes = [
                "Elite Vanguard",
                "Sol Ring",
                "Memnite",
                "Woodland Changeling",
            ];
            let no = [
                "Human Frailty",
                "Forest",
                "Grizzly Bears",
                "Glorious Anthem",
                "Shock",
            ];
            enter_looks(t, n, may_take(6), &yes, &no);
            my_next(t);
            let b = t.battlefield(P0, n);
            attack_looks(t, b, may_take(6), &yes, &no);
        }),
        // "Whenever this creature or another Goblin dies, you may pay {2}{R}. If you do, reveal the
        // top card of your library. If it's a Goblin permanent card, put it onto the battlefield.
        // Otherwise, put it into your graveyard."
        ("Skirk Drill Sergeant", |t, n| {
            cr!("118.12", "700.4", "110.4a", "603.10a");
            let mut s = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            die_n(t, bear, 0);
            let g = t.battlefield(P0, "Mogg Fanatic");
            goes(t, g, Zone::Exile, 0);
            // Without the mana, and without wanting to.
            let g = t.battlefield(P0, "Mogg Fanatic");
            die_n(t, g, 1);
            t.lands(P0, "Wastes", 3);
            res1(t, &[]);
            t.lands(P0, "Mountain", 1);
            let g = t.battlefield(P0, "Mogg Fanatic");
            die_n(t, g, 1);
            declined(t);
            for i in t.g.battlefield.clone() {
                if i != s {
                    vanish(t, i);
                }
            }
            for (k, (top, z)) in [
                ("Raging Goblin", "B0"),
                ("Boggart Shenanigans", "B0"),
                ("Tarfire", "G0"),
                ("Watchwolf", "G0"),
                ("Forest", "G0"),
                ("Woodland Changeling", "B0"),
            ]
            .into_iter()
            .enumerate()
            {
                let dead = match k % 3 {
                    0 => t.battlefield(P0, "Boggart Shenanigans"),
                    1 => t.battlefield(P1, "Mogg Fanatic"),
                    _ => s,
                };
                die_n(t, dead, 1);
                t.lands(P0, "Wastes", 2);
                t.lands(P0, "Mountain", 1);
                let line = format!("{top}@L0 -> {z}");
                let want = [line.as_str(), "2x Wastes@0 tapped", "Mountain@0 tapped"];
                tops(t, &[top, "Wastes"], &[true], &want, &[top]);
                on_top(t, "Wastes");
                for i in t.g.battlefield.clone() {
                    if i != s || dead == s {
                        vanish(t, i);
                    }
                }
                if dead == s {
                    s = t.battlefield(P0, n);
                }
            }
        }),
        // "Whenever Unesh or another Sphinx you control enters, reveal the top four cards of your
        // library. An opponent separates those cards into two piles. Put one pile into your hand
        // and the other into your graveyard."
        ("Unesh, Criosphinx Sovereign", |_, n| {
            cr!("700.3a", "700.3d", "701.20a");
            ruling!(
                "Unesh, Criosphinx Sovereign",
                "You (not your opponent) choose which pile"
            );
            ruling!(
                "Unesh, Criosphinx Sovereign",
                "you choose an opponent to separate the cards"
            );
            ruling!(
                "Unesh, Criosphinx Sovereign",
                "A pile can have no cards in it"
            );
            let t = &mut three();
            let mut u = t.enter(P0, n);
            for (k, (chooses, first, yours)) in [
                (P1, vec![0, 2], 0),
                (P2, vec![0, 2], 1),
                (P2, vec![], 0),
                (P1, vec![], 1),
                (P2, vec![0, 1, 2, 3], 0),
            ]
            .into_iter()
            .enumerate()
            {
                stacked(t, 1, "a Sphinx entered");
                let mut v = seed(
                    t,
                    P0,
                    &["Memnite", "Shock", "Forest", "Watchwolf", "Sol Ring"],
                );
                let ids = v.split_off(1);
                let under = v[0];
                t.answer_choose(P0, &[pl(chooses)]);
                let pile: Vec<Entity> = first.iter().map(|i| obj(ids[*i])).collect();
                t.answer_choose(chooses, &pile);
                t.answer(P0, DecisionKind::Option, Answer::Index(yours));
                let (from, events) = (t.offered().len(), t.g.turn_events.len());
                let s = snap(t);
                t.resolve();
                let names = ["Shock", "Forest", "Watchwolf", "Sol Ring"];
                let line = |i: usize| {
                    let hand = first.contains(&i) == (yours == 0);
                    format!("{}@L0 -> {}", names[i], if hand { "H0" } else { "G0" })
                };
                let want: Vec<String> = (0..4).map(line).collect();
                s.diff(t, &want.iter().map(|x| x.as_str()).collect::<Vec<_>>());
                assert_eq!(all_of(t, P0).last(), Some(&under), "the fifth card stays");
                assert_eq!(shown(t, events).len(), 4, "four cards are revealed");
                let d = t.offered().split_off(from);
                let who: Vec<_> = d.iter().map(|(p, _)| *p).take(3).collect();
                assert_eq!(who, [P0, chooses, P0]);
                let sizes = |i: usize| match &d[i].1 {
                    Decision::ChooseEntities {
                        candidates,
                        min,
                        max,
                        ..
                    } => (candidates.clone(), (*min, *max)),
                    d => panic!("{d:?}"),
                };
                let (c, m) = sizes(0);
                assert!(exactly(&c, &[pl(P1), pl(P2)]) && m == (1, 1), "an opponent");
                let (c, m) = sizes(1);
                assert!(exactly(&c, &objs(&ids)) && m == (0, 4), "{c:?}");
                assert!(d[3..]
                    .iter()
                    .all(|(_, d)| matches!(d, Decision::Order { .. })));
                // Another Sphinx of P0's, or Unesh itself, but no other creature and no
                // Sphinx of an opponent's.
                enters(t, P0, "Serra Angel", 0);
                enters(t, P1, "Sphinx of Magosi", 0);
                match k % 3 {
                    0 => drop(enters_n(t, "Goliath Sphinx", 1)),
                    1 => drop(enters_n(t, "Woodland Changeling", 1)),
                    _ => {
                        vanish(t, u);
                        enters(t, P0, "Goliath Sphinx", 0);
                        u = enters_n(t, n, 1);
                    }
                }
            }
        }),
        // "Whenever this creature or another Zombie you control dies, look at the top card of your
        // library. If it's a Zombie card, you may reveal it and put it into your hand. If you don't
        // put the card into your hand, you may put it into your graveyard."
        ("Archghoul of Thraben", |t, n| {
            cr!("700.4", "603.6c", "603.10a");
            ruling!(
                "Archghoul of Thraben",
                "this ability will trigger once for each of them"
            );
            let mut a = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            die_n(t, bear, 0);
            let theirs = t.battlefield(P1, "Those Who Serve");
            die_n(t, theirs, 0);
            let z = t.battlefield(P0, "Those Who Serve");
            goes(t, z, Zone::Exile, 0);
            for (k, (top, yes, z, seen)) in [
                ("Those Who Serve", &[true][..], "H0", true),
                ("Woodland Changeling", &[true], "H0", true),
                ("Those Who Serve", &[false, true], "G0", false),
                ("Those Who Serve", &[false, false], "", false),
                ("Forest", &[true], "G0", false),
                ("Watchwolf", &[false], "", false),
            ]
            .into_iter()
            .enumerate()
            {
                if k % 2 == 0 {
                    let z = t.battlefield(P0, "Those Who Serve");
                    die_n(t, z, 1);
                } else {
                    die_n(t, a, 1);
                }
                let line = format!("{top}@L0 -> {z}");
                let want = if z.is_empty() {
                    vec![]
                } else {
                    vec![line.as_str()]
                };
                let seen = if seen { &[top][..] } else { &[] };
                tops(t, &[top, "Wastes"], yes, &want, seen);
                on_top(t, if z.is_empty() { top } else { "Wastes" });
                if k % 2 == 1 {
                    a = t.battlefield(P0, n);
                }
            }
            let z = t.battlefield(P0, "Those Who Serve");
            let both = [a, z].map(|i| (i, P0));
            t.g.sacrifice_simultaneously(&both);
            stacked(t, 2, "both died at the same time");
        }),
    ]);
}
