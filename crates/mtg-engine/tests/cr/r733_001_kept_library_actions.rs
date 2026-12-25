//! What a reversal keeps (CR 734.1): "Players may not reverse actions that moved cards to a
//! library, moved cards from a library to any zone other than the stack, caused a library
//! to be shuffled, or caused cards from a library to be revealed." The engine restores the
//! game from before the attempt and performs those library actions again
//! (`reversal::keep_library_actions`), and with them the whole of each mana ability that did
//! them (`kept_mana_abilities.rs`): it isn't reversed. The in-game tests of each card that reaches the
//! exceptions are in `r733_001_reversal_reachability.rs` (`a_reversed_cast_keeps_...`).

use crate::r506_common::custom_card;
use mtg_engine::events::Event;
use mtg_engine::game::EventObserver;
use mtg_engine::mana::{ManaCost, ManaType};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;
use std::sync::{Arc, Mutex};

/// A custom instant with mana cost `cost`: "As an additional cost to cast this spell,
/// sacrifice a creature.\nYou gain 1 life."
fn creature_toll(t: &mut TestGame, cost: &str) -> ObjectId {
    let mut def = custom_card(
        "Creature Toll",
        "Instant",
        None,
        "As an additional cost to cast this spell, sacrifice a creature.\nYou gain 1 life.",
    );
    let cost = ManaCost::parse(cost).unwrap();
    def.faces[0].chars.colors = cost.colors();
    def.faces[0].chars.mana_cost = Some(cost);
    t.custom(P0, def, Zone::Hand(P0))
}

/// The mana in P0's pool, sorted.
fn pool(t: &TestGame) -> Vec<ManaType> {
    let mana = &t.g.player(P0).mana_pool.mana;
    let mut v: Vec<ManaType> = mana.iter().map(|m| m.ty).collect();
    v.sort();
    v
}

#[test]
fn a_draw_a_replacement_effect_makes_of_life_gained_for_mana_stays() {
    cr!("734.1", "605.1a", "121.1");
    interp!("reversal-undoes-mana-abilities");
    interp!("illegal-action-reversal-restores-libraries");
    interp!("reversal-kept-library-actions-trigger");
    let mut t = TestGame::new(2);
    // "If you would gain life, draw that many cards instead."
    t.battlefield(P0, "Lich");
    // "{T}: Add {C}. You gain 1 life."
    let talisman = t.battlefield(P0, "Pristine Talisman");
    let life = t.g.player(P0).life;
    let spell = creature_toll(&mut t, "{1}");
    let top = t.g.library_top(P0).unwrap();
    let (hand, library) = (t.hand_size(P0), t.library_size(P0));
    let drawn = t.g.history.cards_drawn.get(&P0).copied().unwrap_or(0);
    // Paying {1} taps Pristine Talisman, whose life gain Lich makes a draw; P0 controls no
    // creature to sacrifice.
    let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
    assert!(r.is_err());
    // The draw stays (and is a draw: it counts, and "whenever you draw" abilities see it).
    let card = t.g.current(top);
    assert_eq!(t.zone(card), Zone::Hand(P0));
    assert_eq!(
        (t.hand_size(P0), t.library_size(P0)),
        (hand + 1, library - 1)
    );
    assert_eq!(t.g.history.cards_drawn.get(&P0).copied(), Some(drawn + 1));
    assert!(t
        .g
        .turn_events
        .iter()
        .any(|e| matches!(e, Event::Drew { player, card: c, .. } if *player == P0 && *c == card)));
    // The mana ability moved a card from the library, so it isn't reversed: the Talisman
    // stays tapped and its mana stays in the pool.
    assert!(t.g.obj(talisman).tapped);
    assert_eq!(pool(&t), [ManaType::C]);
    assert_eq!(t.g.player(P0).life, life);
    assert_eq!(t.zone(spell), Zone::Hand(P0));
}

