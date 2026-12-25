//! Situations gorge-compliance's register of differences names (docs/other-engines/index.tsv,
//! source `gorge-diagnosed`): faults of XMage, of Forge or of gorge itself.

use crate::r_p015_common::attacking;
use crate::r_p081_common::tapped;
use crate::r_p108_common::{obj, put_counters};
use crate::r_p128_common::cast_any;
use crate::r_s01_common::{
    attack_with, block_and_finish, creatures, supported, tapped_lands, with_subtype,
};
use crate::r_s02_common::destroy;
use crate::r_s06_common::{activate_containing, attach_new, attached_to};
use crate::r_s25_common::{abilities_from, cast_new};
use mtg_engine::decision::{Action, Answer, SpecialAction};
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

#[test]
fn a_sacrificed_permanent_doesnt_see_the_next_sacrifice() {
    cr!("603.10a", "701.21a");
    supported("Lightless Evangel");
    supported("Umbral Collar Zealot");
    // The Evangel: "Whenever you sacrifice another creature or artifact, put a +1/+1 counter on
    // this creature." The Zealot's cost: "Sacrifice another creature or artifact".
    let mut t = game();
    let evangel = t.battlefield(P0, "Lightless Evangel");
    let zealot = t.battlefield(P0, "Umbral Collar Zealot");
    let ingot = t.battlefield(P0, "Darksteel Ingot");
    let bears = t.battlefield(P0, "Grizzly Bears");
    // Each time in response to the time before.
    for sacrificed in [ingot, evangel, bears] {
        t.answer_choose(P0, &[obj(sacrificed)]);
        activate_containing(&mut t, P0, zealot, "Surveil").unwrap();
        t.settle();
        assert!(!t.on_battlefield(sacrificed));
        assert_eq!(abilities_from(&t, evangel).len(), 1);
    }
    assert_eq!(t.stack_len(), 4);
}

#[test]
fn a_role_goes_to_the_graveyard_after_the_creature_it_was_on() {
    cr!("704.3", "704.5g", "704.5m");
    supported("Cut In");
    supported("Savior of the Sleeping");
    // Cut In: "... deals 4 damage to target creature. Create a Young Hero Role token attached to
    // up to one target creature you control." The Savior is a 2/3 with "Whenever an enchantment
    // you control is put into a graveyard from the battlefield, put a +1/+1 counter on this
    // creature."
    let mut t = game();
    let doomed = t.battlefield(P0, "Savior of the Sleeping");
    let other = t.battlefield(P0, "Savior of the Sleeping");
    cast_new(&mut t, P0, "Cut In", &[obj(doomed), obj(doomed)]);
    t.resolve();
    // The first check destroys the Savior, the second finds the Role attached to nothing.
    assert_eq!(creatures(&t, P0), vec![other]);
    assert!(with_subtype(&t, P0, "Role").is_empty());
    assert_eq!(abilities_from(&t, doomed).len(), 0);
    assert_eq!(abilities_from(&t, other).len(), 1);
}

#[test]
fn an_outlaw_that_comes_later_doesnt_change_take_the_fall() {
    cr!("608.2h");
    supported("Take the Fall");
    // "Target creature gets -1/-0 until end of turn. It gets -4/-0 until end of turn instead if
    // you control an outlaw."
    for first in [false, true] {
        let mut t = game();
        let wurm = t.battlefield(P1, "Craw Wurm");
        let pirate = first.then(|| t.enter(P0, "Triton Shorethief"));
        cast_new(&mut t, P0, "Take the Fall", &[obj(wurm)]);
        t.resolve_all();
        let power = if first { 2 } else { 5 };
        assert_eq!(t.pt(wurm), (power, 4));
        match pirate {
            Some(pirate) => destroy(&mut t, pirate),
            None => {
                t.enter(P0, "Triton Shorethief");
            }
        }
        t.settle();
        assert_eq!(t.pt(wurm), (power, 4));
    }
}

