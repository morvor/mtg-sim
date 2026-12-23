//! Structure-coverage tests (item `verified-gap-5`): "As long as [condition], ~ gets ... and
//! has ..." — graveyard counts (threshold and creature cards), permanents, lands and cards
//! in hand, what happened this turn — each alone keeping a round-trip card from being
//! verified. Each case checks the condition false just short of its bound, true, and false
//! again, a decoy for every qualifier, and what a quoted ability or a restriction does.

use super::vg5_common::*;
use super::vg5_static_pumps::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use super::structure_activated_2::act;
use KeywordKind as K;

/// Six cards in P0's graveyard and seven in P1's.
fn six(t: &mut TestGame) {
    yard(t, P0, &["Forest"; 6]);
    yard(t, P1, &["Forest"; 7]);
}

#[test]
fn as_long_as_your_graveyard() {
    cr!("604.2", "611.3a", "613.4c");
    cases(&[
        // "Threshold — As long as there are seven or more cards in your graveyard, this
        // creature gets +3/+0 and attacks each combat if able."
        ("Otarian Juggernaut", |t, n| {
            cr!("508.1d");
            let c = t.battlefield(P0, n);
            threshold(t, c, (2, 3), (5, 3), &[]);
            // Below the threshold it may stay home.
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.life(P1), 20);
            assert!(!tapped(t, c));
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            t.graveyard(P0, "Forest");
            assert_eq!(pt(t, c), (5, 3));
            let bears = t.battlefield(P0, "Grizzly Bears");
            declare(t, &[]);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.life(P1), 15, "it attacks, though P0 declared nothing");
            assert!(tapped(t, c) && !tapped(t, bears));
        }),
        // "Threshold — As long as there are seven or more cards in your graveyard, this
        // creature gets +3/+3 and has "{R}: This creature gets +1/+0 until end of turn.""
        ("Fledgling Dragon", |t, n| {
            let c = t.battlefield(P0, n);
            threshold(t, c, (2, 2), (5, 5), &[]);
            assert_eq!(acts(t, c, "gets +1/+0"), 0, "six cards");
            let x = t.graveyard(P0, "Forest");
            assert_eq!(acts(t, c, "gets +1/+0"), 1);
            t.battlefield(P0, "Wastes");
            assert!(act(t, P0, c, "gets +1/+0", &[]).is_err(), "{{R}}");
            t.battlefield(P0, "Mountain");
            act(t, P0, c, "gets +1/+0", &[]).expect("the pump");
            t.resolve_all();
            assert_eq!(pt(t, c), (6, 5));
            gone(t, x);
            assert_eq!(pt(t, c), (3, 2), "the resolved pump stays");
            assert_eq!(acts(t, c, "gets +1/+0"), 0);
            after_turn(t);
            assert_eq!(pt(t, c), (2, 2), "until end of turn");
        }),
        // "Threshold — As long as there are seven or more cards in your graveyard, this
        // creature gets +1/+1 and has vigilance."
        ("Excavating Anurid", |t, n| {
            let c = t.battlefield(P0, n);
            threshold(t, c, (4, 4), (5, 5), &[K::Vigilance]);
        }),
        // "Threshold — As long as there are seven or more cards in your graveyard, this
        // creature gets +2/+2 and has "When this creature becomes the target of a spell or
        // ability, sacrifice it.""
        ("Boneshard Slasher", |t, n| {
            cr!("603.2", "701.21a");
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let priest = t.battlefield(P0, "Crimson Acolyte");
            threshold(t, c, (1, 1), (3, 3), &[]);
            t.battlefield(P0, "Plains");
            act(t, P0, priest, "gains protection", &[obj(c)]).unwrap();
            t.resolve_all();
            assert!(t.on_battlefield(c), "six cards: no trigger");
            t.graveyard(P0, "Forest");
            t.battlefield(P0, "Plains");
            act(t, P0, priest, "gains protection", &[obj(bears)]).unwrap();
            t.resolve_all();
            assert!(t.on_battlefield(c), "another creature's the target");
            t.battlefield(P0, "Plains");
            act(t, P0, priest, "gains protection", &[obj(c)]).unwrap();
            t.settle();
            assert_eq!(t.stack_len(), 2, "its trigger above the ability");
            t.resolve();
            assert!(t.in_graveyard(P0, n), "target of an ability: sacrificed");
            // A spell, an opponent's.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            six(t);
            t.graveyard(P0, "Forest");
            t.battlefield(P1, "Mountain");
            let s = t.hand(P1, "Shock");
            t.cast(P1, s).target(obj(c)).go();
            t.settle();
            assert_eq!(t.stack_len(), 2);
            t.resolve();
            assert!(t.in_graveyard(P0, n), "target of a spell: sacrificed");
        }),
        // "Threshold — As long as there are seven or more cards in your graveyard, this
        // creature has "When this creature enters, nonblack creatures get -2/-2 until end of
        // turn.""
        ("Gloomdrifter", |t, n| {
            cr!("603.6a", "611.2c", "514.2");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let black = t.battlefield(P1, "Gurmag Angler");
            let copter = t.battlefield(P1, "Smuggler's Copter");
            six(t);
            etb(t, P0, n);
            assert_eq!(pt(t, mine), (3, 3), "six cards: it has no trigger");
            assert_eq!(pt(t, theirs), (6, 4));
            t.graveyard(P0, "Forest");
            assert_eq!(pt(t, mine), (3, 3), "it entered before");
            let c = etb(t, P0, n);
            assert_eq!(pt(t, mine), (1, 1), "nonblack, any controller");
            assert_eq!(pt(t, theirs), (4, 2));
            assert_eq!(pt(t, black), (5, 5), "black");
            assert_eq!(pt(t, c), (2, 2), "black itself");
            crewed_later(t, copter);
            let later = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(pt(t, later), (2, 2), "not there as it resolved");
            after_turn(t);
            assert_eq!(pt(t, mine), (3, 3));
            assert_eq!(pt(t, theirs), (6, 4));
        }),
        // "As long as there are two or more creature cards in your graveyard, this creature
        // gets +2/+2 and is all creature types."
        ("Undercover Skrull", |t, n| {
            cr!("613.1d");
            let c = t.battlefield(P0, n);
            yard(t, P0, &["Grizzly Bears", "Forest", "Shock"]);
            yard(t, P1, &["Grizzly Bears", "Grizzly Bears"]);
            assert_eq!(pt(t, c), (1, 1), "one creature card in yours");
            assert!(!every_creature_type(t, c));
            let g = t.graveyard(P0, "Hill Giant");
            assert_eq!(pt(t, c), (3, 3));
            assert!(every_creature_type(t, c));
            let w = t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            assert!(!t.obj_now(w).chars.has_subtype("Goblin"), "only itself");
            assert!(t.obj_now(c).chars.has_subtype("Skrull"));
            gone(t, g);
            assert_eq!(pt(t, c), (1, 1), "one again");
            assert!(!every_creature_type(t, c));
            assert!(t.obj_now(c).chars.has_subtype("Skrull"));
        }),
    ]);
}

