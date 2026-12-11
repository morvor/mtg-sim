//! Structure-coverage tests (item `verified-gap-3`): "When ~ dies, ..." triggered
//! abilities, each alone keeping a round-trip card from being verified. Each case puts its
//! card onto P0's battlefield, destroys it, and checks what the trigger did, with a decoy
//! for every target restriction (the candidates offered are checked).

use super::vg3_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// The candidates of the last target choice P0 was asked for.
fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

#[test]
fn dies_discard_mill_draw_and_library_payoffs() {
    cr!("603.6c", "700.4", "701.9a", "121.1");
    cases(&[
        // "When this creature dies, discard a card."
        ("Exiled Boggart", |t, n| {
            let keep = t.hand(P0, "Grizzly Bears");
            let toss = t.hand(P0, "Hill Giant");
            t.answer_choose(P0, &[obj(toss)]);
            dies(t, n);
            assert_eq!(t.zone(toss), Zone::Graveyard(P0));
            assert_eq!(t.zone(keep), Zone::Hand(P0));
        }),
        // "When this creature dies, each player discards a card."
        ("Serum Raker", |t, n| {
            t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Hill Giant");
            dies(t, n);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0));
            assert!(t.in_graveyard(P0, "Grizzly Bears") && t.in_graveyard(P1, "Hill Giant"));
        }),
        // "When this creature dies, target player discards a card."
        ("Rottenheart Ghoul", |t, n| {
            t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Hill Giant");
            t.answer_targets(P0, &[pl(P1)]);
            dies(t, n);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
            assert!(t.in_graveyard(P1, "Hill Giant"));
        }),
        // "When this creature dies, target opponent discards a card."
        ("Deadbridge Shaman", |t, n| {
            t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Hill Giant");
            t.hand(P1, "Grizzly Bears");
            dies(t, n);
            assert_eq!(offered(t), vec![pl(P1)], "an opponent");
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 1));
        }),
        // "When this creature dies, target opponent discards a card at random."
        ("Black Cat", |t, n| {
            t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Hill Giant");
            dies(t, n);
            assert_eq!(offered(t), vec![pl(P1)], "an opponent");
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
            assert!(t.in_graveyard(P1, "Hill Giant"));
        }),
        // "When this creature dies, each player discards their hand."
        ("Mindslicer", |t, n| {
            t.hand(P0, "Grizzly Bears");
            t.hand(P0, "Hill Giant");
            for _ in 0..3 {
                t.hand(P1, "Grizzly Bears");
            }
            dies(t, n);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0));
            assert_eq!(t.graveyard_size(P1), 3);
            assert_eq!(t.graveyard_size(P0), 3, "Mindslicer and two cards");
        }),
        // "When this creature dies, mill two cards, then draw a card."
        ("Aven Heartstabber", |t, n| {
            let lib = t.library_size(P0);
            dies(t, n);
            assert_eq!(t.library_size(P0), lib - 3);
            assert_eq!(t.graveyard_size(P0), 3, "itself and two milled cards");
            assert_eq!(t.hand_size(P0), 1);
        }),
        // "When this creature dies, you draw a card and you lose 1 life."
        ("Novice Occultist", |t, n| {
            dies(t, n);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!((t.life(P0), t.life(P1)), (19, 20));
        }),
        // "When this creature dies, you may draw a card. If you do, discard a card."
        ("Salvage Drone", |t, n| {
            let b = t.hand(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(b)]);
            dies(t, n);
            assert_eq!(t.hand_size(P0), 1, "drew one, discarded one");
            assert_eq!(t.zone(b), Zone::Graveyard(P0));
            // Declined: no draw, no discard.
            let mut t2 = TestGame::new(2);
            let b = t2.hand(P0, "Grizzly Bears");
            t2.answer_yes(P0, false);
            dies(&mut t2, n);
            assert_eq!(t2.hand_size(P0), 1);
            assert_eq!(t2.zone(b), Zone::Hand(P0));
            assert_eq!(t2.library_size(P0), 30);
        }),
        // "When this creature dies, scry 1 and create a Treasure token."
        ("Greedy Freebooter", |t, n| {
            dies(t, n);
            assert_eq!(scries(t), vec![1]);
            assert_tokens(t, P0, 1, "Treasure", None, &[], CardType::Artifact);
        }),
        // "When this creature dies, shuffle it into its owner's library, then scry 2."
        ("Cavalier of Gales", |t, n| {
            let c = dies(t, n);
            assert_eq!(t.zone(c), Zone::Library(P0));
            assert_eq!(t.library_size(P0), 31);
            assert!(!t.in_graveyard(P0, n));
            assert_eq!(scries(t), vec![2]);
        }),
        // "When this creature dies, each player puts a card from their hand on top of
        // their library."
        ("Sadistic Augermage", |t, n| {
            let a = t.hand(P0, "Grizzly Bears");
            let b = t.hand(P1, "Hill Giant");
            dies(t, n);
            assert_eq!(top(t, P0), t.g.current(a));
            assert_eq!(top(t, P1), t.g.current(b));
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0));
        }),
        // "When this creature dies, target opponent puts a card from their hand on top of
        // their library."
        ("Chimney Imp", |t, n| {
            let mine = t.hand(P0, "Grizzly Bears");
            let b = t.hand(P1, "Hill Giant");
            dies(t, n);
            assert_eq!(offered(t), vec![pl(P1)]);
            assert_eq!(top(t, P1), t.g.current(b));
            assert_eq!(t.zone(mine), Zone::Hand(P0));
        }),
        // "When this creature dies, shuffle the cards from your hand into your library,
        // then draw that many cards."
        ("Whirlpool Drake", |t, n| {
            let cards: Vec<_> = (0..3).map(|_| t.hand(P0, "Grizzly Bears")).collect();
            dies(t, n);
            assert_eq!(t.hand_size(P0), 3);
            assert!(shuffled(t, P0));
            // The library had only fillers on top: the new hand is fillers unless a Bears
            // was shuffled into the top three, and the library still holds the rest.
            assert_eq!(t.library_size(P0), 30);
            let back = cards
                .iter()
                .filter(|c| t.zone(**c) == Zone::Library(P0))
                .count();
            assert!(back >= 1, "the hand went into the library");
        }),
    ]);
}

