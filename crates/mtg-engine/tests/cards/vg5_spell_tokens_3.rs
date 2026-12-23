//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that do
//! something else first (destroy, exile, steal, return a card, pump, deal damage, put into
//! a library, draw and discard) and create a token, or create one for each object or player
//! affected, each alone keeping a round-trip card from being verified.

use super::vg5_common::*;
use super::vg5_spell_tokens::*;
use super::vg5_spell_tokens_2::{check_decayed, could_block, role};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

use Color::{Black, Blue, Green, White};
use KeywordKind as K;

/// Casts `name` from P0's hand (paid with the lands `pay` adds) with all of `targets` for
/// its one target slot, and resolves the stack.
fn cast_at_all(t: &mut TestGame, name: &str, targets: &[Entity]) {
    let c = pay(t, P0, name);
    t.cast(P0, c).targets(targets).go();
    t.resolve_all();
}

/// The fewest and most targets of the most recent target choice.
fn target_range(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseTargets { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("no target choice")
}

/// The candidates of the most recent choice among entities asked of `p`.
fn asked_of(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .expect("no choice was asked")
}

/// Puts `name`, owned by `owner`, onto the battlefield under `controller`'s control.
fn lent(t: &mut TestGame, owner: PlayerId, controller: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(owner, name);
    let o = &mut t.g.objects[id.0 as usize];
    o.controller = controller;
    o.base_controller = controller;
    t.g.dirty = true;
    t.g.recompute();
    id
}

/// The creatures the last attack declaration offered.
fn could_attack(t: &TestGame) -> Vec<ObjectId> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::DeclareAttackers { options } => {
                Some(options.into_iter().map(|(a, _)| a).collect())
            }
            _ => None,
        })
        .expect("attacks were asked")
}

fn poison(t: &TestGame, p: PlayerId) -> u32 {
    t.g.player(p).counter(mtg_engine::types::counters::POISON)
}

#[test]
fn destroy_and_create() {
    cr!("701.8a", "608.2b", "608.2c", "111.10b", "111.10v");
    cases(&[
        // "Destroy all creatures with power 3 or greater. Then create a Food token for each
        // creature you control."
        ("The Battle of Bywater", |t, n| {
            let small = t.battlefield(P0, "Grizzly Bears");
            let tough = t.battlefield(P0, "Giant Spider");
            let three = t.battlefield(P0, "Hill Giant");
            let big = t.battlefield(P1, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(three) && !t.on_battlefield(big));
            assert!(t.on_battlefield(tough), "power 2, toughness 4");
            assert!(t.on_battlefield(small) && t.on_battlefield(theirs));
            assert_eq!((ntok(t, P0), ntok(t, P1)), (2, 0), "after the destruction");
            let f = predefined(t, P0, 2, "Food");
            eat(t, f[0]);
        }),
        // "Destroy up to one target artifact, enchantment, or creature with flying. Create a
        // Mutagen token."
        ("Mutant Chain Reaction", |t, n| {
            let ring = t.battlefield(P1, "Sol Ring");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let crow = t.battlefield(P1, "Storm Crow");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P1, "Forest");
            for (i, x) in [ring, anthem, crow].into_iter().enumerate() {
                cast_resolve(t, P0, n, &[obj(x)]);
                assert!(offered(t).contains(&obj(crow)));
                offers(t, &[obj(x)], &[obj(bears), obj(land)]);
                assert_eq!(target_range(t), (0, 1), "up to one");
                assert!(!t.on_battlefield(x));
                predefined(t, P0, i + 1, "Mutagen");
            }
            assert_eq!(ntok(t, P0), 3);
            // No target.
            let safe = t.battlefield(P1, "Sol Ring");
            cast_at_all(t, n, &[]);
            assert!(t.on_battlefield(safe));
            let m = predefined(t, P0, 4, "Mutagen")[0];
            use_mutagen(t, m);
            ruling!(
                "Mutant Chain Reaction",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. The Mutagen token won't be created."
            );
            cast_losing_target(t, n, safe);
            assert_eq!(ntok(t, P0), 3);
        }),
    ]);
}

#[test]
fn draw_discard_and_create() {
    cr!("608.2c", "121.1", "701.9a", "702.88a");
    cases(&[
        // "Draw a card, then discard a card. You lose 1 life. If this spell was cast from
        // your hand, create a 0/1 black Wizard creature token with 'Whenever you cast a
        // noncreature spell, this token deals 1 damage to each opponent.' Rebound"
        ("Transpose", |t, n| {
            *t = TestGame::new(3);
            let top = t.library_top(P0, "Forest");
            t.hand(P0, "Grizzly Bears");
            t.answer_choose_moved(P0, &[obj(top)]);
            cast_resolve(t, P0, n, &[]);
            assert!(t.in_graveyard(P0, "Forest"), "drawn, then discarded");
            assert!(t.in_hand(P0, "Grizzly Bears"));
            assert_eq!((t.hand_size(P0), t.life(P0)), (1, 19));
            assert_eq!((t.life(P1), t.life(P2)), (20, 20));
            assert_eq!(ntok(t, P0), 1);
            toks(t, P0, 1, tok(&["Wizard"], (0, 1), &[Black], &[]));
            assert!(t.in_exile(n), "rebound");
            // A creature spell and another player's spell don't trigger it.
            cast_resolve(t, P0, "Memnite", &[]);
            cast_resolve(t, P1, "Opt", &[]);
            assert_eq!((t.life(P1), t.life(P2)), (20, 20));
            // Cast again from exile next upkeep: a noncreature spell, but not from your
            // hand.
            t.advance_to(P0, Step::Upkeep);
            t.settle();
            t.answer_yes(P0, true);
            t.resolve();
            assert_eq!(t.stack_len(), 2, "Transpose and the Wizard's trigger");
            t.resolve();
            ruling!(
                "Transpose",
                "The Wizard token's ability resolves before the spell that caused it to trigger."
            );
            assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (19, 19, 19));
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (18, 19, 19));
            assert_eq!(tokens(t, P0, "Wizard").len(), 1, "not cast from your hand");
            assert_eq!(ntok(t, P0), 1);
            assert!(t.in_graveyard(P0, n));
        }),
        // "Draw two cards, then discard a card and you lose 2 life. Create X tapped 2/2
        // black Zombie Druid creature tokens, where X is the number of cards that were put
        // into your graveyard from your hand or library this turn."
        ("Welcome the Dead", |t, n| {
            // An earlier turn's cards don't count.
            t.g.mill(P0, 5);
            my_next_main(t);
            t.g.mill(P0, 2);
            let h = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, h, None);
            let b = t.battlefield(P0, "Hill Giant");
            kill(t, b);
            t.g.mill(P1, 3);
            let k = t.hand_size(P0);
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.hand_size(P0), t.life(P0)), (k + 1, 18));
            assert_eq!(ntok(t, P0), 4, "two milled and two discarded");
            let ts = toks(t, P0, 4, tok(&["Zombie", "Druid"], (2, 2), &[Black], &[]));
            assert!(ts.iter().all(|x| tapped(t, *x)), "tapped");
            assert_eq!((ntok(t, P1), t.life(P1)), (0, 20));
            // "Flashback {5}{B}": only the discarded card was put there from the hand.
            cr!("702.34a");
            *t = TestGame::new(2);
            flash_back(t, n, "5B", &[]);
            assert_eq!((t.hand_size(P0), t.life(P0), ntok(t, P0)), (1, 18, 1));
        }),
    ]);
}

