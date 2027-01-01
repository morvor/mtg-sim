//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-13), in our own
//! words: state-based actions (CR 704), when they are checked and what triggers on them.

use crate::r_p022_common::choose_color;
use crate::r_residue_misc_2b_common::{commander_game, make_commander};
use crate::r_s01_common::{attack_with, supported, triggers_on_stack};
use crate::r_s06_common::{attach_new, attached_to};
use crate::r_s24_common::{controller, enter_together, pool};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::{MINUS1, PLUS1};
use mtg_engine::types::Color;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

#[test]
fn counters_cancel_out_on_a_land_that_is_no_longer_a_creature() {
    cr!("704.5q", "122.3");
    ruling!(
        "Earthen Arms",
        "Any permanent can have a +1/+1 counter put on it."
    );
    rulesguru!(22);
    let mut t = game(&["Treetop Village", "Earthen Arms"]);
    let village = t.battlefield(P0, "Treetop Village");
    add_mana(&mut t, P0, "GC");
    t.activate(P0, village, 1, &[]).expect("animate");
    t.resolve_all();
    t.g.add_counters(o(village), MINUS1, 1, None);
    t.settle();
    assert_eq!(t.pt(village), (2, 2));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(types(&mut t, village), "Land");
    cast_out(&mut t, P0, "Earthen Arms", "GC", &[o(village)]);
    assert_eq!(types(&mut t, village), "Land");
    let left = (t.counters(village, PLUS1), t.counters(village, MINUS1));
    assert_eq!(left, (1, 0));
}

#[test]
fn a_mikaeus_cast_for_0_dies_and_an_opponents_stays() {
    cr!("704.5f", "704.5j", "107.3m");
    rulesguru!(43);
    let mut t = game(&["Mikaeus, the Lunarch"]);
    let first = t.battlefield(P0, "Mikaeus, the Lunarch");
    t.g.add_counters(o(first), PLUS1, 2, None);
    t.set_step(P1, Step::PrecombatMain);
    let second = t.hand(P1, "Mikaeus, the Lunarch");
    add_mana(&mut t, P1, "W");
    t.cast(P1, second).x(0).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Mikaeus, the Lunarch"));
    assert!(t.on_battlefield(first));
    assert_eq!(t.pt(first), (2, 2));
}

#[test]
fn pulse_of_the_forge_returns_to_a_player_with_less_life_than_one_at_0() {
    cr!("608.2c", "704.3", "704.5a", "107.1b");
    ruling!(
        "Platinum Angel",
        "No game effect can cause you to lose the game or cause any opponent to win the game while you control Platinum Angel."
    );
    rulesguru!(54);
    let mut t = game(&["Platinum Angel", "Pulse of the Forge"]);
    t.battlefield(P0, "Platinum Angel");
    t.g.player_mut(P0).life = -1;
    t.g.player_mut(P1).life = 4;
    t.settle();
    assert!(!t.has_lost(P0));
    cast_out(
        &mut t,
        P0,
        "Pulse of the Forge",
        "RRC",
        &[Entity::Player(P1)],
    );
    // 0 is more than -1, and the state-based action comes after the whole spell.
    assert!(t.in_hand(P0, "Pulse of the Forge"));
    assert_eq!(t.life(P1), 0);
    assert!(t.has_lost(P1) && !t.has_lost(P0));
}

#[test]
fn ember_shot_is_in_the_graveyard_before_tarmogoyf_could_die() {
    cr!("608.2n", "704.3", "704.5g");
    ruling!(
        "Tarmogoyf",
        "If that card is the first of its type to enter a graveyard, it will raise Tarmogoyf's toughness before the game checks to see if Tarmogoyf dies."
    );
    rulesguru!(96);
    for cards in [&["Grizzly Bears", "Divination"][..], &["Opt", "Divination"]] {
        let mut t = game(&["Tarmogoyf", "Ember Shot"]);
        let goyf = t.battlefield(P0, "Tarmogoyf");
        for c in cards {
            t.graveyard(P0, c);
        }
        assert_eq!(t.pt(goyf), (2, 3));
        cast_out(&mut t, P1, "Ember Shot", "RCCCCCC", &[o(goyf)]);
        assert!(t.in_graveyard(P1, "Ember Shot"));
        // An instant card there already: nothing new, and the damage is lethal.
        let grew = !cards.contains(&"Opt");
        assert_eq!(t.on_battlefield(goyf), grew);
        if grew {
            assert_eq!((t.pt(goyf), t.obj_now(goyf).damage), ((3, 4), 3));
        }
    }
}

