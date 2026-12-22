//! CR 109.2: a description with a card type that names no zone and doesn't say "card",
//! "spell" or "source" means a permanent on the battlefield, so "Creatures can't be the
//! targets of spells" (Dense Foliage) and "Creatures you control can't be the targets of
//! blue spells or abilities from blue sources" (Spellbane Centaur) don't reach creature cards
//! in graveyards; "Cards in graveyards can't be the targets of spells or abilities" (Ground
//! Seal) names the zone and does (109.2a). (The engine applied the first two to cards in
//! graveyards; found by the review of nversion-stack-2, whose harness counted every
//! difference made of a card in a graveyard with a ban as Dennick's reference bug.)

use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn dense_foliage_doesnt_stop_raise_dead() {
    cr!("109.2", "109.2a");
    for (permanent, ground_seal) in [("Dense Foliage", false), ("Ground Seal", true)] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, permanent);
        let card = t.graveyard(P0, "Grizzly Bears");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.set_step(P0, Step::PrecombatMain);
        // Raise Dead: "Return target creature card from your graveyard to your hand."
        t.lands(P0, "Swamp", 1);
        let raise = t.hand(P0, "Raise Dead");
        let r = t.cast(P0, raise).target(card).try_go();
        assert_eq!(r.is_ok(), !ground_seal, "{permanent}");
        t.clear_answers();
        if !ground_seal {
            t.resolve();
            assert_eq!(t.g.player(P0).hand.len(), 1, "{permanent}");
            assert!(t.g.player(P0).graveyard.iter().all(|c| *c != card));
            // A creature on the battlefield still can't be the target of a spell: Lightning
            // Bolt is offered only the players.
            t.lands(P0, "Mountain", 1);
            let bolt = t.hand(P0, "Lightning Bolt");
            t.g.turn.priority = Some(P0);
            let _ = t.cast(P0, bolt).target(bears).try_go();
            let offered = t
                .asked()
                .into_iter()
                .rev()
                .find_map(|(q, d)| match d {
                    Decision::ChooseTargets { candidates, .. } if q == P0 => Some(candidates),
                    _ => None,
                })
                .expect("Lightning Bolt's target");
            assert_eq!(
                offered,
                vec![Entity::Player(P0), Entity::Player(P1)],
                "{permanent}"
            );
        }
    }
}

#[test]
fn spellbane_centaur_protects_creatures_not_creature_cards() {
    cr!("109.2");
    // Memory's Journey (blue): "Target player shuffles up to three target cards from their
    // graveyard into their library."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Spellbane Centaur");
    let card = t.graveyard(P1, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 2);
    let journey = t.hand(P0, "Memory's Journey");
    let s = t
        .cast(P0, journey)
        .target(Entity::Player(P1))
        .targets(&[Entity::Object(card)])
        .go();
    assert_eq!(
        t.obj(s).stack.as_deref().unwrap().chosen[0].targets,
        vec![vec![Entity::Player(P1)], vec![Entity::Object(card)]]
    );
    t.resolve();
    assert!(t.g.player(P1).graveyard.is_empty());
}

#[test]
fn tomik_still_protects_land_cards_in_graveyards() {
    cr!("109.2a");
    // Tomik, Distinguished Advokist: "Lands on the battlefield and land cards in graveyards
    // can't be the targets of spells or abilities your opponents control." (It names the
    // zones.) Groundskeeper: "{1}{G}: Return target basic land card from your graveyard to
    // your hand."
    for (tomik, stopped) in [(P1, true), (P0, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(tomik, "Tomik, Distinguished Advokist");
        let keeper = t.battlefield(P0, "Groundskeeper");
        let forest = t.graveyard(P0, "Forest");
        t.g.players[0].mana_pool.add_type(ManaType::G, 2);
        t.set_step(P0, Step::PrecombatMain);
        let r = t.activate(P0, keeper, 0, &[Entity::Object(forest)]);
        assert_eq!(r.is_err(), stopped, "Tomik controlled by {tomik:?}");
    }
}
