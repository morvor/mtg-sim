//! Rulings item `rulings-oct26-1` — static abilities, costs and lands of Reality Fracture and
//! its Commander decks: Ghalta the Immovable and Ghalta the Unstoppable, Darksteel Angel,
//! Draconic Visitor, Loot, Omnath, the Commons and Turbulent lands, and the tokens' types.

use crate::r_oct26_1_common::*;
use crate::r_p046_common::{cost_to_cast, others_asked_since, pool, printed_mana_value};
use crate::r_p079_common::concede;
use crate::r_p108_common::two_headed_giant;
use crate::r_s01_common::{attack_with, stack_library, supported, tokens};
use crate::r_s02_common::{create_token, destroy};
use crate::r_s04_common::add_mana;
use crate::r_s05_common::{enter, move_to};
use crate::r_s07_common::damage_on;
use crate::r_s24_common::enter_together;
use mtg_engine::decision::Answer;
use mtg_engine::game::GameResult;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const IMMOVABLE: &str = "Ghalta the Immovable";
const UNSTOPPABLE: &str = "Ghalta the Unstoppable";

/// The two Ghaltas, each with the color of its cost and a creature whose toughness or power
/// (Darksteel Colossus, 11/11) is more than all of the generic mana.
const GHALTAS: [(&str, ManaType, &str); 2] = [
    (IMMOVABLE, ManaType::W, "Darksteel Colossus"),
    (UNSTOPPABLE, ManaType::G, "Darksteel Colossus"),
];

#[test]
fn the_ghaltas_cant_cost_less_than_their_colored_mana() {
    cr!("601.2f", "118.7a");
    ruling!(
        "Ghalta the Immovable",
        "Ghalta the Immovable's cost reduction ability can't reduce the total cost to cast the spell below {W}."
    );
    ruling!(
        "Ghalta the Unstoppable",
        "Ghalta the Unstoppable's cost reduction ability can't reduce the total cost to cast the spell below {G}."
    );
    for (name, color, big) in GHALTAS {
        supported(name);
        supported(big);
        let mut t = TestGame::new(2);
        t.battlefield(P0, big);
        t.battlefield(P0, big);
        let s = t.hand(P0, name);
        // Plenty of mana of the other types doesn't pay the colored symbol ...
        for other in [
            ManaType::W,
            ManaType::U,
            ManaType::B,
            ManaType::R,
            ManaType::G,
            ManaType::C,
        ] {
            if other != color {
                add_mana(&mut t, P0, other, 9);
            }
        }
        assert!(t.cast(P0, s).try_go().is_err(), "{name} without {color:?}");
        // ... one mana of the color, and nothing else, does.
        t.g.players[0].mana_pool = Default::default();
        add_mana(&mut t, P0, color, 1);
        t.cast(P0, s).go();
        assert_eq!(pool(&t, P0), 0, "{name}");
        assert_eq!(t.zone(s), Zone::Stack, "{name}");
    }
}

#[test]
fn the_ghaltas_keep_their_mana_value() {
    cr!("202.3", "601.2f");
    ruling!(
        "Ghalta the Immovable",
        "Ghalta the Immovable's mana value doesn't change no matter what the greatest toughness of creatures you control is."
    );
    ruling!(
        "Ghalta the Unstoppable",
        "Ghalta the Unstoppable's mana value doesn't change no matter what the greatest power of creatures you control is."
    );
    for (name, _, big) in GHALTAS {
        let mv = printed_mana_value(name);
        assert_eq!(mv, 9, "{name}");
        let mut t = TestGame::new(2);
        t.battlefield(P0, big);
        let s = t.hand(P0, name);
        assert_eq!(t.g.mana_value_of(s), mv, "{name} in hand");
        assert_eq!(cost_to_cast(&mut t, P0, s, &[]), Some(1), "{name}");
        assert_eq!(t.g.mana_value_of(t.g.current(s)), mv, "{name} on the stack");
        t.resolve_all();
        assert!(t.on_battlefield(s), "{name}");
        assert_eq!(t.g.mana_value_of(t.g.current(s)), mv, "{name}");
    }
}

#[test]
fn nobody_acts_while_a_ghalta_is_cast() {
    cr!("601.2", "601.2f");
    ruling!(
        "Ghalta the Immovable",
        "Once you announce you're casting a spell, no player may take actions until the spell has been paid for. Notably, opponents can't try to reduce the toughness of creatures you control."
    );
    ruling!(
        "Ghalta the Unstoppable",
        "Once you announce you're casting a spell, no player may take actions until the spell has been paid for. Notably, opponents can't try to reduce the power of creatures you control."
    );
    // Hill Giant (3/3), and P1 with a Shock and the mana for it.
    for (name, _, _) in GHALTAS {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Hill Giant");
        t.lands(P1, "Mountain", 1);
        t.hand(P1, "Shock");
        let s = t.hand(P0, name);
        let from = t.asked().len();
        assert_eq!(cost_to_cast(&mut t, P0, s, &[]), Some(6), "{name}");
        let others = others_asked_since(&t, from, P0);
        assert!(others.is_empty(), "{name}: {others:?}");
        assert_eq!(t.zone(s), Zone::Stack);
    }
}

