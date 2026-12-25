//! Situations Magic Online's patch notes name as fixed (docs/other-engines/index.tsv, source
//! `mtgo`): the notes from July 2025 on.

use crate::r_p081_common::{player_counters, tapped};
use crate::r_p108_common::{obj, put_counters};
use crate::r_p144_common::on_top;
use crate::r_p163_common::{reveals, shuffles};
use crate::r_s01_common::{
    asked_since, attack_with, creatures, supported, tapped_lands, tokens, with_subtype,
};
use crate::r_s02_common::{can_activate, can_cast, create_token, destroy, target_candidates};
use crate::r_s06_common::{activate_containing, attached_to, has_kw};
use crate::r_s21_common::legal_blocks;
use crate::r_s25_common::{cast_new, spell_copies, targets_of};
use mtg_engine::decision::Action;
use mtg_engine::decision::Answer;
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::keywords::KeywordKind;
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
    game_of(2)
}

fn game_of(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn ready(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].summoning_sick = false;
}

#[test]
fn a_modal_spell_must_target_the_flagbearer_too() {
    cr!("601.2c", "700.2c", "702.47a");
    ruling!(
        "Psychic Puppetry",
        "You choose all targets for the spell after revealing cards you want to splice, including any targets required by the text of any of those cards."
    );
    supported("Thraben Charm");
    supported("Psychic Puppetry");
    supported("Coalition Honor Guard");
    let mut t = game();
    let guard = t.battlefield(P1, "Coalition Honor Guard");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    let charm = t.hand(P0, "Thraben Charm");
    t.lands(P0, "Plains", 2);
    // The Bears can't be the target: the answer isn't legal, so the Honor Guard is.
    let spell = t.cast(P0, charm).modes(&[0]).targets(&[obj(bears)]).go();
    assert_eq!(targets_of(&t, spell), [obj(guard)]);
    // The Honor Guard can't be the target of the second mode, "Destroy target enchantment."
    let mut t = game();
    t.battlefield(P1, "Coalition Honor Guard");
    let anthem = t.battlefield(P1, "Glorious Anthem");
    let charm = t.hand(P0, "Thraben Charm");
    t.lands(P0, "Plains", 2);
    let spell = t.cast(P0, charm).modes(&[1]).targets(&[obj(anthem)]).go();
    assert_eq!(targets_of(&t, spell), [obj(anthem)]);
    // So must a spell without targets of its own that gets one from a spliced card.
    let mut t = game();
    let guard = t.battlefield(P1, "Coalition Honor Guard");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Island", 2);
    t.hand(P0, "Psychic Puppetry");
    let mists = t.hand(P0, "Reach Through Mists");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    let spell = t.cast(P0, mists).targets(&[obj(bears)]).go();
    assert_eq!(targets_of(&t, spell), [obj(guard)]);
}

#[test]
fn a_bronzehide_lion_with_nothing_to_enchant_stays_in_the_graveyard() {
    cr!("303.4g", "303.4f");
    supported("Bronzehide Lion");
    // It returns as an Aura with "enchant creature you control".
    for host in [true, false] {
        let mut t = game();
        let lion = t.battlefield(P0, "Bronzehide Lion");
        t.battlefield(P1, "Grizzly Bears");
        let giant = host.then(|| t.battlefield(P0, "Hill Giant"));
        destroy(&mut t, lion);
        let card = t.g.current(lion);
        assert_eq!(t.stack_len(), 1);
        t.resolve_all();
        if let Some(giant) = giant {
            assert_eq!(attached_to(&t, lion), Some(obj(giant)));
        } else {
            // It stayed there all along: a card that had returned would be a new object.
            assert_eq!(t.zone(lion), Zone::Graveyard(P0));
            assert_eq!(t.g.current(lion), card);
        }
    }
}

#[test]
fn no_as_enters_ability_works_under_dress_down() {
    cr!("614.12", "613.1f", "702.176a", "702.43a");
    supported("Dress Down");
    supported("Overlord of the Hauntwoods");
    supported("Phyrexian Metamorph");
    supported("Arcbound Ravager");
    // The impending cost was paid, but the Overlord would exist on the battlefield without
    // impending: no time counters, a creature.
    let mut t = game();
    t.battlefield(P1, "Dress Down");
    t.lands(P0, "Forest", 3);
    let overlord = t.hand(P0, "Overlord of the Hauntwoods");
    let method = CastMethod::Keyword(KeywordKind::Impending);
    t.cast(P0, overlord).method(method).go();
    t.resolve_all();
    assert_eq!(t.counters(overlord, "time"), 0);
    assert!(t.obj_now(overlord).is(CardType::Creature));
    assert!(tokens(&t, P0).is_empty());
    // The Metamorph copies nothing and the Ravager has no counter: both are 0/0.
    let mut t = game();
    t.battlefield(P1, "Dress Down");
    t.battlefield(P1, "Hill Giant");
    t.answer_yes(P0, true);
    let metamorph = cast_new(&mut t, P0, "Phyrexian Metamorph", &[]);
    t.resolve_all();
    assert_eq!(t.zone(metamorph), Zone::Graveyard(P0));
    let ravager = cast_new(&mut t, P0, "Arcbound Ravager", &[]);
    t.resolve_all();
    assert_eq!(t.zone(ravager), Zone::Graveyard(P0));
}

#[test]
fn a_land_face_put_into_the_graveyard_is_a_permanent_leaving_for_revolt() {
    cr!("712.9");
    supported("Fatal Push");
    supported("Bala Ged Recovery // Bala Ged Sanctuary");
    for revolt in [false, true] {
        let mut t = game();
        if revolt {
            let card = t.hand(P0, "Bala Ged Recovery // Bala Ged Sanctuary");
            t.g.turn.priority = Some(P0);
            t.g.recompute();
            let play =
                t.g.legal_actions(P0)
                    .into_iter()
                    .find(|a| matches!(a, Action::PlayLand { card: c, .. } if *c == card))
                    .expect("its land face can be played");
            t.g.take_action(P0, play);
            assert!(t.on_battlefield(card));
            destroy(&mut t, card);
        }
        // Mana value 4: more than 2, and destroyed only with revolt.
        let giant = t.battlefield(P1, "Hill Giant");
        cast_new(&mut t, P0, "Fatal Push", &[obj(giant)]);
        t.resolve_all();
        assert_eq!(t.on_battlefield(giant), !revolt);
    }
}

#[test]
fn cards_milled_onto_the_bottom_of_a_library_cant_be_put_into_hand() {
    cr!("701.17c", "608.2c", "118.12");
    supported("Ripples of Undeath");
    supported("Wheel of Sun and Moon");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ripples of Undeath");
    crate::r_s06_common::attach_new(&mut t, P0, "Wheel of Sun and Moon", pl(P0));
    t.lands(P0, "Swamp", 1);
    t.set_step(P0, Step::Draw);
    let library = t.library_size(P0);
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    t.resolve_all();
    // {1} and 3 life were paid all the same.
    assert_eq!((t.life(P0), tapped_lands(&t, P0)), (17, 1));
    assert_eq!((t.library_size(P0), t.graveyard_size(P0)), (library, 0));
    assert_eq!(t.hand_size(P0), hand);
}

