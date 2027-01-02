//! CR 601.2g–h, 602.2b, 118.3: a cost that taps its source ({T}) and another permanent, either
//! of which the cost's mana could be tapped for.

use mtg_engine::ability::*;
use mtg_engine::card::CardDef;
use mtg_engine::decision::Answer;
use mtg_engine::mana::ManaCost;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The cost is paid whichever way the mana is planned first: with the other permanent tapped
/// before the mana is paid, the source is tapped for its {T}, not in that permanent's place.
#[test]
fn a_source_isnt_tapped_in_place_of_what_its_cost_taps_with_it() {
    cr!("118.3", "601.2g", "601.2h", "602.2b");
    // "{1}, {T}, Tap an untapped creature you control with power X: You gain 1 life."
    let cost = Cost {
        mana: ManaCost::parse("{1}"),
        parts: vec![
            CostPart::Tap,
            CostPart::TapUntapped {
                filter: Filter::and(vec![
                    Filter::creature(),
                    Filter::Power(Cmp::Eq, Box::new(Value::X)),
                ]),
                count: Value::Const(1),
            },
        ],
    };
    let ability = AbilityDef::new(
        AbilityKind::Activated(ActivatedAbility::new(
            cost,
            Body::effect(Effect::GainLife {
                who: PlayerRef::You,
                n: Value::Const(1),
            }),
        )),
        "{1}, {T}, Tap an untapped creature you control with power X: You gain 1 life.",
    );
    let def = CardDef::custom(Characteristics {
        name: "Test Captain".into(),
        card_types: TypeLine::parse("Creature — Elf").card_types,
        power: Some(1),
        toughness: Some(1),
        abilities: vec![ability],
        ..Default::default()
    });
    for (others, payable) in [
        (&["Llanowar Elves", "Forest"][..], true),
        (&["Forest", "Llanowar Elves"], true),
        (&["Llanowar Elves", "Birds of Paradise"], true),
        (&["Birds of Paradise", "Llanowar Elves"], true),
        (&["Llanowar Elves"], false),
        (&["Forest"], false),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let source = t.custom(P0, def.clone(), Zone::Battlefield);
        let others: Vec<ObjectId> = others.iter().map(|n| t.battlefield(P0, n)).collect();
        t.answer(P0, DecisionKind::X, Answer::Number(1));
        let r = t.activate(P0, source, 0, &[]);
        assert_eq!(r.is_ok(), payable, "{r:?}");
        if payable {
            assert!(t.obj(source).tapped);
            assert!(others.iter().all(|o| t.obj(*o).tapped));
        }
    }
}