#[test]
fn the_ghaltas_costs_are_locked_in_before_mana_abilities() {
    cr!("601.2f", "601.2g", "601.2h");
    ruling!(
        "Ghalta the Immovable",
        "Once you determine the cost to cast Ghalta the Immovable, you may activate mana abilities to pay that cost. If the greatest toughness of creatures you control changes while activating mana abilities, the cost to cast Ghalta remains what you previously determined."
    );
    ruling!(
        "Ghalta the Unstoppable",
        "Once you determine the cost to cast Ghalta the Unstoppable, you may activate mana abilities to pay that cost. If the greatest power of creatures you control changes while activating mana abilities, the cost to cast Ghalta remains what you previously determined."
    );
    // Craw Wurm is 6/4 and Horned Turtle 1/4. The only creature is sacrificed to Ashnod's
    // Altar ("Sacrifice a creature: Add {C}{C}") for two of the mana.
    for (name, land, creature, wastes) in [
        (IMMOVABLE, "Plains", "Horned Turtle", 2), // {8}{W} less {4}: {4}{W}
        (UNSTOPPABLE, "Forest", "Craw Wurm", 0),   // {8}{G} less {6}: {2}{G}
    ] {
        supported("Ashnod's Altar");
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, creature);
        t.battlefield(P0, "Ashnod's Altar");
        t.lands(P0, land, 1);
        t.lands(P0, "Wastes", wastes);
        let s = t.hand(P0, name);
        t.cast(P0, s).go();
        assert_eq!(t.zone(s), Zone::Stack, "{name}");
        assert!(!t.on_battlefield(c), "{name}: sacrificed for mana");
        assert_eq!(pool(&t, P0), 0, "{name}");
        // Without the creature, the same lands and four more don't pay for it.
        let mut t = TestGame::new(2);
        t.lands(P0, land, 1);
        t.lands(P0, "Wastes", wastes + 4);
        let s = t.hand(P0, name);
        assert!(t.cast(P0, s).try_go().is_err(), "{name}");
    }
}

#[test]
fn the_ghaltas_count_maro_after_leaving_the_hand() {
    cr!("601.2a", "601.2f");
    ruling!(
        "Ghalta the Immovable",
        "The first step of casting a spell is to move it to the stack. If this causes the greatest toughness of creatures you control to change (perhaps because you control a creature whose toughness is determined by the number of cards in your hand), that new toughness will be used to determine the cost reduction."
    );
    ruling!(
        "Ghalta the Unstoppable",
        "The first step of casting a spell is to move it to the stack. If this causes the greatest power of creatures you control to change (perhaps because you control a creature whose power is determined by the number of cards in your hand), that new power will be used to determine the cost reduction."
    );
    // Maro is 5/5 with Ghalta and four other cards in hand, and 4/4 once Ghalta is on the
    // stack: {4} and the colored mana.
    supported("Maro");
    for (name, _, _) in GHALTAS {
        let mut t = TestGame::new(2);
        let maro = t.battlefield(P0, "Maro");
        let s = t.hand(P0, name);
        for _ in 0..4 {
            t.hand(P0, "Grizzly Bears");
        }
        assert_eq!(t.pt(maro), (5, 5));
        assert_eq!(cost_to_cast(&mut t, P0, s, &[]), Some(5), "{name}");
        assert_eq!(t.pt(maro), (4, 4));
    }
}

#[test]
fn ghalta_the_immovable_changes_combat_damage_not_power() {
    cr!("510.1a");
    ruling!(
        "Ghalta the Immovable",
        "Ghalta the Immovable's last ability doesn't actually change any creature's power. It changes only the amount of combat damage the creature assigns. All other rules and effects that check power or toughness use the real values, even if they cause damage \"equal to a creature's power\" to be dealt."
    );
    supported("Compel Brutality");
    let mut t = TestGame::new(2);
    t.battlefield(P0, IMMOVABLE);
    // Horned Turtle (1/4) assigns 4 combat damage, but its power is 1 ...
    let turtle = t.battlefield(P0, "Horned Turtle");
    // ... and Craw Wurm (6/4), whose toughness isn't greater, assigns 6.
    let wurm = t.battlefield(P0, "Craw Wurm");
    t.attack(&[(turtle, P1.into()), (wurm, P1.into())], &[]);
    assert_eq!(t.life(P1), 20 - 4 - 6);
    assert_eq!(t.pt(turtle), (1, 4));
    // "Target creature you control deals damage equal to its power to target creature": 1.
    t.advance_to(P0, Step::PostcombatMain);
    let giant = t.battlefield(P1, "Hill Giant");
    crate::r_s29_common::choose_modes(&mut t, P0, &[0]);
    cast_resolve(&mut t, P0, "Compel Brutality", &[e(turtle), e(giant)]);
    assert!(t.on_battlefield(giant));
    assert_eq!(damage_on(&t, giant), 1);
}

