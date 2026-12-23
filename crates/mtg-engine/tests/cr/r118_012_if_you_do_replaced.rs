//! CR 118.11, 118.12: "If [a player] does" checks whether the player chose or started to do
//! it, "regardless of what events actually occurred", for moves, token creations and
//! counters a replacement effect changes; not when the action couldn't be started
//! (register `if-you-do-holds-though-the-action-was-replaced`, decided by the user on Dec
//! 23). "When you do" asks what happened (CR 603.12).

use super::r105_util::{card_from_text, put_in_hand};
use crate::r603_audit_common::supported;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 casts a {0} sorcery with this text, with these targets, and everything resolves.
fn cast_text(t: &mut TestGame, text: &str, targets: &[Entity]) {
    let def = card_from_text("If You Do Test", "{0}", "Sorcery", None, text);
    let spell = put_in_hand(t, P0, def);
    t.set_step(P0, Step::PrecombatMain);
    t.cast(P0, spell).targets(targets).go();
    t.resolve_all();
}

#[test]
fn a_creature_card_exiled_instead_of_put_onto_the_battlefield() {
    cr!("118.11", "118.12", "603.12", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // P1's Containment Priest exiles the Grizzly Bears P0 chooses to put onto the
    // battlefield. "If you do" holds; "When you do" doesn't trigger, since nothing was put
    // onto the battlefield.
    for (clause, priest, life) in [
        ("If you do, you gain 3 life.", false, 23),
        ("If you do, you gain 3 life.", true, 23),
        ("When you do, you gain 3 life.", false, 23),
        ("When you do, you gain 3 life.", true, 20),
    ] {
        let mut t = TestGame::new(2);
        if priest {
            t.battlefield(P1, "Containment Priest");
        }
        let bears = t.hand(P0, "Grizzly Bears");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(bears)]);
        let text =
            format!("You may put a creature card from your hand onto the battlefield. {clause}");
        cast_text(&mut t, &text, &[]);
        assert_eq!(t.in_exile("Grizzly Bears"), priest, "{clause} {priest}");
        assert_eq!(t.life(P0), life, "{clause} {priest}: {}", t.dump_log());
    }
}

#[test]
fn an_untapping_a_stun_counter_replaces_was_done_but_didnt_happen() {
    cr!("118.12", "603.12", "122.1d");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // "If a permanent with a stun counter on it would become untapped, instead remove a stun
    // counter from it": chosen, so "If you do" holds, but nothing untapped ("When you do").
    // An untapped creature can't be untapped at all.
    for (clause, tapped, stunned, life) in [
        ("If you do", true, false, 23),
        ("If you do", true, true, 23),
        ("If you do", false, false, 20),
        ("When you do", true, false, 23),
        ("When you do", true, true, 20),
        ("When you do", false, false, 20),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.obj_mut(bears).tapped = tapped;
        if stunned {
            t.g.add_counters(Entity::Object(bears), counters::STUN, 1, None);
        }
        t.answer_yes(P0, true);
        let text = format!("You may untap target creature. {clause}, you gain 3 life.");
        cast_text(&mut t, &text, &[Entity::Object(bears)]);
        assert_eq!(t.obj_now(bears).tapped, stunned, "{clause}");
        let what = format!("{clause}, tapped: {tapped}, stunned: {stunned}");
        assert_eq!(t.life(P0), life, "{what}: {}", t.dump_log());
    }
}

#[test]
fn a_move_that_cant_be_started_wasnt_done() {
    cr!("118.12", "614.17");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    supported("Grafdigger's Cage");
    // "Return target creature card from your graveyard to the battlefield. If you do, ...":
    // done though Containment Priest exiles it, not with Grafdigger's Cage ("Creature cards
    // in graveyards and libraries can't enter the battlefield.").
    for (with, zone, life) in [
        ("Containment Priest", Zone::Exile, 23),
        ("Grafdigger's Cage", Zone::Graveyard(P0), 20),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, with);
        let bears = t.graveyard(P0, "Grizzly Bears");
        cast_text(
            &mut t,
            "Return target creature card from your graveyard to the battlefield. If you do, you gain 3 life.",
            &[Entity::Object(bears)],
        );
        assert_eq!(t.zone(t.g.current(bears)), zone, "{with}");
        assert_eq!(t.life(P0), life, "{with}");
    }
}

