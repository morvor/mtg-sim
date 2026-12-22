//! verified-gap-2 (chunk C): more activated abilities that put, remove, double or use
//! counters. Each row checks the exact counters on the exact object (and none on the
//! decoys) and a decoy for each target restriction, cost filter and activation
//! restriction.

use super::vg2c_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Exiles `id` and returns it to the battlefield under `p`'s control: a new object (CR
/// 400.7); returns it.
fn blink(t: &mut TestGame, p: PlayerId, id: ObjectId) -> ObjectId {
    use mtg_engine::events::MoveCause;
    let cur = t.g.current(id);
    t.g.move_object(cur, Zone::Exile, MoveCause::Effect, None);
    let ex = t.g.current(cur);
    t.g.move_object(ex, Zone::Battlefield, MoveCause::Effect, Some(p));
    t.g.recompute();
    let new = t.g.current(ex);
    t.g.objects[new.0 as usize].summoning_sick = false;
    new
}

#[test]
fn vg2c_counters_4() {
    cr!("602.2", "122.1", "118.3");
    let rows: &[Row] = &[
        ("Solphim, Mayhem Dominus", || {
            // "{1}{R/P}{R/P}, Discard two cards: Put an indestructible counter on
            // Solphim."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Solphim, Mayhem Dominus");
            pay(&mut t, P0, "1RR");
            t.hand(P0, "Shock");
            assert!(refused(&mut t, P0, s, "indestructible", &[]), "one card");
            t.hand(P0, "Opt");
            run(&mut t, P0, s, "indestructible", &[]);
            hands(&t, &[0, 0]);
            yards(&t, &[2, 0]);
            has_counters(&t, s, &[("indestructible", 1)]);
            assert!(t.obj_now(s).has_keyword(K::Indestructible));
        }),
        ("Threefold Thunderhulk", || {
            // "{2}, Sacrifice another artifact: Put a +1/+1 counter on this creature."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Threefold Thunderhulk", "+1/+1", 3);
            pay(&mut t, P0, "2");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Bonesplitter");
            assert!(
                refused(&mut t, P0, s, "another artifact", &[]),
                "no other artifact"
            );
            let art = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[art]);
            run(&mut t, P0, s, "another artifact", &[]);
            chose_among(&t, art, &[art], &[s, bear, theirs]);
            has_counters(&t, s, &[("+1/+1", 4)]);
        }),
        ("Kumena, Tyrant of Orazca", || {
            // "Tap five untapped Merfolk you control: Put a +1/+1 counter on each Merfolk
            // you control."
            ruling!(
                "Kumena, Tyrant of Orazca",
                "For Kumena's second and third abilities, this includes Kumena itself."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kumena, Tyrant of Orazca");
            let mut mer: Vec<ObjectId> = (0..3)
                .map(|_| t.battlefield(P0, "Coral Commando"))
                .collect();
            let tapped = t.battlefield(P0, "Maritime Guard");
            t.g.tap(tapped);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Coral Commando");
            assert!(
                refused(&mut t, P0, s, "five untapped", &[]),
                "four untapped Merfolk"
            );
            mer.push(t.battlefield_sick(P0, "Vodalian Soldiers"));
            let mut five = mer.clone();
            five.push(s);
            choose(&mut t, P0, &five);
            run(&mut t, P0, s, "five untapped", &[]);
            chose_among(&t, s, &five, &[tapped, bear, theirs]);
            assert!(all_tapped(&t, &five));
            for m in five.iter().chain([&tapped]) {
                has_counters(&t, *m, &[("+1/+1", 1)]);
            }
            no_counters(&t, &[bear, theirs]);
        }),
        ("Furnace Strider", || {
            // "Remove an oil counter from this creature: Target creature you control gains
            // haste until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Furnace Strider");
            let c = t.battlefield_sick(P0, "Grizzly Bears");
            let theirs = t.battlefield_sick(P1, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "haste", &[ob(c)]), "no oil counter");
            add_counters(&mut t, s, "oil", 2);
            pump_target(&mut t, P0, s, "haste", c, &[theirs], (0, 0), &[K::Haste]);
            has_counters(&t, s, &[("oil", 1)]);
        }),
        ("Rhys, the Evermore", || {
            // "{W}, {T}: Remove any number of counters from target creature you control.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rhys, the Evermore");
            pay(&mut t, P0, "W");
            let c = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 3);
            let theirs = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 3);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "any number of counters", &[ob(c)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            t.answer(P0, DecisionKind::Number, Answer::Number(2));
            run(&mut t, P0, s, "any number of counters", &[ob(c)]);
            offers(&t, P0, &[c], &[theirs]);
            let bounds = t.asked().into_iter().find_map(|(_, d)| match d {
                Decision::ChooseNumber { min, max, .. } => Some((min, max)),
                _ => None,
            });
            assert_eq!(bounds, Some((0, 3)), "any number: none to all three");
            has_counters(&t, c, &[("+1/+1", 1)]);
            has_counters(&t, theirs, &[("+1/+1", 3)]);
        }),
        ("Necrogen Censer", || {
            // "{T}, Remove a charge counter from this artifact: Target player loses 2
            // life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Necrogen Censer");
            assert!(
                refused(&mut t, P0, s, "loses 2 life", &[pl(P1)]),
                "no charge counter"
            );
            add_counters(&mut t, s, "charge", 2);
            run(&mut t, P0, s, "loses 2 life", &[pl(P1)]);
            offers_pl(&t, P0, &[P0, P1], &[]);
            lives(&t, &[20, 18]);
            has_counters(&t, s, &[("charge", 1)]);
        }),
        ("Stormclaw Rager", || {
            // "{1}, Sacrifice another creature or artifact: Put a +1/+1 counter on this
            // creature and draw a card. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stormclaw Rager");
            pay(&mut t, P0, "11");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            p1_turn(&mut t);
            assert!(
                refused_paying(&mut t, P0, s, "draw a card", &[], &[c]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "draw a card", &[]);
            chose_among(&t, c, &[c, art], &[s, land, theirs]);
            choose(&mut t, P0, &[art]);
            run(&mut t, P0, s, "draw a card", &[]);
            assert!(!t.on_battlefield(c) && !t.on_battlefield(art));
            has_counters(&t, s, &[("+1/+1", 2)]);
            hands(&t, &[2, 0]);
        }),
        ("Cenn's Tactician", || {
            // "{W}, {T}: Put a +1/+1 counter on target Soldier creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cenn's Tactician");
            pay(&mut t, P0, "W");
            let sol = t.battlefield(P1, "Vernadi Shieldmate");
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "soldier creature", &[ob(sol)]);
            offers(&t, P0, &[sol, s], &[bear]);
            has_counters(&t, sol, &[("+1/+1", 1)]);
        }),
        ("Magma Mine", || {
            // "{T}, Sacrifice this artifact: It deals damage equal to the number of
            // pressure counters on it to any target."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Magma Mine", "pressure", 3);
            add_counters(&mut t, s, "charge", 2);
            run(&mut t, P0, s, "pressure counters", &[pl(P1)]);
            lives(&t, &[20, 17]);
            assert!(!t.on_battlefield(s));
        }),
        ("Etched Monstrosity", || {
            // "{W}{U}{B}{R}{G}, Remove five -1/-1 counters from this creature: Target
            // player draws three cards."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Etched Monstrosity", "-1/-1", 4);
            pay(&mut t, P0, "WUBRG");
            assert!(
                refused(&mut t, P0, s, "draws three", &[pl(P0)]),
                "four counters"
            );
            add_counters(&mut t, s, "-1/-1", 1);
            run(&mut t, P0, s, "draws three", &[pl(P0)]);
            hands(&t, &[3, 0]);
            no_counters(&t, &[s]);
            assert_eq!(t.pt(s), (10, 10));
        }),
        ("Captain Marvel, Earth's Protector", || {
            // "Power-up — {5}{W}{W}: Put a +1/+1 counter and an indestructible counter on
            // Captain Marvel."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Captain Marvel, Earth's Protector");
            old(&mut t, s);
            pay(&mut t, P0, "5WW");
            run(&mut t, P0, s, "power-up", &[]);
            has_counters(&t, s, &[("+1/+1", 1), ("indestructible", 1)]);
            assert_eq!(t.pt(s), (6, 5));
            assert!(t.obj_now(s).has_keyword(K::Indestructible));
            pay(&mut t, P0, "5WW");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
        }),
        ("Arcbound Reclaimer", || {
            // "Remove a +1/+1 counter from this creature: Put target artifact card from
            // your graveyard on top of your library."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Arcbound Reclaimer", "+1/+1", 2);
            let a = t.graveyard(P0, "Bonesplitter");
            let c = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Bonesplitter");
            run(&mut t, P0, s, "artifact card", &[ob(a)]);
            offers(&t, P0, &[a], &[c, theirs]);
            assert_eq!(top_n(&t, P0, 1), vec![t.g.current(a)]);
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Academy Elite", || {
            // "{2}{U}, Remove a +1/+1 counter from this creature: Draw a card, then discard
            // a card."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Academy Elite", "+1/+1", 2);
            pay(&mut t, P0, "2U");
            let c = t.library_top(P0, "Shock");
            run(&mut t, P0, s, "then discard", &[]);
            // Draw, then discard: from an empty hand, the card drawn is discarded.
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            hands(&t, &[0, 0]);
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Iron Fist, Hero for Hire", || {
            // "Power-up — {7}{R}: Iron Fist deals 5 damage divided as you choose among up
            // to five targets. Put five +1/+1 counters on Iron Fist."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Iron Fist, Hero for Hire");
            old(&mut t, s);
            pay(&mut t, P0, "7R");
            let g = t.battlefield(P1, "Craw Wurm");
            t.answer_targets(P0, &[pl(P1), ob(g)]);
            t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![2, 3]));
            run(&mut t, P0, s, "power-up", &[]);
            lives(&t, &[20, 18]);
            assert_eq!(marked(&t, g), 3);
            has_counters(&t, s, &[("+1/+1", 5)]);
            pay(&mut t, P0, "7R");
            t.answer_targets(P0, &[pl(P1)]);
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
        }),
        ("Quest for the Gemblades", || {
            // "Remove a quest counter from this enchantment and sacrifice it: Put four
            // +1/+1 counters on target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Quest for the Gemblades");
            let c = t.battlefield(P0, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            assert!(
                refused(&mut t, P0, s, "four +1/+1", &[ob(c)]),
                "no quest counter"
            );
            add_counters(&mut t, s, "quest", 1);
            run(&mut t, P0, s, "four +1/+1", &[ob(c)]);
            offers(&t, P0, &[c], &[art]);
            assert!(!t.on_battlefield(s));
            has_counters(&t, c, &[("+1/+1", 4)]);
        }),
        ("Serrated Arrows", || {
            // "{T}, Remove an arrowhead counter from this artifact: Put a -1/-1 counter on
            // target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Serrated Arrows");
            let g = t.battlefield(P1, "Hill Giant");
            let art = t.battlefield(P1, "Bonesplitter");
            assert!(
                refused(&mut t, P0, s, "-1/-1", &[ob(g)]),
                "no arrowhead counter"
            );
            add_counters(&mut t, s, "arrowhead", 3);
            run(&mut t, P0, s, "-1/-1", &[ob(g)]);
            offers(&t, P0, &[g], &[art]);
            has_counters(&t, g, &[("-1/-1", 1)]);
            has_counters(&t, s, &[("arrowhead", 2)]);
        }),
        ("Keen Buccaneer", || {
            // "Exhaust — {1}{U}: Draw a card, then discard a card. Put a +1/+1 counter on
            // this creature."
            ruling!("Keen Buccaneer", "Exhaust abilities can be activated any time you could normally activate an ability.");
            ruling!(
                "Keen Buccaneer",
                "it becomes a new object so its exhaust ability can be activated again."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Keen Buccaneer");
            pay(&mut t, P0, "1U1U1U");
            let c = t.hand(P0, "Shock");
            p1_turn(&mut t);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "exhaust", &[]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            hands(&t, &[1, 0]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert!(refused(&mut t, P0, s, "exhaust", &[]), "only once");
            let s2 = blink(&mut t, P0, s);
            run(&mut t, P0, s2, "exhaust", &[]);
            has_counters(&t, s2, &[("+1/+1", 1)]);
        }),
        ("Angelheart Vial", || {
            // "{2}, {T}, Remove four charge counters from this artifact: You gain 2 life and
            // draw a card."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Angelheart Vial", "charge", 3);
            pay(&mut t, P0, "2");
            assert!(refused(&mut t, P0, s, "gain 2 life", &[]), "three counters");
            add_counters(&mut t, s, "charge", 2);
            run(&mut t, P0, s, "gain 2 life", &[]);
            lives(&t, &[22, 20]);
            hands(&t, &[1, 0]);
            has_counters(&t, s, &[("charge", 1)]);
        }),
        ("Dreadmobile", || {
            // "{1}, Sacrifice another artifact or creature: Put a +1/+1 counter on this
            // Vehicle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dreadmobile");
            pay(&mut t, P0, "11");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[art]);
            run(&mut t, P0, s, "another artifact", &[]);
            chose_among(&t, art, &[c, art], &[s, land, theirs]);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "another artifact", &[]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            assert!(!t.on_battlefield(c) && !t.on_battlefield(art));
        }),
        ("Powerful Broker", || {
            // "{T}: For each kind of counter on target permanent or player, give that
            // permanent or player another counter of that kind. Activate only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Powerful Broker");
            let c = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 2);
            add_counters(&mut t, c, "charge", 1);
            let other = with_counters(&mut t, P1, "Hill Giant", "+1/+1", 1);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "each kind", &[ob(c)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "each kind", &[ob(c)]);
            has_counters(&t, c, &[("+1/+1", 3), ("charge", 2)]);
            has_counters(&t, other, &[("+1/+1", 1)]);
            p0_next_main(&mut t);
            set_poison(&mut t, P1, 1);
            set_energy(&mut t, P1, 2);
            set_energy(&mut t, P0, 2);
            run(&mut t, P0, s, "each kind", &[pl(P1)]);
            assert_eq!(t.g.player(P1).counters.get("poison").copied(), Some(2));
            assert_eq!((energy(&t, P1), energy(&t, P0)), (3, 2));
        }),
        ("Grimgrin, Corpse-Born", || {
            // "Sacrifice another creature: Untap Grimgrin and put a +1/+1 counter on it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grimgrin, Corpse-Born");
            t.g.tap(s);
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "untap ~", &[]);
            chose_among(&t, c, &[c], &[s, art, theirs]);
            assert!(!is_tapped(&t, s));
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Goblin-town", || {
            // "{2}{B}{R}, {T}, Sacrifice this land: Put two +1/+1 counters on target Goblin
            // or Orc you control. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin-town");
            pay(&mut t, P0, "2BR");
            let gob = t.battlefield(P0, "Hulking Goblin");
            let orc = t.battlefield(P0, "Tymora's Invoker");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hulking Goblin");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "goblin or orc", &[ob(orc)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "goblin or orc", &[ob(orc)]);
            offers(&t, P0, &[gob, orc], &[bear, theirs]);
            has_counters(&t, orc, &[("+1/+1", 2)]);
            no_counters(&t, &[gob, bear, theirs]);
            assert!(!t.on_battlefield(s));
        }),
        ("Extruder", || {
            // "Sacrifice an artifact: Put a +1/+1 counter on target creature."
            ruling!("Extruder", "Extruder can be the target of its own activated ability, and you can sacrifice Extruder to pay for that activation.");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Extruder");
            let c = t.battlefield(P1, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Bonesplitter");
            let bear = t.battlefield(P0, "Hill Giant");
            let art = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[art]);
            run(&mut t, P0, s, "+1/+1", &[ob(c)]);
            chose_among(&t, art, &[art, s], &[bear, theirs]);
            offers(&t, P0, &[c, s, bear], &[theirs, art]);
            has_counters(&t, c, &[("+1/+1", 1)]);
            // Targeting itself and sacrificing itself to pay: allowed, and it does nothing.
            choose(&mut t, P0, &[s]);
            run(&mut t, P0, s, "+1/+1", &[ob(s)]);
            assert!(!t.on_battlefield(s));
            has_counters(&t, c, &[("+1/+1", 1)]);
        }),
        ("Grimoire of the Dead", || {
            // "{1}, {T}, Discard a card: Put a study counter on Grimoire of the Dead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grimoire of the Dead");
            pay(&mut t, P0, "1");
            assert!(refused(&mut t, P0, s, "study counter on", &[]), "no card");
            let c = t.hand(P0, "Shock");
            run(&mut t, P0, s, "study counter on", &[]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            has_counters(&t, s, &[("study", 1)]);
        }),
        ("Falkenrath Exterminator", || {
            // "{2}{R}: This creature deals damage to target creature equal to the number of
            // +1/+1 counters on this creature."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Falkenrath Exterminator", "+1/+1", 2);
            add_counters(&mut t, s, "charge", 4);
            pay(&mut t, P0, "2R");
            let g = t.battlefield(P1, "Craw Wurm");
            let art = t.battlefield(P1, "Bonesplitter");
            run(&mut t, P0, s, "damage to target creature", &[ob(g)]);
            offers(&t, P0, &[g], &[art]);
            assert_eq!(marked(&t, g), 2);
        }),
        ("Cathedral Acolyte", || {
            // "{T}: Put a +1/+1 counter on target creature that entered this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cathedral Acolyte");
            let gone = t.battlefield(P1, "Hill Giant");
            old(&mut t, gone);
            old(&mut t, s);
            let new = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "entered this turn", &[ob(new)]);
            offers(&t, P0, &[new], &[gone, s]);
            has_counters(&t, new, &[("+1/+1", 1)]);
        }),
        ("Agent Phil Coulson", || {
            // "{T}: Put a +1/+1 counter on each other Hero you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Agent Phil Coulson");
            let h = t.battlefield(P0, "Ant-Man, Scott Lang");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "The Whizzer, Classic Speedster");
            run(&mut t, P0, s, "other hero", &[]);
            has_counters(&t, h, &[("+1/+1", 1)]);
            no_counters(&t, &[s, bear, theirs]);
        }),
        ("Basri, Devoted Paladin", || {
            // "+1: Put a +1/+1 counter on up to one target creature. It gains vigilance
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Basri, Devoted Paladin");
            let c = t.battlefield(P1, "Grizzly Bears");
            let art = t.battlefield(P1, "Bonesplitter");
            run(&mut t, P0, s, "+1:", &[ob(c)]);
            offers(&t, P0, &[c], &[art]);
            has_counters(&t, c, &[("+1/+1", 1)]);
            assert!(t.obj_now(c).has_keyword(K::Vigilance));
            assert_eq!(t.counters(s, "loyalty"), 5);
            next_turn(&mut t);
            assert!(!t.obj_now(c).has_keyword(K::Vigilance), "until end of turn");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Basri, Devoted Paladin");
            let c = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[]);
            run(&mut t, P0, s, "+1:", &[]);
            assert_eq!(t.counters(s, "loyalty"), 5, "up to one: none");
            no_counters(&t, &[c]);
        }),
        ("She-Hulk, Attorney-at-Law", || {
            // "Power-up — {6}{G/W}: Put a +1/+1 counter on She-Hulk. Then double the number
            // of +1/+1 counters on each creature you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "She-Hulk, Attorney-at-Law");
            old(&mut t, s);
            pay(&mut t, P0, "6G");
            let c = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 2);
            add_counters(&mut t, c, "charge", 1);
            let none = t.battlefield(P0, "Hill Giant");
            let theirs = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            run(&mut t, P0, s, "power-up", &[]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            has_counters(&t, c, &[("+1/+1", 4), ("charge", 1)]);
            no_counters(&t, &[none]);
            has_counters(&t, theirs, &[("+1/+1", 1)]);
            pay(&mut t, P0, "6G");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
        }),
        ("Repeat Offender", || {
            // "{2}{B}: If this creature is suspected, put a +1/+1 counter on it. Otherwise,
            // suspect it."
            ruling!(
                "Repeat Offender",
                "It gains menace and “This creature can't block” for as long as it's suspected."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Repeat Offender");
            pay(&mut t, P0, "2B2B");
            run(&mut t, P0, s, "suspected", &[]);
            no_counters(&t, &[s]);
            assert!(t.obj_now(s).has_keyword(K::Menace), "suspected: menace");
            assert!(!t.g.can_block_at_all(s), "suspected: can't block");
            run(&mut t, P0, s, "suspected", &[]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert!(t.obj_now(s).has_keyword(K::Menace), "still suspected");
        }),
        ("Aron, Benalia's Ruin", || {
            // "{W}{B}, {T}, Sacrifice another creature: Put a +1/+1 counter on each creature
            // you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aron, Benalia's Ruin");
            pay(&mut t, P0, "WB");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let keep = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "each creature you control", &[]);
            chose_among(&t, c, &[c, keep], &[s, art, theirs]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            has_counters(&t, keep, &[("+1/+1", 1)]);
            no_counters(&t, &[art, theirs]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2c_counters_4b() {
    cr!("602.2", "122.1", "118.3");
    let rows: &[Row] = &[
        ("Soul Diviner", || {
            // "{T}, Remove a counter from an artifact, creature, land, or planeswalker you
            // control: Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soul Diviner");
            let ench = with_counters(&mut t, P0, "Hoarder's Overflow", "stash", 2);
            let theirs = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 2);
            assert!(
                refused(&mut t, P0, s, "draw a card", &[]),
                "only an enchantment's counter"
            );
            let art = with_counters(&mut t, P0, "Bonesplitter", "charge", 1);
            let c = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            let land = with_counters(&mut t, P0, "Forest", "charge", 1);
            let pw = t.battlefield(P0, "Oko, the Trickster");
            let picks = [art, c, land, pw];
            for (i, x) in picks.iter().enumerate() {
                if i > 0 {
                    p0_next_main(&mut t);
                }
                choose(&mut t, P0, &[*x]);
                run(&mut t, P0, s, "draw a card", &[]);
                // Each type is offered while it has a counter.
                chose_among(&t, *x, &picks[i..], &[ench, theirs]);
            }
            no_counters(&t, &[art, c, land]);
            assert_eq!(t.counters(pw, "loyalty"), 3);
            has_counters(&t, ench, &[("stash", 2)]);
            has_counters(&t, theirs, &[("+1/+1", 2)]);
        }),
        ("Yoshimaru, Beloved Companion", || {
            // "{6}: Put a +1/+1 counter on target legendary creature." (Its first ability
            // adds one to counters put on creatures you control.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Yoshimaru, Beloved Companion");
            pay(&mut t, P0, "66");
            let leg = t.battlefield(P1, "Ant-Man, Scott Lang");
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "legendary creature", &[ob(leg)]);
            offers(&t, P0, &[leg, s], &[bear]);
            has_counters(&t, leg, &[("+1/+1", 1)]);
            run(&mut t, P0, s, "legendary creature", &[ob(s)]);
            has_counters(&t, s, &[("+1/+1", 2)]);
        }),
        ("Minsc & Boo, Timeless Heroes", || {
            // "+1: Put three +1/+1 counters on up to one target creature with trample or
            // haste."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Minsc & Boo, Timeless Heroes");
            let tr = t.battlefield(P0, "Archweaver");
            let ha = t.battlefield(P1, "Wild Colos");
            let none = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "+1:", &[ob(ha)]);
            offers(&t, P0, &[tr, ha], &[none]);
            has_counters(&t, ha, &[("+1/+1", 3)]);
            assert_eq!(t.counters(s, "loyalty"), 4);
            no_counters(&t, &[tr, none]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Minsc & Boo, Timeless Heroes");
            let tr = t.battlefield(P0, "Archweaver");
            t.answer_targets(P0, &[]);
            run(&mut t, P0, s, "+1:", &[]);
            assert_eq!(t.counters(s, "loyalty"), 4, "up to one: none");
            no_counters(&t, &[tr]);
        }),
        ("Dueling Coach", || {
            // "{4}{W}, {T}: Put a +1/+1 counter on each creature you control with a +1/+1
            // counter on it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dueling Coach");
            pay(&mut t, P0, "4W");
            let c = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            let minus = with_counters(&mut t, P0, "Craw Wurm", "-1/-1", 1);
            let theirs = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            run(&mut t, P0, s, "with a +1/+1 counter", &[]);
            has_counters(&t, c, &[("+1/+1", 2)]);
            has_counters(&t, minus, &[("-1/-1", 1)]);
            has_counters(&t, theirs, &[("+1/+1", 1)]);
            no_counters(&t, &[s]);
        }),
        ("Shrine of Burning Rage", || {
            // "{3}, {T}, Sacrifice this artifact: It deals damage equal to the number of
            // charge counters on it to any target."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Shrine of Burning Rage", "charge", 4);
            pay(&mut t, P0, "3");
            let g = t.battlefield(P1, "Scaled Wurm");
            run(&mut t, P0, s, "charge counters", &[ob(g)]);
            assert_eq!(marked(&t, g), 4);
            assert!(!t.on_battlefield(s));
        }),
        ("Retrofitted Transmogrant", || {
            // "{3}{B}: Return this card from your graveyard to the battlefield tapped with
            // two +1/+1 counters on it."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Retrofitted Transmogrant");
            pay(&mut t, P0, "3B");
            run(&mut t, P0, s, "two +1/+1", &[]);
            let r = t.g.current(s);
            assert!(t.on_battlefield(r) && is_tapped(&t, r));
            has_counters(&t, r, &[("+1/+1", 2)]);
            assert_eq!(t.pt(r), (3, 3));
        }),
        ("Bearer of Memory", || {
            // "{5}{G}: Put a +1/+1 counter on target enchantment creature. It gains trample
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bearer of Memory");
            pay(&mut t, P0, "5G");
            let ec = t.battlefield(P1, "Spirited Companion");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let ench = t.battlefield(P0, "Simic Ascendancy");
            run(&mut t, P0, s, "enchantment creature", &[ob(ec)]);
            offers(&t, P0, &[ec, s], &[bear, ench]);
            has_counters(&t, ec, &[("+1/+1", 1)]);
            assert!(t.obj_now(ec).has_keyword(K::Trample));
            next_turn(&mut t);
            assert!(!t.obj_now(ec).has_keyword(K::Trample), "until end of turn");
        }),
        ("Raucous Entertainer", || {
            // "{1}, {T}: Put a +1/+1 counter on each creature you control that entered this
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Raucous Entertainer");
            old(&mut t, s);
            pay(&mut t, P0, "1");
            let gone = t.battlefield(P0, "Hill Giant");
            old(&mut t, gone);
            let new = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "entered this turn", &[]);
            has_counters(&t, new, &[("+1/+1", 1)]);
            no_counters(&t, &[s, gone, theirs]);
        }),
        (
            "Shaile, Dean of Radiance // Embrose, Dean of Shadow",
            || {
                // Embrose: "{T}: Put a +1/+1 counter on another target creature, then Embrose
                // deals 2 damage to that creature."
                let mut t = TestGame::new(2);
                let s = back_face(&mut t, P0, "Shaile, Dean of Radiance");
                assert_eq!(t.obj_now(s).chars.name.as_str(), "Embrose, Dean of Shadow");
                let g = t.battlefield(P1, "Hill Giant");
                let art = t.battlefield(P1, "Bonesplitter");
                run(&mut t, P0, s, "another target", &[ob(g)]);
                offers(&t, P0, &[g], &[s, art]);
                has_counters(&t, g, &[("+1/+1", 1)]);
                assert_eq!(t.pt(g), (4, 4));
                assert_eq!(marked(&t, g), 2, "2 damage");
                no_counters(&t, &[s]);
            },
        ),
        ("Otherworld Atlas", || {
            // "{T}: Each player draws a card for each charge counter on this artifact."
            let mut t = TestGame::new(3);
            let s = with_counters(&mut t, P0, "Otherworld Atlas", "charge", 2);
            run(&mut t, P0, s, "each player draws", &[]);
            hands(&t, &[2, 2, 2]);
        }),
    ];
    run_rows(rows);
}

/// What a remove-counter row's ability targets.
#[derive(Clone, Copy)]
enum Tgt {
    None,
    /// An opponent's creature.
    Creature,
    /// A creature P0 controls.
    Mine,
    /// An opponent.
    Player,
    /// An opponent's land.
    Land,
    /// An artifact card in P0's graveyard.
    ArtifactCard,
}

/// "Remove N [kind] counters from ~" costs: refused while the permanent has as many
/// counters of another kind only (CR 118.3: the cost names the kind), allowed once it has
/// N of that kind. Each row: card, text of the ability, the cost's kind, N, the decoy
/// kind, what it targets, and whether its card is put on the battlefield back face up.
#[test]
fn vg2c_remove_counter_costs_need_their_kind() {
    cr!("602.2", "118.3", "122.1");
    type R = (
        &'static str,
        &'static str,
        &'static str,
        u32,
        &'static str,
        Tgt,
        bool,
    );
    let rows: &[R] = &[
        (
            "Sawtooth Thresher",
            "+4/+4",
            "+1/+1",
            2,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Floodchaser",
            "island",
            "+1/+1",
            1,
            "charge",
            Tgt::Land,
            false,
        ),
        (
            "Trigon of Corruption",
            "-1/-1",
            "charge",
            1,
            "oil",
            Tgt::Creature,
            false,
        ),
        (
            "Myojin of Life's Web",
            "any number",
            "divinity",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Trigon of Mending",
            "gains 3 life",
            "charge",
            1,
            "oil",
            Tgt::Player,
            false,
        ),
        (
            "Shriekhorn",
            "mills two",
            "charge",
            1,
            "oil",
            Tgt::Player,
            false,
        ),
        (
            "Spike Tiller",
            "target land becomes",
            "+1/+1",
            1,
            "charge",
            Tgt::Land,
            false,
        ),
        (
            "Darwin, Adaptive Mutant",
            "indestructible",
            "+1/+1",
            2,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Mindwarper",
            "discards a card",
            "+1/+1",
            1,
            "charge",
            Tgt::Player,
            false,
        ),
        (
            "Festercreep",
            "all other",
            "+1/+1",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Etched Oracle",
            "draws three",
            "+1/+1",
            4,
            "charge",
            Tgt::Player,
            false,
        ),
        (
            "Etched Monstrosity",
            "draws three",
            "-1/-1",
            5,
            "charge",
            Tgt::Player,
            false,
        ),
        (
            "Arcbound Reclaimer",
            "artifact card",
            "+1/+1",
            1,
            "charge",
            Tgt::ArtifactCard,
            false,
        ),
        (
            "Academy Elite",
            "then discard",
            "+1/+1",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Quest for the Gemblades",
            "four +1/+1",
            "quest",
            1,
            "charge",
            Tgt::Creature,
            false,
        ),
        (
            "Serrated Arrows",
            "-1/-1",
            "arrowhead",
            1,
            "charge",
            Tgt::Creature,
            false,
        ),
        (
            "Angelheart Vial",
            "gain 2 life",
            "charge",
            4,
            "oil",
            Tgt::None,
            false,
        ),
        (
            "Myojin of Seeing Winds",
            "for each permanent",
            "divinity",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Myojin of Night's Reach",
            "discards their hand",
            "divinity",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Meldweb Strider",
            "remove an oil",
            "oil",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Furnace Strider",
            "haste",
            "oil",
            1,
            "charge",
            Tgt::Mine,
            false,
        ),
        (
            "Necrogen Censer",
            "loses 2 life",
            "charge",
            1,
            "oil",
            Tgt::Player,
            false,
        ),
        (
            "Benevolent Hydra",
            "another target",
            "+1/+1",
            1,
            "charge",
            Tgt::Mine,
            false,
        ),
        (
            "Mikaeus, the Lunarch",
            "each other creature",
            "+1/+1",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Goblin Bomb",
            "20 damage",
            "fuse",
            5,
            "charge",
            Tgt::Player,
            false,
        ),
        (
            "Noble's Purse",
            "treasure",
            "coin",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Zektar Shrine Expedition",
            "7/1",
            "quest",
            3,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Myojin of Blooming Dawn",
            "for each permanent",
            "indestructible",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Incubation Sac",
            "golem",
            "oil",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Golem Foundry",
            "golem",
            "charge",
            3,
            "oil",
            Tgt::None,
            false,
        ),
        (
            "Hellion Crucible",
            "hellion",
            "pressure",
            2,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Reckoner Bankbuster",
            "draw a card",
            "charge",
            1,
            "oil",
            Tgt::None,
            false,
        ),
        (
            "Trigon of Infestation",
            "insect",
            "charge",
            1,
            "oil",
            Tgt::None,
            false,
        ),
        (
            "Hoofprints of the Stag",
            "elemental",
            "hoofprint",
            4,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Quest for the Gravelord",
            "zombie giant",
            "quest",
            3,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Conversion Chamber",
            "phyrexian golem",
            "charge",
            1,
            "oil",
            Tgt::None,
            false,
        ),
        ("Titan Forge", "9/9", "charge", 3, "oil", Tgt::None, false),
        ("Baku Altar", "spirit", "ki", 1, "charge", Tgt::None, false),
        (
            "Spike Breeder",
            "spike creature token",
            "+1/+1",
            1,
            "charge",
            Tgt::None,
            false,
        ),
        (
            "Cunning Bandit // Azamuki, Treachery Incarnate",
            "gain control",
            "ki",
            1,
            "charge",
            Tgt::Creature,
            false,
        ),
        (
            "Grasping Shadows // Shadows' Lair",
            "lose 1 life",
            "dread",
            1,
            "charge",
            Tgt::None,
            true,
        ),
        (
            "The Monumental Facade",
            "oil counter on target",
            "oil",
            1,
            "charge",
            Tgt::Mine,
            false,
        ),
    ];
    super::vg1b_common::rows(
        rows,
        |r| r.0,
        |&(card, text, kind, n, decoy, tgt, back)| {
            super::structure_seed_common::supported(card);
            let front = card.split(" // ").next().unwrap();
            let mut t = TestGame::new(2);
            let s = if back {
                back_face(&mut t, P0, front)
            } else {
                t.battlefield(P0, front)
            };
            if front == "Cunning Bandit" {
                assert!(mtg_engine::flip::flip(&mut t.g, s));
                t.g.recompute();
            }
            // Spikes and other 0/0s keep a +1/+1 counter's worth of toughness from a decoy.
            if t.obj_now(s).chars.is_creature() && kind != "+1/+1" && decoy != "+1/+1" {
                add_counters(&mut t, s, "+0/+1", 9);
            }
            if kind == "+1/+1" || kind == "-1/-1" {
                add_counters(&mut t, s, "+0/+1", 9);
            }
            pay(&mut t, P0, "5WWWUUUBBBRRRGGG");
            let target = match tgt {
                Tgt::None => None,
                Tgt::Creature => Some(ob(t.battlefield(P1, "Hill Giant"))),
                Tgt::Mine => Some(ob(t.battlefield(P0, "Hill Giant"))),
                Tgt::Player => Some(pl(P1)),
                Tgt::Land => Some(ob(t.battlefield(P1, "Forest"))),
                Tgt::ArtifactCard => Some(ob(t.graveyard(P0, "Bonesplitter"))),
            };
            let targets: Vec<Entity> = target.into_iter().collect();
            add_counters(&mut t, s, decoy, n);
            let before = counters_on(&t, s);
            assert!(
                refused(&mut t, P0, s, text, &targets),
                "{n} {decoy} counters aren't {kind} counters"
            );
            assert_eq!(counters_on(&t, s), before, "nothing removed");
            add_counters(&mut t, s, kind, n);
            act(&mut t, P0, s, text, &targets).expect("{n} {kind} counters");
            // (Some costs also sacrifice it.)
            if t.on_battlefield(s) {
                assert_eq!(t.counters(s, kind), 0, "the {kind} counters removed");
                assert_eq!(t.counters(s, decoy), n, "the {decoy} counters stay");
            }
        },
    );
}