#[test]
fn an_aura_goes_to_the_graveyard_though_its_creature_was_exiled_instead_of_dying() {
    cr!("704.3", "704.5f", "704.5m", "614.6");
    supported("Gnashing of Teeth");
    // "Target creature gets -5/-5 until end of turn. If that creature would die this turn, exile
    // it instead."
    let mut t = game();
    let bears = t.battlefield(P1, "Grizzly Bears");
    let aura = attach_new(&mut t, P0, "Pacifism", bears);
    assert_eq!(attached_to(&t, aura), Some(obj(bears)));
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    cast_new(&mut t, P0, "Gnashing of Teeth", &[obj(bears)]);
    t.resolve();
    assert_eq!(t.zone(bears), Zone::Exile);
    assert_eq!(t.zone(aura), Zone::Graveyard(P0));
}

#[test]
fn a_creature_an_aura_takes_over_sees_that_aura_enter() {
    cr!("603.6a", "603.6b", "603.10");
    supported("Stalked Researcher");
    supported("Duskmourn's Domination");
    supported("Control Magic");
    // "Eerie — Whenever an enchantment you control enters ...": as Control Magic enters, its
    // controller controls the Researcher. Duskmourn's Domination takes the ability away too.
    for (aura, triggers) in [("Control Magic", 1), ("Duskmourn's Domination", 0)] {
        let mut t = game();
        let researcher = t.battlefield(P1, "Stalked Researcher");
        cast_new(&mut t, P0, aura, &[obj(researcher)]);
        t.resolve();
        assert_eq!(t.obj_now(researcher).controller, P0);
        let on_stack = abilities_from(&t, researcher);
        assert_eq!(on_stack.len(), triggers, "{aura}");
        assert!(on_stack.iter().all(|a| t.obj(*a).controller == P0));
    }
}

#[test]
fn a_creatures_controller_puts_the_counters_it_enters_with() {
    cr!("122.6", "122.6a");
    supported("Parting Gust");
    supported("Stocking the Pantry");
    supported("Gnarlbark Elm");
    supported("Lasting Tarfire");
    // Parting Gust: "... return that card to the battlefield under its owner's control with a
    // +1/+1 counter on it at the beginning of the next end step." Stocking the Pantry: "Whenever
    // you put one or more +1/+1 counters on a creature you control, put a supply counter on this
    // enchantment."
    let mut t = game();
    let pantries = [P0, P1].map(|p| t.battlefield(p, "Stocking the Pantry"));
    let bears = t.battlefield(P1, "Grizzly Bears");
    cast_new(&mut t, P0, "Parting Gust", &[obj(bears)]);
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Exile);
    t.advance_to(P0, Step::End);
    t.settle();
    t.resolve_all();
    assert_eq!(t.obj_now(bears).controller, P1);
    assert_eq!(t.counters(bears, "+1/+1"), 1);
    assert_eq!(pantries.map(|e| t.counters(e, "supply")), [0, 1]);
    // Gnarlbark Elm: "This creature enters with two -1/-1 counters on it." Lasting Tarfire: "At
    // the beginning of each end step, if you put a counter on a creature this turn, ..."
    for (p, triggers) in [(P0, 1), (P1, 0)] {
        let mut t = game();
        let tarfire = t.battlefield(P0, "Lasting Tarfire");
        let elm = t.enter(p, "Gnarlbark Elm");
        assert_eq!(t.counters(elm, "-1/-1"), 2);
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(abilities_from(&t, tarfire).len(), triggers, "{p}");
    }
}

#[test]
fn ward_goes_above_the_active_players_crime_ability() {
    cr!("603.3b", "101.4", "700.13", "702.21a");
    supported("Raven of Fell Omens");
    supported("Thunder Lasso");
    supported("Armored Armadillo");
    // Thunder Lasso: "Whenever equipped creature attacks, tap target creature defending player
    // controls." That is a crime of P0's, whose Raven triggers, and P1's Armadillo has ward.
    let mut t = game();
    let raven = t.battlefield(P0, "Raven of Fell Omens");
    let lasso = t.battlefield(P0, "Thunder Lasso");
    t.g.attach(lasso, obj(raven));
    let armadillo = t.battlefield(P1, "Armored Armadillo");
    t.answer_targets(P0, &[obj(armadillo)]);
    attack_with(&mut t, &[(raven, pl(P1))]);
    assert_eq!(attacking(&t, raven), Some(pl(P1)));
    let expected: Vec<ObjectId> = [lasso, raven, armadillo]
        .iter()
        .flat_map(|s| abilities_from(&t, *s))
        .collect();
    assert_eq!(expected.len(), 3);
    assert_eq!(t.g.stack, expected, "bottom first");
}