#[test]
fn containment_priest_lets_kaito_enter_by_ninjutsu() {
    cr!("614.12", "306.5b", "702.49a");
    interp!("entering-counters-dont-count-as-it-enters");
    supported("Kaito, Bane of Nightmares");
    supported("Containment Priest");
    // He's a creature on your turn only "as long as Kaito has one or more loyalty counters on
    // him", and he has none until he's there.
    let mut t = game();
    t.battlefield(P1, "Containment Priest");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let kaito = t.hand(P0, "Kaito, Bane of Nightmares");
    t.lands(P0, "Island", 2);
    t.lands(P0, "Swamp", 1);
    attack_with(&mut t, &[(bear, pl(P1))]);
    t.advance_to(P0, Step::DeclareBlockers);
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    let action =
        t.g.legal_actions(P0)
            .into_iter()
            .find(|a| {
                format!("{a:?}").contains("Ninjutsu")
                    || matches!(a, Action::Activate { source, .. } if *source == kaito)
            })
            .expect("ninjutsu");
    t.g.take_action(P0, action);
    t.resolve_all();
    assert!(t.on_battlefield(kaito));
    assert_eq!(t.counters(kaito, "loyalty"), 4);
    assert!(t.obj_now(kaito).is(CardType::Creature));
    // A card that is a creature as it enters is exiled instead.
    let giant = t.enter(P0, "Hill Giant");
    assert_eq!(t.zone(giant), Zone::Exile);
}

#[test]
fn foundry_helix_gains_life_for_an_artifact() {
    cr!("601.2h", "608.2h");
    supported("Foundry Helix");
    for (name, life) in [("Mind Stone", 24), ("Forest", 20)] {
        let mut t = game();
        let fodder = t.battlefield(P0, name);
        t.answer_choose(P0, &[obj(fodder)]);
        cast_new(&mut t, P0, "Foundry Helix", &[pl(P1)]);
        t.resolve_all();
        assert!(!t.on_battlefield(fodder));
        assert_eq!((t.life(P0), t.life(P1)), (life, 16), "{name}");
    }
}

#[test]
fn a_rejuvenator_with_negative_power_finds_no_lands() {
    cr!("107.1b", "608.2h");
    ruling!(
        "Rampant Rejuvenator",
        "Use Rampant Rejuvenator's power as it last existed on the battlefield to determine the value of X for its last ability."
    );
    supported("Rampant Rejuvenator");
    // Dismember: -5/-5 on a 2/2.
    for (kill, lands) in [("Dismember", 0), ("Doom Blade", 2)] {
        let mut t = game();
        let top = on_top(&mut t, P0, &["Forest", "Forest", "Forest"]);
        let plant = t.enter(P0, "Rampant Rejuvenator");
        cast_new(&mut t, P1, kill, &[obj(plant)]);
        t.answer_choose(P0, &[obj(top[0]), obj(top[1]), obj(top[2])]);
        t.answer_choose(P0, &[obj(top[0]), obj(top[1])]);
        t.resolve_all();
        assert!(!t.on_battlefield(plant));
        assert_eq!(with_subtype(&t, P0, "Forest").len(), lands, "{kill}");
    }
}

#[test]
fn vonas_hunger_without_the_blessing_takes_one_creature() {
    cr!("702.131a");
    supported("Vona's Hunger");
    for (lands, left) in [(0, 3), (10, 2)] {
        let mut t = game();
        t.lands(P0, "Forest", lands);
        for _ in 0..4 {
            t.battlefield(P1, "Grizzly Bears");
        }
        t.answer_choose(P1, &[]);
        let card = t.hand(P0, "Vona's Hunger");
        crate::r_s01_common::give_mana_for(&mut t, P0, "Vona's Hunger");
        t.cast(P0, card).go();
        t.resolve_all();
        assert_eq!(creatures(&t, P1).len(), left, "{lands} lands");
    }
}

#[test]
fn far_wanderings_needs_seven_cards_for_threshold() {
    cr!("608.2h", "608.2n");
    supported("Far Wanderings");
    // The spell itself isn't in the graveyard while it resolves.
    for (cards, found) in [(6, 1), (7, 3)] {
        let mut t = game();
        for _ in 0..cards {
            t.graveyard(P0, "Shock");
        }
        on_top(&mut t, P0, &["Swamp", "Swamp", "Swamp"]);
        cast_new(&mut t, P0, "Far Wanderings", &[]);
        t.resolve_all();
        let swamps = with_subtype(&t, P0, "Swamp");
        assert_eq!(swamps.len(), found, "{cards} cards");
        assert!(swamps.iter().all(|s| tapped(&t, *s)));
    }
}

#[test]
fn hallowed_moonlight_and_mistcaller_exile_what_living_death_returns() {
    cr!("614.1a", "614.6");
    supported("Hallowed Moonlight");
    supported("Mistcaller");
    for spell in ["Living Death", "Living End"] {
        supported(spell);
        for stopper in ["Hallowed Moonlight", "Mistcaller", "neither"] {
            let mut t = game();
            let bear = t.graveyard(P0, "Grizzly Bears");
            let giant = t.graveyard(P1, "Hill Giant");
            if stopper == "Hallowed Moonlight" {
                cast_new(&mut t, P1, stopper, &[]);
            } else if stopper == "Mistcaller" {
                let caller = t.battlefield(P1, stopper);
                activate_containing(&mut t, P1, caller, "Sacrifice").unwrap();
            }
            t.resolve_all();
            // Living End has no mana cost: cast without paying it, as suspend has it cast.
            let card = t.hand(P0, spell);
            let turn = mtg_engine::ability::Duration::EndOfTurn;
            mtg_engine::casting::grant_play_permission(&mut t.g, P0, vec![card], turn, true, None);
            t.cast(P0, card).method(CastMethod::Free).go();
            t.resolve_all();
            let back = stopper == "neither";
            let zone = if back { Zone::Battlefield } else { Zone::Exile };
            assert_eq!(
                (t.zone(bear), t.zone(giant)),
                (zone, zone),
                "{spell}, {stopper}"
            );
            let n = usize::from(back);
            assert_eq!((creatures(&t, P0).len(), creatures(&t, P1).len()), (n, n));
        }
    }
}

#[test]
fn playing_a_modal_cards_land_face_sacrifices_a_city_of_traitors() {
    cr!("712.9", "305.1", "603.2");
    supported("City of Traitors");
    let mut t = game();
    let city = t.battlefield(P0, "City of Traitors");
    let card = t.hand(P0, "Bala Ged Recovery // Bala Ged Sanctuary");
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    let play =
        t.g.legal_actions(P0)
            .into_iter()
            .find(|a| matches!(a, Action::PlayLand { card: c, .. } if *c == card))
            .expect("its land face can be played");
    t.g.take_action(P0, play);
    t.settle();
    t.resolve_all();
    assert!(!t.on_battlefield(city) && t.on_battlefield(card));
}

#[test]
fn lyzolda_looks_at_the_sacrificed_creatures_colors() {
    cr!("608.2h", "105.2");
    supported("Lyzolda, the Blood Witch");
    for (name, life, cards) in [
        ("Hill Giant", 18, 0),
        ("Scathe Zombies", 20, 1),
        // Both red and black.
        ("Rakdos Shred-Freak", 18, 1),
        ("Grizzly Bears", 20, 0),
    ] {
        let mut t = game();
        let witch = t.battlefield(P0, "Lyzolda, the Blood Witch");
        let fodder = t.battlefield(P0, name);
        t.lands(P0, "Swamp", 2);
        let hand = t.hand_size(P0);
        t.answer_choose(P0, &[obj(fodder)]);
        t.answer_targets(P0, &[pl(P1)]);
        activate_containing(&mut t, P0, witch, "Sacrifice a creature").unwrap();
        t.resolve_all();
        assert_eq!(
            (t.life(P1), t.hand_size(P0) - hand),
            (life, cards),
            "{name}"
        );
    }
}

#[test]
fn cumulative_upkeep_without_counters_costs_nothing() {
    cr!("702.24a", "118.5");
    supported("Solemnity");
    supported("Mystic Remora");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Solemnity");
    let remora = t.battlefield(P0, "Mystic Remora");
    t.set_step(P1, Step::End);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.counters(remora, "age"), 0);
    assert!(t.on_battlefield(remora));
}

