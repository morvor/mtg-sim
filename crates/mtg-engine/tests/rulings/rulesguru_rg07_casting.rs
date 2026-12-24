//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-07), in our own
//! words: casting spells and activating abilities — targets, divisions, costs and the
//! order they're paid in (CR 601, 602).

use crate::r_residue_counters_common::{obj, stack_library, supported};
use crate::r_s06_common::activate_containing;
use crate::r_s11_common::triggered_from;
use crate::r_s21_common::castable;
use crate::r_s24_common::tapped;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::offered_costs::OFFERED_ALT_COST;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn desecrated_tomb_sees_an_exile_cost_paid_at_once() {
    cr!("601.2h", "603.2c", "603.10a");
    rulesguru!(213);
    let mut t = game(&["Desecrated Tomb", "Skaab Ruinator"]);
    let tomb = t.battlefield(P0, "Desecrated Tomb");
    for c in ["Grizzly Bears", "Hill Giant", "Craw Wurm"] {
        t.graveyard(P0, c);
    }
    let r = t.hand(P0, "Skaab Ruinator");
    cast_for(&mut t, P0, r, "UUC", &[]);
    assert_eq!(t.graveyard_size(P0), 0);
    t.settle();
    assert_eq!(triggered_from(&t, tomb), 1);
    t.resolve_all();
    assert_eq!(token_names(&t, P0), ["Bat Token"]);
}

#[test]
fn a_discard_paying_for_the_creature_spell_that_ends_soul_sculptors_effect() {
    cr!("601.2h", "601.2i", "603.2", "611.2a");
    rulesguru!(215);
    // The card is discarded before the spell has been cast, while Confessor still has no
    // abilities. (Without the Sculptor's effect it triggers.)
    for sculpted in [true, false] {
        let mut t = game(&["Dream Halls", "Soul Sculptor", "Confessor"]);
        t.battlefield(P0, "Dream Halls");
        let sculptor = t.battlefield(P0, "Soul Sculptor");
        let confessor = t.battlefield(P0, "Confessor");
        if sculpted {
            add_mana(&mut t, P0, "WC");
            t.activate(P0, sculptor, 0, &[obj(confessor)]).unwrap();
            t.resolve_all();
            assert_eq!(ability_count(&mut t, confessor), 0);
        }
        let minotaur = t.hand(P0, "Canyon Minotaur");
        t.hand(P0, "Balduvian Barbarians");
        t.g.turn.priority = Some(P0);
        t.cast(P0, minotaur)
            .method(CastMethod::Alternative(OFFERED_ALT_COST))
            .go();
        assert!(t.in_graveyard(P0, "Balduvian Barbarians"));
        assert_eq!(ability_count(&mut t, confessor), 1);
        t.settle();
        assert_eq!(triggered_from(&t, confessor), usize::from(!sculpted));
    }
}

#[test]
fn the_creature_spell_that_ends_soul_sculptors_effect_triggers_the_ability_it_gives_back() {
    cr!("603.10", "601.2i", "603.2", "611.2a");
    rulesguru!(216);
    let mut t = game(&["Soul Sculptor", "Spider-Man India"]);
    let sculptor = t.battlefield(P0, "Soul Sculptor");
    let spidey = t.battlefield(P0, "Spider-Man India");
    add_mana(&mut t, P0, "WC");
    t.activate(P0, sculptor, 0, &[obj(spidey)]).unwrap();
    t.resolve_all();
    assert_eq!(ability_count(&mut t, spidey), 0);
    let trader = t.hand(P0, "Dwarven Trader");
    cast_for(&mut t, P0, trader, "R", &[]);
    t.answer_targets(P0, &[obj(spidey)]);
    t.settle();
    // Immediately after the event it has its ability, and that is when it's checked.
    assert_eq!(triggered_from(&t, spidey), 1);
    t.resolve_all();
    assert_eq!(t.counters(spidey, "+1/+1"), 1);
}