#[test]
fn as_long_as_you_control() {
    cr!("604.2", "611.3a", "613.4c");
    cases(&[
        // "As long as you control a legendary Samurai, this creature gets +1/+2 and has
        // vigilance."
        ("Konda's Hatamoto", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P0, "Devoted Retainer");
            t.battlefield(P1, "Tetsuo, Imperial Champion");
            let k = &[K::Vigilance];
            is(
                t,
                c,
                (1, 2),
                k,
                false,
                "a legendary Dog; a nonlegendary Samurai; an opponent's",
            );
            let s = t.battlefield(P0, "Tetsuo, Imperial Champion");
            is(t, c, (2, 4), k, true, "a legendary Samurai");
            alone(t, c);
            works(t, c, k);
            gone(t, s);
            is(t, c, (1, 2), k, false, "it left");
        }),
        // "As long as you control a token, this creature gets +2/+0."
        ("Briarbridge Tracker", |t, n| {
            let c = t.battlefield(P0, n);
            let wizard = t.battlefield(P0, "Fugitive Wizard");
            etb(t, P1, "Attended Knight");
            assert_eq!(all_tokens(t, P1).len(), 1);
            t.battlefield(P0, "Darksteel Relic");
            assert_eq!(pt(t, c), (2, 3), "an opponent's token");
            let other = etb(t, P0, n);
            let clue = assert_tokens(t, P0, 1, "Clue", None, &[], types::CardType::Artifact)[0];
            assert_eq!(pt(t, c), (4, 3), "a Clue is a token");
            assert_eq!(pt(t, other), (4, 3));
            assert_eq!(pt(t, wizard), (1, 1), "this creature");
            t.lands(P0, "Wastes", 2);
            act(t, P0, clue, "draw", &[]).expect("the Clue's ability");
            assert_eq!(pt(t, c), (2, 3), "no token left");
        }),
        // "As long as you control another multicolored permanent, this creature gets +1/+1 and
        // has deathtouch."
        ("Grixis Grimblade", |t, n| {
            cr!("105.2b");
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Sterling Grove");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Darksteel Relic");
            let k = &[K::Deathtouch];
            is(
                t,
                c,
                (2, 1),
                k,
                false,
                "itself; an opponent's; monocolored; colorless",
            );
            let m = t.battlefield(P0, "Sterling Grove");
            is(t, c, (3, 2), k, true, "a multicolored enchantment");
            alone(t, c);
            works(t, c, k);
            gone(t, m);
            is(t, c, (2, 1), k, false, "it left");
        }),
        // "As long as you control eight or more lands, this creature gets +1/+0 and can't be
        // blocked."
        ("Vortex Runner", |t, n| {
            let c = t.battlefield(P0, n);
            let giant = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.lands(P0, "Forest", 7);
            t.lands(P1, "Forest", 8);
            t.battlefield(P0, "Darksteel Relic");
            declared(t, &[c, giant]);
            assert_eq!(pt(t, c), (2, 3), "seven lands");
            assert!(t.g.can_block(b, c));
            let l = t.battlefield(P0, "Forest");
            assert_eq!(pt(t, c), (3, 3), "eight lands");
            alone(t, c);
            assert!(!t.g.can_block(b, c), "can't be blocked");
            assert!(t.g.can_block(b, giant), "only this creature");
            gone(t, l);
            assert_eq!(pt(t, c), (2, 3), "seven again");
            assert!(t.g.can_block(b, c));
        }),
        // "As long as you control eight or more lands, this creature gets +4/+4 and has
        // trample."
        ("Woodborn Behemoth", |t, n| {
            let c = t.battlefield(P0, n);
            t.lands(P0, "Forest", 7);
            t.lands(P1, "Forest", 8);
            t.battlefield(P0, "Darksteel Relic");
            let k = &[K::Trample];
            is(t, c, (4, 4), k, false, "seven lands");
            let l = t.battlefield(P0, "Dryad Arbor");
            is(t, c, (8, 8), k, true, "eight lands, one a creature");
            alone(t, c);
            works(t, c, k);
            gone(t, l);
            is(t, c, (4, 4), k, false, "seven again");
        }),
        // "As long as you control three or more Attractions, Spinnerette gets +2/+0 and has
        // menace."
        ("Spinnerette, Arachnobat", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Drop Tower");
            t.battlefield(P0, "Ferris Wheel");
            t.battlefield(P0, "Darksteel Relic");
            t.lands(P1, "Drop Tower", 3);
            let k = &[K::Menace];
            is(
                t,
                c,
                (2, 4),
                k,
                false,
                "two of yours, three of an opponent's",
            );
            let a = t.battlefield(P0, "Kiddie Coaster");
            is(t, c, (4, 4), k, true, "three Attractions");
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            works(t, c, k);
            gone(t, a);
            is(t, c, (2, 4), k, false, "two again");
        }),
        // "As long as it's your turn and you control four or more Mountains, this creature
        // gets +X/+0, where X is the number of Mountains you control."
        ("Sardian Cliffstomper", |t, n| {
            let c = t.battlefield(P0, n);
            t.lands(P0, "Mountain", 3);
            t.lands(P0, "Forest", 2);
            t.lands(P1, "Mountain", 4);
            assert_eq!(pt(t, c), (0, 4), "three Mountains of yours");
            let m = t.battlefield(P0, "Blood Crypt");
            assert_eq!(pt(t, c), (4, 4), "four, one of them nonbasic");
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            let x = t.battlefield(P0, "Mountain");
            assert_eq!(pt(t, c), (5, 4));
            after_turn(t);
            assert_eq!(pt(t, c), (0, 4), "not your turn");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(pt(t, c), (5, 4), "your turn again");
            gone(t, x);
            assert_eq!(pt(t, c), (4, 4));
            gone(t, m);
            assert_eq!(pt(t, c), (0, 4), "three again");
        }),
    ]);
}

