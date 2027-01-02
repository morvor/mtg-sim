//! Situations Magic Online's patch notes name as fixed (docs/other-engines/index.tsv, source
//! `mtgo`), from June 2022 to early 2025, that older tests came close to without asserting them.

use crate::r_p006_common::triggers_from;
use crate::r_p081_common::{player_counters, tapped, transform};
use crate::r_p114_common::{commander_game_n, make_commander};
use crate::r_p144_common::on_top;
use crate::r_s01_common::{attack_with, creatures, supported, tokens, with_subtype};
use crate::r_s02_common::{create_token, destroy};
use crate::r_s06_common::attached_to;
use crate::r_s24_common::choose_creature_type;
use crate::r_s25_common::cast_new;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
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

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The names of the objects offered by each choice of objects asked so far.
fn offered(t: &TestGame) -> Vec<Vec<String>> {
    t.asked()
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(
                candidates
                    .iter()
                    .filter_map(|e| e.object())
                    .map(|o| t.obj(o).chars.name.to_string())
                    .collect(),
            ),
            _ => None,
        })
        .collect()
}

/// How many activated abilities the permanent has.
fn activated(t: &mut TestGame, id: ObjectId) -> usize {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .count()
}

#[test]
fn urzas_exiled_card_is_free_but_can_be_kicked() {
    cr!("118.9", "118.9d", "702.33a");
    supported("Urza, Lord High Artificer");
    supported("Burst Lightning");
    for kicked in [false, true] {
        let mut t = game();
        t.g.players[0].library.clear();
        t.library_top(P0, "Burst Lightning");
        let urza = t.battlefield(P0, "Urza, Lord High Artificer");
        t.lands(P0, "Wastes", 5);
        t.activate(P0, urza, 1, &[]).unwrap();
        t.resolve_all();
        let card = t.g.find_in_zone(Zone::Exile, "Burst Lightning")[0];
        // Kicker {4}.
        t.lands(P0, "Wastes", if kicked { 4 } else { 0 });
        t.cast(P0, card)
            .method(CastMethod::Free)
            .kicked(kicked)
            .target(P1)
            .go();
        assert_eq!(
            crate::r_s01_common::tapped_lands(&t, P0),
            if kicked { 9 } else { 5 }
        );
        t.resolve_all();
        assert_eq!(t.life(P1), if kicked { 16 } else { 18 });
    }
}

#[test]
fn all_three_escalate_modes_happen() {
    cr!("702.120a", "700.2d", "608.2c");
    supported("Collective Effort");
    supported("Collective Brutality");
    let mut t = game();
    t.lands(P0, "Plains", 3);
    let [a, b] = ["Grizzly Bears", "Llanowar Elves"].map(|c| t.battlefield(P0, c));
    let wurm = t.battlefield(P1, "Craw Wurm");
    let anthem = t.battlefield(P1, "Glorious Anthem");
    let spell = t.hand(P0, "Collective Effort");
    t.cast(P0, spell)
        .modes(&[0, 1, 2])
        .target(wurm)
        .target(anthem)
        .target(P0)
        .go();
    assert!(tapped(&t, a) && tapped(&t, b));
    t.resolve_all();
    assert!(!t.on_battlefield(wurm) && !t.on_battlefield(anthem));
    assert_eq!([a, b].map(|c| t.counters(c, "+1/+1")), [1, 1]);

    let mut t = game();
    t.lands(P0, "Swamp", 2);
    let bear = t.battlefield(P1, "Grizzly Bears");
    let shock = t.hand(P1, "Shock");
    t.hand(P0, "Forest");
    t.hand(P0, "Island");
    let spell = t.hand(P0, "Collective Brutality");
    t.cast(P0, spell)
        .modes(&[0, 1, 2])
        .target(P1)
        .target(bear)
        .target(P1)
        .go();
    assert_eq!(t.hand_size(P0), 0);
    t.resolve_all();
    assert_eq!(t.zone(shock), Zone::Graveyard(P1));
    assert!(!t.on_battlefield(bear));
    assert_eq!((t.life(P0), t.life(P1)), (22, 18));
}

#[test]
fn demolition_fields_controller_searches_though_the_opponent_doesnt() {
    cr!("608.2c", "608.2d");
    supported("Demolition Field");
    for theirs in [false, true] {
        let mut t = game();
        let field = t.battlefield(P0, "Demolition Field");
        t.lands(P0, "Wastes", 2);
        let target = t.battlefield(P1, "Wasteland");
        let mine = t.library_top(P0, "Forest");
        let other = t.library_top(P1, "Island");
        t.answer_yes(P1, theirs);
        t.answer_choose(P1, &[obj(other)]);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(mine)]);
        t.activate(P0, field, 1, &[obj(target)]).unwrap();
        t.resolve_all();
        assert!(!t.on_battlefield(target));
        assert!(t.on_battlefield(mine));
        assert_eq!(t.on_battlefield(other), theirs);
    }
}

