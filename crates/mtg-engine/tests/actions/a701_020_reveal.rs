//! CR 701.20: reveal.

use crate::a701_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::reveal::is_revealed;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// Casts Caustic Exhale ("As an additional cost to cast this spell, behold a Dragon or pay
/// {1}. Target creature gets -3/-3 until end of turn.") beholding `dragon` from hand.
fn exhale_beholding(t: &mut TestGame, dragon: ObjectId, target: ObjectId) -> ObjectId {
    t.lands(P0, "Swamp", 1);
    let exhale = t.hand(P0, "Caustic Exhale");
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.answer_choose(P0, &[Entity::Object(dragon)]);
    t.cast(P0, exhale).target(target).go()
}

#[test]
fn a_card_revealed_for_a_cost_stays_revealed_until_the_spell_leaves_the_stack() {
    cr!("701.20", "701.20a", "701.20b");
    ruling!(
        "Caustic Exhale",
        "that card remains revealed from the time the spell is announced until the time it leaves the stack"
    );
    supported("Caustic Exhale");
    let mut t = TestGame::new(2);
    let dragon = t.hand(P0, "Shivan Dragon");
    let bears = t.battlefield(P1, "Grizzly Bears");
    assert!(!is_revealed(&t.g, dragon));
    let s = exhale_beholding(&mut t, dragon, bears);
    assert_eq!(t.zone(s), Zone::Stack);
    // Revealed, and still the same object in the same zone.
    assert!(is_revealed(&t.g, dragon));
    assert!(t.g.is_live(dragon));
    assert_eq!(t.obj(dragon).zone, Zone::Hand(P0));
    t.resolve();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    // The spell left the stack: the card isn't revealed any more.
    assert!(t.g.is_live(dragon));
    assert!(!is_revealed(&t.g, dragon));
}

#[test]
fn a_card_revealed_by_an_effect_is_revealed_only_while_the_effect_needs_it() {
    cr!("701.20a", "701.20b");
    supported("Duress");
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let bears = t.hand(P1, "Grizzly Bears");
    let log = spy(&mut t, P0, move |g, _p, d| match d {
        Decision::ChooseEntities { .. } => Some(format!(
            "{} {}",
            is_revealed(g, bolt),
            is_revealed(g, bears)
        )),
        _ => None,
    });
    let duress = t.hand(P0, "Duress");
    t.cast(P0, duress).target(P1).go();
    t.resolve();
    // While P0 chose a card, P1's hand was revealed.
    assert_eq!(probe_lines(&log), vec!["true true".to_string()]);
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
    // Afterwards it isn't; the Bears never left P1's hand.
    assert!(t.g.is_live(bears));
    assert!(!is_revealed(&t.g, bears));
}