#[test]
fn diaochan_has_an_opponent_choose_the_second_target() {
    cr!("601.2c", "602.2b", "608.2c");
    supported("Diaochan, Artful Beauty");
    let mut t = game();
    let diaochan = t.battlefield(P0, "Diaochan, Artful Beauty");
    ready(&mut t, diaochan);
    let theirs = t.battlefield(P1, "Hill Giant");
    let mine = t.battlefield(P0, "Grizzly Bears");
    let from = t.asked().len();
    t.answer_targets(P0, &[obj(theirs)]);
    t.answer_targets(P1, &[obj(mine)]);
    activate_containing(&mut t, P0, diaochan, "Destroy target creature").unwrap();
    assert!(!target_candidates(&t, P1, from).is_empty());
    t.resolve_all();
    assert!(!t.on_battlefield(theirs) && !t.on_battlefield(mine));
    assert!(t.on_battlefield(diaochan));
}

#[test]
fn hei_bai_reveals_the_whole_library_when_there_is_no_shrine() {
    cr!("701.20a", "701.24a");
    supported("Hei Bai, Forest Guardian");
    let mut t = game();
    on_top(&mut t, P0, &["Forest", "Hill Giant", "Shock"]);
    let mut library = t.g.player(P0).library.clone();
    t.answer_yes(P0, true);
    t.enter(P0, "Hei Bai, Forest Guardian");
    t.resolve_all();
    assert_eq!(t.library_size(P0), library.len());
    library.reverse();
    assert_eq!(reveals(&t, P0), library, "every card, from the top");
    assert_eq!(shuffles(&t, P0), 1);
    assert_eq!(t.g.permanents().filter(|o| o.controller == P0).count(), 1);
}

#[test]
fn a_tidebinder_phasing_out_gives_the_abilities_back() {
    cr!("702.26f", "611.2b");
    supported("Tishana's Tidebinder");
    let mut t = game();
    let wizard = t.battlefield(P1, "Prodigal Sorcerer");
    ready(&mut t, wizard);
    t.answer_targets(P1, &[pl(P0)]);
    activate_containing(&mut t, P1, wizard, "1 damage").unwrap();
    let ability = *t.g.stack.last().unwrap();
    t.answer_targets(P0, &[obj(ability)]);
    let tide = t.enter(P0, "Tishana's Tidebinder");
    t.settle();
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    assert!(!can_activate(&mut t, P1, wizard));
    t.g.objects[wizard.0 as usize].tapped = false;
    assert!(!can_activate(&mut t, P1, wizard));
    mtg_engine::keyword_impls::phase_out(&mut t.g, vec![tide]);
    t.settle();
    assert!(can_activate(&mut t, P1, wizard));
    // The effect has ended: it doesn't begin again.
    mtg_engine::keyword_impls::phase_in(&mut t.g, tide);
    t.settle();
    assert!(can_activate(&mut t, P1, wizard));
    // Phased out before its ability resolves: the duration never starts.
    let mut t = game();
    let wizard = t.battlefield(P1, "Prodigal Sorcerer");
    ready(&mut t, wizard);
    t.answer_targets(P1, &[pl(P0)]);
    activate_containing(&mut t, P1, wizard, "1 damage").unwrap();
    let ability = *t.g.stack.last().unwrap();
    t.answer_targets(P0, &[obj(ability)]);
    let tide = t.enter(P0, "Tishana's Tidebinder");
    t.settle();
    assert_eq!(t.stack_len(), 2);
    mtg_engine::keyword_impls::phase_out(&mut t.g, vec![tide]);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    t.g.objects[wizard.0 as usize].tapped = false;
    assert!(can_activate(&mut t, P1, wizard));
}

#[test]
fn a_soul_cauldron_gives_dryad_arbors_mana_ability() {
    cr!("305.6", "605.1a", "611.3a");
    supported("Agatha's Soul Cauldron");
    let mut t = game();
    let cauldron = t.battlefield(P0, "Agatha's Soul Cauldron");
    let arbor = t.graveyard(P0, "Dryad Arbor");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let plain = t.battlefield(P0, "Hill Giant");
    ready(&mut t, bear);
    ready(&mut t, plain);
    t.answer_targets(P0, &[obj(arbor)]);
    t.answer_targets(P0, &[obj(bear)]);
    activate_containing(&mut t, P0, cauldron, "Exile target card").unwrap();
    t.resolve_all();
    assert_eq!(t.zone(arbor), Zone::Exile);
    assert_eq!(t.counters(bear, "+1/+1"), 1);
    // {G}: the Bears can pay for a Llanowar Elves, the Giant alone couldn't.
    let elves = t.hand(P0, "Llanowar Elves");
    assert!(can_cast(&mut t, P0, elves, CastMethod::Normal));
    t.cast(P0, elves).go();
    assert!(tapped(&t, bear) && !tapped(&t, plain));
}

#[test]
fn a_vigilant_civil_servant_cant_tap_itself() {
    cr!("702.20b", "608.2d");
    supported("Civil Servant");
    // "You may tap another untapped Citizen you control. If you do, this creature gets +1/+0 and
    // gains lifelink until end of turn."
    for another in [true, false] {
        let mut t = game();
        let servant = t.battlefield(P0, "Civil Servant");
        let other = another.then(|| t.battlefield(P0, "Civil Servant"));
        t.battlefield(P0, "Always Watching");
        t.answer_yes(P0, true);
        attack_with(&mut t, &[(servant, pl(P1))]);
        t.resolve_all();
        assert!(!tapped(&t, servant));
        assert!(other.is_none_or(|o| tapped(&t, o)));
        assert_eq!(has_kw(&t, servant, KeywordKind::Lifelink), another);
        assert_eq!(t.pt(servant), (3 + another as i32, 4));
    }
}

#[test]
fn a_harmonize_creature_isnt_tapped_for_mana_too() {
    cr!("702.180a", "702.180b", "118.3");
    supported("Channeled Dragonfire");
    // Harmonize {5}{R}{R}. A Llanowar Elves (power 1) and six Mountains: tapped for the
    // reduction the cost is {4}{R}{R}, which the Mountains pay. With five Mountains it would
    // have to be tapped twice.
    // Beside a Hill Giant (power 3) it can make one of the four mana {2}{R}{R} needs.
    for (mountains, giant, can) in [
        (5, false, false),
        (6, false, true),
        (2, true, false),
        (3, true, true),
    ] {
        let mut t = game();
        let elves = t.battlefield(P0, "Llanowar Elves");
        ready(&mut t, elves);
        let mut tap = elves;
        if giant {
            tap = t.battlefield(P0, "Hill Giant");
        }
        t.lands(P0, "Mountain", mountains);
        let card = t.graveyard(P0, "Channeled Dragonfire");
        let method = CastMethod::Keyword(KeywordKind::Harmonize);
        let now = can_cast(&mut t, P0, card, method.clone());
        assert_eq!(now, can, "{mountains} Mountains, Hill Giant: {giant}");
        if can {
            t.answer_choose(P0, &[obj(tap)]);
            t.cast(P0, card).method(method).target(P1).go();
            assert!(tapped(&t, tap) && tapped(&t, elves));
            assert_eq!(tapped_lands(&t, P0), mountains);
            t.resolve_all();
            assert_eq!(t.life(P1), 18);
        }
    }
}

#[test]
fn an_opposition_agents_controller_may_fail_to_find() {
    cr!("701.23b", "724.5");
    supported("Opposition Agent");
    supported("Mindslaver");
    for slaver in [false, true] {
        let mut t = game();
        if slaver {
            // P1 controls P0 during P0's next turn.
            t.set_step(P1, Step::PrecombatMain);
            let slaver = t.battlefield(P1, "Mindslaver");
            t.lands(P1, "Island", 4);
            t.activate(P1, slaver, 0, &[pl(P0)]).unwrap();
            t.resolve_all();
            t.advance_to(P0, Step::PrecombatMain);
        } else {
            t.battlefield(P1, "Opposition Agent");
        }
        let forest = on_top(&mut t, P0, &["Forest"])[0];
        t.answer_choose(P1, &[]);
        cast_new(&mut t, P0, "Rampant Growth", &[]);
        let from = t.asked().len();
        t.resolve_all();
        let asked = asked_since(&t, from);
        // The question is P0's, answered by P1 (the empty choice above; by default the Forest
        // would be found).
        assert!(asked
            .iter()
            .any(|(p, d)| *p == P0 && matches!(d, Decision::ChooseEntities { min: 0, .. })));
        // The Forest is still in the library: nothing was found.
        assert_eq!(t.zone(forest), Zone::Library(P0));
    }
}