#[test]
fn a_token_for_each_card_or_permanent_of_each_player() {
    cr!("101.4", "701.21a", "701.20a", "701.13a", "111.2");
    cases(&[
        // "Each opponent sacrifices an artifact. For each artifact sacrificed this way, you
        // create a Treasure token."
        ("Visions of Ruin", |t, n| {
            cr!("111.10a");
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Mind Stone");
            let e = t.battlefield(P1, "Glorious Anthem");
            let c = t.battlefield(P2, "Grizzly Bears");
            let mine = t.battlefield(P0, "Mox Ruby");
            t.g.tap(mine);
            t.answer_choose(P1, &[obj(b)]);
            cast_resolve(t, P0, n, &[]);
            let o = asked_of(t, P1);
            assert!(o.contains(&obj(a)) && !o.contains(&obj(e)), "an artifact");
            assert!(!t.on_battlefield(b) && t.on_battlefield(a), "their choice");
            assert!(t.on_battlefield(c) && t.on_battlefield(mine));
            // P2 had none to sacrifice.
            predefined(t, P0, 1, "Treasure");
            assert_eq!((ntok(t, P0), ntok(t, P1), ntok(t, P2)), (1, 0, 0));
            // Both have one now.
            let d = t.battlefield(P2, "Memnite");
            // (Paid with the lands: the Treasure stays.)
            let tr = all_tokens(t, P0)[0];
            t.g.tap(tr);
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(d));
            assert!(t.on_battlefield(mine));
            let ts = predefined(t, P0, 3, "Treasure");
            spend_treasure(t, *ts.iter().find(|x| **x != tr).unwrap());
            // "Flashback {8}{R}{R}. This spell costs {X} less to cast this way, where X is
            // the greatest mana value of a commander you own on the battlefield or in the
            // command zone."
            cr!("702.34a");
            *t = TestGame::new(2);
            let ring = t.battlefield(P1, "Sol Ring");
            for (p, name) in [(P0, "Craw Wurm"), (P1, "Darksteel Colossus")] {
                let id = t.battlefield(p, name);
                t.g.objects[id.0 as usize].is_commander = true;
            }
            t.battlefield(P0, "Ancient Brontodon"); // not a commander
                                                    // "To cast this way": not from your hand.
            let c = t.hand(P0, n);
            t.answer_choose(P1, &[obj(ring)]);
            cast_for(t, c, CastMethod::Normal, "3R", &[]);
            assert!(!t.on_battlefield(ring));
            let tr = predefined(t, P0, 1, "Treasure")[0];
            t.g.tap(tr);
            t.battlefield(P1, "Sol Ring");
            flash_back(t, n, "2RR", &[]);
            predefined(t, P0, 2, "Treasure");
        }),
        // "Parley — Each player reveals the top card of their library. For each nonland card
        // revealed this way, you create a 1/1 white Spirit creature token with flying. Then
        // each player draws a card."
        ("Rousing of Souls", |t, n| {
            *t = TestGame::new(3);
            t.library_top(P0, "Hill Giant");
            t.library_top(P1, "Forest");
            t.library_top(P2, "Opt");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 2, "nonland cards");
            toks(t, P0, 2, tok(&["Spirit"], (1, 1), &[White], &[K::Flying]));
            assert_eq!((ntok(t, P1), ntok(t, P2)), (0, 0), "you create them");
            ruling!(
                "Rousing of Souls",
                "the card each player draws will be the card revealed from the top of their library"
            );
            for (p, c) in [(P0, "Hill Giant"), (P1, "Forest"), (P2, "Opt")] {
                assert_eq!(t.hand_size(p), 1, "each player draws a card");
                assert!(t.in_hand(p, c));
            }
        }),
        // "For each opponent, you create a 1/1 black and green Pest creature token with
        // 'When this token dies, you gain 1 life.'" (Turn Stones, the Pestfinder's prepare
        // spell.)
        ("Eccentric Pestfinder // Turn Stones", |t, n| {
            cr!("723.3a", "723.3c", "700.4", "603.4");
            *t = TestGame::new(3);
            t.g.gain_life(P0, 1);
            t.advance_to(P1, Step::PrecombatMain);
            let e = t.battlefield(P0, n);
            t.advance_to(P1, Step::End);
            t.settle();
            assert_eq!(t.stack_len(), 0, "not this turn: it doesn't trigger");
            t.advance_to(P2, Step::PrecombatMain);
            assert!(t.obj_now(e).prepared.is_none());
            t.g.gain_life(P0, 1);
            t.advance_to(P2, Step::End);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            assert!(t.obj_now(e).prepared.is_some(), "you gained life this turn");
            t.advance_to(P0, Step::PrecombatMain);
            let copy = t.obj_now(e).prepared.unwrap();
            cast_for(t, copy, CastMethod::Normal, "BG", &[]);
            assert!(t.obj_now(e).prepared.is_none());
            assert_eq!(ntok(t, P0), 2, "for each opponent");
            let ts = toks(t, P0, 2, tok(&["Pest"], (1, 1), &[Black, Green], &[]));
            assert_eq!((ntok(t, P1), ntok(t, P2)), (0, 0));
            t.g.move_object(ts[0], Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(t.life(P0), 22, "exiled, not dead");
            kill(t, ts[1]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 20));
        }),
        // "Join forces — Starting with you, each player may pay any amount of mana. Each
        // player creates X 1/1 white Soldier creature tokens, where X is the total amount of
        // mana paid this way."
        ("Alliance of Arms", |t, n| {
            cr!("101.4b");
            *t = TestGame::new(3);
            let soldier = || tok(&["Soldier"], (1, 1), &[White], &[]);
            for p in [P0, P1, P2] {
                mana(t, p, "2");
            }
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            // The Wastes can't pay {W}; P2 could pay but doesn't.
            assert_eq!(untapped_lands(t, P0), 2);
            t.answer(P0, DecisionKind::X, Answer::Number(1));
            t.answer(P1, DecisionKind::X, Answer::Number(2));
            t.answer(P2, DecisionKind::X, Answer::Number(0));
            t.resolve_all();
            let order: Vec<PlayerId> = t
                .asked()
                .iter()
                .filter(|(_, d)| matches!(d, Decision::ChooseX { .. }))
                .map(|(p, _)| *p)
                .collect();
            assert_eq!(order, vec![P0, P1, P2], "starting with you");
            let left = [P0, P1, P2].map(|p| untapped_lands(t, p));
            assert_eq!(left, [1, 0, 2], "the mana was paid");
            for p in [P0, P1, P2] {
                assert_eq!(ntok(t, p), 3);
                toks(t, p, 3, soldier());
            }
        }),
    ]);
}

