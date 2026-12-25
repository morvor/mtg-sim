//! Rulings item rulings-oct26-1 — empowering Jace (CR 701.71) and loyalty abilities (CR 606):
//! the planeswalkers, the "Way of ..." enchantments and the other Jace cards of Reality
//! Fracture.

use crate::r_oct26_1_common::*;
use crate::r_s01_common::{attack_with, creatures, supported, tokens};
use crate::r_s02_common::destroy;
use crate::r_s04_common::{add_mana, top_of_stack};
use crate::r_s05_common::enter;
use crate::r_s17_common::token_copy;
use crate::r_s25_common::{abilities_from, cast_new};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn empowering_jace_creates_the_token_and_puts_n_counters_on_it() {
    cr!("701.71a", "111.10");
    ruling!(
        "Academic Ascent",
        "To empower Jace N, if you don't control a Jace planeswalker token, create a blue Jace planeswalker token with 0 loyalty"
    );
    // The keyword action as a spell's second sentence, an enters ability, an ability
    // activated from the graveyard, and with a number that's counted (each card's N).
    let run: [(&str, u32, fn(&mut TestGame)); 4] = [
        ("Academic Ascent", 2, |t| {
            let bears = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, "Academic Ascent", &[e(bears)]);
            assert_eq!(t.pt(bears), (4, 4));
        }),
        ("Arcane Amphisbaena", 2, |t| {
            cast_resolve(t, P0, "Arcane Amphisbaena", &[]);
        }),
        ("Campus Crier", 2, |t| {
            let crier = t.graveyard(P0, "Campus Crier");
            add_mana(t, P0, ManaType::C, 1);
            t.activate(P0, crier, 0, &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.zone(crier), Zone::Exile);
        }),
        ("Repurposed Enforcer", 3, |t| {
            // "Whenever this creature attacks, empower Jace X, where X is the number of
            // creatures you control."
            let enforcer = t.battlefield(P0, "Repurposed Enforcer");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            attack_with(t, &[(enforcer, Entity::Player(P1))]);
            t.resolve_all();
        }),
    ];
    for (name, n, play) in run {
        supported(name);
        let mut t = TestGame::new(2);
        play(&mut t);
        let j = jaces(&t, P0);
        assert_eq!(j.len(), 1, "{name}");
        let o = t.obj(j[0]);
        assert_eq!(o.chars.name, "Jace Token", "{name}");
        assert_eq!(o.chars.colors, ColorSet::single(Color::Blue), "{name}");
        assert_eq!(o.chars.loyalty.unwrap_or(0), 0, "{name}");
        assert_eq!(loyalty(&t, j[0]), n, "{name}");
        assert_eq!(loyalty_costs(&t, j[0]), vec![-1, -3], "{name}");
        assert!(jaces(&t, P1).is_empty());
    }
    // What its two abilities do.
    let mut t = TestGame::new(2);
    cast_resolve(&mut t, P0, "Protege's Awakening", &[]);
    let jace = jaces(&t, P0)[0];
    let (hand, graveyard) = (t.hand_size(P0), t.graveyard_size(P0));
    use_loyalty(&mut t, P0, jace, -3, &[]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(loyalty(&t, jace), 3);
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    let top = *t.g.player(P0).library.last().unwrap();
    t.answer(
        P0,
        DecisionKind::Surveil,
        mtg_engine::decision::Answer::Split(vec![], vec![top]),
    );
    use_loyalty(&mut t, P0, jace, -1, &[]);
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), graveyard + 1);
    assert_eq!(loyalty(&t, jace), 2);
}

