//! Rule-modifying effects (`GameRule`, CR 604.1, 613.11) compiled from neutral wordings
//! (custom cards, not the cards the wordings come from), with the scopes the grammar
//! accepts: other object and player phrases, counter kinds, colors, numbers and die sizes
//! than the printed cards use. Each checks the compiled ability and its behaviour in a game.

use super::r600_common::compile_def;
use mtg_engine::ability::*;
use mtg_engine::combat::attack_targets;
use mtg_engine::dice::DiceStatic;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The compiled abilities of a custom permanent with `text`, none unsupported.
fn compiled(name: &str, type_line: &str, text: &str) -> mtg_engine::card::CardDef {
    let def = compile_def(name, type_line, "{1}", text);
    assert!(
        !unsupported(&def),
        "{text}: {:?}",
        def.faces[0].chars.abilities
    );
    def
}

/// Whether a compiled definition has an ability the compiler didn't understand.
fn unsupported(def: &mtg_engine::card::CardDef) -> bool {
    def.faces[0]
        .chars
        .abilities
        .iter()
        .any(|a| matches!(a.kind, AbilityKind::Unsupported(_)))
}

/// The static rule of a definition's first ability.
fn rule_of(def: &mtg_engine::card::CardDef) -> GameRule {
    match &def.faces[0].chars.abilities[0].kind {
        AbilityKind::Static(s) => match &s.effect {
            StaticEffect::Rule(r) => r.clone(),
            other => panic!("not a rule: {other:?}"),
        },
        other => panic!("not a static ability: {other:?}"),
    }
}

#[test]
fn planeswalkers_you_control_cant_be_attacked() {
    cr!("508.1b");
    let def = compiled(
        "Bulwark",
        "Enchantment",
        "Planeswalkers you control can't be attacked.",
    );
    assert!(matches!(rule_of(&def), GameRule::CantBeAttacked(_)));
    let mut t = TestGame::new(2);
    let jace = t.battlefield(P1, "Jace Beleren");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(attack_targets(&t.g).contains(&Entity::Object(jace)));
    t.custom(P1, def, Zone::Battlefield);
    t.g.recompute();
    assert!(!attack_targets(&t.g).contains(&Entity::Object(jace)));
}

#[test]
fn lethal_damage_to_opponents_creatures_by_power() {
    cr!("704.5g");
    let def = compiled(
        "Crushing Gaze",
        "Enchantment",
        "Lethal damage dealt to creatures your opponents control is determined by their power rather than their toughness.",
    );
    assert!(matches!(rule_of(&def), GameRule::LethalDamageByPower(_)));
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    // 1/4s: 2 damage is lethal by power for P1's, not for P0's own.
    let mine = t.battlefield(P0, "Horned Turtle");
    let theirs = t.battlefield(P1, "Horned Turtle");
    for target in [mine, theirs] {
        t.lands(P0, "Mountain", 1);
        let s = t.hand(P0, "Shock");
        t.cast(P0, s).target(target).go();
        t.resolve();
    }
    assert!(t.on_battlefield(mine));
    assert!(!t.on_battlefield(theirs));
}

#[test]
fn charge_counters_cant_be_removed_from_your_artifacts() {
    cr!("122.1");
    let def = compiled(
        "Sealed Vault",
        "Enchantment",
        "Charge counters can't be removed from artifacts you control.",
    );
    assert!(
        matches!(rule_of(&def), GameRule::CountersCantBeRemoved { kind, .. } if kind == "charge")
    );
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let mine = t.battlefield(P0, "Ornithopter");
    let theirs = t.battlefield(P1, "Ornithopter");
    for a in [mine, theirs] {
        t.g.add_counters(Entity::Object(a), "charge", 2, None);
    }
    t.g.recompute();
    assert_eq!(t.g.remove_counters(Entity::Object(mine), "charge", 1), 0);
    assert_eq!(t.g.remove_counters(Entity::Object(mine), "+1/+1", 1), 0);
    assert_eq!(t.counters(mine, "charge"), 2);
    assert_eq!(t.g.remove_counters(Entity::Object(theirs), "charge", 1), 1);
}

#[test]
fn each_player_draws_from_the_bottom() {
    cr!("121.1");
    let def = compiled(
        "Inverted Archive",
        "Enchantment",
        "Each player draws cards from the bottom of their library rather than the top.",
    );
    assert!(matches!(
        rule_of(&def),
        GameRule::DrawFromBottom(PlayerFilter::Any)
    ));
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    t.g.recompute();
    let bottom = t.library_top(P1, "Shock");
    let lib = &mut t.g.players[P1.idx()].library;
    lib.retain(|x| *x != bottom);
    lib.insert(0, bottom);
    t.library_top(P1, "Island");
    let drawn = t.g.draw_cards(P1, 1);
    assert_eq!(t.obj_now(drawn[0]).chars.name, "Shock");
}

#[test]
fn opponents_planeswalkers_survive_zero_loyalty() {
    cr!("704.5i");
    let def = compiled(
        "Lingering Sparks",
        "Enchantment",
        "Planeswalkers your opponents control aren't put into their owners' graveyards for having 0 loyalty.",
    );
    assert!(matches!(rule_of(&def), GameRule::SurvivesZeroLoyalty(_)));
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let mine = t.battlefield(P0, "Jace Beleren");
    let theirs = t.battlefield(P1, "Jace Beleren");
    for j in [mine, theirs] {
        t.g.objects[j.0 as usize].counters.remove("loyalty");
    }
    t.g.recompute();
    t.settle();
    assert!(!t.on_battlefield(mine));
    assert!(t.on_battlefield(theirs));
}

