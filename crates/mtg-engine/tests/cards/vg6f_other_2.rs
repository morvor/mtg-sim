//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that create tokens or
//! grant keywords, each alone keeping a round-trip card from being verified. Each case counts
//! what triggers for the event and its near misses, checks who was asked and exactly which
//! targets were offered, and lists everything that changes in the game as the ability resolves.

use super::vg6f_common::*;

/// The one ability on the stack resolves: exactly `n` tokens like `spec` (see [`check_token`]),
/// which look like `new` in a list of changes, are created under P0's control, and nothing else
/// happens.
#[track_caller]
fn makes(t: &mut TestGame, n: usize, new: &str, spec: &str, kws: &[K]) -> Vec<ObjectId> {
    let before = all_tokens(t, P0);
    match n {
        0 => res(t, &[]),
        1 => res(t, &[new]),
        n => res(t, &[&format!("{n}x {new}")]),
    };
    let v: Vec<ObjectId> = all_tokens(t, P0)
        .into_iter()
        .filter(|o| !before.contains(o))
        .collect();
    assert_eq!(v.len(), n, "the new tokens");
    for id in &v {
        check_token(t, *id, spec, kws);
    }
    v
}

#[test]
fn tokens_at_the_beginning_of_a_step() {
    cr!("603.2b", "111.2");
    cases(&[
        // "At the beginning of combat on your turn, if you've cast a noncreature spell this turn,
        // create a token that's a copy of target creature you control, except it isn't legendary.
        // It gains haste until end of turn. Sacrifice it at the beginning of the next end step."
        ("Gray and Adira, Forever Joined", |t, n| {
            cr!("603.4", "707.9b", "603.7a", "701.21a");
            ruling!("Gray and Adira, Forever Joined", "copies exactly what was printed on the original creature and nothing else, with the listed exception");
            let c = t.battlefield(P0, n);
            let j = t.battlefield(P0, "Jedit Ojanen");
            add(t, j, "+1/+1", 2);
            tap(t, j);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Craw Wurm");
            casts(t, P0, "Memnite", &[], 0);
            casts(t, P1, "Shock", &[pl(P0)], 0);
            let m = t.named_on_battlefield("Memnite")[0];
            {
                let f = &mut fork(t);
                casts(f, P0, "Grizzly Bears", &[], 0);
                quiet(f, P0, COMBAT);
            }
            {
                // (A colorless one, an artifact.)
                let f = &mut fork(t);
                casts(f, P0, "Leonin Scimitar", &[], 0);
                aim(f, j);
                trigger_at(f, P0, COMBAT, 1);
            }
            {
                // In another player's turn; and the turn after the spell was cast.
                let f = &mut fork(t);
                casts(f, P0, "Shock", &[pl(P1)], 0);
                jump(f, P1);
                quiet(f, P1, COMBAT);
                jump(f, P1);
                f.advance_to(P0, Step::PrecombatMain);
                quiet(f, P0, COMBAT);
            }
            casts(t, P0, "Divination", &[], 0);
            aim(t, j);
            trigger_at(t, P0, COMBAT, 1);
            offered(t, &objs(&[c, j, m]));
            {
                let f = &mut fork(t);
                vanish(f, j);
                res(f, &[]);
            }
            res(t, &["new Jedit Ojanen@0 5/5"]);
            let k = only_of(
                t,
                P0,
                1,
                "5/5 white and blue Cat Warrior creature named Jedit Ojanen",
                &[K::Haste],
            )[0];
            {
                // The haste lasts for the turn only, the sacrifice aside.
                let f = &mut fork(t);
                trigger_at(f, P0, Step::End, 1);
                counter_top(f);
                assert!(kw(f, k, K::Haste));
                next_main(f, P1);
                assert!(f.on_battlefield(k) && !kw(f, k, K::Haste));
                quiet(f, P1, Step::End);
            }
            {
                // P0 can't sacrifice what P1 controls.
                let f = &mut fork(t);
                give(f, k, P1);
                trigger_at(f, P0, Step::End, 1);
                res(f, &[]);
            }
            vanish(t, c);
            trigger_at(t, P0, Step::End, 1);
            res(t, &["Jedit Ojanen@0 -> gone"]);
        }),
        // "At the beginning of your upkeep, choose one that hasn't been chosen — • Hail — Return
        // up to one target creature an opponent controls with mana value 3 or less to its owner's
        // hand. • Sensors — Draw two cards. • Transport — Create two 1/1 red Officer creature
        // tokens. • Abandon Ship — You lose the game."
        ("Kobayashi Maru Scenario", |t, n| {
            cr!("700.2b", "104.3e", "202.3e");
            ruling!("Kobayashi Maru Scenario", "If you choose the first mode with a target, and that target is illegal as the ability tries to resolve, the ability won't resolve, but that mode has still been chosen for subsequent instances of the ability.");
            ruling!("Kobayashi Maru Scenario", "If a creature has {X} in its mana cost, X is 0 for the purpose of determining its mana value.");
            ruling!(
                "Kobayashi Maru Scenario",
                "It doesn't matter who has chosen any particular mode."
            );
            ruling!("Kobayashi Maru Scenario", "In some unusual situations, you may not be able to choose a mode because all modes have previously been chosen.");
            let c = t.battlefield(P0, n);
            let [b, k, w] = have_all(
                t,
                P1,
                ["Grizzly Bears", "Centaur Courser", "Walking Ballista"],
            );
            add(t, w, "+1/+1", 5);
            t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Sol Ring");
            t.battlefield(P0, "Memnite");
            let chooser = |t: &TestGame| {
                let d = t.asked();
                let mut d = d.iter().rev();
                d.find(|(_, d)| matches!(d, Decision::ChooseModes { .. }))
                    .map(|x| x.0)
            };
            modes(t, &[0]);
            t.answer_targets(P0, &[obj(b)]);
            only_mine(t, Step::Upkeep, 1);
            assert_eq!(last_modes(t), (vec![0, 1, 2, 3], 1, 1));
            offered_n(t, (0, 1), &objs(&[b, k, w]));
            {
                let f = &mut fork(t);
                vanish(f, b);
                res(f, &[]);
                modes(f, &[1]);
                f.set_step(P1, Step::End);
                trigger_at(f, P0, Step::Upkeep, 1);
                assert_eq!(last_modes(f), (vec![1, 2, 3], 1, 1));
            }
            res(t, &["Grizzly Bears@1 -> H1"]);
            modes(t, &[1]);
            t.set_step(P1, Step::End);
            trigger_at(t, P0, Step::Upkeep, 1);
            assert_eq!(last_modes(t), (vec![1, 2, 3], 1, 1));
            res(t, &["2x Filler@L0 -> H0"]);
            {
                let f = &mut fork(t);
                give(f, c, P1);
                f.answer(P1, DecisionKind::Modes, Answer::Indices(vec![2]));
                trigger_at(f, P1, Step::Upkeep, 1);
                assert_eq!(last_modes(f), (vec![2, 3], 1, 1));
                assert_eq!(chooser(f), Some(P1));
            }
            {
                // No target.
                let f = &mut TestGame::new(2);
                f.battlefield(P0, n);
                f.battlefield(P1, "Memnite");
                f.set_step(P1, Step::End);
                modes(f, &[0]);
                f.answer_targets(P0, &[]);
                trigger_at(f, P0, Step::Upkeep, 1);
                res(f, &[]);
            }
            modes(t, &[2]);
            t.set_step(P1, Step::End);
            trigger_at(t, P0, Step::Upkeep, 1);
            assert_eq!(chooser(t), Some(P0));
            makes(
                t,
                2,
                "new Officer Token@0 1/1",
                "1/1 red Officer creature",
                &[],
            );
            t.set_step(P1, Step::End);
            trigger_at(t, P0, Step::Upkeep, 1);
            {
                let f = &mut fork(t);
                counter_top(f);
                f.set_step(P1, Step::End);
                quiet(f, P0, Step::Upkeep);
            }
            let asked = asked_yes(t, P0);
            t.resolve();
            assert_eq!(asked_yes(t, P0), asked, "no choice");
            assert!(t.has_lost(P0) && !t.has_lost(P1));
        }),
        // "At the beginning of your upkeep, create a 2/1 red Goblin creature token with haste.
        // Then if you're the monarch, for each creature token you control, create a token that's
        // a copy of it."
        ("Chief Magistrate of Mercadia", |t, n| {
            cr!("608.2c", "707.2");
            t.battlefield(P0, n);
            t.battlefield(P0, "Memnite");
            token_named(t, P0, "Food");
            token_named(t, P1, "Food");
            soldiers(t, P1);
            let k = copy_token(t, P0, "Ornithopter");
            add(t, k, "+1/+1", 1);
            copy_token(t, P0, "Ornithopter");
            t.set_step(P1, Step::PrecombatMain);
            only_mine(t, Step::Upkeep, 1);
            t.g.monarch = Some(P1);
            makes(
                &mut fork(t),
                1,
                "new Goblin Token@0 2/1",
                "2/1 red Goblin creature",
                &[K::Haste],
            );
            t.g.monarch = Some(P0);
            res(
                t,
                &["2x new Goblin Token@0 2/1", "2x new Ornithopter@0 0/2"],
            );
            let g = t.named_on_battlefield("Goblin Token");
            for id in g {
                check_token(t, id, "2/1 red Goblin creature", &[K::Haste]);
            }
        }),
    ]);
}

