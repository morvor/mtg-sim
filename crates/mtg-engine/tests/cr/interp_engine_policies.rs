//! Policies the engine applies where the rules leave something to players or to procedure,
//! and its known deviations (docs/interpretations/): automatic mana payment, the
//! optimistic list of castable spells, conceding, the simulation's turn and action
//! limits, loops the engine doesn't recognize, and scaled combat taxes that come to
//! {0}.

use mtg_engine::card::CardDef;
use mtg_engine::decision::{Action, Answer};
use mtg_engine::game::{GameConfig, GameResult};
use mtg_engine::mana::ManaCost;
use mtg_engine::object::{CastMethod, Characteristics, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::TypeLine;
use mtg_engine::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

#[test]
fn mana_is_paid_from_the_cheapest_least_flexible_sources() {
    cr!("601.2g", "601.2h", "605.3a");
    interp!("automatic-mana-payment");
    // {R}: a Mountain rather than a Volcanic Island.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let island = t.battlefield(P0, "Volcanic Island");
    let mountain = t.battlefield(P0, "Mountain");
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    assert!(tapped(&t, mountain));
    assert!(!tapped(&t, island));
    // {G}: a Forest rather than a creature's mana ability.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let elves = t.battlefield(P0, "Llanowar Elves");
    let forest = t.battlefield(P0, "Forest");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(bears).go();
    assert!(tapped(&t, forest));
    assert!(!tapped(&t, elves));
}

/// What a source costs comes before how many types of mana it makes: those are compared "among
/// equals".
#[test]
fn a_flexible_land_pays_rather_than_a_creature_or_a_sacrifice() {
    cr!("601.2g", "601.2h", "605.3a");
    interp!("automatic-mana-payment");
    for (card, x, lands, other) in [
        // {B}, and Blood Pet's "Sacrifice this creature: Add {B}."
        ("Disfigure", None, &["Orzhov Guildgate"][..], "Blood Pet"),
        ("Disfigure", None, &["Orzhov Guildgate"], "Lotus Petal"),
        // {G}, and a creature's {T}.
        (
            "Giant Growth",
            None,
            &["Golgari Guildgate"],
            "Llanowar Elves",
        ),
        // {X}{1}{B}, "Spend only black mana on X.": X is 1.
        (
            "Consume Spirit",
            Some(1),
            &["Swamp", "Wastes", "Orzhov Guildgate"],
            "Blood Pet",
        ),
        // {X}{2}{B}, "Spend only black and/or red mana on X.": black mana for the {B} and for X.
        (
            "Soul Burn",
            Some(1),
            &[
                "Rakdos Guildgate",
                "Rakdos Guildgate",
                "Mountain",
                "Mountain",
            ],
            "Blood Pet",
        ),
    ] {
        for other_first in [false, true] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            let bears = t.battlefield(P1, "Grizzly Bears");
            let mut names = lands.to_vec();
            names.insert(if other_first { 0 } else { lands.len() }, other);
            let mine: Vec<ObjectId> = names.iter().map(|n| t.battlefield(P0, n)).collect();
            let c = t.hand(P0, card);
            let b = t.cast(P0, c).target(bears);
            let b = match x {
                Some(x) => b.x(x),
                None => b,
            };
            b.go();
            for (o, name) in mine.iter().zip(&names) {
                assert!(t.on_battlefield(*o), "{card}: {name}");
                assert_eq!(tapped(&t, *o), *name != other, "{card}: {name}");
            }
        }
    }
}

