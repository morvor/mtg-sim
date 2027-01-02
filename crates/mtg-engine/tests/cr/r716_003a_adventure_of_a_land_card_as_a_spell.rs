//! CR 716.3a, 601.3e: a player who may cast "a spell" from among some cards may cast a land
//! card with an Adventure as the Adventure. It can't be cast as anything else, so it's judged
//! by the Adventure's characteristics alone ("a spell with mana value 3 or less").

use mtg_engine::card::card;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A land; the Adventure is a sorcery for {2}{B}: "You may sacrifice an artifact or
/// creature. If you do, draw two cards."
const MIDGAR: &str = "Midgar, City of Mako // Reactor Raid";

fn attack_with(t: &mut TestGame, name: &str) {
    let attacker = t.battlefield(P0, name);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(attacker, P1.into())]),
    );
}

/// The Adventure was cast (from `id`), it resolves, and its controller P0 may play the land.
fn is_on_an_adventure(t: &mut TestGame, id: ObjectId) {
    let spell = t.g.current(id);
    assert_eq!(t.zone(spell), Zone::Stack, "{}", t.dump_log());
    let chars = &t.obj_now(spell).chars;
    assert_eq!(chars.name, "Reactor Raid");
    assert!(!chars.is(types::CardType::Land));
    t.resolve_all();
    assert_eq!(t.zone(id), Zone::Exile);
    t.set_step(P0, Step::PostcombatMain);
    let land = t.g.current(id);
    t.play_land(P0, land).unwrap();
    assert_eq!(t.obj_now(land).controller, P0);
}

#[test]
fn an_effect_that_lets_you_cast_a_spell_finds_the_adventure_of_a_land_card() {
    cr!("716.3a", "601.3e", "716.3d", "608.2g");
    ruling!(
        "Midgar, City of Mako // Reactor Raid",
        "Effects that allow you to cast a spell for an alternative cost or without paying its mana cost may allow you to apply those to the Adventure."
    );
    // From your hand: "Whenever this creature deals combat damage to a player, you may cast a
    // spell from your hand without paying its mana cost."
    let mut t = TestGame::new(2);
    let midgar = t.hand(P0, MIDGAR);
    let forest = t.hand(P0, "Forest");
    attack_with(&mut t, "Maelstrom Archangel");
    t.answer_choose(P0, &[midgar.into()]);
    t.advance_to_step(Step::CombatDamage);
    t.settle();
    t.g.resolve_top();
    let offered = t.asked().into_iter().find_map(|(p, d)| match d {
        Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates),
        _ => None,
    });
    let offered = offered.expect("a spell to cast");
    assert!(!offered.contains(&forest.into()), "no spell");
    is_on_an_adventure(&mut t, midgar);
    // From among cards in exile, another player's included: "... then you may cast any
    // number of spells from among those cards without paying their mana costs."
    let mut t = TestGame::new(2);
    let midgar = t.library_top(P1, MIDGAR);
    t.library_top(P0, "Forest");
    attack_with(&mut t, "Etali, Primal Storm");
    t.answer_choose_moved(P0, &[midgar.into()]);
    t.advance_to_step(Step::DeclareAttackers);
    t.settle();
    t.g.resolve_top();
    is_on_an_adventure(&mut t, midgar);
}

#[test]
fn a_spell_with_a_quality_is_judged_by_the_adventure_of_a_land_card() {
    cr!("716.3a", "601.3e", "202.3");
    ruling!(
        "Midgar, City of Mako // Reactor Raid",
        "If you cast an adventurer card as an Adventure, use only its alternative characteristics to determine whether it's legal to cast that spell."
    );
    // "You may cast a spell with mana value 3 or less from your hand ...", "... with mana
    // value 2 or less ...": the land's mana value is 0, the Adventure's is 3.
    for (expertise, ok) in [("Sram's Expertise", true), ("Kari Zev's Expertise", false)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let midgar = t.hand(P0, MIDGAR);
        t.lands(P0, "Plains", 4);
        t.lands(P0, "Mountain", 4);
        let e = t.hand(P0, expertise);
        t.answer_choose(P0, &[midgar.into()]);
        let cast = t.cast(P0, e);
        if ok {
            cast.go();
        } else {
            cast.target(bears).go();
        }
        t.settle();
        t.g.resolve_top();
        let want = if ok { Zone::Stack } else { Zone::Hand(P0) };
        assert_eq!(t.zone(midgar), want, "{expertise}");
    }
    // "... you may cast an instant or sorcery spell from your hand ..."
    let mut t = TestGame::new(2);
    let midgar = t.hand(P0, MIDGAR);
    attack_with(&mut t, "Wildfire Eternal");
    t.answer_choose(P0, &[midgar.into()]);
    t.advance_to_step(Step::DeclareBlockers);
    t.settle();
    t.g.resolve_top();
    is_on_an_adventure(&mut t, midgar);
}

#[test]
fn the_lands_with_an_adventure_are_understood() {
    cr!("716.1");
    for name in [
        MIDGAR,
        "Zanarkand, Ancient Metropolis // Lasting Fayth",
        "Jidoor, Aristocratic Capital // Overture",
        "Ishgard, the Holy See // Faith & Grief",
        "Lindblum, Industrial Regency // Mage Siege",
    ] {
        assert!(card(name).is_fully_supported(), "{name}");
    }
}