#[test]
fn dies_life_and_damage_payoffs() {
    cr!("603.6c", "119.3", "120.3a", "115.1", "608.2b");
    cases(&[
        // "When this creature dies, you may gain 3 life."
        ("Centaur Safeguard", |t, n| {
            t.answer_yes(P0, true);
            dies(t, n);
            assert_eq!(t.life(P0), 23);
            let mut t2 = TestGame::new(2);
            t2.answer_yes(P0, false);
            dies(&mut t2, n);
            assert_eq!(t2.life(P0), 20, "declined");
        }),
        // "When this creature dies, target player loses 2 life."
        ("Infectious Host", |t, n| {
            t.answer_targets(P0, &[pl(P1)]);
            dies(t, n);
            assert_eq!((t.life(P0), t.life(P1)), (20, 18));
        }),
        // "When this creature dies, it deals 1 damage to target player."
        ("Steampath Charger", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P1)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(b)), "a player");
            assert_eq!(t.life(P1), 19);
        }),
        // "When this creature dies, it deals 2 damage to target player or planeswalker."
        ("Orcish Hellraiser", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P1)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(b)), "not a creature");
            assert_eq!(t.life(P1), 18);
        }),
        // "When this creature dies, it deals 1 damage to any target and you gain 1 life."
        ("Fear of Lost Teeth", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            assert_eq!(damage(t, b), 1);
            assert_eq!((t.life(P0), t.life(P1)), (21, 20));
            // Its target gone as it would resolve: no damage, no life.
            ruling!(
                "Fear of Lost Teeth",
                "If the target of Fear of Lost Teeth's ability is an illegal target as the ability tries to resolve, it won't resolve and none of its effects will happen. You won't gain life."
            );
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(b)]);
            t2.g.destroy(c, None);
            t2.settle();
            assert_eq!(t2.stack_len(), 1, "the trigger waits on the stack");
            t2.g.move_object(b, Zone::Exile, MoveCause::Effect, None);
            t2.resolve_all();
            assert_eq!((t2.life(P0), t2.life(P1)), (20, 20));
        }),
        // "When this creature dies, it deals 6 damage to target opponent or planeswalker."
        ("Scuttling Doom Engine", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            dies(t, n);
            assert_eq!(offered(t), vec![pl(P1)], "not P0, not a creature: {:?}", b);
            assert_eq!((t.life(P0), t.life(P1)), (20, 14));
        }),
        // "When this creature dies, it deals 4 damage to target opponent chosen at random."
        ("Knight Rampager", |t, n| {
            dies(t, n);
            assert_eq!((t.life(P0), t.life(P1)), (20, 16));
        }),
        // "When Ryusei dies, it deals 5 damage to each creature without flying."
        ("Ryusei, the Falling Star", |t, n| {
            let giant = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let drake = t.battlefield(P1, "Wind Drake");
            dies(t, n);
            assert!(!t.on_battlefield(giant) && !t.on_battlefield(mine));
            assert!(t.on_battlefield(drake));
            assert_eq!(damage(t, drake), 0, "fliers are spared");
            assert_eq!(t.life(P1), 20);
        }),
        // "When this creature dies, it deals 3 damage to each creature and each player."
        ("Magma Phoenix", |t, n| {
            let giant = t.battlefield(P1, "Hill Giant");
            let wurm = t.battlefield(P1, "Craw Wurm");
            dies(t, n);
            assert!(!t.on_battlefield(giant));
            assert_eq!(damage(t, wurm), 3);
            assert_eq!((t.life(P0), t.life(P1)), (17, 17));
        }),
        // "When this creature dies, it deals 2 damage to target creature or planeswalker an
        // opponent controls."
        ("Careless Celebrant", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            let ch = offered(t);
            assert!(ch.contains(&obj(b)));
            assert!(!ch.contains(&obj(mine)) && !ch.contains(&pl(P1)));
            assert!(!t.on_battlefield(b));
        }),
        // "When this creature dies, you gain 2 life for each Zubera that died this turn."
        ("Silent-Chant Zubera", |t, n| {
            dies(t, n);
            assert_eq!(t.life(P0), 22, "one Zubera died");
            dies(t, n);
            assert_eq!(t.life(P0), 26, "two Zubera died: 4 more");
            next_turn(t);
            dies(t, n);
            assert_eq!(t.life(P0), 28, "one Zubera died this turn: 2");
        }),
        // "When this creature dies, it deals damage to any target equal to the number of
        // Zubera that died this turn."
        ("Ember-Fist Zubera", |t, n| {
            t.answer_targets(P0, &[pl(P1)]);
            dies(t, n);
            assert_eq!(t.life(P1), 19);
            t.answer_targets(P0, &[pl(P1)]);
            dies(t, n);
            assert_eq!(t.life(P1), 17);
            next_turn(t);
            t.answer_targets(P0, &[pl(P1)]);
            dies(t, n);
            assert_eq!(t.life(P1), 16, "one Zubera died this turn: 1");
        }),
    ]);
}