#[test]
fn tokens_as_the_permanent_dies_or_leaves() {
    cr!("603.10a", "608.2h");
    cases(&[
        // "When this creature dies, create X 1/1 colorless Borg artifact creature tokens, where X
        // is its power."
        ("Stratagem Emulator", |t, n| {
            cr!("700.4", "107.1b");
            ruling!("Stratagem Emulator", "Use Stratagem Emulator's power as it last existed on the battlefield to determine the value of X.");
            let c = t.battlefield(P0, n);
            let [b, g] = have_all(t, P0, ["Alpha Myr", "Grizzly Bears"]);
            die_n(t, b, 0);
            die_n(t, g, 0);
            goes(&mut fork(t), c, Zone::Exile, 0);
            let borg = |t: &mut TestGame, k: usize| {
                let spec = "1/1 colorless Borg artifact creature";
                makes(t, k, "new Borg Token@0 1/1", spec, &[]);
            };
            {
                let f = &mut fork(t);
                die_n(f, c, 1);
                borg(f, 2);
            }
            {
                // Power -1.
                let f = &mut fork(t);
                add(f, c, "-1/-1", 3);
                stacked(f, 1, "it died");
                borg(f, 0);
            }
            add(t, c, "+1/+1", 3);
            die_n(t, c, 1);
            borg(t, 5);
        }),
        // "When this land is put into a graveyard from the battlefield, for each hatchling counter
        // on it, create a 1/1 black Insect creature token with flying."
        ("Eumidian Hatchery", |t, n| {
            cr!("122.1");
            let c = t.battlefield(P0, n);
            let l = t.battlefield(P0, "Forest");
            add(t, l, "hatchling", 2);
            goes(t, l, Zone::Graveyard(P0), 0);
            let k = t.hand(P0, n);
            goes(t, k, Zone::Graveyard(P0), 0);
            {
                let f = &mut fork(t);
                f.g.move_object(c, Zone::Graveyard(P0), MoveCause::Effect, None);
                stacked(f, 1, "it was put into a graveyard");
                res(f, &[]);
            }
            add(t, c, "hatchling", 3);
            add(t, c, "charge", 1);
            goes(&mut fork(t), c, Zone::Exile, 0);
            t.g.move_object(c, Zone::Graveyard(P0), MoveCause::Effect, None);
            stacked(t, 1, "it was put into a graveyard");
            makes(
                t,
                3,
                "new Insect Token@0 1/1",
                "1/1 black Insect creature",
                &[K::Flying],
            );
        }),
        // "Whenever a card leaves your graveyard, create a 3/3 colorless Illusion artifact
        // creature token. This ability triggers only once each turn."
        ("Hologram Stalker", |t, n| {
            cr!("603.2");
            t.battlefield(P0, n);
            for p in [P0, P1] {
                for c in [
                    "Shock",
                    "Memnite",
                    "Forest",
                    "Sol Ring",
                    "Seal of Cleansing",
                ] {
                    t.graveyard(p, c);
                }
            }
            let v = gy(t, P0);
            let theirs = gy(t, P1)[0];
            goes(t, theirs, Zone::Exile, 0);
            discards_n(t, P0, &["Shock"], 0);
            let x = t.exile(P0, "Shock");
            goes(t, x, Zone::Hand(P0), 0);
            let illusion = |t: &mut TestGame| {
                let spec = "3/3 colorless Illusion artifact creature";
                makes(t, 1, "new Illusion Token@0 3/3", spec, &[]);
            };
            for (id, z) in [(v[0], Zone::Exile), (v[1], Zone::Hand(P0))] {
                let f = &mut fork(t);
                f.g.move_object(id, z, MoveCause::Effect, None);
                stacked(f, 1, "a card left it");
                illusion(f);
            }
            t.g.move_object(v[2], Zone::Battlefield, MoveCause::Effect, None);
            stacked(t, 1, "a card left it");
            illusion(t);
            goes(t, v[3], Zone::Library(P0), 0);
            // Another turn, whose doesn't matter; two cards at once.
            next_main(t, P1);
            let gone = [v[0], v[1]].map(|obj| mtg_engine::replacement::MoveEv {
                obj,
                to: Zone::Exile,
                pos: mtg_engine::ability::LibraryPosition::Top,
                cause: MoveCause::Effect,
                by: None,
                etb: Default::default(),
                source: None,
            });
            t.g.move_objects(gone.to_vec());
            stacked(t, 1, "two cards left it");
            illusion(t);
            next_main(t, P0);
            goes(t, v[4], Zone::Exile, 1);
        }),
    ]);
}