#[test]
fn a_blue_sword_of_body_and_mind_doesnt_stay_on_the_creature_it_protects() {
    cr!("702.16d", "704.5n", "301.5c", "702.6a");
    rulesguru!(103);
    for color in ["blue", "red"] {
        let mut t = game(&["Painter's Servant", "Sword of Body and Mind"]);
        let c = if color == "blue" {
            Color::Blue
        } else {
            Color::Red
        };
        choose_color(&mut t, P0, c);
        let servant = t.enter(P0, "Painter's Servant");
        let sword = t.battlefield(P0, "Sword of Body and Mind");
        let letter = if color == "blue" { "U" } else { "R" };
        assert_eq!(colors(&mut t, sword), letter);
        add_mana(&mut t, P0, "CC");
        t.activate(P0, sword, 0, &[o(servant)]).expect("equip");
        // Nothing stops it from becoming attached: the protection begins as it is.
        t.g.resolve_top();
        t.g.recompute();
        assert_eq!(attached_to(&t, sword), Some(o(servant)));
        assert!(has(&mut t, servant, KeywordKind::Protection));
        t.settle();
        let stays = color == "red";
        assert!(t.on_battlefield(sword) && t.on_battlefield(servant));
        assert_eq!(attached_to(&t, sword), stays.then_some(o(servant)));
        assert_eq!(t.pt(servant), if stays { (3, 5) } else { (1, 3) });
        assert_eq!(has(&mut t, servant, KeywordKind::Protection), stays);
    }
}

#[test]
fn kresh_dying_with_another_creature_triggers_and_gets_no_counters() {
    cr!("603.10a", "704.3", "704.5g", "400.7");
    rulesguru!(119);
    let mut t = game(&["Kresh the Bloodbraided", "Manakin", "Douser of Lights"]);
    let kresh = t.battlefield(P0, "Kresh the Bloodbraided");
    let manakin = t.battlefield(P0, "Manakin");
    let blockers = t.lands(P1, "Douser of Lights", 2);
    let blocks = [(blockers[0], kresh), (blockers[1], manakin)];
    let at = Entity::Player(P1);
    fight(&mut t, &[(kresh, at), (manakin, at)], P1, &blocks);
    t.answer_yes(P0, true);
    t.settle();
    assert!(t.in_graveyard(P0, "Kresh the Bloodbraided"));
    assert!(t.in_graveyard(P0, "Manakin"));
    assert_eq!(triggers_on_stack(&t, "another creature dies"), 1);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Kresh the Bloodbraided"));
    assert_eq!(t.counters(kresh, PLUS1), 0);
}

#[test]
fn a_players_own_commander_deals_them_lethal_commander_damage() {
    cr!("903.10a", "104.3j", "704.6c");
    rulesguru!(225);
    supported("Isamaru, Hound of Konda");
    supported("Control Magic");
    for before in [20, 18] {
        let mut t = commander_game(2);
        let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
        make_commander(&mut t, isamaru);
        attach_new(&mut t, P1, "Control Magic", isamaru);
        assert_eq!(controller(&mut t, isamaru), P1);
        t.g.player_mut(P0).life = 20;
        let key = mtg_engine::commander_rules::commander_damage_key(&t.g, isamaru);
        t.g.player_mut(P0).commander_damage.insert(key, before);
        t.set_step(P1, Step::BeginningOfCombat);
        fight(&mut t, &[(isamaru, Entity::Player(P0))], P0, &[]);
        t.settle();
        assert_eq!(t.life(P0), 18);
        assert_eq!(t.has_lost(P0), before == 20, "{before} before");
    }
}

#[test]
fn mana_left_from_the_draw_step_is_gone_in_the_cleanup_step_of_a_turn_time_stop_ended() {
    cr!("106.4", "500.5", "514.3a", "725.1d", "725.1f");
    rulesguru!(275);
    let mut t = game(&[
        "Storm the Vault // Vault of Catlacan",
        "Time Stop",
        "Emrakul, the Aeons Torn",
        "Opt",
    ]);
    let vault = t.battlefield(P0, "Storm the Vault // Vault of Catlacan");
    crate::r_s17_common::transform(&mut t, vault);
    t.lands(P0, "Ornithopter", 8);
    t.set_step(P0, Step::Draw);
    let stop = t.hand(P0, "Time Stop");
    let emrakul = t.hand(P0, "Emrakul, the Aeons Torn");
    let opt = t.hand(P0, "Opt");
    for _ in 0..6 {
        t.hand(P0, "Island");
    }
    t.activate(P0, vault, 1, &[]).expect("tapped for mana");
    assert_eq!(pool(&t, P0, ManaType::U), 8);
    t.cast(P0, stop).go();
    assert_eq!(pool(&t, P0, ManaType::U), 2);
    assert!(crate::r_s02_common::can_cast(
        &mut t,
        P0,
        opt,
        CastMethod::Normal
    ));
    t.answer_choose(P0, &[o(emrakul)]);
    t.resolve();
    t.advance_to(P0, Step::Cleanup);
    t.settle();
    // Emrakul was discarded, so P0 gets priority, with no mana.
    assert_eq!(t.hand_size(P0), 7);
    assert_eq!(triggers_on_stack(&t, "shuffles their graveyard"), 1);
    assert_eq!(pool(&t, P0, ManaType::U), 0);
    assert!(!crate::r_s02_common::can_cast(
        &mut t,
        P0,
        opt,
        CastMethod::Normal
    ));
}

