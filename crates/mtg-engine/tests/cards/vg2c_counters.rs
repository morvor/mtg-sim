//! verified-gap-2 (chunk C): activated abilities that put +1/+1 (or other) counters on
//! the permanent itself or on a target, with mana, sacrifice, discard, life, energy,
//! power-up and exhaust costs. Each row checks the exact counters on the exact object (and
//! none on the decoys), the resulting power and toughness, and a decoy for each target
//! restriction, cost filter and activation restriction.

use super::structure_seed_common::scries;
use super::vg2c_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2c_counters_on_itself() {
    cr!("602.2", "122.1", "122.1a", "122.6");
    let rows: &[Row] = &[
        ("Intrepid Tenderfoot", || {
            // "{3}: Put a +1/+1 counter on this creature. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Intrepid Tenderfoot");
            let other = t.battlefield(P0, "Grizzly Bears");
            pay(&mut t, P0, "3");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "+1/+1", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "+1/+1", &[]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (3, 3));
            no_counters(&t, &[other]);
            assert_eq!(untapped_lands(&t, P0), 0, "{{3}} paid");
        }),
        ("Hammerhead, Maggia Boss", || {
            // "Sacrifice another creature or artifact: Put a +1/+1 counter on Hammerhead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hammerhead, Maggia Boss");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[]),
                "nothing else to sacrifice"
            );
            let bear = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[bear]);
            run(&mut t, P0, s, "+1/+1", &[]);
            chose_among(&t, bear, &[bear, ring], &[s, land, theirs]);
            assert!(!t.on_battlefield(bear), "a creature");
            has_counters(&t, s, &[("+1/+1", 1)]);
            choose(&mut t, P0, &[ring]);
            run(&mut t, P0, s, "+1/+1", &[]);
            assert!(!t.on_battlefield(ring), "or an artifact");
            has_counters(&t, s, &[("+1/+1", 2)]);
            assert_eq!(t.pt(s), (4, 3));
            assert!(t.on_battlefield(land) && t.on_battlefield(theirs));
        }),
        ("Leyline of Abundance", || {
            // "{6}{G}{G}: Put a +1/+1 counter on each creature you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Leyline of Abundance");
            pay(&mut t, P0, "6GG");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "+1/+1", &[]);
            has_counters(&t, a, &[("+1/+1", 1)]);
            has_counters(&t, b, &[("+1/+1", 1)]);
            assert_eq!(t.pt(b), (4, 4));
            no_counters(&t, &[s, ring, theirs]);
        }),
        ("Sawtooth Thresher", || {
            // "Remove two +1/+1 counters from this creature: It gets +4/+4 until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Sawtooth Thresher", "+1/+1", 3);
            run(&mut t, P0, s, "+4/+4", &[]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (6, 6), "1/1, one counter, +4/+4");
            assert!(
                refused(&mut t, P0, s, "+4/+4", &[]),
                "only one counter left"
            );
            next_turn(&mut t);
            assert_eq!(t.pt(s), (2, 2), "until end of turn");
        }),
        ("Floodchaser", || {
            // "{U}, Remove a +1/+1 counter from this creature: Target land becomes an
            // Island until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Floodchaser");
            pay(&mut t, P0, "U");
            let m = t.battlefield(P1, "Mountain");
            let bear = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "island", &[ob(m)]),
                "no +1/+1 counter to remove"
            );
            add_counters(&mut t, s, "+1/+1", 6);
            act(&mut t, P0, s, "island", &[ob(m)]).expect("activating");
            offers(&t, P0, &[m], &[bear]);
            has_counters(&t, s, &[("+1/+1", 5)]);
            t.resolve_all();
            assert!(t.obj_now(m).chars.has_subtype("Island"));
            assert!(!t.obj_now(m).chars.has_subtype("Mountain"));
            next_turn(&mut t);
            assert!(
                t.obj_now(m).chars.has_subtype("Mountain"),
                "until end of turn"
            );
            assert!(!t.obj_now(m).chars.has_subtype("Island"));
        }),
    ];
    run_rows(rows);
}

/// Queues P0's choice of mode `i` (0-based).
fn mode(t: &mut TestGame, i: usize) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![i]));
}