#[test]
fn tokens_as_a_permanent_enters() {
    cr!("603.6a", "111.2");
    cases(&[
        // "When this creature enters, create a 2/1 red Klingon Warrior creature token with
        // haste."
        ("Cha'DIch Investigator", |t, n| {
            came(t, n);
            makes(
                t,
                1,
                "new Klingon Warrior Token@0 2/1",
                "2/1 red Klingon Warrior creature",
                &[K::Haste],
            );
        }),
        // "When this enchantment enters, create a Wicked Role token attached to target creature
        // you control."
        ("Lord Skitter's Blessing", |t, n| {
            cr!("111.10q", "303.7", "608.2b");
            ruling!("Lord Skitter's Blessing", "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. The Role token won't be created.");
            let [b, g] = have_all(t, P0, ["Grizzly Bears", "Hill Giant"]);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Craw Wurm");
            came_at(t, n, &[obj(b)]);
            offered(t, &objs(&[b, g]));
            {
                let f = &mut fork(t);
                vanish(f, b);
                res(f, &[]);
            }
            res(t, &["new Wicked@0", "Grizzly Bears@0 3/3"]);
            let r = only_of(
                t,
                P0,
                1,
                "colorless Aura Role enchantment with enchant +2 named Wicked",
                &[],
            )[0];
            assert!(attached(t, r, b));
            {
                // Its own ability.
                let f = &mut fork(t);
                goes(&mut fork(f), r, Zone::Exile, 0);
                die_n(&mut fork(f), g, 0);
                let k = token_named(f, P0, "Food");
                goes(f, k, Zone::Graveyard(P0), 0);
                die_n(f, r, 1);
                res(f, &["P1 life -1"]);
            }
        }),
        // "Strange new worlds — When this creature enters, create X 1/1 red Officer creature
        // tokens, where X is the number of differently named lands you control."
        ("Excalbian Gamemaster", |t, n| {
            cr!("201.2a", "608.2h");
            ruling!("Excalbian Gamemaster", "count each land you control once, but only if its English name isn't exactly the same as another land you've already counted this way.");
            ruling!("Excalbian Gamemaster", "The value of X is calculated only once, as Excalbian Gamemaster's first ability resolves.");
            let officers = |t: &mut TestGame, k: usize| {
                let spec = "1/1 red Officer creature";
                makes(t, k, "new Officer Token@0 1/1", spec, &[]);
            };
            t.battlefield(P0, "Sol Ring");
            for l in ["Mountain", "Plains", "Wastes"] {
                t.battlefield(P1, l);
            }
            {
                let f = &mut fork(t);
                came(f, n);
                officers(f, 0);
            }
            for l in [
                "Forest",
                "Forest",
                "Snow-Covered Forest",
                "Island",
                "Island",
            ] {
                t.battlefield(P0, l);
            }
            came(t, n);
            t.battlefield(P0, "Swamp");
            officers(t, 4);
            t.battlefield(P0, "Mountain");
            assert_eq!(ntok(t, P0), 4);
        }),
        // "When this Class enters, each player creates a Food token."
        ("Party Dude", |_, n| {
            cr!("111.10b", "101.4");
            let t = &mut TestGame::new(3);
            came(t, n);
            res(
                t,
                &["new Food Token@0", "new Food Token@1", "new Food Token@2"],
            );
            for p in [P0, P1, P2] {
                let k = only_of(t, p, 1, FOOD, &[])[0];
                cracks(t, k);
            }
        }),
        // "When this enchantment enters, you may blight 1. If you do, create two 1/1 black and red
        // Goblin creature tokens."
        ("Boggart Mischief", |t, n| {
            ruling!("Boggart Mischief", "If you can't place -1/-1 counters on any creatures you control (probably because you control no creatures), you can't choose to blight.");
            ruling!("Boggart Mischief", "The creature you choose to put -1/-1 counters on doesn't have to have enough toughness to survive the process.");
            blight_for_goblins(t, n, 1);
        }),
        // "When this creature enters, you may blight 2. If you do, create two 1/1 black and red
        // Goblin creature tokens."
        ("Sourbread Auntie", |t, n| {
            ruling!("Sourbread Auntie", "If you can't place -1/-1 counters on any creatures you control (probably because you control no creatures), you can't choose to blight.");
            ruling!("Sourbread Auntie", "For example, if you blight 2, you can choose to put the counters on a 1/1 creature you control.");
            blight_for_goblins(t, n, 2);
        }),
        // "Landfall — Whenever a land you control enters, create a 2/2 red and green Worm creature
        // token with "This token can't block.""
        ("Cleveland Booker, Empath", |t, n| {
            cr!("509.1b");
            ruling!(
                "Cleveland Booker, Empath",
                "A landfall ability triggers whenever a land you control enters for any reason."
            );
            enters(t, P0, n, 0);
            enters(t, P0, "Memnite", 0);
            enters(t, P1, "Forest", 0);
            let l = t.hand(P0, "Dryad Arbor");
            t.play_land(P0, l).expect("a land");
            stacked(t, 1, "a land was played");
            let spec = "2/2 red and green Worm creature +1";
            let k = makes(t, 1, "new Worm Token@0 2/2", spec, &[])[0];
            // Each one, in P1's turn too.
            jump(t, P1);
            enters_n(t, "Forest", 1);
            t.resolve_all();
            let w = t.battlefield(P1, "Craw Wurm");
            let m = t.battlefield(P0, "Watchwolf");
            let l = token(t, P0);
            jump(t, P1);
            attack_as(t, &[(w, pl(P0))], 0);
            assert_eq!(
                [k, m, l].map(|b| p0_could_block(t, b, w)),
                [false, true, true]
            );
            end_combat(t);
            next_main(t, P0);
            attack_n(t, &[k], 0);
        }),
    ]);
}

/// Attackers having been declared: whether P0 could block `a` with `b`.
fn p0_could_block(t: &mut TestGame, b: ObjectId, a: ObjectId) -> bool {
    use mtg_engine::combat::{block_declaration_legal, block_options};
    t.g.recompute();
    let options = block_options(&t.g, &[P0]);
    block_declaration_legal(&t.g, &options, &[(b, a)])
}

/// "When this permanent enters, you may blight `k`. If you do, create two 1/1 black and red
/// Goblin creature tokens."
#[track_caller]
fn blight_for_goblins(t: &mut TestGame, n: &str, k: u32) {
    cr!("701.68a", "608.2c");
    t.battlefield(P1, "Craw Wurm");
    t.battlefield(P0, "Sol Ring");
    {
        // No creature: P0 can't blight, and isn't asked.
        let f = &mut fork(t);
        let c = came(f, n);
        if f.obj_now(c).is_creature() {
            vanish(f, c);
        }
        res(f, &[]);
    }
    let [m, w] = have_all(t, P0, ["Memnite", "Colossal Dreadmaw"]);
    let c = came(t, n);
    res_may(&mut fork(t), false, &[]);
    let mut mine = vec![m, w];
    if t.obj_now(c).is_creature() {
        mine.push(c);
    }
    let goblins = "2x new Goblin Token@0 1/1";
    {
        let f = &mut fork(t);
        f.answer_choose(P0, &[obj(m)]);
        res_may(f, true, &["Memnite@0 -> G0", goblins]);
    }
    t.answer_choose(P0, &[obj(w)]);
    let k = k as i32;
    let counters = format!("Colossal Dreadmaw@0 -1/-1={k}");
    let size = format!("Colossal Dreadmaw@0 {}/{}", 6 - k, 6 - k);
    res_may(t, true, &[&counters, &size, goblins]);
    chose(t, P0, (1, 1), &objs(&mine));
    only(t, P0, 2, "1/1 black and red Goblin creature", &[]);
}

