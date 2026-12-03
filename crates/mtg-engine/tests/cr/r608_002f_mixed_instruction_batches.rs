//! An "each player" instruction whose parts mix single actions, performed for all players
//! at once (one event), with processes of several steps, performed for each player
//! individually afterwards (CR 608.2f): the first process's events are a batch of their own
//! for "one or more" triggers (CR 603.2c), not part of the single actions' (GI16 L6).
//! Hand-built body: no compiled text has such a mix.

use crate::r105_util::card_from_text;
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::TypeLine;
use mtg_engine::*;

#[test]
fn the_first_process_is_a_batch_apart_from_the_simultaneous_actions() {
    cr!("608.2f", "603.2c");
    // P0's watcher: "Whenever one or more creatures enter, you gain 1 life."
    let watcher = card_from_text(
        "Census Taker",
        "{0}",
        "Enchantment",
        None,
        "Whenever one or more creatures enter, you gain 1 life.",
    );
    let saproling = card_from_text(
        "Spore",
        "{0}",
        "Sorcery",
        None,
        "Create a 1/1 green Saproling creature token.",
    );
    let AbilityKind::Spell(s) = &saproling.faces[0].chars.abilities[0].kind else {
        panic!("a spell");
    };
    let Effect::CreateToken { spec, .. } = &s.body.effect else {
        panic!("{:?}", s.body.effect);
    };
    let token = Effect::CreateToken {
        spec: spec.clone(),
        count: Value::Const(1),
        controller: PlayerRef::Iterated,
        tapped: false,
        attacking: false,
    };
    // Each player: P1 gains 1 life and then creates a Saproling (a process of two
    // actions); P0 creates a Saproling (a single action).
    let body = Effect::ForEachPlayer {
        who: PlayerRef::EachPlayer,
        effect: Box::new(Effect::If {
            cond: Condition::PlayerMatches(PlayerRef::Iterated, PlayerFilter::Is(P1)),
            then: Box::new(Effect::Seq(vec![
                Effect::GainLife {
                    who: PlayerRef::Iterated,
                    n: Value::Const(1),
                },
                token.clone(),
            ])),
            otherwise: Box::new(token),
        }),
    };
    let def = mtg_engine::card::CardDef::custom(mtg_engine::object::Characteristics {
        name: smol_str::SmolStr::new("Mixed Muster"),
        mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
        card_types: TypeLine::parse("Sorcery").card_types,
        abilities: vec![AbilityDef::new(
            AbilityKind::Spell(SpellAbility {
                body: Body::effect(body),
            }),
            "Mixed Muster",
        )],
        ..Default::default()
    });
    let mut t = TestGame::new(2);
    t.custom(P0, watcher, Zone::Battlefield);
    let card = t.custom(P0, def, Zone::Hand(P0));
    t.g.turn.priority = Some(P0);
    t.cast(P0, card).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 21);
    // Two batches: P0's Saproling with the simultaneous actions, P1's in its process.
    assert_eq!(t.life(P0), 22);
}