/// What a replacement effect has happen instead of a draw isn't a spell or ability on the
/// stack, but the cards it reveals stay revealed until it's done all the same: they're seen by
/// a player who has to choose, and are new objects once they've been put on the bottom of the
/// library.
#[test]
fn a_card_revealed_instead_of_a_draw_is_revealed_until_thats_done() {
    cr!("701.20a", "701.20d", "614.6");
    interp!("library-reorder-which-cards");
    // Zur's Weirding: "If a player would draw a card, they reveal it instead. Then any other
    // player may pay 2 life. If a player does, put that card into its owner's graveyard.
    // Otherwise, that player draws a card."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Zur's Weirding");
    let bears = t.library_top(P0, "Grizzly Bears");
    let log = spy(&mut t, P1, move |g, _p, d| match d {
        Decision::YesNo { .. } => Some(is_revealed(g, bears).to_string()),
        _ => None,
    });
    t.answer_yes(P1, false);
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_eq!(probe_lines(&log), vec!["true".to_string()]);
    assert_eq!(t.zone(bears), Zone::Hand(P0));
    // "If you would draw a card, you may instead choose land or nonland and reveal cards from
    // the top of your library until you reveal a card of the chosen kind. Put that card into
    // your hand and put all other cards revealed this way on the bottom of your library in any
    // order." (Pavel Chekov: "in a random order".) "... instead reveal the top three cards of
    // your library. Put all creature cards revealed this way into your hand and the rest on the
    // bottom of your library in any order." Each finds Dryad Arbor, a land creature.
    for name in [
        "Abundance",
        "Pavel Chekov, First Posting",
        "Sages of the Anima",
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        t.g.players[0].library.clear();
        let [island, arbor, opt, shock] =
            ["Island", "Dryad Arbor", "Opt", "Shock"].map(|c| t.library_top(P0, c));
        let log = spy(&mut t, P0, move |g, _p, d| match d {
            Decision::Order { .. } => {
                Some((is_revealed(g, opt) && is_revealed(g, shock)).to_string())
            }
            _ => None,
        });
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
        t.g.draw_cards(P0, 1);
        t.settle();
        assert_eq!(t.zone(arbor), Zone::Hand(P0), "{name}");
        let library = t.g.player(P0).library.clone();
        assert_eq!((library.len(), library[2]), (3, island), "{name}");
        for c in [opt, shock] {
            assert!(!t.g.is_live(c), "{name}");
            let now = t.g.current(c);
            assert!(library[..2].contains(&now), "{name}");
            assert!(!is_revealed(&t.g, now), "{name}");
        }
        let ordered = usize::from(name != "Pavel Chekov, First Posting");
        assert_eq!(probe_lines(&log), vec!["true"; ordered], "{name}");
    }
    // The only card of the library stays where it was, the same object, and is revealed no
    // longer.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Abundance");
    t.g.players[0].library.clear();
    let shock = t.library_top(P0, "Shock");
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_eq!(t.g.player(P0).library, vec![shock]);
    assert!(!is_revealed(&t.g, shock));
}

#[test]
fn a_card_whose_reveal_triggers_an_ability_stays_revealed_until_that_ability_leaves() {
    cr!("701.20a");
    supported("Thunderous Wrath");
    let mut t = TestGame::new(2);
    // Miracle: "You may reveal this card from your hand as you draw it ... When you reveal
    // this card this way, you may cast it by paying [its miracle cost]."
    let wrath = t.library_top(P0, "Thunderous Wrath");
    t.answer_yes(P0, true); // reveal it
    t.g.draw_cards(P0, 1);
    let wrath = t.g.current(wrath);
    assert!(is_revealed(&t.g, wrath));
    t.settle();
    assert_eq!(t.stack_len(), 1);
    assert!(is_revealed(&t.g, wrath));
    t.answer_yes(P0, false); // don't cast it
    t.resolve();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.obj(wrath).zone, Zone::Hand(P0));
    assert!(!is_revealed(&t.g, wrath));
}

#[test]
fn a_card_that_is_already_revealed_may_be_revealed_again() {
    cr!("701.20c");
    ruling!(
        "Caustic Exhale",
        "you may reveal it again to pay the cost of another spell or ability that requires you to reveal a card from your hand"
    );
    supported("Telepathy");
    supported("Caustic Exhale");
    let mut t = TestGame::new(2);
    // P1's Telepathy: "Your opponents play with their hands revealed."
    t.battlefield(P1, "Telepathy");
    let dragon = t.hand(P0, "Shivan Dragon");
    assert!(is_revealed(&t.g, dragon));
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    // The Dragon card is revealed to pay for one Exhale, and again (while that spell is
    // still on the stack) for another.
    exhale_beholding(&mut t, dragon, a);
    exhale_beholding(&mut t, dragon, b);
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert_eq!(t.graveyard_size(P1), 2);
    // Neither alternative {1} was paid: only the two Swamps were used.
    assert!(t.g.is_live(dragon));
    // Without Telepathy, it's no longer revealed.
    assert!(is_revealed(&t.g, dragon));
    let telepathy = t.named_on_battlefield("Telepathy")[0];
    t.g.destroy(telepathy, None);
    t.g.recompute();
    assert!(!is_revealed(&t.g, dragon));
}