#[test]
fn empowering_jace_uses_the_jace_token_you_have() {
    cr!("701.71a");
    ruling!(
        "Academic Ascent",
        "If you control a Jace planeswalker token, you can't choose to create a new one when you empower Jace. You have to put the loyalty counters on your existing Jace planeswalker token."
    );
    supported("The Theorist, Jace Beleren");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Academic Ascent", &[e(bears)]);
    let jace = jaces(&t, P0)[0];
    let from = t.asked().len();
    cast_resolve(&mut t, P0, "Academic Ascent", &[e(bears)]);
    assert_eq!(jaces(&t, P0), vec![jace]);
    assert_eq!(loyalty(&t, jace), 4);
    // Nobody was asked whether to create another, or which one to use.
    assert!(
        t.asked()[from..].iter().all(|(_, d)| !matches!(
            d,
            mtg_engine::decision::Decision::YesNo { .. }
                | mtg_engine::decision::Decision::ChooseOption { .. }
                | mtg_engine::decision::Decision::ChooseEntities { .. }
        )),
        "{:?}",
        &t.asked()[from..]
    );
    // With several Jace planeswalker tokens (the second is a copy of The Theorist, Jace
    // Beleren), you choose one of them, whichever it is.
    let theorist = t.battlefield(P1, "The Theorist, Jace Beleren");
    let copy = token_copy(&mut t, P0, theorist)
        .into_iter()
        .find(|x| *x != jace)
        .unwrap();
    assert_eq!(jaces(&t, P0).len(), 2);
    assert_eq!(loyalty(&t, copy), 3);
    t.answer_choose(P0, &[e(copy)]);
    cast_resolve(&mut t, P0, "Academic Ascent", &[e(bears)]);
    assert_eq!((loyalty(&t, jace), loyalty(&t, copy)), (4, 5));
    t.answer_choose(P0, &[e(jace)]);
    cast_resolve(&mut t, P0, "Academic Ascent", &[e(bears)]);
    assert_eq!((loyalty(&t, jace), loyalty(&t, copy)), (6, 5));
    assert_eq!(jaces(&t, P0).len(), 2);
}

#[test]
fn empowering_jace_ignores_nontoken_jaces_but_not_token_copies() {
    cr!("701.71a", "707.2");
    ruling!(
        "Academic Ascent",
        "Empower Jace won't let you put loyalty counters on nontoken Jace planeswalkers. However, if you control a Jace planeswalker token that you got another way"
    );
    // P0 has the card The Theorist, Jace Beleren: a token is made all the same.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theorist = t.battlefield(P0, "The Theorist, Jace Beleren");
    cast_resolve(&mut t, P0, "Academic Ascent", &[e(bears)]);
    assert_eq!(loyalty(&t, theorist), 3);
    assert_eq!(jaces(&t, P0).len(), 1);
    assert_eq!(loyalty(&t, jaces(&t, P0)[0]), 2);
    // P0 has a token that's a copy of P1's: it gets the counters, and no token is made.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "The Theorist, Jace Beleren");
    let copy = token_copy(&mut t, P0, theirs)[0];
    cast_resolve(&mut t, P0, "Academic Ascent", &[e(bears)]);
    assert_eq!(jaces(&t, P0), vec![copy]);
    assert_eq!(loyalty(&t, copy), 5);
    assert_eq!(loyalty(&t, theirs), 3);
}

#[test]
fn jace_isnt_empowered_by_a_spell_whose_only_target_is_illegal() {
    cr!("608.2b", "701.71a");
    ruling!(
        "Academic Ascent",
        "Some spells and abilities that empower Jace may require targets. If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. You won't empower Jace."
    );
    // Academic Ascent's target leaves; with it still there, Jace is empowered.
    for leaves in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        cast_new(&mut t, P0, "Academic Ascent", &[e(bears)]);
        if leaves {
            destroy(&mut t, bears);
        }
        t.resolve_all();
        assert_eq!(jaces(&t, P0).len(), usize::from(!leaves));
    }
    // The same for Rewrite Regrets, whose target is a card in a graveyard.
    let mut t = TestGame::new(2);
    let card = t.graveyard(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Rewrite Regrets", &[e(card)]);
    crate::r_s05_common::move_to(&mut t, card, Zone::Exile);
    t.resolve_all();
    assert!(jaces(&t, P0).is_empty());
    assert_eq!(t.zone(card), Zone::Exile);
}

