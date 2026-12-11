//! Determining the total cost (CR 601.2f, 118.7): increases, reductions, their order, and
//! effects that directly affect the total cost.

use crate::helpers::*;
use mtg_costs_ref::*;
use mtg_data::{cr, cr_example, ruling};

fn thalia() -> Permanent {
    oracle(
        "Thalia, Guardian of Thraben",
        "Noncreature spells cost {1} more to cast.",
    );
    let scope = SpellScope {
        spell: Filter::not_types(&[CardType::Creature]),
        ..SpellScope::default()
    };
    let mut p = static_perm(
        60,
        P1,
        "Thalia, Guardian of Thraben",
        &[CardType::Creature],
        CostEffect::spells(scope, more(1)),
    );
    p.colors = vec![Color::W];
    p
}

fn electromancer(id: u32, owner: PlayerId) -> Permanent {
    oracle(
        "Goblin Electromancer",
        "Instant and sorcery spells you cast cost {1} less to cast.",
    );
    let scope = SpellScope {
        spell: Filter::types(&[CardType::Instant, CardType::Sorcery]).yours(),
        ..SpellScope::default()
    };
    static_perm(
        id,
        owner,
        "Goblin Electromancer",
        &[CardType::Creature],
        CostEffect::spells(scope, less(1)),
    )
}

fn helm(id: u32) -> Permanent {
    oracle("Helm of Awakening", "Spells cost {1} less to cast.");
    static_perm(
        id,
        P1,
        "Helm of Awakening",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), less(1)),
    )
}

fn bolt() -> Card {
    card(1, "Lightning Bolt", "{R}", &[CardType::Instant])
}

/// "you pay {B}, not {1}{B}": the total cost is locked in before the Familiar is sacrificed.
#[test]
fn altars_reap_example_of_601_2h() {
    cr_example!("601.2h", "you pay {B}, not {1}{B}");
    cr!("601.2f", "601.2h");
    oracle(
        "Altar's Reap",
        "As an additional cost to cast this spell, sacrifice a creature.",
    );
    oracle(
        "Thunderscape Familiar",
        "Black spells and green spells you cast cost {1} less to cast.",
    );
    ruling!("Thunderscape Familiar", "If this card is sacrificed to pay part of a spell's cost, the cost reduction still applies.");
    ruling!(
        "Altar's Reap",
        "You must sacrifice exactly one creature to cast this spell"
    );
    let mut g = Game::two_player();
    let fam_scope = SpellScope {
        spell: Filter::colors(&[Color::B, Color::G]).yours(),
        ..SpellScope::default()
    };
    let mut fam = static_perm(
        20,
        P0,
        "Thunderscape Familiar",
        &[CardType::Creature],
        CostEffect::spells(fam_scope, less(1)),
    );
    fam.colors = vec![Color::R];
    g.add_permanent(fam);
    lands(&mut g, P0, 10, &[ManaType::B]);
    let mut reap = card(1, "Altar's Reap", "{1}{B}", &[CardType::Instant]);
    reap.additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::Sacrifice {
                filter: Filter::types(&[CardType::Creature]),
                count: 1,
            },
        )));
    put_in_hand(&mut g, reap);
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{B}");
    assert_eq!(out.payment.shape.sacrificed, vec![ObjId(20)]);
    assert_eq!(out.payment.shape.spent_types(), vec![ManaType::B]);
    assert_eq!(out.mana_value, 2);
    // Without a creature to sacrifice, it can't be cast.
    let mut g2 = g.clone();
    g2.battlefield.retain(|p| p.id != ObjId(20));
    lands(&mut g2, P0, 11, &[ManaType::B]);
    assert_eq!(
        cast(&g2, P0, ObjId(1), &ann(), &mut Policy::First).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
}

#[test]
fn thunderscape_familiar_reduces_once_and_only_generic() {
    ruling!(
        "Thunderscape Familiar",
        "If a spell is both black and green, you pay {1} less, not {2} less."
    );
    ruling!(
        "Thunderscape Familiar",
        "Can never affect the colored part of the cost."
    );
    ruling!(
        "Thunderscape Familiar",
        "This can lower the cost to zero, but not below zero."
    );
    ruling!("Thunderscape Familiar", "The effect is cumulative.");
    cr!("118.7a", "601.2f");
    let mut g = Game::two_player();
    let fam_scope = SpellScope {
        spell: Filter::colors(&[Color::B, Color::G]).yours(),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        20,
        P0,
        "Thunderscape Familiar",
        &[CardType::Creature],
        CostEffect::spells(fam_scope.clone(), less(1)),
    ));
    let bg = card(1, "Golgari Thing", "{2}{B}{G}", &[CardType::Sorcery]);
    assert_eq!(mana_str(&g, &bg, Zone::Hand, &ann()), "{1}{B}{G}");
    let bb = card(2, "Black Thing", "{B}{B}", &[CardType::Sorcery]);
    assert_eq!(mana_str(&g, &bb, Zone::Hand, &ann()), "{B}{B}");
    let one = card(3, "Cheap Thing", "{1}{B}", &[CardType::Sorcery]);
    g.add_permanent(static_perm(
        21,
        P0,
        "Thunderscape Familiar",
        &[CardType::Creature],
        CostEffect::spells(fam_scope, less(1)),
    ));
    assert_eq!(mana_str(&g, &one, Zone::Hand, &ann()), "{B}");
    assert_eq!(mana_str(&g, &bg, Zone::Hand, &ann()), "{B}{G}");
}

/// Increases apply before reductions: Thalia's {1} is reduced by the Electromancer, so a
/// {R} instant costs {R}; reductions first would leave {1}{R}.
#[test]
fn increases_before_reductions_thalia_and_electromancer() {
    cr!("601.2f", "118.7a");
    ruling!(
        "Thalia, Guardian of Thraben",
        "add any cost increases, then apply any cost reductions"
    );
    ruling!(
        "Thalia, Guardian of Thraben",
        "Thalia's ability affects each spell that's not a creature spell, including your own."
    );
    ruling!(
        "Goblin Electromancer",
        "Goblin Electromancer's effect reduces only generic mana in the spell's total cost."
    );
    ruling!(
        "Goblin Electromancer",
        "The mana value of the spell remains unchanged"
    );
    let mut g = Game::two_player();
    g.add_permanent(thalia());
    let b = bolt();
    assert_eq!(mana_str(&g, &b, Zone::Hand, &ann()), "{1}{R}");
    g.add_permanent(electromancer(61, P0));
    let out = total(&g, &b, Zone::Hand, &ann());
    assert_eq!(out.total.mana.to_string(), "{R}");
    assert_eq!(out.mana_value, 1);
    // Creature spells aren't affected by Thalia.
    let bear = card(2, "Bear", "{1}{G}", &[CardType::Creature]);
    assert_eq!(mana_str(&g, &bear, Zone::Hand, &ann()), "{1}{G}");
}