#[test]
fn reordering_a_library_ends_reveals_and_makes_new_objects() {
    cr!("701.20d");
    supported("Courser of Kruphix");
    let mut t = TestGame::new(2);
    clear_library(&mut t, P0);
    let card = t.library_top(P0, "Grizzly Bears");
    // "Play with the top card of your library revealed."
    t.battlefield(P0, "Courser of Kruphix");
    t.g.recompute();
    assert!(is_revealed(&t.g, card));
    t.g.shuffle_library(P0);
    t.g.recompute();
    // The card was reordered (even into the same place): it's a new object, revealed
    // anew as the top card.
    assert!(!t.g.is_live(card));
    let top = t.g.player(P0).library[t.g.player(P0).library.len() - 1];
    assert_ne!(top, card);
    assert!(is_revealed(&t.g, top));
}

/// Lurking Predators: "Whenever an opponent casts a spell, reveal the top card of your
/// library. If it's a creature card, put it onto the battlefield. Otherwise, you may put
/// that card on the bottom of your library." P1 casts a Lightning Bolt at P0, and P0
/// answers whether to put the revealed card on the bottom.
fn lurking_predators_reveal(t: &mut TestGame, top: &str, to_bottom: bool) -> ObjectId {
    supported("Lurking Predators");
    t.battlefield(P0, "Lurking Predators");
    let card = t.library_top(P0, top);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    t.answer_yes(P0, to_bottom);
    t.answer_targets(P1, &[Entity::Player(P0)]);
    t.cast_with(P1, bolt, &[Entity::Player(P0)]).unwrap();
    t.resolve();
    card
}

/// The events of this turn so far, those still waiting to be checked for triggers
/// included.
fn all_events(t: &TestGame) -> Vec<Event> {
    t.g.turn_events
        .iter()
        .chain(t.g.events.iter())
        .cloned()
        .collect()
}

/// The cards revealed as the top card of a library so far this turn (`zones::TOP_REVEALED`).
fn top_reveals(t: &TestGame) -> Vec<ObjectId> {
    all_events(t)
        .iter()
        .filter_map(|e| match e {
            Event::Custom { name, obj, .. } if name == mtg_engine::zones::TOP_REVEALED => *obj,
            _ => None,
        })
        .collect()
}

fn library_zone_changes(t: &TestGame, from: usize) -> usize {
    t.g.turn_events[from..]
        .iter()
        .filter(|e| {
            matches!(
                e,
                Event::ZoneChange {
                    from: Zone::Library(_),
                    to: Zone::Library(_),
                    ..
                }
            )
        })
        .count()
}

#[test]
fn a_card_no_longer_revealed_stays_the_same_object_when_its_library_is_reordered() {
    cr!("701.20a", "701.20d");
    ruling!(
        "Lurking Predators",
        "If it's not a creature card and you don't put it on the bottom of your library, it stops being revealed and simply remains on top of your library."
    );
    let mut t = TestGame::new(2);
    let shock = lurking_predators_reveal(&mut t, "Shock", false);
    // The trigger has left the stack: the Shock remains on top, unrevealed, the same object.
    assert_eq!(t.g.library_top(P0), Some(shock));
    assert!(!is_revealed(&t.g, shock));
    // Its library is shuffled later: it wasn't revealed then, so it isn't a new object.
    t.g.shuffle_library(P0);
    t.g.recompute();
    assert!(t.g.is_live(shock));
    assert_eq!(t.zone(shock), Zone::Library(P0));
}

#[test]
fn a_revealed_card_put_on_the_bottom_is_reordered_and_becomes_a_new_object() {
    cr!("701.20d", "400.7");
    interp!("library-reorder-which-cards");
    let mut t = TestGame::new(2);
    let from = t.g.turn_events.len();
    let shock = lurking_predators_reveal(&mut t, "Shock", true);
    // The revealed Shock was put on the bottom while still revealed: it's a new object
    // there, not revealed. It didn't change zones.
    assert!(!t.g.is_live(shock));
    let now = t.g.current(shock);
    assert_eq!(t.g.player(P0).library[0], now);
    assert_eq!(t.obj(now).chars.name, "Shock");
    assert!(!is_revealed(&t.g, now));
    assert_eq!(library_zone_changes(&t, from), 0);
}

