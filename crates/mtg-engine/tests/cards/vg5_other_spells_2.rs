//! verified-gap-5: spells of mixed kinds, part 2: cards put on or into libraries (tucks, on
//! top, second from the top, the owner's choice of an end), looking at a hand, spell mastery,
//! an extra turn, a color change and "can't be countered".

#![allow(dead_code)]

use super::vg5_common::*;
use super::vg5_other_spells::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

/// The card on the bottom of `p`'s library.
fn bottom(t: &TestGame, p: PlayerId) -> ObjectId {
    t.g.player(p).library[0]
}

/// Asserts that `id` is on top of `p`'s library.
fn on_top(t: &TestGame, id: ObjectId, p: PlayerId) {
    assert_eq!(top(t, p), t.g.current(id), "on top of {p:?}'s library");
}

/// Ends the current turn: the player whose turn is next.
fn next_player(t: &mut TestGame) -> PlayerId {
    t.advance_to_step(Step::End);
    t.advance_to_step(Step::Upkeep);
    t.g.turn.active
}

#[test]
fn vg5_look_at_a_hand_and_search() {
    cr!("608.2c", "115.1");
    cases(&[
        // "Look at target opponent's hand. / Draw a card."
        ("Sorcerous Sight", |t, n| {
            cr!("701.20e", "121.1");
            *t = TestGame::new(3);
            let cards = ["Opt", "Hill Giant"].map(|c| t.hand(P1, c));
            t.hand(P2, "Shock");
            t.library_top(P0, "Forest");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            // Looked at by P0 alone: nothing was revealed, and the cards stay.
            let log = t.dump_log();
            let line = log
                .lines()
                .find(|l| l.contains("looks at"))
                .expect("a look");
            assert!(line.contains("P0 looks at P1's hand"), "{line}");
            assert!(line.contains("Opt") && line.contains("Hill Giant"));
            assert!(!log.contains("Shock"), "not P2's hand");
            assert!(t.g.reveals.revealed.is_empty());
            assert!(cards.iter().all(|c| t.zone(*c) == Zone::Hand(P1)));
            assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), [1, 2, 1]);
            assert!(t.in_hand(P0, "Forest"), "drew a card");
        }),
        // "Search your library for a card, put that card into your hand, then shuffle. /
        // Spell mastery — If there are two or more instant and/or sorcery cards in your
        // graveyard, add {B}{B}{B}."
        ("Dark Petition", |_, n| {
            cr!("701.23a", "701.24a", "106.4", "608.2n");
            ruling!(
                "Dark Petition",
                "The spell itself won’t count because it’s still on the stack as you make this check."
            );
            // P0's graveyard; the black mana added.
            let go = |graveyard: &[&str]| {
                let mut t = TestGame::new(2);
                for c in graveyard {
                    t.graveyard(P0, c);
                }
                // Neither creature cards nor an opponent's instants count.
                t.graveyard(P0, "Grizzly Bears");
                t.graveyard(P0, "Bonesplitter");
                t.graveyard(P1, "Shock");
                t.graveyard(P1, "Divination");
                let want = t.library_top(P0, "Forest");
                let other = t.library_top(P0, "Hill Giant");
                let size = t.library_size(P0);
                t.answer_choose(P0, &[obj(want)]);
                cast_resolve(&mut t, P0, n, &[]);
                assert_eq!(last_offered(&t).len(), size, "any card");
                assert_eq!(t.zone(want), Zone::Hand(P0));
                assert_eq!(t.zone(other), Zone::Library(P0));
                assert_eq!((t.hand_size(P0), t.library_size(P0)), (1, size - 1));
                assert!(shuffled(&t, P0));
                let b = pool(&t, P0, ManaType::B);
                assert_eq!(t.g.player(P0).mana_pool.total() as usize, b, "only {{B}}");
                b
            };
            assert_eq!(go(&["Shock", "Divination"]), 3, "an instant and a sorcery");
            assert_eq!(go(&["Shock", "Shock"]), 3);
            assert_eq!(go(&["Divination", "Divination", "Shock"]), 3, "not more");
            assert_eq!(
                go(&["Shock"]),
                0,
                "one, and Dark Petition itself doesn't count"
            );
            assert_eq!(go(&[]), 0);
        }),
    ]);
}