#[test]
fn dies_removal_and_pump_payoffs() {
    cr!("603.6c", "115.1", "701.8a", "611.2a");
    cases(&[
        // "When this creature dies, exile target permanent."
        ("Archon of Justice", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(r)]);
            dies(t, n);
            assert_eq!(t.zone(r), Zone::Exile);
        }),
        // "When this creature dies, destroy target noncreature permanent."
        ("Destructor Dragon", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(r)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(b)), "noncreature");
            assert_eq!(t.zone(r), Zone::Graveyard(P1));
        }),
        // "When this creature dies, destroy target artifact or enchantment."
        ("Reliquary Monk", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let a = t.battlefield(P1, "Glorious Anthem");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(a)]);
            dies(t, n);
            let ch = offered(t);
            assert!(ch.contains(&obj(r)) && ch.contains(&obj(a)));
            assert!(!ch.contains(&obj(b)));
            assert_eq!(t.zone(a), Zone::Graveyard(P1));
            assert!(t.on_battlefield(r));
        }),
        // "When this creature dies, you may destroy target creature with mana value 3 or
        // less."
        ("Noxious Dragon", |t, n| {
            ruling!("Noxious Dragon", "If a creature on the battlefield has {X} in its mana cost, X is considered to be 0.");
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let x = with_p1p1(t, P1, "Hangarback Walker", 2);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            dies(t, n);
            let ch = offered(t);
            assert!(!ch.contains(&obj(g)), "mana value 4");
            assert!(
                ch.contains(&obj(x)),
                "{{X}}{{X}} on the battlefield: mana value 0"
            );
            assert!(!t.on_battlefield(b));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(b)]);
            t2.answer_yes(P0, false);
            dies(&mut t2, n);
            assert!(t2.on_battlefield(b), "declined");
        }),
        // "When this creature dies, destroy target creature an opponent controls and you
        // gain 4 life."
        ("Vengeant Vampire", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(mine)));
            assert!(!t.on_battlefield(b));
            assert_eq!(t.life(P0), 24);
        }),
        // "When this creature dies, destroy target creature an opponent controls with power
        // 2 or less."
        ("Mudbutton Cursetosser", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            let ch = offered(t);
            assert!(!ch.contains(&obj(g)) && !ch.contains(&obj(mine)));
            assert!(!t.on_battlefield(b));
        }),
        // "When this creature dies, target creature gets +1/+1 until end of turn."
        ("Marker Beetles", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            assert_eq!(t.pt(b), (3, 3));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
        }),
        // "When this creature dies, you may have target creature get -2/-2 until end of
        // turn."
        ("Undead Executioner", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(g)]);
            t.answer_yes(P0, true);
            dies(t, n);
            assert_eq!(t.pt(g), (1, 1));
            next_turn(t);
            assert_eq!(t.pt(g), (3, 3));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let g = t2.battlefield(P1, "Hill Giant");
            t2.answer_targets(P0, &[obj(g)]);
            t2.answer_yes(P0, false);
            dies(&mut t2, n);
            assert_eq!(t2.pt(g), (3, 3), "declined");
        }),
        // "When this creature dies, target creature you don't control gets -1/-1 until end
        // of turn."
        ("Gnawing Vermin", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(mine)));
            assert_eq!(t.pt(b), (1, 1));
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
        }),
        // "Hellbent — When this creature dies, if you have no cards in hand, target
        // creature gets -3/-3 until end of turn."
        ("Slaughterhouse Bouncer", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(g)]);
            dies(t, n);
            assert!(!t.on_battlefield(g), "no cards in hand: -3/-3");
            // With a card in hand it doesn't trigger.
            let mut t2 = TestGame::new(2);
            let g = t2.battlefield(P1, "Hill Giant");
            t2.hand(P0, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(g)]);
            dies(&mut t2, n);
            assert_eq!(t2.pt(g), (3, 3));
            let mut t3 = TestGame::new(2);
            let w = t3.battlefield(P1, "Craw Wurm");
            t3.answer_targets(P0, &[obj(w)]);
            dies(&mut t3, n);
            assert_eq!(t3.pt(w), (3, 1));
            next_turn(&mut t3);
            assert_eq!(t3.pt(w), (6, 4), "until end of turn");
        }),
        // "When this creature dies, put a -1/-1 counter on up to one target creature."
        ("Bile-Vial Boggart", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            assert_eq!(t.counters(b, "-1/-1"), 1);
            assert_eq!(t.pt(b), (1, 1));
        }),
        // "When this creature dies, put a shield counter on target creature you control."
        ("Brokers Veteran", |t, n| {
            let mine = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(mine)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(b)));
            assert_eq!(t.counters(mine, "shield"), 1);
        }),
        // "When this creature dies, put a +1/+1 counter on target creature you control. If
        // that creature is a Human, put two +1/+1 counters on it instead."
        ("Elder Cathar", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(theirs)));
            assert_eq!(t.counters(b, "+1/+1"), 1);
            let h = t.battlefield(P0, "Elite Vanguard");
            t.answer_targets(P0, &[obj(h)]);
            dies(t, n);
            assert_eq!(t.counters(h, "+1/+1"), 2, "a Human");
        }),
        // "When Jet dies, put a +1/+1 counter on each of up to two target creatures."
        ("Jet, Freedom Fighter", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(a), obj(b)]);
            dies(t, n);
            assert_eq!(t.counters(a, "+1/+1"), 1);
            assert_eq!(t.counters(b, "+1/+1"), 1);
            assert_eq!(t.counters(c, "+1/+1"), 0);
        }),
        // "When this creature dies, put its counters on up to one target creature you
        // control."
        ("Graft Surgeon", |t, n| {
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = with_p1p1(t, P0, n, 2);
            t.g.add_counters(obj(c), "shield", 1, None);
            t.answer_targets(P0, &[obj(mine)]);
            kill(t, c);
            assert!(!offered(t).contains(&obj(theirs)));
            assert_eq!(t.counters(mine, "+1/+1"), 2);
            assert_eq!(t.counters(mine, "shield"), 1, "its counters of every kind");
            assert_eq!(t.counters(theirs, "+1/+1"), 0);
        }),
        // "When this creature dies, choose one — • Target creature an opponent controls
        // gets -1/-1 until end of turn. • Create a Treasure token."
        ("Shambling Ghast", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(mine)), "an opponent's creature");
            assert_eq!(t.pt(b), (1, 1));
            assert!(all_tokens(t, P0).is_empty());
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
            let mut t2 = TestGame::new(2);
            t2.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            dies(&mut t2, n);
            assert_tokens(&t2, P0, 1, "Treasure", None, &[], CardType::Artifact);
        }),
    ]);
}