#[test]
fn revealed_cards_put_on_the_bottom_in_any_order_become_new_objects() {
    cr!("701.20d", "401.4");
    ruling!(
        "Recross the Paths",
        "You put the revealed nonland cards on the bottom of your library before you clash."
    );
    interp!("library-reorder-which-cards");
    supported("Recross the Paths");
    // "Reveal cards from the top of your library until you reveal a land card. Put that
    // card onto the battlefield and the rest on the bottom of your library in any order.
    // Clash with an opponent. ..."
    let mut t = TestGame::new(2);
    let below = t.library_top(P0, "Hill Giant");
    t.library_top(P0, "Forest");
    let bolt = t.library_top(P0, "Lightning Bolt");
    let shock = t.library_top(P0, "Shock");
    t.lands(P0, "Forest", 3);
    let spell = t.hand(P0, "Recross the Paths");
    let from = t.g.turn_events.len();
    // When P0 clashes, the revealed cards are already on the bottom: the clash reveals the
    // Hill Giant.
    let seen = spy(&mut t, P0, move |g, _p, d| match d {
        Decision::YesNo { .. } => Some(format!(
            "{} {}",
            g.obj(g.library_top(P0).unwrap()).chars.name,
            g.player(P0).library[..2]
                .iter()
                .map(|c| g.obj(*c).chars.name.to_string())
                .collect::<Vec<_>>()
                .join(",")
        )),
        _ => None,
    });
    // Keep the clashed card on top.
    t.answer_yes(P0, false);
    // The owner arranges them (CR 401.4): offered top first (the Shock, then the Bolt), P0
    // puts the Bolt above the Shock, which goes to the very bottom.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    t.cast(P0, spell).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Forest").len(), 4);
    let lines = probe_lines(&seen);
    assert!(lines[0].starts_with("Hill Giant "), "{lines:?}");
    let order: Vec<(PlayerId, Vec<String>)> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::Order { items, .. } => Some((p, items)),
            _ => None,
        })
        .collect();
    assert_eq!(order.len(), 1, "{order:?}");
    assert_eq!(order[0].0, P0);
    assert!(order[0].1[0].contains("Shock") && order[0].1[1].contains("Lightning Bolt"));
    assert_eq!(
        t.g.player(P0).library[..2],
        [t.g.current(shock), t.g.current(bolt)]
    );
    // The revealed Shock and Bolt were reordered: new objects, no longer revealed.
    for c in [shock, bolt] {
        assert!(!t.g.is_live(c));
        let now = t.g.current(c);
        assert_eq!(t.zone(now), Zone::Library(P0));
        assert!(!is_revealed(&t.g, now));
    }
    assert_eq!(library_zone_changes(&t, from), 0);
    // The Hill Giant the clash revealed and left on top was not reordered.
    assert!(t.g.is_live(below));
    assert_eq!(t.g.library_top(P0), Some(below));
}

#[test]
fn revealed_cards_put_on_the_bottom_in_a_random_order_become_new_objects() {
    cr!("701.20d");
    interp!("library-reorder-which-cards");
    ruling!(
        "Animist's Awakening",
        "No player will know the order of the cards put on the bottom of your library."
    );
    supported("Animist's Awakening");
    // "Reveal the top X cards of your library. Put all land cards from among them onto the
    // battlefield tapped and the rest on the bottom of your library in a random order."
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 4);
    let shock = t.library_top(P0, "Shock");
    t.library_top(P0, "Island");
    let bears = t.library_top(P0, "Grizzly Bears");
    let spell = t.hand(P0, "Animist's Awakening");
    let from = all_events(&t).len();
    t.cast(P0, spell).x(3).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Island").len(), 1);
    for c in [shock, bears] {
        assert!(!t.g.is_live(c));
        let now = t.g.current(c);
        assert!(t.g.player(P0).library[..2].contains(&now));
        assert!(!is_revealed(&t.g, now));
    }
    // A random order no player chooses, which isn't the game action of shuffling.
    assert!(!t
        .asked()
        .iter()
        .any(|(_, d)| matches!(d, Decision::Order { .. })));
    assert!(!all_events(&t)[from..]
        .iter()
        .any(|e| matches!(e, Event::Shuffled { .. } | Event::ShuffledByAnother { .. })));
}

