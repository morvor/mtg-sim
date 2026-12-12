//! CR 801.7a with the limited range of influence option: an object moving out of or into a
//! player's range during a trigger event is judged with the game state before or after the
//! event "as appropriate" (see CR 603.6 and 603.10). An ability that triggers when a card is
//! put into a zone "from anywhere" isn't a leaves-the-battlefield ability (CR 603.6c) and
//! doesn't look back in time (CR 603.10), so it judges the card where it went, as its
//! owner's (CR 108.4a); one that triggers when a card leaves a graveyard looks back (CR
//! 603.10a), so it judges the card as it last existed in that graveyard, wherever it went.
//! Found by work item register-sweep-7 (the "Not fixed" of mutation-2's multiplayer/range.rs
//! sample, docs/MUTATION.md): both judged the permanent or card the other way.

use super::r603_audit_common::supported;
use super::r800_common::*;
use mtg_engine::ability::*;
use mtg_engine::game::GameConfig;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// `obj` (on the battlefield) given to `to` by an effect P1 controls (P1 is within the
/// range of P0 and P2 at a table of five with range 1).
fn given_by_p1(t: &mut TestGame, obj: ObjectId, to: PlayerId) {
    apply(
        t,
        P1,
        Effect::GainControl {
            what: Sel::Target(0),
            who: PlayerRef::Player(to),
            duration: Duration::Permanent,
        },
        &[obj],
    );
    assert_eq!(t.obj_now(obj).controller, to);
}

#[test]
fn a_from_anywhere_trigger_judges_the_card_where_it_went_profane_memento() {
    cr!("801.7", "801.7a", "603.6c", "603.10", "108.4a");
    ruling!(
        "Profane Memento",
        "Profane Memento’s ability will trigger when a nontoken creature you control but an opponent owns dies."
    );
    supported("Profane Memento");
    // P0's Profane Memento ("Whenever a creature card is put into an opponent's graveyard
    // from anywhere, you gain 1 life."), range 1 at a table of five: P1 is within P0's
    // range, P2 isn't. A Grizzly Bears dies, with its owner and its controller on either
    // side of the range. The card is put into its owner's graveyard, and the ability judges
    // it there, after the event: it triggers when P1 owns it, whoever controlled it (P2, out
    // of range: until work item register-sweep-7 the creature was judged as it last existed
    // under P2's control, so it didn't), and not when P2 owns it.
    for (owner, controller, triggers) in [(P1, P2, true), (P2, P1, false), (P1, P0, true)] {
        let mut t = ranged(5, 1);
        t.battlefield(P0, "Profane Memento");
        let bears = t.battlefield(owner, "Grizzly Bears");
        if controller != owner {
            given_by_p1(&mut t, bears, controller);
        }
        t.g.move_object(
            bears,
            Zone::Graveyard(owner),
            events::MoveCause::Effect,
            Some(P1),
        )
        .unwrap();
        t.g.flush_events();
        t.settle();
        assert_eq!(
            t.stack_len(),
            usize::from(triggers),
            "{owner} owns, {controller} controls: {}",
            t.dump_log()
        );
        t.resolve_all();
        assert_eq!(t.life(P0), 20 + i32::from(triggers));
    }
}

#[test]
fn a_leaves_the_battlefield_trigger_still_judges_the_permanent_as_it_last_existed() {
    cr!("801.7", "801.7a", "603.10a");
    // The other side of the line, unchanged: "Whenever a creature dies" looks back (CR
    // 603.10a), so a creature P2 (out of P0's range) controlled doesn't trigger P0's
    // ability, though its card goes to P1's graveyard (CR 801.7a's example, Alex's
    // Extractor Demon), while Profane Memento, judging the card in P1's graveyard, triggers.
    let mut t = ranged(5, 1);
    t.battlefield(P0, "Profane Memento");
    let mourner = custom_card(
        "Mourner",
        "Creature — Human",
        Some((1, 1)),
        "Whenever a creature dies, you gain 2 life.",
    );
    t.custom(P0, mourner, Zone::Battlefield);
    let bears = t.battlefield(P1, "Grizzly Bears");
    given_by_p1(&mut t, bears, P2);
    t.g.move_object(
        bears,
        Zone::Graveyard(P1),
        events::MoveCause::Effect,
        Some(P1),
    )
    .unwrap();
    t.g.flush_events();
    t.settle();
    t.resolve_all();
    assert_eq!(t.life(P0), 21, "Profane Memento only: {}", t.dump_log());
}

