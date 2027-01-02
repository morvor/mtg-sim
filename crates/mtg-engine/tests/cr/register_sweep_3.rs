//! Readings registered, and plain bugs fixed, by work item register-sweep-3 (Dec 3): mana
//! spent only as though it were colorless against other permissions to spend mana as
//! though it were another type (`only-as-colorless-before-other-spend-permissions`),
//! "this turn" delayed triggered abilities in the cleanup step
//! (`this-turn-delayed-triggers-end-with-until-end-of-turn-effects`), where Hardened Scales'
//! one more counter goes when several players put counters on an entering creature
//! (`entering-counter-addition-goes-to-the-controllers-part`), and CR 800.4i's "last turn"
//! of a player who has left the game.

use super::r800_common::*;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::mana::{find_payment, Mana, ManaCost, ManaType, SpendContext, SpendRules};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The index, among `card`'s activated abilities, of the one whose text contains `s`.
fn activated_index(t: &mut TestGame, card: ObjectId, s: &str) -> usize {
    t.g.recompute();
    t.g.obj(card)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
        .position(|a| a.text.contains(s))
        .unwrap_or_else(|| panic!("no activated ability with {s:?}"))
}

#[test]
fn celestial_dawns_other_mana_is_spent_only_as_colorless_whatever_other_permissions_there_are() {
    cr!("609.4", "609.4a", "609.4b");
    interp!("only-as-colorless-before-other-spend-permissions");
    ruling!(
        "Celestial Dawn",
        "Mana produced by spells you control and nonland permanents you control isn't affected by Celestial Dawn."
    );
    ruling!(
        "Mycosynth Lattice",
        "ability lets players spend even colorless mana as though it had a color"
    );
    // Celestial Dawn: "You may spend white mana as though it were mana of any color. You
    // may spend other mana only as though it were colorless mana." Quicksilver Elemental:
    // "You may spend blue mana as though it were mana of any color to pay the activation
    // costs of this creature's abilities." Mycosynth Lattice: "Players may spend mana as
    // though it were mana of any color."
    for lattice in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Celestial Dawn");
        if lattice {
            t.battlefield(P0, "Mycosynth Lattice");
        }
        let qe = t.battlefield(P0, "Quicksilver Elemental");
        let dragon = t.battlefield(P1, "Shivan Dragon");
        // Its {U} ability, paid with a Plains (white mana as though any color), gives it
        // Shivan Dragon's "{R}: This creature gets +1/+0 until end of turn."
        t.lands(P0, "Plains", 1);
        t.activate(P0, qe, 0, &[Entity::Object(dragon)]).unwrap();
        t.resolve_all();
        // Mox Sapphire's {U}: mana of a nonland permanent, still blue, which Celestial
        // Dawn lets be spent only as though it were colorless.
        let mox = t.battlefield(P0, "Mox Sapphire");
        let i = activated_index(&mut t, qe, "{R}");
        let r = t.activate(P0, qe, i, &[]);
        // Neither Quicksilver Elemental's permission for blue mana nor Mycosynth Lattice's
        // for any mana reaches mana spent only as though it were colorless.
        assert!(r.is_err(), "lattice: {lattice}");
        assert!(!t.obj_now(mox).tapped);
        // Nor colorless mana (Sol Ring's {C}{C}), itself "other mana".
        t.battlefield(P0, "Sol Ring");
        assert!(t.activate(P0, qe, i, &[]).is_err(), "lattice: {lattice}");
        // White mana pays {R}, by Celestial Dawn itself.
        t.lands(P0, "Plains", 1);
        t.activate(P0, qe, i, &[]).unwrap();
        t.resolve_all();
        t.g.recompute();
        assert_eq!(t.pt(qe), (4, 4));
        // The other mana still pays generic mana: Hill Giant's {3}{R} with one more Plains.
        t.lands(P0, "Plains", 1);
        let giant = t.hand(P0, "Hill Giant");
        t.cast(P0, giant).go();
        assert!(t.obj_now(mox).tapped);
    }
}