/// Courser of Kruphix ("Play with the top card of your library revealed.") and a scry 1 of
/// Temple of Mystery: the revealed top card put on the bottom is reordered and becomes a
/// new object, and the new top card is revealed; kept on top, it wasn't reordered and is
/// still the same revealed card.
#[test]
fn scrying_a_revealed_top_card_reorders_it_only_if_it_moves() {
    cr!("701.20d", "701.22a", "401.6");
    interp!("library-reorder-which-cards");
    ruling!(
        "Temple of Mystery",
        "When you scry, you may put all the cards you look at back on top of your library"
    );
    supported("Courser of Kruphix");
    supported("Temple of Mystery");
    for to_bottom in [false, true] {
        let mut t = TestGame::new(2);
        let under = t.library_top(P0, "Hill Giant");
        let top = t.library_top(P0, "Shock");
        t.battlefield(P0, "Courser of Kruphix");
        t.g.recompute();
        assert!(is_revealed(&t.g, top));
        let (keep, bottom) = if to_bottom {
            (vec![], vec![top])
        } else {
            (vec![top], vec![])
        };
        t.answer(P0, DecisionKind::Scry, Answer::Split(keep, bottom));
        let temple = t.hand(P0, "Temple of Mystery");
        t.play_land(P0, temple).unwrap();
        t.resolve_all();
        if to_bottom {
            assert!(!t.g.is_live(top));
            let now = t.g.current(top);
            assert_eq!(t.g.player(P0).library[0], now);
            assert!(!is_revealed(&t.g, now));
            assert_eq!(t.g.library_top(P0), Some(under));
            assert!(is_revealed(&t.g, under));
        } else {
            assert!(t.g.is_live(top));
            assert_eq!(t.g.library_top(P0), Some(top));
            assert!(is_revealed(&t.g, top));
        }
    }
}

/// Temporal Aperture ("{5}, {T}: Shuffle your library, then reveal the top card. Until end
/// of turn, for as long as that card remains on top of your library, play with the top card
/// of your library revealed and you may play that card without paying its mana cost."):
/// while the permission lasts, the top card is revealed. A scry (Temple of Mystery) puts it
/// on the bottom: it was revealed as it was reordered, so it becomes a new object, though
/// it's revealed only while it's on top.
#[test]
fn a_top_card_revealed_while_it_may_be_played_and_scried_away_becomes_a_new_object() {
    cr!("701.20d", "701.22a");
    interp!("library-reorder-which-cards");
    ruling!(
        "Temporal Aperture",
        "If your library is shuffled or that card otherwise leaves the top of your library, the effect ends."
    );
    supported("Temporal Aperture");
    supported("Temple of Mystery");
    let mut t = TestGame::new(2);
    clear_library(&mut t, P0);
    t.library_top(P0, "Hill Giant");
    t.library_top(P0, "Grizzly Bears");
    let aperture = t.battlefield(P0, "Temporal Aperture");
    t.lands(P0, "Plains", 5);
    t.activate(P0, aperture, 0, &[]).unwrap();
    t.resolve_all();
    // The activation's own reveal is over; the permission's lasts.
    let top = t.g.library_top(P0).unwrap();
    assert!(is_revealed(&t.g, top));
    let other = t.g.player(P0).library[0];
    t.answer(P0, DecisionKind::Scry, Answer::Split(vec![], vec![top]));
    let temple = t.hand(P0, "Temple of Mystery");
    t.play_land(P0, temple).unwrap();
    t.resolve_all();
    assert!(!t.g.is_live(top), "{}", t.dump_log());
    let now = t.g.current(top);
    assert_eq!(t.g.player(P0).library[0], now);
    assert!(!is_revealed(&t.g, now));
    // The effect has ended: the new top card isn't revealed.
    assert_eq!(t.g.library_top(P0), Some(other));
    assert!(!is_revealed(&t.g, other));
}