/// No symbol takes the mana another needs, where that one then costs the player more than a
/// tapped land.
#[test]
fn a_payment_costs_no_more_than_tapped_lands_where_they_pay_for_it() {
    cr!("601.2g", "601.2h", "605.3a", "119.4");
    interp!("automatic-mana-payment");
    // Zealous Persecution ({W}{B}): Savannah's {W} and Scrubland's {B}, not Scrubland's {W} and
    // then {B} from the third permanent.
    for other in [
        "Blood Pet",
        "Lotus Petal",
        "Caves of Koilos",
        "Mana Confluence",
        "Phyrexian Altar",
        "Birds of Paradise",
    ] {
        let mut names = vec!["Scrubland", "Savannah", other];
        for _ in 0..names.len() {
            names.rotate_right(1);
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            let mine: Vec<ObjectId> = names.iter().map(|n| t.battlefield(P0, n)).collect();
            let c = t.hand(P0, "Zealous Persecution");
            t.cast(P0, c).go();
            for (o, name) in mine.iter().zip(&names) {
                assert!(t.on_battlefield(*o), "{names:?}: {name}");
                assert_eq!(tapped(&t, *o), *name != other, "{names:?}: {name}");
            }
            assert_eq!(t.life(P0), 20, "{names:?}");
        }
    }
    // Assassin's Trophy ({B}{G}) with one dual land: 1 damage for the other symbol, as Blood
    // Pet isn't sacrificed to save it.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let pet = t.battlefield(P0, "Blood Pet");
    t.battlefield(P0, "Llanowar Wastes");
    t.battlefield(P0, "Bayou");
    let target = t.battlefield(P1, "Grizzly Bears");
    let c = t.hand(P0, "Assassin's Trophy");
    t.cast(P0, c).target(target).go();
    assert!(t.on_battlefield(pet));
    assert_eq!(t.life(P0), 19);
    // Ajani, Sleeper Agent ({1}{G}{G/W/P}{W}): Elvish Mystic's {G}, not 1 damage from Caves of
    // Koilos.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let mystic = t.battlefield(P0, "Elvish Mystic");
    t.battlefield(P0, "Savannah");
    t.battlefield(P0, "Swamp");
    let caves = t.battlefield(P0, "Caves of Koilos");
    t.battlefield(P0, "Bayou");
    let c = t.hand(P0, "Ajani, Sleeper Agent");
    t.cast(P0, c).go();
    assert!(tapped(&t, mystic) && !tapped(&t, caves));
    assert_eq!(t.life(P0), 20);
}

/// No 2 life for a Phyrexian symbol where the permanents used pay for it too, at less life.
#[test]
fn no_life_is_paid_for_a_symbol_where_mana_pays_for_less() {
    cr!("107.4f", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    // {2/B}{W/P}{G/W}: Llanowar Wastes's {B} at 1 damage, Plains's {W} and Taiga's {G}, rather
    // than two mana for the first symbol and 2 life for the second.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for land in ["Taiga", "Plains", "Llanowar Wastes"] {
        t.battlefield(P0, land);
    }
    let sorcery = CardDef::custom(Characteristics {
        name: "Test Sorcery".into(),
        mana_cost: ManaCost::parse("{2/B}{W/P}{G/W}"),
        card_types: TypeLine::parse("Sorcery").card_types,
        ..Default::default()
    });
    let c = t.custom(P0, sorcery, Zone::Hand(P0));
    t.cast(P0, c).go();
    assert_eq!(t.life(P0), 19);
}