#[test]
fn a_planeswalker_with_no_loyalty_stays_with_sanctum_lurker() {
    cr!("704.5i", "606.3", "606.6");
    ruling!(
        "Sanctum Lurker",
        "If a planeswalker you control has zero loyalty counters while you control Sanctum Lurker, it will not be put into its owner's graveyard. You may still activate abilities of that planeswalker that cost [0] or that add counters to it as a cost, such as the one granted by Sanctum Lurker."
    );
    supported("Sanctum Lurker");
    let mut t = TestGame::new(2);
    let lurker = enter(&mut t, P0, "Sanctum Lurker");
    t.resolve_all();
    let jace = jaces(&t, P0)[0];
    assert_eq!(loyalty(&t, jace), 1);
    use_loyalty(&mut t, P0, jace, -1, &[]);
    t.resolve_all();
    assert_eq!(loyalty(&t, jace), 0);
    assert!(t.on_battlefield(jace));
    // A second planeswalker with no loyalty, which has an ability that costs [0].
    let ajani = t.battlefield(P0, "Ajani Resolute");
    set_loyalty(&mut t, ajani, 0);
    t.settle();
    assert!(t.on_battlefield(ajani));
    assert!(can_loyalty(&mut t, P0, ajani, 0));
    assert!(can_loyalty(&mut t, P0, ajani, 2));
    assert!(!can_loyalty(&mut t, P0, ajani, -4));
    let life = t.life(P0);
    use_loyalty(&mut t, P0, ajani, 0, &[]);
    t.resolve_all();
    assert_eq!(t.life(P0), life + 1);
    // Next turn, the Jace with no loyalty: "[+2]: This planeswalker deals 1 damage to each
    // opponent and you gain 1 life."
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(!can_loyalty(&mut t, P0, jace, -1));
    let (mine, theirs) = (t.life(P0), t.life(P1));
    use_loyalty(&mut t, P0, jace, 2, &[]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (mine + 1, theirs - 1));
    assert_eq!(loyalty(&t, jace), 2);
    // Without the Lurker, a planeswalker with no loyalty goes to the graveyard; P1's always
    // did.
    let theirs = t.battlefield(P1, "Ajani Resolute");
    set_loyalty(&mut t, theirs, 0);
    set_loyalty(&mut t, ajani, 0);
    t.settle();
    assert!(!t.on_battlefield(theirs));
    assert!(t.on_battlefield(ajani));
    destroy(&mut t, lurker);
    assert!(!t.on_battlefield(ajani));
}

#[test]
fn jaces_machinations_keeps_one_loyalty_activation_a_turn() {
    cr!("606.3");
    ruling!(
        "Jace's Machinations",
        "You may still activate only one loyalty ability of each permanent you control during the turn you cast Jace's Machinations."
    );
    supported("Jace's Machinations");
    let mut t = TestGame::new(2);
    let theorist = t.battlefield(P0, "The Theorist, Jace Beleren");
    t.set_step(P1, Step::Upkeep);
    assert!(!can_loyalty(&mut t, P0, theorist, 1));
    cast_resolve(&mut t, P0, "Jace's Machinations", &[]);
    let jace = jaces(&t, P0)[0];
    assert_eq!(loyalty(&t, jace), 8);
    // On P1's turn: one ability of the token, then none of its others.
    use_loyalty(&mut t, P0, jace, -1, &[]);
    assert!(!can_loyalty(&mut t, P0, jace, -1));
    assert!(!can_loyalty(&mut t, P0, jace, -3));
    // The other Jace has its own, even with an ability on the stack.
    use_loyalty(&mut t, P0, theorist, 1, &[]);
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert!(!can_loyalty(&mut t, P0, jace, -1));
    assert!(!can_loyalty(&mut t, P0, theorist, 1));
    // Cast on your own turn, after an ability was activated: still only that one.
    let mut t = TestGame::new(2);
    let theorist = t.battlefield(P0, "The Theorist, Jace Beleren");
    use_loyalty(&mut t, P0, theorist, 1, &[]);
    t.resolve_all();
    cast_resolve(&mut t, P0, "Jace's Machinations", &[]);
    assert!(!can_loyalty(&mut t, P0, theorist, 1));
    let jace = jaces(&t, P0)[0];
    assert!(can_loyalty(&mut t, P0, jace, -1));
}