#[test]
fn loot_the_anomaly_assigns_damage_as_though_his_power_were_positive() {
    cr!("510.1a", "107.1b", "609.4");
    ruling!(
        "Loot, the Anomaly",
        "Loot's first ability doesn't change his power. It changes only the amount of combat damage he assigns. All other rules and effects that check his power use the real value, even if they cause damage \"equal to a creature's power\" to be dealt. In that case, if Loot's power is negative, no damage is dealt."
    );
    supported("Loot, the Anomaly");
    let mut t = TestGame::new(2);
    let loot = t.battlefield(P0, "Loot, the Anomaly");
    assert_eq!(t.pt(loot), (-2, 4));
    t.attack(&[(loot, P1.into())], &[]);
    assert_eq!(t.life(P1), 18, "2 combat damage");
    assert_eq!(t.pt(loot), (-2, 4), "his power is still -2");
    // Damage equal to his power: none.
    t.advance_to(P0, Step::PostcombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    crate::r_s29_common::choose_modes(&mut t, P0, &[0]);
    cast_resolve(&mut t, P0, "Compel Brutality", &[e(loot), e(bears)]);
    assert!(t.in_graveyard(P0, "Compel Brutality"));
    assert!(t.on_battlefield(bears));
    assert_eq!(damage_on(&t, bears), 0);
    // A rule or effect that checks his power uses -2: Eardrum Rattler can target him
    // ("power 2 or less").
    let rattler = t.battlefield(P0, "Eardrum Rattler");
    add_mana(&mut t, P0, ManaType::C, 1);
    assert!(t.activate(P0, rattler, 0, &[e(loot)]).is_ok());
}

#[test]
fn loot_deals_damage_equal_to_his_toughness_even_with_negative_power() {
    cr!("510.1a", "510.1b");
    ruling!(
        "Loot, the Anomaly",
        "If another effect causes Loot to deal combat damage equal to his toughness rather than his power, use his toughness to determine how much combat damage to assign, even if he also has negative power."
    );
    // Assault Formation ("Each creature you control assigns combat damage equal to its
    // toughness rather than its power.") and Ghalta the Immovable ("... with toughness
    // greater than its power ...").
    for effect in ["Assault Formation", IMMOVABLE] {
        supported(effect);
        let mut t = TestGame::new(2);
        let loot = t.battlefield(P0, "Loot, the Anomaly");
        t.battlefield(P0, effect);
        t.attack(&[(loot, P1.into())], &[]);
        assert_eq!(t.pt(loot), (-2, 4));
        assert_eq!(t.life(P1), 16, "{effect}: his toughness, 4");
        // The order the two came into effect in makes no difference.
        let mut t = TestGame::new(2);
        t.battlefield(P0, effect);
        let loot = t.battlefield(P0, "Loot, the Anomaly");
        t.attack(&[(loot, P1.into())], &[]);
        assert_eq!(t.life(P1), 16, "{effect}: his toughness, 4");
    }
}

// --- Darksteel Angel ----------------------------------------------------------------------------

const ANGEL: &str = "Darksteel Angel";

#[test]
fn darksteel_angel_stops_every_way_of_losing_and_of_an_opponent_winning() {
    cr!("104.3b", "104.3c", "104.3d", "104.3e", "104.2b", "704.5a", "704.5b", "704.5c");
    ruling!(
        "Darksteel Angel",
        "No game effect can cause you to lose the game or cause any opponent to win the game while you control Darksteel Angel. It doesn't matter whether you have 0 or less life, you're forced to draw a card while your library is empty, you have ten or more poison counters, and so on. You keep playing."
    );
    supported(ANGEL);
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, ANGEL);
    // 0 or less life.
    t.g.lose_life(P0, 25);
    t.settle();
    assert_eq!(t.life(P0), -5);
    assert!(!t.has_lost(P0) && t.g.result.is_none());
    // A draw from an empty library.
    t.g.players[0].library.clear();
    t.g.draw_cards(P0, 1);
    t.settle();
    assert!(!t.has_lost(P0) && t.g.result.is_none());
    // Ten poison counters.
    t.g.add_counters(Entity::Player(P0), counters::POISON, 10, None);
    t.settle();
    assert!(!t.has_lost(P0) && t.g.result.is_none());
    // "Target player loses the game."
    supported("Door to Nothingness");
    let door = t.battlefield(P1, "Door to Nothingness");
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
    ] {
        add_mana(&mut t, P1, ty, 2);
    }
    t.activate(P1, door, 0, &[P0.into()]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(door), "sacrificed");
    assert!(!t.has_lost(P0) && t.g.result.is_none());
    // An opponent "win[s] the game".
    supported("Felidar Sovereign");
    t.battlefield(P1, "Felidar Sovereign");
    t.g.gain_life(P1, 30);
    t.advance_to(P1, Step::Draw);
    assert!(t.g.result.is_none());
    // You keep playing until the Angel is gone.
    move_to(&mut t, angel, Zone::Exile);
    t.settle();
    assert!(t.has_lost(P0));
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P1])));
    // Without the Angel, Felidar Sovereign wins the game (the other causes:
    // `r_oct26_1_review::what_darksteel_angel_stops_ends_the_game_without_her`).
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Felidar Sovereign");
    t.g.gain_life(P1, 30);
    t.g.run_until(10_000, |g| g.turn.active == P1 && g.turn.step == Step::Draw);
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P1])));
}