#[test]
fn vg5_put_into_a_library() {
    cr!("115.1", "608.2c", "400.7");
    cases(&[
        // "Put target artifact, creature, or enchantment on top of its owner's library."
        ("Banishment Decree", |t, n| {
            let yes =
                ["Bonesplitter", "Hill Giant", "Glorious Anthem"].map(|c| t.battlefield(P1, c));
            let mine = t.battlefield(P0, "Hill Giant");
            let no = ["Forest", "Jace Beleren"].map(|c| t.battlefield(P1, c));
            // P1 controls the Giant, P0 owns it.
            owned_by(t, yes[1], P0);
            for x in yes {
                cast_resolve(t, P0, n, &[obj(x)]);
                offers(t, &[obj(x), obj(mine)], &no.map(obj));
                on_top(t, x, if x == yes[1] { P0 } else { P1 });
            }
        }),
        // "Put target artifact or enchantment on top of its owner's library."
        ("Disempower", |t, n| {
            let yes = ["Bonesplitter", "Glorious Anthem", "Memnite"].map(|c| t.battlefield(P1, c));
            let mine = t.battlefield(P0, "Bonesplitter");
            let no = ["Forest", "Hill Giant", "Jace Beleren"].map(|c| t.battlefield(P1, c));
            owned_by(t, yes[1], P0);
            for x in yes {
                cast_resolve(t, P0, n, &[obj(x)]);
                offers(t, &[obj(x), obj(mine)], &no.map(obj));
                on_top(t, x, if x == yes[1] { P0 } else { P1 });
            }
        }),
        // {G/P} "Put target card from a graveyard on top of its owner's library."
        ("Noxious Revival", |t, n| {
            cr!("107.4f", "119.4");
            ruling!(
                "Noxious Revival",
                "If you're at 1 life or less, you can't pay 2 life."
            );
            let mine = t.graveyard(P0, "Forest");
            let theirs = t.graveyard(P1, "Shock");
            let no = [
                t.exile(P1, "Shock"),
                t.battlefield(P1, "Hill Giant"),
                t.hand(P1, "Shock"),
            ];
            // With {G}: no life.
            cast_resolve(t, P0, n, &[obj(theirs)]);
            offers(t, &[obj(mine), obj(theirs)], &no.map(obj));
            on_top(t, theirs, P1);
            assert_eq!(t.life(P0), 20);
            // Without green mana: 2 life.
            mana(t, P0, "U");
            let c = t.hand(P0, n);
            t.answer_targets(P0, &[obj(mine)]);
            t.cast(P0, c).go();
            assert_eq!(t.life(P0), 18);
            assert_eq!(untapped(t, P0, "Island"), 1);
            t.resolve_all();
            on_top(t, mine, P0);
            // At 1 life, only with {G}.
            let c = t.hand(P0, n);
            t.g.players[0].life = 1;
            assert_eq!(ways(t, P0, c), vec![]);
            mana(t, P0, "G");
            assert_eq!(ways(t, P0, c), [CastMethod::Normal]);
        }),
        // "Put target creature with power 4 or greater on the bottom of its owner's library."
        ("Eternal Isolation", |t, n| {
            let four = t.battlefield(P1, "Serra Angel");
            let six = t.battlefield(P0, "Craw Wurm");
            let three = t.battlefield(P1, "Hill Giant");
            // Power counts, not toughness: a 4/2 and a 2/4.
            let tough = t.battlefield(P1, "Alpine Grizzly");
            let spider = t.battlefield(P1, "Giant Spider");
            assert_eq!((pt(t, tough), pt(t, spider)), ((4, 2), (2, 4)));
            // An 8/6 that isn't a creature.
            let train = t.battlefield(P1, "Aradara Express");
            owned_by(t, tough, P0);
            for (x, owner) in [(four, P1), (tough, P0)] {
                cast_resolve(t, P0, n, &[obj(x)]);
                offers(
                    t,
                    &[obj(x), obj(six)],
                    &[obj(three), obj(spider), obj(train)],
                );
                assert_eq!(bottom(t, owner), t.g.current(x), "on the bottom");
            }
        }),
        // "This spell costs {2} less to cast if you control at least two creatures that share
        // a creature type. / Put target nonland permanent into its owner's library second
        // from the top."
        ("Synchronized Eviction", |t, n| {
            cr!("401.7", "601.2f");
            let giant = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            let mine = t.battlefield(P0, "Glorious Anthem");
            let forest = t.battlefield(P1, "Forest");
            owned_by(t, axe, P0);
            let tops = [P0, P1].map(|p| t.library_top(p, "Shock"));
            for (x, owner) in [(giant, P1), (axe, P0)] {
                cast_resolve(t, P0, n, &[obj(x)]);
                offers(t, &[obj(x), obj(mine)], &[obj(forest)]);
                on_top(t, tops[owner.idx()], owner);
                let lib = &t.g.player(owner).library;
                assert_eq!(lib[lib.len() - 2], t.g.current(x), "second from the top");
            }
            // An empty library: it goes on the bottom, the only place there is.
            let mut t = TestGame::new(2);
            t.g.players[1].library.clear();
            let giant = t.battlefield(P1, "Hill Giant");
            cast_resolve(&mut t, P0, n, &[obj(giant)]);
            assert_eq!(t.g.player(P1).library, [t.g.current(giant)]);
            // {2}{U} with two creatures of one type; two that share none don't do.
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Hill Giant");
            mana(&mut t, P0, "UC");
            let c = t.hand(P0, n);
            let third = t.battlefield(P0, "Wastes");
            assert_eq!(ways(&mut t, P0, c), vec![]);
            t.battlefield(P0, "Runeclaw Bear");
            assert_eq!(ways(&mut t, P0, c), [CastMethod::Normal]);
            t.g.tap(third);
            assert_eq!(ways(&mut t, P0, c), vec![], "{{2}} less, no more");
        }),
        // Mend the Wilds {G}: "Put target permanent card from your graveyard on top of your
        // library. (Then exile this card. You may cast the creature later from exile.)"
        ("Woodland Acolyte // Mend the Wilds", |t, n| {
            cr!("716.3d", "110.4a");
            ruling!(
                "Woodland Acolyte // Mend the Wilds",
                "its controller exiles it instead of putting it into its owner’s graveyard as it resolves"
            );
            let land = t.graveyard(P0, "Forest");
            let axe = t.graveyard(P0, "Bonesplitter");
            let instant = t.graveyard(P0, "Shock");
            let sorcery = t.graveyard(P0, "Divination");
            let theirs = t.graveyard(P1, "Bonesplitter");
            let onbf = t.battlefield(P0, "Hill Giant");
            mana(t, P0, "G");
            let c = t.hand(P0, n);
            t.cast(P0, c).method(CastMethod::Half(1)).target(land).go();
            offers(
                t,
                &[obj(land), obj(axe)],
                &[obj(instant), obj(sorcery), obj(theirs), obj(onbf)],
            );
            t.resolve_all();
            on_top(t, land, P0);
            assert_eq!(t.zone(c), Zone::Exile);
            // The creature, cast from exile, draws the card put on top.
            mana(t, P0, "WCC");
            let card = t.g.current(c);
            assert_eq!(ways(t, P0, card), [CastMethod::Normal]);
            t.cast(P0, card).go();
            t.resolve_all();
            assert_eq!(pt(t, card), (2, 2));
            assert_eq!(t.zone(land), Zone::Hand(P0));
        }),
    ]);
}