#[test]
fn two_electromancers() {
    ruling!("Goblin Electromancer", "Two Goblin Electromancers will make instant and sorcery spells you cast cost {2} less to cast");
    cr!("601.2f");
    let mut g = Game::two_player();
    g.add_permanent(electromancer(61, P0));
    g.add_permanent(electromancer(62, P0));
    let c = card(1, "Divination", "{2}{U}", &[CardType::Sorcery]);
    assert_eq!(mana_str(&g, &c, Zone::Hand, &ann()), "{U}");
    // An opponent's spells aren't reduced.
    let mut opp = card(2, "Divination", "{2}{U}", &[CardType::Sorcery]);
    opp.owner = P1;
    assert_eq!(mana_str(&g, &opp, Zone::Hand, &ann()), "{2}{U}");
}

#[test]
fn sphere_of_resistance_affects_everyone() {
    oracle("Sphere of Resistance", "Spells cost {1} more to cast.");
    ruling!(
        "Sphere of Resistance",
        "It affects all players, including you."
    );
    cr!("601.2f");
    let mut g = Game::two_player();
    g.add_permanent(static_perm(
        60,
        P0,
        "Sphere of Resistance",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), more(1)),
    ));
    let mine = bolt();
    let mut theirs = bolt();
    theirs.owner = P1;
    assert_eq!(mana_str(&g, &mine, Zone::Hand, &ann()), "{1}{R}");
    assert_eq!(mana_str(&g, &theirs, Zone::Hand, &ann()), "{1}{R}");
}

fn defense_grid(id: u32, owner: PlayerId) -> Permanent {
    oracle(
        "Defense Grid",
        "Each spell costs {3} more to cast except during its controller's turn.",
    );
    let scope = SpellScope {
        not_casters_turn: true,
        ..SpellScope::default()
    };
    static_perm(
        id,
        owner,
        "Defense Grid",
        &[CardType::Artifact],
        CostEffect::spells(scope, more(3)),
    )
}

#[test]
fn defense_grid_and_sapphire_medallion() {
    ruling!("Defense Grid", "The additional cost can be reduced by effects that reduce costs, such as Sapphire Medallion.");
    oracle(
        "Sapphire Medallion",
        "Blue spells you cast cost {1} less to cast.",
    );
    ruling!(
        "Sapphire Medallion",
        "apply those increases before applying cost reductions"
    );
    cr!("601.2f");
    let mut g = Game::two_player();
    g.add_permanent(defense_grid(60, P0));
    let mut counter = card(1, "Counterspell", "{U}{U}", &[CardType::Instant]);
    counter.owner = P1;
    // Player 0's turn: player 1 pays {3} more.
    assert_eq!(mana_str(&g, &counter, Zone::Hand, &ann()), "{3}{U}{U}");
    let scope = SpellScope {
        spell: Filter::colors(&[Color::U]).yours(),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        61,
        P1,
        "Sapphire Medallion",
        &[CardType::Artifact],
        CostEffect::spells(scope, less(1)),
    ));
    assert_eq!(mana_str(&g, &counter, Zone::Hand, &ann()), "{2}{U}{U}");
    // On player 1's own turn, no increase.
    g.active_players = vec![P1];
    assert_eq!(mana_str(&g, &counter, Zone::Hand, &ann()), "{U}{U}");
}

#[test]
fn defense_grid_in_two_headed_giant() {
    ruling!(
        "Defense Grid",
        "In Two-Headed Giant, spells don't cost extra on your own turn."
    );
    cr!("805.4", "805.4a");
    let mut g = Game::two_player();
    g.players.push(Player::new(2, 30));
    g.players.push(Player::new(3, 30));
    // Players 0 and 2 are a team taking their turn together.
    g.active_players = vec![P0, PlayerId(2)];
    g.add_permanent(defense_grid(60, PlayerId(3)));
    let mut teammate = bolt();
    teammate.owner = PlayerId(2);
    assert_eq!(mana_str(&g, &teammate, Zone::Hand, &ann()), "{R}");
    let mut opponent = bolt();
    opponent.owner = P1;
    assert_eq!(mana_str(&g, &opponent, Zone::Hand, &ann()), "{3}{R}");
}

#[test]
fn lodestone_golem() {
    oracle(
        "Lodestone Golem",
        "Nonartifact spells cost {1} more to cast.",
    );
    ruling!(
        "Lodestone Golem",
        "effects that increase the cost are applied before effects that reduce the cost"
    );
    ruling!("Lodestone Golem", "The extra mana also doesn't change how many times you kicked the spell or what the value of X is");
    ruling!(
        "Lodestone Golem",
        "The ability affects each spell that's not an artifact spell, including your own."
    );
    cr!("601.2f", "107.3a");
    let mut g = Game::two_player();
    let scope = SpellScope {
        spell: Filter::not_types(&[CardType::Artifact]),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        60,
        P0,
        "Lodestone Golem",
        &[CardType::Artifact, CardType::Creature],
        CostEffect::spells(scope, more(1)),
    ));
    let fireball = card(1, "Fireball", "{X}{R}", &[CardType::Sorcery]);
    let out = total(&g, &fireball, Zone::Hand, &ann_x(3));
    assert_eq!(out.total.mana.to_string(), "{4}{R}");
    assert_eq!(out.mana_value, 4);
    let mut kavu = card(2, "Kavu Titan", "{1}{G}", &[CardType::Creature]);
    kavu.additional_costs
        .push(AddCostDef::kicker(CostSpec::mana(mc("{2}{G}"))));
    let kicked = Announcement {
        additional: vec![1],
        ..ann()
    };
    assert_eq!(mana_str(&g, &kavu, Zone::Hand, &kicked), "{4}{G}{G}");
    // Lodestone's increase applies before a reduction.
    g.add_permanent(helm(61));
    assert_eq!(mana_str(&g, &bolt(), Zone::Hand, &ann()), "{R}");
    // Artifact spells are unaffected (only Helm applies).
    let chalice = card(3, "Everflowing Chalice", "{0}", &[CardType::Artifact]);
    assert_eq!(mana_str(&g, &chalice, Zone::Hand, &ann()), "{0}");
}

#[test]
fn helm_of_awakening() {
    ruling!("Helm of Awakening", "The effect is cumulative.");
    ruling!(
        "Helm of Awakening",
        "This can lower the cost to zero, but not below zero."
    );
    ruling!(
        "Helm of Awakening",
        "Can never affect the colored part of the cost."
    );
    ruling!(
        "Helm of Awakening",
        "The lower cost is not optional like with some other cost reducers."
    );
    ruling!("Helm of Awakening", "The generic X cost is still considered generic even if there is a requirement that a specific color be used for it.");
    cr!("601.2f", "118.7a");
    let mut g = Game::two_player();
    g.add_permanent(helm(60));
    g.add_permanent(helm(61));
    let c = card(1, "Thing", "{1}{U}{U}", &[CardType::Sorcery]);
    let out = total(&g, &c, Zone::Hand, &ann());
    assert_eq!(out.total.mana.to_string(), "{U}{U}");
    // Not optional: no decision was asked.
    assert!(out.trace.is_empty());
    // Consume Spirit's X is generic though it must be paid with black mana.
    oracle("Consume Spirit", "Spend only black mana on X.");
    let mut consume = card(2, "Consume Spirit", "{X}{1}{B}", &[CardType::Sorcery]);
    consume.x_colors = Some(vec![Color::B]);
    let tc = total(&g, &consume, Zone::Hand, &ann_x(3)).total;
    assert_eq!(tc.mana.to_string(), "{2}{B}");
    // Reading 3: the reductions come off X's black-only part first, so {B}{B}{R} pays it.
    assert_eq!((tc.mana.restricted, tc.mana.generic), (1, 1));
    pool(&mut g, P0, &[ManaType::B, ManaType::B, ManaType::R]);
    assert!(can_pay(&g, &tc).unwrap());
}