#[test]
fn exile_and_create() {
    cr!("701.13a", "111.2", "608.2b", "115.1");
    cases(&[
        // "Strive — This spell costs {1}{U} more to cast for each target beyond the first.
        // Exile any number of target creatures. For each creature exiled this way, its
        // controller creates a 4/4 blue Sphinx creature token with flying."
        ("Hour of Need", |t, n| {
            let sphinx = || tok(&["Sphinx"], (4, 4), &[Blue], &[K::Flying]);
            // P0 owns it, P1 controls it.
            let a = lent(t, P0, P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            // Two targets: {3}{U}{U}.
            let s = t.hand(P0, n);
            let ls = mana(t, P0, "3UU");
            t.g.tap(ls[0]);
            assert!(t.cast(P0, s).targets(&[obj(a), obj(b)]).try_go().is_err());
            t.clear_answers();
            t.g.untap(ls[0]);
            t.cast(P0, s).targets(&[obj(a), obj(b)]).go();
            assert_eq!(untapped_lands(t, P0), 0);
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(ring)]);
            t.resolve_all();
            assert!(is_in(t, a, Zone::Exile) && is_in(t, b, Zone::Exile));
            assert!(t.on_battlefield(c));
            assert_eq!((ntok(t, P0), ntok(t, P1)), (1, 1));
            toks(t, P0, 1, sphinx());
            toks(t, P1, 1, sphinx());
            // One of two targets gone: only the other counts.
            ruling!(
                "Hour of Need",
                "the spell will resolve and affect only those legal targets"
            );
            let mut t = TestGame::new(2);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let s = t.hand(P0, n);
            mana(&mut t, P0, "3UU");
            t.cast(P0, s).targets(&[obj(a), obj(b)]).go();
            t.g.move_object(a, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert!(is_in(&t, b, Zone::Exile));
            assert_eq!((ntok(&t, P0), ntok(&t, P1)), (0, 1));
            // No targets.
            ruling!(
                "Hour of Need",
                "It's legal to cast such a spell with no targets"
            );
            let c = t.battlefield(P1, "Craw Wurm");
            cast_at_all(&mut t, n, &[]);
            assert!(t.on_battlefield(c));
            assert_eq!((ntok(&t, P0), ntok(&t, P1)), (0, 1));
        }),
        // "Exile target artifact or creature. Its controller creates a 1/1 blue Bird
        // creature token with flying."
        ("Ravenform", |t, n| {
            let bird = || tok(&["Bird"], (1, 1), &[Blue], &[K::Flying]);
            let ring = t.battlefield(P1, "Sol Ring");
            // P1 owns it, P0 controls it.
            let bears = lent(t, P1, P0, "Grizzly Bears");
            let anthem = t.battlefield(P1, "Phyrexian Arena");
            let land = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(ring)]);
            offers(t, &[obj(ring), obj(bears)], &[obj(anthem), obj(land)]);
            assert!(is_in(t, ring, Zone::Exile));
            assert_eq!((ntok(t, P0), ntok(t, P1)), (0, 1));
            toks(t, P1, 1, bird());
            cast_resolve(t, P0, n, &[obj(bears)]);
            assert!(is_in(t, bears, Zone::Exile));
            assert_eq!((ntok(t, P0), ntok(t, P1)), (1, 1), "its controller");
            toks(t, P0, 1, bird());
            ruling!(
                "Ravenform",
                "it won't resolve and none of its effects will happen. No player will create a Bird creature token."
            );
            let g = t.battlefield(P1, "Hill Giant");
            cast_losing_target(t, n, g);
            assert_eq!((ntok(t, P0), ntok(t, P1)), (1, 1));
        }),
        // "Aftermath. Exile target card from a graveyard. Create a 2/2 black Zombie creature
        // token." (Return, the second half of Never // Return.)
        ("Never // Return", |t, n| {
            cr!("702.127a");
            let a = t.graveyard(P1, "Forest");
            let b = t.graveyard(P0, "Grizzly Bears");
            let field = t.battlefield(P1, "Grizzly Bears");
            let hand = t.hand(P1, "Grizzly Bears");
            let c = t.graveyard(P0, n);
            cast_for(t, c, AFTERMATH, "3B", &[obj(a)]);
            offers(t, &[obj(a), obj(b)], &[obj(field), obj(hand)]);
            assert!(is_in(t, a, Zone::Exile) && t.in_graveyard(P0, "Grizzly Bears"));
            ruling!(
                "Never // Return",
                "A spell with aftermath cast from a graveyard will always be exiled afterward"
            );
            assert_eq!(t.zone(c), Zone::Exile, "aftermath");
            assert_eq!(ntok(t, P0), 1);
            toks(t, P0, 1, tok(&["Zombie"], (2, 2), &[Black], &[]));
        }),
        // "Exile target creature, then roll a d20. 1—9 | Its controller creates a 4/4 green
        // Ox creature token. 10—19 | Its controller creates a 2/2 green Boar creature token.
        // 20 | Its controller creates a 0/1 white Goat creature token."
        ("Contraband Livestock", |_t, n| {
            cr!("706.2", "706.3", "706.3a");
            for (roll, sub, pt, color) in [
                (1, "Ox", (4, 4), Green),
                (9, "Ox", (4, 4), Green),
                (10, "Boar", (2, 2), Green),
                (19, "Boar", (2, 2), Green),
                (20, "Goat", (0, 1), White),
            ] {
                let mut t = TestGame::new(2);
                t.g.dice.loaded.extend([roll]);
                let c = lent(&mut t, P0, P1, "Hill Giant");
                let own = t.battlefield(P0, "Grizzly Bears");
                let ring = t.battlefield(P1, "Sol Ring");
                cast_resolve(&mut t, P0, n, &[obj(c)]);
                offers(&t, &[obj(c), obj(own)], &[obj(ring)]);
                assert!(is_in(&t, c, Zone::Exile));
                let d20 = t.g.turn_events.iter().any(|e| {
                    matches!(e, Event::DieRolled { player: P0, sides: 20, result, .. }
                        if *result == roll)
                });
                assert!(d20, "a d20 showing {roll}");
                assert_eq!((ntok(&t, P0), ntok(&t, P1)), (0, 1), "its controller");
                toks(&mut t, P1, 1, tok(&[sub], pt, &[color], &[]));
            }
        }),
        // "Exile X target creature cards from your graveyard. For each creature card exiled
        // this way, create a 2/2 black Zombie creature token."
        ("Midnight Ritual", |t, n| {
            cr!("107.3a");
            let zombie = || tok(&["Zombie"], (2, 2), &[Black], &[]);
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Hill Giant");
            let c = t.graveyard(P0, "Craw Wurm");
            let i = t.graveyard(P0, "Opt");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            let s = t.hand(P0, n);
            mana(t, P0, "4B");
            t.cast(P0, s).x(2).targets(&[obj(a), obj(b)]).go();
            assert_eq!(untapped_lands(t, P0), 0);
            assert_eq!(target_range(t), (2, 2), "X targets");
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(i), obj(theirs)]);
            t.resolve_all();
            assert!(is_in(t, a, Zone::Exile) && is_in(t, b, Zone::Exile));
            assert!(is_in(t, c, Zone::Graveyard(P0)));
            assert_eq!(ntok(t, P0), 2);
            toks(t, P0, 2, zombie());
            // One of the two is gone: one card is exiled this way.
            let d = t.graveyard(P0, "Memnite");
            let s = t.hand(P0, n);
            mana(t, P0, "4B");
            t.cast(P0, s).x(2).targets(&[obj(c), obj(d)]).go();
            t.g.move_object(d, Zone::Hand(P0), MoveCause::Effect, None);
            t.resolve_all();
            assert!(is_in(t, c, Zone::Exile) && t.in_hand(P0, "Memnite"));
            assert_eq!(ntok(t, P0), 3);
        }),
    ]);
}