/// The same for random boards: with creatures and with what costs more added to lands that pay
/// for a spell, or with the latter added to permanents that do, none of it is used.
#[test]
fn what_costs_more_isnt_used_where_the_rest_pays() {
    cr!("601.2g", "601.2h", "605.3a");
    interp!("automatic-mana-payment");
    let lands = [
        "Plains",
        "Swamp",
        "Forest",
        "Mountain",
        "Wastes",
        "Scrubland",
        "Savannah",
        "Bayou",
        "Badlands",
        "Plateau",
        "Taiga",
        "Sol Ring",
    ];
    let creatures = ["Llanowar Elves", "Birds of Paradise", "Elvish Mystic"];
    let costly = [
        "Blood Pet",
        "Lotus Petal",
        "Caves of Koilos",
        "Llanowar Wastes",
        "Mana Confluence",
        "Ancient Tomb",
        "Phyrexian Altar",
    ];
    let spells = [
        // {1}{W}{B}{G}, {1}{G/W}{G/W}, {R/G}{R/G}{R/G}, {1}{B/P}
        "Siege Rhino",
        "Kitchen Finks",
        "Boggart Ram-Gang",
        "Vault Skirge",
        // {3}{B}{B}{B}, {1}{B}{B}{G}
        "Lich's Mastery",
        "Deathsprout",
        // {2/W}{2/B}{2/G}, {2/W}{2/W}{2/W}, {2/B}{2/B}{2/B}
        "Kin-Tree Severance",
        "Spectral Procession",
        "Beseech the Queen",
    ];
    let (mut by_lands, mut by_creatures) = (0, 0);
    for seed in 0..400 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let kind = rng.gen_range(0..spells.len());
        let spell = spells[kind];
        let mut all: Vec<&str> = Vec::new();
        for (from, n) in [(&lands[..], 2..6), (&creatures, 0..3), (&costly, 1..4)] {
            for _ in 0..rng.gen_range(n) {
                let at = rng.gen_range(0..=all.len());
                all.insert(at, from[rng.gen_range(0..from.len())]);
            }
        }
        // Whether it's cast with those permanents, the life left, and which are still there and
        // which are tapped.
        let pay = |names: &[&str]| {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            t.battlefield(P1, "Grizzly Bears");
            let mine: Vec<ObjectId> = names.iter().map(|n| t.battlefield(P0, n)).collect();
            let c = t.hand(P0, spell);
            let ok = t.cast(P0, c).try_go().is_ok();
            let there: Vec<bool> = mine.iter().map(|o| t.on_battlefield(*o)).collect();
            let tapped: Vec<bool> = mine.iter().map(|o| tapped(&t, *o)).collect();
            (ok, t.life(P0), there, tapped)
        };
        let paid_without = |out: &[&[&str]]| {
            let rest = all.iter().filter(|n| !out.iter().any(|o| o.contains(*n)));
            let (ok, life, ..) = pay(&rest.copied().collect::<Vec<&str>>());
            ok && life == 20
        };
        let lands_pay = paid_without(&[&creatures, &costly]);
        if !lands_pay && !paid_without(&[&costly]) {
            continue;
        }
        let (ok, life, there, tapped) = pay(&all);
        assert!(ok && life == 20, "{seed}: {spell} with {all:?}: {life}");
        // (A {2/C} symbol may be paid with a creature's mana rather than with two lands'.)
        let two_hybrid = kind >= 6;
        for (i, name) in all.iter().enumerate() {
            let spared = !tapped[i] || !creatures.contains(name) || !lands_pay || two_hybrid;
            assert!(there[i] && spared, "{seed}: {spell} with {all:?}: {name}");
        }
        *(if lands_pay {
            &mut by_lands
        } else {
            &mut by_creatures
        }) += 1;
    }
    assert!(
        by_lands > 40 && by_creatures > 40,
        "{by_lands}, {by_creatures}"
    );
}

#[test]
fn a_spell_whose_reduction_depends_on_its_targets_is_listed_as_castable() {
    cr!("601.2f", "734.1");
    interp!("castability-is-optimistic");
    // Roadside Blowout ({2}{U}, "Return target creature or Vehicle an opponent controls to
    // its owner's hand") "costs {2} less to cast if it targets a permanent with mana value
    // 1". With one Island it's listed only if there's such a permanent to target; casting it
    // at another creature fails and is reversed.
    for one in [false, true] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        if one {
            t.battlefield(P1, "Llanowar Elves");
        }
        // Not legal targets.
        t.battlefield(P0, "Llanowar Elves");
        t.battlefield(P1, "Sol Ring");
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, "Island", 1);
        let blowout = t.hand(P0, "Roadside Blowout");
        let cast = Action::Cast {
            card: blowout,
            method: CastMethod::Normal,
        };
        assert_eq!(t.g.legal_actions(P0).contains(&cast), one);
        assert!(t.cast(P0, blowout).target(giant).try_go().is_err());
        assert!(t.in_hand(P0, "Roadside Blowout"));
        assert!(t.on_battlefield(giant));
    }
}