#[test]
fn vg2c_counters_on_itself_2() {
    cr!("602.2", "122.1", "118.3", "701.21a");
    let rows: &[Row] = &[
        ("Warden of the First Tree", || {
            // "{3}{W/B}{W/B}{W/B}: If this creature is a Spirit, put five +1/+1 counters on
            // it." (Its first two abilities make it a Human Warrior, then a Human Spirit
            // Warrior.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Warden of the First Tree");
            t.lands(P0, "Plains", 18);
            run(&mut t, P0, s, "becomes a human warrior with", &[]);
            assert_eq!(t.pt(s), (3, 3));
            run(&mut t, P0, s, "is a spirit", &[]);
            no_counters(&t, &[s]);
            assert_eq!(t.pt(s), (3, 3), "a Warrior but not a Spirit: nothing");
            run(&mut t, P0, s, "is a warrior", &[]);
            assert!(t.obj_now(s).chars.has_subtype("Spirit"));
            run(&mut t, P0, s, "is a spirit", &[]);
            has_counters(&t, s, &[("+1/+1", 5)]);
            assert_eq!(t.pt(s), (8, 8));
        }),
        ("Krenko, Baron of Tin Street", || {
            // "{T}, Sacrifice an artifact: Put a +1/+1 counter on each Goblin you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Krenko, Baron of Tin Street");
            let gob = t.battlefield(P0, "Raging Goblin");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let their_gob = t.battlefield(P1, "Raging Goblin");
            let their_ring = t.battlefield(P1, "Bonesplitter");
            assert!(refused(&mut t, P0, s, "each goblin", &[]), "no artifact");
            let ring = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[ring]);
            run(&mut t, P0, s, "each goblin", &[]);
            chose_among(&t, ring, &[ring], &[bear, gob, their_ring]);
            assert!(!t.on_battlefield(ring));
            has_counters(&t, s, &[("+1/+1", 1)]);
            has_counters(&t, gob, &[("+1/+1", 1)]);
            no_counters(&t, &[bear, their_gob]);
            assert!(is_tapped(&t, s));
        }),
        ("Roaring Earth", || {
            // "Channel — {X}{G}{G}, Discard this card: Put X +1/+1 counters on target land
            // you control. It becomes a 0/0 green Spirit creature with haste. It's still a
            // land."
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Roaring Earth");
            pay(&mut t, P0, "2GG");
            let land = t.battlefield(P0, "Plains");
            let theirs = t.battlefield(P1, "Plains");
            let bear = t.battlefield(P0, "Grizzly Bears");
            x_is(&mut t, P0, 2);
            act(&mut t, P0, s, "counters on target land", &[ob(land)]).expect("activating");
            offers(&t, P0, &[land], &[theirs, bear]);
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "discarded as a cost");
            t.resolve_all();
            has_counters(&t, land, &[("+1/+1", 2)]);
            let o = t.obj_now(land);
            assert!(o.chars.is(CardType::Land) && o.chars.is(CardType::Creature));
            assert!(o.chars.has_subtype("Spirit") && o.chars.has_subtype("Plains"));
            assert_eq!(
                o.chars.colors.iter().collect::<Vec<_>>(),
                vec![Color::Green]
            );
            assert!(o.has_keyword(K::Haste));
            assert_eq!(t.pt(land), (2, 2));
            next_turn(&mut t);
            assert!(t.obj_now(land).chars.is_creature(), "no duration");
            assert!(!t.obj_now(theirs).chars.is_creature());
        }),
        ("Copper-Leaf Angel", || {
            // "{T}, Sacrifice X lands: Put X +1/+1 counters on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Copper-Leaf Angel");
            let ls = t.lands(P0, "Forest", 3);
            let ring = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Forest");
            x_is(&mut t, P0, 2);
            choose(&mut t, P0, &ls[..2]);
            run(&mut t, P0, s, "sacrifice x lands", &[]);
            chose_among(&t, ls[0], &ls, &[ring, theirs, s]);
            assert!(!t.on_battlefield(ls[0]) && !t.on_battlefield(ls[1]));
            assert!(t.on_battlefield(ls[2]) && t.on_battlefield(ring));
            has_counters(&t, s, &[("+1/+1", 2)]);
            assert_eq!(t.pt(s), (4, 4));
        }),
        ("Amok", || {
            // "{1}, Discard a card at random: Put a +1/+1 counter on target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Amok");
            pay(&mut t, P0, "1");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P1, "Bonesplitter");
            assert!(refused(&mut t, P0, s, "+1/+1", &[ob(bear)]), "no card");
            let c = t.hand(P0, "Shock");
            run(&mut t, P0, s, "+1/+1", &[ob(bear)]);
            offers(&t, P0, &[bear], &[ring]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            assert!(entity_choices(&t, P0).is_empty(), "at random");
            has_counters(&t, bear, &[("+1/+1", 1)]);
            no_counters(&t, &[ring]);
        }),
        ("Experiment Kraj", || {
            // "{T}: Put a +1/+1 counter on target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Experiment Kraj");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P1, "Bonesplitter");
            run(&mut t, P0, s, "+1/+1", &[ob(bear)]);
            offers(&t, P0, &[bear, s], &[ring]);
            has_counters(&t, bear, &[("+1/+1", 1)]);
            assert_eq!(t.pt(bear), (3, 3));
            no_counters(&t, &[s, ring]);
            assert!(is_tapped(&t, s));
        }),
        ("Mold Folk", || {
            // "Mold Harvest — {1}, Sacrifice another creature or an artifact: Put a +1/+1
            // counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mold Folk");
            pay(&mut t, P0, "11");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[]),
                "nothing else to sacrifice"
            );
            let bear = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[bear]);
            run(&mut t, P0, s, "+1/+1", &[]);
            chose_among(&t, bear, &[bear, ring], &[s, theirs]);
            assert!(!t.on_battlefield(bear), "a creature");
            choose(&mut t, P0, &[ring]);
            run(&mut t, P0, s, "+1/+1", &[]);
            assert!(!t.on_battlefield(ring), "or an artifact");
            has_counters(&t, s, &[("+1/+1", 2)]);
            assert_eq!(t.pt(s), (3, 3));
        }),
        ("Simic Ascendancy", || {
            // "{1}{G}{U}: Put a +1/+1 counter on target creature you control." (and
            // "Whenever one or more +1/+1 counters are put on a creature you control, put
            // that many growth counters on this enchantment.")
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Simic Ascendancy");
            pay(&mut t, P0, "1GU");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "+1/+1", &[ob(bear)]);
            offers(&t, P0, &[bear], &[theirs]);
            has_counters(&t, bear, &[("+1/+1", 1)]);
            no_counters(&t, &[theirs]);
            has_counters(&t, s, &[("growth", 1)]);
        }),
        ("Tin-Wing Chimera", || {
            // "Sacrifice this creature: Put a +2/+2 counter on target Chimera creature. It
            // gains flying. (This effect lasts indefinitely.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tin-Wing Chimera");
            let c = t.battlefield(P1, "Iron-Heart Chimera");
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "chimera creature", &[ob(c)]);
            offers(&t, P0, &[c], &[bear]);
            assert!(!t.on_battlefield(s), "sacrificed");
            has_counters(&t, c, &[("+2/+2", 1)]);
            assert_eq!(t.pt(c), (4, 4));
            assert!(t.obj_now(c).has_keyword(K::Flying));
            next_turn(&mut t);
            assert!(t.obj_now(c).has_keyword(K::Flying), "indefinitely");
            no_counters(&t, &[bear]);
        }),
        ("Hercules, Prince of Power", || {
            // "Power-up — {4}{G}: Put a +1/+1 counter on Hercules. He gains vigilance,
            // indestructible, and haste until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hercules, Prince of Power");
            old(&mut t, s);
            pay(&mut t, P0, "3G");
            assert!(
                refused(&mut t, P0, s, "power-up", &[]),
                "{{4}}{{G}} in full"
            );
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "power-up", &[]);
            assert_eq!(untapped_lands(&t, P0), 0);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (4, 4));
            let kws = [K::Vigilance, K::Indestructible, K::Haste];
            assert!(has_all(&t, s, &kws));
            pay(&mut t, P0, "4G");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
            next_turn(&mut t);
            assert!(has_none(&t, s, &kws), "until end of turn");
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Syndicate Trafficker", || {
            // "{1}, Sacrifice an artifact: Put a +1/+1 counter on this creature. It gains
            // indestructible until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Syndicate Trafficker");
            pay(&mut t, P0, "1");
            let bear = t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "indestructible", &[]), "no artifact");
            let ring = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[ring]);
            run(&mut t, P0, s, "indestructible", &[]);
            chose_among(&t, ring, &[ring], &[bear, s]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (4, 2));
            assert!(t.obj_now(s).has_keyword(K::Indestructible));
            next_turn(&mut t);
            assert!(
                !t.obj_now(s).has_keyword(K::Indestructible),
                "until end of turn"
            );
        }),
        ("Bold Biochemist", || {
            // "Power-up — {5}{U}: Put a +1/+1 counter on this creature and draw two
            // cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bold Biochemist");
            old(&mut t, s);
            pay(&mut t, P0, "4U");
            assert!(
                refused(&mut t, P0, s, "power-up", &[]),
                "{{5}}{{U}} in full"
            );
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "power-up", &[]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            hands(&t, &[2, 0]);
            pay(&mut t, P0, "5U");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
        }),
        ("Icatian Moneychanger", || {
            // "Sacrifice this creature: You gain 1 life for each credit counter on this
            // creature. Activate only during your upkeep."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Icatian Moneychanger", "credit", 3);
            assert!(refused(&mut t, P0, s, "credit", &[]), "not in your upkeep");
            t.set_step(P1, Step::Upkeep);
            assert!(
                refused(&mut t, P0, s, "credit", &[]),
                "not another's upkeep"
            );
            t.set_step(P0, Step::Upkeep);
            run(&mut t, P0, s, "credit", &[]);
            assert!(!t.on_battlefield(s));
            lives(&t, &[23, 20]);
        }),
        ("Feral Hydra", || {
            // "{3}: Put a +1/+1 counter on this creature. Any player may activate this
            // ability."
            let mut t = TestGame::new(2);
            // (A 0/0 that entered with X +1/+1 counters: one here.)
            let s = with_counters(&mut t, P0, "Feral Hydra", "+1/+1", 1);
            let mine = t.lands(P0, "Forest", 3);
            let theirs = t.lands(P1, "Forest", 3);
            run(&mut t, P1, s, "+1/+1", &[]);
            assert!(all_tapped(&t, &theirs), "P1 pays");
            assert!(!mine.iter().any(|l| is_tapped(&t, *l)));
            has_counters(&t, s, &[("+1/+1", 2)]);
            assert_eq!(t.obj_now(s).controller, P0);
            run(&mut t, P0, s, "+1/+1", &[]);
            has_counters(&t, s, &[("+1/+1", 3)]);
            assert_eq!(t.pt(s), (3, 3));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2c_remove_counter_costs() {
    cr!("602.2", "118.3", "122.1", "122.8");
    let rows: &[Row] = &[
        ("Power Conduit", || {
            // "{T}, Remove a counter from a permanent you control: Choose one — • Put a
            // charge counter on target artifact. • Put a +1/+1 counter on target
            // creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Power Conduit");
            let theirs = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            let ring = t.battlefield(P0, "Bonesplitter");
            let giant = t.battlefield(P0, "Hill Giant");
            mode(&mut t, 0);
            assert!(
                refused(&mut t, P0, s, "choose one", &[ob(ring)]),
                "no counter on a permanent you control"
            );
            let src = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 2);
            mode(&mut t, 0);
            choose(&mut t, P0, &[src]);
            run(&mut t, P0, s, "choose one", &[ob(ring)]);
            chose_among(&t, src, &[src], &[theirs, giant, ring]);
            offers(&t, P0, &[ring], &[giant]);
            has_counters(&t, ring, &[("charge", 1)]);
            has_counters(&t, src, &[("+1/+1", 1)]);
            has_counters(&t, theirs, &[("+1/+1", 1)]);
            no_counters(&t, &[giant]);
            p0_next_main(&mut t);
            mode(&mut t, 1);
            choose(&mut t, P0, &[src]);
            run(&mut t, P0, s, "choose one", &[ob(giant)]);
            offers(&t, P0, &[giant, theirs], &[ring]);
            has_counters(&t, giant, &[("+1/+1", 1)]);
            has_counters(&t, ring, &[("charge", 1)]);
            no_counters(&t, &[src]);
        }),
        ("Glistener Seer", || {
            // "{T}, Remove an oil counter from this creature: Scry 1."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Glistener Seer", "+1/+1", 1);
            assert!(refused(&mut t, P0, s, "scry", &[]), "no oil counter");
            add_counters(&mut t, s, "oil", 3);
            run(&mut t, P0, s, "scry", &[]);
            assert_eq!(scries(&t), vec![1]);
            has_counters(&t, s, &[("oil", 2), ("+1/+1", 1)]);
            assert!(is_tapped(&t, s));
        }),
        ("Sunstar Chaplain", || {
            // "{2}, Remove a +1/+1 counter from a creature you control: Tap target artifact
            // or creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sunstar Chaplain");
            pay(&mut t, P0, "22");
            let theirs = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            let ring = t.battlefield(P1, "Bonesplitter");
            let land = t.battlefield(P1, "Forest");
            let mine_m1 = with_counters(&mut t, P0, "Hill Giant", "-1/-1", 1);
            assert!(
                refused(&mut t, P0, s, "tap target", &[ob(theirs)]),
                "no +1/+1 counter on a creature you control"
            );
            let src = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 2);
            choose(&mut t, P0, &[src]);
            run(&mut t, P0, s, "tap target", &[ob(ring)]);
            chose_among(&t, src, &[src], &[theirs, mine_m1]);
            offers(&t, P0, &[ring, theirs], &[land]);
            assert!(is_tapped(&t, ring), "an artifact");
            has_counters(&t, src, &[("+1/+1", 1)]);
            choose(&mut t, P0, &[src]);
            run(&mut t, P0, s, "tap target", &[ob(theirs)]);
            assert!(is_tapped(&t, theirs), "or a creature");
            no_counters(&t, &[src]);
            has_counters(&t, theirs, &[("+1/+1", 1)]);
            assert!(!is_tapped(&t, land));
        }),
        ("Myojin of Life's Web", || {
            // "Remove a divinity counter from Myojin of Life's Web: Put any number of
            // creature cards from your hand onto the battlefield."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myojin of Life's Web");
            let hand = in_hand(
                &mut t,
                P0,
                &["Grizzly Bears", "Hill Giant", "Craw Wurm", "Bonesplitter"],
            );
            assert!(
                refused(&mut t, P0, s, "any number", &[]),
                "no divinity counter"
            );
            add_counters(&mut t, s, "divinity", 1);
            choose(&mut t, P0, &hand[..2]);
            run(&mut t, P0, s, "any number", &[]);
            last_offers(&t, &hand[..3], &[hand[3]]);
            assert_eq!(choice_bounds(&t, hand[0]).0, 0, "any number: none too");
            assert!(t.on_battlefield(t.g.current(hand[0])));
            assert!(t.on_battlefield(t.g.current(hand[1])));
            assert!(now_in(&t, hand[2], Zone::Hand(P0)), "the ones chosen");
            assert!(now_in(&t, hand[3], Zone::Hand(P0)));
            no_counters(&t, &[s]);
        }),
        ("Reaping Willow", || {
            // "{1}{W/B}, Remove two counters from this creature: Return target creature
            // card with mana value 3 or less from your graveyard to the battlefield.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Reaping Willow", "-1/-1", 1);
            pay(&mut t, P0, "1W");
            let c3 = t.graveyard(P0, "Centaur Courser");
            let c4 = t.graveyard(P0, "Hill Giant");
            let shock = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "return target", &[ob(c3)]),
                "one counter"
            );
            add_counters(&mut t, s, "+1/+1", 1);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "return target", &[ob(c3)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[s]);
            run(&mut t, P0, s, "return target", &[ob(c3)]);
            offers(&t, P0, &[c3], &[c4, shock, theirs]);
            assert!(t.on_battlefield(t.g.current(c3)));
            no_counters(&t, &[s]);
            assert!(now_in(&t, c4, Zone::Graveyard(P0)));
        }),
        ("Trigon of Corruption", || {
            // "{2}, {T}, Remove a charge counter from this artifact: Put a -1/-1 counter on
            // target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Trigon of Corruption");
            pay(&mut t, P0, "2");
            let g = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Bonesplitter");
            assert!(
                refused(&mut t, P0, s, "-1/-1", &[ob(g)]),
                "no charge counter"
            );
            add_counters(&mut t, s, "charge", 3);
            run(&mut t, P0, s, "-1/-1", &[ob(g)]);
            offers(&t, P0, &[g], &[ring]);
            has_counters(&t, g, &[("-1/-1", 1)]);
            assert_eq!(t.pt(g), (2, 2));
            has_counters(&t, s, &[("charge", 2)]);
            no_counters(&t, &[ring]);
        }),
        ("Hoarder's Overflow", || {
            // "{1}{R}, Sacrifice this enchantment: Discard your hand, then draw cards equal
            // to the number of stash counters on this enchantment."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Hoarder's Overflow", "stash", 3);
            pay(&mut t, P0, "1R");
            let hand = in_hand(&mut t, P0, &["Shock", "Opt"]);
            let theirs = t.hand(P1, "Opt");
            run(&mut t, P0, s, "discard your hand", &[]);
            all_in(&t, &hand, Zone::Graveyard(P0));
            assert!(now_in(&t, theirs, Zone::Hand(P1)));
            hands(&t, &[3, 1]);
            assert!(!t.on_battlefield(s));
        }),
        ("Stocking the Pantry", || {
            // "{2}, Remove a supply counter from this enchantment: Draw a card."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Stocking the Pantry", "+1/+1", 1);
            pay(&mut t, P0, "2");
            assert!(refused(&mut t, P0, s, "draw", &[]), "no supply counter");
            add_counters(&mut t, s, "supply", 1);
            run(&mut t, P0, s, "draw", &[]);
            hands(&t, &[1, 0]);
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2c_counters_with_sacrifice_and_other_costs() {
    cr!("602.2", "118.3", "122.1", "701.21a");
    let rows: &[Row] = &[
        ("Novice Dissector", || {
            // "{1}, Sacrifice another creature: Put a +1/+1 counter on target creature.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Novice Dissector");
            pay(&mut t, P0, "1");
            let ring = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let their_ring = t.battlefield(P1, "Bonesplitter");
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[ob(theirs)]),
                "no other creature to sacrifice"
            );
            let fodder = t.battlefield(P0, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(refused_paying(
                &mut t,
                P0,
                s,
                "+1/+1",
                &[ob(theirs)],
                &[fodder]
            ));
            p0_main(&mut t);
            choose(&mut t, P0, &[fodder]);
            run(&mut t, P0, s, "+1/+1", &[ob(theirs)]);
            chose_among(&t, fodder, &[fodder], &[s, ring]);
            offers(&t, P0, &[theirs, s], &[their_ring, ring]);
            has_counters(&t, theirs, &[("+1/+1", 1)]);
            no_counters(&t, &[s]);
            assert!(!t.on_battlefield(fodder));
        }),
        ("Bristling Hydra", || {
            // "Pay {E}{E}{E}: Put a +1/+1 counter on this creature. It gains hexproof until
            // end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bristling Hydra");
            set_energy(&mut t, P0, 2);
            set_energy(&mut t, P1, 3);
            assert!(refused(&mut t, P0, s, "hexproof", &[]), "only two energy");
            set_energy(&mut t, P0, 4);
            run(&mut t, P0, s, "hexproof", &[]);
            assert_eq!((energy(&t, P0), energy(&t, P1)), (1, 3));
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (5, 4));
            assert!(t.obj_now(s).has_keyword(K::Hexproof));
            next_turn(&mut t);
            assert!(!t.obj_now(s).has_keyword(K::Hexproof), "until end of turn");
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Spike Tiller", || {
            // "{2}, Remove a +1/+1 counter from this creature: Target land becomes a 2/2
            // creature that's still a land. Put a +1/+1 counter on it."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Spike Tiller", "+1/+1", 3);
            pay(&mut t, P0, "2");
            let land = t.battlefield(P1, "Forest");
            let bear = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "target land becomes", &[ob(land)]);
            offers(&t, P0, &[land], &[bear]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            has_counters(&t, land, &[("+1/+1", 1)]);
            let o = t.obj_now(land);
            assert!(o.chars.is(CardType::Land) && o.chars.is_creature());
            assert!(o.chars.has_subtype("Forest"));
            assert_eq!(t.pt(land), (3, 3), "a 2/2 with a +1/+1 counter");
            next_turn(&mut t);
            assert!(t.obj_now(land).chars.is_creature(), "no duration");
            no_counters(&t, &[bear]);
        }),
        ("Mirkwood", || {
            // "{2}{B}{G}, {T}, Sacrifice this land: Put two +1/+1 counters on target Bear,
            // Spider, or Wolf you control. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mirkwood");
            pay(&mut t, P0, "2BG");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let spider = t.battlefield(P0, "Hitchclaw Recluse");
            let wolf = t.battlefield(P0, "Watchwolf");
            let giant = t.battlefield(P0, "Hill Giant");
            let their_bear = t.battlefield(P1, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "bear, spider", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "bear, spider", &[ob(spider)]);
            offers(&t, P0, &[bear, spider, wolf], &[giant, their_bear]);
            has_counters(&t, spider, &[("+1/+1", 2)]);
            assert_eq!(t.pt(spider), (3, 6));
            no_counters(&t, &[bear, wolf, giant, their_bear]);
            assert!(!t.on_battlefield(s), "sacrificed");
        }),
        ("Oko, the Trickster", || {
            // "+1: Put two +1/+1 counters on up to one target creature you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Oko, the Trickster");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "+1:", &[ob(bear)]);
            offers(&t, P0, &[bear], &[theirs]);
            has_counters(&t, bear, &[("+1/+1", 2)]);
            assert_eq!(t.counters(s, "loyalty"), 5);
            no_counters(&t, &[theirs]);
            // Up to one: none.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Oko, the Trickster");
            let bear = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[]);
            run(&mut t, P0, s, "+1:", &[]);
            assert_eq!(t.counters(s, "loyalty"), 5);
            no_counters(&t, &[bear]);
        }),
        ("She-Hulk, Jennifer Walters", || {
            // "{2}{R}, Sacrifice a land: Draw a card and put a +1/+1 counter on She-Hulk."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "She-Hulk, Jennifer Walters");
            pay(&mut t, P0, "2R");
            let land = t.battlefield(P0, "Forest");
            let ring = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Forest");
            choose(&mut t, P0, &[land]);
            run(&mut t, P0, s, "draw a card", &[]);
            assert!(choice_offering(&t, land)
                .iter()
                .all(|e| *e != ob(ring) && *e != ob(theirs)));
            assert!(!t.on_battlefield(land));
            hands(&t, &[1, 0]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (5, 5));
        }),
        ("Mondrak, Glory Dominus", || {
            // "{1}{W/P}{W/P}, Sacrifice two other artifacts and/or creatures: Put an
            // indestructible counter on Mondrak."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mondrak, Glory Dominus");
            pay(&mut t, P0, "1WW");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bear = t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "indestructible", &[]),
                "only one other"
            );
            let ring = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[bear, ring]);
            run(&mut t, P0, s, "indestructible", &[]);
            chose_among(&t, bear, &[bear, ring], &[s, land, theirs]);
            assert!(!t.on_battlefield(bear) && !t.on_battlefield(ring));
            has_counters(&t, s, &[("indestructible", 1)]);
            assert!(t.obj_now(s).has_keyword(K::Indestructible));
            lives(&t, &[20, 20]);
        }),
        ("Mushroom Watchdogs", || {
            // "Sacrifice a Food: Put a +1/+1 counter on this creature. It gains vigilance
            // until end of turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mushroom Watchdogs");
            let tr = predef(&mut t, P0, "Treasure");
            assert!(
                refused(&mut t, P0, s, "vigilance", &[]),
                "a Treasure isn't a Food"
            );
            let food = predef(&mut t, P0, "Food");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "vigilance", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[food]);
            run(&mut t, P0, s, "vigilance", &[]);
            assert!(!t.on_battlefield(food) && t.on_battlefield(tr));
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (3, 3));
            assert!(t.obj_now(s).has_keyword(K::Vigilance));
            next_turn(&mut t);
            assert!(!t.obj_now(s).has_keyword(K::Vigilance), "until end of turn");
        }),
        ("Krovikan Plague", || {
            // "Tap enchanted creature: This Aura deals 1 damage to any target. Put a -0/-1
            // counter on enchanted creature. Activate only if enchanted creature is
            // untapped."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Krovikan Plague");
            let g = t.battlefield(P0, "Hill Giant");
            attach(&mut t, s, g);
            run(&mut t, P0, s, "deals 1 damage", &[pl(P1)]);
            lives(&t, &[20, 19]);
            assert!(is_tapped(&t, g));
            has_counters(&t, g, &[("-0/-1", 1)]);
            assert_eq!(t.pt(g), (3, 2));
            assert!(
                refused(&mut t, P0, s, "deals 1 damage", &[pl(P1)]),
                "the creature is tapped"
            );
        }),
        ("The Monumental Facade", || {
            // "{T}, Remove an oil counter from this land: Put an oil counter on target
            // artifact or creature you control. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "The Monumental Facade", "oil", 2);
            let ring = t.battlefield(P0, "Bonesplitter");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "oil counter on target", &[ob(ring)]));
            p0_main(&mut t);
            run(&mut t, P0, s, "oil counter on target", &[ob(ring)]);
            offers(&t, P0, &[ring, bear], &[land, theirs]);
            has_counters(&t, ring, &[("oil", 1)]);
            has_counters(&t, s, &[("oil", 1)]);
            p0_next_main(&mut t);
            run(&mut t, P0, s, "oil counter on target", &[ob(bear)]);
            has_counters(&t, bear, &[("oil", 1)]);
            no_counters(&t, &[s, land, theirs]);
            assert!(refused(&mut t, P0, s, "oil counter on target", &[ob(ring)]));
        }),
        ("Ozolith, the Shattered Spire", || {
            // "{1}{G}, {T}: Put a +1/+1 counter on target artifact or creature you control.
            // Activate only as a sorcery." (Its first ability makes it two.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ozolith, the Shattered Spire");
            pay(&mut t, P0, "1G1G");
            let ring = t.battlefield(P0, "Bonesplitter");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let land = t.battlefield(P0, "Plains");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(refused(
                &mut t,
                P0,
                s,
                "+1/+1 counter on target",
                &[ob(ring)]
            ));
            p0_main(&mut t);
            run(&mut t, P0, s, "+1/+1 counter on target", &[ob(ring)]);
            offers(&t, P0, &[ring, bear], &[land, theirs]);
            has_counters(&t, ring, &[("+1/+1", 2)]);
            p0_next_main(&mut t);
            run(&mut t, P0, s, "+1/+1 counter on target", &[ob(bear)]);
            has_counters(&t, bear, &[("+1/+1", 2)]);
            assert_eq!(t.pt(bear), (4, 4));
            no_counters(&t, &[s, land, theirs]);
        }),
        ("Deepwood Denizen", || {
            // "{5}{G}, {T}: Draw a card. This ability costs {1} less to activate for each
            // +1/+1 counter on creatures you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Deepwood Denizen");
            with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 2);
            with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 3);
            with_counters(&mut t, P0, "Bonesplitter", "+1/+1", 3);
            pay(&mut t, P0, "2G");
            assert!(
                refused(&mut t, P0, s, "draw", &[]),
                "{{3}}{{G}}: three needed"
            );
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "draw", &[]);
            assert_eq!(untapped_lands(&t, P0), 0);
            hands(&t, &[1, 0]);
        }),
        ("Goblin Razerunners", || {
            // "{1}{R}, Sacrifice a land: Put a +1/+1 counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Razerunners");
            pay(&mut t, P0, "1R");
            let land = t.battlefield(P0, "Forest");
            let ring = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Forest");
            choose(&mut t, P0, &[land]);
            run(&mut t, P0, s, "+1/+1", &[]);
            chose_among(&t, land, &[land], &[ring, theirs, s]);
            assert!(!t.on_battlefield(land));
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (4, 5));
        }),
        ("Unspeakable Symbol", || {
            // "Pay 3 life: Put a +1/+1 counter on target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Unspeakable Symbol");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P1, "Bonesplitter");
            run(&mut t, P0, s, "+1/+1", &[ob(bear)]);
            offers(&t, P0, &[bear], &[ring]);
            lives(&t, &[17, 20]);
            has_counters(&t, bear, &[("+1/+1", 1)]);
            no_counters(&t, &[ring]);
        }),
        ("Zopandrel, Hunger Dominus", || {
            // "{G/P}{G/P}, Sacrifice two other creatures: Put an indestructible counter on
            // Zopandrel."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zopandrel, Hunger Dominus");
            pay(&mut t, P0, "GG");
            let ring = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let a = t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "indestructible", &[]),
                "one other creature"
            );
            let b = t.battlefield(P0, "Hill Giant");
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "indestructible", &[]);
            chose_among(&t, a, &[a, b], &[s, ring, theirs]);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b) && t.on_battlefield(ring));
            has_counters(&t, s, &[("indestructible", 1)]);
            assert!(t.obj_now(s).has_keyword(K::Indestructible));
        }),
        ("Goliath, Mass Manipulator", || {
            // "Power-up — {4}{G}: Put two +1/+1 counters on Goliath. Then draw a card for
            // each creature you control with power 4 or greater."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goliath, Mass Manipulator");
            old(&mut t, s);
            pay(&mut t, P0, "4G");
            t.battlefield(P0, "Thornhide Wolves");
            t.battlefield(P0, "Centaur Courser");
            t.battlefield(P1, "Craw Wurm");
            run(&mut t, P0, s, "power-up", &[]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            assert_eq!(t.pt(s), (4, 4));
            hands(&t, &[2, 0]);
            pay(&mut t, P0, "4G");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
        }),
    ];
    run_rows(rows);
}

