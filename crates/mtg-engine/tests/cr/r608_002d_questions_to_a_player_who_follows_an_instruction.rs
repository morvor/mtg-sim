//! CR 608.2d: a player asked what they may do, or pay, reads what another player's spell or
//! ability has them do as "you", and only what concerns them.

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The questions answered yes or no that `p` was asked.
fn asked(t: &TestGame, p: PlayerId) -> Vec<String> {
    let of = |(q, d)| match d {
        Decision::YesNo { prompt, .. } if q == p => Some(prompt.to_string()),
        _ => None,
    };
    t.asked().into_iter().filter_map(of).collect()
}

#[test]
fn each_player_who_may_take_part_reads_what_happens_to_them() {
    cr!("608.2d", "608.2e");
    // Snort: "Each player may discard their hand and draw five cards. Then Snort deals 5
    // damage to each opponent who discarded their hand this way."
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Snort", &[]);
    // (Each in turn, before anyone does so.)
    let order = |(p, d): (PlayerId, Decision)| matches!(d, Decision::YesNo { .. }).then_some(p);
    let order: Vec<PlayerId> = t.asked().into_iter().filter_map(order).collect();
    assert_eq!(order, [P0, P1, P2]);
    let own = "You may discard your hand, then draw five cards";
    assert_eq!(asked(&t, P0), [format!("{own}.")]);
    for p in [P1, P2] {
        let all = format!("{own}. Snort deals 5 damage to you.");
        assert_eq!(asked(&t, p), [all]);
    }
}

#[test]
fn a_player_other_than_the_controller_reads_what_follows_as_you() {
    cr!("608.2d", "118.12");
    // Chain of Silence: "That creature's controller may sacrifice a land of their choice. If
    // the player does, they may copy this spell and may choose a new target for that copy."
    // Whoever casts it, P1 reads the same.
    for by in [P0, P1] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.lands(P1, "Island", 1);
        t.set_step(by, Step::PrecombatMain);
        t.answer_yes(P1, true);
        cast_resolve(&mut t, by, "Chain of Silence", &[Entity::Object(bears)]);
        assert_eq!(
            asked(&t, P1)[..2],
            [
                "You may sacrifice a land. If you do, you may copy Chain of Silence, then you \
                 may choose new targets for the copy.",
                "You may copy Chain of Silence. You may choose new targets for the copy.",
            ],
            "{by}"
        );
    }
    // Horn of Plenty: "Whenever a player casts a spell, they may pay {1}. If the player does,
    // they draw a card at the beginning of the next end step."
    supported("Horn of Plenty");
    for by in [P0, P1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Horn of Plenty");
        t.set_step(by, Step::PrecombatMain);
        t.lands(by, "Island", 1);
        cast_resolve(&mut t, by, "Opt", &[]);
        let horn = "Pay {1}? If you do, at the beginning of the next end step, draw a card";
        let asked = asked(&t, by);
        assert!(asked.iter().any(|s| s == horn), "{by}: {asked:?}");
    }
}

#[test]
fn an_ability_a_question_quotes_is_about_the_token_that_has_it() {
    cr!("608.2d", "118.12");
    // Smothering Tithe: "Whenever an opponent draws a card, that player may pay {2}. If the
    // player doesn't, you create a Treasure token." P1 isn't told that P0 could sacrifice
    // Smothering Tithe for mana.
    supported("Smothering Tithe");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Smothering Tithe");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Island", 3);
    t.library_top(P1, "Forest");
    cast_resolve(&mut t, P1, "Opt", &[]);
    let tithe = "Pay {2}? If you don't, P0 creates a Treasure token";
    let of = asked(&t, P1);
    assert!(of.iter().any(|s| s == tithe), "{of:?}");
    // Tempting Contract: "At the beginning of your upkeep, each opponent may create a Treasure
    // token. For each opponent who does, you create a Treasure token."
    supported("Tempting Contract");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Tempting Contract");
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    for p in [P1, P2] {
        let contract = "You may create a Treasure token. P0 creates a Treasure token.";
        assert_eq!(asked(&t, p), [contract]);
    }
    // Reservoir Kraken: "At the beginning of each combat, if this creature is untapped, any
    // opponent may tap an untapped creature they control. If they do, tap this creature and
    // create a 1/1 blue Fish creature token with "This token can't be blocked.""
    supported("Reservoir Kraken");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Reservoir Kraken");
    t.battlefield(P1, "Grizzly Bears");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(
        asked(&t, P1),
        [
            "Tap an untapped creature you control? If you do, tap Reservoir Kraken, then P0 \
          creates a 1/1 blue Fish creature token with \"This token can't be blocked.\""
        ]
    );
}

#[test]
fn what_follows_an_answer_reads_on_from_it() {
    cr!("608.2c", "608.2d");
    // Rith, the Awakener: "Whenever Rith deals combat damage to a player, you may pay {2}{G}.
    // If you do, choose a color, then create a 1/1 green Saproling creature token for each
    // permanent of that color."
    supported("Rith, the Awakener");
    let mut t = TestGame::new(2);
    let rith = t.battlefield(P0, "Rith, the Awakener");
    t.lands(P0, "Forest", 3);
    let damage = vec![(rith, Entity::Player(P1), 6)];
    t.g.deal_damage_batch(damage, true);
    t.settle();
    t.resolve_all();
    assert_eq!(
        asked(&t, P0),
        [
            "Pay {2}{G}? If you do, choose a color, then create X 1/1 green Saproling creature \
          tokens, where X is the number of permanents of the chosen color on the battlefield"
        ]
    );
    // Step Between Worlds: "Each player may shuffle their hand and graveyard into their
    // library. Each player who does draws seven cards."
    supported("Step Between Worlds");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Step Between Worlds", &[]);
    for p in [P0, P1] {
        assert_eq!(
            asked(&t, p),
            [
                "You may shuffle your hand and your graveyard into your library, then draw \
              seven cards."
            ]
        );
    }
    // Aurora Eidolon: "Whenever you cast a multicolored spell, you may return this card from
    // your graveyard to your hand."
    supported("Aurora Eidolon");
    let mut t = TestGame::new(2);
    t.graveyard(P0, "Aurora Eidolon");
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Watchwolf", &[]);
    t.resolve_all();
    assert_eq!(
        asked(&t, P0),
        ["You may return Aurora Eidolon from your graveyard to your hand."]
    );
    // The Eternal Wanderer: "−4: For each player, choose a creature that player controls. Each
    // player sacrifices all creatures they control not chosen this way."
    supported("The Eternal Wanderer");
    let mut t = TestGame::new(2);
    let wanderer = t.battlefield(P0, "The Eternal Wanderer");
    for p in [P0, P1] {
        t.battlefield(p, "Hill Giant");
        t.battlefield(p, "Grizzly Bears");
    }
    t.set_step(P0, Step::PrecombatMain);
    t.activate(P0, wanderer, 2, &[]).unwrap();
    t.resolve_all();
    let choices = |(_, d)| match d {
        Decision::ChooseEntities { prompt, .. } => Some(prompt),
        _ => None,
    };
    let rest = "Each player sacrifices each other creature they control";
    assert_eq!(
        t.asked()
            .into_iter()
            .filter_map(choices)
            .collect::<Vec<_>>(),
        ["you control", "P1 controls"]
            .map(|c| format!("Choose a creature {c} on the battlefield. {rest}"))
    );
}