#[test]
fn steal_and_create() {
    cr!("611.2a", "702.10b", "514.2", "111.10a", "111.10h");
    cases(&[
        // "Gain control of target artifact or creature until end of turn. Untap it. It gains
        // haste until end of turn. Create a tapped Powerstone token."
        ("Sibling Rivalry", |t, n| {
            let ring = t.battlefield(P1, "Sol Ring");
            let g = t.battlefield(P1, "Hill Giant");
            let anthem = t.battlefield(P1, "Rest in Peace");
            let land = t.battlefield(P1, "Forest");
            t.g.tap(ring);
            t.g.tap(g);
            cast_resolve(t, P0, n, &[obj(ring)]);
            offers(t, &[obj(ring), obj(g)], &[obj(anthem), obj(land)]);
            assert_eq!(t.obj_now(ring).controller, P0);
            assert!(!tapped(t, ring) && kw(t, ring, K::Haste));
            t.activate(P0, ring, 0, &[]).expect("your Sol Ring");
            t.g.players[0].mana_pool.empty();
            assert_eq!(ntok(t, P0), 1);
            let ps = predefined(t, P0, 1, "Powerstone")[0];
            assert!(tapped(t, ps), "a tapped Powerstone");
            use_powerstone(t, ps);
            cast_resolve(t, P0, n, &[obj(g)]);
            assert!(!tapped(t, g));
            swing(t, &[(g, pl(P1))], &[]);
            assert_eq!(t.life(P1), 17, "yours, untapped, with haste");
            after_turn(t);
            assert_eq!(t.obj_now(g).controller, P1);
            assert_eq!(t.obj_now(ring).controller, P1);
            assert!(!kw(t, g, K::Haste) && !kw(t, ring, K::Haste));
        }),
        // "Gain control of target creature until end of turn. Untap that creature. It gains
        // haste until end of turn. Create a Treasure token."
        ("Involuntary Employment", |t, n| {
            let ring = t.battlefield(P1, "Sol Ring");
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(g);
            cast_resolve(t, P0, n, &[obj(g)]);
            offers(t, &[obj(g), obj(mine)], &[obj(ring)]);
            assert_eq!(t.obj_now(g).controller, P0);
            assert!(!tapped(t, g) && kw(t, g, K::Haste));
            assert_eq!(ntok(t, P0), 1);
            let tr = predefined(t, P0, 1, "Treasure")[0];
            assert!(!tapped(t, tr));
            spend_treasure(t, tr);
            swing(t, &[(g, pl(P1))], &[]);
            assert_eq!(t.life(P1), 17);
            after_turn(t);
            assert_eq!(t.obj_now(g).controller, P1);
            assert!(!kw(t, g, K::Haste));
        }),
        // "Gain control of target creature until end of turn. Untap that creature. Until end
        // of turn, it gains haste and 'Whenever this creature deals combat damage to a
        // player or battle, create a Treasure token.'"
        ("Furnace Reins", |t, n| {
            cr!("310.6", "120.3h");
            // It deals combat damage to a player.
            let g = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Raging Goblin");
            t.g.tap(g);
            cast_resolve(t, P0, n, &[obj(g)]);
            offers(t, &[obj(g), obj(mine)], &[obj(ring)]);
            assert_eq!(t.obj_now(g).controller, P0);
            assert!(!tapped(t, g) && kw(t, g, K::Haste));
            assert_eq!(ntok(t, P0), 0, "not yet");
            swing(t, &[(g, pl(P1)), (mine, pl(P1))], &[]);
            assert_eq!(t.life(P1), 16);
            assert_eq!((ntok(t, P0), ntok(t, P1)), (1, 0), "only that creature");
            let tr = predefined(t, P0, 1, "Treasure")[0];
            spend_treasure(t, tr);
            // Next turn it's P1's again, without the ability.
            t.advance_to(P1, Step::PrecombatMain);
            assert_eq!(t.obj_now(g).controller, P1);
            assert!(!kw(t, g, K::Haste));
            declare(t, &[(g, pl(P0))]);
            t.advance_to(P1, Step::EndOfCombat);
            t.resolve_all();
            assert_eq!(t.life(P0), 17);
            assert_eq!((ntok(t, P0), ntok(t, P1)), (0, 0));
            // It deals combat damage to a battle; to a blocker.
            let mut t = TestGame::new(2);
            let battle = t.enter(P0, "Invasion of Ikoria // Zilortha, Apex of Ikoria");
            t.resolve_all();
            let d = t.counters(battle, "defense");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Craw Wurm");
            let wall = t.battlefield(P1, "Wall of Ice");
            cast_resolve(&mut t, P0, n, &[obj(a)]);
            cast_resolve(&mut t, P0, n, &[obj(b)]);
            swing(&mut t, &[(a, obj(battle)), (b, pl(P1))], &[(wall, b)]);
            assert_eq!(t.counters(battle, "defense"), d - 3);
            assert_eq!((t.life(P1), damage(&t, wall)), (20, 6), "blocked");
            assert_eq!(ntok(&t, P0), 1, "for the battle");
            predefined(&t, P0, 1, "Treasure");
            // To a planeswalker; and noncombat damage to a player.
            let mut t = TestGame::new(2);
            let pw = t.battlefield(P1, "Karn Liberated");
            let a = t.battlefield(P1, "Hill Giant");
            cast_resolve(&mut t, P0, n, &[obj(a)]);
            t.g.deal_damage(a, pl(P1), 3, false);
            swing(&mut t, &[(a, obj(pw))], &[]);
            assert_eq!((t.life(P1), t.counters(pw, "loyalty")), (17, 3));
            assert_eq!(
                ntok(&t, P0),
                0,
                "neither is combat damage to a player or battle"
            );
        }),
        // "One or two target creatures each gain haste until end of turn. For each of those
        // creatures, create a Monster Role token attached to it."
        ("Become Brutes", |t, n| {
            cr!("111.10k", "303.7");
            let a = t.battlefield_sick(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_at_all(t, n, &[obj(a), obj(b)]);
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(ring)]);
            assert_eq!(target_range(t), (1, 2), "one or two");
            assert_eq!(ntok(t, P0), 2);
            role(t, "Monster", a);
            role(t, "Monster", b);
            assert_eq!((pt(t, a), pt(t, b), pt(t, c)), ((3, 3), (4, 4), (2, 2)));
            for (x, yes) in [(a, true), (b, true), (c, false)] {
                assert_eq!(kw(t, x, K::Haste), yes);
                assert_eq!(kw(t, x, K::Trample), yes);
            }
            works(t, b, &[K::Haste, K::Trample]);
            swing(t, &[(a, pl(P1))], &[]);
            assert_eq!(t.life(P1), 17, "haste");
            after_turn(t);
            assert!(!kw(t, a, K::Haste) && !kw(t, b, K::Haste));
            assert!(kw(t, a, K::Trample) && pt(t, a) == (3, 3), "the Role stays");
            // One target.
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_at_all(&mut t, n, &[obj(b)]);
            assert_eq!(ntok(&t, P0), 1);
            role(&mut t, "Monster", b);
            assert!(!kw(&mut t, a, K::Haste) && kw(&mut t, b, K::Haste));
        }),
    ]);
}