#[test]
fn emboldens_shield_is_divided_as_its_cast() {
    cr!("601.2d", "615.7");
    rulesguru!(296);
    let mut t = game(&["Embolden", "Pyroclasm"]);
    let lizard = t.battlefield(P0, "Lagac Lizard");
    let knight = t.battlefield(P0, "Knight of New Benalia");
    let embolden = t.hand(P0, "Embolden");
    add_mana(&mut t, P0, "WCC");
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1, 3]));
    let from = t.asked().len();
    t.cast(P0, embolden)
        .targets(&[obj(lizard), obj(knight)])
        .go();
    let divides = |d: &Decision| {
        matches!(
            d,
            Decision::Divide {
                total: 4,
                min_each: 1,
                ..
            }
        )
    };
    assert_eq!(t.stack_len(), 1);
    assert_eq!(asked_of(&t, P0, from, divides), 1);
    let from = t.asked().len();
    t.resolve_all();
    sorcery(&mut t, P1, "Pyroclasm", "RC", &[]);
    assert_eq!(asked_of(&t, P0, from, divides), 0);
    assert_eq!(t.obj_now(lizard).damage, 1);
    assert_eq!(t.obj_now(knight).damage, 0);
}

#[test]
fn maraxus_is_measured_once_the_lands_that_paid_for_it_are_tapped() {
    cr!("604.3", "601.2h", "601.2i", "603.2");
    rulesguru!(324);
    // Six Mountains are tapped for it; with five more untapped permanents it's cast as 5/5.
    for (more, triggers) in [(0, 0), (5, 1)] {
        let mut t = game(&["Sarkhan's Unsealing", "Maraxus of Keld"]);
        let unsealing = t.battlefield(P0, "Sarkhan's Unsealing");
        t.lands(P0, "Mountain", 6);
        for _ in 0..more {
            t.battlefield(P0, "Ornithopter");
        }
        let m = t.hand(P0, "Maraxus of Keld");
        let spell = t.cast_with(P0, m, &[]).unwrap();
        t.g.recompute();
        assert_eq!(t.obj(spell).power(), more);
        t.settle();
        assert_eq!(triggered_from(&t, unsealing), triggers);
    }
}

#[test]
fn wild_cantor_cant_pay_twice() {
    cr!("601.2g", "601.2h", "702.51a", "118.3");
    rulesguru!(421);
    supported("Worldsoul Colossus");
    // {X}{G}{W}: with one Plains and Wild Cantor, X = 0 is all there is (the Cantor is
    // tapped for convoke or sacrificed for mana), so X = 1 isn't possible.
    for (x, plains, ok) in [(0, 1, true), (1, 1, false), (1, 2, true)] {
        let mut t = game(&["Wild Cantor"]);
        let cantor = t.battlefield(P0, "Wild Cantor");
        t.lands(P0, "Plains", plains);
        let colossus = t.hand(P0, "Worldsoul Colossus");
        t.g.turn.priority = Some(P0);
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        let r = t.cast(P0, colossus).try_go();
        assert_eq!(r.is_ok(), ok, "X = {x} with {plains} Plains: {r:?}");
        if ok {
            assert_eq!(!t.on_battlefield(cantor) || tapped(&t, cantor), true);
        }
    }
}

#[test]
fn split_second_after_jarads_cost_was_paid() {
    cr!("602.2b", "601.2h", "608.2h", "702.61a");
    rulesguru!(570);
    rulesguru!(3897);
    let mut t = game(&["Jarad, Golgari Lich Lord", "Sudden Spoiling"]);
    let jarad = t.battlefield(P0, "Jarad, Golgari Lich Lord");
    let ogre = t.battlefield(P0, "Ogre Resister");
    assert_eq!(t.pt(ogre).0, 4);
    add_mana(&mut t, P0, "BGC");
    t.answer_choose(P0, &[obj(ogre)]);
    activate_containing(&mut t, P0, jarad, "loses life").unwrap();
    assert!(t.in_graveyard(P0, "Ogre Resister"));
    respond(&mut t, P1, "Sudden Spoiling", "BBC", &[Entity::Player(P0)]);
    assert_eq!(t.pt(jarad), (0, 2));
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 16));
}