#[test]
fn darksteel_angel_doesnt_stop_a_draw() {
    cr!("104.4c");
    ruling!(
        "Darksteel Angel",
        "Effects that say the game is a draw, such as that of the card Divine Intervention, are not affected by Darksteel Angel. They'll still work."
    );
    supported("Divine Intervention");
    // P0's Angel, and Divine Intervention of either player.
    for p in [P0, P1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, ANGEL);
        let di = t.battlefield(p, "Divine Intervention");
        t.g.objects[di.0 as usize]
            .counters
            .insert("intervention".into(), 1);
        t.g.run_until(10_000, |g| {
            g.result.is_some()
                || (g.turn.active == p && g.turn.step == Step::Draw && g.turn.number > 1)
        });
        assert_eq!(t.g.result, Some(GameResult::Draw), "{p}'s");
    }
}

#[test]
fn darksteel_angel_protects_the_team_in_two_headed_giant() {
    cr!("810.8a", "810.8c", "104.3b", "104.2b");
    ruling!(
        "Darksteel Angel",
        "If you control Darksteel Angel in a Two-Headed Giant game, your team can't lose the game and the opposing team can't win the game."
    );
    let mut t = two_headed_giant();
    let angel = t.battlefield(P1, ANGEL);
    // The team at 0 life; P0 (the Angel's controller's teammate) has drawn from an empty
    // library.
    t.g.lose_life(P0, 40);
    t.g.players[0].library.clear();
    t.g.draw_cards(P0, 1);
    t.settle();
    assert!(!t.has_lost(P0) && !t.has_lost(P1));
    assert!(t.g.result.is_none());
    // An effect says the opposing team wins.
    t.battlefield(P2, "Felidar Sovereign");
    t.g.gain_life(P2, 30);
    t.advance_to(P2, Step::Draw);
    assert!(t.g.result.is_none());
    move_to(&mut t, angel, Zone::Exile);
    t.settle();
    assert!(t.has_lost(P0) && t.has_lost(P1));
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P2, P3])));
}

#[test]
fn a_player_with_darksteel_angel_can_concede() {
    cr!("104.3a", "800.4a");
    ruling!(
        "Darksteel Angel",
        "You can concede a game while Darksteel Angel on the battlefield. A concession causes you to leave the game, which then causes you to lose the game. (Once you concede, you no longer control a Darksteel Angel, so its ability can't prevent you from losing the game.)"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, ANGEL);
    concede(&mut t, P0);
    assert!(t.has_lost(P0));
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P1])));
    // In a game that goes on, the Angel left with its owner.
    let mut t = TestGame::new(3);
    let angel = t.battlefield(P0, ANGEL);
    concede(&mut t, P0);
    assert!(t.has_lost(P0) && !t.on_battlefield(angel));
    assert!(t.g.result.is_none());
}

// --- Draconic Visitor ---------------------------------------------------------------------------

const VISITOR: &str = "Draconic Visitor";

fn dragons(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    tokens(t, p)
        .into_iter()
        .filter(|id| t.obj(*id).chars.has_subtype("Dragon"))
        .collect()
}