#[test]
fn return_from_the_graveyard_and_create() {
    cr!("115.1", "608.2c", "202.3", "601.2h", "702.122a");
    cases(&[
        // "Return target artifact, enchantment, or planeswalker card from your graveyard to
        // the battlefield. Create a tapped Powerstone token."
        ("Repair and Recharge", |t, n| {
            cr!("111.10h");
            let ring = t.graveyard(P0, "Sol Ring");
            let anthem = t.graveyard(P0, "Glorious Anthem");
            let jace = t.graveyard(P0, "Jace Beleren");
            let bears = t.graveyard(P0, "Grizzly Bears");
            let land = t.graveyard(P0, "Forest");
            let opt = t.graveyard(P0, "Opt");
            let theirs = t.graveyard(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(jace)]);
            offers(
                t,
                &[obj(ring), obj(anthem), obj(jace)],
                &[obj(bears), obj(land), obj(opt), obj(theirs)],
            );
            assert!(t.on_battlefield(jace));
            assert_eq!(t.obj_now(jace).controller, P0);
            assert_eq!(t.counters(jace, "loyalty"), 3);
            assert_eq!(ntok(t, P0), 1);
            let ps = predefined(t, P0, 1, "Powerstone")[0];
            assert!(tapped(t, ps), "tapped");
            use_powerstone(t, ps);
            assert!(t.in_graveyard(P0, "Sol Ring"));
        }),
        // "As an additional cost to cast this spell, sacrifice an artifact or creature.
        // Return target creature or Spacecraft card with mana value 5 or less from your
        // graveyard to the battlefield. Then create a Lander token."
        ("Scrounge for Eternity", |t, n| {
            cr!("111.10u");
            let five = t.graveyard(P0, "Air Elemental");
            let six = t.graveyard(P0, "Craw Wurm");
            let ship = t.graveyard(P0, "Wurmwall Sweeper");
            let ship6 = t.graveyard(P0, "Rescue Skiff");
            let ring = t.graveyard(P0, "Sol Ring");
            let theirs = t.graveyard(P1, "Air Elemental");
            // Nothing to sacrifice.
            let anthem = t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Grizzly Bears");
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).target(five).try_go().is_err());
            t.clear_answers();
            let a = t.battlefield(P0, "Mox Ruby");
            t.g.tap(a);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(a)]);
            t.cast(P0, c).target(five).go();
            let o = last_offered(t);
            assert!(o.contains(&obj(b)) && !o.contains(&obj(anthem)));
            assert!(!t.on_battlefield(a), "sacrificed as a cost");
            offers(
                t,
                &[obj(five), obj(ship)],
                &[obj(six), obj(ship6), obj(ring), obj(theirs)],
            );
            t.resolve_all();
            assert!(t.on_battlefield(five) && t.on_battlefield(b));
            assert_eq!(ntok(t, P0), 1);
            let l = predefined(t, P0, 1, "Lander")[0];
            // The Spacecraft, sacrificing the creature.
            t.answer_choose(P0, &[obj(b)]);
            t.g.tap(l);
            cast_resolve(t, P0, n, &[obj(ship)]);
            assert!(t.on_battlefield(ship) && !t.on_battlefield(b));
            predefined(t, P0, 2, "Lander");
            t.g.untap(l);
            land_lander(t, l);
        }),
        // "Return target creature or Vehicle card from your graveyard to the battlefield.
        // Create a 1/1 colorless Pilot creature token with 'This token saddles Mounts and
        // crews Vehicles as though its power were 2 greater.'"
        ("Back on Track", |t, n| {
            cr!("702.171a");
            let v = t.graveyard(P0, "Futurist Sentinel");
            let c = t.graveyard(P0, "Grizzly Bears");
            let ring = t.graveyard(P0, "Sol Ring");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(v)]);
            offers(t, &[obj(v), obj(c)], &[obj(ring), obj(theirs)]);
            assert!(t.on_battlefield(v) && !t.on_battlefield(c));
            assert_eq!(ntok(t, P0), 1);
            let p = toks(t, P0, 1, tok(&["Pilot"], (1, 1), &[], &[]))[0];
            // Alone it crews 3 but not 4, and saddles 3 but not 4.
            let v = t.g.current(v);
            let v4 = t.battlefield(P0, "Cybership");
            let m3 = t.battlefield(P0, "Giant Beaver");
            let m4 = t.battlefield(P0, "Unswerving Sloth");
            t.g.tap(m3);
            t.g.tap(m4);
            for (x, ok) in [(v4, false), (m4, false), (v, true), (m3, true)] {
                t.answer_choose(P0, &[obj(p)]);
                assert_eq!(t.activate(P0, x, 0, &[]).is_ok(), ok);
                t.clear_answers();
                assert_eq!(tapped(t, p), ok);
                t.resolve_all();
                t.g.untap(p);
            }
            assert!(is_a(t, v, CardType::Creature) && !is_a(t, v4, CardType::Creature));
            assert!(t.obj_now(m3).saddled && !t.obj_now(m4).saddled);
            // An ordinary 1/1 doesn't crew 3.
            let first = v;
            let v = t.battlefield(P0, "Futurist Sentinel");
            t.g.tap(p);
            t.g.tap(first);
            let gob = t.battlefield(P0, "Raging Goblin");
            t.answer_choose(P0, &[obj(gob)]);
            assert!(t.activate(P0, v, 0, &[]).is_err());
            // The creature card.
            t.clear_answers();
            cast_resolve(t, P0, n, &[obj(c)]);
            assert!(t.on_battlefield(c));
            assert_eq!(ntok(t, P0), 2);
        }),
    ]);
}