#[test]
fn helm_sacrificed_while_paying_still_reduces() {
    ruling!("Helm of Awakening", "If this card is sacrificed to pay part of a spell's cost, the cost reduction still applies.");
    oracle(
        "Shrapnel Blast",
        "As an additional cost to cast this spell, sacrifice an artifact.",
    );
    ruling!(
        "Shrapnel Blast",
        "You must sacrifice exactly one artifact to cast this spell"
    );
    cr!("601.2f", "601.2h");
    let mut g = Game::two_player();
    g.add_permanent(helm(60));
    g.battlefield[0].controller = P0;
    g.battlefield[0].owner = P0;
    lands(&mut g, P0, 10, &[ManaType::R]);
    let mut blast = card(1, "Shrapnel Blast", "{1}{R}", &[CardType::Instant]);
    blast
        .additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::Sacrifice {
                filter: Filter::types(&[CardType::Artifact]),
                count: 1,
            },
        )));
    put_in_hand(&mut g, blast);
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{R}");
    assert_eq!(out.payment.shape.sacrificed, vec![ObjId(60)]);
}

fn animar(counters: u64) -> Permanent {
    oracle(
        "Animar, Soul of Elements",
        "Creature spells you cast cost {1} less to cast for each +1/+1 counter on Animar.",
    );
    let scope = SpellScope {
        spell: Filter::types(&[CardType::Creature]).yours(),
        ..SpellScope::default()
    };
    let kind = EffectKind::ReduceGeneric {
        amount: 1,
        per: Count::CountersOnSource("+1/+1".into()),
        max: None,
        floor_one: false,
    };
    let mut p = static_perm(
        60,
        P0,
        "Animar, Soul of Elements",
        &[CardType::Creature],
        CostEffect::spells(scope, kind),
    );
    p.counters.insert("+1/+1".into(), counters);
    p
}

#[test]
fn animar_counts_its_counters_as_the_cost_is_determined() {
    ruling!("Animar, Soul of Elements", "The counter put on Animar for a creature spell won't affect the cost of that creature spell, only future ones.");
    ruling!(
        "Animar, Soul of Elements",
        "The mana value of the creature remains unchanged"
    );
    cr!("601.2f");
    let mut g = Game::two_player();
    g.add_permanent(animar(2));
    lands(&mut g, P0, 10, &[ManaType::G, ManaType::G, ManaType::G]);
    let mut beast = card(1, "Beast", "{3}{G}{G}", &[CardType::Creature]);
    beast.subtypes.push("Beast".into());
    put_in_hand(&mut g, beast.clone());
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{1}{G}{G}");
    assert_eq!(out.mana_value, 5);
    // Animar's trigger resolves later; the next creature spell sees three counters.
    let mut g2 = out.game.clone();
    g2.permanent_mut(ObjId(60))
        .unwrap()
        .counters
        .insert("+1/+1".into(), 3);
    beast.id = ObjId(2);
    assert_eq!(mana_str(&g2, &beast, Zone::Hand, &ann()), "{G}{G}");
    // Noncreature spells aren't reduced.
    assert_eq!(mana_str(&g2, &bolt(), Zone::Hand, &ann()), "{R}");
}

fn ghalta() -> Card {
    oracle(
        "Ghalta, Primal Hunger",
        "This spell costs {X} less to cast, where X is the total power of creatures you control.",
    );
    let mut c = card(
        1,
        "Ghalta, Primal Hunger",
        "{10}{G}{G}",
        &[CardType::Creature],
    );
    c.self_effects
        .push(CostEffect::this_spell(EffectKind::ReduceGeneric {
            amount: 1,
            per: Count::TotalPower(Filter::types(&[CardType::Creature]).yours()),
            max: None,
            floor_one: false,
        }));
    c
}

#[test]
fn ghalta_total_power() {
    ruling!("Ghalta, Primal Hunger", "If a creature's power is somehow less than 0, it subtracts from the total power of your other creatures.");
    ruling!(
        "Ghalta, Primal Hunger",
        "Ghalta's first ability can't reduce its cost below {G}{G}."
    );
    ruling!(
        "Ghalta, Primal Hunger",
        "Ghalta's mana value remains unchanged"
    );
    cr!("601.2f", "118.7a");
    let mut g = Game::two_player();
    let gh = ghalta();
    g.add_permanent(creature(20, P0, "A", &[Color::G], 5));
    g.add_permanent(creature(21, P0, "B", &[Color::G], -2));
    g.add_permanent(creature(22, P1, "Theirs", &[Color::G], 7));
    let out = total(&g, &gh, Zone::Hand, &ann());
    assert_eq!(out.total.mana.to_string(), "{7}{G}{G}");
    assert_eq!(out.mana_value, 12);
    g.permanent_mut(ObjId(20)).unwrap().power = 1;
    assert_eq!(mana_str(&g, &gh, Zone::Hand, &ann()), "{10}{G}{G}");
    g.permanent_mut(ObjId(20)).unwrap().power = 40;
    assert_eq!(mana_str(&g, &gh, Zone::Hand, &ann()), "{G}{G}");
}

#[test]
fn ghalta_cost_locked_before_sacrificing_a_creature_for_mana() {
    ruling!(
        "Ghalta, Primal Hunger",
        "If the total power of your creatures is 0 or less, Ghalta's cost remains {10}{G}{G}."
    );
    ruling!("Ghalta, Primal Hunger", "if you control three 2/2 creatures, including one you can sacrifice to add {C}, the total cost of Ghalta is {4}{G}{G}");
    cr!("601.2f", "601.2g", "605.3a");
    let mut g = Game::two_player();
    let mut gh = ghalta();
    gh.owner = P0;
    let tc0 = total(&g, &gh, Zone::Hand, &ann()).total;
    assert_eq!(tc0.mana.to_string(), "{10}{G}{G}");
    g.add_permanent(creature(20, P0, "A", &[Color::G], 2));
    g.add_permanent(creature(21, P0, "B", &[Color::G], 2));
    let mut spawn = creature(22, P0, "Spawn", &[], 2);
    spawn.mana_abilities.push(ManaAbility {
        cost: ManaAbilityCost {
            sacrifice_self: true,
            ..Default::default()
        },
        outputs: vec![vec![ManaType::C]],
        restriction: None,
    });
    g.add_permanent(spawn);
    lands(
        &mut g,
        P0,
        10,
        &[
            ManaType::G,
            ManaType::G,
            ManaType::R,
            ManaType::R,
            ManaType::R,
        ],
    );
    put_in_hand(&mut g, gh);
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{4}{G}{G}");
    assert!(out
        .payment
        .shape
        .mana_abilities
        .iter()
        .any(|a| a.source == ObjId(22)));
    assert!(out.game.permanent(ObjId(22)).is_none());
}

