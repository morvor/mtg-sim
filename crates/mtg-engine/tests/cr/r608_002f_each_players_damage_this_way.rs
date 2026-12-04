//! The damage an "each player" instruction deals (CR 608.2f: dealt at once, one batch):
//! what each player's part dealt is that part's, and what "this way" refers to after the
//! instruction is every part's together (CR 608.2c, 120.10). Hand-built bodies: no
//! compiled card reads "dealt damage this way" or "excess damage" after a per-player damage
//! instruction (simultaneous.rs L7, docs/MUTATION.md).

use crate::r600_common::*;
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn creature_of_that_player() -> Filter {
    Filter::And(vec![
        Filter::Type(CardType::Creature),
        Filter::ControlledBy(PlayerRel::Iterated),
    ])
}

fn deal(amount: i32, to: Sel) -> Effect {
    Effect::DealDamage {
        source: Sel::This,
        amount: Value::Const(amount),
        to,
    }
}

fn cast_body(t: &mut TestGame, effect: Effect) {
    let def = mtg_engine::card::CardDef::custom(mtg_engine::object::Characteristics {
        name: smol_str::SmolStr::new("Spark"),
        mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
        card_types: TypeLine::parse("Sorcery").card_types,
        abilities: vec![spell(Body::effect(effect))],
        ..Default::default()
    });
    let card = t.custom(P0, def, Zone::Hand(P0));
    t.g.turn.priority = Some(P0);
    t.cast(P0, card).go();
    t.resolve_all();
}

#[test]
fn the_players_dealt_damage_this_way_are_every_parts() {
    cr!("608.2c", "608.2f");
    // "For each opponent, ~ deals 2 damage to that player. Draw a card for each player dealt
    // damage this way.": two opponents, two cards (not the last part's one).
    let mut t = TestGame::new(3);
    let hand = t.hand_size(P0);
    cast_body(
        &mut t,
        Effect::Seq(vec![
            Effect::ForEachPlayer {
                who: PlayerRef::EachOpponent,
                effect: Box::new(deal(2, Sel::Players(PlayerRef::Iterated))),
            },
            Effect::Draw {
                who: PlayerRef::You,
                n: Value::CountSel(Box::new(Sel::Var(vars::DAMAGED_PLAYERS))),
            },
        ]),
    );
    assert_eq!((t.life(P1), t.life(P2)), (18, 18));
    assert_eq!(t.hand_size(P0), hand + 2);
}

#[test]
fn each_parts_excess_damage_is_its_own_and_together_after() {
    cr!("608.2c", "608.2f", "120.10");
    // For each opponent, 5 damage to each creature that player controls, then you gain life
    // equal to the excess damage dealt this way: P1's Grizzly Bears (2/2) takes 3 excess,
    // P2's Hill Giant (3/3) 2. Each part reads its own: 3 + 2 life, not 5 + 5.
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P2, "Hill Giant");
    cast_body(
        &mut t,
        Effect::ForEachPlayer {
            who: PlayerRef::EachOpponent,
            effect: Box::new(Effect::Seq(vec![
                deal(5, Sel::All(creature_of_that_player())),
                Effect::GainLife {
                    who: PlayerRef::You,
                    n: Value::Var(vars::EXCESS),
                },
            ])),
        },
    );
    assert_eq!(t.life(P0), 25);
    // After the instruction, "the excess damage dealt this way" is both parts': 5.
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P2, "Hill Giant");
    cast_body(
        &mut t,
        Effect::Seq(vec![
            Effect::ForEachPlayer {
                who: PlayerRef::EachOpponent,
                effect: Box::new(deal(5, Sel::All(creature_of_that_player()))),
            },
            Effect::GainLife {
                who: PlayerRef::You,
                n: Value::Var(vars::EXCESS),
            },
        ]),
    );
    assert_eq!(t.life(P0), 25);
}

/// GI16 L3 (docs/MUTATION.md, simultaneous.rs): parts dealing damage from the same source
/// to the same recipient at once. "Each player: ~ deals 1 damage to each creature. You gain
/// life equal to the damage dealt this way.": Craw Wurm is dealt 1 damage by each of the
/// three parts, one event of 3 damage (the damage from one source to one recipient is
/// merged), and P0 gains 3 life; before, every part counted the whole event (9). Each part
/// counts what it dealt (register `each-player-shared-damage-counted-once`).
#[test]
fn damage_two_parts_deal_to_the_same_recipient_is_counted_once() {
    cr!("608.2c", "608.2f", "120.3e");
    interp!("each-player-shared-damage-counted-once");
    let mut t = TestGame::new(3);
    let wurm = t.battlefield(P1, "Craw Wurm");
    cast_body(
        &mut t,
        Effect::Seq(vec![
            Effect::ForEachPlayer {
                who: PlayerRef::EachPlayer,
                effect: Box::new(Effect::AsPlayer {
                    who: PlayerRef::Iterated,
                    effect: Box::new(deal(1, Sel::All(Filter::Type(CardType::Creature)))),
                }),
            },
            Effect::GainLife {
                who: PlayerRef::You,
                n: Value::Prev,
            },
        ]),
    );
    assert_eq!(t.obj_now(wurm).damage, 3);
    assert_eq!(t.life(P0), 23);
}

/// Each part's own "damage dealt this way" is the damage it dealt to the shared recipient:
/// "Each player: ~ deals 1 damage to each creature, then that player gains life equal to the
/// damage dealt this way." Every player gains 1 life (the merged event's 3 damage shared
/// out), not the first part all 3 and the others none, nor every part 3.
#[test]
fn each_part_counts_the_damage_it_dealt_to_a_shared_recipient() {
    cr!("608.2c", "608.2f");
    interp!("each-player-shared-damage-counted-once");
    let mut t = TestGame::new(3);
    let wurm = t.battlefield(P1, "Craw Wurm");
    cast_body(
        &mut t,
        Effect::ForEachPlayer {
            who: PlayerRef::EachPlayer,
            effect: Box::new(Effect::AsPlayer {
                who: PlayerRef::Iterated,
                effect: Box::new(Effect::Seq(vec![
                    deal(1, Sel::All(Filter::Type(CardType::Creature))),
                    Effect::GainLife {
                        who: PlayerRef::You,
                        n: Value::Prev,
                    },
                ])),
            }),
        },
    );
    assert_eq!(t.obj_now(wurm).damage, 3);
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (21, 21, 21));
}

/// The excess damage dealt to a shared recipient is counted once (CR 120.10: "If those
/// sources together dealt an amount of damage to a creature greater than lethal damage,
/// excess damage equal to the difference was dealt to that creature."): "Each player: ~
/// deals 3 damage to each creature. You gain life equal to the excess damage dealt this
/// way." Grizzly Bears is dealt 9 damage, 7 of it excess; before, each of the three parts
/// counted the 7 (21).
#[test]
fn excess_damage_to_a_shared_recipient_is_counted_once() {
    cr!("608.2c", "608.2f", "120.10");
    interp!("each-player-shared-damage-counted-once");
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Grizzly Bears");
    cast_body(
        &mut t,
        Effect::Seq(vec![
            Effect::ForEachPlayer {
                who: PlayerRef::EachPlayer,
                effect: Box::new(Effect::AsPlayer {
                    who: PlayerRef::Iterated,
                    effect: Box::new(deal(3, Sel::All(Filter::Type(CardType::Creature)))),
                }),
            },
            Effect::GainLife {
                who: PlayerRef::You,
                n: Value::Var(vars::EXCESS),
            },
        ]),
    );
    assert_eq!(t.life(P0), 27);
}