#[test]
fn tokens_as_a_spell_is_cast_or_a_card_is_drawn() {
    cr!("111.2");
    cases(&[
        // "Whenever an opponent casts a noncreature spell, create a Food token."
        ("The Cabbage Merchant", |_, n| {
            cr!("601.2i", "111.10b");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            casts(t, P0, "Leonin Scimitar", &[], 0);
            for p in [P1, P2] {
                jump(t, p);
                casts(t, p, "Memnite", &[], 0);
                for s in ["Divination", "Leonin Scimitar"] {
                    cast_n(t, p, s, &[], 1);
                    counter_below(t);
                    let k = makes(t, 1, "new Food Token@0", FOOD, &[])[0];
                    cracks(t, k);
                }
            }
        }),
        // "Whenever an opponent draws a card during your turn, create a 1/1 blue Faerie creature
        // token with flying."
        ("Troi, Winging It", |_, n| {
            cr!("121.2");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            draws_n(t, P0, 1, 0);
            draws_n(t, P1, 2, 2);
            t.g.draw_cards(P2, 1);
            stacked(t, 1, "P2 drew a card");
            let spec = "1/1 blue Faerie creature";
            makes(t, 1, "new Faerie Token@0 1/1", spec, &[K::Flying]);
            assert_eq!(ntok(t, P0), 3);
            for p in [P1, P2] {
                next_main(t, p);
                for q in [P0, P1, P2] {
                    draws_n(t, q, 1, 0);
                }
            }
        }),
        // "Whenever you cast a noncreature spell, counter that spell. Create a number of 1/1 blue
        // Merfolk creature tokens equal to the amount of mana spent to cast that spell."
        ("Grandmother Goby", |t, n| {
            cr!("701.6a", "608.2h");
            t.battlefield(P0, n);
            casts(t, P0, "Grizzly Bears", &[], 0);
            jump(t, P1);
            casts(t, P1, "Divination", &[], 0);
            jump(t, P0);
            let spec = "1/1 blue Merfolk creature";
            let new = "new Merfolk Token@0 1/1";
            {
                let f = &mut fork(t);
                cast_n(f, P0, "Lotus Petal", &[], 1);
                res1(f, &["Lotus Petal@S -> G0"]);
                cast_n(f, P0, "Divination", &[], 1);
                res1(f, &["Divination@S -> G0", &format!("3x {new}")]);
                only(f, P0, 3, spec, &[]);
            }
            // It costs {1} less: the mana spent, not the mana value.
            t.battlefield(P0, "Goblin Electromancer");
            cast_n(t, P0, "Divination", &[], 1);
            res1(&mut fork(t), &["Divination@S -> G0", &format!("2x {new}")]);
            // The spell is gone already.
            counter_below(t);
            makes(t, 2, new, spec, &[]);
        }),
        // "Whenever you cast a spell during an opponent's turn, create a 2/2 red Soldier creature
        // token with firebending 1."
        ("Fire Nation Occupation", |_, n| {
            cr!("702.189a");
            ruling!(
                "Fire Nation Occupation",
                "Firebending abilities aren't mana abilities. They use the stack"
            );
            ruling!(
                "Fire Nation Occupation",
                "\"Firebending N\" is a keyword that represents the ability"
            );
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            for p in [P1, P2] {
                jump(t, p);
                casts(t, P1, "Shock", &[pl(P0)], 0);
                for s in ["Shock", "Shock"] {
                    // (Not `cast_n`, which casts it in P0's turn too.)
                    super::vg4g_common::cast_n(t, P0, s, &[pl(P1)], 1);
                    counter_below(t);
                    makes(
                        t,
                        1,
                        "new Soldier Token@0 2/2",
                        "2/2 red Soldier creature",
                        &[K::Firebending],
                    );
                }
            }
            let k = all_tokens(t, P0)[0];
            next_main(t, P0);
            attack_as(t, &[(k, pl(P1))], 1);
            res(t, &["P0 mana R=1"]);
        }),
        // "Seek out — Whenever you draw your second card each turn, create a token that's a copy
        // of another target creature you control, except it isn't legendary, it's an Illusion
        // artifact in addition to its other types, and it has haste. Exile that token at the
        // beginning of the next end step."
        ("Reg Barclay, Fidgety Fantasist", |t, n| {
            cr!("707.9b", "707.9d", "603.7a", "121.2");
            ruling!("Reg Barclay, Fidgety Fantasist", "It doesn't copy whether that creature is tapped or untapped, whether it has any counters on it");
            ruling!("Reg Barclay, Fidgety Fantasist", "A permanent with a seek out ability doesn't need to have been under your control when the first card is drawn for its ability to trigger.");
            let [j, b] = have_all(t, P0, ["Jedit Ojanen", "Grizzly Bears"]);
            add(t, j, "+1/+1", 2);
            tap(t, j);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Craw Wurm");
            draws_n(t, P0, 1, 0);
            let c = t.battlefield(P0, n);
            draws_n(t, P1, 2, 0);
            aim(t, j);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second card");
            offered(t, &objs(&[j, b]));
            {
                let f = &mut fork(t);
                vanish(f, j);
                res(f, &[]);
            }
            res(t, &["new Jedit Ojanen@0 5/5"]);
            let k = only(
                t,
                P0,
                1,
                "5/5 white and blue Cat Warrior Illusion artifact creature named Jedit Ojanen",
                &[K::Haste],
            )[0];
            draws_n(t, P0, 2, 0);
            {
                // Without Reg Barclay, and whoever controls the token.
                let f = &mut fork(t);
                vanish(f, c);
                give(f, k, P1);
                trigger_at(f, P0, Step::End, 1);
                res(f, &["Jedit Ojanen@1 -> gone"]);
            }
            {
                // The haste isn't for the turn only.
                let f = &mut fork(t);
                trigger_at(f, P0, Step::End, 1);
                counter_top(f);
                next_main(f, P1);
                assert!(kw(f, k, K::Haste));
                quiet(f, P1, Step::End);
            }
            trigger_at(t, P0, Step::End, 1);
            res(t, &["Jedit Ojanen@0 -> gone"]);
            // Another turn, P1's.
            next_main(t, P1);
            draws_n(t, P0, 1, 0);
            aim(t, b);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second card of another turn");
            res(t, &["new Grizzly Bears@0 2/2"]);
            trigger_at(t, P1, Step::End, 1);
            res(t, &["Grizzly Bears@0 -> gone"]);
        }),
        // "Seek out — Whenever you draw your second card each turn, create two tapped Treasure
        // tokens."
        ("Rom and Leeta, Unlikely Pair", |t, n| {
            cr!("111.10a", "121.2");
            ruling!("Rom and Leeta, Unlikely Pair", "A permanent with a seek out ability doesn't need to have been under your control when the first card is drawn for its ability to trigger.");
            draws_n(t, P0, 1, 0);
            t.battlefield(P0, n);
            draws_n(t, P1, 2, 0);
            for p in [P1, P0] {
                t.g.draw_cards(P0, 1);
                stacked(t, 1, "the second card");
                let new = "new Treasure Token@0 tapped";
                let k = makes(t, 2, new, &format!("tapped {TREASURE}"), &[])[0];
                cracks(t, k);
                draws_n(t, P0, 2, 0);
                next_main(t, p);
                draws_n(t, P0, if p == P0 { 0 } else { 1 }, 0);
            }
            // (P0's draw step was the first card.)
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second card");
        }),
    ]);
}