#[test]
fn jeweled_lotus_mana_pays_the_commander_tax() {
    cr!("903.8", "106.6");
    supported("Jeweled Lotus");
    let mut t = commander_game_n(2);
    t.set_step(P0, Step::PrecombatMain);
    let goblins = t.command(P0, "Mons's Goblin Raiders");
    make_commander(&mut t, goblins);
    t.lands(P0, "Mountain", 1);
    t.cast(P0, goblins).go();
    t.resolve_all();
    t.answer_yes(P0, true);
    destroy(&mut t, goblins);
    t.settle();
    let goblins = t.g.current(goblins);
    assert_eq!(t.zone(goblins), Zone::Command);
    // {R} and a tax of {2}: the Lotus's three mana are enough.
    assert!(t.cast(P0, goblins).try_go().is_err());
    let lotus = t.battlefield(P0, "Jeweled Lotus");
    t.answer(P0, DecisionKind::Option, Answer::Index(3));
    t.activate(P0, lotus, 0, &[]).unwrap();
    t.cast(P0, goblins).go();
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.resolve_all();
    assert!(t.on_battlefield(goblins));
}

#[test]
fn legions_to_ashes_takes_every_token_of_that_name() {
    cr!("201.2a", "111.4");
    supported("Legions to Ashes");
    let mut t = game();
    // Two white Soldiers and a colorless artifact one, named by no effect.
    t.battlefield(P1, "Third Path Iconoclast");
    cast_new(&mut t, P1, "Raise the Alarm", &[]);
    t.resolve_all();
    let soldiers = t.named_on_battlefield("Soldier Token");
    assert_eq!(soldiers.len(), 3);
    let elf = create_token(&mut t, P1, "Elf");
    cast_new(&mut t, P0, "Raise the Alarm", &[]);
    t.resolve_all();
    let mine = tokens(&t, P0);
    assert_eq!(mine.len(), 2);
    cast_new(&mut t, P0, "Legions to Ashes", &[obj(soldiers[0])]);
    t.resolve_all();
    assert!(soldiers.iter().all(|s| !t.on_battlefield(*s)));
    assert!(t.on_battlefield(elf));
    assert!(mine.iter().all(|s| t.on_battlefield(*s)));
}

#[test]
fn pithing_needle_leaves_grinning_ignuss_mana_ability() {
    cr!("605.1a", "602.5");
    ruling!(
        "Pithing Needle",
        "If you name a card that has both a mana ability and another activated ability, the mana ability can be activated but the other ability can't be activated."
    );
    supported("Pithing Needle");
    supported("Grinning Ignus");
    supported("Blinkmoth Nexus");
    let mut t = game();
    let ignus = t.battlefield(P0, "Grinning Ignus");
    t.answer(
        P1,
        DecisionKind::Name,
        Answer::Text("Grinning Ignus".into()),
    );
    let needle = t.enter(P1, "Pithing Needle");
    assert!(t.on_battlefield(needle));
    t.lands(P0, "Mountain", 1);
    t.activate(P0, ignus, 0, &[]).unwrap();
    assert_eq!(t.zone(ignus), Zone::Hand(P0));
    assert_eq!(t.g.player(P0).mana_pool.total(), 3);
    // "{T}: Add {C}." and "{1}: This land becomes a 1/1 Blinkmoth artifact creature ..."
    let mut t = game();
    let nexus = t.battlefield(P0, "Blinkmoth Nexus");
    t.lands(P0, "Mountain", 1);
    let name = Answer::Text("Blinkmoth Nexus".into());
    t.answer(P1, DecisionKind::Name, name);
    t.enter(P1, "Pithing Needle");
    assert!(t.activate(P0, nexus, 1, &[]).is_err());
    t.activate(P0, nexus, 0, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
}

#[test]
fn the_mimeoplasm_lives_as_a_copy_with_toughness_0() {
    cr!("614.12", "614.1c", "704.5f");
    supported("The Mimeoplasm");
    let mut t = game();
    // Walking Ballista is 0/0 and enters with X counters, here none.
    let ballista = t.graveyard(P1, "Walking Ballista");
    let giant = t.graveyard(P1, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(ballista), obj(giant)]);
    t.answer_choose(P0, &[obj(ballista)]);
    let copy = t.enter(P0, "The Mimeoplasm");
    t.resolve_all();
    assert_eq!(t.obj_now(copy).chars.name, "Walking Ballista");
    assert!(t.on_battlefield(copy));
    assert_eq!(t.pt(copy), (3, 3));
}