#[test]
fn undead_sprinter_cast_from_exile_enters_without_a_counter() {
    cr!("614.1c", "601.3");
    supported("Undead Sprinter");
    supported("Norin, Swift Survivalist");
    // "You may cast this card from your graveyard if a non-Zombie creature died this turn. If you
    // do, this creature enters with a +1/+1 counter on it." Norin: "Whenever a creature you
    // control becomes blocked, you may exile it. You may play that card from exile this turn."
    for exiled in [true, false] {
        let mut t = game();
        let sprinter = if exiled {
            let sprinter = t.battlefield(P0, "Undead Sprinter");
            t.battlefield(P0, "Norin, Swift Survivalist");
            let wall = t.battlefield(P1, "Wall of Stone");
            t.answer_yes(P0, true);
            attack_with(&mut t, &[(sprinter, pl(P1))]);
            block_and_finish(&mut t, P1, &[(wall, sprinter)]);
            assert_eq!(t.zone(sprinter), Zone::Exile);
            sprinter
        } else {
            t.graveyard(P0, "Undead Sprinter")
        };
        let bears = t.battlefield(P1, "Grizzly Bears");
        destroy(&mut t, bears);
        t.set_step(P0, Step::PostcombatMain);
        t.lands(P0, "Swamp", 1);
        t.lands(P0, "Mountain", 1);
        cast_any(&mut t, P0, sprinter);
        t.resolve_all();
        assert!(t.on_battlefield(sprinter));
        assert_eq!(t.counters(sprinter, "+1/+1"), !exiled as u32);
    }
}

#[test]
fn a_plot_cost_isnt_reduced_as_a_spells_cost_is() {
    cr!("702.170a", "702.170b", "601.2f");
    supported("Honest Rutstein");
    supported("Blacksnag Buzzard");
    // Honest Rutstein: "Creature spells you cast cost {1} less to cast." Blacksnag Buzzard costs
    // {2}{B}, and has plot {1}{B}.
    for plot in [true, false] {
        let mut t = game();
        t.battlefield(P0, "Honest Rutstein");
        t.lands(P0, "Swamp", 4);
        let buzzard = t.hand(P0, "Blacksnag Buzzard");
        if plot {
            t.g.turn.priority = Some(P0);
            let action = SpecialAction::Plot { card: buzzard };
            t.g.perform_action(P0, Action::Special(action)).unwrap();
            assert_eq!(t.zone(buzzard), Zone::Exile);
        } else {
            t.cast(P0, buzzard).go();
        }
        assert_eq!(tapped_lands(&t, P0), 2);
    }
}

#[test]
fn an_adventure_can_be_the_turns_first_sorcery_spell() {
    cr!("603.2", "716.3b");
    let name = "Aquatic Alchemist // Bubble Up";
    supported(name);
    // "Whenever you cast your first instant or sorcery spell each turn, this creature gets +2/+0
    // until end of turn." Bubble Up is a sorcery while it's on the stack, though the card isn't.
    let mut t = game();
    let alchemist = t.battlefield(P0, name);
    let card = t.hand(P0, name);
    let shock = t.graveyard(P0, "Shock");
    t.lands(P0, "Island", 3);
    t.cast(P0, card)
        .method(CastMethod::Half(1))
        .target(shock)
        .go();
    t.settle();
    assert_eq!(abilities_from(&t, alchemist).len(), 1);
    t.resolve_all();
    assert_eq!(t.zone(card), Zone::Exile);
    assert_eq!(t.pt(alchemist), (3, 3));
    cast_new(&mut t, P0, "Lightning Bolt", &[pl(P1)]);
    t.settle();
    assert_eq!(abilities_from(&t, alchemist).len(), 0);
}