#[test]
fn tokens_in_combat() {
    cr!("111.2");
    cases(&[
        // "Whenever one or more artifact creatures you control deal combat damage to a player,
        // create a token that's a copy of target artifact token you control."
        ("Jurati, Cordial Queen", |_, n| {
            cr!("510.2", "707.2", "603.3d");
            ruling!("Jurati, Cordial Queen", "It doesn't copy whether that token is tapped or untapped, whether it has any counters on it");
            ruling!("Jurati, Cordial Queen", "If the original token is copying something else, then the new token enters as whatever that token copied.");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let [a, b, g] = have_all(t, P0, ["Alpha Myr", "Memnite", "Hill Giant"]);
            {
                // No artifact token to target.
                let f = &mut fork(t);
                soldiers(f, P0);
                token_named(f, P1, "Food");
                strikes(f, P1, &[a], 0);
            }
            let theirs = t.battlefield(P1, "Alpha Myr");
            let e = token_named(t, P0, "Food");
            let o = copy_token(t, P0, "Ornithopter");
            add(t, o, "+1/+1", 2);
            tap(t, o);
            soldiers(t, P0);
            token_named(t, P1, "Food");
            strikes(t, P1, &[g], 0);
            pings_n(t, a, pl(P1), 0);
            {
                let f = &mut fork(t);
                jump(f, P1);
                f.g.deal_damage(theirs, pl(P2), 2, true);
                stacked(f, 0, "P1's Myr");
                let w = f.battlefield(P1, "Craw Wurm");
                f.g.deal_damage(a, obj(w), 2, true);
                stacked(f, 0, "a creature");
            }
            {
                let f = &mut fork(t);
                aim(f, o);
                attack_as(f, &[(c, pl(P2)), (a, pl(P2)), (b, pl(P2))], 0);
                f.advance_to(P0, Step::CombatDamage);
                stacked(f, 1, "several of them");
                offered_as_they_are(f, (1, 1), &objs(&[e, o]));
                res(f, &["new Ornithopter@0 0/2"]);
                let k = *all_tokens(f, P0).last().unwrap();
                let spec = "0/2 colorless Thopter artifact creature named Ornithopter";
                check_token(f, k, spec, &[K::Flying]);
            }
            {
                // Two players: one ability for each.
                let f = &mut fork(t);
                attack_as(f, &[(a, pl(P1)), (b, pl(P2)), (g, pl(P2))], 0);
                f.advance_to(P0, Step::CombatDamage);
                stacked(f, 2, "damage to two players");
            }
            {
                // To P0 themselves; and in P1's turn.
                let f = &mut fork(t);
                f.g.deal_damage(a, pl(P0), 2, true);
                stacked(f, 1, "a player, P0");
                counter_top(f);
                jump(f, P1);
                aim(f, e);
                f.g.deal_damage(a, pl(P2), 2, true);
                stacked(f, 1, "in P1's turn");
                offered_as_they_are(f, (1, 1), &objs(&[e, o]));
                let s = snap(f);
                f.resolve();
                s.diff(f, &["new Food Token@0"]);
            }
            aim(t, e);
            attack_as(t, &[(a, pl(P1))], 0);
            t.advance_to(P0, Step::CombatDamage);
            stacked(t, 1, "one of them");
            res(t, &["new Food Token@0"]);
        }),
        // "Battlefront — Whenever you attack, for each opponent you attacked this turn, create a
        // tapped and attacking 2/1 red Klingon Warrior creature token with haste."
        ("Rite of Ascension", |_, n| {
            cr!("508.3d", "508.4");
            ruling!("Rite of Ascension", "Battlefront abilities won't count an opponent if you attacked only planeswalkers that player controlled");
            ruling!("Rite of Ascension", "Opponents you attacked this turn that left the game later in the turn are still counted by battlefront abilities.");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            let [a, b] = have_all(t, P0, ["Hill Giant", "Craw Wurm"]);
            let theirs = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P1, "Jace Beleren");
            let warriors = |t: &mut TestGame, k: usize| {
                makes(
                    t,
                    k,
                    "new Klingon Warrior Token@0 2/1 tapped attacking",
                    "tapped attacking 2/1 red Klingon Warrior creature",
                    &[K::Haste],
                );
            };
            {
                let f = &mut fork(t);
                jump(f, P1);
                attack_as(f, &[(theirs, pl(P2))], 0);
            }
            {
                // Two creatures, one opponent.
                let f = &mut fork(t);
                attack_as(f, &[(a, pl(P2)), (b, pl(P2))], 1);
                warriors(f, 1);
            }
            {
                let f = &mut fork(t);
                attack_as(f, &[(a, pl(P2)), (b, pl(P1))], 1);
                warriors(f, 2);
            }
            {
                // A planeswalker only.
                let f = &mut fork(t);
                attack_as(f, &[(a, obj(w))], 1);
                warriors(f, 0);
            }
            attack_as(t, &[(a, pl(P2))], 1);
            counter_top(t);
            another_combat(t, &[a]);
            {
                // P2 has left the game.
                let f = &mut fork(t);
                f.g.players[2].life = 0;
                f.settle();
                assert!(f.has_lost(P2));
                attack_as(f, &[(a, pl(P1))], 1);
                warriors(f, 2);
            }
            {
                // The next turn.
                let f = &mut fork(t);
                next_main(f, P0);
                attack_as(f, &[(a, pl(P1))], 1);
                warriors(f, 1);
            }
            attack_as(t, &[(a, pl(P1))], 1);
            warriors(t, 2);
        }),
        // "Whenever Worf attacks, for each attacking non-Faerie creature, create a tapped and
        // attacking 1/1 blue Faerie creature token with flying."
        ("Worf, Still Not Merry", |_, n| {
            cr!("508.3a", "508.4", "608.2h");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let [a, b, m, x, y] = have_all(
                t,
                P0,
                [
                    "Hill Giant",
                    "Craw Wurm",
                    "Memnite",
                    "Faerie Miscreant",
                    "Woodland Changeling",
                ],
            );
            let home = t.battlefield(P0, "Ogre Warrior");
            t.battlefield(P1, "Ogre Warrior");
            let [j, v] = have_all(t, P0, ["Jedit Ojanen", "Alaborn Grenadier"]);
            attack_as(&mut fork(t), &[(a, pl(P1)), (j, pl(P1))], 0);
            tap(t, home);
            let faeries = |t: &mut TestGame, k: usize| {
                makes(
                    t,
                    k,
                    "new Faerie Token@0 1/1 tapped attacking",
                    "tapped attacking 1/1 blue Faerie creature",
                    &[K::Flying],
                );
            };
            {
                let f = &mut fork(t);
                attack_as(f, &[(c, pl(P1))], 1);
                faeries(f, 1);
            }
            let all = [
                (c, pl(P1)),
                (a, pl(P1)),
                (b, pl(P2)),
                (m, pl(P2)),
                (x, pl(P1)),
                (y, pl(P2)),
                (v, pl(P2)),
            ];
            attack_as(t, &all, 1);
            // (As it resolves.)
            vanish(t, m);
            untap(t, x);
            faeries(t, 4);
        }),
        // "Flying. Whenever this creature attacks, target creature defending player controls gets
        // -3/-0 until end of turn, then create a token that's a copy of this creature."
        ("Giant Space Amoeba", |_, n| {
            cr!("508.3a", "508.5a", "611.2a", "707.2", "608.2h");
            ruling!("Giant Space Amoeba", "if the ability does trigger, but the target creature is an illegal target as the ability tries to resolve, the ability won't resolve and none of its effects will happen.");
            ruling!("Giant Space Amoeba", "If the defending player doesn't control any creatures, Giant Space Amoeba's triggered ability won't be put onto the stack.");
            ruling!("Giant Space Amoeba", "The token doesn't copy whether Giant Space Amoeba is tapped or untapped, whether it has any counters on it");
            ruling!("Giant Space Amoeba", "If Giant Space Amoeba leaves the battlefield before its last ability resolves, the token will still enter as a copy of Giant Space Amoeba");
            ruling!(
                "Giant Space Amoeba",
                "The token copy will have Giant Space Amoeba's abilities"
            );
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            add(t, c, "+1/+1", 2);
            let g = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Sol Ring");
            t.battlefield(P2, "Craw Wurm");
            attack_as(&mut fork(t), &[(c, pl(P1))], 0);
            let [w, b] = have_all(t, P1, ["Craw Wurm", "Grizzly Bears"]);
            attack_as(&mut fork(t), &[(g, pl(P1))], 0);
            aim(t, w);
            attack_as(t, &[(c, pl(P1)), (g, pl(P1))], 1);
            offered(t, &objs(&[w, b]));
            {
                let f = &mut fork(t);
                vanish(f, w);
                res(f, &[]);
            }
            let new = "new Giant Space Amoeba@0 3/3";
            {
                let f = &mut fork(t);
                vanish(f, c);
                res(f, &["Craw Wurm@1 3/4", new]);
            }
            let s = res(t, &["Craw Wurm@1 3/4", new]);
            let k = only(
                t,
                P0,
                1,
                "3/3 blue Germ creature +1 named Giant Space Amoeba",
                &[K::Flying],
            )[0];
            s.fades(t, &[]);
            vanish(t, c);
            next_main(t, P0);
            aim(t, b);
            attack_as(t, &[(k, pl(P1))], 1);
            res(t, &["Grizzly Bears@1 -1/2", new]);
        }),
        // "When Grilka enters, gain control of target creature an opponent controls until end of
        // turn. Untap it. Until end of turn, it gains trample, haste, and "Whenever this creature
        // deals combat damage to a player, create that many tapped Treasure tokens.""
        ("Grilka, Widowed Warrior", |_, n| {
            cr!("603.6a", "611.2a", "613.1b", "701.26b");
            let t = &mut TestGame::new(3);
            let [w, b] = have_all(t, P1, ["Craw Wurm", "Grizzly Bears"]);
            t.battlefield(P1, "Sol Ring");
            let d = t.battlefield(P2, "Hill Giant");
            let g = t.battlefield(P0, "Hill Giant");
            tap(t, w);
            t.g.obj_mut(w).summoning_sick = true;
            let c = came_at(t, n, &[obj(w)]);
            offered(t, &objs(&[w, b, d]));
            my_main2(t);
            res(
                t,
                &[
                    "Craw Wurm@1 +haste",
                    "Craw Wurm@1 +trample",
                    "Craw Wurm@1 not tapped",
                    "Craw Wurm@1 to 0",
                ],
            );
            vanish(t, c);
            let treasures = |t: &mut TestGame, k: usize| {
                let new = "new Treasure Token@0 tapped";
                let v = makes(t, k, new, &format!("tapped {TREASURE}"), &[]);
                cracks(t, v[0]);
            };
            {
                let f = &mut fork(t);
                f.g.deal_damage(w, pl(P1), 2, false);
                f.g.deal_damage(w, obj(b), 2, true);
                f.g.deal_damage(g, pl(P2), 2, true);
                stacked(f, 0, "no combat damage of its to a player");
                f.g.deal_damage(w, pl(P1), 4, true);
                stacked(f, 1, "4 combat damage");
                {
                    let f = &mut fork(f);
                    f.g.deal_damage(w, pl(P0), 1, true);
                    stacked(f, 2, "a player, P0");
                }
                treasures(f, 4);
            }
            {
                // In the turn's end step, and the next turn.
                let f = &mut fork(t);
                f.advance_to(P0, Step::End);
                assert_eq!(f.obj_now(w).controller, P0);
                assert!(kw(f, w, K::Haste) && kw(f, w, K::Trample));
                let g = &mut fork(f);
                g.g.deal_damage(w, pl(P2), 3, true);
                stacked(g, 1, "still that turn");
                next_main(f, P1);
                assert_eq!(f.obj_now(w).controller, P1);
                is(f, w, (6, 4), &[]);
                f.g.deal_damage(w, pl(P2), 3, true);
                stacked(f, 0, "it's over");
            }
            jump(t, P0);
            attack_as(t, &[(w, pl(P2)), (g, pl(P2))], 0);
            t.advance_to(P0, Step::CombatDamage);
            stacked(t, 1, "6 combat damage");
            treasures(t, 6);
        }),
    ]);
}

