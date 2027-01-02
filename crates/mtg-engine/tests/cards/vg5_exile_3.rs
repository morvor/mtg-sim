//! verified-gap-5: spells that exile, part 3: cards exiled from hands and graveyards,
//! spells that exile themselves, and spells that care about the zone they were cast from.

#![allow(dead_code)]

use super::vg5_common::*;
use super::vg5_discard_common::showed;
use super::vg5_exile::*;
use super::vg5_exile_2::{lives, p1_attacks};
use mtg_engine::decision::{Action, Decision, SpecialAction};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The cards or permanents `p` chose among, for each such choice.
fn chosen_among(t: &TestGame, p: PlayerId) -> Vec<Vec<Entity>> {
    t.offered()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .collect()
}

const FLASHBACK: CastMethod = CastMethod::Keyword(KeywordKind::Flashback);

#[test]
fn vg5_spells_that_exile_themselves() {
    cr!("608.2c", "701.13a", "115.1");
    cases(&[
        ("Ascend from Avernus", |t, n| {
            // "Return all creature and planeswalker cards with mana value X or less from your
            // graveyard to the battlefield. Exile Ascend from Avernus."
            cr!("107.3a");
            let back = [
                t.graveyard(P0, "Trained Armodon"),
                t.graveyard(P0, "Jace Beleren"),
                t.graveyard(P0, "Grizzly Bears"),
            ];
            let stay = [
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P0, "Garruk Wildspeaker"),
                t.graveyard(P0, "Bonesplitter"),
                t.graveyard(P0, "Opt"),
            ];
            let theirs = t.graveyard(P1, "Grizzly Bears");
            let c = pay(t, P0, n);
            mana(t, P0, "CCC");
            t.cast(P0, c).x(3).go();
            assert_eq!(t.g.max_mana_available(P0), 0);
            t.resolve_all();
            for b in back {
                assert!(t.on_battlefield(b) && !tapped(t, b));
                assert_eq!(t.obj_now(b).controller, P0);
            }
            assert_eq!(t.counters(back[1], "loyalty"), 3);
            assert!(stay.iter().all(|c| t.zone(*c) == Zone::Graveyard(P0)));
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            assert!(exiled(t, c), "itself");
        }),
        ("Flood of Recollection", |t, n| {
            // "Return target instant or sorcery card from your graveyard to your hand. Exile
            // Flood of Recollection."
            let instant = t.graveyard(P0, "Opt");
            let sorcery = t.graveyard(P0, "Divination");
            let creature = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Opt");
            let c = cast_resolve(t, P0, n, &[obj(instant)]);
            offers(
                t,
                &[obj(instant), obj(sorcery)],
                &[obj(creature), obj(theirs)],
            );
            assert_eq!(t.zone(instant), Zone::Hand(P0));
            assert_eq!(t.zone(sorcery), Zone::Graveyard(P0));
            assert!(exiled(t, c), "itself");
            // Its only target gone, it doesn't resolve: none of its effects happen.
            cr!("608.2b");
            cast_losing_target(t, n, sorcery);
        }),
        ("Retrieve", |t, n| {
            // "Return up to one target creature card and up to one target noncreature
            // permanent card from your graveyard to your hand. Exile Retrieve."
            cr!("115.6");
            let creature = t.graveyard(P0, "Hill Giant");
            let myr = t.graveyard(P0, "Darksteel Myr");
            let land = t.graveyard(P0, "Forest");
            let axe = t.graveyard(P0, "Bonesplitter");
            let opt = t.graveyard(P0, "Opt");
            let theirs = [t.graveyard(P1, "Hill Giant"), t.graveyard(P1, "Forest")];
            let c = cast_resolve(t, P0, n, &[obj(creature), obj(land)]);
            let ts = target_choices(t, P0);
            assert_eq!(ts, [[obj(creature), obj(myr)], [obj(land), obj(axe)]]);
            assert_eq!(target_bounds(t), (0, 1), "up to one");
            assert_eq!(t.zone(creature), Zone::Hand(P0));
            assert_eq!(t.zone(land), Zone::Hand(P0));
            assert!([myr, axe, opt]
                .iter()
                .all(|c| t.zone(*c) == Zone::Graveyard(P0)));
            assert!(theirs.iter().all(|c| t.zone(*c) == Zone::Graveyard(P1)));
            assert!(exiled(t, c), "itself");
            // Only the second.
            let c = pay(t, P0, n);
            t.cast(P0, c).targets(&[]).target(axe).go();
            t.resolve_all();
            assert_eq!(t.zone(axe), Zone::Hand(P0));
            assert_eq!(t.zone(myr), Zone::Graveyard(P0));
            assert!(exiled(t, c));
            // Neither.
            let c = pay(t, P0, n);
            t.cast(P0, c).targets(&[]).targets(&[]).go();
            t.resolve_all();
            assert_eq!(t.zone(myr), Zone::Graveyard(P0));
            assert!(exiled(t, c));
        }),
        ("Ultimate Magic: Holy", |t, n| {
            // "Permanents you control gain indestructible until end of turn. If this spell was
            // cast from exile, prevent all damage that would be dealt to you this turn."
            // "Foretell {2}{W}"
            cr!("702.143a", "702.12b", "611.2c", "615.1");
            let board = |t: &mut TestGame| {
                [
                    t.battlefield(P0, "Hill Giant"),
                    t.battlefield(P0, "Glorious Anthem"),
                    t.battlefield(P1, "Colossal Dreadmaw"),
                ]
            };
            let shock = |t: &mut TestGame, at: Entity| {
                cast_resolve(t, P1, "Shock", &[at]);
            };
            // Cast from hand.
            let [giant, anthem, theirs] = board(t);
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P0, "Hill Giant");
            for (c, there) in [
                (giant, true),
                (anthem, true),
                (theirs, false),
                (late, false),
            ] {
                kill(t, c);
                assert_eq!(t.on_battlefield(c), there, "{c:?}");
            }
            shock(t, pl(P0));
            assert_eq!(lives(t, 2), [18, 20], "not cast from exile");
            after_turn(t);
            kill(t, giant);
            assert!(!t.on_battlefield(giant), "until end of turn");
            // Foretold, then cast on P1's turn.
            let mut t = TestGame::new(2);
            let [giant, anthem, theirs] = board(&mut t);
            let c = t.hand(P0, n);
            mana(&mut t, P0, "WCC");
            t.g.turn.priority = Some(P0);
            t.g.take_action(P0, Action::Special(SpecialAction::Foretell { card: c }));
            t.g.flush_events();
            assert!(exiled(&t, c));
            for l in lands_of(&t, P0) {
                t.g.untap(l);
            }
            let c = t.g.current(c);
            assert_eq!(ways(&mut t, P0, c), vec![], "on a later turn");
            t.advance_to(P1, Step::PrecombatMain);
            p1_attacks(&mut t, &[theirs]);
            let foretell = CastMethod::Keyword(KeywordKind::Foretell);
            t.cast(P0, c).method(foretell).go();
            t.resolve_all();
            kill(&mut t, anthem);
            assert!(t.on_battlefield(anthem));
            shock(&mut t, pl(P0));
            shock(&mut t, obj(giant));
            assert_eq!(damage(&t, giant), 2, "only damage to P0");
            shock(&mut t, pl(P1));
            t.advance_to(P1, Step::PostcombatMain);
            assert_eq!(lives(&t, 2), [20, 18], "combat damage too");
            t.advance_to(P0, Step::Upkeep);
            shock(&mut t, pl(P0));
            assert_eq!(lives(&t, 2), [18, 18], "that turn only");
        }),
    ]);
}

