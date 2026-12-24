//! Liesa, Shroud of Dusk (compiled; was hand-written).

use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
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
fn the_tax_is_one_payment_of_the_total() {
    // Liesa cast from the command zone twice before: "pay 2 life that many times" is one
    // payment of 4 life. Vampire Scrivener: "Whenever you lose life during your turn, put a
    // +1/+1 counter on this creature." Font of Agonies: "Whenever you pay life, put that many
    // blood counters on this enchantment."
    cr!("119.4", "601.2h", "603.2c", "903.8");
    interp!("commander-tax-in-life-one-payment");
    let (mut t, liesa) = liesa_cast_before(2);
    t.set_step(P0, Step::PrecombatMain);
    let scrivener = t.battlefield(P0, "Vampire Scrivener");
    let font = t.battlefield(P0, "Font of Agonies");
    let life = t.life(P0);
    t.cast(P0, liesa).go();
    assert_eq!(t.life(P0), life - 4);
    t.settle();
    let triggers = t.g.stack.len() - 1;
    assert_eq!(triggers, 2, "one of each: {}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.counters(scrivener, "+1/+1"), 1);
    assert_eq!(t.counters(font, "blood"), 4);
}

#[test]
fn what_replaces_the_payment_sees_the_total() {
    cr!("119.4", "614.1a", "903.8");
    interp!("commander-tax-in-life-one-payment");
    ruling!(
        "Ashiok, Wicked Manipulator",
        "If you would pay life while you control Ashiok and your library does not have at least that many cards in it, you'll just pay life as normal."
    );
    // Ashiok, Wicked Manipulator: "If you would pay life while your library has at least that
    // many cards in it, exile that many cards from the top of your library instead." Three
    // cards aren't enough for a payment of 4 life; four are.
    for (cards, paid, left) in [(3, 4, 3), (4, 0, 0)] {
        let (mut t, liesa) = liesa_cast_before(2);
        t.battlefield(P0, "Ashiok, Wicked Manipulator");
        let n = t.library_size(P0) as u32;
        t.g.mill(P0, n);
        for _ in 0..cards {
            t.library_top(P0, "Island");
        }
        let life = t.life(P0);
        t.cast(P0, liesa).go();
        assert_eq!(t.life(P0), life - paid, "{cards} cards");
        assert_eq!(t.library_size(P0), left, "{cards} cards");
    }
}

#[test]
fn the_payment_needs_as_much_life_as_the_total() {
    cr!("119.4", "601.2h", "903.8");
    interp!("commander-tax-in-life-one-payment");
    ruling!(
        "Ashiok, Wicked Manipulator",
        "Ashiok's first ability doesn't allow you to attempt to pay an amount of life greater than your current life total."
    );
    // A payment of 4 life, with or without Ashiok's exiling cards instead.
    for ashiok in [false, true] {
        for life in [3, 4] {
            let (mut t, liesa) = liesa_cast_before(2);
            if ashiok {
                t.battlefield(P0, "Ashiok, Wicked Manipulator");
            }
            t.g.players[0].life = life;
            assert_eq!(castable(&mut t, liesa), life == 4, "Ashiok: {ashiok}");
            if life == 3 {
                assert!(t.cast(P0, liesa).try_go().is_err());
                assert_eq!(t.life(P0), 3);
                assert_eq!(t.zone(liesa), Zone::Command);
            }
        }
    }
}

#[test]
fn life_another_cost_asks_for_is_a_payment_of_its_own() {
    // Defiler of Faith: "As an additional cost to cast white permanent spells, you may pay 2
    // life. Those spells cost {W} less to cast if you paid life this way."
    cr!("119.4", "601.2f", "601.2h", "118.8");
    interp!("commander-tax-in-life-one-payment");
    let with_defiler = || {
        let (mut t, liesa) = liesa_cast_before(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Defiler of Faith");
        // Four lands are left, enough only with {W} less.
        let plains = t.named_on_battlefield("Plains")[0];
        t.g.tap(plains);
        (t, liesa)
    };
    let (mut t, liesa) = with_defiler();
    let scrivener = t.battlefield(P0, "Vampire Scrivener");
    let life = t.life(P0);
    t.answer_yes(P0, true);
    t.cast(P0, liesa).go();
    assert_eq!(t.life(P0), life - 6);
    t.resolve_all();
    assert_eq!(t.counters(scrivener, "+1/+1"), 2);
    // Each payment is made from the life the other left: 6 life for both, though 5 is enough
    // for either.
    for life in [5, 6] {
        let (mut t, liesa) = with_defiler();
        t.g.players[0].life = life;
        t.answer_yes(P0, true);
        assert_eq!(t.cast(P0, liesa).try_go().is_ok(), life == 6, "{life} life");
        assert_eq!(t.life(P0), if life == 6 { 0 } else { 5 });
    }
}
