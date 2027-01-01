//! verified-gap-2 (chunk C): more activated abilities that put or remove counters: returning
//! from the graveyard with a counter, power-up and exhaust abilities, counters on targets
//! with type restrictions, and remove-counter costs with other effects. Each row checks
//! the exact counters on the exact object (and none on the decoys) and a decoy for each
//! target restriction, cost filter and activation restriction.

use super::structure_seed_common::{go_to, surveils};
use super::vg2c_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2c_counters_misc() {
    cr!("602.2", "122.1", "118.3", "701.27a");
    let rows: &[Row] = &[
        ("Uchbenbak, the Great Mistake", || {
            // "Descend 8 — {4}{U}{B}: Return this card from your graveyard to the
            // battlefield with a finality counter on it. Activate only if there are eight
            // or more permanent cards in your graveyard and only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Uchbenbak, the Great Mistake");
            pay(&mut t, P0, "4UB");
            for _ in 0..6 {
                t.graveyard(P0, "Grizzly Bears");
            }
            fill_yard(&mut t, P0, 3);
            for _ in 0..3 {
                t.graveyard(P1, "Grizzly Bears");
            }
            assert!(
                refused(&mut t, P0, s, "finality", &[]),
                "seven permanent cards"
            );
            t.graveyard(P0, "Bonesplitter");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "finality", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "finality", &[]);
            let u = t.g.current(s);
            assert!(t.on_battlefield(u));
            assert_eq!(t.obj_now(u).controller, P0);
            has_counters(&t, u, &[("finality", 1)]);
        }),
        ("Animal Sanctuary", || {
            // "{2}, {T}: Put a +1/+1 counter on target Bird, Cat, Dog, Goat, Ox, or Snake."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Animal Sanctuary");
            pay(&mut t, P0, "2");
            let animals: Vec<ObjectId> = [
                "Roc of Kher Ridges",
                "Oreskos Swiftclaw",
                "Lightning Hounds",
                "Wild Colos",
                "Pillarfield Ox",
                "Harrier Naga",
            ]
            .iter()
            .map(|n| t.battlefield(P1, n))
            .collect();
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "bird, cat", &[ob(animals[4])]);
            offers(&t, P0, &animals, &[bear, s]);
            has_counters(&t, animals[4], &[("+1/+1", 1)]);
            no_counters(&t, &[animals[0], animals[5], bear]);
        }),
        ("Nick Fury, Agent of S.H.I.E.L.D.", || {
            // "Power-up — {W}{U}{B}{R}{G}: Put two +1/+1 counters on Nick Fury, then look
            // at the top seven cards of your library. You may put a Hero, Equipment, or
            // Vehicle card from among them onto the battlefield. If it's a double-faced
            // card, you may transform it. Put the rest on the bottom of your library in a
            // random order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nick Fury, Agent of S.H.I.E.L.D.");
            old(&mut t, s);
            pay(&mut t, P0, "WUBRG");
            let top = stack(
                &mut t,
                P0,
                &[
                    "Ant-Man, Scott Lang",
                    "Bonesplitter",
                    "Smuggler's Copter",
                    "Grizzly Bears",
                    "Shock",
                    "Millstone",
                    "Opt",
                    "Hill Giant",
                ],
            );
            choose(&mut t, P0, &[top[1]]);
            run(&mut t, P0, s, "power-up", &[]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            last_offers(&t, &top[..3], &top[3..]);
            assert_eq!(choice_bounds(&t, top[0]), (0, 1), "you may put one");
            assert!(t.on_battlefield(t.g.current(top[1])));
            assert!(!order_asked(&t, P0), "a random order");
            let bottom = bottom_n(&t, P0, 6);
            for c in [0, 2, 3, 4, 5, 6] {
                assert!(
                    bottom.contains(&t.g.current(top[c])),
                    "the rest on the bottom"
                );
            }
            assert_eq!(top_n(&t, P0, 1), vec![top[7]], "the eighth card stays");
            pay(&mut t, P0, "WUBRG");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
            // Declined: nothing is put onto the battlefield.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nick Fury, Agent of S.H.I.E.L.D.");
            old(&mut t, s);
            pay(&mut t, P0, "WUBRG");
            let top = stack(&mut t, P0, &["Ant-Man, Scott Lang", "Grizzly Bears"]);
            choose(&mut t, P0, &[]);
            run(&mut t, P0, s, "power-up", &[]);
            assert!(now_in(&t, top[0], Zone::Library(P0)));
            assert!(t.named_on_battlefield("Ant-Man, Scott Lang").is_empty());
            // "If it's a double-faced card, you may transform it": Neglected Heirloom
            // (whose back face is Ashmouth Blade), transformed or not.
            for yes in [true, false] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Nick Fury, Agent of S.H.I.E.L.D.");
                old(&mut t, s);
                pay(&mut t, P0, "WUBRG");
                let top = stack(&mut t, P0, &["Neglected Heirloom", "Grizzly Bears"]);
                choose(&mut t, P0, &[top[0]]);
                t.answer_yes(P0, yes);
                run(&mut t, P0, s, "power-up", &[]);
                let h = t.g.current(top[0]);
                assert!(t.on_battlefield(h));
                let want = if yes {
                    "Ashmouth Blade"
                } else {
                    "Neglected Heirloom"
                };
                assert_eq!(t.obj_now(h).chars.name.as_str(), want, "transformed: {yes}");
            }
        }),
        ("Invasion Submersible", || {
            // "Exhaust — Waterbend {3}: This Vehicle becomes an artifact creature. Put
            // three +1/+1 counters on it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Invasion Submersible");
            pay(&mut t, P0, "3");
            assert!(!t.obj_now(s).chars.is_creature());
            run(&mut t, P0, s, "exhaust", &[]);
            has_counters(&t, s, &[("+1/+1", 3)]);
            let o = t.obj_now(s);
            assert!(o.chars.is_creature() && o.chars.is(CardType::Artifact));
            assert!(o.chars.has_subtype("Vehicle"));
            assert_eq!(t.pt(s), (3, 3));
            next_turn(&mut t);
            assert!(t.obj_now(s).chars.is_creature(), "no duration");
            p0_next_main(&mut t);
            assert!(refused(&mut t, P0, s, "exhaust", &[]), "only once");
        }),
        ("Huatli, Dinosaur Knight", || {
            // "+2: Put two +1/+1 counters on up to one target Dinosaur you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Huatli, Dinosaur Knight");
            let d = t.battlefield(P0, "Raptor Companion");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Raptor Companion");
            run(&mut t, P0, s, "+2:", &[ob(d)]);
            offers(&t, P0, &[d], &[bear, theirs]);
            has_counters(&t, d, &[("+1/+1", 2)]);
            assert_eq!(t.pt(d), (5, 3));
            assert_eq!(t.counters(s, "loyalty"), 6);
            no_counters(&t, &[bear, theirs]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Huatli, Dinosaur Knight");
            let d = t.battlefield(P0, "Raptor Companion");
            t.answer_targets(P0, &[]);
            run(&mut t, P0, s, "+2:", &[]);
            assert_eq!(t.counters(s, "loyalty"), 6, "up to one: none");
            no_counters(&t, &[d]);
        }),
        ("Drannith Ruins", || {
            // "{2}, {T}: Put two +1/+1 counters on target non-Human creature that entered
            // this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Drannith Ruins");
            pay(&mut t, P0, "2");
            let human_old = t.battlefield(P0, "Raging Goblin"); // entered earlier
            old(&mut t, human_old);
            let new = t.battlefield(P1, "Grizzly Bears");
            let human = t.battlefield(P0, "Benalish Knight");
            run(&mut t, P0, s, "non-human", &[ob(new)]);
            offers(&t, P0, &[new], &[human, human_old]);
            has_counters(&t, new, &[("+1/+1", 2)]);
            no_counters(&t, &[human, human_old]);
        }),
        ("Fungus Elemental", || {
            // "{G}, Sacrifice a Forest: Put a +2/+2 counter on this creature. Activate only
            // if this creature entered this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fungus Elemental");
            pay(&mut t, P0, "G");
            let f = t.battlefield(P0, "Forest");
            let m = t.battlefield(P0, "Mountain");
            let theirs = t.battlefield(P1, "Forest");
            choose(&mut t, P0, &[f]);
            run(&mut t, P0, s, "+2/+2", &[]);
            chose_among(&t, f, &[f], &[m, theirs]);
            assert!(!t.on_battlefield(f) && t.on_battlefield(m));
            has_counters(&t, s, &[("+2/+2", 1)]);
            assert_eq!(t.pt(s), (5, 5));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fungus Elemental");
            old(&mut t, s);
            pay(&mut t, P0, "G");
            let f = t.battlefield(P0, "Forest");
            assert!(
                refused_paying(&mut t, P0, s, "+2/+2", &[], &[f]),
                "entered earlier"
            );
        }),
        ("Barrin's Codex", || {
            // "{4}, {T}, Sacrifice this artifact: Draw X cards, where X is the number of
            // page counters on this artifact."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Barrin's Codex", "page", 3);
            pay(&mut t, P0, "4");
            run(&mut t, P0, s, "draw x", &[]);
            hands(&t, &[3, 0]);
            assert!(!t.on_battlefield(s));
        }),
        ("Grim Repriser", || {
            // "{B}{R}: Return this card from your graveyard to the battlefield with a
            // finality counter on it. Activate only if an opponent has been dealt
            // noncombat damage this turn."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Grim Repriser");
            pay(&mut t, P0, "BRRR");
            assert!(refused(&mut t, P0, s, "finality", &[]), "no damage yet");
            // Combat damage dealt to the opponent isn't noncombat damage.
            let bear = t.battlefield(P0, "Grizzly Bears");
            attacking(&mut t, &[bear]);
            go_to(&mut t, Step::PostcombatMain);
            lives(&t, &[20, 18]);
            assert!(refused(&mut t, P0, s, "finality", &[]), "combat damage");
            let shock = t.hand(P0, "Shock");
            t.cast(P0, shock).target(pl(P0)).go();
            t.resolve_all();
            assert!(refused(&mut t, P0, s, "finality", &[]), "damage to you");
            let shock = t.hand(P0, "Shock");
            t.cast(P0, shock).target(pl(P1)).go();
            t.resolve_all();
            run(&mut t, P0, s, "finality", &[]);
            let r = t.g.current(s);
            assert!(t.on_battlefield(r));
            has_counters(&t, r, &[("finality", 1)]);
        }),
        ("Rough Rhino Cavalry", || {
            // "Exhaust — {8}: Put two +1/+1 counters on this creature. It gains trample
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rough Rhino Cavalry");
            pay(&mut t, P0, "7");
            assert!(refused(&mut t, P0, s, "exhaust", &[]), "{{8}}");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "exhaust", &[]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            assert_eq!(t.pt(s), (7, 7));
            assert!(t.obj_now(s).has_keyword(K::Trample));
            next_turn(&mut t);
            assert!(!t.obj_now(s).has_keyword(K::Trample), "until end of turn");
            p0_next_main(&mut t);
            assert!(refused(&mut t, P0, s, "exhaust", &[]), "only once");
        }),
        ("Darwin, Adaptive Mutant", || {
            // "Remove two +1/+1 counters from Darwin: He gains indestructible until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Darwin, Adaptive Mutant", "+1/+1", 3);
            run(&mut t, P0, s, "indestructible", &[]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert!(t.obj_now(s).has_keyword(K::Indestructible));
            assert!(
                refused(&mut t, P0, s, "indestructible", &[]),
                "one counter left"
            );
            next_turn(&mut t);
            assert!(
                !t.obj_now(s).has_keyword(K::Indestructible),
                "until end of turn"
            );
        }),
        ("O'aka, Traveling Merchant", || {
            // "{T}, Remove a counter from a nonland permanent you control: Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "O'aka, Traveling Merchant");
            let land = with_counters(&mut t, P0, "Forest", "charge", 1);
            let theirs = with_counters(&mut t, P1, "Bonesplitter", "charge", 1);
            assert!(
                refused(&mut t, P0, s, "draw", &[]),
                "no counter on a nonland of yours"
            );
            let ring = with_counters(&mut t, P0, "Bonesplitter", "charge", 2);
            choose(&mut t, P0, &[ring]);
            run(&mut t, P0, s, "draw", &[]);
            chose_among(&t, ring, &[ring], &[land, theirs]);
            has_counters(&t, ring, &[("charge", 1)]);
            has_counters(&t, land, &[("charge", 1)]);
            hands(&t, &[1, 0]);
        }),
        ("Iron-Heart Chimera", || {
            // "Sacrifice this creature: Put a +2/+2 counter on target Chimera creature. It
            // gains vigilance. (This effect lasts indefinitely.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Iron-Heart Chimera");
            let c = t.battlefield(P0, "Tin-Wing Chimera");
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "chimera creature", &[ob(c)]);
            offers(&t, P0, &[c], &[bear]);
            assert!(!t.on_battlefield(s));
            has_counters(&t, c, &[("+2/+2", 1)]);
            assert_eq!(t.pt(c), (4, 4));
            assert!(t.obj_now(c).has_keyword(K::Vigilance));
            next_turn(&mut t);
            assert!(t.obj_now(c).has_keyword(K::Vigilance), "indefinitely");
        }),
        ("Coretapper", || {
            // "Sacrifice this creature: Put two charge counters on target artifact."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Coretapper");
            let ring = t.battlefield(P1, "Bonesplitter");
            let bear = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "two charge", &[ob(ring)]);
            offers(&t, P0, &[ring], &[bear]);
            assert!(!t.on_battlefield(s));
            has_counters(&t, ring, &[("charge", 2)]);
            no_counters(&t, &[bear]);
        }),
        ("Grasping Dunes", || {
            // "{1}, {T}, Sacrifice this land: Put a -1/-1 counter on target creature.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grasping Dunes");
            pay(&mut t, P0, "1");
            let g = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Bonesplitter");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "-1/-1", &[ob(g)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "-1/-1", &[ob(g)]);
            offers(&t, P0, &[g], &[ring]);
            has_counters(&t, g, &[("-1/-1", 1)]);
            assert_eq!(t.pt(g), (2, 2));
            assert!(!t.on_battlefield(s));
        }),
        ("Tekuthal, Inquiry Dominus", || {
            // "{1}{U/P}{U/P}, Remove three counters from among other artifacts, creatures,
            // and planeswalkers you control: Put an indestructible counter on Tekuthal."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Tekuthal, Inquiry Dominus", "+1/+1", 3);
            pay(&mut t, P0, "1UU");
            let land = with_counters(&mut t, P0, "Forest", "charge", 3);
            let theirs = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 3);
            let bear = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            let ring = with_counters(&mut t, P0, "Bonesplitter", "charge", 1);
            assert!(
                refused(&mut t, P0, s, "indestructible", &[]),
                "two counters among them"
            );
            let pw = t.battlefield(P0, "Oko, the Trickster");
            choose(&mut t, P0, &[bear]);
            choose(&mut t, P0, &[ring]);
            choose(&mut t, P0, &[pw]);
            run(&mut t, P0, s, "indestructible", &[]);
            chose_among(&t, pw, &[pw], &[s, land, theirs]);
            no_counters(&t, &[bear, ring]);
            assert_eq!(t.counters(pw, "loyalty"), 3);
            has_counters(&t, s, &[("+1/+1", 3), ("indestructible", 1)]);
            has_counters(&t, land, &[("charge", 3)]);
            has_counters(&t, theirs, &[("+1/+1", 3)]);
        }),
        ("Herald of the Sun", || {
            // "{3}{W}: Put a +1/+1 counter on another target creature with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Herald of the Sun");
            pay(&mut t, P0, "3W");
            let f = t.battlefield(P1, "Roc of Kher Ridges");
            let ground = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "with flying", &[ob(f)]);
            offers(&t, P0, &[f], &[s, ground]);
            has_counters(&t, f, &[("+1/+1", 1)]);
            no_counters(&t, &[s, ground]);
        }),
        ("Foggy Swamp Vinebender", || {
            // "Waterbend {5}: Put a +1/+1 counter on this creature. Activate only during
            // your turn."
            ruling!("Foggy Swamp Vinebender", "even one you haven't controlled continuously since the beginning of your most recent turn");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Foggy Swamp Vinebender");
            pay(&mut t, P0, "5");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "waterbend", &[]),
                "only during your turn"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "waterbend", &[]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (5, 4));
            // Waterbend: an untapped artifact or creature pays {1}, even one that just came
            // under your control.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Foggy Swamp Vinebender");
            let lands = pay(&mut t, P0, "3");
            let sick = t.battlefield_sick(P0, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[sick, art]);
            run(&mut t, P0, s, "waterbend", &[]);
            assert!(is_tapped(&t, sick) && is_tapped(&t, art) && all_tapped(&t, &lands));
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2c_counters_on_groups_and_targets() {
    cr!("602.2", "122.1", "118.3");
    let rows: &[Row] = &[
        ("Durable Handicraft", || {
            // "{5}{G}, Sacrifice this enchantment: Put a +1/+1 counter on each creature you
            // control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Durable Handicraft");
            pay(&mut t, P0, "5G");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "each creature you control", &[]);
            assert!(!t.on_battlefield(s));
            has_counters(&t, a, &[("+1/+1", 1)]);
            has_counters(&t, b, &[("+1/+1", 1)]);
            no_counters(&t, &[art, theirs]);
        }),
        ("Tempered Veteran", || {
            // "{W}, {T}: Put a +1/+1 counter on target creature with a +1/+1 counter on
            // it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tempered Veteran");
            pay(&mut t, P0, "W");
            let c = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            let none = t.battlefield(P0, "Hill Giant");
            let minus = with_counters(&mut t, P0, "Craw Wurm", "-1/-1", 1);
            run(&mut t, P0, s, "with a +1/+1 counter", &[ob(c)]);
            offers(&t, P0, &[c], &[none, minus, s]);
            has_counters(&t, c, &[("+1/+1", 2)]);
            assert!(is_tapped(&t, s));
        }),
        ("Evolution Vat", || {
            // "{3}, {T}: Tap target creature and put a +1/+1 counter on it. Until end of
            // turn, that creature gains "{2}{G}{U}: Double the number of +1/+1 counters on
            // this creature.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Evolution Vat");
            pay(&mut t, P0, "3");
            let c = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            let art = t.battlefield(P1, "Bonesplitter");
            run(&mut t, P0, s, "tap target creature", &[ob(c)]);
            offers(&t, P0, &[c], &[art]);
            assert!(is_tapped(&t, c));
            has_counters(&t, c, &[("+1/+1", 2)]);
            pay(&mut t, P0, "2GU");
            run(&mut t, P0, c, "double the number", &[]);
            has_counters(&t, c, &[("+1/+1", 4)]);
            assert_eq!(t.pt(c), (6, 6));
            next_turn(&mut t);
            let grants = t
                .obj_now(c)
                .chars
                .abilities
                .iter()
                .filter(|a| a.text.to_lowercase().contains("double the number"))
                .count();
            assert_eq!(grants, 0, "until end of turn");
        }),
        ("Thopter Squadron", || {
            // "{1}, Sacrifice another Thopter: Put a +1/+1 counter on this creature.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Thopter Squadron", "+1/+1", 3);
            pay(&mut t, P0, "1");
            let other = t.battlefield(P0, "Memnite");
            let theirs = t.battlefield(P1, "Ornithopter");
            assert!(
                refused(&mut t, P0, s, "another thopter", &[]),
                "no other Thopter"
            );
            let th = t.battlefield(P0, "Ornithopter");
            p1_turn(&mut t);
            assert!(refused_paying(&mut t, P0, s, "another thopter", &[], &[th]));
            p0_main(&mut t);
            choose(&mut t, P0, &[th]);
            run(&mut t, P0, s, "another thopter", &[]);
            chose_among(&t, th, &[th], &[s, other, theirs]);
            assert!(!t.on_battlefield(th));
            has_counters(&t, s, &[("+1/+1", 4)]);
        }),
        ("Evereth, Viceroy of Plunder", || {
            // "Sacrifice another creature or artifact: Put a +1/+1 counter on Evereth. If
            // the sacrificed permanent was a Treasure, Evereth gains lifelink until end of
            // turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Evereth, Viceroy of Plunder");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P0, "Forest");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            let tr = predef(&mut t, P0, "Treasure");
            p1_turn(&mut t);
            assert!(
                refused_paying(&mut t, P0, s, "treasure", &[], &[bear]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[bear]);
            run(&mut t, P0, s, "treasure", &[]);
            chose_among(&t, bear, &[bear, art, tr], &[s, land, theirs]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert!(
                !t.obj_now(s).has_keyword(K::Lifelink),
                "a creature: no lifelink"
            );
            choose(&mut t, P0, &[art]);
            run(&mut t, P0, s, "treasure", &[]);
            assert!(
                !t.obj_now(s).has_keyword(K::Lifelink),
                "a non-Treasure artifact"
            );
            choose(&mut t, P0, &[tr]);
            run(&mut t, P0, s, "treasure", &[]);
            has_counters(&t, s, &[("+1/+1", 3)]);
            assert!(t.obj_now(s).has_keyword(K::Lifelink), "a Treasure");
            next_turn(&mut t);
            assert!(!t.obj_now(s).has_keyword(K::Lifelink), "until end of turn");
        }),
        ("Perilous Snare", || {
            // "Max speed — {T}: Put a +1/+1 counter on target creature or Vehicle you
            // control. Activate only as a sorcery."
            ruling!(
                "Perilous Snare",
                "means “As long as you have max speed, this object has [ability].”"
            );
            ruling!(
                "Perilous Snare",
                "A player “has max speed” if their speed is 4."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Perilous Snare");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let v = t.battlefield(P0, "Smuggler's Copter");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.g.players[0].speed = Some(3);
            t.g.players[1].speed = Some(4);
            t.g.recompute();
            assert!(
                super::structure_activated_2::lacks(&mut t, s, "creature or vehicle"),
                "speed 3"
            );
            t.g.players[0].speed = Some(4);
            t.g.recompute();
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "creature or vehicle", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "creature or vehicle", &[ob(v)]);
            offers(&t, P0, &[bear, v], &[art, theirs]);
            has_counters(&t, v, &[("+1/+1", 1)]);
            p0_next_main(&mut t);
            run(&mut t, P0, s, "creature or vehicle", &[ob(bear)]);
            has_counters(&t, bear, &[("+1/+1", 1)]);
            no_counters(&t, &[art, theirs]);
        }),
        ("Vedalken Anatomist", || {
            // "{2}{U}, {T}: Put a -1/-1 counter on target creature. You may tap or untap
            // that creature."
            // (tapped before, may: yes, tap (0) or untap (1), tapped after)
            for (start, yes, which, end) in [
                (false, true, 0, true),
                (true, true, 1, false),
                (true, false, 1, true),
                (false, false, 0, false),
            ] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Vedalken Anatomist");
                pay(&mut t, P0, "2U");
                let g = t.battlefield(P1, "Hill Giant");
                let art = t.battlefield(P1, "Bonesplitter");
                if start {
                    t.g.tap(g);
                }
                t.answer_yes(P0, yes);
                option(&mut t, P0, which);
                run(&mut t, P0, s, "-1/-1", &[ob(g)]);
                offers(&t, P0, &[g], &[art]);
                has_counters(&t, g, &[("-1/-1", 1)]);
                assert_eq!(t.pt(g), (2, 2));
                assert_eq!(is_tapped(&t, g), end, "tapped {start}, chose {yes} {which}");
            }
        }),
        ("Hovel Hurler", || {
            // "{R/W}{R/W}, Remove a counter from this creature: Another target creature you
            // control gets +1/+0 and gains flying until end of turn. Activate only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hovel Hurler");
            pay(&mut t, P0, "RR");
            let c = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "another target", &[ob(c)]),
                "no counter"
            );
            add_counters(&mut t, s, "-1/-1", 2);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "another target", &[ob(c)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            pump_target(
                &mut t,
                P0,
                s,
                "another target",
                c,
                &[s, theirs],
                (1, 0),
                &[K::Flying],
            );
            has_counters(&t, s, &[("-1/-1", 1)]);
        }),
        ("Trigon of Mending", || {
            // "{2}, {T}, Remove a charge counter from this artifact: Target player gains 3
            // life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Trigon of Mending");
            pay(&mut t, P0, "2");
            assert!(
                refused(&mut t, P0, s, "gains 3 life", &[pl(P1)]),
                "no charge counter"
            );
            add_counters(&mut t, s, "charge", 3);
            run(&mut t, P0, s, "gains 3 life", &[pl(P1)]);
            offers_pl(&t, P0, &[P0, P1], &[]);
            lives(&t, &[20, 23]);
            has_counters(&t, s, &[("charge", 2)]);
        }),
        ("Shriekhorn", || {
            // "{T}, Remove a charge counter from this artifact: Target player mills two
            // cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shriekhorn");
            assert!(
                refused(&mut t, P0, s, "mills two", &[pl(P1)]),
                "no charge counter"
            );
            add_counters(&mut t, s, "charge", 3);
            run(&mut t, P0, s, "mills two", &[pl(P1)]);
            offers_pl(&t, P0, &[P0, P1], &[]);
            yards(&t, &[0, 2]);
            libs(&t, &[30, 28]);
            has_counters(&t, s, &[("charge", 2)]);
        }),
        ("Bretagard Stronghold", || {
            // "{G}{W}{W}, {T}, Sacrifice this land: Put a +1/+1 counter on each of up to
            // two target creatures you control. They gain vigilance and lifelink until end
            // of turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bretagard Stronghold");
            pay(&mut t, P0, "GWW");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "up to two", &[ob(a)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            t.answer_targets(P0, &[ob(a), ob(b)]);
            run(&mut t, P0, s, "up to two", &[]);
            offers(&t, P0, &[a, b, c], &[theirs]);
            for x in [a, b] {
                has_counters(&t, x, &[("+1/+1", 1)]);
                assert!(has_all(&t, x, &[K::Vigilance, K::Lifelink]));
            }
            no_counters(&t, &[c, theirs]);
            assert!(has_none(&t, c, &[K::Vigilance, K::Lifelink]));
            assert!(!t.on_battlefield(s));
            let asks = target_asks(&t, P0);
            assert_eq!((asks[0].1, asks[0].2), (0, 2), "up to two");
            next_turn(&mut t);
            assert!(
                has_none(&t, a, &[K::Vigilance, K::Lifelink]),
                "until end of turn"
            );
            // One target is enough.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bretagard Stronghold");
            pay(&mut t, P0, "GWW");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            t.answer_targets(P0, &[ob(a)]);
            run(&mut t, P0, s, "up to two", &[]);
            has_counters(&t, a, &[("+1/+1", 1)]);
            assert!(has_all(&t, a, &[K::Vigilance, K::Lifelink]));
            no_counters(&t, &[b]);
            assert!(has_none(&t, b, &[K::Vigilance, K::Lifelink]));
        }),
        ("Edgar, Moonlit Sovereign", || {
            // "{4}{G}: Put a +1/+1 counter on each creature you control with a +1/+1
            // counter on it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Edgar, Moonlit Sovereign");
            pay(&mut t, P0, "4G");
            let c = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            let minus = with_counters(&mut t, P0, "Craw Wurm", "-1/-1", 1);
            let theirs = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            run(&mut t, P0, s, "with a +1/+1 counter", &[]);
            has_counters(&t, c, &[("+1/+1", 2)]);
            has_counters(&t, minus, &[("-1/-1", 1)]);
            has_counters(&t, theirs, &[("+1/+1", 1)]);
            no_counters(&t, &[s]);
        }),
        ("Skeleton Ship", || {
            // "{T}: Put a -1/-1 counter on target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skeleton Ship");
            t.battlefield(P0, "Island");
            let g = t.battlefield(P1, "Hill Giant");
            let art = t.battlefield(P1, "Bonesplitter");
            run(&mut t, P0, s, "-1/-1", &[ob(g)]);
            offers(&t, P0, &[g], &[art]);
            has_counters(&t, g, &[("-1/-1", 1)]);
            assert_eq!(t.pt(g), (2, 2));
            assert!(is_tapped(&t, s));
        }),
        ("Vindictive Flamestoker", || {
            // "{6}{R}, Sacrifice this creature: Discard your hand, then draw four cards.
            // This ability costs {1} less to activate for each oil counter on this
            // creature."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Vindictive Flamestoker", "oil", 3);
            with_counters(&mut t, P0, "Grizzly Bears", "oil", 2);
            pay(&mut t, P0, "2R");
            let hand = in_hand(&mut t, P0, &["Shock", "Opt"]);
            assert!(
                refused(&mut t, P0, s, "discard your hand", &[]),
                "{{3}}{{R}}"
            );
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "discard your hand", &[]);
            assert_eq!(untapped_lands(&t, P0), 0);
            all_in(&t, &hand, Zone::Graveyard(P0));
            hands(&t, &[4, 0]);
        }),
        ("Myojin of Seeing Winds", || {
            // "Remove a divinity counter from Myojin of Seeing Winds: Draw a card for each
            // permanent you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myojin of Seeing Winds");
            t.lands(P0, "Island", 2);
            t.lands(P1, "Island", 5);
            assert!(
                refused(&mut t, P0, s, "for each permanent", &[]),
                "no divinity counter"
            );
            add_counters(&mut t, s, "divinity", 1);
            run(&mut t, P0, s, "for each permanent", &[]);
            hands(&t, &[3, 0]);
            no_counters(&t, &[s]);
            assert!(!t.obj_now(s).has_keyword(K::Indestructible));
        }),
        ("Gnarled Effigy", || {
            // "{4}, {T}: Put a -1/-1 counter on target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gnarled Effigy");
            pay(&mut t, P0, "4");
            let g = t.battlefield(P1, "Hill Giant");
            let art = t.battlefield(P1, "Bonesplitter");
            run(&mut t, P0, s, "-1/-1", &[ob(g)]);
            offers(&t, P0, &[g], &[art]);
            has_counters(&t, g, &[("-1/-1", 1)]);
            assert!(is_tapped(&t, s));
        }),
        ("Mire Shade", || {
            // "{B}, Sacrifice a Swamp: Put a +1/+1 counter on this creature. Activate only
            // as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mire Shade");
            pay(&mut t, P0, "B");
            let f = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Swamp");
            let sw = t.battlefield(P0, "Swamp");
            p1_turn(&mut t);
            assert!(
                refused_paying(&mut t, P0, s, "+1/+1", &[], &[sw]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[sw]);
            run(&mut t, P0, s, "+1/+1", &[]);
            assert!(!choice_offering(&t, sw)
                .iter()
                .any(|e| *e == ob(f) || *e == ob(theirs)));
            assert!(!t.on_battlefield(sw) && t.on_battlefield(f));
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (2, 2));
        }),
        ("Time Bomb", || {
            // "{1}, {T}, Sacrifice this artifact: This artifact deals damage equal to the
            // number of time counters on it to each creature and each player."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Time Bomb", "time", 2);
            pay(&mut t, P0, "1");
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "each creature and each player", &[]);
            lives(&t, &[18, 18]);
            assert_eq!(marked(&t, g), 2);
            assert!(!t.on_battlefield(b), "2 damage to a 2/2");
        }),
        ("Font of Progress", || {
            // "{3}, {T}: Target player mills X cards, where X is the number of oil counters
            // on this artifact."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Font of Progress", "oil", 2);
            pay(&mut t, P0, "3");
            run(&mut t, P0, s, "mills x", &[pl(P1)]);
            offers_pl(&t, P0, &[P0, P1], &[]);
            yards(&t, &[0, 2]);
            has_counters(&t, s, &[("oil", 2)]);
        }),
        ("Immortus, Master of Eternity", || {
            // "Power-up — {5}{U}{U}: Each player shuffles their hand and graveyard into
            // their library, then draws seven cards. Put a +1/+1 counter on Immortus."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Immortus, Master of Eternity");
            old(&mut t, s);
            pay(&mut t, P0, "5UU");
            in_hand(&mut t, P0, &["Shock"]);
            t.graveyard(P0, "Opt");
            in_hand(&mut t, P1, &["Shock", "Opt"]);
            t.graveyard(P1, "Opt");
            run(&mut t, P0, s, "power-up", &[]);
            hands(&t, &[7, 7]);
            yards(&t, &[0, 0]);
            libs(&t, &[25, 26]);
            assert!(shuffled(&t, P0) && shuffled(&t, P1));
            has_counters(&t, s, &[("+1/+1", 1)]);
            pay(&mut t, P0, "5UU");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2c_counters_on_targets_2() {
    cr!("602.2", "122.1", "118.3");
    let rows: &[Row] = &[
        ("Cunning Bandit // Azamuki, Treachery Incarnate", || {
            // Azamuki: "Remove a ki counter from Azamuki: Gain control of target creature
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cunning Bandit");
            assert!(mtg_engine::flip::flip(&mut t.g, s));
            t.g.recompute();
            assert_eq!(
                t.obj_now(s).chars.name.as_str(),
                "Azamuki, Treachery Incarnate"
            );
            let c = t.battlefield(P1, "Grizzly Bears");
            let art = t.battlefield(P1, "Bonesplitter");
            assert!(
                refused(&mut t, P0, s, "gain control", &[ob(c)]),
                "no ki counter"
            );
            add_counters(&mut t, s, "ki", 2);
            run(&mut t, P0, s, "gain control", &[ob(c)]);
            offers(&t, P0, &[c], &[art]);
            assert_eq!(t.obj_now(c).controller, P0);
            has_counters(&t, s, &[("ki", 1)]);
            next_turn(&mut t);
            assert_eq!(t.obj_now(c).controller, P1, "until end of turn");
        }),
        ("Dwarven Weaponsmith", || {
            // "{T}, Sacrifice an artifact: Put a +1/+1 counter on target creature. Activate
            // only during your upkeep."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dwarven Weaponsmith");
            let art = t.battlefield(P0, "Bonesplitter");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            assert!(
                refused_paying(&mut t, P0, s, "+1/+1", &[ob(theirs)], &[art]),
                "main phase"
            );
            t.set_step(P1, Step::Upkeep);
            assert!(
                refused_paying(&mut t, P0, s, "+1/+1", &[ob(theirs)], &[art]),
                "their upkeep"
            );
            t.set_step(P0, Step::Upkeep);
            let their_art = t.battlefield(P1, "Bonesplitter");
            choose(&mut t, P0, &[art]);
            run(&mut t, P0, s, "+1/+1", &[ob(theirs)]);
            chose_among(&t, art, &[art], &[bear, s]);
            offers(&t, P0, &[theirs, bear, s], &[their_art, art]);
            has_counters(&t, theirs, &[("+1/+1", 1)]);
            assert!(!t.on_battlefield(art));
            no_counters(&t, &[bear]);
        }),
        ("Fevered Convulsions", || {
            // "{2}{B}{B}: Put a -1/-1 counter on target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fevered Convulsions");
            pay(&mut t, P0, "2BB");
            let g = t.battlefield(P1, "Hill Giant");
            let art = t.battlefield(P1, "Bonesplitter");
            run(&mut t, P0, s, "-1/-1", &[ob(g)]);
            offers(&t, P0, &[g], &[art]);
            has_counters(&t, g, &[("-1/-1", 1)]);
            assert_eq!(t.pt(g), (2, 2));
        }),
        ("Cryptex", || {
            // "Sacrifice this artifact: Surveil 3, then draw three cards. Activate only if
            // this artifact has five or more unlock counters on it."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Cryptex", "unlock", 4);
            assert!(
                refused(&mut t, P0, s, "surveil 3", &[]),
                "four unlock counters"
            );
            add_counters(&mut t, s, "unlock", 1);
            run(&mut t, P0, s, "surveil 3", &[]);
            assert_eq!(surveils(&t), vec![3]);
            hands(&t, &[3, 0]);
            assert!(!t.on_battlefield(s));
        }),
        ("The Scorpion God", || {
            // "{1}{B}{R}: Put a -1/-1 counter on another target creature." (and "Whenever a
            // creature with a -1/-1 counter on it dies, draw a card.")
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Scorpion God");
            pay(&mut t, P0, "1BR1BR");
            let g = t.battlefield(P1, "Hill Giant");
            let gob = t.battlefield(P1, "Raging Goblin");
            run(&mut t, P0, s, "another target", &[ob(g)]);
            offers(&t, P0, &[g, gob], &[s]);
            has_counters(&t, g, &[("-1/-1", 1)]);
            assert_eq!(t.pt(g), (2, 2));
            no_counters(&t, &[s]);
            run(&mut t, P0, s, "another target", &[ob(gob)]);
            assert!(!t.on_battlefield(gob), "a 1/1 with a -1/-1 counter dies");
            hands(&t, &[1, 0]);
        }),
        ("Flitterwing Nuisance", || {
            // "{2}{U}, Remove a counter from this creature: Whenever a creature you control
            // deals combat damage to a player or planeswalker this turn, draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Flitterwing Nuisance");
            pay(&mut t, P0, "2U");
            let bear = t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "combat damage", &[]), "no counter");
            add_counters(&mut t, s, "-1/-1", 1);
            run(&mut t, P0, s, "combat damage", &[]);
            no_counters(&t, &[s]);
            hands(&t, &[0, 0]);
            attacking(&mut t, &[bear]);
            go_to(&mut t, Step::EndOfCombat);
            t.resolve_all();
            lives(&t, &[20, 18]);
            hands(&t, &[1, 0]);
            // This turn only.
            p0_next_main(&mut t);
            let h = t.hand_size(P0);
            attacking(&mut t, &[bear]);
            go_to(&mut t, Step::EndOfCombat);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), h, "this turn only");
        }),
        ("Armor Thrull", || {
            // "{T}, Sacrifice this creature: Put a +1/+2 counter on target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Armor Thrull");
            let c = t.battlefield(P0, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            run(&mut t, P0, s, "+1/+2", &[ob(c)]);
            offers(&t, P0, &[c], &[art]);
            assert!(!t.on_battlefield(s));
            has_counters(&t, c, &[("+1/+2", 1)]);
            assert_eq!(t.pt(c), (3, 4));
        }),
        ("Rebellious Captives", || {
            // "Exhaust — {6}: Put two +1/+1 counters on this creature, then earthbend 2.
            // (Target land you control becomes a 0/0 creature with haste that's still a
            // land. Put two +1/+1 counters on it. ...)"
            ruling!(
                "Rebellious Captives",
                "Earthbend doesn't give the land you control a color."
            );
            ruling!(
                "Rebellious Captives",
                "a Forest that's turned into a creature this way can still be tapped for {G}"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rebellious Captives");
            pay(&mut t, P0, "6");
            let f = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Forest");
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "exhaust", &[ob(f)]);
            offers(&t, P0, &[f], &[theirs, bear]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            has_counters(&t, f, &[("+1/+1", 2)]);
            let o = t.obj_now(f);
            assert!(
                o.chars.is_creature()
                    && o.chars.is(CardType::Land)
                    && o.chars.has_subtype("Forest")
            );
            assert!(o.has_keyword(K::Haste));
            assert!(o.chars.colors.iter().next().is_none(), "colorless");
            assert_eq!(t.pt(f), (2, 2));
            act(&mut t, P0, f, "add {g}", &[]).expect("still taps for {G}");
            assert_eq!(pool_str(&t, P0), "G");
            t.g.player_mut(P0).mana_pool.empty();
            pay(&mut t, P0, "6");
            assert!(refused(&mut t, P0, s, "exhaust", &[ob(f)]), "only once");
        }),
        ("Gamma Grotesque", || {
            // "Power-up — {4}{G}{G}: Put three +1/+1 counters on this creature. Then draw
            // a card for each creature you control with a counter on it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gamma Grotesque");
            old(&mut t, s);
            pay(&mut t, P0, "4GG");
            with_counters(&mut t, P0, "Grizzly Bears", "-1/-1", 1);
            t.battlefield(P0, "Hill Giant");
            with_counters(&mut t, P0, "Bonesplitter", "charge", 1);
            with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            run(&mut t, P0, s, "power-up", &[]);
            has_counters(&t, s, &[("+1/+1", 3)]);
            hands(&t, &[2, 0]);
            pay(&mut t, P0, "4GG");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
        }),
        ("Treetop Snarespinner", || {
            // "{2}{G}: Put a +1/+1 counter on target creature you control. Activate only as
            // a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Treetop Snarespinner");
            pay(&mut t, P0, "2G");
            let c = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[ob(c)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "+1/+1", &[ob(c)]);
            offers(&t, P0, &[c, s], &[theirs]);
            has_counters(&t, c, &[("+1/+1", 1)]);
            no_counters(&t, &[theirs, s]);
        }),
        ("Jukai Preserver", || {
            // "Channel — {2}{G}, Discard this card: Put a +1/+1 counter on each of up to
            // two target creatures you control."
            ruling!(
                "Jukai Preserver",
                "Discarding the card is part of the cost to activate a channel ability."
            );
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Jukai Preserver");
            pay(&mut t, P0, "2G");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "up to two", &[]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "discarded as a cost");
            t.resolve_all();
            offers(&t, P0, &[a, b, c], &[theirs]);
            let asks = target_asks(&t, P0);
            assert_eq!((asks[0].1, asks[0].2), (0, 2), "up to two");
            has_counters(&t, a, &[("+1/+1", 1)]);
            has_counters(&t, b, &[("+1/+1", 1)]);
            no_counters(&t, &[c, theirs]);
            // One target is enough.
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Jukai Preserver");
            pay(&mut t, P0, "2G");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            t.answer_targets(P0, &[ob(a)]);
            run(&mut t, P0, s, "up to two", &[]);
            has_counters(&t, a, &[("+1/+1", 1)]);
            no_counters(&t, &[b]);
        }),
        ("Farid, Enterprising Salvager", || {
            // "{1}{R}, Sacrifice an artifact: Choose one — • Put a +1/+1 counter on Farid.
            // It gains menace until end of turn. • Goad target creature. • Discard a card,
            // then draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Farid, Enterprising Salvager");
            pay(&mut t, P0, "1R1R1R");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            assert!(refused(&mut t, P0, s, "choose one", &[]), "no artifact");
            let arts: Vec<ObjectId> = (0..3).map(|_| t.battlefield(P0, "Bonesplitter")).collect();
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
            choose(&mut t, P0, &[arts[0]]);
            run(&mut t, P0, s, "choose one", &[]);
            chose_among(&t, arts[0], &arts, &[bear, s]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert!(t.obj_now(s).has_keyword(K::Menace));
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            choose(&mut t, P0, &[arts[1]]);
            run(&mut t, P0, s, "choose one", &[ob(theirs)]);
            offers(&t, P0, &[theirs, bear, s], &[arts[2]]);
            assert_eq!(t.obj_now(theirs).goaded_by, vec![P0]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            let c = t.hand(P0, "Shock");
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![2]));
            choose(&mut t, P0, &[arts[2]]);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "choose one", &[]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            hands(&t, &[1, 0]);
            next_turn(&mut t);
            assert!(!t.obj_now(s).has_keyword(K::Menace), "until end of turn");
        }),
        ("Kilnmouth Dragon", || {
            // "{T}: This creature deals damage equal to the number of +1/+1 counters on it
            // to any target."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Kilnmouth Dragon", "+1/+1", 3);
            add_counters(&mut t, s, "charge", 2);
            run(&mut t, P0, s, "damage equal", &[pl(P1)]);
            lives(&t, &[20, 17]);
            assert!(is_tapped(&t, s));
        }),
        ("Ninja of the Hand", || {
            // "Power-up — {4}{B}: Each opponent discards a card. Put a +1/+1 counter on
            // this creature."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Ninja of the Hand");
            old(&mut t, s);
            pay(&mut t, P0, "4B");
            for p in [P0, P1, PlayerId(2)] {
                in_hand(&mut t, p, &["Shock", "Opt"]);
            }
            run(&mut t, P0, s, "power-up", &[]);
            hands(&t, &[2, 1, 1]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            pay(&mut t, P0, "4B");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
        }),
        ("Goblin Bomb", || {
            // "Remove five fuse counters from this enchantment and sacrifice it: It deals
            // 20 damage to target player or planeswalker."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Goblin Bomb", "fuse", 4);
            let c = t.battlefield(P1, "Grizzly Bears");
            let pw = t.battlefield(P1, "Oko, the Trickster");
            assert!(
                refused(&mut t, P0, s, "20 damage", &[pl(P1)]),
                "four fuse counters"
            );
            add_counters(&mut t, s, "fuse", 1);
            run(&mut t, P0, s, "20 damage", &[pl(P1)]);
            let offered = offered(&t, P0);
            assert!(offered.contains(&pl(P1)) && offered.contains(&ob(pw)));
            assert!(!offered.contains(&ob(c)), "not a creature");
            assert!(!t.on_battlefield(s));
            assert_eq!(t.life(P1), 0);
        }),
        ("Sphinx of Magosi", || {
            // "{2}{U}: Draw a card, then put a +1/+1 counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sphinx of Magosi");
            pay(&mut t, P0, "2U");
            run(&mut t, P0, s, "draw a card", &[]);
            hands(&t, &[1, 0]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (7, 7));
        }),
        ("Myojin of Night's Reach", || {
            // "Remove a divinity counter from Myojin of Night's Reach: Each opponent
            // discards their hand."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Myojin of Night's Reach");
            for p in [P0, P1, PlayerId(2)] {
                in_hand(&mut t, p, &["Shock", "Opt"]);
            }
            assert!(
                refused(&mut t, P0, s, "discards their hand", &[]),
                "no divinity counter"
            );
            add_counters(&mut t, s, "divinity", 1);
            run(&mut t, P0, s, "discards their hand", &[]);
            hands(&t, &[2, 0, 0]);
            yards(&t, &[0, 2, 2]);
            no_counters(&t, &[s]);
        }),
        ("Starport Security", || {
            // "{3}{W}, {T}: Tap another target creature. This ability costs {2} less to
            // activate if you control a creature with a +1/+1 counter on it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Starport Security");
            pay(&mut t, P0, "1W");
            let c = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            with_counters(&mut t, P0, "Bonesplitter", "+1/+1", 1);
            assert!(
                refused(&mut t, P0, s, "tap another", &[ob(c)]),
                "{{3}}{{W}}"
            );
            with_counters(&mut t, P0, "Hill Giant", "+1/+1", 1);
            run(&mut t, P0, s, "tap another", &[ob(c)]);
            offers(&t, P0, &[c], &[s]);
            assert!(is_tapped(&t, c));
            assert_eq!(untapped_lands(&t, P0), 0);
        }),
        ("Ent-Draught Basin", || {
            // "{X}, {T}: Put a +1/+1 counter on target creature with power X. Activate only
            // as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ent-Draught Basin");
            pay(&mut t, P0, "2");
            let c = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            p1_turn(&mut t);
            x_is(&mut t, P0, 2);
            assert!(
                refused(&mut t, P0, s, "power x", &[ob(c)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            x_is(&mut t, P0, 2);
            run(&mut t, P0, s, "power x", &[ob(c)]);
            offers(&t, P0, &[c], &[g]);
            has_counters(&t, c, &[("+1/+1", 1)]);
            assert_eq!(untapped_lands(&t, P0), 0, "X = 2 paid");
        }),
    ];
    run_rows(rows);
}