#[test]
fn doomsday_offers_no_cards_of_an_opponents_graveyard() {
    cr!("701.23a", "109.5");
    supported("Doomsday");
    let mut t = game();
    t.graveyard(P1, "Craw Wurm");
    t.graveyard(P0, "Hill Giant");
    cast_new(&mut t, P0, "Doomsday", &[]);
    t.resolve_all();
    let offers = offered(&t);
    assert!(offers.iter().flatten().any(|n| n == "Hill Giant"));
    assert!(offers.iter().flatten().all(|n| n != "Craw Wurm"));
    assert!(t.in_graveyard(P1, "Craw Wurm"));
}

#[test]
fn invasion_of_alara_puts_no_land_into_the_hand() {
    cr!("608.2c");
    let mut t = game();
    on_top(&mut t, P0, &["Forest", "Grizzly Bears", "Island", "Shock"]);
    t.enter(P0, "Invasion of Alara // Awaken the Maelstrom");
    t.settle();
    t.resolve_all();
    let offers = offered(&t);
    assert!(offers.iter().flatten().any(|n| n == "Grizzly Bears"));
    assert!(offers
        .iter()
        .flatten()
        .all(|n| n != "Forest" && n != "Island"));
    assert!(!t.in_hand(P0, "Forest") && !t.in_hand(P0, "Island"));
    assert_ne!(t.in_hand(P0, "Grizzly Bears"), t.in_hand(P0, "Shock"));
}

#[test]
fn karns_first_ability_leaves_later_draws_alone() {
    cr!("504.1", "610.1");
    supported("Karn, Scion of Urza");
    let mut t = game();
    let karn = t.battlefield(P0, "Karn, Scion of Urza");
    let hand = t.hand_size(P0);
    t.activate(P0, karn, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    let next = t.library_top(P0, "Shock");
    let (library, exiled) = (t.library_size(P0), t.g.exile.len());
    t.advance_to(P0, Step::End);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.hand_size(P0), hand + 2);
    assert_eq!(t.zone(next), Zone::Hand(P0));
    // An ordinary draw: no other card left the library, and none was exiled.
    assert_eq!(t.library_size(P0), library - 1);
    assert_eq!(t.g.exile.len(), exiled);
}

#[test]
fn a_modal_spell_is_cast_with_dream_halls() {
    cr!("118.9", "601.2b", "700.2a");
    supported("Dream Halls");
    supported("Abrade");
    // "Abrade deals 3 damage to target creature." or "Destroy target artifact."
    for mode in [0, 1] {
        let mut t = game();
        t.battlefield(P0, "Dream Halls");
        let bear = t.battlefield(P1, "Grizzly Bears");
        let ring = t.battlefield(P1, "Sol Ring");
        let abrade = t.hand(P0, "Abrade");
        let shock = t.hand(P0, "Shock");
        t.answer_choose(P0, &[obj(shock)]);
        t.cast(P0, abrade)
            .method(CastMethod::Alternative(
                mtg_engine::kw::offered_costs::OFFERED_ALT_COST,
            ))
            .modes(&[mode])
            .target([bear, ring][mode])
            .go();
        assert_eq!(t.zone(shock), Zone::Graveyard(P0));
        t.resolve_all();
        assert_eq!(
            [bear, ring].map(|c| t.on_battlefield(c)),
            [mode == 1, mode == 0]
        );
    }
}

#[test]
fn intuition_finds_split_cards() {
    cr!("701.23d", "709.2", "608.2d");
    supported("Intuition");
    // The opponent chooses, one split card or the other.
    for chosen in [0, 1] {
        let mut t = game();
        let cards = on_top(&mut t, P0, &["Fire // Ice", "Commit // Memory", "Shock"]);
        let found: Vec<Entity> = cards.iter().map(|c| obj(*c)).collect();
        t.answer_choose(P0, &found);
        t.answer_choose(P1, &found[chosen..=chosen]);
        cast_new(&mut t, P0, "Intuition", &[pl(P1)]);
        t.resolve_all();
        for (i, card) in cards.into_iter().enumerate() {
            let to = [Zone::Graveyard(P0), Zone::Hand(P0)][(i == chosen) as usize];
            assert_eq!(t.zone(card), to, "{chosen}: {i}");
        }
    }
}