/// The cards of a library, top last, named by id for the objects older than `known` and
/// by name for the others (a card moved during an attempt is a different object in the
/// attempt and after the reversal).
fn library_keys(g: &Game, p: PlayerId, known: usize) -> Vec<String> {
    g.player(p)
        .library
        .iter()
        .map(|id| {
            if (id.0 as usize) < known {
                format!("#{}", id.0)
            } else {
                g.obj(*id).chars.name.to_string()
            }
        })
        .collect()
}

/// Casts Fling with Ashnod's Altar and Darksteel Colossus (the Colossus is sacrificed for
/// mana and shuffled into its owner's library, then nothing is left to sacrifice), and
/// returns the library as the attempt shuffled it and as it is after the reversal.
fn colossus_shuffled() -> (Vec<String>, Vec<String>, TestGame) {
    colossus_shuffled_with(&[])
}

/// [`colossus_shuffled`] with the named permanents on P0's battlefield too.
fn colossus_shuffled_with(others: &[&str]) -> (Vec<String>, Vec<String>, TestGame) {
    let mut t = TestGame::new(2);
    for name in others {
        t.battlefield(P0, name);
    }
    t.g.recompute();
    t.battlefield(P0, "Ashnod's Altar");
    t.battlefield(P0, "Darksteel Colossus");
    t.lands(P0, "Mountain", 1);
    let fling = t.hand(P0, "Fling");
    let known = t.g.objects.len();
    let shuffled: Arc<Mutex<Option<Vec<String>>>> = Arc::default();
    let s2 = shuffled.clone();
    t.g.observer = Some(EventObserver::new(move |g, ev| {
        if matches!(ev, Event::Shuffled { player } if *player == P0) {
            s2.lock().unwrap().get_or_insert(library_keys(g, P0, known));
        }
    }));
    let r = t
        .cast(P0, fling)
        .target(Entity::Player(P1))
        .method(CastMethod::Normal)
        .try_go();
    assert!(r.is_err());
    let during = shuffled
        .lock()
        .unwrap()
        .clone()
        .expect("the attempt shuffled");
    let after = library_keys(&t.g, P0, known);
    (during, after, t)
}

#[test]
fn a_shuffle_stays_with_the_order_it_gave_the_library() {
    cr!("734.1", "701.24a");
    interp!("illegal-action-reversal-restores-libraries");
    let (during, after, t) = colossus_shuffled();
    // The library is in the order the attempt's shuffle gave it, the Colossus among it.
    assert_eq!(after, during);
    assert!(after.iter().any(|k| k == "Darksteel Colossus"));
    assert_eq!(t.g.reversals.kept, 2);
    // The same game gives the same shuffle (the generator's state is the one the shuffle
    // left; determinism).
    let (_, again, t2) = colossus_shuffled();
    assert_eq!(again, after);
    assert_eq!(format!("{:?}", t.g.rng), format!("{:?}", t2.g.rng));
    assert_eq!(
        format!("{:?}", t.g.player_rngs),
        format!("{:?}", t2.g.player_rngs)
    );
}

/// With Crown of Convergence ("Play with the top card of your library revealed."), the
/// attempt's shuffle reorders the revealed top card, which becomes a new object in the
/// library without changing zones (CR 701.20d). The kept shuffle puts that card where the
/// attempt's shuffle put it too.
#[test]
fn a_kept_shuffle_puts_a_reordered_revealed_card_where_the_attempt_put_it() {
    cr!("734.1", "701.24a", "701.20d");
    interp!("illegal-action-reversal-restores-libraries");
    let (during, after, t) = colossus_shuffled_with(&["Crown of Convergence"]);
    assert_eq!(after, during);
    // The card that was on top became a new object in the attempt and after it.
    let named: Vec<&String> = after.iter().filter(|k| !k.starts_with('#')).collect();
    assert_eq!(named.len(), 2, "{after:?}");
    assert!(after.iter().any(|k| k == "Darksteel Colossus"));
    assert_eq!(t.g.reversals.kept, 2);
}