#[test]
fn vg5_library_choices() {
    cr!("608.2c", "608.2d", "401.4");
    cases(&[
        // "Target player chooses three cards from their hand and puts them on top of their
        // library in any order."
        ("Stunted Growth", |t, n| {
            let c = ["Opt", "Shock", "Forest", "Island", "Swamp"].map(|c| t.hand(P1, c));
            let mine = ["Opt", "Shock", "Forest"].map(|c| t.hand(P0, c));
            let size = t.library_size(P1);
            // P1 chooses the Opt, the Shock and the Island, and puts them there in the order
            // Shock, Opt, Island: the Island ends on top.
            t.answer_choose(P1, &[obj(c[0]), obj(c[1]), obj(c[3])]);
            t.answer(P1, DecisionKind::Order, Answer::Indices(vec![1, 0, 2]));
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[]);
            assert_eq!(last_offered(t), c.map(obj), "P1's hand");
            assert_eq!(choice_range(t), (3, 3), "three cards");
            assert_eq!(
                asked_of(t, P0, |d| matches!(d, Decision::ChooseEntities { .. })),
                0
            );
            assert_eq!(t.library_size(P1), size + 3);
            let lib = t.g.player(P1).library[size..].to_vec();
            assert_eq!(
                lib,
                [c[1], c[0], c[3]].map(|x| t.g.current(x)),
                "in P1's order"
            );
            assert_eq!(hand_ids(t, P1), [c[2], c[4]], "the rest stays in hand");
            assert!(mine.iter().all(|x| t.zone(*x) == Zone::Hand(P0)));
            // With two cards in hand, both go (CR 609.3).
            cr!("609.3");
            let size = t.library_size(P1);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!((t.hand_size(P1), t.library_size(P1)), (0, size + 2));
        }),
        // "Target player reveals the top four cards of their library. You choose two of those
        // cards and put them into that player's graveyard. Put the rest on top of their
        // library in any order."
        ("Bamboozle", |t, n| {
            cr!("701.20a");
            interp!("library-in-any-order-arranged-by-instructing-player");
            let fifth = t.library_top(P1, "Plains");
            let c = ["Opt", "Shock", "Forest", "Island"].map(|c| t.library_top(P1, c));
            let sizes = [P0, P1].map(|p| t.library_size(p));
            // P0 puts the Opt and the Island into the graveyard, and the Shock on top.
            t.answer_choose(P0, &[obj(c[0]), obj(c[3])]);
            t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[]);
            let mut o = last_offered(t);
            o.sort();
            assert_eq!(o, c.map(obj), "the top four, not the fifth");
            assert_eq!(choice_range(t), (2, 2), "two of them");
            assert_eq!([c[0], c[3]].map(|x| t.zone(x)), [Zone::Graveyard(P1); 2]);
            assert_eq!(t.graveyard_size(P1), 2);
            let order = t
                .asked()
                .into_iter()
                .rev()
                .find_map(|(p, d)| match d {
                    Decision::Order { items, .. } if p == P0 => Some(items),
                    _ => None,
                })
                .expect("P0 orders the rest");
            assert_eq!(order.len(), 2);
            assert!(order[1].starts_with("Shock"), "{order:?}");
            let lib = &t.g.player(P1).library;
            assert_eq!(lib.len(), sizes[1] - 2);
            let tail: Vec<_> = lib[lib.len() - 3..].to_vec();
            assert_eq!(tail, [fifth, c[2], c[1]].map(|x| t.g.current(x)));
            assert_eq!(t.library_size(P0), sizes[0]);
            // The four were revealed to everyone, and nothing else was.
            let log = t.dump_log();
            let shown: Vec<_> = log.lines().filter(|l| l.contains("P1 reveals")).collect();
            assert_eq!(shown.len(), 4, "{shown:?}");
            for x in ["Opt", "Shock", "Forest", "Island"] {
                assert!(shown.iter().any(|l| l.contains(x)), "{x} was revealed");
            }
            // Three cards left: two of them go.
            let mut t = TestGame::new(2);
            t.g.players[1].library.truncate(3);
            cast_resolve(&mut t, P0, n, &[pl(P1)]);
            assert_eq!((t.graveyard_size(P1), t.library_size(P1)), (2, 1));
        }),
        // "This spell costs {2} less to cast if a creature is attacking you. / The owner of
        // target spell or creature puts it on their choice of the top or bottom of their
        // library."
        ("Swat Away", |t, n| {
            cr!("601.2f", "701.6a");
            // The owner's choice: the options they had (P2 owns what P1 controls).
            let choose = |t: &mut TestGame, x: ObjectId, end: usize| {
                t.answer(P2, DecisionKind::Option, Answer::Index(end));
                cast_resolve(t, P0, n, &[obj(x)]);
                let is_option = |d: &Decision| matches!(d, Decision::ChooseOption { .. });
                assert_eq!(asked_of(t, P0, is_option) + asked_of(t, P1, is_option), 0);
                assert_eq!(last_options(t), ["Top of library", "Bottom of library"]);
                assert_eq!(t.zone(x), Zone::Library(P2));
            };
            for end in [0, 1] {
                let mut t = TestGame::new(3);
                let giant = t.battlefield(P1, "Hill Giant");
                owned_by(&mut t, giant, P2);
                let axe = t.battlefield(P1, "Bonesplitter");
                choose(&mut t, giant, end);
                offers(&t, &[], &[obj(axe)]);
                let at = if end == 0 {
                    top(&t, P2)
                } else {
                    bottom(&t, P2)
                };
                assert_eq!(at, t.g.current(giant));
            }
            // A spell: it leaves the stack without resolving, though it can't be countered.
            *t = TestGame::new(3);
            t.set_step(P2, Step::PrecombatMain);
            let s = on_stack(t, P2, "Surrak Dragonclaw", &[]);
            let instant = on_stack(t, P2, "Raise the Alarm", &[]);
            choose(t, s, 0);
            offers(t, &[obj(s), obj(instant)], &[]);
            on_top(t, s, P2);
            assert!(t.named_on_battlefield("Surrak Dragonclaw").is_empty());
            // {U}{U} while a creature is attacking P0, not while one is attacking P2 or a
            // planeswalker of P0's.
            for (at, can) in [(0, true), (1, false), (2, false)] {
                let mut t = TestGame::new(3);
                t.set_step(P1, Step::PrecombatMain);
                let giant = t.battlefield(P1, "Hill Giant");
                let jace = t.battlefield(P0, "Jace Beleren");
                let at = [pl(P0), pl(P2), obj(jace)][at];
                mana(&mut t, P0, "UU");
                let c = t.hand(P0, n);
                assert_eq!(ways(&mut t, P0, c), vec![], "no attack");
                declare(&mut t, &[(giant, at)]);
                t.advance_to(P1, Step::DeclareAttackers);
                assert!(t.g.is_attacking(giant));
                let w: &[CastMethod] = if can { &[CastMethod::Normal] } else { &[] };
                assert_eq!(ways(&mut t, P0, c), w);
                if can {
                    t.cast(P0, c).target(giant).go();
                    assert_eq!(t.g.max_mana_available(P0), 0);
                    t.resolve_all();
                    assert_eq!(t.zone(giant), Zone::Library(P1));
                }
            }
        }),
    ]);
}