#[test]
fn a_creature_come_back_wrong_isnt_returned_again_by_its_own_ability() {
    cr!("400.7", "603.10a");
    supported("Come Back Wrong");
    supported("Enduring Vitality");
    // Come Back Wrong: "Destroy target creature. If a creature card is put into a graveyard this
    // way, return it to the battlefield under your control." Enduring Vitality: "When Enduring
    // Vitality dies, if it was a creature, return it to the battlefield under its owner's
    // control. It's an enchantment."
    let mut t = game();
    let glimmer = t.battlefield(P1, "Enduring Vitality");
    cast_new(&mut t, P0, "Come Back Wrong", &[obj(glimmer)]);
    t.resolve();
    let back = t.g.current(glimmer);
    assert_ne!(back, glimmer);
    assert_eq!(abilities_from(&t, glimmer).len(), 1);
    t.resolve_all();
    assert_eq!(t.g.current(glimmer), back);
    assert_eq!(t.obj_now(back).controller, P0);
    assert!(t.obj_now(back).is(CardType::Creature));
}

#[test]
fn an_activation_cost_is_what_stands_before_the_colon() {
    cr!("602.1a", "601.2h");
    // The bottle: "{T}, Remove all elixir counters from this artifact: You gain 2 life for each
    // elixir counter removed this way."
    supported("Essence Bottle");
    let mut t = game();
    let bottle = t.battlefield(P0, "Essence Bottle");
    put_counters(&mut t, bottle, "elixir", 2);
    activate_containing(&mut t, P0, bottle, "gain 2 life").unwrap();
    assert_eq!(t.counters(bottle, "elixir"), 0);
    t.resolve_all();
    assert_eq!(t.life(P0), 24);
    // The jar: "{3}, {T}, Remove all eyeball counters from this artifact: ..." Kirk: "{2},
    // Sacrifice Kirk: Destroy target artifact or enchantment."
    for (name, needle, mana) in [
        ("Jar of Eyeballs", "Look at the top X cards", 3),
        ("Kirk, Commanding Officer", "Destroy target artifact", 2),
    ] {
        supported(name);
        for lands in [mana - 1, mana] {
            let mut t = game();
            let ingot = t.battlefield(P1, "Darksteel Ingot");
            let it = t.battlefield(P0, name);
            put_counters(&mut t, it, "eyeball", 2);
            t.lands(P0, "Swamp", lands);
            t.answer_targets(P0, &[obj(ingot)]);
            let activated = activate_containing(&mut t, P0, it, needle);
            assert_eq!(activated.is_ok(), lands == mana, "{name}, {lands}");
            assert_eq!(tapped_lands(&t, P0), if lands == mana { mana } else { 0 });
        }
    }
}

#[test]
fn a_rotating_fireplace_adds_mana_for_each_time_counter() {
    cr!("106.4", "614.1c");
    supported("Rotating Fireplace");
    // "This artifact enters tapped with a time counter on it. / {T}: Add an amount of {C} equal
    // to the number of time counters on this artifact."
    let mut t = game();
    let fireplace = t.enter(P0, "Rotating Fireplace");
    assert!(tapped(&t, fireplace));
    for counters in [1, 3] {
        t.g.untap(fireplace);
        t.activate(P0, fireplace, 0, &[]).unwrap();
        assert_eq!(t.g.player(P0).mana_pool.total(), counters);
        t.g.player_mut(P0).mana_pool.empty();
        put_counters(&mut t, fireplace, "time", 2);
    }
}

#[test]
fn a_waterbend_x_cost_can_be_paid_partly_with_mana() {
    cr!("701.67a");
    supported("Katara, Water Tribe's Hope");
    // "Waterbend {X}: Creatures you control have base power and toughness X/X until end of turn."
    let mut t = game();
    let katara = t.battlefield(P0, "Katara, Water Tribe's Hope");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.player_mut(P0).mana_pool.add_type(ManaType::U, 2);
    t.answer(P0, DecisionKind::X, Answer::Number(3));
    t.answer_choose(P0, &[obj(bears)]);
    activate_containing(&mut t, P0, katara, "Waterbend").unwrap();
    assert!(tapped(&t, bears) && !tapped(&t, katara));
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.resolve_all();
    assert_eq!(t.pt(bears), (3, 3));
}