#[test]
fn abilities_trigger_on_what_a_kept_mana_ability_did_its_sacrifice_included() {
    cr!("734.1", "603.2", "603.10a");
    interp!("illegal-action-reversal-restores-libraries");
    interp!("reversal-kept-library-actions-trigger");
    let mut t = TestGame::new(2);
    let leaves = custom_card(
        "Parting Watch",
        "Enchantment",
        None,
        "Whenever a creature you control leaves the battlefield, you gain 1 life.",
    );
    let leaves = t.custom(P0, leaves, Zone::Battlefield);
    let sacrificed = custom_card(
        "Offering Watch",
        "Enchantment",
        None,
        "Whenever you sacrifice a permanent, you gain 1 life.",
    );
    let sacrificed = t.custom(P0, sacrificed, Zone::Battlefield);
    t.battlefield(P0, "Ashnod's Altar");
    let colossus = t.battlefield(P0, "Darksteel Colossus");
    t.lands(P0, "Mountain", 1);
    let fling = t.hand(P0, "Fling");
    let r = t
        .cast(P0, fling)
        .target(Entity::Player(P1))
        .method(CastMethod::Normal)
        .try_go();
    assert!(r.is_err());
    assert_eq!(t.zone(t.g.current(colossus)), Zone::Library(P0));
    // Ashnod's Altar's ability isn't reversed, nor the sacrifice that paid for it: both
    // abilities trigger, once each (CR 734.1: none trigger from an undone action).
    assert_eq!(pool(&t), [ManaType::C, ManaType::C]);
    let mut sources: Vec<ObjectId> = t.g.pending_triggers.iter().map(|p| p.source).collect();
    sources.sort();
    assert_eq!(sources, vec![leaves, sacrificed]);
    t.settle();
    t.resolve_all();
    assert_eq!(t.g.player(P0).life, 22);
}

#[test]
fn a_library_card_revealed_while_attempting_an_action_stays_known() {
    cr!("734.1", "701.20a", "605.1b");
    interp!("illegal-action-reversal-restores-libraries");
    let mut t = TestGame::new(2);
    t.g.event_feed.enable();
    // A triggered mana ability that reveals a library card (CR 605.1b).
    let insight = custom_card(
        "Glimmering Insight",
        "Enchantment",
        None,
        "Whenever you tap a creature for mana, add an additional {G} and reveal the top card of your library.",
    );
    t.custom(P0, insight, Zone::Battlefield);
    // "{T}: Add {W}." — P0's only creature.
    let pilgrim = t.battlefield(P0, "Avacyn's Pilgrim");
    let mut def = custom_card(
        "Pilgrim Toll",
        "Instant",
        None,
        "As an additional cost to cast this spell, tap an untapped creature you control.\nYou gain 1 life.",
    );
    let cost = ManaCost::parse("{W}").unwrap();
    def.faces[0].chars.colors = cost.colors();
    def.faces[0].chars.mana_cost = Some(cost);
    let spell = t.custom(P0, def, Zone::Hand(P0));
    let top = t.g.library_top(P0).unwrap();
    let library = t.g.player(P0).library.clone();
    // Where a reader of the event feed was during the attempt (just after its reveal).
    let seen: Arc<Mutex<Option<usize>>> = Arc::default();
    let s2 = seen.clone();
    t.g.observer = Some(EventObserver::new(move |g, ev| {
        if matches!(ev, Event::Custom { name, .. } if name == reveal::REVEALED) {
            s2.lock().unwrap().get_or_insert(g.event_feed.len());
        }
    }));
    let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
    assert!(r.is_err());
    let cursor = seen.lock().unwrap().expect("the attempt revealed the card");
    // The card is revealed again on the restored game: the players know it, and a reader
    // of the event feed that read the attempt's events reads that reveal next (the feed's
    // positions don't go back).
    assert!(t.g.event_feed.len() > cursor);
    let revealed: Vec<ObjectId> =
        t.g.event_feed
            .since(cursor)
            .iter()
            .filter_map(|e| match e {
                Event::Custom {
                    name, obj: Some(o), ..
                } if name == reveal::REVEALED => Some(*o),
                _ => None,
            })
            .collect();
    assert_eq!(revealed, vec![top]);
    // Revealing doesn't move it. The mana ability caused the triggered one to trigger, so
    // it isn't reversed either: the Pilgrim stays tapped, both abilities' mana in the pool.
    assert_eq!(t.g.player(P0).library, library);
    assert!(t.g.obj(pilgrim).tapped);
    assert_eq!(pool(&t), [ManaType::W, ManaType::G]);
    assert_eq!(t.zone(spell), Zone::Hand(P0));
}