/// Sage Owl ("look at the top four cards of your library, then put them back in any
/// order"), with Courser of Kruphix revealing the top card: the cards are put back
/// together in an order the other players don't learn (CR 401.4), so the revealed card is
/// reordered even when it's put back where it was; it's revealed again as the top card,
/// a new object.
#[test]
fn putting_cards_back_in_any_order_reorders_a_revealed_card_even_in_place() {
    cr!("701.20d", "401.4", "401.6");
    interp!("library-reorder-which-cards");
    interp!("looked-at-library-cards-stay-the-same-objects");
    ruling!(
        "Courser of Kruphix",
        "If you put multiple cards on top of your library at once, reveal only the one new top card."
    );
    supported("Sage Owl");
    let mut t = TestGame::new(2);
    let cards: Vec<ObjectId> = ["Forest", "Island", "Hill Giant", "Shock"]
        .iter()
        .map(|n| t.library_top(P0, n))
        .collect();
    let top = cards[3];
    t.battlefield(P0, "Courser of Kruphix");
    t.g.recompute();
    assert!(is_revealed(&t.g, top));
    let reveals = top_reveals(&t).len();
    // The same order: the Shock back on top.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![0, 1, 2, 3]));
    t.enter(P0, "Sage Owl");
    t.resolve_all();
    assert!(!t.g.is_live(top));
    let now = t.g.current(top);
    assert_eq!(t.g.library_top(P0), Some(now));
    assert!(is_revealed(&t.g, now));
    // Only the one new top card was revealed, once; the others, only looked at, aren't
    // revealed and are the same objects.
    assert_eq!(top_reveals(&t)[reveals..], [now]);
    for c in &cards[..3] {
        assert!(t.g.is_live(*c));
        assert!(!is_revealed(&t.g, *c));
    }
}

/// Spin into Myth ("Put target creature on top of its owner's library, then fateseal 2.")
/// fatesealing the library of a player who plays with its top card revealed (Courser of
/// Kruphix): the revealed card put on the bottom is reordered and becomes a new object.
#[test]
fn fatesealing_a_revealed_top_card_to_the_bottom_makes_it_a_new_object() {
    cr!("701.20d", "701.29a");
    interp!("library-reorder-which-cards");
    interp!("looked-at-library-cards-stay-the-same-objects");
    supported("Spin into Myth");
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Hill Giant");
    let second = t.library_top(P1, "Forest");
    let top = t.library_top(P1, "Grizzly Bears");
    t.battlefield(P1, "Courser of Kruphix");
    t.g.recompute();
    assert!(is_revealed(&t.g, top));
    t.lands(P0, "Island", 5);
    let spell = t.hand(P0, "Spin into Myth");
    t.answer(
        P0,
        DecisionKind::Scry,
        Answer::Split(vec![second], vec![top]),
    );
    t.cast(P0, spell).target(mine).go();
    t.resolve_all();
    assert!(!t.g.is_live(top));
    let now = t.g.current(top);
    assert_eq!(t.g.player(P1).library[0], now);
    assert!(!is_revealed(&t.g, now));
    // The Forest, only looked at, was put on top: the same object, revealed now as the
    // new top card.
    assert!(t.g.is_live(second));
    assert_eq!(t.g.library_top(P1), Some(second));
    assert!(is_revealed(&t.g, second));
}