#[test]
fn vg5_exiling_from_hands_and_graveyards() {
    cr!("701.13a", "115.1", "608.2d");
    cases(&[
        ("Ruthless Negotiation", |t, n| {
            // "Target opponent exiles a card from their hand. If this spell was cast from a
            // graveyard, draw a card." "Flashback {4}{B}"
            cr!("702.34a");
            *t = TestGame::new(3);
            let cs = [
                t.hand(P1, "Opt"),
                t.hand(P1, "Forest"),
                t.hand(P1, "Hill Giant"),
            ];
            let mine = t.hand(P0, "Opt");
            t.answer_choose(P1, &[obj(cs[1])]);
            let c = cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            assert_eq!(last_choice(t), (P1, 1, 1), "P1 chooses");
            assert_eq!(last_offered(t), cs.map(obj));
            assert!(exiled(t, cs[1]));
            assert_eq!(t.hand_size(P1), 2);
            assert_eq!(hand_ids(t, P0), vec![mine], "no card drawn");
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            // Cast from the graveyard.
            let c = t.g.current(c);
            mana(t, P0, "BCCCC");
            t.answer_choose(P1, &[obj(cs[2])]);
            t.cast(P0, c).method(FLASHBACK).target(P1).go();
            t.resolve_all();
            assert!(exiled(t, cs[2]) && exiled(t, c));
            assert_eq!([t.hand_size(P0), t.hand_size(P1)], [2, 1]);
        }),
        ("Ego Drain", |t, n| {
            // "Target opponent reveals their hand. You choose a nonland card from it. That
            // player discards that card. If you don't control a Faerie, exile a card from your
            // hand."
            cr!("701.9a", "701.20a");
            let cs = [
                t.hand(P1, "Opt"),
                t.hand(P1, "Hill Giant"),
                t.hand(P1, "Forest"),
            ];
            t.battlefield(P1, "Cloud Sprite");
            t.graveyard(P0, "Cloud Sprite");
            let mine = [t.hand(P0, "Forest"), t.hand(P0, "Opt")];
            t.answer_choose(P0, &[obj(cs[1])]);
            t.answer_choose(P0, &[obj(mine[0])]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1)], &[pl(P0)]);
            showed(t, P1, &cs);
            assert_eq!(t.zone(cs[1]), Zone::Graveyard(P1));
            assert_eq!(t.hand_size(P1), 2);
            assert_eq!(last_choice(t), (P0, 1, 1));
            assert_eq!(last_offered(t), mine.map(obj));
            assert!(exiled(t, mine[0]));
            assert_eq!(hand_ids(t, P0), vec![mine[1]]);
            // P0 controls a Faerie.
            let sprite = t.battlefield(P0, "Cloud Sprite");
            t.answer_choose(P0, &[obj(cs[0])]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(chosen_among(t, P0).len(), 3, "P0 chooses P1's card");
            assert_eq!(t.zone(cs[0]), Zone::Graveyard(P1));
            assert_eq!(hand_ids(t, P0), vec![mine[1]], "nothing exiled");
            // Only a land card in P1's hand, and no Faerie: P0 exiles a card all the same.
            kill(t, sprite);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hand_ids(t, P1), vec![cs[2]], "not a land card");
            assert!(exiled(t, mine[1]));
            // The choice among P1's cards: every nonland one.
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Cloud Sprite");
            let cs = ["Opt", "Hill Giant", "Forest"].map(|c| t.hand(P1, c));
            cast_resolve(&mut t, P0, n, &[pl(P1)]);
            assert_eq!(chosen_among(&t, P0), [[obj(cs[0]), obj(cs[1])]]);
        }),
        ("Intimidation Tactics", |t, n| {
            // "Target opponent reveals their hand. You choose an artifact or creature card
            // from it. Exile that card."
            cr!("701.20a");
            let axe = t.hand(P1, "Bonesplitter");
            let giant = t.hand(P1, "Hill Giant");
            let others = [
                t.hand(P1, "Opt"),
                t.hand(P1, "Forest"),
                t.hand(P1, "Glorious Anthem"),
            ];
            t.answer_choose(P0, &[obj(giant)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1)], &[pl(P0)]);
            showed(t, P1, &[&[axe, giant][..], &others].concat());
            assert_eq!(last_choice(t), (P0, 1, 1));
            assert_eq!(last_offered(t), [obj(axe), obj(giant)]);
            assert!(exiled(t, giant));
            assert_eq!(t.hand_size(P1), 4);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(exiled(t, axe));
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hand_ids(t, P1), others, "no artifact or creature card");
        }),
        ("Tombfire", |t, n| {
            // "Target player exiles all cards with flashback from their graveyard."
            cr!("702.34a");
            let gone = [
                t.graveyard(P1, "Deep Analysis"),
                t.graveyard(P1, "Think Twice"),
            ];
            let stay = [t.graveyard(P1, "Opt"), t.graveyard(P1, "Hill Giant")];
            let mine = t.graveyard(P0, "Think Twice");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[]);
            assert!(gone.iter().all(|c| exiled(t, *c)));
            assert!(stay.iter().all(|c| t.zone(*c) == Zone::Graveyard(P1)));
            assert_eq!(t.zone(mine), Zone::Graveyard(P0));
            // Cards that an effect gives flashback have it: Past in Flames.
            let opt = t.graveyard(P0, "Opt");
            let giant = t.graveyard(P0, "Hill Giant");
            cast_resolve(t, P0, "Past in Flames", &[]);
            cast_resolve(t, P0, n, &[pl(P0)]);
            assert!(exiled(t, opt) && exiled(t, mine));
            assert_eq!(t.zone(giant), Zone::Graveyard(P0));
        }),
        ("Transgress the Mind", |t, n| {
            // "Target player reveals their hand. You choose a card from it with mana value 3 or
            // greater and exile that card."
            cr!("202.3", "701.20a");
            let three = t.hand(P1, "Trained Armodon");
            let four = t.hand(P1, "Moat");
            let two = t.hand(P1, "Grizzly Bears");
            let land = t.hand(P1, "Forest");
            t.answer_choose(P0, &[obj(three)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[]);
            showed(t, P1, &[three, four, two, land]);
            assert_eq!(last_choice(t), (P0, 1, 1));
            assert_eq!(last_offered(t), [obj(three), obj(four)]);
            assert!(exiled(t, three));
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(exiled(t, four));
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hand_ids(t, P1), [two, land], "nothing to choose");
        }),
        ("Ashnod's Intervention", |t, n| {
            // "Until end of turn, target creature gets +2/+0 and gains 'When this creature dies
            // or is put into exile from the battlefield, return it to its owner's hand.'"
            cr!("603.6c", "611.2a", "400.3");
            let giant = t.battlefield(P0, "Hill Giant");
            // P0 controls it, P1 owns it.
            let stolen = t.battlefield(P0, "Trained Armodon");
            owned_by(t, stolen, P1);
            let theirs = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(giant)]);
            offers(t, &[obj(giant), obj(stolen), obj(theirs)], &[obj(axe)]);
            assert_eq!((pt(t, giant), pt(t, theirs)), ((5, 3), (3, 3)));
            kill(t, giant);
            assert_eq!(t.zone(giant), Zone::Hand(P0), "it died");
            kill(t, theirs);
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1), "not targeted");
            cast_resolve(t, P0, n, &[obj(stolen)]);
            t.g.move_object(stolen, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(t.zone(stolen), Zone::Hand(P1), "exiled; its owner's hand");
            // Neither lasts.
            let giant = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(giant)]);
            after_turn(t);
            assert_eq!(pt(t, giant), (3, 3));
            kill(t, giant);
            assert_eq!(t.zone(giant), Zone::Graveyard(P0));
        }),
    ]);
}