fn assert_dragon(t: &TestGame, id: ObjectId) {
    let o = t.obj(id);
    assert_eq!(o.chars.name, "Dragon Token");
    assert_eq!(o.chars.colors, ColorSet::single(Color::Red));
    assert_eq!(o.chars.card_types.count(), 1, "a creature only");
    assert!(o.is(CardType::Creature) && !o.is(CardType::Artifact));
    let subtypes: Vec<&str> = o.chars.subtypes.iter().map(|s| s.as_str()).collect();
    assert_eq!(subtypes, ["Dragon"]);
    assert_eq!(o.chars.abilities.len(), 1, "{:?}", o.chars.abilities);
    assert!(o.has_keyword(KeywordKind::Flying));
}

#[test]
fn draconic_visitors_dragons_keep_only_what_the_effect_says_besides_the_token() {
    cr!("614.1a", "111.3");
    ruling!(
        "Draconic Visitor",
        "The tokens' characteristics are entirely replaced by 5/5 red Dragon creature tokens with flying. They don't have any abilities the tokens would have been created with. Anything else specified in the effect creating the tokens (such as tapped, attacking, \"That token gains haste,\" or \"Exile that token at end of combat\") still applies."
    );
    supported(VISITOR);
    // A Treasure token becomes a Dragon without the Treasure's ability.
    let mut t = TestGame::new(2);
    t.battlefield(P0, VISITOR);
    create_token(&mut t, P0, "Treasure");
    assert_eq!(tokens(&t, P0).len(), 1);
    let d = tokens(&t, P0)[0];
    assert_dragon(&t, d);
    assert_eq!(t.pt(d), (5, 5));
    // Kavaron Harrier: "create a 2/2 colorless Robot artifact creature token that's tapped
    // and attacking. Sacrifice that token at end of combat."
    supported("Kavaron Harrier");
    let mut t = TestGame::new(2);
    t.battlefield(P0, VISITOR);
    let harrier = t.battlefield(P0, "Kavaron Harrier");
    t.lands(P0, "Wastes", 2);
    t.answer_yes(P0, true);
    attack_with(&mut t, &[(harrier, P1.into())]);
    t.resolve_all();
    let ds = dragons(&t, P0);
    assert_eq!((ds.len(), tokens(&t, P0).len()), (1, 1), "{}", t.dump_log());
    assert_dragon(&t, ds[0]);
    assert!(t.obj(ds[0]).tapped, "tapped");
    assert!(t.g.is_attacking(ds[0]), "attacking");
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 20 - 2 - 5);
    t.resolve_all();
    assert!(!t.on_battlefield(ds[0]), "sacrificed at end of combat");
    // Kiki-Jiki's copy of Stone Golem: "except it has haste" is part of the token's
    // characteristics; "Sacrifice it at the beginning of the next end step" isn't.
    supported("Kiki-Jiki, Mirror Breaker");
    let mut t = TestGame::new(2);
    t.battlefield(P0, VISITOR);
    let kiki = t.battlefield(P0, "Kiki-Jiki, Mirror Breaker");
    let golem = t.battlefield(P0, "Stone Golem");
    t.activate(P0, kiki, 0, &[e(golem)]).unwrap();
    t.resolve_all();
    let d = tokens(&t, P0)[0];
    assert_dragon(&t, d);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(d));
}

#[test]
fn draconic_visitor_applies_to_tokens_that_will_be_created_under_your_control() {
    cr!("614.1a", "616.1", "616.1b", "614.12");
    ruling!(
        "Draconic Visitor",
        "If an effect changes under whose control a token would be created, that effect applies before Draconic Visitor's effect applies. If an effect changes under whose control a token would enter the battlefield, that effect applies after Draconic Visitor's effect is able to be applied."
    );
    // Crafty Cutpurse: "each token that would be created under an opponent's control this
    // turn is created under your control instead." P0's Visitor doesn't apply; P1's does.
    supported("Crafty Cutpurse");
    for p1_visitor in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, VISITOR);
        if p1_visitor {
            t.battlefield(P1, VISITOR);
        }
        enter(&mut t, P1, "Crafty Cutpurse");
        t.resolve_all();
        create_token(&mut t, P0, "Treasure");
        assert!(tokens(&t, P0).is_empty());
        assert_eq!(tokens(&t, P1).len(), 1);
        assert_eq!(dragons(&t, P1).len(), usize::from(p1_visitor));
    }
    // Gather Specimens: "If a creature would enter the battlefield under an opponent's
    // control this turn, it enters under your control instead." P0's Visitor makes P0's
    // Treasure a Dragon first, which then enters under P1's control.
    supported("Gather Specimens");
    let mut t = TestGame::new(2);
    t.battlefield(P0, VISITOR);
    cast_resolve(&mut t, P1, "Gather Specimens", &[]);
    create_token(&mut t, P0, "Treasure");
    assert!(tokens(&t, P0).is_empty());
    let ds = dragons(&t, P1);
    assert_eq!((ds.len(), tokens(&t, P1).len()), (1, 1));
    assert_dragon(&t, ds[0]);
}

