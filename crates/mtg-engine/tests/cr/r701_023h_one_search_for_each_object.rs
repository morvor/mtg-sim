//! CR 701.23h, 608.2f: a player who searches the same library once for each of several
//! objects ("for each land an opponent controls, its controller may search ...") makes one
//! search for all those cards: a card found for one object isn't found again for the next,
//! the player searches (and shuffles) that library once, and the cards found move together.

use crate::r608_each_player_common::*;
use mtg_engine::ability::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

const EACH_LAND: Var = vars::USER + 4271;

/// "Its controller": the controller of the land the instruction is performed for.
fn its_controller() -> PlayerRef {
    PlayerRef::ControllerOf(Box::new(Sel::Var(EACH_LAND)))
}

/// "For each land an opponent controls, its controller may search their library for a
/// [`filter`] card and put it [`to`]" (", then shuffle" if `shuffle`).
fn for_each_opponents_land_search(filter: Filter, to: Destination, shuffle: bool) -> Effect {
    let ctl = its_controller;
    Effect::ForEach {
        sel: Sel::All(Filter::and(vec![
            Filter::Type(CardType::Land),
            Filter::InZone(ZoneKind::Battlefield),
            Filter::ControlledBy(PlayerRel::Opponent),
        ])),
        var: EACH_LAND,
        effect: Box::new(Effect::May {
            who: ctl(),
            effect: Box::new(Effect::Search {
                who: ctl(),
                whose: ctl(),
                filter: Filter::and(vec![filter, Filter::InZone(ZoneKind::Library)]),
                count: Value::c(1),
                to,
                reveal: false,
                shuffle,
            }),
        }),
    }
}

/// How many times `p` searched a library and shuffled one since turn event `from`.
fn searches_and_shuffles(t: &TestGame, p: PlayerId, from: usize) -> (usize, usize) {
    let events = &t.g.turn_events[from..];
    let searched = events
        .iter()
        .filter(|e| matches!(e, Event::Searched { player, .. } if *player == p))
        .count();
    let shuffled = events
        .iter()
        .filter(|e| matches!(e, Event::Shuffled { player } if *player == p))
        .count();
    (searched, shuffled)
}