#[test]
fn the_pool_payment_reads_mana_spent_only_as_colorless_as_the_planner_does() {
    cr!("609.4a", "609.4b");
    interp!("only-as-colorless-before-other-spend-permissions");
    // Celestial Dawn's rules: every mana but white only as though colorless.
    let dawn = SpendRules {
        colorless_only: vec![
            ManaType::U,
            ManaType::B,
            ManaType::R,
            ManaType::G,
            ManaType::C,
        ],
        ..Default::default()
    };
    let blue = vec![Mana::new(ManaType::U)];
    let red = ManaCost::parse("{R}").unwrap();
    // A permission for blue mana (Quicksilver Elemental's) doesn't reach it: before
    // register-sweep-3 the pool's payment let it pay {R}, though the planner, which every
    // payment the engine offers goes through, didn't.
    let blue_any = SpendContext {
        any_color: vec![ManaType::U],
        rules: dawn.clone(),
        ..Default::default()
    };
    assert!(find_payment(&blue, &red, &blue_any, 0).is_none());
    assert!(find_payment(&blue, &ManaCost::parse("{1}").unwrap(), &blue_any, 0).is_some());
    // Nor does a permission for any mana (Mycosynth Lattice's).
    let any = SpendContext {
        any_color: ManaType::ALL.to_vec(),
        rules: dawn,
        ..Default::default()
    };
    assert!(find_payment(&blue, &red, &any, 0).is_none());
    let colorless = vec![Mana::new(ManaType::C)];
    assert!(find_payment(&colorless, &red, &any, 0).is_none());
    let white = vec![Mana::new(ManaType::W)];
    assert!(find_payment(&white, &red, &any, 0).is_some());
}

#[test]
fn a_this_turn_delayed_trigger_sees_a_creature_die_in_cleanup_once_its_pump_ends() {
    cr!("514.2", "514.3a", "603.7b", "704.5f");
    interp!("this-turn-delayed-triggers-end-with-until-end-of-turn-effects");
    // Graceful Reprieve: "When target creature dies this turn, return that card to the
    // battlefield under its owner's control."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Plains", 2);
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Swamp", 4);
    let reprieve = t.hand(P0, "Graceful Reprieve");
    t.cast(P0, reprieve).target(bears).go();
    t.resolve();
    // Giant Growth (+3/+3 until end of turn), then two -1/-1 counters: a 3/3 that is 0/0
    // once the pump ends in the cleanup step (CR 514.2) and dies there (514.3a).
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(bears).go();
    t.resolve();
    let zenith = t.hand(P0, "Black Sun's Zenith");
    t.cast(P0, zenith).x(2).go();
    t.resolve();
    assert_eq!(t.pt(bears), (3, 3));
    assert!(t.g.run_until(20_000, |g| g.turn.active == P1));
    // The delayed ability isn't one of the "this turn" effects that ended: it lasts through
    // the cleanup step and returns the Bears.
    assert!(!t.in_graveyard(P0, "Grizzly Bears"), "{}", t.dump_log());
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn an_until_end_of_turn_whenever_ability_sees_a_creature_die_in_cleanup() {
    cr!("514.2", "514.3a", "603.7", "704.5f");
    interp!("until-end-of-turn-whenever-abilities-last-the-turn");
    // Infested Thrinax: "When this creature enters, until end of turn, whenever a nontoken
    // creature you control dies, create a number of 1/1 green Saproling creature tokens equal
    // to that creature's power."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let rancor = t.battlefield(P0, "Rancor");
    assert!(t.g.attach(rancor, bears.into()));
    t.enter(P0, "Infested Thrinax");
    t.settle();
    t.resolve_all();
    // Rancor (+2/+0), Giant Growth and two -1/-1 counters: a 5/3 that becomes a 2/0 as Giant
    // Growth ends.
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(bears).go();
    t.resolve();
    t.g.put_counters(
        Entity::Object(bears),
        "-1/-1",
        2,
        mtg_engine::event_causes::CounterPut::rule(P0),
    );
    t.settle();
    assert_eq!(t.pt(bears), (5, 3));
    assert!(t.g.run_until(20_000, |g| g.turn.active == P1));
    assert!(t.in_graveyard(P0, "Grizzly Bears"), "{}", t.dump_log());
    assert_eq!(
        t.named_on_battlefield("Saproling Token").len(),
        2,
        "{}",
        t.dump_log()
    );
    // It's over with the turn.
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.destroy(giant, None);
    t.settle();
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Saproling Token").len(),
        2,
        "{}",
        t.dump_log()
    );
}