#[test]
fn keywords_as_a_permanent_enters() {
    cr!("603.6a", "611.2a");
    cases(&[
        // "When Worf enters, for each opponent, gain control of up to one target creature that
        // player controls with mana value 3 or less until end of turn. Untap those creatures.
        // Until end of turn, they become Warriors in addition to their other types and gain
        // haste."
        ("Worf, Intelligence Contractor", |_, n| {
            cr!("613.1b", "613.1d", "701.26b", "202.3e");
            ruling!("Worf, Intelligence Contractor", "If a creature on the battlefield has {X} in its mana cost, X is 0 for the purpose of determining its mana value.");
            let t = &mut TestGame::new(3);
            let [a, b, x] = have_all(t, P1, ["Grizzly Bears", "Memnite", "Walking Ballista"]);
            add(t, x, "+1/+1", 5);
            t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Sol Ring");
            let [c, d] = have_all(t, P2, ["Trained Armodon", "Savannah Lions"]);
            t.battlefield(P2, "Craw Wurm");
            t.battlefield(P0, "Memnite");
            for id in [a, b, c, d] {
                tap(t, id);
            }
            {
                // One target only.
                let f = &mut fork(t);
                f.answer_targets(P0, &[]);
                f.answer_targets(P0, &[obj(d)]);
                came(f, n);
                res(
                    f,
                    &[
                        "Savannah Lions@2 +haste",
                        "Savannah Lions@2 not tapped",
                        "Savannah Lions@2 to 0",
                    ],
                );
            }
            {
                // None.
                let f = &mut fork(t);
                f.answer_targets(P0, &[]);
                f.answer_targets(P0, &[]);
                came(f, n);
                res(f, &[]);
            }
            t.answer_targets(P0, &[obj(a)]);
            t.answer_targets(P0, &[obj(c)]);
            let w = came(t, n);
            nth_offer(t, 1, (0, 1), &objs(&[a, b, x]));
            nth_offer(t, 0, (0, 1), &objs(&[c, d]));
            my_main2(t);
            let s = res(
                t,
                &[
                    "Grizzly Bears@1 +haste",
                    "Grizzly Bears@1 not tapped",
                    "Grizzly Bears@1 to 0",
                    "Trained Armodon@2 +haste",
                    "Trained Armodon@2 not tapped",
                    "Trained Armodon@2 to 0",
                ],
            );
            vanish(t, w);
            assert!(has_types(t, a, &[CardType::Creature], &["Bear", "Warrior"]));
            assert!(has_types(
                t,
                c,
                &[CardType::Creature],
                &["Elephant", "Warrior"]
            ));
            let mut f = fork(t);
            f.advance_to(P0, Step::End);
            assert_eq!([a, c].map(|o| f.obj_now(o).controller), [P0, P0]);
            assert!(has_types(
                &f,
                a,
                &[CardType::Creature],
                &["Bear", "Warrior"]
            ));
            s.fades(t, &[]);
            assert_eq!([a, c].map(|o| t.obj_now(o).controller), [P1, P2]);
            assert!(has_types(t, a, &[CardType::Creature], &["Bear"]));
        }),
        // "Kicker {2}. Deathtouch. When this creature enters, if it was kicked, other creatures
        // you control gain deathtouch until end of turn."
        ("Blood-Sport Champion", |t, n| {
            cr!("702.33d", "603.4", "611.2c");
            ruling!(
                "Blood-Sport Champion",
                "If a spell's kicker cost was paid, the spell is \"kicked.\""
            );
            have_all(t, P0, ["Grizzly Bears", "Hill Giant", "Sol Ring"]);
            t.battlefield(P1, "Grizzly Bears");
            enters(t, P0, n, 0);
            for k in [false, true] {
                t.lands(P0, "Swamp", 1);
                wastes(t, 3);
                let c = t.hand(P0, n);
                t.cast(P0, c).kicked(k).go();
                t.resolve();
                stacked(t, if k { 1 } else { 0 }, "kicked or not");
            }
            let f = &mut fork(t);
            let s = res(
                t,
                &[
                    "2x Blood-Sport Champion@0 +deathtouch",
                    "Grizzly Bears@0 +deathtouch",
                    "Hill Giant@0 +deathtouch",
                ],
            );
            let k = t.battlefield(P0, "Craw Wurm");
            t.g.recompute();
            assert!(!kw(t, k, K::Deathtouch), "it entered later");
            vanish(t, k);
            enters(&mut fork(t), P0, "Grizzly Bears", 0);
            s.fades(t, &[]);
            // The kicked one has left.
            let c = f.named_on_battlefield(n);
            vanish(f, *c.last().unwrap());
            f.resolve_all();
            for b in f.named_on_battlefield("Hill Giant") {
                assert!(kw(f, b, K::Deathtouch));
            }
        }),
        // "Whenever this creature or another Klingon or Warrior you control enters, creatures you
        // control gain lifelink until end of turn."
        ("Indelicate Healer", |t, n| {
            cr!("611.2c");
            have_all(t, P0, ["Grizzly Bears", "Sol Ring"]);
            t.battlefield(P1, "Ogre Warrior");
            {
                let f = &mut fork(t);
                enters_n(f, n, 1);
                res(
                    f,
                    &["Grizzly Bears@0 +lifelink", "Indelicate Healer@0 +lifelink"],
                );
            }
            t.battlefield(P0, n);
            enters(t, P0, "Hill Giant", 0);
            enters(t, P0, "Leonin Scimitar", 0);
            enters(t, P1, "Ogre Warrior", 0);
            {
                // Another Healer: each one's ability.
                let f = &mut fork(t);
                enters_n(f, n, 2);
            }
            {
                // A Klingon that's no Warrior, in P1's turn.
                let f = &mut fork(t);
                jump(f, P1);
                enters_n(f, KLINGON, 1);
            }
            enters_n(t, "Ogre Warrior", 1);
            res(
                t,
                &[
                    "Grizzly Bears@0 +lifelink",
                    "Hill Giant@0 +lifelink",
                    "Indelicate Healer@0 +lifelink",
                    "Ogre Warrior@0 +lifelink",
                ],
            );
            let k = t.battlefield(P0, "Craw Wurm");
            t.g.recompute();
            assert!(!kw(t, k, K::Lifelink), "it entered later");
            vanish(t, k);
            enters_n(&mut fork(t), KLINGON, 1);
            let all = t.g.battlefield.clone();
            // (`fades` doesn't look at lifelink.)
            lasts(t, all[0], (2, 2), &[K::Lifelink]);
            next_main(t, P1);
            assert!(all.iter().all(|c| !kw(t, *c, K::Lifelink)), "it's over");
        }),
        // "Whenever this Spacecraft enters or attacks, one or two target Klingons and/or Warriors
        // you control gain flying until end of turn." "4+ | Flying"
        ("K't'inga-Class Battle Cruiser", |t, n| {
            cr!("508.3a", "601.2c", "603.3d", "702.184a");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Ogre Warrior");
            enters(&mut fork(t), P0, n, 0);
            let v = have_all(t, P0, [KLINGON, "Ogre Warrior", "Jedit Ojanen"]);
            {
                let f = &mut fork(t);
                let c = came_at(f, n, &[obj(v[1])]);
                offered_n(f, (1, 2), &objs(&v));
                res(f, &["Ogre Warrior@0 +flying"]);
                next_main(f, P0);
                let h = f.named_on_battlefield("Hill Giant")[0];
                {
                    // (A modified colorless creature and a legendary one.)
                    let f = &mut fork(f);
                    let m = f.battlefield(P0, "Memnite");
                    add(f, m, "+1/+1", 1);
                    attack_n(f, &[h, m, v[1], v[2]], 0);
                }
                add(f, c, "charge", 4);
                f.answer_targets(P0, &[obj(v[1]), obj(v[2])]);
                attack_n(f, &[c, h], 1);
                offered_n(f, (1, 2), &objs(&v));
                res(f, &["Ogre Warrior@0 +flying", "Jedit Ojanen@0 +flying"]);
            }
            t.answer_targets(P0, &[obj(v[0]), obj(v[2])]);
            came(t, n);
            {
                // One target is illegal.
                let f = &mut fork(t);
                vanish(f, v[0]);
                res(f, &["Jedit Ojanen@0 +flying"]);
            }
            my_main2(t);
            let first = format!("{KLINGON}@0 +flying");
            let s = res(t, &[&first, "Jedit Ojanen@0 +flying"]);
            s.fades(t, &[]);
        }),
    ]);
}

