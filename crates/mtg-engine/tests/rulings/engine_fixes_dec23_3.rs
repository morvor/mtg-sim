//! Engine fixes found while researching the interpretation register (Dec 23), with rulings:
//! two prevention effects answering each other without end, cards kept on top as another
//! shuffles itself in, Comet's extra activations, noted mana and a cost increase, trample
//! over planeswalkers counters, and what refers to a card exiled as a cost that has left
//! exile.

use crate::r_p007_common::{loyalty, pw};
use crate::r_s01_common::supported;
use crate::r_s04_common::add_mana;
use crate::r_s25_common::lands_for_cost;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::{GameConfig, GameResult};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn ob(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// `p` casts `name` with lands for its cost and lets it resolve.
fn cast_resolve(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) {
    supported(name);
    lands_for_cost(t, p, name);
    let c = t.hand(p, name);
    t.g.turn.priority = Some(p);
    if !targets.is_empty() {
        t.answer_targets(p, targets);
    }
    t.cast(p, c).go();
    t.resolve();
}

// --- 1. Two prevention effects answering each other ---------------------------------------

#[test]
fn two_comeuppances_answering_each_other_end_the_game_in_a_draw() {
    cr!("104.4b", "615.5", "733.4");
    interp!("prevention-followup-loops");
    ruling!(
        "Comeuppance",
        "Comeuppance (not the original source) deals damage to the permanent or player as part of that prevention effect"
    );
    let mut t = TestGame::new(2);
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    // Lightning Bolt's 3 damage to P0 is prevented; P0's Comeuppance deals 3 damage to the
    // Bolt's controller P1; prevented; P1's Comeuppance deals 3 to P0; and so on.
    cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    assert_eq!(t.g.result, Some(GameResult::Draw), "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

#[test]
fn two_channel_harms_answering_each_other_end_by_a_players_choice() {
    cr!("615.5", "733.3");
    interp!("prevention-followup-loops");
    ruling!(
        "Channel Harm",
        "This forms a loop that either player can break by choosing to not have Channel Harm try to deal damage."
    );
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Channel Harm", &[ob(theirs)]);
    cast_resolve(&mut t, P1, "Channel Harm", &[ob(mine)]);
    // Both players always say yes.
    for _ in 0..200 {
        t.answer_yes(P0, true);
        t.answer_yes(P1, true);
    }
    cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    assert!(t.on_battlefield(mine) && t.on_battlefield(theirs));
    assert_eq!((t.obj_now(mine).damage, t.obj_now(theirs).damage), (0, 0));
    // The active player, P0, had to choose differently.
    let log = t.dump_log();
    let told = |p: PlayerId| log.contains(&format!("{p} must choose differently to end a loop"));
    assert_eq!((told(P0), told(P1)), (true, false), "{log}");
    // The next time damage is prevented, both can choose freely again: P0's Channel Harm
    // tries to deal 3 damage, P1's prevents it, and P1 declines.
    t.clear_answers();
    t.answer_yes(P0, true);
    t.answer_yes(P1, false);
    let from = t.asked().len();
    cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    let asked: Vec<PlayerId> = t.asked()[from..]
        .iter()
        .filter(|(_, d)| matches!(d, mtg_engine::decision::Decision::YesNo { .. }))
        .map(|(p, _)| *p)
        .collect();
    assert_eq!(asked, [P0, P1]);
    assert!(t.on_battlefield(mine) && t.on_battlefield(theirs));
}

#[test]
fn a_comeuppance_answered_by_a_channel_harm_on_a_creature_isnt_a_loop() {
    cr!("615.5");
    // P0's Comeuppance prevents the Bolt's damage and deals 3 to P1; P1's Channel Harm
    // prevents that and deals 3 to P0's creature, which Comeuppance doesn't protect.
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Hill Giant");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Channel Harm", &[ob(mine)]);
    t.answer_yes(P1, true);
    cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    assert_eq!(t.g.result, None);
    assert!(t.in_graveyard(P0, "Hill Giant"), "{}", t.dump_log());
}

// --- 2. Cards kept on top as another card shuffles itself in ------------------------------

#[test]
fn cards_kept_on_top_stay_there_when_a_surveiled_card_shuffles_itself_in() {
    cr!("701.24g", "701.25a", "614.1a");
    for name in [
        "Nexus of Fate",
        "Progenitus",
        "Darksteel Colossus",
        "Blightsteel Colossus",
        "Legacy Weapon",
    ] {
        supported(name);
        for seed in 0..3 {
            let mut t = TestGame::with_config(
                2,
                GameConfig {
                    seed,
                    ..Default::default()
                },
            );
            // "You may look at an additional two cards each time you surveil."
            t.battlefield(P0, "Enhanced Surveillance");
            let whisperer = t.battlefield(P0, "Doom Whisperer");
            let d = t.library_top(P0, "Forest");
            let c = t.library_top(P0, "Island");
            let b = t.library_top(P0, name);
            let a = t.library_top(P0, "Swamp");
            t.answer_yes(P0, true);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![d, a, c], vec![b]),
            );
            t.activate(P0, whisperer, 0, &[]).unwrap();
            t.resolve_all();
            assert!(!t.in_graveyard(P0, name));
            let lib = &t.g.player(P0).library;
            let top: Vec<_> = lib[lib.len() - 3..]
                .iter()
                .map(|o| t.obj(*o).chars.name.to_string())
                .collect();
            // (The last one is the top card.)
            assert_eq!(top, ["Island", "Swamp", "Forest"], "{name}, seed {seed}");
            assert!(lib.iter().any(|o| t.obj(*o).chars.name == name));
        }
    }
}