#[test]
fn a_scavenged_card_is_exiled_before_anyone_can_respond() {
    cr!("702.97a", "602.2b", "601.2h", "608.2h");
    rulesguru!(575);
    let mut t = game(&["Sewer Shambler", "Scavenging Ooze"]);
    let shambler = t.graveyard(P0, "Sewer Shambler");
    let unicorn = t.battlefield(P0, "Pearled Unicorn");
    let ooze = t.battlefield(P1, "Scavenging Ooze");
    add_mana(&mut t, P0, "BCC");
    activate_containing(&mut t, P0, shambler, "Scavenge")
        .or_else(|_| t.activate(P0, shambler, 0, &[]))
        .unwrap();
    assert!(t.in_exile("Sewer Shambler"));
    // No card in a graveyard is left for the Ooze.
    add_mana(&mut t, P1, "G");
    assert!(t.activate(P1, ooze, 0, &[]).is_err());
    t.resolve_all();
    assert_eq!(t.counters(unicorn, "+1/+1"), 2);
}

#[test]
fn a_card_discarded_as_a_cost_is_in_the_graveyard_once_the_spell_is_cast() {
    cr!("601.2h", "601.2i", "603.2");
    rulesguru!(962);
    let mut t = game(&["Pyromancer Ascension", "Quarrel's End"]);
    let ascension = t.battlefield(P0, "Pyromancer Ascension");
    let spell = t.hand(P0, "Quarrel's End");
    t.hand(P0, "Quarrel's End");
    cast_for(&mut t, P0, spell, "RCC", &[]);
    t.settle();
    assert_eq!(triggered_from(&t, ascension), 1);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.counters(ascension, "quest"), 1);
}

#[test]
fn ajani_with_no_creature_to_target() {
    cr!("601.2c", "602.2b", "115.1c");
    rulesguru!(1152);
    let mut t = game(&["Ajani, Mentor of Heroes"]);
    let ajani = t.battlefield(P0, "Ajani, Mentor of Heroes");
    let loyalty = t.counters(ajani, "loyalty");
    assert!(t.activate(P0, ajani, 0, &[]).is_err());
    assert_eq!(t.counters(ajani, "loyalty"), loyalty);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![3]));
    t.activate(P0, ajani, 0, &[obj(bears)]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(bears, "+1/+1"), 3);
}

#[test]
fn a_target_cant_be_given_none_of_what_is_divided() {
    cr!("601.2d", "115.7e");
    rulesguru!(1178, 1745);
    // Biogenic Upgrade among three creatures: one counter each. Explosive Crystal's 4
    // damage among two: at least 1 each. An answer with a zero isn't accepted.
    supported("Propagator Drone");
    let mut t = game(&["Biogenic Upgrade"]);
    let drone = t.battlefield(P0, "Propagator Drone");
    t.g.objects[drone.0 as usize]
        .counters
        .insert("+1/+1".into(), 1);
    let giants: Vec<ObjectId> = (0..2)
        .map(|_| t.battlefield(P0, "Bonebreaker Giant"))
        .collect();
    let upgrade = t.hand(P0, "Biogenic Upgrade");
    add_mana(&mut t, P0, "GGCCCC");
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![0, 2, 1]));
    t.cast(P0, upgrade)
        .targets(&[obj(drone), obj(giants[0]), obj(giants[1])])
        .go();
    t.resolve_all();
    assert_eq!(t.counters(drone, "+1/+1"), 4);
    assert_eq!(t.counters(giants[0], "+1/+1"), 2);
    assert_eq!(t.counters(giants[1], "+1/+1"), 2);

    let dragon = t.hand(P0, "Amethyst Dragon // Explosive Crystal");
    let (one, two) = (
        t.battlefield(P1, "Craw Wurm"),
        t.battlefield(P1, "Hill Giant"),
    );
    add_mana(&mut t, P0, "RCCCC");
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![0, 4]));
    t.g.turn.priority = Some(P0);
    t.cast(P0, dragon)
        .method(CastMethod::Half(1))
        .targets(&[obj(one), obj(two)])
        .go();
    t.resolve_all();
    let damage = |o| t.g.obj(o).damage;
    assert!(damage(one) >= 1);
    assert!(damage(one) < 4);
}