#[test]
fn an_adventure_cast_from_the_graveyard_is_a_creature_card_leaving_it() {
    cr!("716.4", "601.2a", "603.10a");
    supported("Insidious Roots");
    supported("Mosswood Dreadknight");
    let mut t = game();
    let knight = t.battlefield(P0, "Mosswood Dreadknight");
    t.battlefield(P0, "Insidious Roots");
    t.answer_yes(P0, true);
    destroy(&mut t, knight);
    t.resolve_all();
    let knight = t.g.current(knight);
    t.lands(P0, "Swamp", 2);
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    let cast =
        t.g.legal_actions(P0)
            .into_iter()
            .find(|a| matches!(a, Action::Cast { card, .. } if *card == knight))
            .expect("castable as an Adventure");
    t.g.take_action(P0, cast);
    t.settle();
    assert_eq!(t.stack_len(), 2, "the Adventure and the Roots' ability");
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 1);
}

#[test]
fn a_split_card_has_the_name_of_either_half() {
    cr!("709.4a");
    supported("Cursed Scroll");
    for name in ["Fire", "Ice"] {
        let mut t = game();
        let scroll = t.battlefield(P0, "Cursed Scroll");
        t.lands(P0, "Wastes", 3);
        t.hand(P0, "Fire // Ice");
        t.answer(P0, DecisionKind::Name, Answer::Text(name.to_string()));
        t.answer_targets(P0, &[pl(P1)]);
        activate_containing(&mut t, P0, scroll, "Choose a card name").unwrap();
        t.resolve_all();
        assert_eq!(t.life(P1), 18, "{name}");
    }
}

#[test]
fn demonic_stench_shrinks_every_creature_that_blocked() {
    cr!("509.1g", "608.2i");
    supported("Hezrou");
    let mut t = game_of(3);
    let one = t.battlefield(P0, "Hill Giant");
    let two = t.battlefield(P0, "Hill Giant");
    let first = t.battlefield(P1, "Colossal Dreadmaw");
    let second = t.battlefield(P2, "Colossal Dreadmaw");
    let idle = t.battlefield(P2, "Colossal Dreadmaw");
    t.answer(
        P2,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(second, two)]),
    );
    t.attack(&[(one, pl(P1)), (two, pl(P2))], &[(first, one)]);
    t.advance_to(P0, Step::PostcombatMain);
    let card = t.hand(P0, "Hezrou");
    t.lands(P0, "Swamp", 1);
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    let cast =
        t.g.legal_actions(P0)
            .into_iter()
            .find(|a| matches!(a, Action::Cast { card: c, .. } if *c == card))
            .expect("Demonic Stench");
    t.g.take_action(P0, cast);
    t.resolve_all();
    assert_eq!(
        (t.pt(first), t.pt(second), t.pt(idle)),
        ((5, 5), (5, 5), (6, 6))
    );
}

#[test]
fn an_ozolith_destroyed_in_response_moves_no_counters() {
    cr!("122.5");
    ruling!(
        "The Ozolith",
        "leaves the battlefield after the last ability triggers but before it resolves, you can't move any counters from it"
    );
    supported("The Ozolith");
    for destroyed in [true, false] {
        let mut t = game();
        let ozolith = t.battlefield(P0, "The Ozolith");
        put_counters(&mut t, ozolith, "+1/+1", 3);
        let bear = t.battlefield(P0, "Grizzly Bears");
        t.answer_targets(P0, &[obj(bear)]);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if destroyed {
            destroy(&mut t, ozolith);
        }
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(t.counters(bear, "+1/+1"), if destroyed { 0 } else { 3 });
    }
}

#[test]
fn a_grave_reaver_that_left_still_returns_a_creature() {
    cr!("113.7a", "400.7e");
    supported("Colossal Grave-Reaver");
    let mut t = game();
    let milled = on_top(&mut t, P0, &["Hill Giant", "Forest", "Shock"]);
    let dragon = t.enter(P0, "Colossal Grave-Reaver");
    t.settle();
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 1);
    destroy(&mut t, dragon);
    t.resolve_all();
    assert!(t.on_battlefield(milled[0]) && !t.on_battlefield(dragon));
}

#[test]
fn out_of_the_tombs_without_a_creature_card_loses_the_game() {
    cr!("614.6", "104.3e");
    supported("Out of the Tombs");
    for creature in [true, false] {
        let mut t = game();
        t.battlefield(P0, "Out of the Tombs");
        let card = creature.then(|| t.graveyard(P0, "Grizzly Bears"));
        for c in t.g.player(P0).library.clone() {
            t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
        }
        t.g.draw_cards(P0, 1);
        // The effect says so: it isn't the loss state-based actions have for an empty library.
        assert_eq!(t.has_lost(P0), !creature);
        t.settle();
        assert_eq!(t.has_lost(P0), !creature);
        assert!(card.is_none_or(|c| t.on_battlefield(c)));
    }
}

#[test]
fn two_halves_of_a_legend_can_both_die_as_the_legend_rule_applies() {
    cr!("704.3", "704.5f", "704.5j");
    supported("Saw in Half");
    // Isamaru's halves are 1/1, and the legend rule leaves one. Under Engineered Plague naming
    // Dog both are 0/0 as well, and none is left.
    for (plague, left) in [(false, 1), (true, 0)] {
        let mut t = game();
        let dog = t.battlefield(P1, "Isamaru, Hound of Konda");
        if plague {
            crate::r_s24_common::choose_creature_type(&mut t, P0, "Dog");
            t.enter(P0, "Engineered Plague");
            t.settle();
            assert_eq!(t.pt(dog), (1, 1));
        }
        cast_new(&mut t, P0, "Saw in Half", &[obj(dog)]);
        t.resolve_all();
        let created =
            t.g.turn_events
                .iter()
                .filter(|e| matches!(e, Event::TokenCreated { .. }))
                .count();
        assert_eq!(created, 2);
        assert_eq!(creatures(&t, P1).len(), left);
        // The game goes on.
        t.advance_to(P1, Step::Upkeep);
    }
}

#[test]
fn hundreds_of_mana_are_doubled() {
    cr!("106.4", "701.10f");
    supported("Doubling Cube");
    let mut t = game();
    let cube = t.battlefield(P0, "Doubling Cube");
    t.g.players[0].mana_pool.add_type(ManaType::C, 403);
    activate_containing(&mut t, P0, cube, "Double").unwrap();
    assert_eq!(t.g.player(P0).mana_pool.total(), 800);
}

#[test]
fn your_own_cataclysm_makes_you_sacrifice_despite_sigarda() {
    cr!("101.2", "701.21a");
    supported("Sigarda, Host of Herons");
    supported("Cataclysm");
    for (caster, mine_left) in [(P0, 1), (P1, 3)] {
        let mut t = game();
        let sigarda = t.battlefield(P0, "Sigarda, Host of Herons");
        t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P0, "Hill Giant");
        t.battlefield(P1, "Grizzly Bears");
        t.battlefield(P1, "Hill Giant");
        t.answer_choose(P0, &[obj(sigarda)]);
        t.set_step(caster, Step::PrecombatMain);
        cast_new(&mut t, caster, "Cataclysm", &[]);
        t.resolve_all();
        assert_eq!(creatures(&t, P0).len(), mine_left);
        assert_eq!(creatures(&t, P1).len(), 1);
    }
}