#[test]
fn rowans_grim_search_keeps_its_cards_on_top_as_another_shuffles_itself_in() {
    cr!("701.24g", "614.1a");
    supported("Rowan's Grim Search");
    for seed in 0..3 {
        let mut t = TestGame::with_config(
            2,
            GameConfig {
                seed,
                ..Default::default()
            },
        );
        lands_for_cost(&mut t, P0, "Rowan's Grim Search");
        t.battlefield(P0, "Sol Ring");
        t.library_top(P0, "Progenitus");
        t.library_top(P0, "Hill Giant");
        let b = t.library_top(P0, "Craw Wurm");
        let a = t.library_top(P0, "Grizzly Bears");
        let ring = t.named_on_battlefield("Sol Ring")[0];
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer_choose(P0, &[ob(ring)]);
        t.answer_choose(P0, &[ob(a), ob(b)]);
        let s = t.hand(P0, "Rowan's Grim Search");
        t.cast(P0, s).go();
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Sol Ring"), "bargained");
        assert!(t.in_graveyard(P0, "Hill Giant"));
        assert!(!t.in_graveyard(P0, "Progenitus"));
        assert!(t.in_hand(P0, "Grizzly Bears"), "seed {seed}");
        assert!(t.in_hand(P0, "Craw Wurm"), "seed {seed}");
    }
}

// --- 4. Comet's extra activations ----------------------------------------------------------

#[test]
fn comets_two_more_activations_are_only_for_his_own_ability() {
    cr!("606.3", "706.3");
    ruling!(
        "Comet, Stellar Pup",
        "In some unusual cases, Comet may gain loyalty abilities other than the one he normally has. In those cases, the effect of rolling a 6 applies only to his normal ability."
    );
    // Ichormoon Gauntlet: "Planeswalkers you control have '[0]: Proliferate' ...".
    supported("Ichormoon Gauntlet");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ichormoon Gauntlet");
    let comet = pw(&mut t, P0, "Comet, Stellar Pup", 5);
    t.g.dice.loaded.extend([6, 1, 1]);
    loyalty(&mut t, P0, comet, 0, &[]);
    t.resolve_all();
    assert!(
        t.activate(P0, comet, 1, &[]).is_err(),
        "not the granted one"
    );
    loyalty(&mut t, P0, comet, 0, &[]);
    t.resolve_all();
    assert!(t.activate(P0, comet, 1, &[]).is_err());
    loyalty(&mut t, P0, comet, 0, &[]);
    t.resolve_all();
    assert!(t.activate(P0, comet, 0, &[]).is_err(), "three in all");
}