/// Telling Time ("Look at the top three cards of your library. Put one of those cards into
/// your hand, one on top of your library, and one on the bottom of your library."): the
/// cards put back stay in the library, rearranged, without a zone change (CR 400.7), so
/// Wan Shi Tong, All-Knowing ("Whenever one or more cards are put into a library from
/// anywhere, create two 1/1 colorless Spirit creature tokens ...") doesn't trigger; only
/// looked at, they stay the same objects.
#[test]
fn cards_put_back_into_their_library_are_rearranged_not_moved() {
    cr!("400.7", "603.2");
    interp!("library-reorder-which-cards");
    interp!("looked-at-library-cards-stay-the-same-objects");
    ruling!(
        "Wan Shi Tong, All-Knowing",
        "It won't trigger when you scry, surveil, or otherwise reorder cards in your library."
    );
    supported("Telling Time");
    supported("Wan Shi Tong, All-Knowing");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Wan Shi Tong, All-Knowing");
    t.lands(P0, "Island", 2);
    let c = t.library_top(P0, "Shock");
    let b = t.library_top(P0, "Grizzly Bears");
    let a = t.library_top(P0, "Forest");
    let spell = t.hand(P0, "Telling Time");
    t.answer_choose(P0, &[Entity::Object(a)]);
    t.answer_choose(P0, &[Entity::Object(c)]);
    t.answer_choose(P0, &[Entity::Object(b)]);
    let from = t.g.turn_events.len();
    t.cast(P0, spell).go();
    t.resolve();
    assert_eq!(t.zone(t.g.current(a)), Zone::Hand(P0));
    assert!(t.g.is_live(b) && t.g.is_live(c));
    assert_eq!(t.g.library_top(P0), Some(c));
    assert_eq!(t.g.player(P0).library[0], b);
    assert_eq!(library_zone_changes(&t, from), 0);
    // No card was put into a library: Wan Shi Tong didn't trigger.
    t.resolve_all();
    assert_eq!(t.stack_len(), 0);
    assert!(!t.g.permanents().any(|o| o.is_token()));
}

/// Cream of the Crop ("Whenever a creature you control enters, you may look at the top X
/// cards of your library, where X is that creature's power. If you do, put one of those
/// cards on top of your library and the rest on the bottom of your library in any order."):
/// the card put on top stays in the library, the same object (CR 400.7), and isn't among
/// "the rest" put on the bottom.
#[test]
fn a_card_put_on_top_of_the_library_its_in_isnt_among_the_rest() {
    cr!("400.7");
    interp!("looked-at-library-cards-stay-the-same-objects");
    supported("Cream of the Crop");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Cream of the Crop");
    clear_library(&mut t, P0);
    let deep = t.library_top(P0, "Island");
    let c = t.library_top(P0, "Shock");
    let b = t.library_top(P0, "Forest");
    let a = t.library_top(P0, "Lightning Bolt");
    // Hill Giant (power 3): P0 looks at the Bolt, the Forest and the Shock and puts the
    // Forest on top.
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(b)]);
    let from = t.g.turn_events.len();
    t.enter(P0, "Hill Giant");
    t.resolve_all();
    let lib = t.g.player(P0).library.clone();
    assert_eq!(lib.len(), 4);
    assert_eq!(lib.last(), Some(&b), "{}", t.dump_log());
    let mut bottom2 = lib[..2].to_vec();
    bottom2.sort();
    let mut rest = vec![a, c];
    rest.sort();
    assert_eq!(bottom2, rest);
    assert_eq!(lib[2], deep);
    assert_eq!(library_zone_changes(&t, from), 0);
}