/// A Klingon that's no Warrior.
const KLINGON: &str = "Warship Flight Crew";

/// P0 has `n` more Wastes.
fn wastes(t: &mut TestGame, n: usize) {
    for _ in 0..n {
        t.battlefield(P0, "Wastes");
    }
}

#[test]
fn keywords_as_a_spell_is_cast_or_a_card_is_drawn_or_discarded() {
    cr!("611.2a");
    cases(&[
        // "Trample. Whenever you cast a spell, this creature gains indestructible until end of
        // turn."
        ("Invasion of Ixalan // Belligerent Regisaur", |t, n| {
            cr!("601.2i", "702.12b");
            let c = back_face(t, P0, n);
            assert_eq!(t.obj_now(c).chars.name, "Belligerent Regisaur");
            t.battlefield(P0, "Hill Giant");
            let l = t.hand(P0, "Forest");
            t.play_land(P0, l).expect("a land");
            stacked(t, 0, "a land isn't cast");
            jump(t, P1);
            casts(t, P1, "Divination", &[], 0);
            {
                // In P1's turn.
                let f = &mut fork(t);
                cast_n(f, P0, "Shock", &[pl(P1)], 1);
                res1(f, &["Belligerent Regisaur@0 +indestructible"]);
            }
            jump(t, P0);
            cast_n(t, P0, "Memnite", &[], 1);
            counter_below(t);
            let s = res(t, &["Belligerent Regisaur@0 +indestructible"]);
            {
                // Each spell.
                let f = &mut fork(t);
                cast_n(f, P0, "Lava Spike", &[pl(P1)], 1);
            }
            s.fades(t, &[]);
        }),
        // "Whenever you cycle or discard a card, this creature gains indestructible until end of
        // turn."
        ("Pitiless Vizier", |t, n| {
            cr!("702.29d", "701.9a");
            ruling!("Pitiless Vizier", "An ability that triggers whenever you “cycle or discard” a card triggers only once if you cycle a card.");
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Hill Giant");
            discards_n(t, P1, &["Shock"], 0);
            let k = t.hand(P0, "Shock");
            goes(t, k, Zone::Graveyard(P0), 0);
            {
                // Cycling a card is discarding it: once (the cycling ability is below it).
                let f = &mut fork(t);
                wastes(f, 2);
                let k = f.hand(P0, "Barkhide Mauler");
                act(f, P0, k, "cycling", &[]).expect("cycling");
                stacked(f, 2, "a card was cycled");
                f.resolve();
                assert!(kw(f, c, K::Indestructible));
            }
            {
                let f = &mut fork(t);
                jump(f, P1);
                discards_n(f, P0, &["Forest"], 1);
            }
            let v = in_hand(t, P0, ["Forest", "Shock"]);
            let both: Vec<_> = v.iter().map(|c| (P0, *c)).collect();
            t.g.discard_together(&both, None);
            stacked(t, 2, "two cards");
            counter_top(t);
            let s = res(t, &["Pitiless Vizier@0 +indestructible"]);
            s.fades(t, &[]);
        }),
        // "Whenever you draw your second card each turn, choose one — • Target creature gains
        // flying until end of turn. • Tap target creature."
        ("Graviton, Fundamental Force", |t, n| {
            cr!("700.2b", "121.2", "701.26a");
            let [b, g] = have_all(t, P0, ["Grizzly Bears", "Hill Giant"]);
            let w = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P1, "Sol Ring");
            draws_n(t, P0, 1, 0);
            let c = t.battlefield(P0, n);
            draws_n(t, P1, 2, 0);
            {
                let f = &mut fork(t);
                modes(f, &[1]);
                aim(f, w);
                f.g.draw_cards(P0, 1);
                stacked(f, 1, "the second card");
                assert_eq!(last_modes(f), (vec![0, 1], 1, 1));
                offered(f, &objs(&[b, c, g, w]));
                res(f, &["Craw Wurm@1 tapped"]);
                draws_n(f, P0, 2, 0);
                next_main(f, P1);
                draws_n(f, P0, 1, 0);
                draws_n(f, P0, 1, 1);
            }
            modes(t, &[0]);
            aim(t, g);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second card");
            offered(t, &objs(&[b, c, g, w]));
            p0_picks_modes(t);
            let s = res(t, &["Hill Giant@0 +flying"]);
            s.fades(t, &[]);
        }),
        // "Seek out — Whenever you draw your second card each turn, creatures you control gain
        // flying, double strike, vigilance, and haste until end of turn."
        ("Tom Paris, Risk-Taker", |t, n| {
            cr!("121.2", "611.2c");
            ruling!("Tom Paris, Risk-Taker", "A permanent with a seek out ability doesn't need to have been under your control when the first card is drawn for its ability to trigger.");
            have_all(t, P0, ["Grizzly Bears", "Sol Ring"]);
            t.battlefield(P1, "Craw Wurm");
            draws_n(t, P0, 1, 0);
            t.battlefield(P0, n);
            draws_n(t, P1, 2, 0);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second card");
            let want: Vec<String> = ["Grizzly Bears@0", n]
                .iter()
                .flat_map(|c| {
                    let c = c.trim_end_matches("@0").to_string();
                    ["flying", "double strike", "vigilance", "haste"].map(|k| format!("{c}@0 +{k}"))
                })
                .collect();
            let want: Vec<&str> = want.iter().map(|x| x.as_str()).collect();
            let s = res(t, &want);
            let k = t.battlefield(P0, "Hill Giant");
            t.g.recompute();
            assert!(!kw(t, k, K::Flying), "it entered later");
            vanish(t, k);
            draws_n(t, P0, 2, 0);
            {
                let f = &mut fork(t);
                next_main(f, P1);
                draws_n(f, P0, 1, 0);
                draws_n(f, P0, 1, 1);
            }
            s.fades(t, &[]);
        }),
    ]);
}