#[test]
fn blasphemous_act() {
    oracle(
        "Blasphemous Act",
        "This spell costs {1} less to cast for each creature on the battlefield.",
    );
    ruling!(
        "Blasphemous Act",
        "the total cost of Blasphemous Act is {5}{R}"
    );
    ruling!(
        "Blasphemous Act",
        "Blasphemous Act's ability can't reduce the total cost to cast the spell below {R}."
    );
    ruling!(
        "Blasphemous Act",
        "The mana value of the spell is determined only by its mana cost"
    );
    cr!("601.2f", "601.2g");
    let mut g = Game::two_player();
    let mut act = card(1, "Blasphemous Act", "{8}{R}", &[CardType::Sorcery]);
    act.self_effects
        .push(CostEffect::this_spell(EffectKind::ReduceGeneric {
            amount: 1,
            per: Count::Permanents(Filter::types(&[CardType::Creature])),
            max: None,
            floor_one: false,
        }));
    g.add_permanent(creature(20, P0, "A", &[], 1));
    g.add_permanent(creature(21, P1, "B", &[], 1));
    let mut spawn = creature(22, P0, "Spawn", &[], 0);
    spawn.mana_abilities.push(ManaAbility {
        cost: ManaAbilityCost {
            sacrifice_self: true,
            ..Default::default()
        },
        outputs: vec![vec![ManaType::C]],
        restriction: None,
    });
    g.add_permanent(spawn);
    let out = total(&g, &act, Zone::Hand, &ann());
    assert_eq!(out.total.mana.to_string(), "{5}{R}");
    assert_eq!(out.mana_value, 9);
    lands(
        &mut g,
        P0,
        10,
        &[
            ManaType::R,
            ManaType::R,
            ManaType::R,
            ManaType::R,
            ManaType::R,
        ],
    );
    put_in_hand(&mut g, act.clone());
    let cast_out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(cast_out.total.mana.to_string(), "{5}{R}");
    assert!(
        cast_out.game.permanent(ObjId(22)).is_none(),
        "sacrificed for mana after lock-in"
    );
    for i in 0..12 {
        g.add_permanent(creature(100 + i, P1, "X", &[], 1));
    }
    assert_eq!(mana_str(&g, &act, Zone::Hand, &ann()), "{R}");
}

#[test]
fn fireball_per_target_increase() {
    oracle(
        "Fireball",
        "This spell costs {1} more to cast for each target beyond the first.",
    );
    ruling!("Fireball", "Fireball has a total cost of {7}{R} (even though its mana cost is just {5}{R} and its mana value is 6)");
    ruling!(
        "Fireball",
        "You may cast Fireball with zero targets, regardless of the value chosen for X."
    );
    cr!("601.2f", "601.2c", "202.3e");
    let g = Game::two_player();
    let mut fb = card(1, "Fireball", "{X}{R}", &[CardType::Sorcery]);
    fb.self_effects
        .push(CostEffect::this_spell(EffectKind::Increase {
            cost: CostSpec::mana(mc("{1}")),
            per: Count::TargetsBeyondFirst,
        }));
    // "any number of targets": up to three different ones here (two players, a creature).
    let bear = creature(20, P1, "Bear", &[Color::G], 2).chars();
    let all = [Target::Player(P1), Target::Object(bear), Target::Player(P0)];
    let t = |n: usize| Announcement {
        x: 5,
        targets: all[..n].to_vec(),
        ..ann()
    };
    let out = total(&g, &fb, Zone::Hand, &t(3));
    assert_eq!(out.total.mana.to_string(), "{7}{R}");
    assert_eq!(out.mana_value, 6);
    assert_eq!(mana_str(&g, &fb, Zone::Hand, &t(0)), "{5}{R}");
    assert_eq!(mana_str(&g, &fb, Zone::Hand, &t(1)), "{5}{R}");
}

#[test]
fn ugins_conjurant_and_ugin() {
    oracle(
        "Ugin's Conjurant",
        "This creature enters with X +1/+1 counters on it.",
    );
    oracle(
        "Ugin, the Ineffable",
        "Colorless spells you cast cost {2} less to cast.",
    );
    ruling!("Ugin's Conjurant", "first choose the value for X you'd like, then apply any cost increases, then any cost reductions");
    ruling!(
        "Ugin, the Ineffable",
        "A colorless spell whose mana cost is {2} or {1} will cost {0} to cast."
    );
    cr!("107.3a", "107.3b", "601.2b", "601.2f", "202.3e");
    let mut g = Game::two_player();
    let scope = SpellScope {
        spell: Filter::any().yours().and_colorless(true),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        60,
        P0,
        "Ugin, the Ineffable",
        &[CardType::Planeswalker],
        CostEffect::spells(scope, less(2)),
    ));
    let conj = card(1, "Ugin's Conjurant", "{X}", &[CardType::Creature]);
    let out = total(&g, &conj, Zone::Hand, &ann_x(5));
    assert_eq!(out.total.mana.to_string(), "{3}");
    assert_eq!(out.mana_value, 5, "X stays 5: it enters with five counters");
    // A reduction to {0} doesn't make X 0 (107.3b applies only to paying neither the mana
    // cost nor an alternative cost with X).
    let one = total(&g, &conj, Zone::Hand, &ann_x(1));
    assert_eq!(
        (one.total.mana.to_string(), one.mana_value),
        ("{0}".to_string(), 1)
    );
    let two = card(2, "Mind Stone", "{2}", &[CardType::Artifact]);
    assert_eq!(mana_str(&g, &two, Zone::Hand, &ann()), "{0}");
    // A colored spell isn't reduced.
    assert_eq!(mana_str(&g, &bolt(), Zone::Hand, &ann()), "{R}");
}

fn trinisphere(id: u32) -> Permanent {
    oracle("Trinisphere", "As long as this artifact is untapped, each spell that would cost less than three mana to cast costs three mana to cast.");
    let mut e = CostEffect::spells(SpellScope::default(), EffectKind::MinimumTotalMana(3));
    e.condition = Some(EffCondition::SourceUntapped);
    let mut p = Permanent::new(id, P1, "Trinisphere", &[CardType::Artifact]);
    p.cost_effects.push(e);
    p
}

#[test]
fn trinisphere_applies_last() {
    ruling!("Trinisphere", "Finally, apply Trinisphere's effect if the mana component of the spell's cost is less than three mana.");
    ruling!("Trinisphere", "The mana value of the spell remains unchanged, no matter what the total cost to cast it was.");
    cr!("601.2f");
    let mut g = Game::two_player();
    g.add_permanent(trinisphere(60));
    let reap = card(1, "Altar's Reap", "{1}{B}", &[CardType::Instant]);
    assert_eq!(mana_str(&g, &reap, Zone::Hand, &ann()), "{2}{B}");
    g.add_permanent(electromancer(61, P0));
    let opt = card(2, "Opt", "{U}", &[CardType::Instant]);
    let shock = card(3, "Divination", "{2}{U}", &[CardType::Sorcery]);
    let out = total(&g, &opt, Zone::Hand, &ann());
    assert_eq!(out.total.mana.to_string(), "{2}{U}");
    assert_eq!(out.mana_value, 1);
    // {2}{U} reduced to {1}{U} is two mana: back to three.
    assert_eq!(mana_str(&g, &shock, Zone::Hand, &ann()), "{2}{U}");
    let big = card(4, "Big", "{4}{U}", &[CardType::Sorcery]);
    assert_eq!(mana_str(&g, &big, Zone::Hand, &ann()), "{3}{U}");
    // Tapped, it doesn't apply.
    g.permanent_mut(ObjId(60)).unwrap().tapped = true;
    assert_eq!(mana_str(&g, &opt, Zone::Hand, &ann()), "{U}");
}