#[test]
fn a_kicked_myriad_construct_counts_the_opponents_nonbasic_lands() {
    cr!("702.33d", "614.1c");
    supported("Myriad Construct");
    for kicked in [false, true] {
        let mut t = game();
        t.lands(P0, "Wastes", 7);
        t.battlefield(P0, "Wasteland");
        t.battlefield(P1, "Wasteland");
        t.battlefield(P1, "Maze of Ith");
        t.battlefield(P1, "Forest");
        let card = t.hand(P0, "Myriad Construct");
        t.cast(P0, card).kicked(kicked).go();
        t.resolve_all();
        assert_eq!(t.counters(card, "+1/+1"), if kicked { 2 } else { 0 });
    }
}

#[test]
fn zoological_study_is_cast_and_then_the_monster_manual() {
    cr!("716.3", "716.3d", "608.2c");
    supported("Monster Manual // Zoological Study");
    let mut t = game();
    on_top(
        &mut t,
        P0,
        &["Forest", "Hill Giant", "Shock", "Island", "Opt"],
    );
    t.lands(P0, "Forest", 7);
    let card = t.hand(P0, "Monster Manual // Zoological Study");
    t.cast(P0, card).method(CastMethod::Half(1)).go();
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), 4);
    assert!(t.in_hand(P0, "Hill Giant"));
    let card = t.g.current(card);
    assert_eq!(t.zone(card), Zone::Exile);
    t.cast(P0, card).go();
    t.resolve_all();
    assert!(t.on_battlefield(card));
}

#[test]
fn toggos_rock_has_equip_and_toggo_hasnt() {
    cr!("702.6a", "111.3");
    supported("Toggo, Goblin Weaponsmith");
    let mut t = game();
    let toggo = t.battlefield(P0, "Toggo, Goblin Weaponsmith");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let land = t.hand(P0, "Mountain");
    t.play_land(P0, land).unwrap();
    t.resolve_all();
    let rock = with_subtype(&t, P0, "Equipment")[0];
    assert_eq!(activated(&mut t, toggo), 0);
    assert_eq!((activated(&mut t, rock), activated(&mut t, bear)), (1, 0));
    // Equip {1}.
    t.activate(P0, rock, 0, &[obj(bear)]).unwrap();
    assert!(tapped(&t, land));
    t.resolve_all();
    assert_eq!(attached_to(&t, rock), Some(obj(bear)));
    assert_eq!(activated(&mut t, bear), 1);
    // The token's text: "Equipped creature has '{1}, {T}, Sacrifice Rock: This creature deals
    // 2 damage to any target.'"
    assert_eq!(t.named_on_battlefield("Rock"), [rock]);
    t.lands(P0, "Wastes", 1);
    t.activate(P0, bear, 0, &[pl(P1)]).unwrap();
    assert!(tapped(&t, bear) && !t.on_battlefield(rock));
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
}

#[test]
fn songbirds_blessing_asks_about_the_aura() {
    cr!("608.2d", "303.4f");
    supported("Songbirds' Blessing");
    for put in [false, true] {
        let mut t = game();
        let bear = t.battlefield(P0, "Grizzly Bears");
        crate::r_s06_common::attach_new(&mut t, P0, "Songbirds' Blessing", bear);
        let aura = on_top(&mut t, P0, &["Shock", "Holy Strength"])[1];
        attack_with(&mut t, &[(bear, pl(P1))]);
        t.answer_yes(P0, put);
        t.answer_choose(P0, &[obj(bear)]);
        t.resolve_all();
        let to = if put {
            Zone::Battlefield
        } else {
            Zone::Hand(P0)
        };
        assert_eq!(t.zone(aura), to);
        assert_eq!(t.pt(bear), if put { (3, 4) } else { (2, 2) });
    }
}

#[test]
fn kindred_discovery_looks_at_the_chosen_type_and_the_controller() {
    cr!("607.2d", "603.2", "508.3a");
    supported("Kindred Discovery");
    let mut t = game();
    choose_creature_type(&mut t, P0, "Bear");
    let discovery = t.enter(P0, "Kindred Discovery");
    for (player, name, triggers) in [
        (P0, "Hill Giant", 0),
        (P1, "Grizzly Bears", 0),
        (P0, "Grizzly Bears", 1),
    ] {
        t.enter(player, name);
        t.settle();
        assert_eq!(triggers_from(&t, discovery), triggers, "{name}");
    }
    // "Enters or attacks".
    for (name, triggers) in [("Hill Giant", 0), ("Grizzly Bears", 1)] {
        let mut t = game();
        choose_creature_type(&mut t, P0, "Bear");
        let discovery = t.enter(P0, "Kindred Discovery");
        let attacker = t.battlefield(P0, name);
        attack_with(&mut t, &[(attacker, pl(P1))]);
        assert_eq!(triggers_from(&t, discovery), triggers, "{name} attacks");
    }
}