/// Activates `src`'s ability containing `text` targeting `target` (its cost payable),
/// checking the choice offered `target` and none of `decoys` and that `target` gains `kws`
/// until end of turn.
fn grants(
    t: &mut TestGame,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    decoys: &[ObjectId],
    kws: &[K],
) {
    pump_target(t, P0, src, text, target, decoys, (0, 0), kws);
}

#[test]
fn vg2c_grants_to_creatures_with_counters() {
    cr!("602.2", "122.1", "611.2a");
    let rows: &[Row] = &[
        ("Aquastrand Spider", || {
            // "{G}: Target creature with a +1/+1 counter on it gains reach until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Aquastrand Spider", "+1/+1", 2);
            pay(&mut t, P0, "G");
            let c = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            let none = t.battlefield(P0, "Hill Giant");
            let minus = with_counters(&mut t, P0, "Craw Wurm", "-1/-1", 1);
            grants(&mut t, s, "reach", c, &[none, minus], &[K::Reach]);
        }),
        ("Steppe Glider", || {
            // "{1}{W}: Target creature with a +1/+1 counter on it gains flying and
            // vigilance until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Steppe Glider");
            pay(&mut t, P0, "1W");
            let c = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            let none = t.battlefield(P0, "Hill Giant");
            let minus = with_counters(&mut t, P0, "Craw Wurm", "-1/-1", 1);
            grants(
                &mut t,
                s,
                "flying and vigilance",
                c,
                &[none, minus, s],
                &[K::Flying, K::Vigilance],
            );
        }),
        ("Cytospawn Shambler", || {
            // "{G}: Target creature with a +1/+1 counter on it gains trample until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Cytospawn Shambler", "+1/+1", 6);
            pay(&mut t, P0, "G");
            let c = with_counters(&mut t, P1, "Grizzly Bears", "+1/+1", 1);
            let none = t.battlefield(P0, "Hill Giant");
            let minus = with_counters(&mut t, P0, "Craw Wurm", "-1/-1", 1);
            grants(&mut t, s, "trample", c, &[none, minus], &[K::Trample]);
        }),
        ("Helium Squirter", || {
            // "{1}: Target creature with a +1/+1 counter on it gains flying until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Helium Squirter", "+1/+1", 3);
            pay(&mut t, P0, "1");
            let c = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            let none = t.battlefield(P0, "Hill Giant");
            let minus = with_counters(&mut t, P0, "Craw Wurm", "-1/-1", 1);
            grants(&mut t, s, "flying", c, &[none, minus], &[K::Flying]);
        }),
        ("Plaxcaster Frogling", || {
            // "{2}: Target creature with a +1/+1 counter on it gains shroud until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Plaxcaster Frogling", "+1/+1", 3);
            pay(&mut t, P0, "2");
            let c = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            let none = t.battlefield(P0, "Hill Giant");
            let minus = with_counters(&mut t, P0, "Craw Wurm", "-1/-1", 1);
            grants(&mut t, s, "shroud", c, &[none, minus], &[K::Shroud]);
        }),
        ("Hidden Hideout", || {
            // "{2}, {T}: Target creature you control with a counter on it gains lifelink
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hidden Hideout");
            pay(&mut t, P0, "2");
            let c = with_counters(&mut t, P0, "Hill Giant", "-1/-1", 1);
            let none = t.battlefield(P0, "Grizzly Bears");
            let theirs = with_counters(&mut t, P1, "Craw Wurm", "+1/+1", 1);
            grants(&mut t, s, "lifelink", c, &[none, theirs], &[K::Lifelink]);
        }),
        ("Assassin Den", || {
            // "{3}{U}: Put a +1/+1 counter on target creature you control. It can't be
            // blocked this turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Assassin Den");
            pay(&mut t, P0, "3U3U");
            let c = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let blocker = t.battlefield(P1, "Hill Giant");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "can't be blocked", &[ob(c)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "can't be blocked", &[ob(c)]);
            offers(&t, P0, &[c, s], &[theirs]);
            has_counters(&t, c, &[("+1/+1", 1)]);
            attacking(&mut t, &[c]);
            assert!(!can_block(&mut t, blocker, c), "can't be blocked");
            p0_next_main(&mut t);
            attacking(&mut t, &[c]);
            assert!(can_block(&mut t, blocker, c), "this turn only");
            has_counters(&t, c, &[("+1/+1", 1)]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2c_counters_misc() {
    cr!("602.2", "122.1", "118.3");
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
        }),
    ];
    run_rows(rows);
}