#[test]
fn a_creature_changed_and_a_token() {
    cr!("611.2a", "514.2", "111.10b", "608.2b");
    cases(&[
        // "Target creature gets +1/+2 and gains deathtouch until end of turn. Create a Food
        // token."
        ("Shelob's Ambush", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(b)]);
            offers(t, &[obj(b), obj(theirs)], &[obj(ring)]);
            assert_eq!((pt(t, b), pt(t, theirs)), ((3, 4), (2, 2)));
            works(t, b, &[K::Deathtouch]);
            assert!(!kw(t, theirs, K::Deathtouch));
            assert_eq!(ntok(t, P0), 1);
            let f = predefined(t, P0, 1, "Food")[0];
            after_turn(t);
            assert_eq!(pt(t, b), (2, 2));
            assert!(!kw(t, b, K::Deathtouch));
            eat(t, f);
            ruling!(
                "Shelob's Ambush",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. You won't create any Food tokens."
            );
            cast_losing_target(t, n, theirs);
            assert_eq!(ntok(t, P0), 0);
        }),
        // "Target creature gets +X/+X until end of turn. Create a 1/1 green and white Citizen
        // creature token."
        ("Luxurious Libation", |t, n| {
            cr!("107.3a");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_x(t, n, 3, &[obj(b)]);
            offers(t, &[obj(b), obj(theirs)], &[obj(ring)]);
            assert_eq!((pt(t, b), pt(t, theirs)), ((5, 5), (2, 2)));
            assert_eq!(ntok(t, P0), 1);
            let c = || tok(&["Citizen"], (1, 1), &[White, Green], &[]);
            toks(t, P0, 1, c());
            after_turn(t);
            assert_eq!(pt(t, b), (2, 2), "until end of turn");
            toks(t, P0, 1, c());
        }),
        // "Target creature you control deals damage equal to its power to target creature
        // you don't control. Create a Food token."
        ("Stew the Coneys", |t, n| {
            cr!("120.3");
            let g = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P1, "Craw Wurm");
            let d = t.battlefield(P1, "Grizzly Bears");
            let rocks = [P0, P1].map(|p| obj(t.battlefield(p, "Bonesplitter")));
            let from = target_choices(t, P0).len();
            cast_resolve(t, P0, n, &[obj(g), obj(c)]);
            let ch = target_choices(t, P0)[from..].to_vec();
            assert_eq!(ch.len(), 2);
            assert!(ch[0].contains(&obj(g)) && ch[0].contains(&obj(w)));
            assert!(!ch[0].contains(&obj(c)) && !ch[0].contains(&obj(d)));
            assert!(ch[1].contains(&obj(c)) && ch[1].contains(&obj(d)));
            assert!(!ch[1].contains(&obj(g)) && !ch[1].contains(&obj(w)));
            for s in &ch {
                assert!(rocks.iter().all(|r| !s.contains(r)), "creatures");
            }
            assert_eq!(damage(t, c), 3, "the Giant's power");
            assert_eq!(damage(t, g), 0, "it isn't a fight");
            assert!(t.on_battlefield(d) && damage(t, d) == 0);
            let by_giant = t.g.turn_events.iter().any(|e| {
                matches!(e, Event::Damage { source, amount: 3, combat: false, .. }
                    if *source == g)
            });
            assert!(by_giant, "the Giant deals it");
            assert_eq!(ntok(t, P0), 1);
            let f = predefined(t, P0, 1, "Food")[0];
            eat(t, f);
            // P0's creature is gone: no damage, but still a Food.
            *t = TestGame::new(2);
            let g = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P1, "Craw Wurm");
            let s = pay(t, P0, n);
            t.cast(P0, s).target(g).target(c).go();
            kill(t, g);
            t.resolve();
            assert_eq!((damage(t, c), ntok(t, P0)), (0, 1));
        }),
        // "Target creature you control gains hexproof until end of turn. Create a Royal Role
        // token attached to that creature."
        ("Royal Treatment", |t, n| {
            cr!("111.10m", "303.7", "702.11b", "702.21a");
            let b = t.battlefield(P0, "Craw Wurm");
            let other = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Mox Ruby");
            t.g.tap(ring);
            cast_resolve(t, P0, n, &[obj(b)]);
            offers(t, &[obj(b), obj(other)], &[obj(theirs), obj(ring)]);
            assert_eq!(ntok(t, P0), 1);
            role(t, "Royal", b);
            assert_eq!((pt(t, b), pt(t, other)), ((7, 5), (2, 2)));
            assert!(kw(t, b, K::Hexproof) && !kw(t, other, K::Hexproof));
            assert!(kw(t, b, K::Ward) && !kw(t, other, K::Ward));
            // Hexproof this turn, ward {1} afterward.
            cast_resolve(t, P1, "Lightning Bolt", &[obj(theirs)]);
            let o = target_choices(t, P1).pop().unwrap();
            assert!(!o.contains(&obj(b)) && o.contains(&obj(other)));
            assert!(!t.on_battlefield(theirs), "ward is only the creature's");
            after_turn(t);
            assert!(!kw(t, b, K::Hexproof));
            assert_eq!(pt(t, b), (7, 5));
            let spare = t.named_on_battlefield("Mountain")[0];
            t.g.tap(spare);
            cast_resolve(t, P1, "Lightning Bolt", &[obj(b)]);
            assert_eq!(damage(t, b), 0, "ward: they can't pay");
            mana(t, P1, "1");
            t.answer_yes(P1, true);
            cast_resolve(t, P1, "Lightning Bolt", &[obj(b)]);
            assert_eq!(untapped_lands(t, P1), 0, "ward {{1}}");
            assert_eq!(damage(t, b), 3);
        }),
    ]);
}