#[test]
fn agathas_soul_cauldron_gives_abilities_of_its_own_creature_cards_only() {
    cr!("607.2a", "607.1");
    supported("Agatha's Soul Cauldron");
    let mut t = game();
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.g.add_counters(obj(bear), "+1/+1", 1, None);
    // Exiled by something else.
    t.exile(P0, "Prodigal Sorcerer");
    let cauldron = t.battlefield(P0, "Agatha's Soul Cauldron");
    for (card, abilities) in [("Sol Ring", 0), ("Llanowar Elves", 1)] {
        let target = t.graveyard(P1, card);
        t.g.untap(cauldron);
        t.activate(P0, cauldron, 0, &[obj(target)]).unwrap();
        if abilities > 0 {
            t.answer_targets(P0, &[obj(bear)]);
        }
        t.resolve_all();
        assert_eq!(t.zone(target), Zone::Exile);
        assert_eq!(activated(&mut t, bear), abilities, "{card}");
    }
}

#[test]
fn virtue_of_strength_triples_mana_made_while_paying() {
    cr!("106.12b", "601.2g", "602.2b");
    supported("Virtue of Strength // Garenbrig Growth");
    // Trained Armodon costs {1}{G}{G}.
    for virtue in [false, true] {
        let mut t = game();
        if virtue {
            t.battlefield(P0, "Virtue of Strength // Garenbrig Growth");
        }
        let forest = t.battlefield(P0, "Forest");
        let card = t.hand(P0, "Trained Armodon");
        assert_eq!(t.cast(P0, card).try_go().is_ok(), virtue);
        assert_eq!(tapped(&t, forest), virtue);
        assert_eq!(t.g.player(P0).mana_pool.total(), 0);
        // The same for an ability: "{3}, {T}: Draw a card."
        let book = t.battlefield(P0, "Arcane Encyclopedia");
        let other = t.battlefield(P0, "Forest");
        assert_eq!(t.activate(P0, book, 0, &[]).is_ok(), virtue);
        assert_eq!(tapped(&t, other), virtue);
        assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    }
}

#[test]
fn a_creature_with_the_conjurers_ability_can_untap_itself() {
    cr!("201.5b", "115.1c", "613.1f");
    // "{T}: Untap target permanent not named Clever Conjurer." It asks for a name and doesn't
    // refer to the object it's on, so on a Bear it still means the Conjurer's name.
    supported("Clever Conjurer");
    supported("Agatha's Soul Cauldron");
    let mut t = game();
    let cauldron = t.battlefield(P0, "Agatha's Soul Cauldron");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let conjurer = t.graveyard(P0, "Clever Conjurer");
    t.activate(P0, cauldron, 0, &[obj(conjurer)]).unwrap();
    t.answer_targets(P0, &[obj(bear)]);
    t.resolve_all();
    assert_eq!(t.counters(bear, "+1/+1"), 1);
    t.activate(P0, bear, 0, &[obj(bear)]).unwrap();
    assert!(tapped(&t, bear));
    t.resolve_all();
    assert!(!tapped(&t, bear));
}

#[test]
fn deeproot_pilgrimage_triggers_once_for_a_convoked_spell() {
    cr!("702.51a", "603.2c", "601.2h");
    ruling!(
        "Deeproot Pilgrimage",
        "If more than one nontoken Merfolk you control becomes tapped at the same time"
    );
    supported("Deeproot Pilgrimage");
    supported("Stoke the Flames");
    let mut t = game();
    let pilgrimage = t.battlefield(P0, "Deeproot Pilgrimage");
    let merfolk = [0; 2].map(|_| t.battlefield(P0, "Merfolk of the Pearl Trident"));
    t.lands(P0, "Mountain", 2);
    let spell = t.hand(P0, "Stoke the Flames");
    t.answer(
        P0,
        DecisionKind::Entities,
        Answer::Entities(merfolk.map(obj).to_vec()),
    );
    t.cast(P0, spell).target(P1).go();
    t.settle();
    assert!(merfolk.iter().all(|c| tapped(&t, *c)));
    assert_eq!(triggers_from(&t, pilgrimage), 1);
}