#[test]
fn vg5_extra_turn_color_uncounterable() {
    cr!("608.2c");
    cases(&[
        // "Target player takes an extra turn after this one. Shuffle Beacon of Tomorrows into
        // its owner's library."
        ("Beacon of Tomorrows", |_, n| {
            cr!("500.7", "701.24a", "115.1");
            ruling!(
                "Beacon of Tomorrows",
                "If a Beacon is countered or doesn’t resolve, it’s put into its owner’s graveyard, not shuffled into the library."
            );
            for who in [P0, P1] {
                let mut t = TestGame::new(3);
                let size = t.library_size(P0);
                cast_resolve(&mut t, P0, n, &[pl(who)]);
                offers(&t, &[pl(P0), pl(P1), pl(P2)], &[]);
                assert_eq!(t.library_size(P0), size + 1);
                assert_eq!(t.g.find_in_zone(Zone::Library(P0), n).len(), 1);
                assert!(shuffled(&t, P0) && !shuffled(&t, P1));
                assert!(!t.in_graveyard(P0, n));
                // The extra turn, then the others as usual: one extra turn only.
                let turns = [0; 5].map(|_| next_player(&mut t));
                assert_eq!(turns, [who, P1, P2, P0, P1]);
            }
            // Countered: into the graveyard, and no extra turn.
            let mut t = TestGame::new(2);
            let size = t.library_size(P0);
            let b = on_stack(&mut t, P0, n, &[pl(P0)]);
            on_stack(&mut t, P1, "Counterspell", &[obj(b)]);
            t.resolve_all();
            assert!(countered(&t, b));
            assert!(t.in_graveyard(P0, n));
            assert_eq!(t.library_size(P0), size);
            assert_eq!(next_player(&mut t), P1);
        }),
        // Illusion {U}: "Target spell or permanent becomes the color of your choice until end
        // of turn."
        ("Illusion // Reality", |t, n| {
            cr!("105.3", "105.4", "400.7a", "514.2", "709.3");
            let half = CastMethod::Half(0);
            let strix = t.battlefield(P1, "Baleful Strix");
            let forest = t.battlefield(P1, "Forest");
            let other = t.battlefield(P1, "Hill Giant");
            let bears = on_stack(t, P0, "Grizzly Bears", &[]);
            // A permanent: the new color replaces its two colors.
            mana(t, P0, "U");
            let c = t.hand(P0, n);
            assert_eq!(
                ways(t, P0, c),
                [half.clone()],
                "{{2}}{{G}} is the other half"
            );
            pick_color(t, P0, Color::Red);
            t.cast(P0, c).method(half.clone()).target(strix).go();
            offers(
                t,
                &[obj(strix), obj(forest), obj(other), obj(bears)],
                &[pl(P0), pl(P1)],
            );
            t.resolve();
            assert_eq!(last_options(t), ["white", "blue", "black", "red", "green"]);
            assert_eq!(colors(t, strix), [Color::Red]);
            assert_eq!(colors(t, other), [Color::Red], "the Giant's own color");
            assert_eq!(colors(t, forest), vec![]);
            // A spell: it's blue, and so is the creature it becomes.
            mana(t, P0, "U");
            let c = t.hand(P0, n);
            pick_color(t, P0, Color::Blue);
            t.cast(P0, c).method(half).target(bears).go();
            t.resolve();
            assert_eq!(colors(t, bears), [Color::Blue]);
            assert_eq!(t.zone(bears), Zone::Stack);
            t.resolve_all();
            assert!(t.on_battlefield(bears));
            assert_eq!(colors(t, bears), [Color::Blue]);
            after_turn(t);
            assert_eq!(colors(t, bears), [Color::Green]);
            assert_eq!(colors(t, strix), [Color::Blue, Color::Black]);
        }),
        // "The next instant or sorcery spell you cast this turn can't be countered. / Draw a
        // card."
        ("Overmaster", |t, n| {
            cr!("101.2", "701.6a", "121.1");
            // `p`'s spell `s` meets a Counterspell of P1's: whether it's countered.
            let meets = |t: &mut TestGame, p: PlayerId, s: &str| {
                let targets: &[Entity] = if s == "Shock" { &[pl(P1)] } else { &[] };
                let id = on_stack(t, p, s, targets);
                on_stack(t, P1, "Counterspell", &[obj(id)]);
                t.resolve_all();
                countered(t, id)
            };
            cast_resolve(t, P0, n, &[]);
            assert_eq!([P0, P1].map(|p| t.hand_size(p)), [1, 0], "drew a card");
            // A creature spell, and another player's instant: neither is the next one.
            assert!(meets(t, P0, "Grizzly Bears"));
            assert!(meets(t, P1, "Raise the Alarm"));
            // The next one is a sorcery; the one after it is an ordinary spell again.
            assert!(!meets(t, P0, "Divination"));
            assert_eq!(t.hand_size(P0), 3, "it resolved");
            assert!(meets(t, P0, "Shock"));
            // An instant too.
            let mut t = TestGame::new(2);
            cast_resolve(&mut t, P0, n, &[]);
            assert!(!meets(&mut t, P0, "Shock"));
            assert_eq!(t.life(P1), 18);
            // This turn only.
            let mut t = TestGame::new(2);
            cast_resolve(&mut t, P0, n, &[]);
            after_turn(&mut t);
            assert!(meets(&mut t, P0, "Shock"));
        }),
    ]);
}
