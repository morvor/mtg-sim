//! CR 609.3: an effect does only as much as possible. "Its controller may search their library"
//! after "destroy up to one target land", "its owner's library" of a card that wasn't exiled and
//! the like name no one when there's no such object: then no one does it, certainly not the
//! spell's or ability's controller.

use mtg_engine::events::Event;
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Who has searched whose library, and whose were shuffled, since the turn's `from`th event.
fn searches(t: &TestGame, from: usize) -> (Vec<(PlayerId, PlayerId)>, Vec<PlayerId>) {
    let mut out = (vec![], vec![]);
    for e in t.g.turn_events.iter().skip(from) {
        match e {
            Event::Searched { player, library } => out.0.push((*player, *library)),
            Event::Shuffled { player } => out.1.push(*player),
            _ => {}
        }
    }
    out
}

/// The players asked a yes/no question or to choose an option.
fn asked(t: &TestGame) -> Vec<PlayerId> {
    let choice = |d: &Decision| matches!(d, Decision::YesNo { .. } | Decision::ChooseOption { .. });
    let of = t.asked().into_iter().filter(|(_, d)| choice(d));
    of.map(|(p, _)| p).collect()
}

#[test]
fn up_to_one_target_land_and_its_controller() {
    cr!("609.3", "115.6", "701.23a");
    // White Orchid Phantom: "When this creature enters, destroy up to one target nonbasic land.
    // Its controller may search their library for a basic land card, put it onto the battlefield
    // tapped, then shuffle."
    for land in [None, Some("Volcanic Island")] {
        let mut t = TestGame::new(3);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, "Plains");
        let land = land.map(|c| t.battlefield(P1, c));
        let mine = t.library_top(P0, "Forest");
        let theirs = t.library_top(P1, "Island");
        for p in [P0, P1] {
            t.answer_yes(p, true);
        }
        let from = t.g.turn_events.len();
        if let Some(l) = land {
            t.answer_targets(P0, &[Entity::Object(l)]);
        }
        t.enter(P0, "White Orchid Phantom");
        t.resolve_all();
        assert_eq!(t.zone(mine), Zone::Library(P0), "{}", t.dump_log());
        match land {
            None => {
                assert_eq!(searches(&t, from), (vec![], vec![]));
                assert_eq!(asked(&t), []);
                assert_eq!(t.zone(theirs), Zone::Library(P1));
            }
            Some(l) => {
                assert_eq!(t.zone(l), Zone::Graveyard(P1));
                assert_eq!(searches(&t, from), (vec![(P1, P1)], vec![P1]));
                assert_eq!(asked(&t), [P1]);
                assert_eq!(t.zone(theirs), Zone::Battlefield);
            }
        }
    }
}

#[test]
fn for_each_creature_exiled_this_way() {
    cr!("609.3", "701.23a", "702.96b");
    // Winds of Abandon: "Exile target creature you don't control. For each creature exiled this
    // way, its controller searches their library for a basic land card. Those players put those
    // cards onto the battlefield tapped, then shuffle. Overload {4}{W}{W}"
    for of in [vec![], vec![P2], vec![P1, P2]] {
        let mut t = TestGame::new(3);
        let mine = t.battlefield(P0, "Grizzly Bears");
        for p in &of {
            t.battlefield(*p, "Hill Giant");
        }
        t.lands(P0, "Plains", 6);
        let winds = t.hand(P0, "Winds of Abandon");
        let from = t.g.turn_events.len();
        t.cast(P0, winds)
            .method(CastMethod::Keyword(KeywordKind::Overload))
            .go();
        t.resolve_all();
        assert!(t.on_battlefield(mine));
        let each = of.iter().map(|p| (*p, *p)).collect();
        assert_eq!(searches(&t, from), (each, of), "{}", t.dump_log());
    }
}