#[test]
fn a_case_counts_only_this_turns_sources() {
    cr!("720.3a", "608.2i");
    supported("Case of the Burning Masks");
    let mut t = game();
    let case = t.battlefield(P0, "Case of the Burning Masks");
    let other = t.battlefield(P0, "Case of the Burning Masks");
    let [a, b] = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P0, c));
    // Two sources in each of two turns, three different ones in all; then three in one turn.
    for (sources, solved) in [
        (vec![other, a], false),
        (vec![a, b], false),
        (vec![other, a, b], true),
    ] {
        for s in sources {
            t.g.deal_damage(s, pl(P1), 1, false);
        }
        t.settle();
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(mtg_engine::cases::is_solved(&t.g, case), solved);
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
    }
}

#[test]
fn gontis_machinations_sees_life_paid_for_a_shock_land() {
    cr!("119.4", "614.1c", "603.2");
    supported("Gonti's Machinations");
    supported("Blood Crypt");
    for pay in [false, true] {
        let mut t = game();
        t.battlefield(P0, "Gonti's Machinations");
        let crypt = t.hand(P0, "Blood Crypt");
        t.answer_yes(P0, pay);
        t.play_land(P0, crypt).unwrap();
        t.resolve_all();
        assert_eq!(tapped(&t, crypt), !pay);
        assert_eq!(player_counters(&t, P0, "energy"), u32::from(pay));
    }
}

#[test]
fn cards_looked_at_and_not_taken_go_to_the_bottom() {
    cr!("608.2c");
    // Memory Deluge looks at as many cards as mana was spent, Pillage the Bog at twice as
    // many as its controller's lands: four.
    for (name, lands, taken) in [
        ("Memory Deluge", vec![("Island", 4)], 2),
        ("Pillage the Bog", vec![("Swamp", 1), ("Forest", 1)], 1),
    ] {
        supported(name);
        let mut t = game();
        let seen = on_top(
            &mut t,
            P0,
            &["Shock", "Opt", "Hill Giant", "Bonesplitter", "Craw Wurm"],
        );
        for (land, n) in lands {
            t.lands(P0, land, n);
        }
        let size = t.library_size(P0);
        let card = t.hand(P0, name);
        let pick: Vec<Entity> = seen[..taken].iter().map(|c| obj(*c)).collect();
        t.answer_choose(P0, &pick);
        t.cast(P0, card).go();
        t.resolve_all();
        assert_eq!(t.library_size(P0), size - taken);
        for (i, c) in seen[..4].iter().enumerate() {
            let there = t.g.player(P0).library.iter().position(|o| o == c);
            if i < taken {
                assert_eq!(t.zone(*c), Zone::Hand(P0), "{name}");
            } else {
                assert!(there.is_some_and(|at| at < 4 - taken), "{name}: {there:?}");
            }
        }
        assert_eq!(t.g.player(P0).library.last(), Some(&seen[4]), "{name}");
    }
}

#[test]
fn pearl_ear_draws_for_an_aura_on_a_modified_land() {
    cr!("700.9", "603.2");
    supported("Pearl-Ear, Imperial Advisor");
    let mut t = game();
    t.battlefield(P0, "Pearl-Ear, Imperial Advisor");
    let forest = t.battlefield(P0, "Forest");
    // The first Wild Growth modifies the Forest.
    for drawn in [0, 1] {
        let hand = t.hand_size(P0);
        cast_new(&mut t, P0, "Wild Growth", &[obj(forest)]);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + drawn);
    }
}

#[test]
fn the_card_loyal_inventor_puts_on_top_is_drawn_next() {
    cr!("504.1", "701.23a", "701.24b", "608.2c");
    supported("Loyal Inventor");
    // With an Assassin the card goes to the hand instead; no draw is skipped either way.
    for assassin in [false, true] {
        let mut t = game();
        if assassin {
            t.battlefield(P0, "Royal Assassin");
        }
        let blade = t.library_top(P0, "Bonesplitter");
        t.library_top(P0, "Shock");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(blade)]);
        t.enter(P0, "Loyal Inventor");
        t.resolve_all();
        let top = t.g.player(P0).library.last() == Some(&t.g.current(blade));
        assert_eq!(top, !assassin);
        assert_eq!(t.zone(blade) == Zone::Hand(P0), assassin);
        // Each player's next two draw steps.
        let hands = [P0, P1].map(|p| t.hand_size(p));
        for n in 1..=2 {
            t.advance_to(P1, Step::PrecombatMain);
            t.advance_to(P0, Step::PrecombatMain);
            assert_eq!([P0, P1].map(|p| t.hand_size(p)), hands.map(|h| h + n));
            assert_eq!(t.zone(blade), Zone::Hand(P0));
        }
    }
}