#[test]
fn the_owner_puts_it_into_their_library_and_you_create() {
    cr!("608.2c", "111.2", "111.10v", "702.147a");
    cases(&[
        // "Target creature's owner puts it on their choice of the top or bottom of their
        // library. You create a 2/2 black Zombie creature token with decayed."
        ("Revenge of the Drowned", |t, n| {
            // P0 owns it: P0 chooses, though P1 controls it.
            let a = lent(t, P0, P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a), obj(b)], &[obj(ring)]);
            assert_eq!(last_options(t).len(), 2);
            assert_eq!(t.zone(a), Zone::Library(P0));
            assert_eq!(t.g.player(P0).library[0], t.g.current(a), "the bottom");
            t.answer(P1, DecisionKind::Option, Answer::Index(0));
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.zone(b), Zone::Library(P1));
            assert_eq!(top(t, P1), t.g.current(b), "the top");
            let choosers: Vec<PlayerId> = t
                .asked()
                .iter()
                .filter(|(_, d)| matches!(d, Decision::ChooseOption { .. }))
                .map(|(p, _)| *p)
                .collect();
            assert_eq!(choosers, vec![P0, P1], "the owner's choice");
            assert_eq!((ntok(t, P0), ntok(t, P1)), (2, 0));
            let z = toks(t, P0, 2, tok(&["Zombie"], (2, 2), &[Black], &[K::Decayed]));
            ruling!(
                "Revenge of the Drowned",
                "Creatures with decayed that enter the battlefield during your turn may not attack until your next turn."
            );
            let bears = t.battlefield(P0, "Grizzly Bears");
            swing(t, &[(bears, pl(P1))], &[]);
            assert_eq!(could_attack(t), vec![bears], "no haste");
            check_decayed(t, z[0]);
        }),
        // "Target creature's owner puts it on their choice of the top or bottom of their
        // library. You create a Mutagen token."
        ("Return to the Sewers", |t, n| {
            let a = lent(t, P0, P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a), obj(b)], &[obj(ring)]);
            assert_eq!(t.zone(a), Zone::Library(P0));
            assert_eq!(top(t, P0), t.g.current(a), "the top");
            t.answer(P1, DecisionKind::Option, Answer::Index(1));
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.zone(b), Zone::Library(P1));
            assert_eq!(t.g.player(P1).library[0], t.g.current(b), "the bottom");
            assert_eq!((ntok(t, P0), ntok(t, P1)), (2, 0));
            let m = predefined(t, P0, 2, "Mutagen")[0];
            use_mutagen(t, m);
            ruling!(
                "Return to the Sewers",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. The Mutagen token won't be created."
            );
            let c = t.battlefield(P1, "Hill Giant");
            cast_losing_target(t, n, c);
            assert_eq!(ntok(t, P0), 1);
        }),
    ]);
}