/// Munda, Ambush Leader ("... look at the top four cards of your library. If you do, reveal
/// any number of Ally cards from among them, then put those cards on top of your library in
/// any order and the rest on the bottom in any order."): the revealed Allies put back on top
/// are reordered and become new objects; the cards only looked at stay the same objects.
#[test]
fn revealed_cards_put_back_on_top_in_any_order_become_new_objects() {
    cr!("701.20d", "401.4");
    interp!("library-reorder-which-cards");
    interp!("looked-at-library-cards-stay-the-same-objects");
    supported("Munda, Ambush Leader");
    let mut t = TestGame::new(2);
    let forest = t.library_top(P0, "Forest");
    let ally1 = t.library_top(P0, "Ondu Cleric");
    let shock = t.library_top(P0, "Shock");
    let ally2 = t.library_top(P0, "Kazandu Blademaster");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(ally2), Entity::Object(ally1)]);
    // P0 arranges the Allies ("on top of your library in any order", CR 401.4): the second
    // one offered goes on top.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    let from = t.g.turn_events.len();
    t.enter(P0, "Munda, Ambush Leader");
    t.resolve_all();
    let offered = t
        .asked()
        .into_iter()
        .find_map(|(p, d)| match d {
            Decision::Order { items, .. } if p == P0 => Some(items),
            _ => None,
        })
        .expect("the Allies' order");
    let lib = t.g.player(P0).library.clone();
    let top2 = &lib[lib.len() - 2..];
    let name = |c: ObjectId| t.g.obj(c).chars.name.to_string();
    assert!(offered[1].contains(&name(top2[1])), "{offered:?}");
    assert!(offered[0].contains(&name(top2[0])), "{offered:?}");
    for c in [ally1, ally2] {
        assert!(!t.g.is_live(c), "{}", t.dump_log());
        assert!(top2.contains(&t.g.current(c)));
        assert!(!is_revealed(&t.g, t.g.current(c)));
    }
    for c in [shock, forest] {
        assert!(t.g.is_live(c));
        assert!(lib[..2].contains(&c));
    }
    assert_eq!(library_zone_changes(&t, from), 0);
}

/// The cards revealed so far this turn, each with the player who revealed it.
fn reveals(t: &TestGame) -> Vec<(PlayerId, ObjectId)> {
    all_events(t)
        .iter()
        .filter_map(|e| match e {
            Event::Custom {
                name,
                player: Some(p),
                obj: Some(o),
                ..
            } if name == mtg_engine::reveal::REVEALED => Some((*p, *o)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_cards_a_keywords_rule_says_to_reveal_are_revealed() {
    cr!("701.20a", "701.44a", "701.48a", "702.38a", "702.60a");
    for card in [
        "River Herald Scout",
        "Eyetwitch",
        "Surging Flame",
        "Glowering Rogon",
    ] {
        supported(card);
    }
    // River Herald Scout: "When this creature enters, it explores."
    let mut t = TestGame::new(2);
    let giant = t.library_top(P0, "Hill Giant");
    t.enter(P0, "River Herald Scout");
    t.resolve_all();
    assert_eq!(reveals(&t), vec![(P0, giant)], "explore");
    // Eyetwitch: "When this creature dies, learn.", for a Lesson card.
    let mut t = TestGame::new(2);
    let lesson = (*mtg_engine::card::card("Environmental Sciences")).clone();
    let lesson = t.custom(P0, lesson, Zone::Outside(P0));
    t.hand(P0, "Forest");
    let eyetwitch = t.battlefield(P0, "Eyetwitch");
    t.g.destroy(eyetwitch, None);
    t.settle();
    t.answer(P0, DecisionKind::Option, Answer::Index(2));
    t.resolve_all();
    assert!(t.in_hand(P0, "Environmental Sciences"));
    assert_eq!(reveals(&t), vec![(P0, lesson)], "learn");
    // Surging Flame has ripple 4.
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 2);
    t.library_top(P0, "Opt");
    let mut top: Vec<_> = ["Forest", "Shock", "Hill Giant", "Grizzly Bears"]
        .iter()
        .map(|name| (P0, t.library_top(P0, name)))
        .collect();
    top.reverse();
    let flame = t.hand(P0, "Surging Flame");
    t.cast(P0, flame).target(P1).go();
    t.settle();
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(reveals(&t), top, "ripple");
    // Glowering Rogon has amplify 1.
    let mut t = TestGame::new(2);
    let crawler = t.hand(P0, "Canopy Crawler");
    t.answer_choose(P0, &[Entity::Object(crawler)]);
    let rogon = t.enter(P0, "Glowering Rogon");
    assert_eq!(t.counters(rogon, counters::PLUS1), 1);
    assert_eq!(reveals(&t), vec![(P0, crawler)], "amplify");
}