#[test]
fn red_permanents_only_are_colorless_sources_of_damage() {
    cr!("702.16e");
    let def = compiled(
        "Pale Embers",
        "Enchantment",
        "Red permanents are colorless sources of damage.",
    );
    assert!(matches!(rule_of(&def), GameRule::ColorlessDamageSources(_)));
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    // Protection from black and from red: a red spell (not a permanent) is still red.
    let paladin = t.battlefield(P1, "Paladin en-Vec");
    t.lands(P0, "Mountain", 2);
    let p = t.hand(P0, "Pyroclasm");
    t.cast(P0, p).go();
    t.resolve();
    assert!(t.on_battlefield(paladin));
    assert_eq!(t.obj_now(paladin).damage, 0);
}

#[test]
fn venture_limit_of_twice_each_turn() {
    cr!("701.49a");
    let def = compiled(
        "Gate Warden",
        "Enchantment",
        "Each opponent can't venture into the dungeon more than twice each turn.",
    );
    assert!(matches!(
        rule_of(&def),
        GameRule::MaxVenturesPerTurn {
            who: PlayerFilter::Opponent,
            max: 2
        }
    ));
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    t.g.recompute();
    for _ in 0..2 {
        t.enter(P1, "Veteran Dungeoneer");
        t.resolve_all();
    }
    let room = mtg_engine::dungeons::marker(&t.g, P1).map(|(_, r)| r);
    assert!(room.is_some_and(|r| r > 0));
    t.enter(P1, "Veteran Dungeoneer");
    t.resolve_all();
    assert_eq!(mtg_engine::dungeons::marker(&t.g, P1).map(|(_, r)| r), room);
}

#[test]
fn a_negative_power_creature_of_its_own_assigns_as_positive() {
    cr!("510.1a");
    let mut def = compiled(
        "Inverted Brute",
        "Creature — Horror",
        "If ~'s power is negative, it assigns combat damage as though its power were positive.",
    );
    assert!(matches!(
        rule_of(&def),
        GameRule::NegativePowerAssignsAsPositive(Filter::Source)
    ));
    def.faces[0].chars.power = Some(-3);
    def.faces[0].chars.toughness = Some(3);
    let mut t = TestGame::new(2);
    let brute = t.custom(P0, def, Zone::Battlefield);
    assert_eq!(t.pt(brute), (-3, 3));
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(brute, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 17);
}

#[test]
fn twenty_sided_die_exchange_compiles() {
    cr!("706.2");
    let mut def = compiled(
        "Dicing Golem",
        "Artifact Creature — Golem",
        "If you would roll one or more twenty-sided dice, instead roll them and you may exchange one result with ~'s base power or base toughness.",
    );
    assert!(matches!(
        &def.faces[0].chars.abilities[0].kind,
        AbilityKind::Static(s) if matches!(&s.effect,
            StaticEffect::Dice(DiceStatic::ExchangeWithBasePT { who: PlayerRel::You, sides: 20 }))
    ));
    // Its controller rolls a d20 (natural 15) and exchanges it with the base power.
    def.faces[0].chars.power = Some(2);
    def.faces[0].chars.toughness = Some(2);
    let mut t = TestGame::new(2);
    let golem = t.custom(P0, def, Zone::Battlefield);
    t.g.recompute();
    t.g.dice.loaded.push_back(15);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    let dice = mtg_engine::dice::roll_dice(
        &mut t.g,
        P0,
        1,
        20,
        mtg_engine::dice::DiceIgnore::None,
        0,
        None,
    );
    assert_eq!(dice[0].result(), 2);
    t.g.recompute();
    assert_eq!(t.pt(golem), (15, 2));
}

#[test]
fn spells_cant_be_countered_by_blue_spells_this_turn() {
    cr!("701.6a");
    let def = compiled(
        "Warding Hymn",
        "Instant",
        "Spells you control can't be countered by blue spells this turn.",
    );
    let mut t = TestGame::new(2);
    let hymn = t.custom(P0, def, Zone::Hand(P0));
    t.lands(P0, "Plains", 1);
    t.cast(P0, hymn).go();
    t.resolve();
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    let spell = t.cast(P0, bolt).target(P1).go();
    t.lands(P1, "Island", 2);
    let cs = t.hand(P1, "Counterspell");
    t.cast(P1, cs).target(spell).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
}

#[test]
fn damage_caused_by_spells_targeting_your_creature_is_prevented() {
    cr!("615.1a");
    let def = compiled(
        "Shadow Veil",
        "Instant",
        "Choose target creature you control. If a spell or ability that targets that creature would cause a source to deal damage to that creature this turn, prevent that damage.",
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let veil = t.custom(P0, def, Zone::Hand(P0));
    t.lands(P0, "Plains", 1);
    t.cast(P0, veil).target(bears).go();
    t.resolve();
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    t.cast(P1, bolt).target(bears).go();
    t.resolve();
    assert_eq!(t.obj_now(bears).damage, 0);
}

#[test]
fn wordings_the_engine_doesnt_implement_dont_compile() {
    // A venture limit other than once or twice, copies of abilities and counters on players
    // aren't implemented: left unsupported.
    for text in [
        "Each opponent can't venture into the dungeon more than three times each turn.",
        "If you would copy an ability one or more times, instead copy it that many times plus an additional time. You may choose new targets for the additional copy.",
        "Sparkle counters can't be removed from players.",
    ] {
        let def = compile_def("Probe", "Enchantment", "{1}", text);
        assert!(unsupported(&def), "{text} compiled");
    }
}