#[test]
fn dies_token_payoffs() {
    cr!("603.6c", "111.1", "111.2", "701.7a", "702.147a");
    cases(&[
        // "When this creature dies, create a Food token."
        ("Mintstrosity", |t, n| {
            ruling!("Mintstrosity", "Food is an artifact type. Even though it appears on some creatures, it's never a creature type.");
            dies(t, n);
            let f = assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact);
            assert!(!t.obj_now(f[0]).chars.is(CardType::Creature));
            assert!(all_tokens(t, P1).is_empty());
        }),
        // "When this creature dies, create a Blood token."
        ("Blood Petal Celebrant", |t, n| {
            dies(t, n);
            assert_tokens(t, P0, 1, "Blood", None, &[], CardType::Artifact);
        }),
        // "When this creature dies, create a tapped Powerstone token."
        ("Powerstone Engineer", |t, n| {
            dies(t, n);
            ruling!(
                "Powerstone Engineer",
                "Powerstone tokens are a kind of predefined token."
            );
            let p = assert_tokens(t, P0, 1, "Powerstone", None, &[], CardType::Artifact);
            assert!(t.obj_now(p[0]).tapped);
            let texts: Vec<_> = t
                .obj_now(p[0])
                .chars
                .abilities
                .iter()
                .map(|a| a.text.to_string())
                .collect();
            assert_eq!(
                texts,
                vec![
                    "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell."
                        .to_string()
                ]
            );
        }),
        // "When this creature dies, each player creates a Lander token."
        ("Edge Rover", |t, n| {
            dies(t, n);
            assert_tokens(t, P0, 1, "Lander", None, &[], CardType::Artifact);
            assert_tokens(t, P1, 1, "Lander", None, &[], CardType::Artifact);
        }),
        // "When this creature dies, target opponent creates two Treasure tokens."
        ("Wanted Scoundrels", |t, n| {
            dies(t, n);
            assert_eq!(offered(t), vec![pl(P1)]);
            assert_tokens(t, P1, 2, "Treasure", None, &[], CardType::Artifact);
            assert!(all_tokens(t, P0).is_empty());
        }),
        // "When this creature dies, create a 0/1 white Goat creature token."
        ("Discordant Piper", |t, n| {
            dies(t, n);
            assert_tokens(
                t,
                P0,
                1,
                "Goat",
                Some((0, 1)),
                &[Color::White],
                CardType::Creature,
            );
        }),
        // "When this creature dies, create a tapped 2/2 black Rogue creature token."
        ("Girder Goons", |t, n| {
            dies(t, n);
            let r = assert_tokens(
                t,
                P0,
                1,
                "Rogue",
                Some((2, 2)),
                &[Color::Black],
                CardType::Creature,
            );
            assert!(t.obj_now(r[0]).tapped);
        }),
        // "When this creature dies, create a 2/1 black Villain creature token with menace."
        ("Agents of HYDRA", |t, n| {
            dies(t, n);
            let v = assert_tokens(
                t,
                P0,
                1,
                "Villain",
                Some((2, 1)),
                &[Color::Black],
                CardType::Creature,
            );
            assert!(t.obj_now(v[0]).has_keyword(KeywordKind::Menace));
        }),
        // "When this creature dies, create a 2/2 black Zombie creature token with decayed."
        ("Hobbling Zombie", |t, n| {
            dies(t, n);
            let z = assert_tokens(
                t,
                P0,
                1,
                "Zombie",
                Some((2, 2)),
                &[Color::Black],
                CardType::Creature,
            );
            assert!(t.obj_now(z[0]).has_keyword(KeywordKind::Decayed));
            assert!(!t.obj_now(z[0]).has_keyword(KeywordKind::Deathtouch));
            ruling!(
                "Hobbling Zombie",
                "Decayed represents a static ability and a triggered ability."
            );
            ruling!("Hobbling Zombie", "Decayed does not grant haste.");
            assert!(!t.g.can_block_at_all(z[0]), "it can't block");
            assert!(!t.g.can_attack(z[0]), "no haste");
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[z[0]]);
            assert_eq!(t.life(P1), 18);
            assert!(!t.on_battlefield(z[0]), "sacrificed at end of combat");
        }),
        // "When this creature dies, create a 1/1 colorless Soldier artifact creature token."
        ("Conscripted Infantry", |t, n| {
            dies(t, n);
            let s = assert_tokens(t, P0, 1, "Soldier", Some((1, 1)), &[], CardType::Creature);
            assert!(t.obj_now(s[0]).chars.is(CardType::Artifact));
        }),
        // "When this creature dies, create a tapped 2/2 colorless Robot artifact creature
        // token."
        ("Gravpack Monoist", |t, n| {
            dies(t, n);
            let r = assert_tokens(t, P0, 1, "Robot", Some((2, 2)), &[], CardType::Artifact);
            assert!(t.obj_now(r[0]).chars.is(CardType::Creature));
            assert!(t.obj_now(r[0]).tapped);
            assert!(!t.obj_now(r[0]).has_keyword(KeywordKind::Flying));
        }),
        // "When this creature dies, create a 6/12 colorless Construct artifact creature
        // token with trample."
        ("Ancient Stone Idol", |t, n| {
            dies(t, n);
            let c = assert_tokens(
                t,
                P0,
                1,
                "Construct",
                Some((6, 12)),
                &[],
                CardType::Artifact,
            );
            assert!(t.obj_now(c[0]).has_keyword(KeywordKind::Trample));
        }),
        // "When this creature dies, create two 2/2 green and white Elf Knight creature
        // tokens with vigilance."
        ("Conclave Cavalier", |t, n| {
            dies(t, n);
            let ks = assert_tokens(
                t,
                P0,
                2,
                "Knight",
                Some((2, 2)),
                &[Color::White, Color::Green],
                CardType::Creature,
            );
            for k in ks {
                assert!(t.obj_now(k).chars.has_subtype("Elf"));
                assert!(t.obj_now(k).has_keyword(KeywordKind::Vigilance));
            }
        }),
        // "When this creature dies, create three 1/1 green Elf Warrior creature tokens,
        // then mill three cards."
        ("Eyeblight Cullers", |t, n| {
            dies(t, n);
            let es = assert_tokens(
                t,
                P0,
                3,
                "Elf",
                Some((1, 1)),
                &[Color::Green],
                CardType::Creature,
            );
            assert!(t.obj_now(es[0]).chars.has_subtype("Warrior"));
            assert_eq!(t.graveyard_size(P0), 4, "itself and three milled");
            assert_eq!(t.library_size(P0), 27);
        }),
        // "When this creature dies, exile it and each other player creates a 3/3 black
        // Angel creature token with flying."
        ("Haunted Angel", |t, n| {
            let c = dies(t, n);
            assert_eq!(t.zone(c), Zone::Exile);
            let a = assert_tokens(
                t,
                P1,
                1,
                "Angel",
                Some((3, 3)),
                &[Color::Black],
                CardType::Creature,
            );
            assert!(t.obj_now(a[0]).has_keyword(KeywordKind::Flying));
            assert!(all_tokens(t, P0).is_empty(), "each other player");
        }),
        // "When this creature dies, create two 1/1 black and green Pest creature tokens with
        // 'Whenever this token attacks, you gain 1 life.'"
        ("Pestbrood Sloth", |t, n| {
            dies(t, n);
            let ps = assert_tokens(
                t,
                P0,
                2,
                "Pest",
                Some((1, 1)),
                &[Color::Black, Color::Green],
                CardType::Creature,
            );
            t.advance_to(P1, mtg_engine::turn::Step::Upkeep);
            t.advance_to(P0, mtg_engine::turn::Step::PrecombatMain);
            attack_p1(t, &ps);
            assert_eq!(t.life(P0), 22, "each token's attack trigger");
        }),
        // "When this creature dies, create a 1/1 colorless Spirit creature token for each
        // Zubera that died this turn."
        ("Dripping-Tongue Zubera", |t, n| {
            dies(t, n);
            assert_eq!(all_tokens(t, P0).len(), 1);
            dies(t, n);
            assert_tokens(t, P0, 3, "Spirit", Some((1, 1)), &[], CardType::Creature);
            next_turn(t);
            dies(t, n);
            assert_eq!(
                all_tokens(t, P0).len(),
                4,
                "one Zubera died this turn: one more"
            );
        }),
    ]);
}