/// "Whenever you tap a creature for mana, add an additional {G} and put the top card of your
/// library onto the battlefield." (a mana ability, CR 605.1b), and Doubling Season ("If an
/// effect would put one or more counters on a permanent you control, it puts twice that many
/// ...").
fn teeming_grove(t: &mut TestGame) {
    let grove = custom_card(
        "Teeming Grove",
        "Enchantment",
        None,
        "Whenever you tap a creature for mana, add an additional {G} and put the top card of your library onto the battlefield.",
    );
    t.custom(P0, grove, Zone::Battlefield);
    t.battlefield(P0, "Doubling Season");
}

#[test]
fn a_permanent_put_onto_the_battlefield_from_a_library_keeps_the_counters_it_entered_with() {
    cr!("734.1", "605.1b", "122.6");
    interp!("illegal-action-reversal-restores-libraries");
    let mut t = TestGame::new(2);
    teeming_grove(&mut t);
    let pilgrim = t.battlefield(P0, "Avacyn's Pilgrim");
    // "Spike Feeder enters with two +1/+1 counters on it." (A 0/0.)
    let feeder = t.library_top(P0, "Spike Feeder");
    let mut toll = custom_card(
        "Artifact Toll",
        "Instant",
        None,
        "As an additional cost to cast this spell, sacrifice an artifact.\nYou gain 1 life.",
    );
    let cost = ManaCost::parse("{W}").unwrap();
    toll.faces[0].chars.colors = cost.colors();
    toll.faces[0].chars.mana_cost = Some(cost);
    let spell = t.custom(P0, toll, Zone::Hand(P0));
    // Paying {W} taps the Pilgrim for mana, and the triggered mana ability puts Spike Feeder
    // onto the battlefield; P0 has no artifact to sacrifice.
    let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
    assert!(r.is_err());
    // CR 734.1: moving a card out of a library isn't reversed. The Feeder is on the
    // battlefield with the four counters it entered with, no effect on them applied again.
    assert_eq!(t.g.reversals.kept, 1);
    t.settle();
    let feeder = t.g.current(feeder);
    assert!(t.on_battlefield(feeder));
    assert_eq!(t.counters(feeder, counters::PLUS1), 4);
    assert!(t.g.obj(pilgrim).tapped);
    assert_eq!(t.zone(spell), Zone::Hand(P0));
}

#[test]
fn a_permanent_that_stays_without_its_mana_ability_keeps_the_counters_it_entered_with() {
    cr!("734.1", "605.1b", "122.6");
    interp!("illegal-action-reversal-restores-libraries");
    // The Acolyte's ability can't be performed again (the test's doing: the Swamp it needs is
    // there in the attempt only), so only what it did with the library stays.
    let mut t = TestGame::new(2);
    teeming_grove(&mut t);
    let acolyte = custom_card(
        "Tainted Acolyte",
        "Creature — Cleric",
        Some((1, 1)),
        "{T}: Add {B}. Activate only if you control a Swamp.",
    );
    let acolyte = t.custom(P0, acolyte, Zone::Battlefield);
    let feeder = t.library_top(P0, "Spike Feeder");
    let before = t.g.clone();
    t.lands(P0, "Swamp", 1);
    t.activate(P0, acolyte, 0, &[]).unwrap();
    assert_eq!(t.counters(t.g.current(feeder), counters::PLUS1), 4);
    t.g.roll_back(before);
    assert!(!t.g.obj(acolyte).tapped && pool(&t).is_empty());
    t.settle();
    let feeder = t.g.current(feeder);
    assert!(t.on_battlefield(feeder), "{}", t.dump_log());
    assert_eq!(t.counters(feeder, counters::PLUS1), 4);
}

