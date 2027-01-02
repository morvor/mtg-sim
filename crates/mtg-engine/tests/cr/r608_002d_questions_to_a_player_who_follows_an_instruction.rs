//! CR 608.2d: a player asked what they may do, or pay, reads what another player's spell or
//! ability has them do as "you", and only what concerns them.

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::object::Zone;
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

/// "Any player may [cost]. If a player does, [effect].": each reads what follows if they pay,
/// which is nothing once a player before them has.
#[test]
fn a_player_after_the_first_to_pay_reads_that_nothing_follows() {
    cr!("608.2d", "118.12", "101.4");
    // Dash Hopes: "When you cast this spell, any player may pay 5 life. If a player does,
    // counter Dash Hopes."
    supported("Dash Hopes");
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 1);
    t.lands(P0, "Swamp", 2);
    let opt = t.hand(P0, "Opt");
    let opt = t.cast(P0, opt).go();
    for (p, pays) in [(P0, false), (P1, true), (P2, false)] {
        t.answer_yes(p, pays);
    }
    let dash = t.hand(P0, "Dash Hopes");
    t.cast(P0, dash).target(Entity::Object(opt)).go();
    t.resolve_all();
    let first = "Pay 5 life? If you do, counter Dash Hopes";
    assert_eq!([P0, P1].map(|p| asked(&t, p)), [[first], [first]]);
    assert_eq!(asked(&t, P2), ["Pay 5 life?"]);
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 15, 20]);
    assert_eq!(t.zone(dash), Zone::Graveyard(P0));
    // Worms of the Earth: "At the beginning of each upkeep, any player may sacrifice two lands
    // of their choice or have this enchantment deal 5 damage to that player. If a player does
    // either, destroy this enchantment."
    supported("Worms of the Earth");
    let mut t = TestGame::new(3);
    t.set_step(P2, Step::End);
    let worms = t.battlefield(P0, "Worms of the Earth");
    for p in [P1, P2] {
        t.lands(p, "Forest", 2);
    }
    t.answer_yes(P1, false);
    t.answer_yes(P1, true);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    let destroy = "If you do, destroy Worms of the Earth";
    let damage = "Have Worms of the Earth deal 5 damage to you?";
    let either = [
        format!(
            "Sacrifice two lands? {destroy}. If you don't, you may have Worms of the Earth deal \
             5 damage to you. {destroy}"
        ),
        format!("{damage} {destroy}"),
    ];
    assert_eq!(asked(&t, P0), either[1..]);
    assert_eq!(asked(&t, P1), either);
    let last = "Sacrifice two lands? If you don't, you may have Worms of the Earth deal 5 \
                damage to you";
    assert_eq!(asked(&t, P2), [last, damage]);
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 15, 20]);
    assert_eq!(t.zone(worms), Zone::Graveyard(P0));
}

/// "Any player may have ~ deal N damage to them. If no one does, [effect].": each is told what
/// happens then.
#[test]
fn a_player_who_may_take_damage_reads_what_happens_if_no_one_does() {
    cr!("608.2d", "101.4");
    // Browbeat: "Any player may have Browbeat deal 5 damage to them. If no one does, target
    // player draws three cards."
    supported("Browbeat");
    let mut t = TestGame::new(3);
    t.lands(P0, "Mountain", 3);
    let browbeat = t.hand(P0, "Browbeat");
    for (p, takes) in [(P0, false), (P1, true), (P2, false)] {
        t.answer_yes(p, takes);
    }
    t.cast(P0, browbeat).target(P1).go();
    t.resolve_all();
    let offer = "You may have Browbeat deal 5 damage to you.";
    for (p, draws) in [(P0, "P1 draws"), (P1, "draw"), (P2, "P1 draws")] {
        let all = format!("{offer} If no one does, {draws} three cards.");
        assert_eq!(asked(&t, p), [all]);
    }
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 15, 20]);
    // Vexing Devil: "When this creature enters, any opponent may have it deal 4 damage to
    // them. If a player does, sacrifice this creature."
    ruling!(
        "Vexing Devil",
        "chooses whether to be dealt 4 damage, then each other opponent in turn order does the same"
    );
    supported("Vexing Devil");
    let mut t = TestGame::new(3);
    t.lands(P0, "Mountain", 1);
    let devil = t.hand(P0, "Vexing Devil");
    for (p, takes) in [(P1, false), (P2, true)] {
        t.answer_yes(p, takes);
    }
    t.cast(P0, devil).go();
    t.resolve_all();
    let offer = "You may have Vexing Devil deal 4 damage to you.";
    let offer = format!("{offer} If a player does, P0 sacrifices Vexing Devil.");
    assert_eq!([P1, P2].map(|p| asked(&t, p)), [[&*offer], [&*offer]]);
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 20, 16]);
    assert_eq!(t.zone(devil), Zone::Graveyard(P0));
}

/// "Any opponent may sacrifice a creature of their choice": the one who chooses it is the one
/// who sacrifices it, not the ability's controller.
#[test]
fn a_player_reads_that_they_sacrifice_what_they_chose_themselves() {
    cr!("608.2d", "701.21a");
    // Clackbridge Troll: "At the beginning of combat on your turn, any opponent may sacrifice a
    // creature of their choice. If a player does, tap this creature, you gain 3 life, and you
    // draw a card."
    ruling!(
        "Clackbridge Troll",
        "chooses whether they want to sacrifice a creature at all and which creature to sacrifice"
    );
    supported("Clackbridge Troll");
    let mut t = TestGame::new(3);
    let troll = t.battlefield(P0, "Clackbridge Troll");
    let bears = [P1, P2].map(|p| t.battlefield(p, "Grizzly Bears"));
    t.answer(
        P2,
        DecisionKind::Entities,
        Answer::Entities(vec![Entity::Object(bears[1])]),
    );
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    let of = |(p, d)| match d {
        Decision::ChooseEntities { prompt, .. } => Some((p, prompt.to_string())),
        _ => None,
    };
    let choices: Vec<_> = t.asked().into_iter().filter_map(of).collect();
    let own = "Choose up to one creature you control on the battlefield. Sacrifice it";
    assert_eq!(choices, [P1, P2].map(|p| (p, own.to_string())));
    let zones = [Zone::Battlefield, Zone::Graveyard(P2)];
    assert_eq!(bears.map(|b| t.zone(b)), zones);
    assert!(t.obj(troll).tapped);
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