#[test]
fn attacking_tokens_and_a_sweeper() {
    cr!("508.4", "508.3a", "603.7b", "701.8a", "702.164a", "107.3a");
    cases(&[
        // "Whenever a creature you control attacks this turn, create a 1/1 green and white
        // Citizen creature token that's tapped and attacking." (Indulge, of Indulge //
        // Excess.)
        ("Indulge // Excess", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.hand(P0, n);
            cast_for(t, c, CastMethod::Half(0), "2R", &[]);
            assert_eq!(ntok(t, P0), 0);
            // One that came under your control later counts too.
            let g = t.battlefield(P0, "Hill Giant");
            declare(t, &[(b, pl(P1)), (g, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.resolve_all();
            // Two, not more: the Citizens weren't declared as attackers.
            assert_eq!((ntok(t, P0), ntok(t, P1)), (2, 0));
            let ts = toks(t, P0, 2, tok(&["Citizen"], (1, 1), &[White, Green], &[]));
            assert!(ts.iter().all(|x| tapped(t, *x)), "tapped");
            let att: Vec<_> =
                t.g.combat
                    .as_ref()
                    .unwrap()
                    .attackers
                    .iter()
                    .map(|a| a.id)
                    .collect();
            assert!(ts.iter().all(|x| att.contains(x)), "attacking");
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 20 - 2 - 3 - 1 - 1);
            // Not on your next turn.
            t.advance_to(P1, Step::PrecombatMain);
            t.advance_to(P0, Step::PrecombatMain);
            declared(t, &[b]);
            assert_eq!(ntok(t, P0), 2, "this turn");
        }),
        // "You gain X life. Create X 1/1 colorless Phyrexian Mite artifact creature tokens
        // with toxic 1 and 'This token can't block.' If X is 5 or more, destroy all other
        // creatures."
        ("White Sun's Twilight", |t, n| {
            let mite = || tok(&["Phyrexian", "Mite"], (1, 1), &[], &[K::Toxic]).artifact();
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_x(t, n, 4, &[]);
            assert_eq!((t.life(P0), t.life(P1)), (24, 20));
            assert_eq!(ntok(t, P0), 4);
            let first = toks(t, P0, 4, mite());
            assert!(t.on_battlefield(mine) && t.on_battlefield(theirs), "X is 4");
            cast_x(t, n, 5, &[]);
            assert_eq!(t.life(P0), 29);
            assert!(!t.on_battlefield(mine) && !t.on_battlefield(theirs));
            assert!(
                first.iter().all(|x| !t.on_battlefield(*x)),
                "other creatures"
            );
            assert!(t.on_battlefield(ring), "creatures");
            assert_eq!(ntok(t, P0), 5);
            let ts = toks(t, P0, 5, mite());
            // They can't block; toxic 1.
            let w = t.battlefield(P0, "Wall of Ice");
            let g = t.battlefield(P1, "Hill Giant");
            t.advance_to(P1, Step::PrecombatMain);
            declare(t, &[(g, pl(P0))]);
            t.advance_to(P1, Step::EndOfCombat);
            let b = could_block(t, P0);
            assert!(b.contains(&w) && !b.contains(&ts[0]), "it can't block");
            t.advance_to(P0, Step::PrecombatMain);
            swing(t, &[(ts[0], pl(P1)), (ts[1], pl(P1))], &[]);
            assert_eq!((t.life(P1), poison(t, P1)), (18, 2));
        }),
    ]);
}