#[test]
fn the_rollback_property_accepts_a_reversal_that_kept_library_actions() {
    cr!("734.1");
    interp!("illegal-action-reversal-restores-libraries");
    use mtg_engine::properties::agent::{rollback_view, undone_difference};
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ashnod's Altar");
    t.battlefield(P0, "Darksteel Colossus");
    let mountain = t.lands(P0, "Mountain", 1)[0];
    let fling = t.hand(P0, "Fling");
    let before = t.g.clone();
    let r = t
        .cast(P0, fling)
        .target(Entity::Player(P1))
        .method(CastMethod::Normal)
        .try_go();
    assert!(r.is_err());
    // The game differs (the Colossus is in the library, and the mana it was sacrificed for
    // in the pool), but not in what the reversal must undo (docs/PROPERTIES.md, rollback
    // identity).
    assert!(t.g.reversals.kept > before.reversals.kept);
    assert_ne!(rollback_view(&before), rollback_view(&t.g));
    assert_eq!(undone_difference(&before, &t.g), None);
    // A spell left on the stack would be noticed. With no mana ability kept whole, so would
    // the mana of one, or a payment left in place. (What a kept one may leave:
    // `the_rollback_property_checks_what_a_kept_mana_ability_left`.)
    let mut wrong = t.g.clone();
    wrong.stack.clear();
    let mut stacked = before.clone();
    stacked.stack.push(fling);
    assert!(undone_difference(&stacked, &wrong).is_some());
    let mut wrong = t.g.clone();
    wrong.reversals = before.reversals.clone();
    assert!(undone_difference(&before, &wrong).is_some(), "the mana");
    wrong.player_mut(P0).mana_pool.mana.clear();
    assert_eq!(undone_difference(&before, &wrong), None);
    let mut tapped = wrong.clone();
    tapped.objects[mountain.0 as usize].tapped = true;
    assert!(undone_difference(&before, &tapped).is_some());
    wrong.player_mut(P0).life -= 1;
    assert!(undone_difference(&before, &wrong).is_some());
}

#[test]
fn a_reversal_without_library_actions_restores_the_game_exactly() {
    cr!("734.1");
    interp!("reversal-undoes-mana-abilities");
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 1);
    let spell = creature_toll(&mut t, "{R}");
    let before = format!("{:?}", t.g.players);
    let objects = t.g.objects.len();
    let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
    assert!(r.is_err());
    assert_eq!(format!("{:?}", t.g.players), before);
    assert_eq!(t.g.objects.len(), objects);
    assert_eq!(t.g.reversals.kept, 0);
}