#[test]
fn momentous_falls_creature_is_sacrificed_while_the_mana_is_still_there() {
    cr!("601.2h", "608.2h", "613.4c");
    rulesguru!(1746);
    interp!("mana-paid-last-asked-where-unspent-mana-counts");
    // Omnath is 5/5 with {G}{G}{G}{G} unspent; sacrificed first, that's what it last was. By
    // default the mana is paid first, and it's 1/1 then.
    for (order, n) in [(Some(1), 5), (Some(0), 1), (None, 1)] {
        let mut t = game(&["Omnath, Locus of Mana", "Momentous Fall"]);
        let omnath = t.battlefield(P0, "Omnath, Locus of Mana");
        let fall = t.hand(P0, "Momentous Fall");
        add_mana(&mut t, P0, "GGGG");
        t.g.recompute();
        assert_eq!(t.pt(omnath), (5, 5));
        t.answer_choose(P0, &[obj(omnath)]);
        if let Some(i) = order {
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
        }
        t.g.turn.priority = Some(P0);
        t.cast(P0, fall).go();
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + n, "{order:?}");
        assert_eq!(t.life(P0), 20 + n as i32, "{order:?}");
    }
    // Nothing is asked without mana in the pool, nor without a permanent that counts it.
    for (creature, floating) in [("Omnath, Locus of Mana", false), ("Grizzly Bears", true)] {
        let mut t = game(&["Momentous Fall"]);
        t.battlefield(P0, creature);
        let fall = t.hand(P0, "Momentous Fall");
        if floating {
            add_mana(&mut t, P0, "GGGG");
        } else {
            t.lands(P0, "Forest", 4);
        }
        let from = t.asked().len();
        t.cast(P0, fall).go();
        let options = |d: &Decision| matches!(d, Decision::ChooseOption { .. });
        assert!(
            !t.asked()[from..].iter().any(|(_, d)| options(d)),
            "{creature}"
        );
    }
}

#[test]
fn tayams_counters_cant_come_from_creatures_sacrificed_for_its_mana() {
    cr!("602.2b", "601.2g", "601.2h", "122.2");
    rulesguru!(1877);
    supported("Tayam, Luminous Enigma");
    // {3} and three counters, with three Scions that have one each: the mana comes first,
    // and their counters go with them. Three Wastes would do.
    for wastes in [0, 3] {
        let mut t = game(&["Tayam, Luminous Enigma"]);
        let tayam = t.battlefield(P0, "Tayam, Luminous Enigma");
        let scion = mtg_engine::card::CardDb::global()
            .token("Eldrazi Scion")
            .expect("Eldrazi Scion token");
        for _ in 0..3 {
            let s = t.place_def(P0, scion.clone(), Zone::Battlefield);
            make_token(&mut t, s);
            t.g.objects[s.0 as usize]
                .counters
                .insert("vigilance".into(), 1);
        }
        t.lands(P0, "Wastes", wastes);
        t.g.recompute();
        let r = t.activate(P0, tayam, 0, &[]);
        assert_eq!(r.is_ok(), wastes == 3, "{wastes} Wastes");
        assert_eq!(token_names(&t, P0).len(), 3);
    }
}

#[test]
fn zirdas_reduction_and_mobilized_districts_own_in_the_better_order() {
    cr!("601.2f", "602.2b", "118.7a");
    rulesguru!(1953);
    let mut t = game(&["Zirda, the Dawnwaker", "Mobilized District"]);
    t.battlefield(P0, "Zirda, the Dawnwaker");
    t.battlefield(P0, "Isamaru, Hound of Konda");
    let district = t.battlefield(P0, "Mobilized District");
    // {4}, {2} less for Zirda (not below one mana), then {1} less for each legendary
    // creature: nothing is left to pay.
    activate_containing(&mut t, P0, district, "becomes a 3/3").unwrap();
    t.resolve_all();
    assert_eq!(t.pt(district), (3, 3));
    assert!(!tapped(&t, district));
}