#[test]
fn a_destroyed_token_of_bridge_from_below_makes_no_zombie() {
    cr!("704.3", "704.5d", "603.4", "608.2c");
    ruling!(
        "Bridge from Below",
        "If Bridge from Below isn't still in your graveyard as its first ability resolves, you won't create a token."
    );
    ruling!(
        "Austere Command",
        "Each of the chosen modes happens sequentially."
    );
    rulesguru!(538);
    for token in [true, false] {
        let mut t = game(&["Norwood Ranger", "Bridge from Below", "Austere Command"]);
        t.battlefield(P0, "Norwood Ranger");
        let bridge = t.battlefield(P0, "Bridge from Below");
        if token {
            make_token(&mut t, bridge);
        }
        let command = t.hand(P0, "Austere Command");
        add_mana(&mut t, P0, "WWCCCC");
        t.cast(P0, command).modes(&[1, 2]).go();
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Norwood Ranger"));
        // The token is in the graveyard before the Ranger is, and ceases to exist before
        // the ability that triggered resolves. The card itself would have made a Zombie.
        assert_eq!(t.in_graveyard(P0, "Bridge from Below"), !token);
        assert_eq!(token_names(&t, P0).len(), usize::from(!token));
    }
}

#[test]
fn enter_the_infinite_with_an_archive_loses_the_game_though_a_card_goes_back() {
    cr!("121.2", "121.4", "121.6a", "704.3", "704.5b");
    rulesguru!(566);
    for archive in [true, false] {
        let mut t = game(&["Alhammarret's Archive", "Enter the Infinite"]);
        if archive {
            t.battlefield(P0, "Alhammarret's Archive");
        }
        let library = t.library_size(P0);
        let keep = t.hand(P0, "Island");
        let spell = t.hand(P0, "Enter the Infinite");
        cast_for(&mut t, P0, spell, "UUUUCCCCCCCC", &[]);
        t.answer_choose(P0, &[o(keep)]);
        t.g.resolve_top();
        assert_eq!(t.library_size(P0), 1);
        assert_eq!(t.hand_size(P0), library);
        assert!(!t.has_lost(P0));
        t.settle();
        assert_eq!(t.has_lost(P0), archive);
    }
}

#[test]
fn a_knight_with_skullclamp_and_stone_haven_outfitter_never_has_toughness_0() {
    cr!("704.3", "704.5f", "613.4c");
    ruling!(
        "Stone Haven Outfitter",
        "The bonuses gained from Stone Haven Outfitter's abilities are in addition to any bonuses given by the Equipment."
    );
    rulesguru!(585);
    for outfitter in [true, false] {
        let mut t = game(&[
            "Stone Haven Outfitter",
            "Knight of New Benalia",
            "Skullclamp",
        ]);
        if outfitter {
            t.battlefield(P0, "Stone Haven Outfitter");
        }
        let knight = t.battlefield(P0, "Knight of New Benalia");
        let clamp = t.battlefield(P0, "Skullclamp");
        let hand = t.hand_size(P0);
        add_mana(&mut t, P0, "C");
        t.activate(P0, clamp, 0, &[o(knight)]).expect("equip");
        t.resolve_all();
        assert_eq!(t.on_battlefield(knight), outfitter);
        if outfitter {
            assert_eq!(t.pt(knight), (5, 1));
            assert_eq!(t.hand_size(P0), hand);
        } else {
            assert_eq!(t.hand_size(P0), hand + 2);
        }
    }
}