#[test]
fn a_permanent_sacrificed_for_the_spell_itself_stays_in_the_library_a_rule_put_it_in() {
    cr!("734.1", "601.2h", "701.21a", "702.138a");
    ruling!(
        "Underworld Breach",
        "you may exile cards discarded or sacrificed this way to pay that part of its escape cost."
    );
    interp!("illegal-action-reversal-restores-libraries");
    interp!("reversal-kept-library-actions-trigger");
    // Village Rites ({B}, "As an additional cost to cast this spell, sacrifice a creature.") cast
    // from the graveyard for the escape cost Underworld Breach gives it: "{B} plus exile three
    // other cards from your graveyard."
    let sacrificing = |creature: &str, others: usize| {
        let mut t = TestGame::new(2);
        // "Whenever a player sacrifices a creature, you may put a +1/+1 counter on this creature."
        // "Whenever one or more other creatures you control leave the battlefield without dying,
        // draw a card."
        for name in ["Underworld Breach", "Mortician Beetle", "Dour Port-Mage"] {
            t.battlefield(P0, name);
        }
        t.lands(P0, "Swamp", 1);
        for _ in 0..others {
            t.graveyard(P0, "Grizzly Bears");
        }
        let creature = t.battlefield(P0, creature);
        let rites = t.graveyard(P0, "Village Rites");
        t.answer_choose(P0, &[Entity::Object(creature)]);
        let escape = CastMethod::Keyword(keywords::KeywordKind::Escape);
        let cast = t.cast(P0, rites).method(escape).try_go().is_ok();
        let zone = t.zone(t.g.current(creature));
        let name = |p: &game::PendingTrigger| t.g.obj(p.source).chars.name.to_string();
        let mut triggered: Vec<String> = t.g.pending_triggers.iter().map(name).collect();
        triggered.sort();
        (t, rites, cast, zone, triggered)
    };
    // The sacrificed Hill Giant is one of the three.
    let (t, _, cast, zone, triggered) = sacrificing("Hill Giant", 2);
    assert!(cast && zone == Zone::Exile);
    assert_eq!(triggered, ["Mortician Beetle"]);
    assert_eq!(t.g.reversals.kept, 0);
    // Darksteel Colossus is shuffled into its owner's library instead, so two others aren't
    // enough. The cast is reversed, but the Colossus stays there: it left the battlefield without
    // dying, but wasn't sacrificed.
    let (t, rites, cast, zone, triggered) = sacrificing("Darksteel Colossus", 2);
    assert!(!cast && zone == Zone::Library(P0));
    assert_eq!(triggered, ["Dour Port-Mage"]);
    assert_eq!(t.g.reversals.kept, 2);
    assert_eq!(t.zone(rites), Zone::Graveyard(P0));
    assert!(t.g.permanents().all(|o| !o.tapped));
    let (_, _, cast, zone, triggered) = sacrificing("Darksteel Colossus", 3);
    assert!(cast && zone == Zone::Library(P0));
    assert_eq!(triggered, ["Dour Port-Mage", "Mortician Beetle"]);
}

/// A custom instant with mana cost `cost`: "As an additional cost to cast this spell,
/// sacrifice an artifact.\nYou gain 1 life."
fn artifact_toll(t: &mut TestGame, cost: &str) -> ObjectId {
    let mut def = custom_card(
        "Artifact Toll",
        "Instant",
        None,
        "As an additional cost to cast this spell, sacrifice an artifact.\nYou gain 1 life.",
    );
    let cost = ManaCost::parse(cost).unwrap();
    def.faces[0].chars.colors = cost.colors();
    def.faces[0].chars.mana_cost = Some(cost);
    t.custom(P0, def, Zone::Hand(P0))
}

#[test]
fn mana_abilities_whose_mana_paid_for_a_kept_one_stay_too() {
    cr!("734.1", "605.3b");
    interp!("reversal-undoes-mana-abilities");
    let mut t = TestGame::new(2);
    // A triggered mana ability that draws a card (CR 605.1b).
    let insight = custom_card(
        "Fertile Insight",
        "Enchantment",
        None,
        "Whenever you tap a creature for mana, add an additional {G} and draw a card.",
    );
    t.custom(P0, insight, Zone::Battlefield);
    let prism = custom_card(
        "Living Prism",
        "Creature — Construct",
        Some((1, 1)),
        "{1}, {T}: Add {R}{R}.",
    );
    let prism = t.custom(P0, prism, Zone::Battlefield);
    t.g.objects[prism.0 as usize].summoning_sick = false;
    let forest = t.lands(P0, "Forest", 1)[0];
    let island = t.lands(P0, "Island", 1)[0];
    let top = t.library_top(P0, "Shock");
    // {U}{R}{R}: the Prism's ability, whose {1} the Forest pays, and the Island's.
    let spell = artifact_toll(&mut t, "{U}{R}{R}");
    let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
    assert!(r.is_err());
    assert_eq!(t.zone(t.g.current(top)), Zone::Hand(P0));
    // "... unless mana from those abilities ... was spent on another mana ability that
    // wasn't reversed": the Forest stays tapped, its mana spent. The Island's is reversed.
    assert!(t.g.obj(prism).tapped);
    assert!(t.g.obj(forest).tapped);
    assert!(!t.g.obj(island).tapped);
    assert_eq!(pool(&t), [ManaType::R, ManaType::R, ManaType::G]);
    assert_eq!(t.zone(spell), Zone::Hand(P0));
    assert!(t.g.stack.is_empty());
}