#[test]
fn trinisphere_tapped_for_improvise_after_lock_in() {
    ruling!("Trinisphere", "If Trinisphere leaves the battlefield or becomes tapped or untapped as a cost to cast a spell, this cost is paid after you've locked in the total cost.");
    oracle(
        "Inspiring Statuary",
        "Nonartifact spells you cast have improvise.",
    );
    cr!("601.2f", "601.2h", "702.126a");
    let mut g = Game::two_player();
    let mut tri = trinisphere(60);
    tri.controller = P0;
    tri.owner = P0;
    g.add_permanent(tri);
    let scope = SpellScope {
        spell: Filter::not_types(&[CardType::Artifact]).yours(),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        61,
        P0,
        "Inspiring Statuary",
        &[CardType::Artifact],
        CostEffect::spells(scope, EffectKind::GrantKeyword(PayKeyword::Improvise)),
    ));
    lands(&mut g, P0, 10, &[ManaType::U]);
    put_in_hand(&mut g, card(1, "Opt", "{U}", &[CardType::Instant]));
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{2}{U}");
    let mut imp = out.payment.shape.improvised.clone();
    imp.sort();
    assert_eq!(imp, vec![ObjId(60), ObjId(61)]);
}

#[test]
fn khalni_hydra_colored_reduction_spills_into_generic() {
    oracle(
        "Khalni Hydra",
        "This spell costs {G} less to cast for each green creature you control.",
    );
    ruling!(
        "Khalni Hydra",
        "It'll reduce the amount of green mana you need to spend first, though."
    );
    ruling!("Khalni Hydra", "the number of green creatures you control is checked as you cast Khalni Hydra, before your last chance to activate mana abilities");
    cr!("118.7b", "118.7c", "601.2f", "601.2g");
    let mut g = Game::two_player();
    let mut hydra = card(
        1,
        "Khalni Hydra",
        "{G}{G}{G}{G}{G}{G}{G}{G}",
        &[CardType::Creature],
    );
    hydra
        .self_effects
        .push(CostEffect::this_spell(EffectKind::ReduceMana {
            cost: mc("{G}"),
            per: Count::Permanents(
                Filter::types(&[CardType::Creature])
                    .yours()
                    .and_colors(&[Color::G]),
            ),
            colored_only: false,
        }));
    let scope = SpellScope {
        spell: Filter::not_types(&[CardType::Artifact]),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        60,
        P1,
        "Lodestone Golem",
        &[CardType::Artifact],
        CostEffect::spells(scope, more(1)),
    ));
    for i in 0..8 {
        g.add_permanent(creature(20 + i, P0, "Elf", &[Color::G], 1));
    }
    assert_eq!(mana_str(&g, &hydra, Zone::Hand, &ann()), "{1}");
    g.add_permanent(creature(28, P0, "Elf", &[Color::G], 1));
    assert_eq!(mana_str(&g, &hydra, Zone::Hand, &ann()), "{0}");
    // Wild Cantor counts, then is sacrificed for mana to pay.
    let mut g2 = Game::two_player();
    let mut cantor = creature(30, P0, "Wild Cantor", &[Color::R, Color::G], 1);
    cantor.mana_abilities.push(ManaAbility {
        cost: ManaAbilityCost {
            sacrifice_self: true,
            ..Default::default()
        },
        outputs: ManaAbility::tap_any_color().outputs,
        restriction: None,
    });
    g2.add_permanent(cantor);
    lands(&mut g2, P0, 10, &[ManaType::G; 6]);
    put_in_hand(&mut g2, hydra);
    let out = cast(&g2, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{G}{G}{G}{G}{G}{G}{G}");
    assert_eq!(out.payment.shape.sacrificed, vec![]);
    assert!(out.game.permanent(ObjId(30)).is_none());
}

#[test]
fn demilich_reduction_covers_sphere() {
    oracle("Demilich", "This spell costs {U} less to cast for each instant and sorcery spell you've cast this turn.");
    ruling!("Demilich", "you would pay {0} to cast Demilich");
    cr!("118.7c", "601.2f");
    let mut g = Game::two_player();
    g.add_permanent(static_perm(
        60,
        P1,
        "Sphere of Resistance",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), more(1)),
    ));
    let mut d = card(1, "Demilich", "{U}{U}{U}{U}", &[CardType::Creature]);
    d.self_effects
        .push(CostEffect::this_spell(EffectKind::ReduceMana {
            cost: mc("{U}"),
            per: Count::Fixed(5),
            colored_only: false,
        }));
    assert_eq!(mana_str(&g, &d, Zone::Hand, &ann()), "{0}");
    d.self_effects[0].kind = EffectKind::ReduceMana {
        cost: mc("{U}"),
        per: Count::Fixed(3),
        colored_only: false,
    };
    assert_eq!(mana_str(&g, &d, Zone::Hand, &ann()), "{1}{U}");
}

fn edgewalker(id: u32) -> Permanent {
    oracle("Edgewalker", "Cleric spells you cast cost {W}{B} less to cast. This effect reduces only the amount of colored mana you pay.");
    let scope = SpellScope {
        spell: Filter::subtype("Cleric").yours(),
        ..SpellScope::default()
    };
    static_perm(
        id,
        P0,
        "Edgewalker",
        &[CardType::Creature],
        CostEffect::spells(
            scope,
            EffectKind::ReduceMana {
                cost: mc("{W}{B}"),
                per: Count::One,
                colored_only: true,
            },
        ),
    )
}

#[test]
fn edgewalker_colored_only_reduction() {
    ruling!(
        "Edgewalker",
        "If you have more than one of these on the battlefield, the cost reduction is cumulative."
    );
    ruling!(
        "Edgewalker",
        "it can reduce additional costs or alternative costs if they include {W} and/or {B}"
    );
    ruling!("Edgewalker", "If you choose to pay such a cost with {W} or {B}, Edgewalker can reduce that part of the cost.");
    cr!("601.2f", "601.2b");
    let mut g = Game::two_player();
    g.add_permanent(edgewalker(60));
    let mut cleric = card(1, "Cleric", "{1}{W}", &[CardType::Creature]);
    cleric.subtypes.push("Cleric".into());
    // The example of its reminder text: {1}{W} costs {1}; the {B} isn't taken from generic.
    assert_eq!(mana_str(&g, &cleric, Zone::Hand, &ann()), "{1}");
    // A kicker {B} is reduced too.
    cleric
        .additional_costs
        .push(AddCostDef::kicker(CostSpec::mana(mc("{B}"))));
    let kicked = Announcement {
        additional: vec![1],
        ..ann()
    };
    assert_eq!(mana_str(&g, &cleric, Zone::Hand, &kicked), "{1}");
    // Hybrid: the half announced decides.
    let mut hyb = card(2, "Hybrid Cleric", "{1}{W/U}{W/U}", &[CardType::Creature]);
    hyb.subtypes.push("Cleric".into());
    let wu = Announcement {
        hybrid: vec![HybridHalf::Color(Color::W), HybridHalf::Color(Color::U)],
        ..ann()
    };
    assert_eq!(mana_str(&g, &hyb, Zone::Hand, &wu), "{1}{U}");
    let uu = Announcement {
        hybrid: vec![HybridHalf::Color(Color::U), HybridHalf::Color(Color::U)],
        ..ann()
    };
    assert_eq!(mana_str(&g, &hyb, Zone::Hand, &uu), "{1}{U}{U}");
    // Two Edgewalkers.
    g.add_permanent(edgewalker(61));
    let mut wwbb = card(3, "Big Cleric", "{2}{W}{W}{B}{B}", &[CardType::Creature]);
    wwbb.subtypes.push("Cleric".into());
    assert_eq!(mana_str(&g, &wwbb, Zone::Hand, &ann()), "{2}");
}