#[test]
fn as_long_as_hand_or_this_turn() {
    cr!("604.2", "611.3a", "613.4c");
    cases(&[
        // "As long as another creature entered the battlefield under your control this turn,
        // this creature gets +2/+0."
        ("Bristlebane Outrider", |t, n| {
            let old = etb(t, P0, "Grizzly Bears");
            after_turn(t);
            assert!(t.on_battlefield(old));
            let c = etb(t, P0, n);
            etb(t, P1, "Grizzly Bears");
            etb(t, P0, "Darksteel Relic");
            assert_eq!(
                pt(t, c),
                (3, 5),
                "itself; an opponent's; an artifact; one last turn"
            );
            let b = etb(t, P0, "Grizzly Bears");
            assert_eq!(pt(t, c), (5, 5));
            alone(t, c);
            etb(t, P0, "Grizzly Bears");
            assert_eq!(pt(t, c), (5, 5), "a second doesn't matter");
            gone(t, b);
            assert_eq!(pt(t, c), (5, 5), "it did enter");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(pt(t, c), (3, 5), "another turn");
        }),
        // "Hellbent — As long as you have no cards in hand, this creature gets +1/+0 and has
        // "{B}: Regenerate this creature.""
        ("Gobhobbler Rats", |t, n| {
            cr!("701.19a");
            let c = t.battlefield(P0, n);
            let h = t.hand(P0, "Forest");
            assert_eq!(pt(t, c), (2, 2), "a card in your hand, none in P1's");
            assert_eq!(acts(t, c, "regenerate"), 0);
            gone(t, h);
            t.hand(P1, "Forest");
            assert_eq!(pt(t, c), (3, 2), "no cards in your hand");
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            assert_eq!(acts(t, c, "regenerate"), 1);
            t.battlefield(P0, "Wastes");
            assert!(act(t, P0, c, "regenerate", &[]).is_err(), "{{B}}");
            t.battlefield(P0, "Swamp");
            act(t, P0, c, "regenerate", &[]).expect("the ability");
            t.resolve_all();
            kill(t, c);
            assert!(t.on_battlefield(c) && tapped(t, c), "regenerated");
            t.hand(P0, "Forest");
            assert_eq!(pt(t, c), (2, 2), "a card in hand again");
            assert_eq!(acts(t, c, "regenerate"), 0);
            kill(t, c);
            assert!(!t.on_battlefield(c), "the shield was used up");
        }),
        // "As long as you have seven or more cards in hand, this creature gets +2/+1 and has
        // fear."
        ("Deathmask Nezumi", |t, n| {
            cr!("702.36b");
            let c = t.battlefield(P0, n);
            let green = t.battlefield(P1, "Grizzly Bears");
            let black = t.battlefield(P1, "Walking Corpse");
            let artifact = t.battlefield(P1, "Memnite");
            for _ in 0..6 {
                t.hand(P0, "Forest");
            }
            for _ in 0..7 {
                t.hand(P1, "Forest");
            }
            declared(t, &[c]);
            let k = &[K::Fear];
            is(t, c, (2, 2), k, false, "six cards, seven in P1's hand");
            assert!(t.g.can_block(green, c));
            let h = t.hand(P0, "Forest");
            is(t, c, (4, 3), k, true, "seven cards");
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            assert!(!t.g.can_block(green, c), "fear");
            assert!(t.g.can_block(black, c) && t.g.can_block(artifact, c));
            gone(t, h);
            is(t, c, (2, 2), k, false, "six again");
        }),
        // "As long as you've drawn two or more cards this turn, this creature gets +1/+0 and
        // has menace."
        ("Evangel of Synthesis", |t, n| {
            let c = t.battlefield(P0, n);
            let k = &[K::Menace];
            t.g.draw_cards(P0, 1);
            t.g.draw_cards(P1, 2);
            is(t, c, (2, 3), k, false, "one card; an opponent drew two");
            t.g.draw_cards(P0, 1);
            is(t, c, (3, 3), k, true, "two cards");
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            works(t, c, k);
            t.g.draw_cards(P0, 1);
            is(t, c, (3, 3), k, true, "no more for three");
            after_turn(t);
            is(t, c, (2, 3), k, false, "another turn");
            t.g.draw_cards(P0, 1);
            is(t, c, (2, 3), k, false, "one card this turn");
            t.g.draw_cards(P0, 1);
            is(t, c, (3, 3), k, true, "two, on an opponent's turn");
        }),
    ]);
}