#[test]
fn draconic_visitor_doesnt_apply_to_tokens_that_become_artifacts_as_they_enter() {
    cr!("614.1a", "701.7b", "614.12");
    ruling!(
        "Draconic Visitor",
        "If you create a nonartifact token that will be an artifact as it enters the battlefield, perhaps because of an effect such as that of Mycosynth Lattice, Draconic Visitor's effect doesn't apply to that token's creation. (This is because Draconic Visitor's effect modifies how the tokens are created, and Mycosynth Lattice's effect doesn't apply until you consider how the tokens are entering the battlefield.)"
    );
    supported("Mycosynth Lattice");
    let mut t = TestGame::new(2);
    t.battlefield(P0, VISITOR);
    t.battlefield(P0, "Mycosynth Lattice");
    let soldier = create_token(&mut t, P0, "Soldier");
    assert_eq!(tokens(&t, P0), [soldier]);
    let o = t.obj(soldier);
    assert!(o.is(CardType::Artifact), "an artifact on the battlefield");
    assert!(o.chars.has_subtype("Soldier") && !o.chars.has_subtype("Dragon"));
    assert_eq!(t.pt(soldier), (1, 1));
    // An artifact token still becomes a Dragon.
    create_token(&mut t, P0, "Treasure");
    assert_eq!(dragons(&t, P0).len(), 1);
}

// --- Omnath, and the Commons ---------------------------------------------------------------------

#[test]
fn omnath_keeps_unspent_mana_as_colorless_until_he_leaves() {
    cr!("500.5", "614.1a", "106.4");
    ruling!(
        "Omnath, Locus of the Void",
        "As long as Omnath, Locus of the Void remains under your control, you'll retain unspent mana as steps and phases end, although that mana will become colorless. This means you can add mana and spend it during a future step, phase, or turn. Once Omnath leaves your control, you'll have until the end of the current step or phase to spend the mana before it is lost."
    );
    supported("Omnath, Locus of the Void");
    let mut t = TestGame::new(2);
    let omnath = t.battlefield(P0, "Omnath, Locus of the Void");
    add_mana(&mut t, P0, ManaType::G, 2);
    assert_eq!(t.g.players[0].mana_pool.count(ManaType::G), 2);
    // The next step: two colorless mana, and +2/+2.
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!(t.g.players[0].mana_pool.count(ManaType::G), 0);
    assert_eq!(t.g.players[0].mana_pool.count(ManaType::C), 2);
    assert_eq!(t.pt(omnath), (8, 8));
    // The opponent's turn: still there, and spent there (Spatial Contortion, {1}{C}).
    t.advance_to(P1, Step::Draw);
    assert_eq!(t.g.players[0].mana_pool.count(ManaType::C), 2);
    supported("Spatial Contortion");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let contortion = t.hand(P0, "Spatial Contortion");
    t.cast(P0, contortion).target(bears).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert_eq!(pool(&t, P0), 0);
    // Once he's gone, the mana stays until the end of the step.
    add_mana(&mut t, P0, ManaType::R, 3);
    destroy(&mut t, omnath);
    assert!(!t.on_battlefield(omnath));
    assert_eq!(t.g.players[0].mana_pool.count(ManaType::R), 3);
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(pool(&t, P0), 0);
    // The same when an opponent takes control of him (and it's "you" who loses the mana).
    let mut t = TestGame::new(2);
    let omnath = t.battlefield(P0, "Omnath, Locus of the Void");
    add_mana(&mut t, P0, ManaType::R, 3);
    crate::r_s06_common::give_control(&mut t, omnath, P1);
    assert_eq!(pool(&t, P0), 3);
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!(pool(&t, P0), 0);
}

// --- Lands --------------------------------------------------------------------------------------

const COMMONS: [&str; 4] = [
    "Dedicated Commons",
    "Fatehold Annex",
    "Formidable Commons",
    "Innovative Commons",
];