#[test]
fn a_this_turn_delayed_trigger_doesnt_outlast_the_turn() {
    cr!("603.7b", "514.3a");
    interp!("this-turn-delayed-triggers-end-with-until-end-of-turn-effects");
    // Graceful Reprieve's target lives through the turn and dies in the next.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Plains", 2);
    let reprieve = t.hand(P0, "Graceful Reprieve");
    t.cast(P0, reprieve).target(bears).go();
    t.resolve();
    t.advance_to(P1, Step::Upkeep);
    t.g.destroy(bears, None);
    t.settle();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
}

#[test]
fn hardened_scales_adds_its_counter_to_the_part_the_creatures_controller_chooses() {
    cr!("614.5", "616.1", "616.1e", "122.6a", "702.104a");
    interp!("entering-counter-addition-goes-to-the-controllers-part");
    interp!("entering-counter-modifiers-after-enters-with");
    ruling!(
        "Hardened Scales",
        "you choose the order to apply those effects, no matter who controls the sources of those effects"
    );
    ruling!(
        "Fanatic of Xenagos",
        "the player chosen to pay tribute puts those counters on it, not the creature"
    );
    ruling!(
        "Vorinclex, Monstrous Raider",
        "cares deeply about who is putting the counters on the permanent or player"
    );
    // P1's Vorinclex, Monstrous Raider halves the counters P0 puts (Master Biomancer's
    // two) and doubles those P1 puts (tribute 1). P0's Hardened Scales adds one counter in
    // all, to P0's part or to P1's, before or after the halving, as P0 chooses: P0's part is
    // 2 halved, plus one = 2, or 2 plus one, halved = 1, and P1's 1 doubled = 2; or P0's is
    // 2 halved = 1, and P1's 1 plus one, doubled = 4.
    for (scales_first, part, expected) in
        [(false, P0, 4), (true, P0, 3), (false, P1, 5), (true, P1, 5)]
    {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Hardened Scales");
        t.battlefield(P0, "Master Biomancer");
        t.battlefield(P1, "Vorinclex, Monstrous Raider");
        // P1 pays tribute; P0 applies both "enters with" effects, then Hardened Scales or
        // Vorinclex's halving of P0's part. (Hardened Scales applied between them:
        // `r616_002_entering_counter_modifiers.rs`.)
        t.answer_yes(P1, true);
        t.answer(P0, DecisionKind::Replacement, Answer::Index(0));
        t.answer(P0, DecisionKind::Replacement, Answer::Index(0));
        t.answer(
            P0,
            DecisionKind::Replacement,
            Answer::Index(if scales_first { 0 } else { 1 }),
        );
        // (The opponent chosen for the tribute, then the part.)
        t.answer_choose(P0, &[Entity::Player(P1)]);
        t.answer_choose(P0, &[Entity::Player(part)]);
        t.lands(P0, "Mountain", 1);
        t.lands(P0, "Forest", 2);
        let f = t.hand(P0, "Fanatic of Xenagos");
        t.cast(P0, f).go();
        t.resolve_all();
        let f = t.named_on_battlefield("Fanatic of Xenagos")[0];
        assert_eq!(
            last_entity_candidates(&t, P0),
            [Entity::Player(P0), Entity::Player(P1)]
        );
        assert_eq!(t.counters(f, "+1/+1"), expected, "{}", t.dump_log());
        let choices: Vec<Vec<String>> = t
            .asked()
            .iter()
            .filter_map(|(p, d)| match d {
                Decision::ChooseReplacement { options } if *p == P0 => Some(options.clone()),
                _ => None,
            })
            .collect();
        // Once both parts are there: Hardened Scales and the halving, for P0's part, and
        // the doubling, for P1's.
        let all = &choices[2];
        assert_eq!(all.len(), 3, "{choices:?}");
        assert!(all[0].starts_with("Hardened Scales"), "{choices:?}");
        assert!(all[1].contains("half that many"), "{choices:?}");
        assert!(all[2].contains("twice that many"), "{choices:?}");
        // Hardened Scales isn't offered again once it's applied.
        let again = choices[3..]
            .iter()
            .any(|o| o.iter().any(|x| x.starts_with("Hardened Scales")));
        assert_eq!(again, !scales_first, "{choices:?}");
    }
}

/// Whether casting `card` is among `p`'s legal actions.
fn offered(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    let card = t.g.current(card);
    t.g.legal_actions(p).contains(&Action::Cast {
        card,
        method: CastMethod::Normal,
    })
}