#[test]
fn comets_granted_ability_uses_the_turns_activation() {
    cr!("606.3");
    // The granted ability first: Comet's own can't be activated this turn (606.3).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ichormoon Gauntlet");
    let comet = pw(&mut t, P0, "Comet, Stellar Pup", 5);
    loyalty(&mut t, P0, comet, 1, &[]);
    t.resolve_all();
    assert!(t.activate(P0, comet, 0, &[]).is_err());
}

#[test]
fn a_loyalty_ability_the_planeswalker_has_lost_still_used_the_turns_activation() {
    cr!("606.3");
    // "... if none of its loyalty abilities have been activated yet this turn": Elspeth's
    // Talent's ability was one of the planeswalker's when it was activated.
    supported("Elspeth's Talent");
    let mut t = TestGame::new(2);
    let jace = pw(&mut t, P0, "Jace Beleren", 3);
    lands_for_cost(&mut t, P0, "Elspeth's Talent");
    let talent = t.hand(P0, "Elspeth's Talent");
    t.cast(P0, talent).target(jace).go();
    t.resolve_all();
    let last = t.obj_now(jace).chars.abilities.len() - 1;
    let before = t.counters(jace, "loyalty");
    let activated = (0..=last)
        .rev()
        .find(|i| t.activate(P0, jace, *i, &[]).is_ok())
        .expect("the granted [+1]");
    t.resolve_all();
    assert_eq!(t.counters(jace, "loyalty"), before + 1);
    assert_eq!(
        t.named_on_battlefield("Soldier Token").len(),
        3,
        "ability {activated}"
    );
    let aura = t.named_on_battlefield("Elspeth's Talent")[0];
    cast_resolve(&mut t, P0, "Demystify", &[ob(aura)]);
    assert!(!t.on_battlefield(aura));
    assert!((0..3).all(|i| t.activate(P0, jace, i, &[]).is_err()));
}

// --- 5. Ice Cauldron with a cost increase ---------------------------------------------------

#[test]
fn ice_cauldron_notes_only_the_mana_spent_on_its_own_cost() {
    cr!("602.2b", "601.2f", "607.2e");
    interp!("noted-mana-excludes-cost-increases");
    supported("Ice Cauldron");
    supported("Suppression Field");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Suppression Field");
    let cauldron = t.battlefield(P0, "Ice Cauldron");
    let bears = t.hand(P0, "Grizzly Bears");
    // X = 2 and {2} more: two green mana for {X}, two colorless for the increase.
    add_mana(&mut t, P0, ManaType::G, 2);
    add_mana(&mut t, P0, ManaType::C, 2);
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.answer_choose(P0, &[ob(bears)]);
    t.activate(P0, cauldron, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.g.player(P0).mana_pool.is_empty());
    t.g.untap(cauldron);
    // The mana ability costs no more (Suppression Field's own words).
    t.activate(P0, cauldron, 1, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 2, "{}", t.dump_log());
}