#[test]
fn one_or_more_cards_put_into_your_graveyard_from_anywhere_are_judged_where_they_went() {
    cr!("801.7", "801.7a", "603.6c", "603.2c");
    ruling!(
        "The Gitrog Monster",
        "If multiple land cards are put into your graveyard at once, The Gitrog Monster's last ability triggers only once."
    );
    supported("The Gitrog Monster");
    // P0's The Gitrog Monster ("Whenever one or more land cards are put into your graveyard
    // from anywhere, draw a card."). P1 gives P2 (out of P0's range) one of P0's Forests,
    // and both of P0's Forests are destroyed at once: the cards go to P0's graveyard,
    // within P0's range, so the ability triggers, once. Until work item register-sweep-7
    // each card of the batch was judged as it last existed, and the one P2 controlled kept
    // it from triggering, alone or with the other.
    for both in [false, true] {
        let mut t = ranged(5, 1);
        t.battlefield(P0, "The Gitrog Monster");
        t.library_top(P0, "Island");
        let lent = t.battlefield(P0, "Forest");
        given_by_p1(&mut t, lent, P2);
        let mut lands = vec![lent];
        if both {
            lands.push(t.battlefield(P0, "Forest"));
        }
        apply(
            &mut t,
            P1,
            Effect::Destroy {
                what: Sel::Target(0),
                no_regen: false,
            },
            &lands,
        );
        let hand = t.hand_size(P0);
        t.settle();
        assert_eq!(t.stack_len(), 1, "both: {both}: {}", t.dump_log());
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + 1, "both: {both}");
        assert_eq!(t.g.players[0].graveyard.len(), lands.len());
    }
}

#[test]
fn a_card_leaving_a_graveyard_is_judged_as_it_last_existed_there() {
    cr!("801.7", "801.7a", "801.2a", "603.10a", "108.4a");
    supported("Desecrated Tomb");
    supported("Reanimate");
    // Different ranges (CR 801.2a): P0 has range 1, P2 range 2 at a table of five, so P2
    // can affect P0 while being out of P0's range. P2 casts Reanimate ("Put target creature
    // card from a graveyard onto the battlefield under your control. You lose life equal to
    // that card's mana value.") on a Grizzly Bears in P0's graveyard. P0's Desecrated Tomb
    // ("Whenever one or more creature cards leave your graveyard, create a 1/1 black Bat
    // creature token with flying.") looks back (CR 603.10a): the card left P0's graveyard,
    // within P0's range, though the permanent it became is P2's. Until work item
    // register-sweep-7 it was judged as that permanent, and the ability didn't trigger.
    let mut t = TestGame::with_config(
        5,
        GameConfig {
            range_of_influence: Some(1),
            player_ranges: vec![(P2, 2)],
            ..GameConfig::free_for_all()
        },
    );
    t.battlefield(P0, "Desecrated Tomb");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.set_step(P2, Step::PrecombatMain);
    t.lands(P2, "Swamp", 1);
    let reanimate = t.hand(P2, "Reanimate");
    t.cast(P2, reanimate).target(Entity::Object(bears)).go();
    t.resolve_all();
    let now = t.g.current(bears);
    assert!(t.on_battlefield(now));
    assert_eq!(t.g.obj(now).controller, P2);
    let bats: Vec<ObjectId> = t.named_on_battlefield("Bat Token");
    assert_eq!(bats.len(), 1, "{}", t.dump_log());
    assert_eq!(t.g.obj(bats[0]).controller, P0);
}

#[test]
fn a_batch_judges_each_object_as_its_own_event_was_matched_ranar() {
    cr!("801.7", "801.7a", "603.10", "603.10a", "603.2c");
    ruling!(
        "Ranar the Ever-Watchful",
        "Ranar's triggered ability triggers only once for each time you exile cards from your hand or permanents from the battlefield, no matter how many objects were exiled at the same time."
    );
    supported("Ranar the Ever-Watchful");
    supported("Lich's Mastery");
    // P0's Ranar the Ever-Watchful ("Whenever one or more cards are put into exile from your
    // hand or a spell or ability you control exiles one or more permanents from the
    // battlefield, create a 1/1 white Spirit creature token with flying.") and Lich's
    // Mastery ("Whenever you lose life, for each 1 life you lost, exile a permanent you
    // control or a card from your hand or graveyard."), range 1 at a table of five. P0
    // controls a Grizzly Bears that P2 (out of P0's range) owns, and loses 2 life: Lich's
    // Mastery's ability exiles a Lightning Bolt from P0's hand and the Bears at once, in the
    // order chosen. The card from the hand is judged where it went (its alternative doesn't
    // look back), P0's; the Bears left the battlefield and are judged as they last existed
    // (CR 603.10a), P0's. The event is within P0's range, so Ranar triggers, once, whichever
    // moved first. (Found by the review of work item register-sweep-7: as first written,
    // its fix judged a batch's objects all as the batch's first event was matched, so with
    // the card first the Bears were judged in their owner's exile, out of range, and Ranar
    // didn't trigger.)
    for hand_first in [true, false] {
        let mut t = ranged(5, 1);
        t.battlefield(P0, "Lich's Mastery");
        t.battlefield(P0, "Ranar the Ever-Watchful");
        let bears = t.battlefield(P2, "Grizzly Bears");
        given_by_p1(&mut t, bears, P0);
        let bolt = t.hand(P0, "Lightning Bolt");
        let order = if hand_first {
            [Entity::Object(bolt), Entity::Object(bears)]
        } else {
            [Entity::Object(bears), Entity::Object(bolt)]
        };
        t.answer_choose(P0, &order);
        t.g.lose_life(P0, 2);
        t.settle();
        t.resolve_all();
        assert!(t.in_exile("Lightning Bolt") && t.in_exile("Grizzly Bears"));
        assert_eq!(
            t.named_on_battlefield("Spirit Token").len(),
            1,
            "hand first: {hand_first}: {}",
            t.dump_log()
        );
    }
}