#[test]
fn keywords_as_a_creature_attacks() {
    cr!("508.3a", "611.2a");
    cases(&[
        // "Whenever a creature with a counter on it attacks one of your opponents, that creature
        // gains flying until end of turn."
        ("Skyboon Evangelist", |_, n| {
            cr!("122.1");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let [a, b, g] = have_all(t, P0, ["Grizzly Bears", "Alaborn Grenadier", "Craw Wurm"]);
            add(t, a, "+1/+1", 1);
            add(t, b, "charge", 2);
            let r = t.battlefield(P0, "Leonin Scimitar");
            add(t, r, "charge", 1);
            attach(t, r, g);
            let theirs = t.battlefield(P1, "Hill Giant");
            add(t, theirs, "-1/-1", 1);
            let w = t.battlefield(P1, "Jace Beleren");
            attack_as(&mut fork(t), &[(g, pl(P1)), (c, pl(P1))], 0);
            attack_as(&mut fork(t), &[(a, obj(w))], 0);
            {
                // P1's creature attacks P0, and P2.
                let f = &mut fork(t);
                jump(f, P1);
                attack_as(&mut fork(f), &[(theirs, pl(P0))], 0);
                attack_as(f, &[(theirs, pl(P2))], 1);
                res(f, &["Hill Giant@1 +flying"]);
            }
            attack_as(t, &[(a, pl(P1)), (b, pl(P2)), (g, pl(P2))], 2);
            {
                // It has no counter any more.
                let f = &mut fork(t);
                f.g.obj_mut(a).counters.clear();
                f.g.obj_mut(b).counters.clear();
                f.resolve_all();
                assert_eq!([a, b, g].map(|o| kw(f, o, K::Flying)), [true, true, false]);
            }
            let s = snap(t);
            t.resolve_all();
            s.diff(
                t,
                &["Grizzly Bears@0 +flying", "Alaborn Grenadier@0 +flying"],
            );
            s.fades(t, &[]);
        }),
    ]);
}