/// The mana Ice Cauldron, activated for `x` by spending all of `pool`, adds back; `picks`
/// answer which mana paid a cost increase, as the cost is paid.
fn cauldron_adds(
    also: impl FnOnce(&mut TestGame, ObjectId),
    x: i64,
    pool: &[(ManaType, u32)],
    picks: &[usize],
) -> Vec<ManaType> {
    let mut t = TestGame::new(2);
    let cauldron = t.battlefield(P0, "Ice Cauldron");
    also(&mut t, cauldron);
    let bears = t.hand(P0, "Grizzly Bears");
    for (ty, n) in pool {
        add_mana(&mut t, P0, *ty, *n);
    }
    t.answer(P0, DecisionKind::X, Answer::Number(x));
    for i in picks {
        t.answer(P0, DecisionKind::Option, Answer::Index(*i));
    }
    t.answer_choose(P0, &[ob(bears)]);
    t.activate(P0, cauldron, 0, &[]).unwrap();
    let options = |t: &TestGame| {
        let asked = t.asked().into_iter();
        asked
            .filter(|(_, d)| matches!(d, Decision::ChooseOption { .. }))
            .count()
    };
    // What paid the activation cost is said with the ability still to resolve, so an opponent
    // who responds knows it, and isn't asked about again.
    assert_eq!(t.stack_len(), 1);
    let said = mtg_engine::noted_mana::to_be_noted(&t.g, t.g.stack[0]).unwrap();
    let asked = options(&t);
    t.resolve_all();
    assert_eq!(options(&t), asked);
    assert!(t.g.player(P0).mana_pool.is_empty());
    t.g.untap(cauldron);
    t.activate(P0, cauldron, 1, &[]).unwrap();
    let mana = &t.g.player(P0).mana_pool.mana;
    let added: Vec<ManaType> = mana.iter().map(|m| m.ty).collect();
    assert_eq!(added, said);
    added
}

#[test]
fn ice_cauldrons_controller_says_which_mana_paid_the_increase() {
    cr!("602.2b", "601.2f", "601.2h", "607.2e");
    interp!("noted-mana-excludes-cost-increases");
    use ManaType::{C, G, R};
    let field = |t: &mut TestGame, _| {
        t.battlefield(P1, "Suppression Field");
    };
    // X = 2 and {2} more, paid with {G}{G}{C}{C}: by default the colorless mana paid the
    // increase; the options are C and G each time.
    let pool = [(G, 2), (C, 2)];
    assert_eq!(cauldron_adds(field, 2, &pool, &[]), [G, G]);
    assert_eq!(cauldron_adds(field, 2, &pool, &[1, 1]), [C, C]);
    let mut one_each = cauldron_adds(field, 2, &pool, &[1, 0]);
    one_each.sort_by_key(|m| *m == G);
    assert_eq!(one_each, [C, G]);
    // An answer that isn't one of the options is the default.
    assert_eq!(cauldron_adds(field, 2, &pool, &[2, 2]), [G, G]);
    // Two of them, {4} more: each of the four mana that paid it is said on its own.
    let fields = |t: &mut TestGame, _| {
        for _ in 0..2 {
            t.battlefield(P1, "Suppression Field");
        }
    };
    let pool = [(R, 1), (G, 2), (C, 2)];
    assert_eq!(cauldron_adds(fields, 1, &pool, &[0, 0, 1, 1]), [R]);
    // X = 0: all of it paid the increase.
    assert_eq!(cauldron_adds(field, 0, &[(R, 2)], &[]), []);
}

#[test]
fn ice_cauldrons_controller_isnt_asked_without_a_choice() {
    cr!("601.2f", "601.2h", "607.2e");
    interp!("noted-mana-excludes-cost-increases");
    interp!("questions-only-for-a-choice");
    use ManaType::{G, R, U};
    // With Suppression Field: X = 0, when both mana paid the increase, whatever their types;
    // and one type of mana. Without it, any mana paid the activation cost.
    let cases: [(bool, i64, &[(ManaType, u32)]); 3] = [
        (true, 0, &[(G, 1), (R, 1)]),
        (true, 1, &[(U, 3)]),
        (false, 2, &[(G, 1), (R, 1)]),
    ];
    for (field, x, pool) in cases {
        let mut t = TestGame::new(2);
        let cauldron = t.battlefield(P0, "Ice Cauldron");
        if field {
            t.battlefield(P1, "Suppression Field");
        }
        for (ty, n) in pool {
            add_mana(&mut t, P0, *ty, *n);
        }
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        t.activate(P0, cauldron, 0, &[]).unwrap();
        let said = mtg_engine::noted_mana::to_be_noted(&t.g, t.g.stack[0]).unwrap();
        assert_eq!(said.len(), x as usize, "{pool:?}");
        let options = |(_, d): &(PlayerId, Decision)| matches!(d, Decision::ChooseOption { .. });
        assert!(!t.asked().iter().any(options), "{pool:?}");
    }
}