#[test]
fn eternal_witness_returns_the_ballista_that_entered_with_it() {
    cr!("704.3", "603.3", "603.3d");
    rulesguru!(1177);
    let mut t = game(&["Collected Company", "Eternal Witness", "Walking Ballista"]);
    let witness = t.library_top(P0, "Eternal Witness");
    let ballista = t.library_top(P0, "Walking Ballista");
    t.answer_choose(P0, &[o(witness), o(ballista)]);
    let company = t.hand(P0, "Collected Company");
    cast_for(&mut t, P0, company, "GCCC", &[]);
    let asked = t.asked().len();
    t.answer_yes(P0, true);
    t.resolve();
    t.settle();
    assert!(t.in_graveyard(P0, "Walking Ballista"));
    let dead = t.g.find_in_zone(Zone::Graveyard(P0), "Walking Ballista")[0];
    assert!(targets_offered(&t, asked).contains(&o(dead)));
    // (The Company itself is there too.)
    let mut t = game(&[]);
    t.library_top(P0, "Eternal Witness");
    let ballista = t.library_top(P0, "Walking Ballista");
    enter_together(&mut t, &[(P0, "Eternal Witness"), (P0, "Walking Ballista")]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.in_hand(P0, "Walking Ballista"));
    assert_ne!(t.zone(ballista), Zone::Battlefield);
}

#[test]
fn kinsbaile_borderguard_counts_the_counters_that_killed_it() {
    cr!("704.3", "704.5f", "704.5q", "704.8", "603.10a", "608.2h");
    ruling!(
        "Kinsbaile Borderguard",
        "The last ability puts a token creature onto the battlefield for each counter of any kind that was on Kinsbaile Borderguard when it left the battlefield, not just for each +1/+1 counter that was on it."
    );
    rulesguru!(1306);
    let mut t = game(&["Kinsbaile Borderguard", "Hapatra, the Desert Fang"]);
    let guard = t.battlefield(P0, "Kinsbaile Borderguard");
    t.g.add_counters(o(guard), PLUS1, 3, None);
    t.graveyard(P1, "Hill Giant");
    t.set_step(P1, Step::PrecombatMain);
    t.answer_targets(P1, &[o(guard)]);
    cast_out(&mut t, P1, "Hapatra, the Desert Fang", "BBGCC", &[]);
    assert!(t.in_graveyard(P0, "Kinsbaile Borderguard"));
    assert_eq!(token_names(&t, P0).len(), 3 + 4);
}