#[test]
fn a_player_searching_once_for_each_of_two_objects_finds_two_cards() {
    cr!("701.23h", "608.2f");
    // "For each land an opponent controls, its controller may search their library for a
    // basic land card and put it into their hand." P1 controls two lands.
    let body = for_each_opponents_land_search(
        Filter::and(vec![
            Filter::Supertype(Supertype::Basic),
            Filter::Type(CardType::Land),
        ]),
        Destination::zone(ZoneKind::Hand),
        false,
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Ancient Tomb");
    t.battlefield(P1, "Ancient Tomb");
    t.library_top(P1, "Forest");
    let island = t.library_top(P1, "Island");
    t.answer_yes(P1, true);
    t.answer_yes(P1, true);
    let hand = t.hand_size(P1);
    cast_body(&mut t, body);
    let from = t.asked().len();
    let events = t.g.turn_events.len();
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand + 2);
    assert!(t.in_hand(P1, "Forest") && t.in_hand(P1, "Island"));
    // The second part of the search doesn't offer the card the first one found.
    let searches: Vec<Vec<Entity>> = t.asked()[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *p == P1 => Some(candidates.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(searches.len(), 2, "{searches:?}");
    assert!(!searches[1].contains(&Entity::Object(island)));
    // "The player searches that library only once."
    assert_eq!(searches_and_shuffles(&t, P1, events), (1, 0));
}

#[test]
fn searching_for_each_of_two_objects_then_shuffling_is_one_search_and_one_shuffle() {
    cr!("701.23h", "608.2f", "614.12");
    interp!("choices-for-each-player-made-in-turn");
    // "For each land an opponent controls, its controller may search their library for a
    // land card, put it onto the battlefield, then shuffle." (Krenko's Buzzcrusher's
    // instruction; P1 controls two lands.) Both searches are one search for the two cards
    // (CR 701.23h): P1 searches and shuffles once, and the two lands found enter together,
    // so neither sees the other enter. Blooming Marsh "enters tapped unless you control two
    // or fewer other lands": beside P1's two Ancient Tombs, both Marshes enter untapped.
    let body = for_each_opponents_land_search(
        Filter::Type(CardType::Land),
        Destination {
            controller: Some(its_controller()),
            ..Destination::battlefield()
        },
        true,
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Ancient Tomb");
    t.battlefield(P1, "Ancient Tomb");
    let marshes = [
        t.library_top(P1, "Blooming Marsh"),
        t.library_top(P1, "Blooming Marsh"),
    ];
    t.answer_yes(P1, true);
    t.answer_yes(P1, true);
    cast_body(&mut t, body);
    let events = t.g.turn_events.len();
    t.resolve_all();
    assert_eq!(searches_and_shuffles(&t, P1, events), (1, 1));
    for m in marshes {
        let now = t.g.current(m);
        assert!(t.on_battlefield(now));
        assert_eq!(t.obj_now(now).controller, P1);
        assert!(!t.obj_now(now).tapped, "the other Marsh entered with it");
    }
}

/// P0 casts Tempt with Discovery with `library` on top of their library, in that order, and
/// `with` controlled by P1; both opponents take the offer, if they can.
fn tempt_with_discovery(library: &[&str], with: &str) -> TestGame {
    let mut t = TestGame::new(3);
    t.battlefield(P1, with);
    for card in library.iter().rev() {
        t.library_top(P0, card);
    }
    for p in [P1, P2] {
        t.library_top(p, "Forest");
        t.answer_yes(p, true);
    }
    t.lands(P0, "Forest", 4);
    let spell = t.hand(P0, "Tempt with Discovery");
    t.cast(P0, spell).go();
    t.resolve_all();
    t
}

/// The players who shuffled their libraries this turn, in order.
fn shuffled(t: &TestGame) -> Vec<PlayerId> {
    let shuffles = t.g.turn_events.iter().filter_map(|e| match e {
        Event::Shuffled { player } => Some(*player),
        _ => None,
    });
    shuffles.collect()
}

#[test]
fn tempt_with_discoverys_first_and_extra_lands_are_found_in_one_search() {
    cr!("701.23f", "701.23h");
    interp!("tempt-with-discoverys-extra-lands-in-one-search");
    // "If an opponent would search a library, that player searches the top four cards of that
    // library instead.": the same four for the first land and the two extra ones, so P0 finds
    // the Island and the Swamp and never sees the Plains.
    let library = ["Island", "Swamp", "Shock", "Shock", "Plains", "Mountain"];
    let t = tempt_with_discovery(&library, "Aven Mindcensor");
    let found = ["Island", "Swamp", "Plains", "Mountain"].map(|n| t.named_on_battlefield(n).len());
    assert_eq!(found, [1, 1, 0, 0], "{}", t.dump_log());
    // "Whenever an opponent searches their library, that player ... loses 10 life.": once for
    // P0, who found three lands, as for P2, who found one.
    let t = tempt_with_discovery(&library, "Ob Nixilis, Unshackled");
    assert_eq!(t.named_on_battlefield("Plains").len(), 1);
    let life = [P0, P1, P2].map(|p| t.life(p));
    assert_eq!(life, [10, 20, 10], "{}", t.dump_log());
}

#[test]
fn only_the_players_who_searched_shuffle_after_tempt_with_discovery() {
    cr!("101.2", "608.2c");
    ruling!(
        "Stranglehold",
        "your opponents can’t choose to search, so they won’t shuffle"
    );
    ruling!(
        "Ashiok, Dream Render",
        "Spells and abilities your opponents control may cause other players to search their libraries"
    );
    let library = ["Island", "Swamp", "Plains", "Mountain"];
    // P1's Stranglehold ("Your opponents can't search libraries."): only P1 searches.
    let t = tempt_with_discovery(&library, "Stranglehold");
    assert!(t.named_on_battlefield("Island").is_empty());
    assert_eq!(shuffled(&t), [P1], "{}", t.dump_log());
    // P1's Ashiok ("Spells and abilities your opponents control can't cause their controller
    // to search their library."): P0's spell can't have P0 search, but P1 and P2 do.
    let t = tempt_with_discovery(&library, "Ashiok, Dream Render");
    assert!(t.named_on_battlefield("Island").is_empty());
    assert_eq!(shuffled(&t), [P1, P2], "{}", t.dump_log());
}

#[test]
fn a_search_for_each_of_no_things_is_no_search() {
    cr!("608.2c", "701.23a", "701.24a");
    interp!("for-each-player-who-lost-something-one-search");
    // "For each ..., search ... Then that player shuffles" (Dichotomancy, Haunting Echoes), or
    // "If you search your library this way, shuffle" (Travel Through Caradhras).
    for (card, whose, some, shuffles) in [
        ("Dichotomancy", P1, false, 1),
        ("Dichotomancy", P1, true, 1),
        ("Haunting Echoes", P1, false, 1),
        ("Haunting Echoes", P1, true, 1),
        ("Travel Through Caradhras", P0, false, 0),
        ("Travel Through Caradhras", P0, true, 1),
    ] {
        let mut t = TestGame::new(2);
        // A tapped permanent of P1's, a card in their graveyard, two votes for Redhorn Pass.
        let ring = t.battlefield(P1, "Sol Ring");
        t.g.objects[ring.0 as usize].tapped = some && card == "Dichotomancy";
        if some && card == "Haunting Echoes" {
            t.graveyard(P1, "Shock");
        }
        for p in [P0, P1] {
            t.answer(p, DecisionKind::Option, Answer::Index(usize::from(!some)));
        }
        for land in ["Island", "Swamp", "Forest"] {
            t.lands(P0, land, 4);
        }
        let spell = t.hand(P0, card);
        let targets = if whose == P1 {
            vec![Entity::Player(P1)]
        } else {
            vec![]
        };
        t.cast_with(P0, spell, &targets).unwrap();
        let events = t.g.turn_events.len();
        t.resolve_all();
        let of = &t.g.turn_events[events..];
        let searches = of
            .iter()
            .filter(|e| matches!(e, Event::Searched { player: P0, library } if *library == whose))
            .count();
        let shuffled = of
            .iter()
            .filter(|e| matches!(e, Event::Shuffled { player } if *player == whose))
            .count();
        assert_eq!(
            (searches, shuffled),
            (usize::from(some), shuffles),
            "{card}, {some}"
        );
    }
}