#[test]
fn morophon_reduces_one_of_each_color() {
    oracle("Morophon, the Boundless", "Spells of the chosen type you cast cost {W}{U}{B}{R}{G} less to cast. This effect reduces only the amount of colored mana you pay.");
    ruling!("Morophon, the Boundless", "if a spell of the chosen type costs {4}{R}{W}{W}, it will cost {4}{W} after applying Morophon's effect");
    ruling!(
        "Morophon, the Boundless",
        "you may choose for the cost to be {2}{W}{U} and then reduce it to {2}"
    );
    ruling!(
        "Morophon, the Boundless",
        "Morophon can reduce additional costs or alternative costs of spells of the chosen type"
    );
    cr!("601.2f", "601.2b");
    let mut g = Game::two_player();
    let scope = SpellScope {
        spell: Filter::subtype("Sliver").yours(),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        60,
        P0,
        "Morophon, the Boundless",
        &[CardType::Creature],
        CostEffect::spells(
            scope,
            EffectKind::ReduceMana {
                cost: mc("{W}{U}{B}{R}{G}"),
                per: Count::One,
                colored_only: true,
            },
        ),
    ));
    let mut s = card(1, "Sliver", "{4}{R}{W}{W}", &[CardType::Creature]);
    s.subtypes.push("Sliver".into());
    assert_eq!(mana_str(&g, &s, Zone::Hand, &ann()), "{4}{W}");
    let mut h = card(2, "Hybrid Sliver", "{2}{W/U}{W/U}", &[CardType::Creature]);
    h.subtypes.push("Sliver".into());
    let wu = Announcement {
        hybrid: vec![HybridHalf::Color(Color::W), HybridHalf::Color(Color::U)],
        ..ann()
    };
    assert_eq!(mana_str(&g, &h, Zone::Hand, &wu), "{2}");
    // An alternative cost (Jodah's {W}{U}{B}{R}{G}) is reduced to {0}.
    g.add_permanent(jodah(61));
    let j = offered_alternatives(&SpellCast {
        game: &g,
        caster: P0,
        card: &s,
        zone: Zone::Hand,
    })
    .iter()
    .position(|a| a.name == "Jodah")
    .unwrap();
    let alt = Announcement {
        alternative: Some(j),
        ..ann()
    };
    assert_eq!(mana_str(&g, &s, Zone::Hand, &alt), "{0}");
}

fn wubrg_reducer(id: u32, name: &str, colored_only: bool, scope: SpellScope) -> Permanent {
    static_perm(
        id,
        P0,
        name,
        &[CardType::Creature],
        CostEffect::spells(
            scope,
            EffectKind::ReduceMana {
                cost: mc("{W}{U}{B}{R}{G}"),
                per: Count::One,
                colored_only,
            },
        ),
    )
}

/// Reading 1: a reduction that "reduces only the amount of colored mana you pay" and one that
/// spills into generic mana don't commute, so their order (CR 601.2f: "in any order") is a
/// decision. Morophon first leaves Aang's {W} and {U} nothing colored to take, so they
/// reduce generic mana: {5}{W}{W}{U} costs {1}; Aang first costs {2}.
#[test]
fn colored_only_and_spilling_reductions_are_ordered_by_the_player() {
    oracle(
        "Morophon, the Boundless",
        "This effect reduces only the amount of colored mana you pay.",
    );
    oracle(
        "Aang, Master of Elements",
        "Spells you cast cost {W}{U}{B}{R}{G} less to cast. (This can reduce generic costs.)",
    );
    ruling!(
        "Morophon, the Boundless",
        "Morophon's effect reduces the total cost by up to one mana of each color."
    );
    cr!("601.2f", "118.7b", "118.7c");
    let mut g = Game::two_player();
    let sliver_scope = SpellScope {
        spell: Filter::subtype("Sliver").yours(),
        ..SpellScope::default()
    };
    g.add_permanent(wubrg_reducer(
        61,
        "Aang, Master of Elements",
        false,
        yours(),
    ));
    g.add_permanent(wubrg_reducer(
        60,
        "Morophon, the Boundless",
        true,
        sliver_scope,
    ));
    let mut s = card(1, "Sliver", "{5}{W}{W}{U}", &[CardType::Creature]);
    s.subtypes.push("Sliver".into());
    let cast = SpellCast {
        game: &g,
        caster: P0,
        card: &s,
        zone: Zone::Hand,
    };
    let mut all: Vec<String> = all_spell_total_costs(&cast, &ann())
        .unwrap()
        .iter()
        .map(|t| t.mana.to_string())
        .collect();
    all.sort();
    assert_eq!(all, vec!["{1}", "{2}"]);
    // The order is asked: Aang's reduction (index 0, battlefield order) first gives {2}.
    let first = spell_total_cost(&cast, &ann(), &mut Policy::First).unwrap();
    assert_eq!(first.total.mana.to_string(), "{2}");
    assert_eq!(first.trace[0].decision.kind, DecisionKind::ReductionOrder);
    let morophon_first = spell_total_cost(
        &cast,
        &ann(),
        &mut Policy::scripted([Choice::ApplyReduction(1)]),
    )
    .unwrap();
    assert_eq!(morophon_first.total.mana.to_string(), "{1}");
    // Two reductions that both spill commute: no decision.
    let mut g2 = Game::two_player();
    g2.add_permanent(wubrg_reducer(
        61,
        "Aang, Master of Elements",
        false,
        yours(),
    ));
    g2.add_permanent(static_perm(
        62,
        P0,
        "Helm of Awakening",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), less(1)),
    ));
    let c2 = SpellCast { game: &g2, ..cast };
    let out = spell_total_cost(&c2, &ann(), &mut Policy::First).unwrap();
    // {5}{W}{W}{U}: Aang takes {W}, {U} and three generic for {B}{R}{G}, Helm one more.
    assert_eq!(out.total.mana.to_string(), "{1}{W}");
    assert!(out.trace.is_empty());
}