#[test]
fn a_planeswalker_entering_with_the_commons_isnt_counted() {
    cr!("614.12", "614.1d", "603.6d");
    ruling!(
        "Dedicated Commons",
        "If this land enters at the same time as a planeswalker, that planeswalker isn't considered when determining if this land enters the battlefield tapped or untapped."
    );
    for land in COMMONS {
        supported(land);
        // Together: tapped (whichever is listed first).
        for land_first in [true, false] {
            let mut t = TestGame::new(2);
            let mut cards = [(P0, land), (P0, "Teferi, Hero of Dominaria")];
            if !land_first {
                cards.reverse();
            }
            let ids = enter_together(&mut t, &cards);
            let l = ids[usize::from(!land_first)];
            assert_eq!(t.obj(l).chars.name, land);
            assert!(t.obj(l).tapped, "{land}");
            assert_eq!(t.named_on_battlefield("Teferi, Hero of Dominaria").len(), 1);
        }
        // With the planeswalker there already: untapped; an opponent's doesn't count.
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Teferi, Hero of Dominaria");
        let l = t.enter(P0, land);
        assert!(!t.obj(l).tapped, "{land}");
        let l = t.enter(P1, land);
        assert!(t.obj(l).tapped, "{land}");
    }
    // The same through a spell: Eerie Ultimatum returns both.
    supported("Eerie Ultimatum");
    let mut t = TestGame::new(2);
    let land = t.graveyard(P0, COMMONS[0]);
    let pw = t.graveyard(P0, "Teferi, Hero of Dominaria");
    t.answer_choose(P0, &[e(land), e(pw)]);
    cast_resolve(&mut t, P0, "Eerie Ultimatum", &[]);
    assert!(
        t.on_battlefield(land) && t.on_battlefield(pw),
        "{}",
        t.dump_log()
    );
    assert!(t.obj_now(land).tapped);
}

#[test]
fn turbulent_lands_have_two_basic_land_types_but_arent_basic() {
    cr!("205.3i", "205.4c", "701.23a", "305.6");
    ruling!(
        "Turbulent Crater",
        "Unlike some other dual lands, Turbulent Crater has two basic land types. It's not basic, so effects that search for basic lands can't find it, but it does have the appropriate land types for effects such as that of Dragonskull Summit (\"This land enters tapped unless you control a Swamp or a Mountain.\")."
    );
    ruling!(
        "Turbulent Shore",
        "Unlike some other dual lands, Turbulent Shore has two basic land types. It's not basic, so effects that search for basic lands can't find it, but it does have the appropriate land types for effects such as that of Glacial Fortress (included in the Reality Fracture Commander deck)."
    );
    ruling!(
        "Turbulent Wetlands",
        "Unlike some other dual lands, Turbulent Wetlands has two basic land types. It's not basic, so effects that search for basic lands can't find it, but it does have the appropriate land types for effects such as that of Drowned Catacomb (included in the Reality Fracture Commander deck)."
    );
    for (land, check, types) in [
        (
            "Turbulent Crater",
            "Dragonskull Summit",
            ["Swamp", "Mountain"],
        ),
        ("Turbulent Shore", "Glacial Fortress", ["Plains", "Island"]),
        (
            "Turbulent Wetlands",
            "Drowned Catacomb",
            ["Island", "Swamp"],
        ),
    ] {
        supported(land);
        supported(check);
        // Two basic land types, with their mana abilities (CR 305.6), and not basic.
        let mut t = TestGame::new(2);
        let l = t.battlefield(P0, land);
        for ty in types {
            assert!(t.obj(l).chars.has_subtype(ty), "{land} is a {ty}");
        }
        assert_eq!(t.obj(l).chars.abilities.len(), 3, "{land}");
        assert!(!t.obj(l).chars.supertypes.contains(Supertype::Basic));
        // The check land enters untapped with it, tapped without.
        let c = t.enter(P0, check);
        assert!(!t.obj(c).tapped, "{check} with {land}");
        let mut t = TestGame::new(2);
        let c = t.enter(P0, check);
        assert!(t.obj(c).tapped, "{check} alone");
        // A search for a basic land card can't find it.
        let mut t = TestGame::new(2);
        t.g.players[0].library.clear();
        let lib = stack_library(&mut t, P0, &[land, "Forest"]);
        t.g.search_finds_by_default = true;
        t.lands(P0, "Forest", 2);
        t.answer_choose(P0, &[e(lib[0])]);
        let rg = t.hand(P0, "Rampant Growth");
        t.cast(P0, rg).go();
        t.resolve_all();
        assert!(!t.on_battlefield(lib[0]), "{land} isn't basic");
        assert!(t.on_battlefield(lib[1]), "the Forest can be found");
    }
}

// --- Tokens' types ------------------------------------------------------------------------------

#[test]
fn verdant_krakens_forest_token_isnt_a_basic_land() {
    cr!("205.4c", "305.8", "111.3");
    ruling!(
        "Verdant Kraken",
        "Even though it has the land type Forest, the land created isn't a basic land."
    );
    supported("Verdant Kraken");
    supported("Wasteland");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Verdant Kraken");
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    let toks = tokens(&t, P0);
    assert_eq!(toks.len(), 1, "{}", t.dump_log());
    let o = t.obj(toks[0]);
    assert!(o.is(CardType::Land) && o.is(CardType::Creature));
    assert!(o.chars.has_subtype("Forest"));
    assert!(!o.chars.supertypes.contains(Supertype::Basic));
    // Wasteland ("Destroy target nonbasic land.") can destroy it, but not a basic Forest.
    let forest = t.battlefield(P0, "Forest");
    let waste = t.battlefield(P1, "Wasteland");
    let targets = crate::r_s04_common::ability_targets(&mut t, waste, 1);
    assert!(targets.contains(&e(toks[0])) && !targets.contains(&e(forest)));
    t.activate(P1, waste, 1, &[e(toks[0])]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(toks[0]));
}

