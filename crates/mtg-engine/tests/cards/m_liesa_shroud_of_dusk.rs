//! Liesa, Shroud of Dusk (compiled; was hand-written).

use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn the_commander_tax_is_paid_in_life() {
    cr!("903.8");
    ruling!(
        "Liesa, Shroud of Dusk",
        "You can't choose to pay mana to cover the \"commander tax,\""
    );
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            variant: Variant::Commander,
            ..Default::default()
        },
    );
    let liesa = t.command(P0, "Liesa, Shroud of Dusk");
    t.g.objects[liesa.0 as usize].is_commander = true;
    t.g.players[0]
        .commander_names
        .push("Liesa, Shroud of Dusk".into());
    t.lands(P0, "Plains", 2);
    t.lands(P0, "Swamp", 3);
    t.cast(P0, liesa).go();
    t.resolve_all();
    let life = t.life(P0);
    // It returns to the command zone; cast again for {2}{W}{W}{B} and 2 life.
    t.answer_yes(P0, true);
    t.g.destroy(t.g.current(liesa), None);
    t.settle();
    assert_eq!(t.zone(liesa), Zone::Command);
    t.lands(P0, "Plains", 2);
    t.lands(P0, "Swamp", 3);
    let liesa = t.g.current(liesa);
    t.cast(P0, liesa).go();
    // Liesa's "Whenever a player casts a spell, they lose 2 life" isn't on the battlefield.
    assert_eq!(t.life(P0), life - 2);
    t.resolve_all();
    assert!(t.on_battlefield(liesa));
}

#[test]
fn the_life_is_paid_that_many_times_each_payment_its_own() {
    cr!("903.8", "119.4");
    interp!("commander-tax-in-life-separate-payments");
    ruling!(
        "Ashiok, Wicked Manipulator",
        "If you would pay life while you control Ashiok and your library does not have at least that many cards in it, you'll just pay life as normal."
    );
    // Liesa cast from the command zone twice before: "pay 2 life that many times" is two
    // payments of 2 life. With Ashiok, Wicked Manipulator ("If you would pay life while
    // your library has at least that many cards in it, exile that many cards from the top
    // of your library instead.") and three cards in the library, the first payment exiles
    // two cards, and the second, with one card left, is paid with 2 life. (One payment of
    // 4 life would be paid with life: three cards aren't four.)
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            variant: Variant::Commander,
            ..Default::default()
        },
    );
    let liesa = t.command(P0, "Liesa, Shroud of Dusk");
    t.g.objects[liesa.0 as usize].is_commander = true;
    t.g.players[0]
        .commander_names
        .push("Liesa, Shroud of Dusk".into());
    let key = mtg_engine::kw::partner::commander_key(&t.g, liesa);
    t.g.players[0].commander_casts.insert(key, 2);
    t.battlefield(P0, "Ashiok, Wicked Manipulator");
    let n = t.library_size(P0) as u32;
    t.g.mill(P0, n);
    for _ in 0..3 {
        t.library_top(P0, "Island");
    }
    t.lands(P0, "Plains", 2);
    t.lands(P0, "Swamp", 3);
    let life = t.life(P0);
    assert_eq!(t.library_size(P0), 3);
    t.cast(P0, liesa).go();
    assert_eq!(t.life(P0), life - 2);
    assert_eq!(t.library_size(P0), 1);
    t.resolve_all();
    assert!(t.on_battlefield(liesa));
}

/// Liesa in P0's command zone, cast from there `previous` times before, and the mana for
/// her mana cost.
fn liesa_cast_before(previous: u32) -> (TestGame, ObjectId) {
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            variant: Variant::Commander,
            ..Default::default()
        },
    );
    let liesa = t.command(P0, "Liesa, Shroud of Dusk");
    t.g.objects[liesa.0 as usize].is_commander = true;
    t.g.players[0]
        .commander_names
        .push("Liesa, Shroud of Dusk".into());
    let key = mtg_engine::kw::partner::commander_key(&t.g, liesa);
    t.g.players[0].commander_casts.insert(key, previous);
    t.lands(P0, "Plains", 2);
    t.lands(P0, "Swamp", 3);
    (t, liesa)
}

/// Whether P0 may cast Liesa now.
fn castable(t: &mut TestGame, liesa: ObjectId) -> bool {
    t.g.recompute();
    t.g.turn.priority = Some(P0);
    t.g.legal_actions(P0)
        .iter()
        .any(|a| matches!(a, mtg_engine::decision::Action::Cast { card, .. } if *card == liesa))
}

#[test]
fn each_payment_needs_the_life_the_earlier_ones_left() {
    cr!("119.4", "601.2h", "903.8");
    interp!("commander-tax-in-life-separate-payments");
    ruling!(
        "Ashiok, Wicked Manipulator",
        "Ashiok's first ability doesn't allow you to attempt to pay an amount of life greater than your current life total."
    );
    // Two payments of 2 life at 3 life: the first leaves 1, too little for the second, and
    // a cost can't be paid in part (CR 601.2h), so Liesa can't be cast.
    let (mut t, liesa) = liesa_cast_before(2);
    t.g.players[0].life = 3;
    assert!(!castable(&mut t, liesa));
    assert!(t.cast(P0, liesa).try_go().is_err());
    assert_eq!(t.life(P0), 3);
    assert_eq!(t.zone(liesa), Zone::Command);
    // With Ashiok, Wicked Manipulator and a library of more than four cards, each payment
    // exiles two cards instead and leaves the life total at 3: she can be cast.
    let (mut t, liesa) = liesa_cast_before(2);
    t.battlefield(P0, "Ashiok, Wicked Manipulator");
    t.g.players[0].life = 3;
    let library = t.library_size(P0);
    assert!(library > 4);
    assert!(castable(&mut t, liesa));
    t.cast(P0, liesa).go();
    assert_eq!(t.life(P0), 3);
    assert_eq!(t.library_size(P0), library - 4);
    // At 1 life, Ashiok doesn't let a player pay 2 life (its ruling), library or not.
    let (mut t, liesa) = liesa_cast_before(1);
    t.battlefield(P0, "Ashiok, Wicked Manipulator");
    t.g.players[0].life = 1;
    assert!(!castable(&mut t, liesa));
}