#[test]
fn a_departed_players_last_turn_can_be_found_only_until_their_next_turn_would_have_begun() {
    cr!("800.4i", "800.4k");
    // Avenge: "This spell costs {2} less to cast if a player attacked you during their
    // last turn." P0 has four Plains: it can be cast only with the reduction.
    // P1 attacks P0 in P1's turn, then leaves the game in P2's turn. In P0's next turn
    // P1's last turn can still be found; P1's next turn would have begun before P2's
    // following turn, so in P0's turn after that it can't.
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    t.lands(P0, "Plains", 4);
    let avenge = t.hand(P0, "Avenge");
    let giant = t.battlefield(P1, "Hill Giant");
    to_turn_of(&mut t, P1);
    to_step(&mut t, P1, Step::PrecombatMain);
    t.attack(&[(giant, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 17);
    to_turn_of(&mut t, P2);
    concede(&mut t, P1);
    to_turn_of(&mut t, P0);
    to_step(&mut t, P0, Step::PrecombatMain);
    assert!(
        offered(&mut t, P0, avenge),
        "P1's last turn, before their next would have begun"
    );
    // P1's turn would have begun after P0's: as P2's turn begins.
    to_turn_of(&mut t, P2);
    to_turn_of(&mut t, P0);
    to_step(&mut t, P0, Step::PrecombatMain);
    assert!(
        !offered(&mut t, P0, avenge),
        "P1's next turn would have begun: P1's last turn can't be found"
    );
}

#[test]
fn celestial_dawn_beats_a_permission_to_cast_with_mana_of_any_color() {
    cr!("101.2", "609.4", "609.4b");
    interp!("only-as-colorless-before-other-spend-permissions");
    // Oath of Nissa: "You may spend mana as though it were mana of any color to cast
    // planeswalker spells." Chandra Nalaar costs {3}{R}{R}.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Celestial Dawn");
    t.battlefield(P0, "Oath of Nissa");
    for mox in [
        "Mox Sapphire",
        "Mox Emerald",
        "Mox Jet",
        "Mox Ruby",
        "Mox Sapphire",
    ] {
        t.battlefield(P0, mox);
    }
    let chandra = t.hand(P0, "Chandra Nalaar");
    assert!(t.cast(P0, chandra).try_go().is_err());
    // White mana pays the two {R}, by Celestial Dawn itself.
    t.lands(P0, "Island", 2);
    let chandra = t.g.current(chandra);
    t.cast(P0, chandra).go();

    // Hostage Taker: "you may cast that card for as long as it remains exiled, and mana of
    // any type can be spent to cast that spell." Grizzly Bears costs {1}{G}.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Celestial Dawn");
    t.battlefield(P0, "Mox Sapphire");
    t.battlefield(P0, "Mox Emerald");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.enter(P0, "Hostage Taker");
    t.settle();
    t.resolve_all();
    let bears = t.g.current(bears);
    assert_eq!(t.g.obj(bears).zone, mtg_engine::object::Zone::Exile);
    assert!(t.cast(P0, bears).try_go().is_err());
    t.lands(P0, "Island", 1);
    let bears = t.g.current(bears);
    t.cast(P0, bears).go();
}

#[test]
fn celestial_dawn_beats_north_stars_permission_for_one_spell() {
    cr!("101.2", "609.4", "609.4b");
    interp!("only-as-colorless-before-other-spend-permissions");
    // North Star: "For one spell this turn, you may spend mana as though it were mana of
    // any type to pay that spell's mana cost."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Celestial Dawn");
    let star = t.battlefield(P0, "North Star");
    t.lands(P0, "Plains", 4);
    t.activate(P0, star, 0, &[]).unwrap();
    t.resolve_all();
    // Mox Emerald's {G} can be spent only as though it were colorless: it can't pay Shock's
    // {R}, and the permission isn't offered for it.
    t.battlefield(P0, "Mox Emerald");
    let shock = t.hand(P0, "Shock");
    assert!(!offered(&mut t, P0, shock));
    assert!(t.cast(P0, shock).target(P1).try_go().is_err());
    // White mana pays {R}, by Celestial Dawn itself; and with the permission, mana of any
    // type pays Spatial Contortion's {C} ({1}{C}).
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Plains", 1);
    let contortion = t.hand(P0, "Spatial Contortion");
    t.cast(P0, contortion).target(bears).go();
    let shock = t.g.current(shock);
    t.lands(P0, "Plains", 1);
    t.cast(P0, shock).target(P1).go();
}