#[test]
fn death_kiss_doubles_the_attackers_power() {
    cr!("701.10b", "508.3a");
    supported("Death Kiss");
    let mut t = game_of(3);
    let beholder = t.battlefield(P0, "Death Kiss");
    let giant = t.battlefield(P1, "Hill Giant");
    let other = t.battlefield(P1, "Grizzly Bears");
    ready(&mut t, giant);
    ready(&mut t, other);
    t.set_step(P1, Step::PrecombatMain);
    attack_with(&mut t, &[(giant, pl(P2)), (other, pl(P0))]);
    t.resolve_all();
    assert_eq!(t.pt(giant), (6, 3));
    assert_eq!((t.pt(other), t.pt(beholder)), ((2, 2), (5, 5)));
}

#[test]
fn doorkeeper_thrull_doesnt_stop_leaving_the_graveyard() {
    cr!("603.2", "603.10a");
    interp!("ability-triggered-cause-is-the-event");
    supported("Doorkeeper Thrull");
    let mut t = game();
    t.battlefield(P1, "Doorkeeper Thrull");
    t.battlefield(P0, "Tormod, the Desecrator");
    let visionary = t.graveyard(P0, "Elvish Visionary");
    let hand = t.hand_size(P0);
    cast_new(&mut t, P0, "Reanimate", &[obj(visionary)]);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 1, "a card left the graveyard");
    assert_eq!(
        t.hand_size(P0),
        hand,
        "the Visionary's own ability doesn't trigger"
    );
}

#[test]
fn riptide_gearhulk_tucks_a_permanent_of_each_opponent() {
    cr!("601.2c");
    supported("Riptide Gearhulk");
    let mut t = game_of(3);
    let first = t.battlefield(P1, "Hill Giant");
    let second = t.battlefield(P2, "Mind Stone");
    t.answer_targets(P0, &[obj(first)]);
    t.answer_targets(P0, &[obj(second)]);
    t.enter(P0, "Riptide Gearhulk");
    t.resolve_all();
    for (p, id) in [(P1, first), (P2, second)] {
        // The top card is the last of the library.
        let library = &t.g.player(p).library;
        assert_eq!(library.last(), t.g.library_top(p).as_ref());
        assert_eq!(library[library.len() - 3], t.g.current(id));
    }
}

#[test]
fn amulet_of_safekeeping_taxes_every_storm_copy() {
    cr!("702.40a", "603.2", "707.10");
    supported("Amulet of Safekeeping");
    let mut t = game();
    t.battlefield(P1, "Amulet of Safekeeping");
    cast_new(&mut t, P0, "Ornithopter", &[]);
    t.resolve_all();
    cast_new(&mut t, P0, "Ornithopter", &[]);
    t.resolve_all();
    // Grapeshot with two copies, two mana left for the tax on two of the three.
    let shot = t.hand(P0, "Grapeshot");
    t.g.players[0].mana_pool.add_type(ManaType::R, 2 + 2);
    // Pay for the first Amulet trigger, no new targets, pay for one copy, not for the other.
    for yes in [true, false, false, true, false] {
        t.answer_yes(P0, yes);
    }
    t.cast(P0, shot).targets(&[pl(P1)]).go();
    t.settle();
    assert_eq!(
        t.stack_len(),
        3,
        "Grapeshot, its storm ability and the Amulet's"
    );
    t.resolve();
    t.resolve();
    // Both copies, each with an Amulet trigger of its own.
    assert_eq!((spell_copies(&t).len(), t.stack_len()), (2, 5));
    t.resolve();
    t.resolve();
    // The copy that wasn't paid for is countered, not Grapeshot.
    assert_eq!((spell_copies(&t).len(), t.stack_len()), (1, 2));
    t.resolve_all();
    assert!(spell_copies(&t).is_empty());
    assert_eq!(t.life(P1), 18);
}

#[test]
fn reverent_silence_for_six_life() {
    cr!("118.9");
    supported("Reverent Silence");
    // "If you control a Forest, rather than pay this spell's mana cost, you may have each other
    // player gain 6 life." Neither land pays {3}{G}.
    let mut t = game_of(3);
    let card = t.hand(P0, "Reverent Silence");
    let enchantment = t.battlefield(P1, "Glorious Anthem");
    let casts = |land: &str, t: &mut TestGame| {
        t.lands(P0, land, 1);
        t.g.turn.priority = Some(P0);
        t.g.recompute();
        t.g.legal_actions(P0)
            .into_iter()
            .filter(|a| matches!(a, Action::Cast { card: c, .. } if *c == card))
            .collect::<Vec<_>>()
    };
    assert_eq!(casts("Plains", &mut t).len(), 0);
    let mut casts = casts("Forest", &mut t);
    assert_eq!(casts.len(), 1);
    t.g.take_action(P0, casts.remove(0));
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 26, 26));
    assert!(!t.on_battlefield(enchantment));
}

#[test]
fn vivid_counts_only_your_colors() {
    cr!("601.2f", "109.5");
    supported("Wildvine Pummeler");
    // {6}{G}, less 1 for green and 1 for red.
    let mut t = game();
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Serra Angel");
    t.battlefield(P1, "Scathe Zombies");
    t.lands(P0, "Forest", 4);
    let card = t.hand(P0, "Wildvine Pummeler");
    assert!(!can_cast(&mut t, P0, card, CastMethod::Normal));
    t.lands(P0, "Forest", 1);
    assert!(can_cast(&mut t, P0, card, CastMethod::Normal));
}

#[test]
fn kozilek_manifests_the_one_card_a_player_has() {
    cr!("101.3", "701.40a", "608.2c");
    supported("Kozilek, the Broken Reality");
    let mut t = game();
    t.hand(P1, "Shock");
    let library = t.library_size(P0);
    t.answer_targets(P0, &[pl(P1)]);
    let card = t.hand(P0, "Kozilek, the Broken Reality");
    t.g.players[0].mana_pool.add_type(ManaType::C, 9);
    t.cast(P0, card).targets(&[pl(P1)]).go();
    t.resolve_all();
    assert_eq!(creatures(&t, P1).len(), 1);
    assert_eq!((t.hand_size(P1), library - t.library_size(P0)), (0, 1));
}

#[test]
fn the_monarch_of_an_archivists_controller_draws() {
    cr!("726.2", "603.2");
    supported("Archivist of Gondor");
    let mut t = game();
    t.battlefield(P0, "Archivist of Gondor");
    mtg_engine::designations::become_monarch(&mut t.g, P1);
    // P1's end step: the monarch's own ability and the Archivist's.
    t.advance_to(P1, Step::End);
    let theirs = t.hand_size(P1);
    t.settle();
    t.resolve_all();
    assert_eq!(t.hand_size(P1), theirs + 2);
    // "When your commander deals combat damage to a player, if there is no monarch, you
    // become the monarch."
    for (commander, before, after) in [
        (true, None, Some(P0)),
        (true, Some(P1), Some(P1)),
        (false, None, None),
    ] {
        let mut t = crate::r_p114_common::commander_game_n(3);
        t.battlefield(P0, "Archivist of Gondor");
        let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
        if commander {
            crate::r_p114_common::make_commander(&mut t, isamaru);
        }
        if let Some(p) = before {
            mtg_engine::designations::become_monarch(&mut t.g, p);
        }
        t.attack(&[(isamaru, pl(P2))], &[]);
        t.resolve_all();
        assert_eq!(t.life(P2), 38);
        assert_eq!(t.g.monarch, after, "commander: {commander}");
    }
}