#[test]
fn counters_reduced_to_none_were_put_but_counters_that_cant_be_werent() {
    cr!("118.12", "614.17");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // P1's Vorinclex, Monstrous Raider ("If an opponent would put one or more counters on a
    // permanent or player, they put half that many ... instead, rounded down.") leaves
    // none of P0's one counter: P0 started to put it. With Solemnity ("Counters can't be
    // put on artifacts, creatures, enchantments, or lands.") P0 couldn't.
    for (with, counters, life) in [
        ("Grizzly Bears", 1, 23),
        ("Vorinclex, Monstrous Raider", 0, 23),
        ("Solemnity", 0, 20),
    ] {
        supported(with);
        let mut t = TestGame::new(2);
        t.battlefield(P1, with);
        let ogre = t.battlefield(P0, "Gray Ogre");
        cast_text(
            &mut t,
            "Put a +1/+1 counter on target creature. If you do, you gain 3 life.",
            &[Entity::Object(ogre)],
        );
        assert_eq!(t.counters(ogre, counters::PLUS1), counters, "{with}");
        assert_eq!(t.life(P0), life, "{with}: {}", t.dump_log());
    }
}

#[test]
fn primal_surge_repeats_though_the_card_was_exiled_instead() {
    cr!("118.12", "608.2c", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    ruling!(
        "Primal Surge",
        "If you exile a permanent card that you can’t put onto the battlefield (such as an Aura with nothing legal to enchant)"
    );
    // "Exile the top card of your library. If it's a permanent card, you may put it onto the
    // battlefield. If you do, repeat this process." P1's Containment Priest exiles the
    // Grizzly Bears instead, and P0 goes on to the Forest and the card under it. An Aura
    // with nothing to enchant ends it.
    for (first, zone, goes_on) in [
        ("Grizzly Bears", Zone::Exile, true),
        ("Setessan Training", Zone::Exile, false),
    ] {
        let mut t = TestGame::new(2);
        if goes_on {
            t.battlefield(P1, "Containment Priest");
        }
        t.lands(P0, "Forest", 10);
        t.library_top(P0, "Lightning Bolt");
        let island = t.library_top(P0, "Island");
        let top = t.library_top(P0, first);
        let spell = t.hand(P0, "Primal Surge");
        for _ in 0..3 {
            t.answer_yes(P0, true);
        }
        t.cast(P0, spell).go();
        t.resolve();
        assert_eq!(t.zone(t.g.current(top)), zone, "{first}");
        assert_eq!(t.on_battlefield(t.g.current(island)), goes_on, "{first}");
        assert_eq!(t.in_exile("Lightning Bolt"), goes_on, "{first}");
    }
}

#[test]
fn an_opponent_who_accepts_tempt_with_immortality_does_though_the_card_is_exiled() {
    cr!("118.12", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    ruling!(
        "Tempt with Immortality",
        "Then, the effect happens again for you a number of times equal to the number of opponents who accepted."
    );
    // "Return a creature card from your graveyard to the battlefield. Each opponent may
    // return a creature card from their graveyard to the battlefield. For each opponent who
    // does, return a creature card from your graveyard to the battlefield." P1 accepts with
    // Containment Priest on the battlefield: every card is exiled, P0's second too.
    for (accepts, exiled) in [(false, 1), (true, 2)] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Containment Priest");
        let mine = [
            t.graveyard(P0, "Grizzly Bears"),
            t.graveyard(P0, "Hill Giant"),
        ];
        t.graveyard(P1, "Gray Ogre");
        t.answer_yes(P1, accepts);
        t.lands(P0, "Swamp", 5);
        let spell = t.hand(P0, "Tempt with Immortality");
        t.set_step(P0, Step::PrecombatMain);
        t.cast(P0, spell).go();
        t.resolve_all();
        let gone = mine
            .iter()
            .filter(|c| t.zone(t.g.current(**c)) == Zone::Exile)
            .count();
        assert_eq!(gone, exiled, "accepts {accepts}");
        assert_eq!(t.in_exile("Gray Ogre"), accepts);
    }
}
