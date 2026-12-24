//! Temporal Aperture (compiled; was hand-written): a free-play permission until end of turn
//! with the term "for as long as that card remains on top of your library"
//! (`PlayTerms::while_on_top`).

use mtg_engine::testing::*;
use mtg_engine::*;

/// The first way a permission allows to cast `card`.
fn way_to_cast(t: &mut TestGame, card: ObjectId) -> Option<mtg_engine::object::CastMethod> {
    t.g.recompute();
    t.g.turn.priority = Some(P0);
    t.g.cast_options(P0, card)
        .into_iter()
        .find(|o| t.g.can_begin_cast(P0, card, o))
        .map(|o| o.method)
}

/// Casts `card` with the first way a permission allows.
fn cast_free(t: &mut TestGame, card: ObjectId) -> Result<ObjectId, mtg_engine::casting::Illegal> {
    let Some(m) = way_to_cast(t, card) else {
        return Err(mtg_engine::casting::Illegal("no way to cast it".into()));
    };
    t.cast(P0, card).method(m).try_go()
}

#[test]
fn the_top_card_may_be_played_free_while_it_stays_on_top() {
    cr!("601.2", "118.9");
    ruling!("Temporal Aperture", "If your library is shuffled or that card otherwise leaves the top of your library, the effect ends");
    let mut t = TestGame::new(2);
    let ap = t.battlefield(P0, "Temporal Aperture");
    // A library of one known card, so the shuffle keeps it on top.
    let lib = t.g.players[0].library.clone();
    for c in lib {
        t.g.objects[c.0 as usize].zone = mtg_engine::object::Zone::Nowhere;
    }
    t.g.players[0].library.clear();
    let giant = t.library_top(P0, "Hill Giant");
    t.lands(P0, "Plains", 5);
    t.activate(P0, ap, 0, &[]).unwrap();
    t.resolve_all();
    cast_free(&mut t, giant).unwrap();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
}

#[test]
fn not_once_another_card_is_on_top() {
    cr!("611.2a");
    let mut t = TestGame::new(2);
    let ap = t.battlefield(P0, "Temporal Aperture");
    let lib = t.g.players[0].library.clone();
    for c in lib {
        t.g.objects[c.0 as usize].zone = mtg_engine::object::Zone::Nowhere;
    }
    t.g.players[0].library.clear();
    let giant = t.library_top(P0, "Hill Giant");
    t.lands(P0, "Plains", 5);
    t.activate(P0, ap, 0, &[]).unwrap();
    t.resolve_all();
    assert!(way_to_cast(&mut t, giant).is_some());
    t.library_top(P0, "Island");
    t.g.recompute();
    assert!(cast_free(&mut t, giant).is_err());
}

#[test]
fn the_permission_doesnt_return_when_the_card_is_on_top_again() {
    cr!("611.2a");
    ruling!("Temporal Aperture", "If your library is shuffled or that card otherwise leaves the top of your library, the effect ends");
    let mut t = TestGame::new(2);
    let ap = t.battlefield(P0, "Temporal Aperture");
    let lib = t.g.players[0].library.clone();
    for c in lib {
        t.g.objects[c.0 as usize].zone = mtg_engine::object::Zone::Nowhere;
    }
    t.g.players[0].library.clear();
    let giant = t.library_top(P0, "Hill Giant");
    t.lands(P0, "Plains", 5);
    t.activate(P0, ap, 0, &[]).unwrap();
    t.resolve_all();
    assert!(way_to_cast(&mut t, giant).is_some());
    // Another card is put on top, then drawn: the Giant is on top again, but the effect
    // has ended.
    t.library_top(P0, "Island");
    t.g.recompute();
    t.g.draw_cards(P0, 1);
    assert_eq!(t.g.players[0].library.last(), Some(&giant));
    t.g.recompute();
    assert!(cast_free(&mut t, giant).is_err());
}

#[test]
fn the_card_stays_revealed_while_it_is_on_top() {
    cr!("611.2a");
    let mut t = TestGame::new(2);
    let ap = t.battlefield(P0, "Temporal Aperture");
    let lib = t.g.players[0].library.clone();
    for c in lib {
        t.g.objects[c.0 as usize].zone = mtg_engine::object::Zone::Nowhere;
    }
    t.g.players[0].library.clear();
    let giant = t.library_top(P0, "Hill Giant");
    t.lands(P0, "Plains", 5);
    t.activate(P0, ap, 0, &[]).unwrap();
    t.resolve_all();
    assert!(mtg_engine::reveal::is_revealed(&t.g, giant));
    // Once another card is on top, the effect has ended.
    let island = t.library_top(P0, "Island");
    t.g.recompute();
    assert!(!mtg_engine::reveal::is_revealed(&t.g, giant));
    assert!(!mtg_engine::reveal::is_revealed(&t.g, island));
}

#[test]
fn shuffling_the_library_ends_the_effect_even_if_the_card_stays_on_top() {
    cr!("611.2a", "701.20d");
    ruling!("Temporal Aperture", "If your library is shuffled or that card otherwise leaves the top of your library, the effect ends");
    let mut t = TestGame::new(2);
    let ap = t.battlefield(P0, "Temporal Aperture");
    let lib = t.g.players[0].library.clone();
    for c in lib {
        t.g.objects[c.0 as usize].zone = mtg_engine::object::Zone::Nowhere;
    }
    t.g.players[0].library.clear();
    let giant = t.library_top(P0, "Hill Giant");
    t.lands(P0, "Plains", 5);
    t.activate(P0, ap, 0, &[]).unwrap();
    t.resolve_all();
    assert!(mtg_engine::reveal::is_revealed(&t.g, giant));
    // The reveal of the activation itself is over (CR 701.20a), but the Giant is revealed
    // by the effect as its library is shuffled: it becomes a new object (CR 701.20d). A
    // library of one card: shuffled, the card is still on top, but the effect has ended.
    mtg_engine::reveal::prune(&mut t.g);
    t.g.shuffle_library(P0);
    let now = t.g.current(giant);
    assert_ne!(now, giant);
    assert_eq!(t.g.players[0].library.last(), Some(&now));
    t.g.recompute();
    assert!(!mtg_engine::reveal::is_revealed(&t.g, now));
    assert!(cast_free(&mut t, now).is_err());
}