#[test]
fn dies_graveyard_payoffs() {
    cr!("603.6c", "115.1");
    cases(&[
        // "Natural Recovery — When this creature dies, return target land card from your
        // graveyard to your hand."
        ("Circle of the Land Druid", |t, n| {
            let f = t.graveyard(P0, "Forest");
            let b = t.graveyard(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(f)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(b)));
            assert_eq!(t.zone(f), Zone::Hand(P0));
        }),
        // "When this creature dies, return all land cards from your graveyard to the
        // battlefield tapped."
        ("World Shaper", |t, n| {
            let f1 = t.graveyard(P0, "Forest");
            let f2 = t.graveyard(P0, "Island");
            let b = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Forest");
            dies(t, n);
            for f in [f1, f2] {
                assert!(t.on_battlefield(f));
                assert!(t.obj_now(f).tapped);
            }
            assert_eq!(t.zone(b), Zone::Graveyard(P0));
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
        }),
        // "When this creature dies, put target creature card from your graveyard on top of
        // your library."
        ("Golgari Thug", |t, n| {
            let b = t.graveyard(P0, "Grizzly Bears");
            let f = t.graveyard(P0, "Forest");
            let theirs = t.graveyard(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            let ch = offered(t);
            assert!(!ch.contains(&obj(f)) && !ch.contains(&obj(theirs)));
            assert_eq!(top(t, P0), t.g.current(b));
        }),
        // "When this creature dies, return another target creature card from your graveyard
        // to your hand."
        ("Dutiful Attendant", |t, n| {
            let b = t.graveyard(P0, "Grizzly Bears");
            let f = t.graveyard(P0, "Forest");
            t.answer_targets(P0, &[obj(b)]);
            let c = dies(t, n);
            let ch = offered(t);
            assert!(!ch.contains(&obj(f)));
            assert!(!ch.contains(&obj(t.g.current(c))), "another");
            assert_eq!(t.zone(b), Zone::Hand(P0));
        }),
        // "When this creature dies, return target artifact or enchantment card from your
        // graveyard to your hand."
        ("Cavalier of Dawn", |t, n| {
            let r = t.graveyard(P0, "Sol Ring");
            let b = t.graveyard(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(r)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(b)));
            assert_eq!(t.zone(r), Zone::Hand(P0));
        }),
        // "When this creature dies, return another target creature card with mana value 3
        // or less from your graveyard to the battlefield."
        ("Gixian Puppeteer", |t, n| {
            let b = t.graveyard(P0, "Grizzly Bears");
            let g = t.graveyard(P0, "Hill Giant");
            t.answer_targets(P0, &[obj(b)]);
            dies(t, n);
            assert!(!offered(t).contains(&obj(g)), "mana value 4");
            assert!(t.on_battlefield(b));
            assert_eq!(t.obj_now(b).controller, P0);
        }),
        // "When this creature dies, put up to one other target card from a graveyard on
        // the bottom of its owner's library."
        ("Hoarding Recluse", |t, n| {
            let b = t.graveyard(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            let c = dies(t, n);
            assert!(!offered(t).contains(&obj(t.g.current(c))), "other");
            assert_eq!(t.zone(b), Zone::Library(P1));
            assert_eq!(t.g.player(P1).library[0], t.g.current(b), "on the bottom");
        }),
        // "When this creature dies, draw a card for each Zubera that died this turn."
        ("Floating-Dream Zubera", |t, n| {
            dies(t, n);
            assert_eq!(t.hand_size(P0), 1);
            dies(t, n);
            assert_eq!(t.hand_size(P0), 3, "two Zubera died: two more");
            next_turn(t);
            dies(t, n);
            assert_eq!(t.hand_size(P0), 4, "one Zubera died this turn: one more");
        }),
        // "When this creature dies, target opponent discards a card for each Zubera that
        // died this turn."
        ("Ashen-Skin Zubera", |t, n| {
            for _ in 0..5 {
                t.hand(P1, "Grizzly Bears");
            }
            dies(t, n);
            assert_eq!(offered(t), vec![pl(P1)]);
            assert_eq!(t.hand_size(P1), 4);
            dies(t, n);
            assert_eq!(t.hand_size(P1), 2);
            next_turn(t);
            dies(t, n);
            assert_eq!(t.hand_size(P1), 1, "one Zubera died this turn: one card");
        }),
    ]);
}