#[test]
fn ice_cauldron_notes_the_mana_spent_whatever_the_value_of_x() {
    cr!("601.2f", "607.2e");
    ruling!(
        "Ice Cauldron",
        "It doesn't see the value of X, so isn't affected by cost reductions."
    );
    // Power Artifact: "Enchanted artifact's activated abilities cost {2} less to activate."
    supported("Power Artifact");
    let less = |t: &mut TestGame, cauldron| {
        let aura = t.battlefield(P0, "Power Artifact");
        t.g.attach(aura, ob(cauldron));
    };
    use ManaType::{G, R};
    let mut noted = cauldron_adds(less, 4, &[(G, 1), (R, 1)], &[]);
    noted.sort_by_key(|m| *m == G);
    assert_eq!(noted, [R, G]);
}

// --- 11. Trample over planeswalkers as a variant of trample ----------------------------------

#[test]
fn kathril_puts_a_counter_of_each_trample_variant() {
    cr!("122.1b", "702.19c", "702.1c", "613.1f");
    interp!("keyword-counter-of-each-variant");
    let mut t = TestGame::new(2);
    // Trample, haste and trample over planeswalkers.
    t.graveyard(P0, "Thrasta, Tempest's Roar");
    let k = t.enter(P0, "Kathril, Aspect Warper");
    t.resolve_all();
    assert_eq!(t.counters(k, "trample"), 1, "{}", t.dump_log());
    assert_eq!(t.counters(k, "trample over planeswalkers"), 1);
    assert_eq!(t.counters(k, "+1/+1"), 2);
    assert_eq!(
        t.obj_now(k).chars.keywords_of(KeywordKind::Trample).count(),
        2
    );
    // Kathril (3/3 with two +1/+1 counters) attacks a planeswalker with loyalty 1: the rest
    // of the damage may be assigned to its controller (CR 702.19c).
    let jace = pw(&mut t, P1, "Jace Beleren", 1);
    t.advance_to(P0, Step::Upkeep);
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 4]));
    t.attack(&[(k, ob(jace))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    assert!(!t.on_battlefield(jace));
    assert_eq!(t.life(P1), 16, "{}", t.dump_log());
}

#[test]
fn only_plain_trample_in_the_graveyard_gives_only_a_trample_counter() {
    cr!("122.1b");
    let mut t = TestGame::new(2);
    t.graveyard(P0, "Doom Whisperer");
    let k = t.enter(P0, "Kathril, Aspect Warper");
    t.resolve_all();
    assert_eq!(t.counters(k, "trample"), 1);
    assert_eq!(t.counters(k, "trample over planeswalkers"), 0);
}

#[test]
fn indominus_rex_enters_with_a_counter_of_each_trample_variant() {
    cr!("122.1b", "702.19c");
    interp!("keyword-counter-of-each-variant");
    supported("Indominus Rex, Alpha");
    let mut t = TestGame::new(2);
    let thrasta = t.hand(P0, "Thrasta, Tempest's Roar");
    lands_for_cost(&mut t, P0, "Indominus Rex, Alpha");
    let rex = t.hand(P0, "Indominus Rex, Alpha");
    t.answer_choose(P0, &[ob(thrasta)]);
    t.cast(P0, rex).go();
    t.resolve();
    let rex = t.named_on_battlefield("Indominus Rex, Alpha")[0];
    assert_eq!(t.counters(rex, "trample"), 1, "{}", t.dump_log());
    assert_eq!(t.counters(rex, "trample over planeswalkers"), 1);
    assert_eq!(t.counters(rex, "haste"), 1);
}

// --- 12. Token copies of a card that has left exile ------------------------------------------

/// P1 casts Pull from Eternity on the exiled card `card`, which goes to its owner's
/// graveyard.
fn pull_from_eternity(t: &mut TestGame, card: ObjectId) {
    supported("Pull from Eternity");
    let exiled = t.g.current(card);
    assert_eq!(t.zone(exiled), Zone::Exile);
    let pull = t.hand(P1, "Pull from Eternity");
    t.lands(P1, "Plains", 1);
    t.g.turn.priority = Some(P1);
    t.cast(P1, pull).target(exiled).go();
    t.resolve();
    assert_eq!(t.zone(t.g.current(card)), Zone::Graveyard(P0));
}

/// P0 activates ability `index` of `source` (`None`: of the card itself) with X = `x`,
/// exiling `card` from their graveyard as a cost; with `gone`, the card has left exile
/// before the ability resolves. The number of `card`'s tokens made.
fn copies_of_the_exiled_card(
    source: Option<&str>,
    index: usize,
    card: &str,
    x: i64,
    gone: bool,
) -> usize {
    supported(source.unwrap_or(card));
    let mut t = TestGame::new(2);
    let exiled = t.graveyard(P0, card);
    let s = source.map_or(exiled, |s| t.battlefield(P0, s));
    for ty in [ManaType::W, ManaType::U, ManaType::B, ManaType::G] {
        add_mana(&mut t, P0, ty, 5);
    }
    if source == Some("Tawnos, Solemn Survivor") {
        // Two artifact tokens to sacrifice.
        cast_resolve(&mut t, P0, "Servo Exhibition", &[]);
    }
    t.answer(P0, DecisionKind::X, Answer::Number(x));
    t.answer_choose(P0, &[ob(exiled)]);
    t.activate(P0, s, index, &[]).expect(card);
    assert!(t.in_exile(card), "{source:?}");
    if gone {
        pull_from_eternity(&mut t, exiled);
    }
    t.resolve_all();
    t.permanents()
        .filter(|o| o.kind == mtg_engine::object::ObjKind::Token && o.chars.name == card)
        .count()
}

/// "The exiled card" is the card this activation's cost exiled (CR 400.7j): once it has
/// left exile, its tokens are made from its last known information (CR 608.2h, 111.12), as
/// embalm's token is of the card that was its source (Sacred Cat; CR 113.7a, 702.128a).
#[test]
fn a_card_exiled_as_a_cost_is_copied_though_it_has_left_exile() {
    cr!("111.12", "400.7j", "608.2h");
    interp!("token-copy-of-a-card-the-cost-exiled");
    for (source, index, card, x, tokens) in [
        (Some("Dollhouse of Horrors"), 0, "Grizzly Bears", 0, 1),
        (Some("Back from the Brink"), 0, "Grizzly Bears", 0, 1),
        (Some("Tawnos, Solemn Survivor"), 1, "Grizzly Bears", 0, 1),
        (Some("Osgir, the Reconstructor"), 1, "Sol Ring", 1, 2),
        (None, 0, "Sacred Cat", 0, 1),
    ] {
        for gone in [false, true] {
            assert_eq!(
                copies_of_the_exiled_card(source, index, card, x, gone),
                tokens,
                "{source:?}, {card}, gone from exile: {gone}"
            );
        }
    }
}

/// Another activation copies only the card exiled for it, though the first one's is still
/// in exile: the ability isn't linked to itself in the sense of CR 607.2a.
#[test]
fn osgir_copies_only_the_card_exiled_for_that_activation() {
    cr!("400.7j");
    interp!("token-copy-of-a-card-the-cost-exiled");
    supported("Osgir, the Reconstructor");
    let mut t = TestGame::new(2);
    let osgir = t.battlefield(P0, "Osgir, the Reconstructor");
    for (card, x) in [("Sol Ring", 1), ("Mind Stone", 2)] {
        let c = t.graveyard(P0, card);
        add_mana(&mut t, P0, ManaType::C, x);
        t.answer(P0, DecisionKind::X, Answer::Number(i64::from(x)));
        t.answer_choose(P0, &[ob(c)]);
        t.activate(P0, osgir, 1, &[]).unwrap();
        t.resolve_all();
        t.g.untap(osgir);
    }
    assert!(t.in_exile("Sol Ring") && t.in_exile("Mind Stone"));
    assert_eq!(t.named_on_battlefield("Sol Ring").len(), 2);
    assert_eq!(t.named_on_battlefield("Mind Stone").len(), 2);
}

/// The same for "the exiled card's power", which is the card's as it last existed in the
/// graveyard: Tarmogoyf, the only card there, had power 1 (in exile it had 0, and back in
/// the graveyard it has 2 with Pull from Eternity).
#[test]
fn dread_defiler_uses_the_power_of_a_card_that_has_left_exile() {
    cr!("400.7j", "608.2h");
    interp!("exiled-card-power-as-it-last-existed-in-the-graveyard");
    ruling!(
        "Dread Defiler",
        "Use the card’s power as it last existed in your graveyard to determine how much life is lost."
    );
    supported("Dread Defiler");
    let mut t = TestGame::new(2);
    let defiler = t.battlefield(P0, "Dread Defiler");
    let goyf = t.graveyard(P0, "Tarmogoyf");
    add_mana(&mut t, P0, ManaType::C, 4);
    t.answer_choose(P0, &[ob(goyf)]);
    t.activate(P0, defiler, 0, &[Entity::Player(P1)]).unwrap();
    pull_from_eternity(&mut t, goyf);
    assert_eq!(t.pt(t.g.current(goyf)), (2, 3));
    t.resolve_all();
    assert_eq!(t.life(P1), 19, "{}", t.dump_log());
}

/// Other effects use a card their cost exiled in the same way: Vecna has the triggered
/// abilities of an Eye of Vecna that has left exile ("When ~ enters, you draw a card and you
/// lose 2 life."), and Holistic Wisdom ("... if it shares a card type with the card exiled
/// this way") looks at the card types of a card that has.
#[test]
fn other_effects_use_a_card_exiled_as_a_cost_that_has_left_exile() {
    cr!("400.7j", "608.2h");
    interp!("token-copy-of-a-card-the-cost-exiled");
    supported("The Book of Vile Darkness");
    let mut t = TestGame::new(2);
    let book = t.battlefield(P0, "The Book of Vile Darkness");
    let eye = t.battlefield(P0, "Eye of Vecna");
    t.battlefield(P0, "Hand of Vecna");
    t.library_top(P0, "Island");
    t.activate(P0, book, 0, &[]).unwrap();
    pull_from_eternity(&mut t, eye);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Vecna").len(), 1);
    assert_eq!((t.life(P0), t.hand_size(P0)), (18, 1), "{}", t.dump_log());

    supported("Holistic Wisdom");
    for (exiled, shares) in [("Hill Giant", true), ("Island", false)] {
        let mut t = TestGame::new(2);
        let wisdom = t.battlefield(P0, "Holistic Wisdom");
        let bears = t.graveyard(P0, "Grizzly Bears");
        let c = t.hand(P0, exiled);
        add_mana(&mut t, P0, ManaType::G, 2);
        t.answer_choose(P0, &[ob(c)]);
        t.activate(P0, wisdom, 0, &[ob(bears)]).unwrap();
        pull_from_eternity(&mut t, c);
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Grizzly Bears"), shares, "{exiled}");
    }
}