pub fn jodah(id: u32) -> Permanent {
    oracle(
        "Jodah, Archmage Eternal",
        "You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast.",
    );
    let scope = SpellScope {
        spell: Filter::any().yours(),
        ..SpellScope::default()
    };
    let alt = AltCostDef::new(
        "Jodah",
        AltBase::Cost(CostSpec::mana(mc("{W}{U}{B}{R}{G}"))),
    );
    static_perm(
        id,
        P0,
        "Jodah, Archmage Eternal",
        &[CardType::Creature],
        CostEffect::spells(scope, EffectKind::GrantAlternative(alt)),
    )
}

#[test]
fn valiant_changeling_capped_reduction() {
    oracle(
        "Valiant Changeling",
        "This effect can't reduce the amount of mana this spell costs by more than {5}.",
    );
    cr!("601.2f");
    let g = Game::two_player();
    let mut v = card(1, "Valiant Changeling", "{5}{W}{W}", &[CardType::Creature]);
    let with = |n: u64| {
        CostEffect::this_spell(EffectKind::ReduceGeneric {
            amount: 1,
            per: Count::Fixed(n),
            max: Some(5),
            floor_one: false,
        })
    };
    v.self_effects = vec![with(3)];
    assert_eq!(mana_str(&g, &v, Zone::Hand, &ann()), "{2}{W}{W}");
    v.self_effects = vec![with(9)];
    assert_eq!(mana_str(&g, &v, Zone::Hand, &ann()), "{W}{W}");
}

#[test]
fn grand_arbiter_augustin() {
    oracle(
        "Grand Arbiter Augustin IV",
        "Spells your opponents cast cost {1} more to cast.",
    );
    ruling!(
        "Grand Arbiter Augustin IV",
        "A spell you cast with mana cost {1}{W}{U} will cost {W}{U} to cast."
    );
    ruling!(
        "Grand Arbiter Augustin IV",
        "Spells you cast that are both blue and white cost {2} less to cast."
    );
    cr!("601.2f");
    let mut g = Game::two_player();
    let mut p = Permanent::new(60, P0, "Grand Arbiter Augustin IV", &[CardType::Creature]);
    for c in [Color::W, Color::U] {
        p.cost_effects.push(CostEffect::spells(
            SpellScope {
                spell: Filter::colors(&[c]).yours(),
                ..SpellScope::default()
            },
            less(1),
        ));
    }
    p.cost_effects.push(CostEffect::spells(
        SpellScope {
            spell: Filter::any().opponents(),
            ..SpellScope::default()
        },
        more(1),
    ));
    g.add_permanent(p);
    assert_eq!(
        mana_str(
            &g,
            &card(1, "A", "{1}{W}{U}", &[CardType::Sorcery]),
            Zone::Hand,
            &ann()
        ),
        "{W}{U}"
    );
    assert_eq!(
        mana_str(
            &g,
            &card(2, "B", "{3}{W}{U}", &[CardType::Sorcery]),
            Zone::Hand,
            &ann()
        ),
        "{1}{W}{U}"
    );
    let mut theirs = card(3, "C", "{1}{W}{U}", &[CardType::Sorcery]);
    theirs.owner = P1;
    assert_eq!(mana_str(&g, &theirs, Zone::Hand, &ann()), "{2}{W}{U}");
}

#[test]
fn colored_increases_and_strive() {
    oracle("Derelor", "Black spells you cast cost {B} more to cast.");
    oracle(
        "Blinding Flare",
        "This spell costs {R} more to cast for each target beyond the first.",
    );
    ruling!("Blinding Flare", "The mana cost and mana value of strive spells don't change no matter how many targets they have.");
    ruling!(
        "Blinding Flare",
        "It's legal to cast such a spell with no targets"
    );
    cr!("601.2f");
    let mut g = Game::two_player();
    let scope = SpellScope {
        spell: Filter::colors(&[Color::B]).yours(),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        60,
        P0,
        "Derelor",
        &[CardType::Creature],
        CostEffect::spells(
            scope,
            EffectKind::Increase {
                cost: CostSpec::mana(mc("{B}")),
                per: Count::One,
            },
        ),
    ));
    assert_eq!(
        mana_str(
            &g,
            &card(1, "B", "{1}{B}", &[CardType::Sorcery]),
            Zone::Hand,
            &ann()
        ),
        "{1}{B}{B}"
    );
    let mut flare = card(2, "Blinding Flare", "{R}", &[CardType::Sorcery]);
    flare
        .self_effects
        .push(CostEffect::this_spell(EffectKind::Increase {
            cost: CostSpec::mana(mc("{R}")),
            per: Count::TargetsBeyondFirst,
        }));
    // "Any number of target creatures", each different.
    let three = Announcement {
        targets: (0..3)
            .map(|i| Target::Object(creature(20 + i, P1, "Bear", &[Color::G], 2).chars()))
            .collect(),
        ..ann()
    };
    let out = total(&g, &flare, Zone::Hand, &three);
    assert_eq!(out.total.mana.to_string(), "{R}{R}{R}");
    assert_eq!(out.mana_value, 1);
    assert_eq!(mana_str(&g, &flare, Zone::Hand, &ann()), "{R}");
}

#[test]
fn gloom_increase_is_reducible() {
    oracle("Gloom", "White spells cost {3} more to cast.");
    ruling!(
        "Gloom",
        "The extra mana is part of the total cost, so cost reducers can be applied to this cost."
    );
    cr!("601.2f");
    let mut g = Game::two_player();
    let scope = SpellScope {
        spell: Filter::colors(&[Color::W]),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        60,
        P1,
        "Gloom",
        &[CardType::Enchantment],
        CostEffect::spells(scope, more(3)),
    ));
    let w = card(1, "Swords", "{W}", &[CardType::Instant]);
    assert_eq!(mana_str(&g, &w, Zone::Hand, &ann()), "{3}{W}");
    g.add_permanent(helm(61));
    assert_eq!(mana_str(&g, &w, Zone::Hand, &ann()), "{2}{W}");
}

#[test]
fn targeted_increases_kopala_and_terror_of_the_peaks() {
    oracle(
        "Kopala, Warden of Waves",
        "Spells your opponents cast that target a Merfolk you control cost {2} more to cast.",
    );
    ruling!("Kopala, Warden of Waves", "Spells and abilities that target more than one Merfolk you control cost only {2} more to cast or activate.");
    oracle(
        "Terror of the Peaks",
        "Spells your opponents cast that target this creature cost an additional 3 life to cast.",
    );
    cr!("601.2c", "601.2f");
    let mut g = Game::two_player();
    let kopala_scope = SpellScope {
        spell: Filter::any().opponents(),
        target: Some(Filter::subtype("Merfolk").yours()),
        ..SpellScope::default()
    };
    let mut kopala = static_perm(
        60,
        P0,
        "Kopala, Warden of Waves",
        &[CardType::Creature],
        CostEffect::spells(kopala_scope, more(2)),
    );
    kopala.subtypes.push("Merfolk".into());
    let kchars = kopala.chars();
    g.add_permanent(kopala);
    let terror_scope = SpellScope {
        spell: Filter::any().opponents(),
        target: Some(Filter::object(ObjId(61))),
        ..SpellScope::default()
    };
    let terror = static_perm(
        61,
        P0,
        "Terror of the Peaks",
        &[CardType::Creature],
        CostEffect::spells(
            terror_scope,
            EffectKind::Increase {
                cost: CostSpec::nothing().with_life(Amount::Fixed(3)),
                per: Count::One,
            },
        ),
    );
    let tchars = terror.chars();
    g.add_permanent(terror);
    let mut shock = card(1, "Shock", "{R}", &[CardType::Instant]);
    shock.owner = P1;
    let at = |t: Vec<Target>| Announcement {
        targets: t,
        ..ann()
    };
    assert_eq!(
        mana_str(
            &g,
            &shock,
            Zone::Hand,
            &at(vec![Target::Object(kchars.clone())])
        ),
        "{2}{R}"
    );
    assert_eq!(
        mana_str(
            &g,
            &shock,
            Zone::Hand,
            &at(vec![
                Target::Object(kchars.clone()),
                Target::Object(kchars.clone())
            ])
        ),
        "{2}{R}"
    );
    let tc = total(&g, &shock, Zone::Hand, &at(vec![Target::Object(tchars)])).total;
    assert_eq!((tc.mana.to_string(), tc.life), ("{R}".to_string(), 3));
    // Its controller's own spells aren't affected.
    let mine = bolt();
    assert_eq!(
        mana_str(&g, &mine, Zone::Hand, &at(vec![Target::Object(kchars)])),
        "{R}"
    );
}

