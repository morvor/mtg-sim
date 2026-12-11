//! verified-gap-2 (chunk D): activated abilities that return their own permanent (or the
//! permanent it enchants) to its owner's hand, delayed returns, and costs that return
//! lands or creatures to their owners' hands. Each row checks every returned object is in
//! its OWNER's hand (a land or creature controlled but not owned by the activating player
//! where it's "owner's"), each cost's filter and each restriction.

use super::vg2d_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// For "Return a land you control to its owner's hand" costs: P0's Island, a Forest P1
/// owns and P0 controls, P0's Grizzly Bears and P1's Island (the decoys).
fn land_cost(t: &mut TestGame) -> (ObjectId, ObjectId, ObjectId, ObjectId) {
    let own = t.battlefield(P0, "Island");
    let stolen = owned_by(t, P1, P0, "Forest");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Island");
    (own, stolen, bear, theirs)
}

/// Checks the land cost was paid with `stolen` (P1's), chosen among P0's lands only.
fn paid_land(t: &TestGame, own: ObjectId, stolen: ObjectId, bear: ObjectId, theirs: ObjectId) {
    chose_among(t, stolen, &[own, stolen], &[bear, theirs]);
    in_hand_of(t, stolen, P1);
    kept(t, &[own, bear, theirs]);
}