#[test]
fn hangarback_walker_shrunk_to_death_leaves_a_thopter_for_each_counter() {
    cr!("704.3", "704.5f", "704.5q", "704.8", "603.10a", "614.1a");
    ruling!(
        "Hangarback Walker",
        "if there are three +1/+1 counters on Hangarback Walker and it gets four -1/-1 counters, you'll get three Thopter tokens."
    );
    rulesguru!(1413);
    let mut t = game(&["Hangarback Walker", "Soul-Scar Mage", "Explosive Impact"]);
    let walker = t.battlefield(P0, "Hangarback Walker");
    t.g.add_counters(o(walker), PLUS1, 3, None);
    t.g.recompute();
    t.battlefield(P1, "Soul-Scar Mage");
    t.set_step(P1, Step::PrecombatMain);
    let impact = t.hand(P1, "Explosive Impact");
    cast_for(&mut t, P1, impact, "RCCCCC", &[o(walker)]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Hangarback Walker"));
    assert_eq!(token_names(&t, P0), ["Thopter Token"; 3]);
}

#[test]
fn a_blocking_rockslide_elemental_gets_its_counter_before_tephraderm_hits_back() {
    cr!("510.4", "704.3", "603.3b", "101.4");
    rulesguru!(1533);
    let mut t = game(&["Rockslide Elemental", "Tephraderm"]);
    let tephraderm = t.battlefield(P0, "Tephraderm");
    let elemental = t.battlefield(P1, "Rockslide Elemental");
    t.g.add_counters(o(elemental), PLUS1, 4, None);
    t.g.recompute();
    t.answer_yes(P1, true);
    attack_with(&mut t, &[(tephraderm, Entity::Player(P1))]);
    let blocks = vec![(elemental, tephraderm)];
    t.answer(P1, DecisionKind::Blockers, Answer::Blockers(blocks));
    t.advance_to(P0, Step::FirstStrikeDamage);
    t.settle();
    assert!(!t.on_battlefield(tephraderm));
    assert_eq!(waiting(&t), 2);
    // The attacking player's trigger went on the stack first.
    t.resolve();
    assert_eq!(t.pt(elemental), (6, 6));
    t.resolve_all();
    assert!(t.on_battlefield(elemental));
    assert_eq!(t.obj_now(elemental).damage, 5);
}

#[test]
fn sewer_nemesis_triggers_though_the_cruise_exiled_all_that_kept_it_alive() {
    cr!("601.2i", "603.2", "704.3", "704.4", "113.7a");
    rulesguru!(1613);
    let mut t = game(&["Sewer Nemesis", "Treasure Cruise"]);
    let chosen = vec![Entity::Player(P0)];
    t.answer(P1, DecisionKind::Entities, Answer::Entities(chosen));
    let cards: Vec<Entity> = (0..3).map(|_| o(t.graveyard(P0, "Island"))).collect();
    let nemesis = t.enter(P1, "Sewer Nemesis");
    t.resolve_all();
    assert_eq!(t.pt(nemesis), (3, 3));
    let cruise = t.hand(P0, "Treasure Cruise");
    let library = t.library_size(P0);
    add_mana(&mut t, P0, "UCCCC");
    t.answer_choose(P0, &cards);
    t.cast(P0, cruise).go();
    t.settle();
    assert_eq!(count_in(&t, Zone::Exile, "Island"), 3);
    assert!(t.in_graveyard(P1, "Sewer Nemesis"));
    assert_eq!(waiting(&t), 1);
    t.resolve();
    assert_eq!(t.library_size(P0), library - 1);
}

#[test]
fn green_mana_is_lost_as_the_untap_step_gives_omnath_back() {
    cr!("502.3", "500.5", "703.4q", "611.2b");
    rulesguru!(1717);
    for untap in [true, false] {
        let mut t = game(&["Callous Oppressor", "Omnath, Locus of Mana"]);
        let oppressor = t.battlefield(P0, "Callous Oppressor");
        fresh(&mut t);
        let omnath = t.battlefield(P1, "Omnath, Locus of Mana");
        activate_containing_at(&mut t, P0, oppressor, "Gain control", &[o(omnath)])
            .expect("activated");
        t.resolve_all();
        assert_eq!(controller(&mut t, omnath), P0);
        add_mana(&mut t, P0, "GGG");
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(pool(&t, P0, ManaType::G), 3);
        t.answer_yes(P0, untap);
        t.advance_to(P0, Step::Upkeep);
        assert_eq!(t.obj_now(oppressor).tapped, !untap);
        assert_eq!(controller(&mut t, omnath), if untap { P1 } else { P0 });
        let left = if untap { 0 } else { 3 };
        assert_eq!(pool(&t, P0, ManaType::G), left);
    }
}

#[test]
fn a_witch_king_with_a_counter_doesnt_return_from_black_suns_zenith() {
    cr!("704.3", "704.5f", "704.5q", "704.8", "702.93a", "603.10a");
    rulesguru!(1801);
    for (counters, x, returns) in [(1, 6, false), (0, 5, true)] {
        let mut t = game(&["Witch-king, Sky Scourge", "Black Sun's Zenith"]);
        let king = t.battlefield(P0, "Witch-king, Sky Scourge");
        t.g.add_counters(o(king), PLUS1, counters, None);
        t.g.recompute();
        t.set_step(P1, Step::PrecombatMain);
        let zenith = t.hand(P1, "Black Sun's Zenith");
        add_mana(&mut t, P1, "BBCCCCCC");
        t.cast(P1, zenith).x(x).go();
        t.resolve_all();
        let back = t.named_on_battlefield("Witch-king, Sky Scourge");
        assert_eq!(back.len(), usize::from(returns));
        assert_eq!(t.in_graveyard(P0, "Witch-king, Sky Scourge"), !returns);
    }
}

#[test]
fn an_equipment_toymaker_animates_comes_off_the_creature() {
    cr!("301.5c", "704.5p");
    rulesguru!(1804);
    let mut t = game(&["Toymaker", "The Key to the Vault", "Pearled Unicorn"]);
    let toymaker = t.battlefield(P0, "Toymaker");
    let unicorn = t.battlefield(P1, "Pearled Unicorn");
    let key = attach_new(&mut t, P1, "The Key to the Vault", unicorn);
    fresh(&mut t);
    t.hand(P0, "Island");
    add_mana(&mut t, P0, "C");
    activate_containing_at(&mut t, P0, toymaker, "artifact creature", &[o(key)])
        .expect("activated");
    assert_eq!(attached_to(&t, key), Some(o(unicorn)));
    t.resolve_all();
    assert_eq!(types(&mut t, key), "Artifact Creature — Equipment");
    assert_eq!(t.pt(key), (2, 2));
    assert_eq!(attached_to(&t, key), None);
    assert!(t.on_battlefield(key) && t.on_battlefield(unicorn));
    // It doesn't go back once it's no creature.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(types(&mut t, key), "Artifact — Equipment");
    assert_eq!(attached_to(&t, key), None);
}