#[test]
fn treasures_are_equipment_under_gemcutter_buccaneer() {
    cr!("702.6a", "702.6c", "613.1d");
    supported("Gemcutter Buccaneer");
    let mut t = game();
    let pirate = t.enter(P0, "Gemcutter Buccaneer");
    t.resolve_all();
    let treasure = with_subtype(&t, P0, "Treasure");
    assert_eq!(treasure.len(), 1);
    assert!(tapped(&t, treasure[0]));
    let bear = t.battlefield(P0, "Grizzly Bears");
    // Equip Pirate {1} reaches only the Pirate, equip {3} the Bears too.
    t.lands(P0, "Forest", 4);
    let from = t.asked().len();
    t.answer_targets(P0, &[obj(pirate)]);
    t.activate(P0, treasure[0], 1, &[]).unwrap();
    assert_eq!(target_candidates(&t, P0, from).concat(), [obj(pirate)]);
    t.resolve_all();
    assert_eq!(attached_to(&t, treasure[0]), Some(obj(pirate)));
    assert_eq!(t.pt(pirate), (3, 3));
    t.answer_targets(P0, &[obj(bear)]);
    t.activate(P0, treasure[0], 2, &[]).unwrap();
    t.resolve_all();
    assert_eq!((t.pt(bear), t.pt(pirate)), ((4, 2), (1, 3)));
}

#[test]
fn ledger_shredder_counts_each_players_spells_alone() {
    cr!("603.2");
    supported("Ledger Shredder");
    let mut t = game();
    t.battlefield(P0, "Ledger Shredder");
    cast_new(&mut t, P0, "Ornithopter", &[]);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    cast_new(&mut t, P1, "Shock", &[pl(P0)]);
    t.settle();
    assert_eq!(t.stack_len(), 1, "the turn's second spell, but P1's first");
    t.resolve_all();
    cast_new(&mut t, P1, "Shock", &[pl(P0)]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    cast_new(&mut t, P0, "Ornithopter", &[]);
    t.settle();
    assert_eq!(t.stack_len(), 2, "the turn's fourth spell, but P0's second");
}

#[test]
fn laelia_triggers_for_each_card_cascade_exiles() {
    cr!("702.85a", "603.2c");
    supported("Laelia, the Blade Reforged");
    ruling!(
        "Laelia, the Blade Reforged",
        "that player exiles those cards one at a time"
    );
    let mut t = game();
    let laelia = t.battlefield(P0, "Laelia, the Blade Reforged");
    on_top(&mut t, P0, &["Forest", "Forest", "Shock"]);
    cast_new(&mut t, P0, "Bloodbraid Elf", &[]);
    t.resolve_all();
    assert_eq!(t.counters(laelia, "+1/+1"), 3);
}

#[test]
fn the_scarlet_witch_reduces_an_x_spell_big_enough() {
    cr!("601.2f", "202.3e");
    supported("The Scarlet Witch");
    // Power 2. Blaze ({X}{R}) with X = 3 has mana value 4 and costs {1}{R}; with X = 2 it has
    // mana value 3 and costs {2}{R}.
    let mut t = game();
    t.battlefield(P0, "The Scarlet Witch");
    t.lands(P0, "Mountain", 2);
    let card = t.hand(P0, "Blaze");
    let cast = t.cast(P0, card).x(2).targets(&[pl(P1)]).try_go();
    assert!(cast.is_err());
    let mut t = game();
    t.battlefield(P0, "The Scarlet Witch");
    t.lands(P0, "Mountain", 2);
    let card = t.hand(P0, "Blaze");
    t.cast(P0, card).x(3).targets(&[pl(P1)]).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
}

#[test]
fn super_soldier_serum_triggers_for_a_block_too() {
    cr!("508.3a", "509.3a", "701.3a");
    supported("Super-Soldier Serum");
    for attacks in [true, false] {
        let mut t = game();
        let bear = t.battlefield(P0, "Grizzly Bears");
        crate::r_s06_common::attach_new(&mut t, P0, "Super-Soldier Serum", obj(bear));
        let sword = t.battlefield(P0, "Vulshok Morningstar");
        t.answer_targets(P0, &[obj(sword)]);
        if attacks {
            attack_with(&mut t, &[(bear, pl(P1))]);
        } else {
            let giant = t.battlefield(P1, "Hill Giant");
            ready(&mut t, giant);
            t.set_step(P1, Step::PrecombatMain);
            t.attack(&[(giant, pl(P0))], &[(bear, giant)]);
        }
        t.resolve_all();
        assert_eq!(
            attached_to(&t, sword),
            Some(obj(bear)),
            "attacks: {attacks}"
        );
    }
}

#[test]
fn dargo_ignores_sacrificed_lands() {
    cr!("601.2f", "608.2i");
    supported("Dargo, the Shipwrecker");
    // {6}{R}: a land sacrificed this turn saves nothing, an artifact saves {2}.
    for (name, lands) in [("Forest", 7), ("Mind Stone", 5)] {
        for spare in [0, 1] {
            let mut t = game();
            let fodder = t.battlefield(P0, name);
            t.g.sacrifice(fodder, P0);
            t.settle();
            t.lands(P0, "Mountain", lands - 1 + spare);
            let card = t.hand(P0, "Dargo, the Shipwrecker");
            assert_eq!(
                can_cast(&mut t, P0, card, CastMethod::Normal),
                spare == 1,
                "{name}"
            );
        }
    }
}

#[test]
fn a_kindred_enchantment_shares_only_a_permanent_type() {
    cr!("110.4", "308.1", "701.12b");
    supported("Role Reversal");
    // Bitterblossom (Kindred Enchantment) shares a permanent type with an enchantment, not
    // with a Kindred Artifact: kindred isn't a permanent type.
    let mut t = game();
    let blossom = t.battlefield(P0, "Bitterblossom");
    let anthem = t.battlefield(P1, "Glorious Anthem");
    t.answer_targets(P0, &[obj(blossom), obj(anthem)]);
    cast_new(&mut t, P0, "Role Reversal", &[]);
    t.resolve_all();
    assert_eq!(t.obj_now(blossom).controller, P1);
    assert_eq!(t.obj_now(anthem).controller, P0);
    let mut t = game();
    let blossom = t.battlefield(P0, "Bitterblossom");
    let axe = t.battlefield(P1, "Obsidian Battle-Axe");
    t.answer_targets(P0, &[obj(blossom), obj(axe)]);
    cast_new(&mut t, P0, "Role Reversal", &[]);
    t.resolve_all();
    assert_eq!(t.obj_now(blossom).controller, P0);
    assert_eq!(t.obj_now(axe).controller, P1);
}

#[test]
fn creatures_that_lost_ascend_dont_give_the_blessing() {
    cr!("702.131b", "613.1f");
    supported("Overwhelming Splendor");
    supported("Snubhorn Sentry");
    for splendor in [true, false] {
        let mut t = game();
        if splendor {
            crate::r_s06_common::attach_new(&mut t, P1, "Overwhelming Splendor", pl(P0));
        }
        t.battlefield(P0, "Snubhorn Sentry");
        t.lands(P0, "Plains", 10);
        t.settle();
        assert_eq!(t.g.player(P0).has_citys_blessing, !splendor);
    }
}

#[test]
fn academic_dispute_learns_also_without_giving_reach() {
    cr!("608.2c", "701.48a");
    supported("Academic Dispute");
    let mut t = game();
    let bear = t.battlefield(P1, "Grizzly Bears");
    let forest = t.hand(P0, "Forest");
    t.library_top(P0, "Shock");
    // No reach; learn by discarding the Forest and drawing.
    t.answer_yes(P0, false);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.answer_choose(P0, &[obj(forest)]);
    cast_new(&mut t, P0, "Academic Dispute", &[obj(bear)]);
    t.resolve_all();
    assert!(!has_kw(&t, bear, KeywordKind::Reach));
    assert!(t.in_graveyard(P0, "Forest"));
    assert!(t.in_hand(P0, "Shock"));
}

#[test]
fn bosium_strip_casts_either_half_of_a_split_card() {
    cr!("709.3", "601.3e", "614.1a");
    supported("Bösium Strip");
    let mut t = game();
    let strip = t.battlefield(P0, "Bösium Strip");
    t.lands(P0, "Volcanic Island", 5);
    let card = t.graveyard(P0, "Fire // Ice");
    activate_containing(&mut t, P0, strip, "Until end of turn").unwrap();
    t.resolve_all();
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    let casts: Vec<_> =
        t.g.legal_actions(P0)
            .into_iter()
            .filter(|a| matches!(a, Action::Cast { card: c, .. } if *c == card))
            .collect();
    assert_eq!(casts.len(), 2, "{casts:?}");
    let island = t.battlefield(P1, "Island");
    t.answer_targets(P0, &[obj(island)]);
    t.g.take_action(P0, casts[1].clone());
    t.resolve_all();
    assert!(tapped(&t, island), "Ice");
    assert_eq!(t.zone(card), Zone::Exile);
}

#[test]
fn sacred_ground_returns_a_land_an_opponent_had_you_sacrifice() {
    cr!("603.2", "701.21a");
    supported("Sacred Ground");
    supported("Smallpox");
    for caster in [P0, P1] {
        let mut t = game();
        t.set_step(caster, Step::PrecombatMain);
        t.battlefield(P0, "Sacred Ground");
        let land = t.battlefield(P0, "Plains");
        // Each player sacrifices a land.
        t.g.players[caster.idx()].mana_pool.add_type(ManaType::B, 2);
        let card = t.hand(caster, "Smallpox");
        t.cast(caster, card).go();
        t.resolve_all();
        assert_eq!(t.on_battlefield(land), caster == P1);
    }
}

#[test]
fn loki_copies_only_his_controllers_next_small_spell() {
    cr!("603.7e", "707.10");
    supported("Loki Laufeyson");
    let mut t = game();
    let loki = t.battlefield(P0, "Loki Laufeyson");
    ready(&mut t, loki);
    t.lands(P0, "Mountain", 1);
    activate_containing(&mut t, P0, loki, "When you next cast").unwrap();
    t.resolve_all();
    cast_new(&mut t, P1, "Shock", &[pl(P0)]);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    // Lava Axe has mana value 5; Loki's power is 2.
    cast_new(&mut t, P0, "Lava Axe", &[pl(P1)]);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    cast_new(&mut t, P0, "Shock", &[pl(P1)]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (18, 20 - 5 - 4));
    // "When you next cast": the one after it isn't copied.
    cast_new(&mut t, P0, "Shock", &[pl(P1)]);
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn the_mindskinner_prevents_only_your_sources_damage() {
    cr!("615.1a", "109.5");
    supported("The Mindskinner");
    let mut t = game_of(3);
    t.battlefield(P0, "The Mindskinner");
    let library = [P1, P2].map(|p| t.library_size(p));
    cast_new(&mut t, P1, "Shock", &[pl(P2)]);
    t.resolve_all();
    assert_eq!(t.life(P2), 18);
    assert_eq!([P1, P2].map(|p| t.library_size(p)), library);
    cast_new(&mut t, P0, "Shock", &[pl(P2)]);
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P2)), (20, 18));
    assert_eq!([P1, P2].map(|p| t.library_size(p)), library.map(|n| n - 2));
}