#[test]
fn vg2d_bounce_self() {
    cr!("602.2", "400.7");
    let rows: &[Row] = &[
        ("Neurok Prodigy", || {
            // "Discard an artifact card: Return this creature to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Neurok Prodigy");
            let bolt = t.hand(P0, "Lightning Bolt");
            assert!(
                refused(&mut t, P0, s, "return ~", &[]),
                "no artifact card in hand"
            );
            let stone = t.hand(P0, "Mind Stone");
            run(&mut t, P0, s, "return ~", &[]);
            in_hand_of(&t, s, P0);
            in_yard(&t, stone, P0);
            in_hand_of(&t, bolt, P0);
        }),
        ("Quicksilver Wall", || {
            // "{4}: Return this creature to its owner's hand. Any player may activate this
            // ability." P1 activates it.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Quicksilver Wall");
            pay(&mut t, P1, "4");
            run(&mut t, P1, s, "return ~", &[]);
            in_hand_of(&t, s, P0);
            assert_eq!(untapped_lands(&t, P1), 0, "P1 paid");
        }),
        ("Aethertide Whale", || {
            // "Pay {E}{E}{E}{E}: Return this creature to its owner's hand."
            ruling!(
                "Aethertide Whale",
                "You can't pay more energy counters than you have."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aethertide Whale");
            set_energy(&mut t, P0, 3);
            set_energy(&mut t, P1, 4);
            assert!(refused(&mut t, P0, s, "return ~", &[]), "three energy");
            set_energy(&mut t, P0, 6);
            run(&mut t, P0, s, "return ~", &[]);
            in_hand_of(&t, s, P0);
            assert_eq!((energy(&t, P0), energy(&t, P1)), (2, 4));
        }),
        ("Leashling", || {
            // "Put a card from your hand on top of your library: Return this creature to
            // its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Leashling");
            assert!(refused(&mut t, P0, s, "return ~", &[]), "no card in hand");
            let bolt = t.hand(P0, "Lightning Bolt");
            run(&mut t, P0, s, "return ~", &[]);
            in_hand_of(&t, s, P0);
            assert_eq!(t.zone(bolt), Zone::Library(P0));
            assert_eq!(top_n(&t, P0, 1), vec![t.g.current(bolt)], "on top");
        }),
        ("Stormwatch Eagle", || {
            // "Sacrifice a land: Return this creature to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stormwatch Eagle");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Forest");
            assert!(refused(&mut t, P0, s, "return ~", &[]), "no land");
            let land = t.battlefield(P0, "Island");
            choose(&mut t, P0, &[land]);
            run(&mut t, P0, s, "return ~", &[]);
            chose_among(&t, land, &[land], &[bear, theirs, s]);
            in_hand_of(&t, s, P0);
            in_yard(&t, land, P0);
        }),
        ("Pearl Lake Ancient", || {
            // "Return three lands you control to their owner's hand: Return this creature
            // to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pearl Lake Ancient");
            let (own, stolen, bear, theirs) = land_cost(&mut t);
            choose(&mut t, P0, &[own, stolen]);
            assert!(refused(&mut t, P0, s, "return ~", &[]), "two lands");
            let third = t.battlefield(P0, "Plains");
            choose(&mut t, P0, &[own, stolen, third]);
            run(&mut t, P0, s, "return ~", &[]);
            chose_among(&t, own, &[own, stolen, third], &[bear, theirs]);
            in_hand_of(&t, s, P0);
            in_hand_of(&t, own, P0);
            in_hand_of(&t, stolen, P1);
            in_hand_of(&t, third, P0);
            kept(&t, &[bear, theirs]);
        }),
        ("Viashino Sandswimmer", || {
            // "{R}: Flip a coin. If you win the flip, return this creature to its owner's
            // hand. If you lose the flip, sacrifice this creature."
            for win in [true, false] {
                let mut t = TestGame::new(2);
                let s = owned_by(&mut t, P1, P0, "Viashino Sandswimmer");
                pay(&mut t, P0, "R");
                coin(&mut t, win);
                run(&mut t, P0, s, "flip a coin", &[]);
                if win {
                    in_hand_of(&t, s, P1);
                } else {
                    in_yard(&t, s, P1);
                }
            }
        }),
        ("Cyclopean Snare", || {
            // "{3}, {T}: Tap target creature, then return this artifact to its owner's
            // hand."
            let mut t = TestGame::new(2);
            let s = owned_by(&mut t, P1, P0, "Cyclopean Snare");
            pay(&mut t, P0, "3");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "tap target creature", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            t.resolve_all();
            assert!(is_tapped(&t, bear));
            assert!(!is_tapped(&t, stone));
            in_hand_of(&t, s, P1);
        }),
        ("Snow Hound", || {
            // "{1}, {T}: Return this creature and target green or blue creature you
            // control to their owner's hand." Each color in its own game.
            for blue in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Snow Hound");
                pay(&mut t, P0, "1");
                let green = owned_by(&mut t, P1, P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Coral Merfolk");
                let white = t.battlefield(P0, "Savannah Lions");
                let theirs = t.battlefield(P1, "Grizzly Bears");
                let exploration = t.battlefield(P0, "Exploration");
                let (target, also) = if blue { (b, green) } else { (green, b) };
                act(&mut t, P0, s, "green or blue", &[ob(target)]).expect("activating");
                offers(&t, P0, &[target, also], &[white, theirs, s, exploration]);
                t.resolve_all();
                in_hand_of(&t, s, P0);
                in_hand_of(&t, target, owner(&t, target));
                kept(&t, &[also, white, theirs]);
            }
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_bounce_enchanted() {
    cr!("602.2", "400.7", "704.5m");
    let rows: &[Row] = &[
        ("Sun Clasp", || {
            // "{W}: Return enchanted creature to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sun Clasp");
            pay(&mut t, P0, "W");
            let bear = t.battlefield(P1, "Grizzly Bears");
            attach(&mut t, s, bear);
            let other = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "enchanted creature", &[]);
            in_hand_of(&t, bear, P1);
            in_yard(&t, s, P0);
            kept(&t, &[other]);
        }),
        ("Phantom Wings", || {
            // "Sacrifice this Aura: Return enchanted creature to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Phantom Wings");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            attach(&mut t, s, bear);
            let other = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "enchanted creature", &[]);
            in_hand_of(&t, bear, P1);
            in_yard(&t, s, P0);
            kept(&t, &[other]);
        }),
        ("Disappear", || {
            // "{U}: Return enchanted creature and this Aura to their owners' hands."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Disappear");
            pay(&mut t, P0, "U");
            let bear = t.battlefield(P1, "Grizzly Bears");
            attach(&mut t, s, bear);
            let other = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "enchanted creature", &[]);
            in_hand_of(&t, bear, P1);
            in_hand_of(&t, s, P0);
            kept(&t, &[other]);
        }),
        ("Scarab of the Unseen", || {
            // "{T}, Sacrifice this artifact: Return all Auras attached to target permanent
            // you own to their owners' hands. Draw a card at the beginning of the next
            // turn's upkeep."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scarab of the Unseen");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let pac = t.battlefield(P1, "Pacifism");
            attach(&mut t, pac, bear);
            let rancor = t.battlefield(P0, "Rancor");
            attach(&mut t, rancor, bear);
            let stolen = owned_by(&mut t, P1, P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let pac2 = t.battlefield(P1, "Pacifism");
            attach(&mut t, pac2, other);
            act(&mut t, P0, s, "you own", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear, other], &[stolen, theirs]);
            t.resolve_all();
            in_hand_of(&t, pac, P1);
            in_hand_of(&t, rancor, P0);
            kept(&t, &[bear, pac2, other]);
            hands(&t, &[1, 1]);
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            hands(&t, &[2, 1]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_bounce_later_and_put_onto_battlefield() {
    cr!("602.2", "400.7", "603.7a");
    let rows: &[Row] = &[
        ("Dragon Mask", || {
            // "{3}, {T}: Target creature you control gets +2/+2 until end of turn. Return
            // it to its owner's hand at the beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dragon Mask");
            pay(&mut t, P0, "3");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "+2/+2", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[theirs, stone, s]);
            t.resolve_all();
            assert_eq!(t.pt(bear), (4, 4));
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            kept(&t, &[bear]);
            to_end_step(&mut t);
            in_hand_of(&t, bear, P1);
            kept(&t, &[theirs]);
        }),
        ("Urban Retreat", || {
            // "This land enters tapped." / "{2}, Return a tapped creature you control to
            // its owner's hand: Put this card from your hand onto the battlefield.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Urban Retreat");
            pay(&mut t, P0, "2");
            let tapped = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let untapped = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            tap_all(&mut t, &[tapped, theirs]);
            p1_turn(&mut t);
            choose(&mut t, P0, &[tapped]);
            assert!(
                refused(&mut t, P0, s, "onto the battlefield", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[tapped]);
            run(&mut t, P0, s, "onto the battlefield", &[]);
            chose_among(&t, tapped, &[tapped], &[untapped, theirs]);
            in_hand_of(&t, tapped, P1);
            assert!(t.on_battlefield(s));
            assert_eq!(t.obj_now(s).controller, P0);
            assert!(is_tapped(&t, s), "it enters tapped");
            kept(&t, &[untapped, theirs]);
        }),
        ("Living Twister", || {
            // "{G}: Return a tapped land you control to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Living Twister");
            t.g.player_mut(P0)
                .mana_pool
                .add(mtg_engine::mana::Mana::new(mtg_engine::mana::ManaType::G));
            let stolen = owned_by(&mut t, P1, P0, "Island");
            let untapped = t.battlefield(P0, "Plains");
            let theirs = t.battlefield(P1, "Island");
            let bear = t.battlefield(P0, "Grizzly Bears");
            tap_all(&mut t, &[stolen, theirs, bear]);
            choose(&mut t, P0, &[stolen]);
            run(&mut t, P0, s, "tapped land", &[]);
            chose_among(&t, stolen, &[stolen], &[untapped, theirs, bear]);
            in_hand_of(&t, stolen, P1);
            kept(&t, &[untapped, theirs, bear]);
        }),
        ("Rootha, Mercurial Artist", || {
            // "{2}, Return Rootha to its owner's hand: Copy target instant or sorcery
            // spell you control. You may choose new targets for the copy."
            ruling!(
                "Rootha, Mercurial Artist",
                "Rootha, Mercurial Artist's ability must have a target to be activated."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rootha, Mercurial Artist");
            pay(&mut t, P0, "2R");
            assert!(
                refused(&mut t, P0, s, "copy target", &[]),
                "no spell to target"
            );
            kept(&t, &[s]);
            pay(&mut t, P1, "R");
            let theirs = t.hand(P1, "Lightning Bolt");
            t.g.turn.priority = Some(P1);
            let theirs = t.cast_with(P1, theirs, &[pl(P0)]).expect("P1's Bolt");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let bolt = t.hand(P0, "Lightning Bolt");
            let bolt = t.cast_with(P0, bolt, &[pl(P1)]).expect("P0's Bolt");
            act(&mut t, P0, s, "copy target", &[ob(bolt)]).expect("activating");
            let c = offered(&t, P0);
            assert!(c.contains(&ob(bolt)) && !c.contains(&ob(theirs)));
            in_hand_of(&t, s, P0);
            // The copy gets a new target: P1's Grizzly Bears.
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[ob(bear)]);
            t.resolve_all();
            in_yard(&t, bear, P1);
            lives(&t, &[17, 17]);
            // Declining: the copy keeps its target.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rootha, Mercurial Artist");
            pay(&mut t, P0, "2R");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let bolt = t.hand(P0, "Lightning Bolt");
            let bolt = t.cast_with(P0, bolt, &[pl(P1)]).expect("P0's Bolt");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "copy target", &[ob(bolt)]);
            kept(&t, &[bear]);
            lives(&t, &[20, 14]);
            // A sorcery spell, with P0's creature spell (flash) above it: only the sorcery
            // can be targeted.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rootha, Mercurial Artist");
            pay(&mut t, P0, "4R");
            let axe = t.hand(P0, "Lava Axe");
            let axe = t.cast_with(P0, axe, &[pl(P1)]).expect("P0's Lava Axe");
            pay(&mut t, P0, "1G");
            let viper = t.hand(P0, "Ambush Viper");
            let viper = t.cast_with(P0, viper, &[]).expect("P0's Ambush Viper");
            pay(&mut t, P0, "2");
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "copy target", &[ob(axe)]).expect("activating");
            let c = offered(&t, P0);
            assert!(c.contains(&ob(axe)), "the sorcery spell");
            assert!(!c.contains(&ob(viper)), "not a creature spell");
            t.resolve_all();
            lives(&t, &[20, 10]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_return_a_land_costs() {
    cr!("602.2", "118.3", "400.7");
    let rows: &[Row] = &[
        ("Soratami Seer", || {
            // "{4}, Return two lands you control to their owner's hand: Discard all the
            // cards in your hand, then draw that many cards." P1's land goes to P1's hand,
            // so P0 discards its card and its own returned land: two.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soratami Seer");
            colorless(&mut t, 4);
            let (own, stolen, bear, theirs) = land_cost(&mut t);
            let bolt = t.hand(P0, "Lightning Bolt");
            choose(&mut t, P0, &[own, stolen]);
            run(&mut t, P0, s, "discard all", &[]);
            chose_among(&t, stolen, &[own, stolen], &[bear, theirs]);
            in_hand_of(&t, stolen, P1);
            in_yard(&t, bolt, P0);
            in_yard(&t, own, P0);
            hands(&t, &[2, 1]);
            kept(&t, &[bear, theirs]);
        }),
        ("Oboro Breezecaller", || {
            // "{2}, Return a land you control to its owner's hand: Untap target land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Oboro Breezecaller");
            colorless(&mut t, 2);
            let (own, stolen, bear, theirs) = land_cost(&mut t);
            let target = t.battlefield(P0, "Plains");
            tap_all(&mut t, &[target, bear]);
            choose(&mut t, P0, &[stolen]);
            act(&mut t, P0, s, "untap target land", &[ob(target)]).expect("activating");
            offers(&t, P0, &[target, own, theirs], &[bear]);
            t.resolve_all();
            assert!(!is_tapped(&t, target));
            assert!(is_tapped(&t, bear));
            paid_land(&t, own, stolen, bear, theirs);
        }),
        ("Floodbringer", || {
            // "{2}, Return a land you control to its owner's hand: Tap target land."
            ruling!(
                "Floodbringer",
                "The land Floodbringer returns to its owner’s hand can be the targeted land."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Floodbringer");
            colorless(&mut t, 2);
            let (own, stolen, bear, theirs) = land_cost(&mut t);
            choose(&mut t, P0, &[stolen]);
            act(&mut t, P0, s, "tap target land", &[ob(theirs)]).expect("activating");
            offers(&t, P0, &[theirs, own, stolen], &[bear]);
            t.resolve_all();
            assert!(is_tapped(&t, theirs));
            assert!(!is_tapped(&t, own));
            paid_land(&t, own, stolen, bear, theirs);
            // The targeted land returned as the cost.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Floodbringer");
            colorless(&mut t, 2);
            let own = t.battlefield(P0, "Island");
            choose(&mut t, P0, &[own]);
            act(&mut t, P0, s, "tap target land", &[ob(own)]).expect("activating");
            t.resolve_all();
            in_hand_of(&t, own, P0);
        }),
        ("Soratami Mindsweeper", || {
            // "{2}, Return a land you control to its owner's hand: Target player mills
            // two cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soratami Mindsweeper");
            colorless(&mut t, 2);
            let (own, stolen, bear, theirs) = land_cost(&mut t);
            choose(&mut t, P0, &[stolen]);
            run(&mut t, P0, s, "mills two", &[pl(P1)]);
            yards(&t, &[0, 2]);
            libs(&t, &[30, 28]);
            paid_land(&t, own, stolen, bear, theirs);
        }),
        ("Soratami Cloudskater", || {
            // "{2}, Return a land you control to its owner's hand: Draw a card, then
            // discard a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soratami Cloudskater");
            colorless(&mut t, 2);
            // With no land of its own to return (P1's Island isn't P0's), it can't be paid.
            let theirs_first = t.battlefield(P1, "Island");
            t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "draw a card", &[]),
                "no land P0 controls to return"
            );
            kept(&t, &[theirs_first]);
            let (own, stolen, bear, theirs) = land_cost(&mut t);
            let bolt = t.hand(P0, "Lightning Bolt");
            choose(&mut t, P0, &[stolen]);
            choose(&mut t, P0, &[bolt]);
            run(&mut t, P0, s, "draw a card", &[]);
            in_yard(&t, bolt, P0);
            paid_land(&t, own, stolen, bear, theirs);
            libs(&t, &[29, 30]);
            assert_eq!(t.graveyard_size(P0), 1, "one card discarded");
            hands(&t, &[1, 1]);
        }),
        ("Soratami Rainshaper", || {
            // "{3}, Return a land you control to its owner's hand: Target creature you
            // control gains shroud until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soratami Rainshaper");
            colorless(&mut t, 3);
            let (own, stolen, bear, theirs) = land_cost(&mut t);
            let their_bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            choose(&mut t, P0, &[stolen]);
            act(&mut t, P0, s, "gains shroud", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear, s], &[their_bear, stone]);
            t.resolve_all();
            assert!(t.obj_now(bear).has_keyword(K::Shroud));
            assert!(!t.obj_now(their_bear).has_keyword(K::Shroud));
            paid_land(&t, own, stolen, bear, theirs);
            next_turn(&mut t);
            assert!(!t.obj_now(bear).has_keyword(K::Shroud), "until end of turn");
        }),
        ("Soratami Mirror-Guard", || {
            // "{2}, Return a land you control to its owner's hand: Target creature with
            // power 2 or less can't be blocked this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soratami Mirror-Guard");
            colorless(&mut t, 2);
            let (own, stolen, bear, theirs) = land_cost(&mut t);
            let giant = t.battlefield(P0, "Hill Giant");
            let blocker = t.battlefield(P1, "Wall of Wood");
            // An uncrewed Vehicle (printed 2/3) isn't a creature: no power (CR 208.3).
            let skiff = t.battlefield(P0, "Sky Skiff");
            choose(&mut t, P0, &[stolen]);
            act(&mut t, P0, s, "can't be blocked", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[giant, s, skiff]);
            t.resolve_all();
            paid_land(&t, own, stolen, bear, theirs);
            attacking(&mut t, &[bear, giant]);
            assert!(!can_block(&mut t, blocker, bear));
            assert!(can_block(&mut t, blocker, giant));
            p0_next_main(&mut t);
            attacking(&mut t, &[bear]);
            assert!(can_block(&mut t, blocker, bear), "this turn only");
        }),
    ];
    run_rows(rows);
}