#[test]
fn a_player_concedes_by_answering_a_priority_decision() {
    cr!("104.3a");
    interp!("concede-with-priority");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    // Concession isn't among the engine's listed actions, but it's accepted with priority.
    assert!(!t.g.legal_actions(P0).contains(&Action::Concede));
    t.answer(P0, DecisionKind::Priority, Answer::Action(Action::Concede));
    t.g.advance();
    assert!(t.has_lost(P0));
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P1])));
}

#[test]
fn a_game_past_the_turn_or_action_limit_is_a_draw() {
    cr!("104.4a");
    interp!("simulation-limits");
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            max_turns: 3,
            ..GameConfig::default()
        },
    );
    assert_eq!(t.g.run(), GameResult::Draw);
    assert!(t.g.turn.number > 3);
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            max_actions: 40,
            ..GameConfig::default()
        },
    );
    assert_eq!(t.g.run(), GameResult::Draw);
    assert!(t.g.actions_taken > 40);
}

#[test]
fn a_loop_that_grows_the_game_state_runs_until_the_action_limit() {
    cr!("104.4b", "733.6");
    interp!("growing-loops-run-to-the-limit");
    // Two Charismatic Conquerors on each side ("Whenever an artifact or creature an
    // opponent controls enters untapped, they may tap that permanent. If they don't, you
    // create a 1/1 white Vampire creature token with lifelink."): only one trigger per
    // entering token can tap it, so each token makes another for the other side, without
    // end. The state never repeats (there are more tokens each time), so the engine never
    // recognizes the loop: the game is a draw only when it reaches the action limit.
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            max_actions: 300,
            ..GameConfig::default()
        },
    );
    for p in [P0, P1] {
        t.battlefield(p, "Charismatic Conqueror");
        t.battlefield(p, "Charismatic Conqueror");
    }
    t.set_step(P0, Step::PrecombatMain);
    t.enter(P1, "Grizzly Bears");
    assert_eq!(t.g.run(), GameResult::Draw);
    assert!(t.g.actions_taken > 300, "ended by the action limit");
    assert!(t.named_on_battlefield("Vampire Token").len() > 10);
}

#[test]
fn a_scaled_attack_tax_that_comes_to_nothing_is_still_a_cost() {
    cr!("508.1d", "508.1h", "118.5");
    interp!("combat-tax-of-zero-is-a-cost");
    // Collective Restraint with no basic land types among P1's lands: X = 0, so the tax
    // is {0}. That's still a cost to attack (CR 118.5), so Bloodrock Cyclops ("attacks
    // each combat if able") doesn't have to attack (CR 508.1d).
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Collective Restraint");
    let cyclops = t.battlefield(P0, "Bloodrock Cyclops");
    t.set_step(P0, Step::BeginningOfCombat);
    t.advance_to(P0, Step::DeclareAttackers);
    assert!(!t.g.is_attacking(cyclops));
    // It still may attack, paying {0} (P0 has no mana at all).
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Collective Restraint");
    let cyclops = t.battlefield(P0, "Bloodrock Cyclops");
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(cyclops, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    assert!(t.g.is_attacking(cyclops));
    // With a Forest, X = 1: the Cyclops doesn't have to attack either.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Collective Restraint");
    t.battlefield(P1, "Forest");
    let cyclops = t.battlefield(P0, "Bloodrock Cyclops");
    t.lands(P0, "Mountain", 1);
    t.set_step(P0, Step::BeginningOfCombat);
    t.advance_to(P0, Step::DeclareAttackers);
    assert!(!t.g.is_attacking(cyclops));
}