#[test]
fn a_player_may_leave_the_emberwilde_djinn_where_it_is() {
    cr!("608.2d", "118.12");
    supported("Emberwilde Djinn");
    // "At the beginning of each player's upkeep, that player may pay {R}{R} or 2 life. If the
    // player does, they gain control of this creature."
    for (pays, controller, life) in [(true, P1, 18), (false, P0, 20)] {
        let mut t = game();
        let djinn = t.battlefield(P0, "Emberwilde Djinn");
        t.advance_to(P1, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P1, pays);
        t.resolve_all();
        assert_eq!(
            (t.obj_now(djinn).controller, t.life(P1)),
            (controller, life)
        );
    }
}

#[test]
fn an_emperor_of_bones_returns_only_what_it_exiled_itself() {
    cr!("607.2a", "607.1");
    supported("Emperor of Bones");
    supported("Agatha's Soul Cauldron");
    let mut t = game();
    let emperor = t.battlefield(P0, "Emperor of Bones");
    let cauldron = t.battlefield(P0, "Agatha's Soul Cauldron");
    let bears = t.graveyard(P1, "Grizzly Bears");
    // The Emperor exiles the Bears at the beginning of combat, then the Cauldron the Giant.
    t.answer_targets(P0, &[obj(bears)]);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Exile);
    t.advance_to(P0, Step::PostcombatMain);
    let giant = t.graveyard(P1, "Hill Giant");
    t.answer_targets(P0, &[obj(giant)]);
    t.answer_targets(P0, &[obj(emperor)]);
    activate_containing(&mut t, P0, cauldron, "Exile target card").unwrap();
    t.resolve_all();
    assert_eq!(t.counters(emperor, "+1/+1"), 1);
    assert_eq!(t.zone(giant), Zone::Exile);
    assert!(t.on_battlefield(bears));
    assert_eq!(t.obj_now(bears).controller, P0);
}

#[test]
fn armored_skyhunter_taking_nothing_puts_all_six_on_the_bottom() {
    cr!("608.2c");
    supported("Armored Skyhunter");
    let mut t = game();
    let six = [
        "Holy Strength",
        "Forest",
        "Forest",
        "Shock",
        "Shock",
        "Vulshok Morningstar",
    ];
    let cards = on_top(&mut t, P0, &six);
    let next = {
        let library = &t.g.player(P0).library;
        library.len()
    };
    let cat = t.battlefield(P0, "Armored Skyhunter");
    t.answer_choose(P0, &[]);
    t.answer_yes(P0, false);
    attack_with(&mut t, &[(cat, pl(P1))]);
    t.resolve_all();
    assert!(cards.iter().all(|c| t.zone(*c) == Zone::Library(P0)));
    assert_eq!(t.library_size(P0), next);
    t.g.draw_cards(P0, 1);
    let drawn = *t.g.player(P0).hand.last().unwrap();
    assert!(!cards.iter().any(|c| t.g.current(*c) == drawn));
}

#[test]
fn a_badgermole_cub_adds_mana_for_loots_exhaust_ability() {
    cr!("605.1b", "106.12", "702.177a");
    supported("Loot, the Pathfinder");
    supported("Badgermole Cub");
    let mut t = game();
    let loot = t.battlefield(P0, "Loot, the Pathfinder");
    t.battlefield(P0, "Badgermole Cub");
    t.g.players[0].mana_pool.add_type(ManaType::G, 1);
    crate::r_p022_common::choose_color(&mut t, P0, Color::Red);
    activate_containing(&mut t, P0, loot, "Add three mana").unwrap();
    t.settle();
    assert_eq!(t.g.player(P0).mana_pool.total(), 4);
    // Only once: untapped, and with {G} for the cost, Loot can't do so again.
    t.g.untap(loot);
    assert!(activate_containing(&mut t, P0, loot, "Add three mana").is_err());
}