#[test]
fn winding_ways_land_choice_takes_no_changeling() {
    cr!("702.73a", "205.3d");
    supported("Winding Way");
    for (choice, taken) in [(0, "Woodland Changeling"), (1, "Forest")] {
        let mut t = game();
        let cards = on_top(
            &mut t,
            P0,
            &["Woodland Changeling", "Forest", "Shock", "Opt"],
        );
        t.answer(P0, DecisionKind::Option, Answer::Index(choice));
        cast_new(&mut t, P0, "Winding Way", &[]);
        t.resolve_all();
        for name in ["Woodland Changeling", "Forest", "Shock", "Opt"] {
            assert_eq!(t.in_hand(P0, name), name == taken, "{name}");
            assert_eq!(t.in_graveyard(P0, name), name != taken, "{name}");
        }
        // Every creature type, and no land type.
        let changeling = &t.obj_now(cards[0]).chars;
        assert!(changeling.has_subtype("Goblin") && !changeling.has_subtype("Forest"));
    }
}

#[test]
fn guardian_of_the_forgotten_sees_a_bestowed_aura() {
    cr!("700.9", "702.103b", "603.10a");
    supported("Guardian of the Forgotten");
    for bestowed in [false, true] {
        let mut t = game();
        let guardian = t.battlefield(P0, "Guardian of the Forgotten");
        let bear = t.battlefield(P0, "Grizzly Bears");
        if bestowed {
            t.lands(P0, "Plains", 4);
            let eidolon = t.hand(P0, "Hopeful Eidolon");
            t.cast(P0, eidolon)
                .method(CastMethod::Keyword(KeywordKind::Bestow))
                .target(bear)
                .go();
            t.resolve_all();
            assert_eq!(t.pt(bear), (3, 3));
        }
        destroy(&mut t, bear);
        t.settle();
        assert_eq!(triggers_from(&t, guardian), usize::from(bestowed));
    }
}

#[test]
fn valiant_triggers_for_a_spell_cast_in_response() {
    cr!("603.2", "601.2c", "602.2b");
    supported("Nettle Guard");
    let mut t = game();
    let guard = t.battlefield(P0, "Nettle Guard");
    cast_new(&mut t, P1, "Shock", &[obj(guard)]);
    t.settle();
    assert_eq!(triggers_from(&t, guard), 0);
    cast_new(&mut t, P0, "Giant Growth", &[obj(guard)]);
    t.settle();
    assert_eq!(triggers_from(&t, guard), 1);
    assert_eq!(t.stack_len(), 3);
    // The same with an ability in response to an ability.
    let mut t = game();
    let guard = t.battlefield(P0, "Nettle Guard");
    let sorcerer = t.battlefield(P1, "Prodigal Sorcerer");
    let mother = t.battlefield(P0, "Mother of Runes");
    t.activate(P1, sorcerer, 0, &[obj(guard)]).unwrap();
    t.settle();
    assert_eq!(triggers_from(&t, guard), 0);
    t.activate(P0, mother, 0, &[obj(guard)]).unwrap();
    t.settle();
    assert_eq!(triggers_from(&t, guard), 1);
    assert_eq!(t.stack_len(), 3);
}

#[test]
fn brainstealer_dragon_wants_an_opponents_permanent_on_your_side() {
    cr!("603.2", "108.3");
    supported("Brainstealer Dragon");
    let mut t = game();
    let dragon = t.battlefield(P0, "Brainstealer Dragon");
    for (owner, controller, triggers) in [(P0, P0, 0), (P1, P1, 0), (P0, P1, 0), (P1, P0, 1)] {
        let ring = t.exile(owner, "Sol Ring");
        t.g.move_object_ev(mtg_engine::replacement::MoveEv {
            obj: ring,
            to: Zone::Battlefield,
            pos: mtg_engine::ability::LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: Some(controller),
            etb: mtg_engine::replacement::EtbInfo {
                controller: Some(controller),
                ..Default::default()
            },
            source: None,
        });
        t.settle();
        assert_eq!(
            triggers_from(&t, dragon),
            triggers,
            "{owner:?} {controller:?}"
        );
        t.resolve_all();
    }
    assert_eq!((t.life(P0), t.life(P1)), (20, 19));
}

#[test]
fn creatures_the_eternal_wanderer_spares_stay_when_another_ability_chooses() {
    cr!("608.2c", "608.2d");
    supported("The Eternal Wanderer");
    supported("Thought-Stalker Warlock");
    let mut t = game();
    let wanderer = t.battlefield(P0, "The Eternal Wanderer");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let elves = t.battlefield(P1, "Llanowar Elves");
    let shock = t.hand(P1, "Shock");
    t.answer_choose(P0, &[obj(bear)]);
    t.answer_choose(P0, &[obj(giant)]);
    t.activate(P0, wanderer, 2, &[]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(elves));
    t.answer_targets(P0, &[pl(P1)]);
    t.enter(P0, "Thought-Stalker Warlock");
    t.resolve_all();
    assert!(t.on_battlefield(bear) && t.on_battlefield(giant));
    assert_eq!(t.zone(shock), Zone::Graveyard(P1));
}