#[test]
fn vraskas_sculpture_is_a_creature_type_and_treasure_an_artifact_type() {
    cr!("205.3g", "205.3m", "205.1a", "205.3e");
    ruling!(
        "Vraska, Soul of Stone",
        "Sculpture is a creature type. Treasure is an artifact type."
    );
    let lists = subtype_lists();
    assert!(lists.creature.iter().any(|c| c == "Sculpture"));
    assert!(!lists.artifact.contains("Sculpture"));
    assert!(lists.artifact.contains("Treasure"));
    assert!(!lists.creature.iter().any(|c| c == "Treasure"));
    supported("Vraska, Soul of Stone");
    supported("Turn to Frog");
    supported("Adaptive Automaton");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Vraska, Soul of Stone");
    cast_resolve(&mut t, P0, "Divination", &[]);
    let toks = tokens(&t, P0);
    assert_eq!(toks.len(), 1);
    let sculpture = toks[0];
    assert!(t.obj(sculpture).chars.has_subtype("Sculpture"));
    assert!(t.obj(sculpture).chars.has_subtype("Treasure"));
    // "Choose a creature type": Sculpture can be chosen (Treasure isn't offered, above).
    crate::r_s24_common::choose_creature_type(&mut t, P0, "Sculpture");
    t.enter(P0, "Adaptive Automaton");
    assert_eq!(t.pt(sculpture), (2, 2));
    // Turn to Frog: "becomes a blue Frog" replaces its creature types, not its artifact
    // types (CR 205.1a).
    cast_resolve(&mut t, P1, "Turn to Frog", &[e(sculpture)]);
    let o = t.obj(sculpture);
    assert!(o.chars.has_subtype("Frog") && !o.chars.has_subtype("Sculpture"));
    assert!(o.chars.has_subtype("Treasure"));
    assert!(o.is(CardType::Artifact) && o.is(CardType::Creature));
}

#[test]
fn heartwood_tokens_are_red_and_green_artifacts_that_add_red_or_green() {
    cr!("111.10x", "205.3g", "605.1a");
    ruling!(
        "Aerid Konstrari",
        "Heartwood tokens are a kind of predefined token. Each one is a red and green artifact with the artifact subtype Heartwood and the ability \"{T}: Add {R} or {G}.\""
    );
    assert!(subtype_lists().artifact.contains("Heartwood"));
    let check = |t: &mut TestGame, p: PlayerId, n: usize| {
        let toks: Vec<ObjectId> = tokens(t, p)
            .into_iter()
            .filter(|id| t.obj(*id).chars.has_subtype("Heartwood"))
            .collect();
        assert_eq!(toks.len(), n, "{}", t.dump_log());
        for id in toks {
            let o = t.obj(id);
            assert_eq!(o.chars.name, "Heartwood Token");
            assert_eq!(
                o.chars.colors,
                [Color::Red, Color::Green].into_iter().collect()
            );
            assert!(o.is(CardType::Artifact) && !o.is(CardType::Creature));
            assert_eq!(o.chars.subtypes.iter().count(), 1);
            for (option, needle, ty) in [(0, "{R}", ManaType::R), (1, "{G}", ManaType::G)] {
                t.g.objects[id.0 as usize].tapped = false;
                t.g.players[p.idx()].mana_pool = Default::default();
                t.answer(p, DecisionKind::Option, Answer::Index(option));
                assert!(crate::r_s20_common::tap_for_mana(t, p, id, needle));
                assert_eq!(t.g.players[p.idx()].mana_pool.count(ty), 1);
                assert_eq!(pool(t, p), 1);
                assert!(t.obj(id).tapped);
            }
        }
    };
    // Aerid Konstrari: as he enters, and as he dies.
    supported("Aerid Konstrari");
    let mut t = TestGame::new(2);
    let aerid = enter(&mut t, P0, "Aerid Konstrari");
    t.resolve_all();
    check(&mut t, P0, 1);
    destroy(&mut t, aerid);
    t.resolve_all();
    check(&mut t, P0, 2);
    // Hungering Puppetbeast's wording is the same.
    supported("Hungering Puppetbeast");
    let mut t = TestGame::new(2);
    enter(&mut t, P0, "Hungering Puppetbeast");
    t.resolve_all();
    check(&mut t, P0, 1);
}