#[test]
fn the_owner_of_a_card_that_wasnt_exiled() {
    cr!("609.3", "701.23a");
    // Deadly Cover-Up: "Destroy all creatures. If evidence was collected, exile a card from an
    // opponent's graveyard. Then search its owner's graveyard, hand, and library for any number
    // of cards with that name and exile them. That player shuffles, then draws a card for each
    // card exiled from their hand this way."
    for shock in [false, true] {
        let mut t = TestGame::new(3);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let evidence = t.graveyard(P0, "Craw Wurm");
        let theirs = shock.then(|| t.graveyard(P2, "Shock"));
        t.lands(P0, "Swamp", 5);
        let spell = t.hand(P0, "Deadly Cover-Up");
        let from = t.g.turn_events.len();
        t.cast(P0, spell).kicked(true).go();
        assert_eq!(t.zone(evidence), Zone::Exile);
        let library = t.library_size(P0);
        t.resolve_all();
        assert_eq!(t.zone(bears), Zone::Graveyard(P0));
        assert_eq!(t.library_size(P0), library);
        let want = match theirs {
            None => (vec![], vec![]),
            Some(c) => {
                assert_eq!(t.zone(c), Zone::Exile);
                (vec![(P0, P2)], vec![P2])
            }
        };
        assert_eq!(searches(&t, from), want, "{}", t.dump_log());
    }
}

/// What each player has: cards in their library, hand and graveyard, permanents, life.
fn state(t: &TestGame) -> Vec<[usize; 5]> {
    let of = |p: &PlayerId| {
        let there = t.g.permanents().filter(|o| o.controller == *p).count();
        let cards = [t.library_size(*p), t.hand_size(*p), t.graveyard_size(*p)];
        [cards[0], cards[1], cards[2], there, t.life(*p) as usize]
    };
    [P0, P1].iter().map(of).collect()
}

#[test]
fn without_a_target_nothing_happens() {
    cr!("609.3", "115.6");
    // "When this creature enters, exile up to one target creature. That creature's controller
    // gains life equal to its power", "... Its controller creates a 3/3 colorless Golem artifact
    // creature token", "... the owner of up to one other target nonland permanent puts it on
    // their choice of the top or bottom of their library", and the like.
    for card in [
        "Amphin Mutineer",
        "Azog, Moria's Ruin",
        "Captain Marvel, Shooting Star",
        "Cavalier of Dawn",
        "Commander Sofia Daguerre",
        "Faller's Faithful",
        "Plan for All Outcomes",
        "Solitude",
        "Subtlety",
        "White Orchid Phantom",
        "Zulaport Duelist",
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.answer_targets(P0, &[]);
        t.enter(P0, card);
        t.settle();
        assert_eq!(t.stack_len(), 1, "{card}");
        let before = state(&t);
        t.resolve_all();
        assert_eq!(state(&t), before, "{card}");
        assert_eq!(asked(&t), [], "{card}");
    }
}

#[test]
fn the_owner_of_a_target_permanent_chooses() {
    cr!("608.2d");
    // Plan for All Outcomes: "When this enchantment enters, the owner of up to one other target
    // nonland permanent puts it on their choice of the top or bottom of their library."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let ring = t.battlefield(P1, "Sol Ring");
    t.answer_targets(P0, &[Entity::Object(ring)]);
    t.enter(P0, "Plan for All Outcomes");
    t.resolve_all();
    assert_eq!(asked(&t), [P1]);
    assert_eq!(t.zone(ring), Zone::Library(P1));
}

#[test]
fn an_owner_out_of_range_still_chooses() {
    cr!("801.5c", "801.2d");
    // Aether Gust: "Choose target spell or permanent that's red or green. Its owner puts it on
    // their choice of the top or bottom of their library." P1, next to P0, controls a creature
    // owned by P2, two seats away.
    let mut t = TestGame::with_config(
        5,
        GameConfig {
            range_of_influence: Some(1),
            ..GameConfig::free_for_all()
        },
    );
    let giant = t.battlefield(P2, "Hill Giant");
    let o = &mut t.g.objects[giant.0 as usize];
    o.controller = P1;
    o.base_controller = P1;
    t.g.recompute();
    t.lands(P0, "Island", 2);
    let gust = t.hand(P0, "Aether Gust");
    t.answer(P2, DecisionKind::Option, Answer::Index(1));
    t.cast(P0, gust).target(giant).go();
    t.resolve_all();
    assert_eq!(asked(&t), [P2]);
    assert_eq!(t.zone(giant), Zone::Library(P2));
    assert_eq!(t.g.player(P2).library[0], t.g.current(giant), "the bottom");
}