#[test]
fn squandered_resources_takes_a_colorless_land_and_a_dual() {
    cr!("106.7", "605.3b");
    supported("Squandered Resources");
    for (land, choice, made) in [
        ("Wastes", None, ManaType::C),
        ("Underground Sea", Some(0), ManaType::U),
        ("Underground Sea", Some(1), ManaType::B),
    ] {
        let mut t = game();
        let resources = t.battlefield(P0, "Squandered Resources");
        let land = t.battlefield(P0, land);
        t.answer_choose(P0, &[obj(land)]);
        if let Some(i) = choice {
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
        }
        t.activate(P0, resources, 0, &[]).unwrap();
        assert!(!t.on_battlefield(land));
        assert_eq!(t.g.player(P0).mana_pool.total(), 1);
        assert_eq!(t.g.player(P0).mana_pool.count(made), 1);
    }
}

#[test]
fn aether_hub_without_energy_makes_colorless_mana() {
    cr!("107.14", "118.3");
    supported("Aether Hub");
    let mut t = game();
    let hub = t.battlefield(P0, "Aether Hub");
    assert_eq!(player_counters(&t, P0, "energy"), 0);
    assert!(t.activate(P0, hub, 1, &[]).is_err());
    t.activate(P0, hub, 0, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::C), 1);
}

#[test]
fn crawling_sensation_triggers_once_each_turn() {
    cr!("603.2");
    supported("Crawling Sensation");
    let mut t = game();
    t.battlefield(P0, "Crawling Sensation");
    let discard = |t: &mut TestGame, name: &str| {
        let card = t.hand(P0, name);
        t.g.discard(P0, card, None);
        t.resolve_all();
    };
    for (name, insects) in [("Shock", 0), ("Forest", 1), ("Forest", 1)] {
        discard(&mut t, name);
        assert_eq!(with_subtype(&t, P0, "Insect").len(), insects);
    }
    t.advance_to(P1, Step::Upkeep);
    discard(&mut t, "Forest");
    assert_eq!(with_subtype(&t, P0, "Insect").len(), 2);
}

#[test]
fn a_double_faced_permanent_the_myriad_pools_made_a_copy_returns_transformed() {
    cr!("712.11a", "707.2");
    // "When Ojer Taq dies, return it to the battlefield tapped and transformed under its
    // owner's control." A permanent becomes a copy of the spell until end of turn; what
    // returns is the card itself, so only a double-faced one can.
    for (name, back) in [
        ("Delver of Secrets", Some("Insectile Aberration")),
        ("Hill Giant", None),
    ] {
        let mut t = game();
        let well = t.battlefield(P0, "The Everflowing Well // The Myriad Pools");
        transform(&mut t, well);
        let copier = t.battlefield(P0, name);
        t.lands(P0, "Plains", 5);
        let taq = t.hand(P0, "Ojer Taq, Deepest Foundation // Temple of Civilization");
        t.answer_targets(P0, &[obj(copier)]);
        t.cast(P0, taq).go();
        t.settle();
        t.resolve();
        t.g.recompute();
        assert_eq!(t.obj_now(copier).chars.name, "Ojer Taq, Deepest Foundation");
        destroy(&mut t, copier);
        t.settle();
        t.resolve();
        match back {
            Some(back) => {
                assert_eq!(t.obj_now(copier).chars.name, back);
                assert!(t.on_battlefield(copier) && tapped(&t, copier));
            }
            None => assert_eq!(t.zone(copier), Zone::Graveyard(P0)),
        }
    }
}

#[test]
fn gemstone_caverns_exiles_a_card_if_there_is_one() {
    cr!("103.6", "103.6a");
    supported("Gemstone Caverns");
    let mut t = TestGame::new(2);
    let caverns = t.hand(P1, "Gemstone Caverns");
    t.hand(P1, "Opt");
    t.hand(P1, "Shock");
    t.answer_yes(P1, true);
    // Choosing no card isn't allowed.
    t.answer_choose(P1, &[]);
    mtg_engine::opening_hand::opening_hand_actions(&mut t.g);
    assert_eq!(t.counters(caverns, "luck"), 1);
    assert_eq!(t.hand_size(P1), 1);
    assert_eq!(t.g.exile.len(), 1);
}