#[test]
fn way_of_the_mind_sculptor_draws_before_the_loyalty_ability_resolves() {
    cr!("603.3b", "608.1", "606.4");
    ruling!(
        "Way of the Mind Sculptor",
        "You will draw the card before the loyalty ability that you activated resolves."
    );
    supported("Way of the Mind Sculptor");
    let mut t = TestGame::new(2);
    let way = enter(&mut t, P0, "Way of the Mind Sculptor");
    t.resolve_all();
    let jace = jaces(&t, P0)[0];
    assert_eq!(loyalty(&t, jace), 5);
    // "[−3]: Draw a card."
    let hand = t.hand_size(P0);
    use_loyalty(&mut t, P0, jace, -3, &[]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    assert_eq!(abilities_from(&t, way), vec![top_of_stack(&t)]);
    t.resolve();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(abilities_from(&t, jace).len(), 1);
    t.resolve();
    assert_eq!(t.hand_size(P0), hand + 2);
    // An ability that removes a single counter doesn't make it trigger.
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    use_loyalty(&mut t, P0, jace, -1, &[]);
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn way_of_the_pyromancers_loyalty_ability_isnt_a_mana_ability() {
    cr!("605.1a", "606.3");
    ruling!(
        "Way of the Pyromancer",
        "Loyalty abilities can't be mana abilities. The ability granted by Way of the Pyromancer uses the stack and can be countered or otherwise responded to. Like all loyalty abilities, it can be activated only once per turn, during your main phase, when the stack is empty"
    );
    supported("Way of the Pyromancer");
    let mut t = TestGame::new(2);
    enter(&mut t, P0, "Way of the Pyromancer");
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    let jace = jaces(&t, P0)[0];
    assert_eq!(loyalty_costs(&t, jace), vec![-1, -3, 1]);
    // It uses the stack: no mana until it resolves.
    use_loyalty(&mut t, P0, jace, 1, &[]);
    assert_eq!(t.stack_len(), 1);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    assert_eq!(loyalty(&t, jace), 3);
    // Once a turn, counting the permanent's other loyalty abilities.
    assert!(!can_loyalty(&mut t, P0, jace, 1));
    assert!(!can_loyalty(&mut t, P0, jace, -1));
    t.resolve();
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 1);
    assert!(!can_loyalty(&mut t, P0, jace, 1));
    // Only in your main phase, with an empty stack.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!can_loyalty(&mut t, P0, jace, 1));
    t.advance_to(P0, Step::Upkeep);
    assert!(!can_loyalty(&mut t, P0, jace, 1));
    t.advance_to(P0, Step::PrecombatMain);
    assert!(can_loyalty(&mut t, P0, jace, 1));
    cast_new(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert!(!can_loyalty(&mut t, P0, jace, 1));
    t.resolve_all();
    // It can be countered: Stifle ("Counter target activated or triggered ability. (Mana
    // abilities can't be targeted.)").
    use_loyalty(&mut t, P0, jace, 1, &[]);
    let ability = top_of_stack(&t);
    cast_resolve(&mut t, P1, "Stifle", &[e(ability)]);
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    assert_eq!(loyalty(&t, jace), 4);
}

#[test]
fn ajani_unrelentings_cadet_is_there_for_the_ability_that_made_it() {
    cr!("603.3b", "611.2c", "606.4");
    ruling!(
        "Ajani Unrelenting",
        "The creature token created by Ajani's first ability will always enter the battlefield before the loyalty ability that caused it to trigger resolves. Importantly, this means that if you activate his first loyalty ability, the token created will get +1/+0 and gain haste until end of turn."
    );
    supported("Ajani Unrelenting");
    let mut t = TestGame::new(2);
    let ajani = t.battlefield(P0, "Ajani Unrelenting");
    use_loyalty(&mut t, P0, ajani, 1, &[]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    let cadets = named(&t, P0, "Cadet");
    assert_eq!(cadets.len(), 1);
    assert_eq!(t.stack_len(), 1);
    assert_eq!(t.pt(cadets[0]), (2, 2));
    t.resolve();
    assert_eq!(t.pt(cadets[0]), (3, 2));
    assert!(crate::r_s07_common::has_kw(
        &t,
        cadets[0],
        KeywordKind::Haste
    ));
    t.advance_to(P0, Step::BeginningOfCombat);
    assert!(crate::r_s02_common::can_attack(&mut t, cadets[0]));
    // The same with "−2: Discard your hand, then draw a card for each creature you control":
    // the Cadet made by activating it counts.
    let mut t = TestGame::new(2);
    let ajani = t.battlefield(P0, "Ajani Unrelenting");
    t.battlefield(P0, "Grizzly Bears");
    use_loyalty(&mut t, P0, ajani, -2, &[]);
    t.resolve_all();
    assert_eq!(creatures(&t, P0).len(), 2);
    assert_eq!(t.hand_size(P0), 2);
}

#[test]
fn ajani_resolute_and_the_pridemate_count_each_lifelinker() {
    cr!("510.2", "702.15e", "603.2c");
    ruling!(
        "Ajani Resolute",
        "If more than one creature you control with lifelink deals combat damage at the same time, you will gain life that many times, and Ajani's first ability (as well as Ajani's Pridemate's ability) will trigger that many times."
    );
    supported("Ajani Resolute");
    let mut t = TestGame::new(2);
    let ajani = t.battlefield(P0, "Ajani Resolute");
    set_loyalty(&mut t, ajani, 5);
    use_loyalty(&mut t, P0, ajani, -4, &[]);
    t.resolve_all();
    let mate = named(&t, P0, "Ajani's Pridemate")[0];
    assert_eq!((loyalty(&t, ajani), t.pt(mate)), (1, (2, 2)));
    let hawk = t.battlefield(P0, "Healer's Hawk");
    let child = t.battlefield(P0, "Child of Night");
    attack_with(
        &mut t,
        &[(hawk, Entity::Player(P1)), (child, Entity::Player(P1))],
    );
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(t.life(P0), 23);
    assert_eq!(abilities_from(&t, ajani).len(), 2);
    assert_eq!(abilities_from(&t, mate).len(), 2);
    t.resolve_all();
    assert_eq!(loyalty(&t, ajani), 3);
    assert_eq!(t.pt(mate), (4, 4));
}

#[test]
fn ajani_resolutes_pridemate_token_has_no_mana_cost() {
    cr!("111.4", "202.3a", "111.3");
    ruling!(
        "Ajani Resolute",
        "Unlike the card Ajani's Pridemate, the token has no mana cost. Its mana value is 0."
    );
    let mut t = TestGame::new(2);
    let ajani = t.battlefield(P0, "Ajani Resolute");
    set_loyalty(&mut t, ajani, 5);
    use_loyalty(&mut t, P0, ajani, -4, &[]);
    t.resolve_all();
    let token = named(&t, P0, "Ajani's Pridemate")[0];
    let card = t.battlefield(P0, "Ajani's Pridemate");
    assert!(t.obj(token).chars.mana_cost.is_none());
    assert_eq!(crate::r_s08_common::mana_value(&t, token), 0);
    assert_eq!(crate::r_s08_common::mana_value(&t, card), 2);
    assert!(tokens(&t, P0).contains(&token));
}

#[test]
fn the_theorist_draws_after_the_opponents_normal_draw() {
    cr!("504.1", "603.2b");
    ruling!(
        "The Theorist, Jace Beleren",
        "Your opponent will draw the card they normally draw in their draw step before you draw a card from Jace's first ability."
    );
    supported("The Theorist, Jace Beleren");
    let mut t = TestGame::new(2);
    let jace = t.battlefield(P0, "The Theorist, Jace Beleren");
    let (mine, theirs) = (t.hand_size(P0), t.hand_size(P1));
    t.advance_to(P1, Step::Draw);
    t.settle();
    // P1's draw is done; Jace's ability is on the stack.
    assert_eq!(t.hand_size(P1), theirs + 1);
    assert_eq!(t.hand_size(P0), mine);
    assert_eq!(abilities_from(&t, jace).len(), 1);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), mine + 1);
    assert_eq!(t.hand_size(P1), theirs + 1);
    // Not in your own draw step.
    t.advance_to(P0, Step::Draw);
    t.settle();
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn violent_echoes_counts_damage_beyond_a_planeswalkers_loyalty() {
    cr!("120.10", "120.3c", "701.71a");
    ruling!(
        "Violent Echoes",
        "For a planeswalker, excess damage means damage in excess of the planeswalker's loyalty (the number of loyalty counters it has on it)."
    );
    supported("Violent Echoes");
    // 6 damage to a planeswalker with 4 loyalty: Jace gets 2. With 6 or 7 there's no excess,
    // and no Jace. The loyalty is the counters on it, not the printed number (3).
    for (n, excess) in [(4, 2), (1, 5), (6, 0), (7, 0)] {
        let mut t = TestGame::new(2);
        let walker = t.battlefield(P1, "The Theorist, Jace Beleren");
        set_loyalty(&mut t, walker, n);
        cast_resolve(&mut t, P0, "Violent Echoes", &[e(walker)]);
        assert_eq!(t.on_battlefield(walker), n > 6);
        let j = jaces(&t, P0);
        assert_eq!(j.len(), usize::from(excess > 0), "loyalty {n}");
        if excess > 0 {
            assert_eq!(loyalty(&t, j[0]), excess, "loyalty {n}");
        }
    }
    // Excess damage to a creature is counted from its toughness (Hill Giant, 3/3).
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Violent Echoes", &[e(giant)]);
    assert_eq!(loyalty(&t, jaces(&t, P0)[0]), 3);
}

#[test]
fn teyo_puts_both_counters_on_a_creature_planeswalker() {
    cr!("608.2c", "300.2");
    // Gideon Blackblade: "During your turn, Gideon Blackblade is a 4/4 Human Soldier creature
    // with indestructible that's still a planeswalker."
    for (teyo, keyword) in [
        ("Teyo, Diamondblade Mage", KeywordKind::Deathtouch),
        ("Teyo, Lightshield Expert", KeywordKind::Hexproof),
    ] {
        ruling!(
            "Teyo, Diamondblade Mage",
            "If the target permanent is somehow both a creature and a planeswalker as Teyo's last ability resolves, it will get both kinds of counters."
        );
        ruling!(
            "Teyo, Lightshield Expert",
            "If the target permanent is somehow both a creature and a planeswalker as Teyo's last ability resolves, it will get both kinds of counters."
        );
        supported(teyo);
        let mut t = TestGame::new(2);
        let gideon = t.battlefield(P0, "Gideon Blackblade");
        t.answer_targets(P0, &[e(gideon)]);
        enter(&mut t, P0, teyo);
        t.resolve_all();
        assert_eq!(plus1(&t, gideon), 1, "{teyo}");
        assert_eq!(loyalty(&t, gideon), 5, "{teyo}");
        assert!(crate::r_s07_common::has_kw(&t, gideon, keyword), "{teyo}");
        // On P1's turn he's only a planeswalker.
        let mut t = TestGame::new(2);
        let gideon = t.battlefield(P0, "Gideon Blackblade");
        t.set_step(P1, Step::PrecombatMain);
        t.answer_targets(P0, &[e(gideon)]);
        enter(&mut t, P0, teyo);
        t.resolve_all();
        assert_eq!(plus1(&t, gideon), 0, "{teyo}");
        assert_eq!(loyalty(&t, gideon), 5, "{teyo}");
    }
}

/// The proliferate choices asked of P0 since decision `from`.
fn proliferations(t: &TestGame, from: usize) -> usize {
    t.asked()[from..]
        .iter()
        .filter(|(p, d)| {
            *p == P0
                && matches!(d, mtg_engine::decision::Decision::ChooseEntities { prompt, .. }
                    if prompt.to_lowercase().contains("proliferate"))
        })
        .count()
}

#[test]
fn tams_x_is_determined_once_as_the_ability_resolves() {
    cr!("608.2h", "701.34a");
    ruling!(
        "Tam, the Possibility",
        "The value of X is determined only once, as Tam's last ability resolves."
    );
    supported("Tam, the Possibility");
    // Two planeswalker types as it's activated; `destroyed` of them leave in response.
    for (destroyed, x) in [(0, 2), (1, 1), (2, 0)] {
        let mut t = TestGame::new(2);
        let tam = t.battlefield(P0, "Tam, the Possibility");
        let ajani = t.battlefield(P0, "Ajani Resolute");
        let jace = t.battlefield(P0, "The Theorist, Jace Beleren");
        t.battlefield(P0, "Jace, Wielder of Mysteries"); // a second Jace: no new type
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.add_counters(e(bears), counters::PLUS1, 1, None);
        for ty in [
            ManaType::W,
            ManaType::U,
            ManaType::B,
            ManaType::R,
            ManaType::G,
        ] {
            add_mana(&mut t, P0, ty, 1);
        }
        t.activate(P0, tam, 0, &[]).unwrap();
        if destroyed >= 1 {
            destroy(&mut t, ajani);
        }
        if destroyed == 2 {
            destroy(&mut t, jace);
            let other = named(&t, P0, "Jace, Wielder of Mysteries")[0];
            destroy(&mut t, other);
        }
        for _ in 0..3 {
            t.answer_choose(P0, &[e(bears)]);
        }
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(proliferations(&t, from), x, "{destroyed} destroyed");
        assert_eq!(plus1(&t, bears), 1 + x as u32);
    }
}