#[test]
fn an_etched_slith_can_take_an_opponents_energy() {
    cr!("107.14", "115.1d", "603.12");
    supported("Etched Slith");
    let mut t = game();
    let slith = t.battlefield(P0, "Etched Slith");
    t.enter(P1, "Amped Raptor");
    t.resolve_all();
    let had = player_counters(&t, P1, "energy");
    assert_eq!(had, 2);
    t.answer_targets(P0, &[pl(P1)]);
    t.answer_yes(P0, true);
    t.attack(&[(slith, pl(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.counters(slith, "+1/+1"), 1);
    assert_eq!(player_counters(&t, P1, "energy"), 1);
}

#[test]
fn the_kami_of_jealous_thirst_is_free_after_three_draws() {
    cr!("602.2b", "601.2f", "602.5");
    supported("Kami of Jealous Thirst");
    let mut t = game();
    let kami = t.battlefield(P0, "Kami of Jealous Thirst");
    t.g.draw_cards(P0, 2);
    assert!(!can_activate(&mut t, P0, kami));
    t.g.draw_cards(P0, 1);
    assert!(can_activate(&mut t, P0, kami));
    activate_containing(&mut t, P0, kami, "Each opponent loses").unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (22, 18));
    assert!(!can_activate(&mut t, P0, kami));
}

#[test]
fn cease_exiles_from_one_graveyard() {
    cr!("601.2c");
    supported("Cease // Desist");
    let mut t = game();
    let one = t.graveyard(P1, "Shock");
    let two = t.graveyard(P1, "Forest");
    let mine = t.graveyard(P0, "Forest");
    let card = t.hand(P0, "Cease // Desist");
    t.lands(P0, "Swamp", 2);
    let hand = t.hand_size(P0);
    t.answer_targets(P0, &[obj(one), obj(two)]);
    t.answer_targets(P0, &[pl(P0)]);
    t.cast(P0, card).method(CastMethod::Half(0)).go();
    t.resolve_all();
    assert_eq!((t.zone(one), t.zone(two)), (Zone::Exile, Zone::Exile));
    assert_eq!(t.zone(mine), Zone::Graveyard(P0));
    assert_eq!((t.life(P0), t.hand_size(P0)), (22, hand));
    // Not a card from each of two graveyards.
    let mut t = game();
    let theirs = t.graveyard(P1, "Shock");
    let mine = t.graveyard(P0, "Forest");
    let card = t.hand(P0, "Cease // Desist");
    t.lands(P0, "Swamp", 2);
    t.answer_targets(P0, &[obj(theirs), obj(mine)]);
    t.answer_targets(P0, &[pl(P0)]);
    t.cast(P0, card).method(CastMethod::Half(0)).go();
    t.resolve_all();
    let exiled = [theirs, mine].map(|c| t.zone(c) == Zone::Exile);
    assert_ne!(exiled, [true, true]);
}

#[test]
fn settle_the_wreckages_lands_enter_tapped() {
    cr!("110.5b", "701.23a");
    supported("Settle the Wreckage");
    let mut t = game();
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Grizzly Bears");
    let lands = on_top(&mut t, P0, &["Forest", "Island", "Swamp"]);
    attack_with(&mut t, &[(a, pl(P1)), (b, pl(P1))]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(lands[0]), obj(lands[1])]);
    cast_new(&mut t, P1, "Settle the Wreckage", &[pl(P0)]);
    t.resolve_all();
    assert_eq!((t.zone(a), t.zone(b)), (Zone::Exile, Zone::Exile));
    for land in &lands[..2] {
        assert!(t.on_battlefield(*land) && tapped(&t, *land));
    }
}

#[test]
fn a_delayed_triggered_ability_can_be_countered() {
    cr!("603.7", "113.3c", "701.6a");
    supported("Consign to Memory");
    supported("Chance for Glory");
    let mut t = game();
    cast_new(&mut t, P0, "Chance for Glory", &[]);
    t.resolve_all();
    // The extra turn's end step.
    t.advance_to(P0, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    let ability = *t.g.stack.last().unwrap();
    cast_new(&mut t, P0, "Consign to Memory", &[obj(ability)]);
    t.resolve_all();
    assert!(!t.has_lost(P0));
}

#[test]
fn players_get_priority_in_a_declare_attackers_step_without_attackers() {
    cr!("508.2", "508.8");
    let mut t = game();
    t.battlefield(P0, "Grizzly Bears");
    let seen = crate::r_p081_common::priority_steps(&mut t, P1);
    t.advance_to(P0, Step::PostcombatMain);
    let seen = seen.lock().unwrap().clone();
    assert!(seen.contains(&Step::DeclareAttackers), "{seen:?}");
    assert!(!seen.contains(&Step::DeclareBlockers), "{seen:?}");
    assert!(!seen.contains(&Step::CombatDamage), "{seen:?}");
}

#[test]
fn you_order_the_cards_portent_shows_you_of_an_opponent() {
    cr!("608.2c", "608.2d");
    supported("Portent");
    let mut t = game();
    let top = on_top(&mut t, P1, &["Forest", "Shock", "Hill Giant"]);
    let from = t.asked().len();
    t.answer_yes(P0, false);
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![2, 0, 1]));
    cast_new(&mut t, P0, "Portent", &[pl(P1)]);
    t.resolve_all();
    assert!(asked_since(&t, from).iter().all(|(p, _)| *p == P0));
    assert!(asked_since(&t, from)
        .iter()
        .any(|(_, d)| matches!(d, Decision::Order { .. })));
    // P1's library, from the top: the Giant, the Forest, Shock.
    let now: Vec<ObjectId> =
        t.g.player(P1)
            .library
            .iter()
            .rev()
            .take(3)
            .copied()
            .collect();
    assert_eq!(now, [2, 0, 1].map(|i: usize| t.g.current(top[i])));
}

#[test]
fn every_creature_able_to_block_shinen_must() {
    cr!("509.1c");
    supported("Shinen of Life's Roar");
    let mut t = game();
    let shinen = t.battlefield(P0, "Shinen of Life's Roar");
    let blockers: Vec<_> = (0..3).map(|_| t.battlefield(P1, "Grizzly Bears")).collect();
    let tapped_one = t.battlefield(P1, "Hill Giant");
    t.g.objects[tapped_one.0 as usize].tapped = true;
    attack_with(&mut t, &[(shinen, pl(P1))]);
    let all: Vec<_> = blockers.iter().map(|b| (*b, shinen)).collect();
    for n in 0..=3 {
        assert_eq!(legal_blocks(&mut t, P1, &all[..n]), n == 3, "{n} blockers");
    }
    t.advance_to(P0, Step::DeclareBlockers);
    let mut blocking = t.g.combat.as_ref().unwrap().blockers_of(shinen);
    blocking.sort();
    assert_eq!(blocking, blockers);
}

#[test]
fn a_nine_lives_familiar_cast_has_eight_counters() {
    cr!("614.1c");
    supported("Nine-Lives Familiar");
    let mut t = game();
    let cat = cast_new(&mut t, P0, "Nine-Lives Familiar", &[]);
    t.resolve_all();
    assert_eq!(t.counters(cat, "revival"), 8);
    let cat = t.enter(P0, "Nine-Lives Familiar");
    assert_eq!(t.counters(cat, "revival"), 0);
}

#[test]
fn invoke_calamity_casts_two_spells_at_most() {
    cr!("608.2g", "118.9");
    supported("Invoke Calamity");
    let mut t = game();
    for _ in 0..3 {
        t.graveyard(P0, "Shock");
    }
    t.answer_yes(P0, true);
    for shock in t.g.players[0].graveyard.clone() {
        t.answer_choose(P0, &[obj(shock)]);
        t.answer_targets(P0, &[pl(P1)]);
    }
    cast_new(&mut t, P0, "Invoke Calamity", &[]);
    t.resolve_all();
    // Two Shocks were cast (and exiled); the third is still in the graveyard.
    assert_eq!(t.life(P1), 16);
    assert!(t.in_graveyard(P0, "Shock"));
    assert_eq!(t.g.exile.len(), 3);
}

#[test]
fn thaumaton_torpedo_is_cheaper_after_a_spacecrafts_attack() {
    cr!("602.2b", "601.2f", "508.1a");
    supported("Thaumaton Torpedo");
    for ship in [true, false] {
        let mut t = game();
        let torpedo = t.battlefield(P0, "Thaumaton Torpedo");
        t.battlefield(P1, "Hill Giant");
        t.lands(P0, "Forest", 3);
        let attacker = if ship {
            let s = t.battlefield(P0, "Uthros Research Craft");
            put_counters(&mut t, s, "charge", 12);
            s
        } else {
            t.battlefield(P0, "Grizzly Bears")
        };
        t.g.recompute();
        assert!(t.obj_now(attacker).is(CardType::Creature));
        attack_with(&mut t, &[(attacker, pl(P1))]);
        assert_eq!(can_activate(&mut t, P0, torpedo), ship);
    }
}