fn spellwild_ouphe(id: u32) -> Permanent {
    oracle(
        "Spellwild Ouphe",
        "Spells that target this creature cost {2} less to cast.",
    );
    static_perm(
        id,
        P0,
        "Spellwild Ouphe",
        &[CardType::Creature],
        CostEffect::spells(
            SpellScope {
                target: Some(Filter::object(ObjId(id))),
                ..SpellScope::default()
            },
            less(2),
        ),
    )
}

/// Reading 16: one effect applies once however many of the spell's targets match it; the
/// "this creature" abilities of two objects are two effects, each applying when its own
/// object is targeted.
#[test]
fn targeting_this_creature_counts_each_creature_once() {
    ruling!("Spellwild Ouphe", "The cost reduction will be {2} no matter how many times the spell targets the same Spellwild Ouphe.");
    ruling!("Spellwild Ouphe", "In that case, the spell costs {2} less to cast for each different Spellwild Ouphe it targets.");
    ruling!(
        "Spellwild Ouphe",
        "The cost reduction applies to spells cast by any player."
    );
    oracle(
        "Jubilant Skybonder",
        "Creatures you control with flying have \"Spells your opponents cast that target this creature cost {2} more to cast.\"",
    );
    ruling!("Jubilant Skybonder", "An opponent’s spell that targets a single creature with flying you control more than once costs only {2} more to cast. An opponent’s spell that targets multiple creatures with flying you control costs {2} more for each of those creatures.");
    cr!("601.2c", "601.2f");
    let mut g = Game::two_player();
    g.add_permanent(spellwild_ouphe(60));
    g.add_permanent(spellwild_ouphe(61));
    let (a, b) = (
        g.permanent(ObjId(60)).unwrap().chars(),
        g.permanent(ObjId(61)).unwrap().chars(),
    );
    let at = |t: Vec<Target>| Announcement {
        targets: t,
        ..ann()
    };
    let mut spell = card(1, "Two-Target Spell", "{4}{G}", &[CardType::Sorcery]);
    let one = at(vec![Target::Object(a.clone())]);
    assert_eq!(mana_str(&g, &spell, Zone::Hand, &one), "{2}{G}");
    let twice = at(vec![Target::Object(a.clone()), Target::Object(a.clone())]);
    assert_eq!(mana_str(&g, &spell, Zone::Hand, &twice), "{2}{G}");
    let both = at(vec![Target::Object(a.clone()), Target::Object(b)]);
    assert_eq!(mana_str(&g, &spell, Zone::Hand, &both), "{G}");
    spell.owner = P1;
    assert_eq!(mana_str(&g, &spell, Zone::Hand, &one), "{2}{G}");
    // Jubilant Skybonder gives each flier its own ability (here already on the fliers).
    let mut g = Game::two_player();
    for id in [70, 71] {
        let mut flier = static_perm(
            id,
            P0,
            "Flier",
            &[CardType::Creature],
            CostEffect::spells(
                SpellScope {
                    spell: Filter::any().opponents(),
                    target: Some(Filter::object(ObjId(id))),
                    ..SpellScope::default()
                },
                more(2),
            ),
        );
        flier.colors = vec![Color::W];
        g.add_permanent(flier);
    }
    let (f1, f2) = (
        g.permanent(ObjId(70)).unwrap().chars(),
        g.permanent(ObjId(71)).unwrap().chars(),
    );
    let mut theirs = card(2, "Two-Target Spell", "{R}", &[CardType::Sorcery]);
    theirs.owner = P1;
    let twice = at(vec![Target::Object(f1.clone()), Target::Object(f1.clone())]);
    assert_eq!(mana_str(&g, &theirs, Zone::Hand, &twice), "{2}{R}");
    let both = at(vec![Target::Object(f1), Target::Object(f2)]);
    assert_eq!(mana_str(&g, &theirs, Zone::Hand, &both), "{4}{R}");
}

#[test]
fn reduced_to_nothing_is_zero_never_less() {
    cr!("601.2f", "118.7");
    let mut g = Game::two_player();
    for i in 0..5 {
        g.add_permanent(helm(60 + i));
    }
    let c = card(1, "Thing", "{2}", &[CardType::Artifact]);
    let tc = total(&g, &c, Zone::Hand, &ann()).total;
    assert_eq!(tc.mana, ManaReq::default());
    assert_eq!(tc.mana.to_string(), "{0}");
}

/// An increase has no X of its own: an increase containing {X} or X life is refused rather
/// than borrowing the spell's announced X (as hybrid and Phyrexian increases are).
#[test]
fn increases_with_x_or_hybrid_are_unsupported() {
    cr!("601.2f", "107.3a");
    let mut g = Game::two_player();
    g.add_permanent(static_perm(
        60,
        P1,
        "X Tax",
        &[CardType::Artifact],
        CostEffect::spells(
            SpellScope::default(),
            EffectKind::Increase {
                cost: CostSpec::mana(mc("{X}")),
                per: Count::One,
            },
        ),
    ));
    let fb = card(1, "Fireball", "{X}{R}", &[CardType::Sorcery]);
    assert_eq!(
        try_total(&g, &fb, Zone::Hand, &ann_x(3)).unwrap_err(),
        CostError::UnsupportedIncrease(Symbol::X)
    );
    g.battlefield[0].cost_effects[0].kind = EffectKind::Increase {
        cost: CostSpec::nothing().with_life(Amount::X),
        per: Count::One,
    };
    assert_eq!(
        try_total(&g, &fb, Zone::Hand, &ann_x(3)).unwrap_err(),
        CostError::UnsupportedIncrease(Symbol::X)
    );
    g.battlefield[0].cost_effects[0].kind = EffectKind::Increase {
        cost: CostSpec::mana(mc("{G/W}")),
        per: Count::One,
    };
    assert!(matches!(
        try_total(&g, &fb, Zone::Hand, &ann_x(3)),
        Err(CostError::UnsupportedIncrease(Symbol::Hybrid(..)))
    ));
}