#[test]
fn a_permanent_sacrificed_for_mana_is_there_for_the_cast_trigger() {
    cr!("601.2g", "601.2i", "603.3", "603.3d");
    rulesguru!(2105);
    supported("Lurrus of the Dream-Den");
    let mut t = game(&["Teshar, Ancestor's Apostle", "Ashnod's Altar"]);
    let teshar = t.battlefield(P0, "Teshar, Ancestor's Apostle");
    let lurrus = t.battlefield(P0, "Lurrus of the Dream-Den");
    let altar = t.battlefield(P0, "Ashnod's Altar");
    let sundial = t.graveyard(P0, "Sundial, Dawn Tyrant");
    // {1}{W}: one white mana in the pool, and the Altar's while casting.
    add_mana(&mut t, P0, "W");
    t.answer_choose(P0, &[obj(lurrus)]);
    let method = t.g.legal_actions(P0).into_iter().find_map(|a| match a {
        mtg_engine::decision::Action::Cast { card, method } if card == sundial => Some(method),
        _ => None,
    });
    let method = method.expect("castable from the graveyard");
    t.cast(P0, sundial).method(method).go();
    assert!(t.on_battlefield(altar) && t.on_battlefield(teshar));
    assert!(t.in_graveyard(P0, "Lurrus of the Dream-Den"));
    let card = t.g.current(lurrus);
    t.answer_targets(P0, &[obj(card)]);
    t.settle();
    assert_eq!(triggered_from(&t, teshar), 1);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Lurrus of the Dream-Den").len(), 1);
    assert_eq!(t.named_on_battlefield("Sundial, Dawn Tyrant").len(), 1);
}

#[test]
fn the_immortal_sun_reduces_a_flashback_cost() {
    cr!("601.2f", "118.9d", "702.34a");
    rulesguru!(2914);
    let flashback = CastMethod::Keyword(KeywordKind::Flashback);
    for (mana, ok) in [("WWCCC", true), ("WWCC", false)] {
        let mut t = game(&["The Immortal Sun", "Ray of Distortion"]);
        t.battlefield(P0, "The Immortal Sun");
        let stone = t.battlefield(P1, "Mind Stone");
        let ray = t.graveyard(P0, "Ray of Distortion");
        add_mana(&mut t, P0, mana);
        assert_eq!(castable(&mut t, P0, ray), ok, "{mana}");
        if ok {
            t.cast(P0, ray).method(flashback.clone()).target(stone).go();
            t.resolve_all();
            assert!(!t.on_battlefield(stone));
            assert!(t.g.player(P0).mana_pool.is_empty());
        }
    }
}

#[test]
fn a_land_discarded_and_a_land_sacrificed_for_one_cost() {
    cr!("601.2h", "602.2b", "603.2c");
    interp!("a-costs-instructions-are-separate-events");
    rulesguru!(3000);
    let mut t = game(&["The Gitrog Monster", "Dreamscape Artist"]);
    let frog = t.battlefield(P0, "The Gitrog Monster");
    let artist = t.battlefield(P0, "Dreamscape Artist");
    let swamp = t.battlefield(P0, "Swamp");
    let forest = t.hand(P0, "Forest");
    stack_library(&mut t, P0, &["Island", "Plains", "Mountain"]);
    add_mana(&mut t, P0, "UCC");
    t.activate(P0, artist, 0, &[]).unwrap();
    t.settle();
    assert_eq!(t.zone(swamp), Zone::Graveyard(P0));
    assert_eq!(t.zone(forest), Zone::Graveyard(P0));
    assert_eq!(triggered_from(&t, frog), 2);
}

#[test]
fn mystic_sanctuary_beside_lands_that_only_make_blue_mana() {
    cr!("305.6", "614.12", "603.2");
    rulesguru!(2928);
    let mut t = game(&["Mystic Sanctuary", "Joiner Adept"]);
    t.battlefield(P0, "Joiner Adept");
    for _ in 0..3 {
        t.battlefield(P0, "Lumbering Falls");
    }
    t.graveyard(P0, "Lightning Bolt");
    let s = t.hand(P0, "Mystic Sanctuary");
    t.set_step(P0, Step::PrecombatMain);
    t.play_land(P0, s).unwrap();
    t.settle();
    let s = t.g.current(s);
    assert!(tapped(&t, s));
    assert_eq!(triggered_from(&t, s), 0);
}
