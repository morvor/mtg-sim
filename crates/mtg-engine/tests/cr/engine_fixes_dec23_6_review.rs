//! Review of the engine fixes of `engine_fixes_dec23_6.rs`: further boards for its points (cards
//! that were a melded permanent before, copies of Primal Clay, cards returned to a hand or
//! discarded into a hidden zone, spells cast from an opponent's hand, payments with several mana
//! abilities that cost mana, spells and optional costs that could be paid for).

use crate::engine_fixes_dec23_6::{check, sen_triplets};
use crate::r105_util::{card_from_text, put_in_hand};
use crate::r601_audit_common::{
    can_cast, mana_spent, offered_x_max, options, pool_total, tap_for_mana, untapped_lands, x_of,
};
use crate::r614_audit_common::{cast_resolve, mana_for, obj, supported};
use crate::r730_merging::{mutate_with, soldier_token};
use mtg_engine::ability::{AbilityKind, CostPart, Filter, PlayerRel, Value};
use mtg_engine::card::card;
use mtg_engine::decision::{Action, Decision, SpecialAction};
use mtg_engine::eval::Ctx;
use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::{ManaCost, SpendContext};
use mtg_engine::mana_abilities::{pay_mana, plan_payment};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::time::{Duration, Instant};

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// `cards` melded into `back` under `p`'s control.
fn melded(t: &mut TestGame, p: PlayerId, cards: [&str; 2], back: &str) -> ObjectId {
    let [a, b] = cards.map(|c| t.exile(p, c));
    let one = merge::meld(&mut t.g, a, b, card(back), p).expect("meld");
    t.g.recompute();
    t.g.flush_events();
    t.resolve_all();
    one
}

const RATS: [&str; 2] = ["Graf Rats", "Midnight Scavengers"];

fn objects(ids: &[ObjectId]) -> Vec<Entity> {
    ids.iter().map(|o| obj(*o)).collect()
}

// --- 1. Cards that were a melded permanent before --------------------------------------------

/// The cards of a melded permanent of `p` that died earlier this turn.
fn died(t: &mut TestGame, p: PlayerId, cards: [&str; 2], back: &str) -> Vec<ObjectId> {
    let one = melded(t, p, cards, back);
    t.g.destroy(one, None);
    t.settle();
    t.resolve_all();
    let v = t.g.player(p).graveyard.clone();
    assert_eq!(v.len(), 2, "{}", t.dump_log());
    v
}

/// The cards of a Chittering Host of `p`'s an Unsummon returned to their hand.
fn returned(t: &mut TestGame, p: PlayerId) -> Vec<ObjectId> {
    let host = melded(t, p, RATS, "Chittering Host");
    cast_resolve(t, P1, "Unsummon", &[obj(host)]);
    let v = t.g.player(p).hand.clone();
    assert_eq!(v.len(), 2, "{}", t.dump_log());
    v
}

#[test]
fn cards_in_a_graveyard_that_were_a_melded_permanent_are_counted_each() {
    cr!("400.7", "713.8c", "713.8e");
    // "... you may exile one or more creature cards from your graveyard. When you do, each
    // other creature gets -X/-X until end of turn, where X is the number of cards exiled this
    // way."
    let mut t = main_phase();
    let both = died(&mut t, P0, RATS, "Chittering Host");
    let wall = t.battlefield(P1, "Ancient Brontodon");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &objects(&both));
    cast_resolve(&mut t, P0, "Specter of Mortality", &[]);
    assert_eq!(t.graveyard_size(P0), 0, "{}", t.dump_log());
    assert_eq!(t.pt(wall), (7, 7), "{}", t.dump_log());
    // "Each player may exile any number of cards from their graveyard. Then each player loses
    // 1 life for each card in their graveyard."
    let mut t = main_phase();
    let both = died(&mut t, P0, RATS, "Chittering Host");
    t.library_top(P0, "Island");
    t.answer_choose(P0, &objects(&both));
    cast_resolve(&mut t, P0, "Grave Consequences", &[]);
    assert_eq!(t.life(P0), 20, "{}", t.dump_log());
    // "Return X target cards with different mana values from your graveyard to your hand. If
    // eight or more cards were returned to your hand this way, your life total becomes equal
    // to your starting life total."
    let mut t = main_phase();
    let mut eight = died(&mut t, P0, RATS, "Chittering Host");
    for name in [
        "Ornithopter",
        "Shock",
        "Trained Armodon",
        "Hill Giant",
        "Craw Wurm",
        "Ancient Brontodon",
    ] {
        eight.push(t.graveyard(P0, name));
    }
    t.g.players[0].life = 3;
    t.lands(P0, "Forest", 11);
    let rest = t.hand(P0, "Long Rest");
    let cast = t.cast(P0, rest).x(8);
    cast.targets(&objects(&eight)).go();
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.life(P0)), (8, 20), "{}", t.dump_log());
    // "For each permanent type, return up to one card of that type from your graveyard to the
    // battlefield. You lose 3 life for each card returned this way."
    let mut t = main_phase();
    let urza = ["Urza, Lord Protector", "The Mightstone and Weakstone"];
    let both = died(&mut t, P0, urza, "Urza, Planeswalker");
    let named = |t: &TestGame, name: &str| {
        let is = |o: &&ObjectId| t.g.obj(**o).chars.name == name;
        *both.iter().find(is).expect("in the graveyard")
    };
    let [creature, artifact] = urza.map(|n| named(&t, n));
    t.answer_choose(P0, &[obj(artifact)]);
    t.answer_choose(P0, &[obj(creature)]);
    cast_resolve(&mut t, P0, "Revival Experiment", &[]);
    assert!(t.on_battlefield(artifact) && t.on_battlefield(creature));
    assert_eq!(t.life(P0), 14, "{}", t.dump_log());
}

#[test]
fn cards_in_a_hand_that_were_a_melded_permanent_are_counted_each() {
    cr!("400.7", "713.8c", "713.8e");
    ruling!(
        "Scent of Nightshade",
        "You reveal cards, and thereby the value of X, on resolution."
    );
    // "Reveal any number of black cards in your hand. Target creature gets -X/-X until end of
    // turn, where X is the number of cards revealed this way."
    for n in [1, 2] {
        let mut t = main_phase();
        let both = returned(&mut t, P0);
        let wall = t.battlefield(P1, "Ancient Brontodon");
        t.answer_choose(P0, &objects(&both[..n]));
        cast_resolve(&mut t, P0, "Scent of Nightshade", &[obj(wall)]);
        let left = 9 - n as i32;
        assert_eq!(t.pt(wall), (left, left), "{}", t.dump_log());
    }
    // "Draw four cards, then choose X cards in your hand and discard the rest." (X is 0.)
    let mut t = main_phase();
    returned(&mut t, P0);
    for _ in 0..4 {
        t.library_top(P0, "Island");
    }
    cast_resolve(&mut t, P0, "Breakthrough", &[]);
    assert_eq!(t.hand_size(P0), 0, "{}", t.dump_log());
    // "Exile any number of cards from your hand face down. Put that many cards from the top of
    // your library into your hand."
    let mut t = main_phase();
    let both = returned(&mut t, P0);
    for _ in 0..4 {
        t.library_top(P0, "Island");
    }
    let rack = t.battlefield(P0, "Scroll Rack");
    t.lands(P0, "Island", 1);
    t.answer_choose(P0, &objects(&both));
    t.activate(P0, rack, 0, &[]).unwrap();
    t.resolve_all();
    let hand = t.g.player(P0).hand.iter();
    let names: Vec<_> = hand.map(|o| t.g.obj(*o).chars.name.as_str()).collect();
    assert_eq!(names, ["Island", "Island"], "{}", t.dump_log());
}

#[test]
fn choosing_a_card_that_was_part_of_a_melded_permanent_chooses_that_card_only() {
    cr!("400.7", "713.8c");
    for k in [0, 1] {
        // "Target player reveals their hand. You choose a nonland card from it. That player
        // discards that card."
        for name in ["Drill Bit", "Thoughtseize"] {
            let mut t = main_phase();
            let both = returned(&mut t, P1);
            t.answer_choose(P0, &[obj(both[k])]);
            cast_resolve(&mut t, P0, name, &[Entity::Player(P1)]);
            assert_eq!(t.g.player(P1).hand, [both[1 - k]], "{name} {k}");
        }
        // "Target player chooses a card in their hand and discards the rest."
        let mut t = main_phase();
        let both = returned(&mut t, P0);
        t.answer_choose(P0, &[obj(both[k])]);
        cast_resolve(&mut t, P0, "Monomania", &[Entity::Player(P0)]);
        assert_eq!(t.g.player(P0).hand, [both[k]], "{k}: {}", t.dump_log());
        // "Each opponent chooses a creature card in their graveyard. Put those cards onto the
        // battlefield under your control."
        let mut t = main_phase();
        let both = died(&mut t, P1, RATS, "Chittering Host");
        t.answer_choose(P1, &[obj(both[k])]);
        cast_resolve(&mut t, P0, "Dredge the Mire", &[]);
        assert_eq!(t.graveyard_size(P1), 1, "{k}: {}", t.dump_log());
        assert!(t.on_battlefield(both[k]), "{k}: {}", t.dump_log());
    }
    // "If {U} was spent to cast this spell, return up to one target creature to its owner's
    // hand. If {B} was spent to cast this spell, target player reveals their hand, you choose
    // a nonland card from it, then that player discards that card." The spell itself returned
    // the melded permanent, and still chooses one card.
    for pick in RATS {
        let mut t = main_phase();
        let host = melded(&mut t, P1, RATS, "Chittering Host");
        t.lands(P0, "Island", 2);
        t.lands(P0, "Swamp", 2);
        let grasp = t.hand(P0, "River's Grasp");
        t.cast(P0, grasp).target(host).target(P1).go();
        // The two cards become the next two objects as the spell resolves.
        let next = t.g.objects.len() + usize::from(pick == RATS[1]);
        t.answer_choose(P0, &[obj(ObjectId(next as u32))]);
        let asked = t.asked().len();
        t.resolve_all();
        assert_eq!(t.asked().len(), asked + 1, "{pick}: {:?}", t.asked());
        assert_eq!(t.hand_size(P1), 1, "{pick}: {}", t.dump_log());
        assert_eq!(t.graveyard_size(P1), 1, "{pick}: {}", t.dump_log());
        assert!(t.in_graveyard(P1, pick), "{pick}: {}", t.dump_log());
    }
}

#[test]
fn cards_that_were_a_melded_permanent_are_revealed_and_chosen_as_cards() {
    cr!("400.7", "713.8c");
    // "Target player reveals a card at random from their hand, then loses life equal to that
    // card's mana value.": Graf Rats' is 2, Midnight Scavengers' 5.
    let mut lost = Vec::new();
    for seed in 0..12 {
        let config = GameConfig {
            seed,
            ..Default::default()
        };
        let mut t = TestGame::with_config(2, config);
        t.set_step(P0, Step::PrecombatMain);
        returned(&mut t, P1);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        cast_resolve(&mut t, P0, "Singe-Mind Ogre", &[]);
        lost.push(20 - t.life(P1));
    }
    lost.sort_unstable();
    lost.dedup();
    assert_eq!(lost, [2, 5]);
    // "You choose from it a nonland card with mana value 3 or less and a card with mana value 4
    // or greater. That player discards those cards."
    let mut t = main_phase();
    let both = returned(&mut t, P1);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_choose(P0, &[obj(both[0])]);
    t.answer_choose(P0, &[obj(both[1])]);
    cast_resolve(&mut t, P0, "Distended Mindbender", &[]);
    assert_eq!(t.hand_size(P1), 0, "{}", t.dump_log());
}

#[test]
fn both_cards_of_a_melded_permanent_sacrificed_for_a_cost_are_found() {
    cr!("713.8c", "400.7j", "118.8");
    // "{T}, Sacrifice this artifact and any number of creatures you control: This artifact deals
    // X damage to any target, where X is the total power of the creatures sacrificed this way,
    // then exile this artifact and those creature cards."
    let mut t = main_phase();
    let sword = t.battlefield(P0, "Sword of the Ages");
    let host = melded(&mut t, P0, RATS, "Chittering Host");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.answer_choose(P0, &objects(&[host, bears]));
    t.activate(P0, sword, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 20 - 5 - 2, "{}", t.dump_log());
    for name in [RATS[0], RATS[1], "Grizzly Bears", "Sword of the Ages"] {
        assert!(t.in_exile(name), "{name}: {}", t.dump_log());
    }
    // "As an additional cost to cast this spell, sacrifice a creature. Choose target creature
    // card in your graveyard. Return that card and the sacrificed card to the battlefield under
    // your control at the beginning of your next upkeep."
    let mut t = main_phase();
    let host = melded(&mut t, P0, RATS, "Chittering Host");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.library_top(P0, "Island");
    t.library_top(P1, "Island");
    mana_for(&mut t, P0, "Rescue from the Underworld");
    let rescue = t.hand(P0, "Rescue from the Underworld");
    t.answer_choose(P0, &[obj(host)]);
    t.cast(P0, rescue).target(bears).go();
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    for name in [RATS[0], RATS[1], "Grizzly Bears"] {
        assert_eq!(
            t.named_on_battlefield(name).len(),
            1,
            "{name}: {}",
            t.dump_log()
        );
    }
}

#[test]
fn a_melded_permanent_each_player_moves_is_one_permanent() {
    cr!("713.8e", "608.2h");
    ruling!(
        "Warp World",
        "1) Each player counts the number of permanents they own."
    );
    // "Each other player sacrifices a creature of their choice. You create a 2/2 black Zombie
    // creature token for each creature sacrificed this way.", and "... each opponent sacrifices
    // a creature of their choice. Create a Food token for each creature sacrificed this way."
    for (name, token) in [
        ("Syphon Flesh", "Zombie Token"),
        ("Voracious Fell Beast", "Food Token"),
    ] {
        let mut t = main_phase();
        melded(&mut t, P1, RATS, "Chittering Host");
        cast_resolve(&mut t, P0, name, &[]);
        assert_eq!(t.graveyard_size(P1), 2, "{name}: {}", t.dump_log());
        assert_eq!(
            t.named_on_battlefield(token).len(),
            1,
            "{name}: {}",
            t.dump_log()
        );
    }
    // "Each player shuffles all permanents they own into their library, then reveals that many
    // cards from the top of their library."
    let mut t = main_phase();
    melded(&mut t, P1, RATS, "Chittering Host");
    t.battlefield(P1, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Warp World", &[]);
    let revealed = t.dump_log().matches("P1 reveals ").count();
    assert_eq!(revealed, 2, "{}", t.dump_log());
    // A process that counts within itself.
    let text = "Each player sacrifices any number of creatures, then draws that many cards.";
    let def = card_from_text("Each Test", "{0}", "Sorcery", None, text);
    let mut t = main_phase();
    let host = melded(&mut t, P1, RATS, "Chittering Host");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_choose(P1, &objects(&[host, bears]));
    let test = put_in_hand(&mut t, P0, def);
    t.cast(P0, test).go();
    t.resolve_all();
    assert_eq!(t.graveyard_size(P1), 3, "{}", t.dump_log());
    assert_eq!(t.hand_size(P1), 2, "{}", t.dump_log());
}

#[test]
fn a_melded_commander_put_into_the_command_zone_is_one_card_fewer_returned() {
    cr!("713.8e", "903.9b", "903.9c");
    ruling!(
        "Paradoxical Outcome",
        "If a melded or merged permanent is returned to your hand this way, you'll draw a card for each of its components that are cards."
    );
    let angels = ["Bruna, the Fading Light", "Gisela, the Broken Blade"];
    for commander in 0..2 {
        for command in [false, true] {
            let mut t = main_phase();
            t.g.config.variant = Variant::Commander;
            let cards = angels.map(|c| t.exile(P0, c));
            t.g.objects[cards[commander].0 as usize].is_commander = true;
            let back = card("Brisela, Voice of Nightmares");
            let brisela = merge::meld(&mut t.g, cards[0], cards[1], back, P0).expect("meld");
            t.g.recompute();
            t.g.flush_events();
            t.resolve_all();
            for _ in 0..3 {
                t.library_top(P0, "Island");
            }
            mana_for(&mut t, P0, "Paradoxical Outcome");
            let outcome = t.hand(P0, "Paradoxical Outcome");
            t.answer_yes(P0, command);
            t.answer_targets(P0, &[obj(brisela)]);
            t.cast(P0, outcome).go();
            t.resolve_all();
            // Each card returned, and one drawn for each.
            let returned = if command { 1 } else { 2 };
            assert_eq!(t.hand_size(P0), 2 * returned, "{}", t.dump_log());
            assert_eq!(t.g.command.len(), 2 - returned, "{}", t.dump_log());
        }
    }
}

#[test]
fn creatures_that_died_are_read_as_they_last_existed_on_the_battlefield() {
    cr!("608.2h", "713.8c", "713.8e");
    ruling!(
        "The Skullspore Nexus",
        "Use the power of the nontoken creatures that died as they last existed on the battlefield"
    );
    // A 5/5 (a Grizzly Bears with three +1/+1 counters) and a Chittering Host with one, 6/7:
    // the two creatures' total power is 11.
    let mut t = main_phase();
    t.battlefield(P0, "The Skullspore Nexus");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let host = melded(&mut t, P0, RATS, "Chittering Host");
    t.g.add_counters(obj(bears), types::counters::PLUS1, 3, None);
    t.g.recompute();
    let total = t.pt(bears).0 + t.pt(host).0;
    cast_resolve(&mut t, P0, "Damnation", &[]);
    let dinosaur = t.named_on_battlefield("Fungus Dinosaur Token");
    assert_eq!(dinosaur.len(), 1, "{}", t.dump_log());
    assert_eq!(t.pt(dinosaur[0]), (total, total), "{}", t.dump_log());
}

/// The zones the cards named `names` that `t`'s players own are in, in that order.
fn zones_of(t: &TestGame, names: [&str; 2]) -> Vec<Zone> {
    let all = t.g.objects.iter().enumerate();
    let now = |name: &str| {
        let is = |o: &object::GameObject| o.card.as_ref().is_some_and(|c| c.name == name);
        let live = |i: usize| t.g.is_live(ObjectId(i as u32));
        let mut found = all.clone().filter(|(i, o)| is(o) && live(*i));
        let (_, o) = found.next().unwrap_or_else(|| panic!("no {name}"));
        assert!(found.next().is_none(), "{name}\n{}", t.dump_log());
        o.zone
    };
    names.iter().map(|n| now(n)).collect()
}

#[test]
fn an_effect_that_moved_a_melded_permanent_finds_both_cards() {
    cr!("400.7j", "713.8c");
    ruling!(
        "Phyrexian Dragon Engine",
        "If an effect moves a melded permanent to a new zone and then affects \"that card,\" it affects both cards."
    );
    interp!("what-is-asked-of-several-cards-found-is-summed");
    let host = |t: &mut TestGame| melded(t, P0, RATS, "Chittering Host");
    let both = |t: &TestGame, zone: Zone| {
        assert_eq!(zones_of(t, RATS), [zone; 2], "{}", t.dump_log());
    };
    let controlled_by = |t: &TestGame, p: PlayerId| {
        for name in RATS {
            let id = t.named_on_battlefield(name)[0];
            assert_eq!(t.g.obj(id).controller, p, "{name}\n{}", t.dump_log());
        }
    };
    // "Exile target creature. You draw cards equal to that creature's power. At the beginning
    // of your next upkeep, return that card to the battlefield under its owner's control. If you
    // do, discard cards equal to that creature's toughness." (Graf Rats' 1, the Scavengers' 3.)
    let mut t = main_phase();
    let one = host(&mut t);
    for _ in 0..8 {
        t.library_top(P0, "Island");
    }
    cast_resolve(&mut t, P0, "Vanish into Memory", &[obj(one)]);
    assert_eq!(t.hand_size(P0), 5, "{}", t.dump_log());
    both(&t, Zone::Exile);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    both(&t, Zone::Battlefield);
    assert_eq!(t.hand_size(P0), 5 - (1 + 3), "{}", t.dump_log());
    // "Destroy target creature. If a creature card is put into a graveyard this way, return it
    // to the battlefield under your control. Sacrifice it at the beginning of your next end
    // step."
    let mut t = TestGame::new(2);
    let one = host(&mut t);
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(&mut t, P1, "Come Back Wrong", &[obj(one)]);
    both(&t, Zone::Battlefield);
    controlled_by(&t, P1);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    both(&t, Zone::Graveyard(P0));
    // "If a permanent you control would be put into a graveyard from the battlefield this
    // turn, exile it instead. Return it to the battlefield under its owner's control at the
    // beginning of the next end step."
    let mut t = main_phase();
    let one = host(&mut t);
    cast_resolve(&mut t, P0, "Cosmic Intervention", &[]);
    t.g.destroy(one, None);
    t.settle();
    both(&t, Zone::Exile);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    both(&t, Zone::Battlefield);
    // "Each creature has "When this creature dies, choose target opponent. That player puts
    // this card from its owner's graveyard onto the battlefield under their control at the
    // beginning of the next end step.""
    let mut t = main_phase();
    t.battlefield(P0, "Endless Whispers");
    let one = host(&mut t);
    t.g.destroy(one, None);
    t.resolve_all();
    both(&t, Zone::Graveyard(P0));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    both(&t, Zone::Battlefield);
    controlled_by(&t, P1);
    // "When this creature enters, exile target creature an opponent controls until this
    // creature leaves the battlefield."
    let mut t = main_phase();
    let one = host(&mut t);
    t.answer_targets(P1, &[obj(one)]);
    let priest = t.enter(P1, "Banisher Priest");
    t.resolve_all();
    both(&t, Zone::Exile);
    t.g.destroy(priest, None);
    t.settle();
    both(&t, Zone::Battlefield);
    controlled_by(&t, P0);
    // "As an additional cost to cast this spell, exile a creature you control. ... When this
    // creature leaves the battlefield, put each card exiled with it into its owner's hand."
    let mut t = main_phase();
    host(&mut t);
    cast_resolve(&mut t, P0, "Fear of Abduction", &[]);
    both(&t, Zone::Exile);
    let fear = t.named_on_battlefield("Fear of Abduction")[0];
    t.g.destroy(fear, None);
    t.resolve_all();
    both(&t, Zone::Hand(P0));
}

#[test]
fn both_cards_of_a_melded_permanent_were_put_there_from_the_battlefield() {
    cr!("400.7", "713.8", "713.8c");
    // "Return to the battlefield all permanent cards in your graveyard that were put there from
    // the battlefield this turn."
    let mut t = main_phase();
    died(&mut t, P0, RATS, "Chittering Host");
    cast_resolve(&mut t, P0, "Faith's Reward", &[]);
    let back = zones_of(&t, RATS);
    assert_eq!(back, [Zone::Battlefield; 2], "{}", t.dump_log());
    // "When this creature enters, return to your hand all cards in your graveyard that were put
    // there from the battlefield this turn."
    let mut t = main_phase();
    died(&mut t, P0, RATS, "Chittering Host");
    t.enter(P0, "Twilight Shepherd");
    t.resolve_all();
    assert_eq!(zones_of(&t, RATS), [Zone::Hand(P0); 2], "{}", t.dump_log());
    // "Once during each of your turns, you may cast a creature spell from among cards in your
    // graveyard that were put there from anywhere other than the battlefield this turn."
    let mut t = main_phase();
    t.battlefield(P0, "Banon, the Returners' Leader");
    let died = died(&mut t, P0, RATS, "Chittering Host");
    t.lands(P0, "Swamp", 5);
    for card in died {
        let ways = options(&mut t, P0, card);
        assert!(ways.is_empty(), "{ways:?}\n{}", t.dump_log());
    }
    // "Return to your hand target creature or planeswalker card in your graveyard that wasn't
    // put there this combat."
    let mut t = main_phase();
    let storrev = t.battlefield(P0, "Storrev, Devkarin Lich");
    let one = melded(&mut t, P0, RATS, "Chittering Host");
    let attack = Answer::Attackers(vec![(storrev, Entity::Player(P1))]);
    t.answer(P0, DecisionKind::Attackers, attack);
    t.advance_to(P0, Step::DeclareAttackers);
    t.g.destroy(one, None);
    t.settle();
    t.advance_to(P0, Step::EndOfCombat);
    assert!(t.life(P1) < 20, "{}", t.dump_log());
    let graveyard = [Zone::Graveyard(P0); 2];
    assert_eq!(zones_of(&t, RATS), graveyard, "{}", t.dump_log());
    // Cards a history clause describes by what they were before.
    let text = "Return all creature cards in your graveyard that died this combat to your hand.";
    let def = card_from_text("Combat Test", "{0}", "Instant", None, text);
    assert!(def.is_fully_supported(), "{:?}", def.unsupported_text());
    let mut t = main_phase();
    let test = put_in_hand(&mut t, P0, def);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let one = melded(&mut t, P0, RATS, "Chittering Host");
    let attack = Answer::Attackers(vec![(bears, Entity::Player(P1))]);
    t.answer(P0, DecisionKind::Attackers, attack);
    t.advance_to(P0, Step::DeclareAttackers);
    t.g.destroy(one, None);
    t.settle();
    t.cast(P0, test).go();
    t.resolve_all();
    assert_eq!(zones_of(&t, RATS), [Zone::Hand(P0); 2], "{}", t.dump_log());
}

#[test]
fn neither_card_of_a_sacrificed_melded_permanent_is_another_card() {
    cr!("400.7", "713.8c");
    ruling!(
        "Deadly Brew",
        "You cannot return the same permanent card that you sacrificed."
    );
    ruling!(
        "Rise of the Witch-king",
        "You cannot return the same permanent card that you sacrificed."
    );
    // "Each player sacrifices a creature [or planeswalker] of their choice. If you sacrificed
    // a [creature] this way, you may return another permanent card from your graveyard to
    // [your hand / the battlefield]."
    for (name, to) in [
        ("Deadly Brew", Zone::Hand(P0)),
        ("Rise of the Witch-king", Zone::Battlefield),
    ] {
        for bears in [true, false] {
            let mut t = main_phase();
            melded(&mut t, P0, RATS, "Chittering Host");
            let other = bears.then(|| t.graveyard(P0, "Grizzly Bears"));
            t.answer_yes(P0, true);
            cast_resolve(&mut t, P0, name, &[]);
            let graveyard = [Zone::Graveyard(P0); 2];
            assert_eq!(zones_of(&t, RATS), graveyard, "{name}\n{}", t.dump_log());
            if let Some(o) = other {
                let now = t.g.obj(t.g.current(o)).zone;
                assert_eq!(now, to, "{name}\n{}", t.dump_log());
            }
        }
    }
}

#[test]
fn a_card_a_merged_permanent_became_isnt_another_card_for_it() {
    cr!("115.1", "400.7", "407.4", "731.3c");
    // "When this creature dies, return another target artifact card from your graveyard to your
    // hand." "When this creature enters or leaves the battlefield, return another target
    // creature card from your graveyard to your hand." Of a permanent that is Gemrazer too.
    for (name, other) in [
        ("Myr Retriever", "Sol Ring"),
        ("Deadwood Treefolk", "Grizzly Bears"),
    ] {
        for (on_top, there) in [(true, true), (true, false), (false, true), (false, false)] {
            let mut t = main_phase();
            let one = t.battlefield(P0, name);
            mutate_with(&mut t, P0, "Gemrazer", one, on_top);
            if there {
                t.graveyard(P0, other);
            }
            t.g.destroy(one, None);
            t.resolve_all();
            let of_it = zones_of(&t, [name, "Gemrazer"]);
            assert_eq!(of_it, [Zone::Graveyard(P0); 2], "{}", t.dump_log());
            assert_eq!(t.in_hand(P0, other), there, "{}", t.dump_log());
        }
    }
    // "{T}: Ante this artifact. If you do, put all other cards you own from the ante into your
    // graveyard, then draw a card.", with "Each noncreature artifact is an artifact creature
    // with power and toughness each equal to its mana value."
    let config = GameConfig {
        ante: true,
        ..Default::default()
    };
    let mut t = TestGame::with_config(2, config);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "March of the Machines");
    let bird = t.battlefield(P0, "Jeweled Bird");
    t.g.recompute();
    mutate_with(&mut t, P0, "Gemrazer", bird, true);
    t.custom(P0, (*card("Grizzly Bears")).clone(), Zone::Ante);
    t.activate(P0, bird, 0, &[]).expect("activated");
    t.resolve_all();
    let of_it = zones_of(&t, ["Jeweled Bird", "Gemrazer"]);
    assert_eq!(of_it, [Zone::Ante; 2], "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Grizzly Bears"), "{}", t.dump_log());
}

#[test]
fn a_copy_of_a_merged_permanent_that_has_left_is_one_token() {
    cr!("608.2h", "713.8", "731.3");
    ruling!(
        "Esoteric Duplicator",
        "The token copies exactly what was printed on the original artifact and nothing else"
    );
    // "Whenever you sacrifice this artifact or another artifact, you may pay {2}. If you do, at
    // the beginning of the next end step, create a token that's a copy of that artifact."
    let copies = |t: &mut TestGame, artifact: ObjectId, name: &str| {
        t.battlefield(P0, "Esoteric Duplicator");
        t.lands(P0, "Swamp", 2);
        t.answer_yes(P0, true);
        t.g.sacrifice(artifact, P0);
        t.resolve_all();
        t.advance_to(P0, Step::End);
        t.settle();
        t.resolve();
        let tokens: Vec<ObjectId> = t.g.battlefield.iter().copied().collect();
        let tokens = tokens.into_iter().filter(|o| t.g.obj(*o).is_token());
        let names: Vec<String> = tokens.map(|o| t.g.obj(o).chars.name.to_string()).collect();
        assert_eq!(names, [name], "{}", t.dump_log());
    };
    let mut t = main_phase();
    let memnite = t.battlefield(P0, "Memnite");
    mutate_with(&mut t, P0, "Gemrazer", memnite, false);
    copies(&mut t, memnite, "Memnite");
    // Mishra's own ability: "Whenever Mishra enters or attacks, choose three": discard, menace
    // and trample, -1/-1.
    let mut t = main_phase();
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0, 3, 4]));
    let halves = ["Mishra, Claimed by Gix", "Phyrexian Dragon Engine"];
    let mishra = melded(&mut t, P0, halves, "Mishra, Lost to Phyrexia");
    copies(&mut t, mishra, "Mishra, Lost to Phyrexia");
}

#[test]
fn cards_beneath_a_token_are_found_when_it_leaves() {
    cr!("111.7", "731.3c", "731.3e");
    ruling!(
        "Luminous Broodmoth",
        "Luminous Broodmoth's ability triggers if a token creature without flying dies, but the token won't be returned to the battlefield. If that token was a merged creature, any cards that were part of it will be returned to the battlefield."
    );
    // A Soldier token with Gemrazer merged beneath it, and with it beneath Gemrazer.
    let merged = |t: &mut TestGame, on_top: bool| {
        let token = soldier_token(t, P0);
        mutate_with(t, P0, "Gemrazer", token, on_top);
        assert_eq!(t.g.obj(token).is_token(), !on_top);
        token
    };
    for on_top in [false, true] {
        // "Whenever a creature you control without flying dies, return it to the battlefield
        // under its owner's control with a flying counter on it."
        let mut t = main_phase();
        t.battlefield(P0, "Luminous Broodmoth");
        let one = merged(&mut t, on_top);
        t.g.destroy(one, None);
        t.resolve_all();
        let back = t.named_on_battlefield("Gemrazer");
        assert_eq!(back.len(), 1, "on top {on_top}\n{}", t.dump_log());
        assert_eq!(t.counters(back[0], "flying"), 1);
        // "Until end of turn, target creature gains "When this creature dies, return it to the
        // battlefield tapped under its owner's control with a +1/+1 counter on it."", "Target
        // creature gains undying until end of turn.": also with "If a card would be put into
        // an opponent's graveyard from anywhere, exile it instead.", which exiles the cards of
        // a token that dies.
        for spell in ["Feign Death", "Undying Evil"] {
            for leyline in [false, true] {
                let mut t = main_phase();
                let one = merged(&mut t, on_top);
                if leyline {
                    t.battlefield(P1, "Leyline of the Void");
                }
                cast_resolve(&mut t, P0, spell, &[obj(one)]);
                t.g.destroy(one, None);
                t.resolve_all();
                let back = t.named_on_battlefield("Gemrazer");
                // (With Gemrazer on top it isn't a token, and it's exiled without dying.)
                let died = !leyline || !on_top;
                let at = format!("{spell} {leyline} {on_top}");
                assert_eq!(back.len(), usize::from(died), "{at}\n{}", t.dump_log());
                if let [back] = back[..] {
                    assert_eq!(t.counters(back, types::counters::PLUS1), 1, "{at}");
                }
            }
        }
        // "Exile target creature. At the beginning of the next end step, return that card to
        // the battlefield under its owner's control with a +1/+1 counter on it."
        let mut t = main_phase();
        let one = merged(&mut t, on_top);
        cast_resolve(&mut t, P0, "Otherworldly Journey", &[obj(one)]);
        assert!(t.in_exile("Gemrazer"), "{}", t.dump_log());
        t.advance_to(P0, Step::End);
        t.resolve_all();
        let back = t.named_on_battlefield("Gemrazer");
        assert_eq!(back.len(), 1, "on top {on_top}\n{}", t.dump_log());
        // Returned to a hand, it isn't found there: "Return target creature you control to its
        // owner's hand." and Feign Death's ability asks for a creature that died.
        let mut t = main_phase();
        let one = merged(&mut t, on_top);
        cast_resolve(&mut t, P0, "Feign Death", &[obj(one)]);
        cast_resolve(&mut t, P1, "Unsummon", &[obj(one)]);
        assert!(t.in_hand(P0, "Gemrazer"), "{}", t.dump_log());
    }
}

#[test]
fn abilities_of_and_about_a_merged_permanent_find_each_of_its_cards() {
    cr!("702.55b", "702.55c", "702.167c", "713.8c", "731.3c");
    // Blind Hunter with Gemrazer merged on top of it or beneath it: "Haunt (When this creature
    // dies, exile it haunting target creature.)", "When this creature enters or the creature it
    // haunts dies, target player loses 2 life and you gain 2 life."
    for on_top in [false, true] {
        let mut t = main_phase();
        let hunter = t.battlefield(P0, "Blind Hunter");
        let giant = t.battlefield(P1, "Hill Giant");
        mutate_with(&mut t, P0, "Gemrazer", hunter, on_top);
        t.answer_targets(P0, &[obj(giant)]);
        t.g.destroy(hunter, None);
        t.resolve_all();
        let exiled = [Zone::Exile; 2];
        let both = zones_of(&t, ["Blind Hunter", "Gemrazer"]);
        assert_eq!(both, exiled, "on top {on_top}\n{}", t.dump_log());
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.g.destroy(giant, None);
        t.resolve_all();
        let life = (t.life(P0), t.life(P1));
        assert_eq!(life, (22, 18), "on top {on_top}\n{}", t.dump_log());
    }
    // "Craft with one or more creatures": "Wretched Bonemass's power and toughness are each
    // equal to the total power of the exiled cards used to craft it.", the 2 and the 3 of a
    // Chittering Host's cards.
    let mut t = main_phase();
    let altar = t.battlefield(P0, "Altar of the Wretched // Wretched Bonemass");
    let host = melded(&mut t, P0, RATS, "Chittering Host");
    t.lands(P0, "Swamp", 4);
    t.answer_choose(P0, &[obj(host)]);
    t.activate(P0, altar, 1, &[]).expect("craft");
    t.resolve_all();
    assert_eq!(zones_of(&t, RATS), [Zone::Exile; 2], "{}", t.dump_log());
    let bonemass = t.named_on_battlefield("Wretched Bonemass");
    assert_eq!(bonemass.len(), 1, "{}", t.dump_log());
    assert_eq!(t.pt(bonemass[0]), (5, 5), "{}", t.dump_log());
    // "Exile enchanted creature and all Auras attached to it. At the beginning of the next end
    // step, return that card to the battlefield under its owner's control. If you do, return the
    // other cards exiled this way ...": both cards return first, at the same time. "Whenever
    // Satoru and/or one or more other nontoken creatures you control enter, if none of them were
    // cast or no mana was spent to cast them, draw a card."
    let mut t = main_phase();
    let host = melded(&mut t, P0, RATS, "Chittering Host");
    t.lands(P0, "Plains", 6);
    cast_resolve(&mut t, P0, "Flickerform", &[obj(host)]);
    let aura = t.named_on_battlefield("Flickerform")[0];
    t.activate(P0, aura, 0, &[]).expect("activated");
    t.resolve_all();
    t.battlefield(P0, "Satoru, the Infiltrator");
    t.library_top(P0, "Island");
    t.library_top(P0, "Island");
    let hand = t.hand_size(P0);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(
        zones_of(&t, RATS),
        [Zone::Battlefield; 2],
        "{}",
        t.dump_log()
    );
    assert_eq!(t.named_on_battlefield("Flickerform").len(), 1);
    assert_eq!(t.hand_size(P0), hand + 1, "{}", t.dump_log());
    // "Exile target creature and all Auras attached to it. Note the number and kind of counters
    // that were on that creature. When this artifact leaves the battlefield or becomes untapped,
    // return that exiled card to the battlefield under its owner's control tapped with the noted
    // number and kind of counters on it."
    let mut t = main_phase();
    let coffin = t.battlefield(P0, "Tawnos's Coffin");
    let host = melded(&mut t, P1, RATS, "Chittering Host");
    t.g.add_counters(obj(host), types::counters::PLUS1, 2, None);
    t.lands(P0, "Swamp", 3);
    t.activate(P0, coffin, 0, &[obj(host)]).expect("activated");
    t.resolve_all();
    assert_eq!(zones_of(&t, RATS), [Zone::Exile; 2], "{}", t.dump_log());
    t.g.destroy(coffin, None);
    t.resolve_all();
    for name in RATS {
        let back = t.named_on_battlefield(name);
        assert_eq!(back.len(), 1, "{name}\n{}", t.dump_log());
        assert_eq!(t.counters(back[0], types::counters::PLUS1), 2, "{name}");
        assert!(t.g.obj(back[0]).tapped, "{name}");
    }
}

// --- 4. The choice of a copy of Primal Clay --------------------------------------------------

#[test]
fn a_vesuvan_shapeshifter_keeps_its_choice_once_it_no_longer_is_the_copy() {
    // "As this creature enters or is turned face up, you may choose another creature on the
    // battlefield. If you do, until this creature is turned face down, it becomes a copy of
    // that creature, except ..."
    cr!("613.2a", "614.12", "614.1e", "611.2b", "707.2");
    interp!("as-enters-choice-outlasts-the-copy-effect");
    ruling!(
        "Vesuvan Shapeshifter",
        "Any \"As [this creature] enters the battlefield\" or \"[This creature] enters the battlefield with\" abilities of the copied creature will also work."
    );
    ruling!(
        "Aquamorph Entity",
        "or a Vesuvan Shapeshifter turns face up as a copy of one, the controller of the creature entering gets to make the choice"
    );
    use mtg_engine::facedown::{turn_face_down, turn_face_up};
    use mtg_engine::keywords::KeywordKind::Flying;
    for (name, pick, pt, flying) in [
        ("Aquamorph Entity", 1, (1, 5), false),
        ("Primal Clay", 1, (2, 2), true),
    ] {
        // The copy it is as it enters, or (only the Entity's choice is also made then) as it's
        // turned face up.
        for turned_up in [false, true] {
            if turned_up && name == "Primal Clay" {
                continue;
            }
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            t.answer(P1, DecisionKind::Option, Answer::Index(0));
            let copied = cast_resolve(&mut t, P1, name, &[]);
            let copied = t.g.current(copied);
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.set_step(P0, Step::PrecombatMain);
            t.answer_choose(P0, &[obj(if turned_up { bears } else { copied })]);
            t.answer(P0, DecisionKind::Option, Answer::Index(pick));
            let shapeshifter = cast_resolve(&mut t, P0, "Vesuvan Shapeshifter", &[]);
            let shapeshifter = t.g.current(shapeshifter);
            if turned_up {
                assert!(turn_face_down(&mut t.g, shapeshifter));
                t.settle();
                t.answer_choose(P0, &[obj(copied)]);
                assert!(turn_face_up(&mut t.g, shapeshifter, true));
                t.settle();
            }
            let what = format!("{name} {turned_up}");
            assert_eq!(t.obj(shapeshifter).chars.name.as_str(), name, "{what}");
            assert_eq!(t.pt(shapeshifter), pt, "{what}");
            assert!(turn_face_down(&mut t.g, shapeshifter));
            t.settle();
            assert_eq!(t.pt(shapeshifter), (2, 2), "{what}");
            // Turned face up without copying anything, it's of the size chosen; as a copy of
            // Grizzly Bears, a copy effect later than the choice, it's a 2/2 without flying.
            t.answer_choose(P0, &[]);
            assert!(turn_face_up(&mut t.g, shapeshifter, true));
            t.settle();
            let now = t.obj(shapeshifter);
            assert_eq!(now.chars.name.as_str(), "Vesuvan Shapeshifter", "{what}");
            assert_eq!(now.has_keyword(Flying), flying, "{what}");
            assert_eq!(t.pt(shapeshifter), pt, "{what}");
            assert!(turn_face_down(&mut t.g, shapeshifter));
            t.settle();
            t.answer_choose(P0, &[obj(bears)]);
            assert!(turn_face_up(&mut t.g, shapeshifter, true));
            t.settle();
            assert!(!t.obj(shapeshifter).has_keyword(Flying), "{what}");
            assert_eq!(t.pt(shapeshifter), (2, 2), "{what}");
        }
    }
}

// --- 5. Cards returned to a hand this way ----------------------------------------------------

#[test]
fn only_what_got_to_the_hand_was_returned_to_the_hand_this_way() {
    cr!("608.2c", "614.6", "903.9b", "704.5d");
    interp!("put-a-card-this-way-asks-where-it-went");
    ruling!(
        "The Eagles Are Coming!",
        "Any creature tokens that were returned to your hand are counted by the delayed triggered ability. You'll get a Bird Soldier token for each of them."
    );
    // P0's commander Isamaru and another creature of theirs are returned; Isamaru goes to the
    // command zone instead if `command`.
    for command in [false, true] {
        let board = |other: &str| {
            let mut t = main_phase();
            t.g.config.variant = Variant::Commander;
            let hound = t.battlefield(P0, "Isamaru, Hound of Konda");
            t.g.obj_mut(hound).is_commander = true;
            let second = match other {
                "Goblin Token" => {
                    cast_resolve(&mut t, P0, "Dragon Fodder", &[]);
                    t.named_on_battlefield(other)[0]
                }
                _ => t.battlefield(P0, other),
            };
            t.answer_yes(P0, command);
            (t, [obj(hound), obj(second)])
        };
        let hands = usize::from(!command);
        // "Return any number of target nonland, nontoken permanents you control to their
        // owners' hands. Draw a card for each card returned to your hand this way."
        let (mut t, both) = board("Grizzly Bears");
        for _ in 0..3 {
            t.library_top(P0, "Island");
        }
        mana_for(&mut t, P0, "Paradoxical Outcome");
        let outcome = t.hand(P0, "Paradoxical Outcome");
        t.answer_targets(P0, &both);
        t.cast(P0, outcome).go();
        t.resolve_all();
        assert_eq!(t.g.command.len(), usize::from(command));
        assert_eq!(t.hand_size(P0), 2 * (1 + hands), "{}", t.dump_log());
        // "Return one or two target nonland permanents to their owners' hands. Then if you
        // control a Merfolk, create a 1/1 white and blue Merfolk creature token for each
        // permanent returned to its owner's hand this way."
        let (mut t, both) = board("Goblin Token");
        t.battlefield(P0, "Merfolk of the Pearl Trident");
        mana_for(&mut t, P0, "Wanderwine Farewell");
        let farewell = t.hand(P0, "Wanderwine Farewell");
        t.cast(P0, farewell).targets(&both).go();
        t.resolve_all();
        let merfolk = t.named_on_battlefield("Merfolk Token").len();
        assert_eq!(merfolk, 1 + hands, "{}", t.dump_log());
        // "Return any number of target creatures you own to your hand [kicked]. At the
        // beginning of the next upkeep, create a 4/4 white Bird Soldier creature token with
        // flying for each creature returned to your hand this way."
        let (mut t, both) = board("Goblin Token");
        mana_for(&mut t, P0, "The Eagles Are Coming!");
        t.lands(P0, "Plains", 4);
        let eagles = t.hand(P0, "The Eagles Are Coming!");
        t.cast(P0, eagles).kicked(true).targets(&both).go();
        t.resolve_all();
        assert!(!t.on_battlefield(both[1].object().unwrap()));
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        let birds = t.named_on_battlefield("Bird Soldier Token").len();
        assert_eq!(birds, 1 + hands, "{}", t.dump_log());
    }
}

// --- 2. The defending player, when one is known -----------------------------------------------

#[test]
fn the_defending_player_is_chosen_only_among_several() {
    cr!("508.5", "508.5a", "800.4a");
    // "Whenever equipped creature deals damage to a blocking creature, this Equipment deals that
    // much damage to each other creature defending player controls."
    let which = |t: &TestGame| {
        let asks = |d: &Decision| {
            matches!(d, Decision::ChooseEntities { candidates, .. }
                if candidates.iter().any(|c| matches!(c, Entity::Player(_))))
        };
        t.offered().iter().any(|(_, d)| asks(d))
    };
    // The equipped creature attacks P2, or it stays home and pings the creature P2 blocks with
    // once P1 has lost the game.
    for attacks in [true, false] {
        let mut t = TestGame::new(3);
        let sorcerer = t.battlefield(P0, "Prodigal Sorcerer");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let gama = t.battlefield(P0, "Kusari-Gama");
        assert!(t.g.attach(gama, obj(sorcerer)));
        let wall = t.battlefield(P2, "Wall of Stone");
        let theirs = [P1, P2].map(|p| t.battlefield(p, "Ancient Brontodon"));
        t.set_step(P0, Step::BeginningOfCombat);
        let other = if attacks { sorcerer } else { giant };
        let attackers = vec![(bears, Entity::Player(P1)), (other, Entity::Player(P2))];
        t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attackers));
        t.answer(
            P2,
            DecisionKind::Blockers,
            Answer::Blockers(vec![(wall, other)]),
        );
        t.advance_to(P0, Step::DeclareBlockers);
        if attacks {
            t.advance_to(P0, Step::CombatDamage);
        } else {
            t.g.players[1].life = 0;
            t.settle();
            t.activate(P0, sorcerer, 0, &[obj(wall)]).unwrap();
        }
        t.resolve_all();
        assert_eq!(
            t.obj_now(theirs[1]).damage,
            1,
            "{attacks}: {}",
            t.dump_log()
        );
        assert!(
            !attacks || t.obj_now(theirs[0]).damage == 0,
            "{}",
            t.dump_log()
        );
        assert!(!which(&t), "{attacks}: {:?}", t.offered());
    }
}

// --- 3. Discarded cards put into a hidden zone ------------------------------------------------

/// What happens to the cards a player discards.
#[derive(Clone, Copy, Debug, PartialEq)]
enum To {
    Graveyard,
    /// "... discard it, but you may put it on top of your library instead of into your
    /// graveyard": not revealed.
    LibraryOfLeng,
    /// "If a card would be put into enchanted player's graveyard from anywhere, instead that
    /// card is revealed and put on the bottom of that player's library."
    WheelOfSunAndMoon,
}

use To::*;

/// `p` has `hand` in their hand, and what they discard goes where `to` says.
fn discarding(p: PlayerId, hand: &[&str], to: To) -> (TestGame, Vec<ObjectId>) {
    let mut t = main_phase();
    for _ in 0..3 {
        t.library_top(P0, "Island");
        t.library_top(P1, "Island");
    }
    match to {
        Graveyard => {}
        LibraryOfLeng => {
            t.battlefield(p, "Library of Leng");
        }
        WheelOfSunAndMoon => {
            t.lands(P0, "Plains", 2);
            let wheel = t.hand(P0, "Wheel of Sun and Moon");
            t.cast(P0, wheel).target(p).go();
            t.resolve_all();
        }
    }
    let ids: Vec<ObjectId> = hand.iter().map(|c| t.hand(p, c)).collect();
    // (Library of Leng's option.)
    for _ in ids.iter().filter(|_| to == LibraryOfLeng) {
        t.answer_yes(p, true);
    }
    (t, ids)
}

fn in_library(t: &TestGame, card: ObjectId) -> bool {
    matches!(t.g.obj(t.g.current(card)).zone, object::Zone::Library(_))
}

#[test]
fn a_card_discarded_onto_the_library_is_a_card_discarded_this_way() {
    cr!("701.9c");
    ruling!(
        "Library of Leng",
        "The ability replaces the normal discard action with a discard action"
    );
    for to in [Graveyard, LibraryOfLeng, WheelOfSunAndMoon] {
        // "Each other player discards a card. You draw a card for each card discarded this way."
        let (mut t, ids) = discarding(P1, &["Hill Giant"], to);
        cast_resolve(&mut t, P0, "Syphon Mind", &[]);
        assert_eq!(in_library(&t, ids[0]), to != Graveyard, "{to:?}");
        assert_eq!(t.hand_size(P0), 1, "{to:?} {}", t.dump_log());
        // "Target opponent discards two cards. If fewer than two cards were discarded this way,
        // you draw cards equal to the difference."
        let (mut t, _) = discarding(P1, &["Hill Giant", "Forest"], to);
        cast_resolve(&mut t, P0, "Skull Raid", &[Entity::Player(P1)]);
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0), "{to:?}");
        // "... each opponent discards a card. For each opponent who can't, you draw a card."
        let (mut t, _) = discarding(P1, &["Hill Giant"], to);
        cast_resolve(&mut t, P0, "Refurbished Familiar", &[]);
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0), "{to:?}");
        // "... discard your hand. Each opponent sacrifices a creature of their choice for each
        // card discarded this way."
        let (mut t, _) = discarding(P0, &["Hill Giant", "Forest"], to);
        for _ in 0..3 {
            t.battlefield(P1, "Grizzly Bears");
        }
        cast_resolve(&mut t, P0, "Malfegor", &[]);
        let left = t.named_on_battlefield("Grizzly Bears").len();
        assert_eq!(left, 1, "{to:?} {}", t.dump_log());
        // "... then draws as many cards as they discarded this way."
        let (mut t, _) = discarding(P1, &["Hill Giant", "Forest"], to);
        cast_resolve(&mut t, P0, "Forget", &[Entity::Player(P1)]);
        assert_eq!(t.hand_size(P1), 2, "{to:?} {}", t.dump_log());
    }
}

#[test]
fn a_card_with_undefined_characteristics_isnt_a_land_card_nor_a_nonland_card() {
    cr!("701.9c");
    for to in [Graveyard, LibraryOfLeng, WheelOfSunAndMoon] {
        let known = to != LibraryOfLeng;
        for card in ["Forest", "Hill Giant", "Shock"] {
            let land = card == "Forest";
            let what = format!("{to:?}, {card}");
            // "Target player discards a card. If a land card is discarded this way, return ~ to
            // its owner's hand."
            let (mut t, _) = discarding(P1, &[card], to);
            cast_resolve(&mut t, P0, "Psychic Miasma", &[Entity::Player(P1)]);
            assert_eq!(t.in_hand(P0, "Psychic Miasma"), known && land, "{what}");
            // "Whenever an opponent discards a noncreature, nonland card, draw a card."
            let (mut t, _) = discarding(P1, &[card], to);
            t.battlefield(P0, "Waste Not");
            cast_resolve(&mut t, P0, "Mind Rot", &[Entity::Player(P1)]);
            assert_eq!(t.hand_size(P0) == 1, known && card == "Shock", "{what}");
            // "Draw X cards, then discard X cards. Create a 1/1 white Spirit creature token with
            // flying for each card type among cards discarded this way."
            let (mut t, ids) = discarding(P0, &[card], to);
            t.lands(P0, "Island", 2);
            t.answer_choose(P0, &[obj(ids[0])]);
            let epiphany = t.hand(P0, "Occult Epiphany");
            t.cast(P0, epiphany).x(1).go();
            t.resolve_all();
            let spirits = t.named_on_battlefield("Spirit Token").len();
            assert_eq!(spirits, usize::from(known), "{what}: {}", t.dump_log());
            // "Each player discards a card. If you discarded a card this way, draw a card.": it's
            // a card whatever it is.
            let (mut t, _) = discarding(P0, &[card], to);
            t.library_top(P0, "Swamp");
            cast_resolve(&mut t, P0, "Fanatic of the Harrowing", &[]);
            assert_eq!(t.hand_size(P0), 1, "{what}: {}", t.dump_log());
        }
    }
}

#[test]
fn a_discarded_card_revealed_on_its_way_to_a_hidden_zone_is_known() {
    cr!("701.9c", "701.50a", "608.2h");
    ruling!("Wheel of Sun and Moon", "they are instead all revealed");
    for to in [Graveyard, LibraryOfLeng, WheelOfSunAndMoon] {
        // Only Library of Leng's card has undefined characteristics.
        let known = to != LibraryOfLeng;
        for card in ["Hill Giant", "Forest"] {
            let land = card == "Forest";
            let what = format!("{to:?}, {card}");
            // Connive.
            let (mut t, ids) = discarding(P0, &[card], to);
            t.answer_choose(P0, &[obj(ids[0])]);
            let informant = cast_resolve(&mut t, P0, "Raffine's Informant", &[]);
            let counters = t.counters(t.g.current(informant), types::counters::PLUS1);
            assert_eq!(counters == 1, known && !land, "{what}");
            // Recruit: "Draw a card, then discard a card. If you discarded a nonland card, create a
            // 1/1 white Human Soldier creature token."
            let (mut t, ids) = discarding(P0, &[card], to);
            t.answer_choose(P0, &[obj(ids[0])]);
            cast_resolve(&mut t, P0, "Long Lake Nuisance", &[]);
            let soldiers = t.named_on_battlefield("Human Soldier Token").len();
            assert_eq!(soldiers == 1, known && !land, "{what}: {}", t.dump_log());
            // "This creature deals damage to that player equal to that card's mana value."
            let (mut t, _) = discarding(P1, &[card], to);
            t.answer_targets(P0, &[Entity::Player(P1)]);
            cast_resolve(&mut t, P0, "Hellhole Rats", &[]);
            let damage = 20 - t.life(P1);
            assert_eq!(damage, if known && !land { 4 } else { 0 }, "{what}");
            // "... You gain 3 life for each land card discarded this way."
            let (mut t, _) = discarding(P1, &[card], to);
            cast_resolve(&mut t, P0, "Gerrard's Verdict", &[Entity::Player(P1)]);
            assert_eq!(t.life(P0) == 23, known && land, "{what}");
            // "Whenever an opponent discards a creature card, create a 2/2 black Zombie
            // creature token."
            let (mut t, _) = discarding(P1, &[card], to);
            t.battlefield(P0, "Waste Not");
            cast_resolve(&mut t, P0, "Mind Rot", &[Entity::Player(P1)]);
            let zombies = t.named_on_battlefield("Zombie Token").len();
            assert_eq!(zombies == 1, known && !land, "{what}");
            // "As this enchantment enters, discard your hand."
            let (mut t, _) = discarding(P0, &[card], to);
            t.battlefield(P1, "Waste Not");
            cast_resolve(&mut t, P0, "Heightened Awareness", &[]);
            let zombies = t.named_on_battlefield("Zombie Token").len();
            assert_eq!(zombies == 1, known && !land, "{what}: {}", t.dump_log());
        }
    }
}

#[test]
fn a_card_revealed_as_its_discarded_is_known_wherever_it_goes() {
    cr!("701.9c", "701.20a");
    ruling!(
        "Library of Leng",
        "the card is not revealed unless the spell or ability requiring the discard specifically says it is"
    );
    ruling!(
        "Nephalia Academy",
        "When you apply Nephalia Academy\u{2019}s effect, the card was still discarded."
    );
    let zombies = |t: &TestGame| t.named_on_battlefield("Zombie Token").len();
    // "Target opponent reveals their hand. You choose a card from it. That player discards that
    // card.": Library of Leng's card was revealed.
    let (mut t, ids) = discarding(P1, &["Hill Giant"], LibraryOfLeng);
    t.battlefield(P0, "Waste Not");
    t.answer_choose(P0, &[obj(ids[0])]);
    cast_resolve(&mut t, P0, "Coercion", &[Entity::Player(P1)]);
    assert!(in_library(&t, ids[0]), "{}", t.dump_log());
    assert_eq!(zombies(&t), 1, "{}", t.dump_log());
    // "Your opponents play with their hands revealed.", and "Play with the top card of your
    // library revealed."
    for (p, shows) in [(P0, "Telepathy"), (P1, "Courser of Kruphix")] {
        let (mut t, ids) = discarding(P1, &["Hill Giant"], LibraryOfLeng);
        t.battlefield(p, shows);
        t.battlefield(P0, "Waste Not");
        cast_resolve(&mut t, P0, "Mind Rot", &[Entity::Player(P1)]);
        assert!(in_library(&t, ids[0]), "{shows}: {}", t.dump_log());
        assert_eq!(zombies(&t), 1, "{shows}: {}", t.dump_log());
    }
    // "... you may reveal that card and put it on top of your library instead", and "If
    // Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel Colossus
    // and shuffle it into its owner's library instead."
    for (card, academy, damage) in [("Hill Giant", true, 4), ("Darksteel Colossus", false, 11)] {
        let (mut t, ids) = discarding(P1, &[card], Graveyard);
        if academy {
            t.battlefield(P1, "Nephalia Academy");
            t.answer_yes(P1, true);
        }
        t.battlefield(P0, "Waste Not");
        t.answer_targets(P0, &[Entity::Player(P1)]);
        cast_resolve(&mut t, P0, "Hellhole Rats", &[]);
        assert!(in_library(&t, ids[0]), "{card}: {}", t.dump_log());
        assert_eq!((20 - t.life(P1), zombies(&t)), (damage, 1), "{card}");
    }
}

#[test]
fn a_card_discarded_into_a_hidden_zone_cant_be_found_there() {
    cr!("400.7j", "701.9c", "608.2h");
    ruling!(
        "Necropotence",
        "If a discarded card isn\u{2019}t put into your graveyard"
    );
    for to in [Graveyard, LibraryOfLeng, WheelOfSunAndMoon] {
        let there = to == Graveyard;
        // "... draw a card, then discard a card. If there are four or more chorus counters on
        // Malcolm, you may cast the discarded card without paying its mana cost."
        let (mut t, ids) = discarding(P0, &["Hill Giant"], to);
        let malcolm = t.battlefield(P0, "Malcolm, Alluring Scoundrel");
        t.g.add_counters(obj(malcolm), "chorus", 4, None);
        t.answer_choose(P0, &[obj(ids[0])]);
        if to != LibraryOfLeng {
            t.answer_yes(P0, true);
        }
        t.set_step(P0, Step::BeginningOfCombat);
        t.answer(
            P0,
            DecisionKind::Attackers,
            Answer::Attackers(vec![(malcolm, Entity::Player(P1))]),
        );
        t.advance_to(P0, Step::CombatDamage);
        t.resolve_all();
        let giants = t.named_on_battlefield("Hill Giant").len();
        assert_eq!(giants, there as usize, "{to:?} {}", t.dump_log());
        assert_eq!(in_library(&t, ids[0]), !there, "{to:?} {}", t.dump_log());
        // "Whenever you discard a card, exile that card from your graveyard.", though the card
        // may be revealed on top of the library.
        for courser in [false, true] {
            let (mut t, ids) = discarding(P0, &["Hill Giant"], to);
            t.battlefield(P0, "Necropotence");
            if courser {
                t.battlefield(P0, "Courser of Kruphix");
            }
            cast_resolve(&mut t, P0, "Mind Rot", &[Entity::Player(P0)]);
            assert_eq!(t.g.exile.len(), there as usize, "{to:?} {}", t.dump_log());
            assert_eq!(in_library(&t, ids[0]), !there, "{to:?} {}", t.dump_log());
        }
        // "Whenever you discard a creature card, you may pay {2}{U}. If you do, create a tapped
        // token that's a copy of that card, except it's a 4/4 black Zombie.": it's copied as it
        // last existed, once it's known that a creature card was discarded.
        let (mut t, _) = discarding(P0, &["Serra Angel"], to);
        t.battlefield(P0, "Hashaton, Scarab's Fist");
        t.lands(P0, "Island", 3);
        for _ in 0..2 {
            t.answer_yes(P0, true);
        }
        cast_resolve(&mut t, P0, "Mind Rot", &[Entity::Player(P0)]);
        let made = t.named_on_battlefield("Serra Angel");
        assert_eq!(made.len(), (to != LibraryOfLeng) as usize, "{to:?}");
        for token in made {
            assert_eq!(t.pt(token), (4, 4));
            assert!(t.obj(token).chars.has_subtype("Zombie"), "{to:?}");
        }
        // "You may choose an artifact or creature card with mana value 1 you discarded this way
        // ...": a card in the library isn't among the choices.
        let (mut t, ids) = discarding(P0, &["Llanowar Elves"], to);
        let kayla = t.battlefield(P0, "Queen Kayla bin-Kroog");
        t.lands(P0, "Island", 4);
        t.answer_choose_moved(P0, &[obj(ids[0])]);
        t.activate(P0, kayla, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.on_battlefield(ids[0]), there, "{to:?} {}", t.dump_log());
        let elves = |c: &Entity| {
            c.object()
                .is_some_and(|o| !t.g.is_live(o) && t.g.obj(o).stand_in.is_some())
        };
        let offered = |(_, d): &(PlayerId, Decision)| matches!(d, Decision::ChooseEntities { candidates, .. } if candidates.iter().any(elves));
        assert!(!t.offered().iter().any(offered), "{to:?} {:?}", t.offered());
    }
}

// --- 8. Spells cast from an opponent's hand --------------------------------------------------

#[test]
fn an_effect_about_your_hand_isnt_about_an_opponents() {
    cr!("402.1", "118.9", "101.2", "601.3", "305.1");
    ruling!(
        "Access Maze",
        "The spells you cast using Access Maze's ability have an alternative cost that's paying life equal to their mana value."
    );
    // P0's Sen Triplets: "... You may play lands and cast spells from that player's hand this
    // turn."
    let sen_triplets = || {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Sen Triplets");
        t.advance_to(P0, Step::Upkeep);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.resolve_all();
        t.advance_to(P0, Step::PrecombatMain);
        t
    };
    let castable = |t: &mut TestGame, id: ObjectId| {
        t.g.turn.priority = Some(P0);
        t.g.legal_actions(P0)
            .iter()
            .any(|a| matches!(a, Action::Cast { card, .. } if *card == id))
    };
    for whose in [P0, P1] {
        let own = whose == P0;
        // "Once each turn, you may pay {0} rather than pay the mana cost for a colorless spell
        // you cast from your hand."
        let mut t = sen_triplets();
        t.battlefield(P0, "Darksteel Monolith");
        let colorless = t.hand(whose, "Ulamog, the Ceaseless Hunger");
        assert_eq!(castable(&mut t, colorless), own, "{whose:?}");
        // "Once during each of your turns, you may cast a spell from your hand by paying life
        // equal to its mana value rather than paying its mana cost."
        let mut t = sen_triplets();
        let room = t.battlefield(P0, "Cramped Vents // Access Maze");
        assert!(mtg_engine::rooms::unlock(&mut t.g, room, 1, P0));
        t.settle();
        let giant = t.hand(whose, "Hill Giant");
        assert_eq!(castable(&mut t, giant), own, "{whose:?}");
        // "You can't play lands or cast spells from your hand."
        let mut t = sen_triplets();
        t.battlefield(P0, "Experimental Frenzy");
        let (giant, forest) = (t.hand(whose, "Hill Giant"), t.hand(whose, "Forest"));
        mana_for(&mut t, P0, "Hill Giant");
        assert_eq!(castable(&mut t, giant), !own, "{whose:?}");
        assert_eq!(t.play_land(P0, forest).is_ok(), !own, "{whose:?}");
        // "... Until your next turn, players may play cards they exiled this way, and they
        // can't play cards from their hand."
        let mut t = sen_triplets();
        let vessel = t.battlefield(P0, "Memory Vessel");
        let (giant, forest) = (t.hand(whose, "Hill Giant"), t.hand(whose, "Forest"));
        t.activate(P0, vessel, 0, &[]).unwrap();
        t.resolve_all();
        mana_for(&mut t, P0, "Hill Giant");
        assert_eq!(castable(&mut t, giant), !own, "{whose:?}");
        assert_eq!(t.play_land(P0, forest).is_ok(), !own, "{whose:?}");
    }
}

#[test]
fn a_card_in_an_opponents_hand_is_judged_as_the_spell_cast_from_there() {
    cr!("402.1", "601.2a", "601.2f", "601.3", "702.144a");
    supported("The Twelfth Doctor");
    for own in [false, true] {
        // "Spells you cast from anywhere other than your hand cost {2} less to cast."
        let (mut t, theirs) = sen_triplets("Hill Giant");
        t.battlefield(P0, "Sage of the Beyond");
        t.lands(P0, "Mountain", 2);
        let mine = t.hand(P0, "Hill Giant");
        let giant = if own { mine } else { theirs };
        assert_eq!(can_cast(&mut t, P0, giant, CastMethod::Normal), !own);
        // "The first spell you cast from anywhere other than your hand each turn has
        // demonstrate."
        let (mut t, theirs) = sen_triplets("Shock");
        t.battlefield(P0, "The Twelfth Doctor");
        t.lands(P0, "Mountain", 1);
        let mine = t.hand(P0, "Shock");
        let shock = if own { mine } else { theirs };
        t.answer_yes(P0, true);
        t.cast(P0, shock).target(P1).go();
        t.resolve_all();
        // (Its copy, the opponent's, and itself.)
        let copies = if own { 0 } else { 2 };
        assert_eq!(t.life(P1), 20 - 2 * (1 + copies), "{own}: {}", t.dump_log());
    }
}

#[test]
fn a_spell_cast_from_an_opponents_graveyard_isnt_cast_from_yours() {
    cr!("400.3", "601.2a", "603.2");
    // "Whenever Wrexial deals combat damage to a player, you may cast target instant or sorcery
    // card from that player's graveyard without paying its mana cost."; "Whenever you cast a
    // spell from your graveyard, draw a card." (Secrets of the Dead); "Whenever a player casts a
    // spell from a graveyard, draw a card." (River Kelpie).
    supported("Wrexial, the Risen Deep");
    for (watcher, any) in [("Secrets of the Dead", false), ("River Kelpie", true)] {
        supported(watcher);
        let mut t = main_phase();
        let wrexial = t.battlefield(P0, "Wrexial, the Risen Deep");
        t.battlefield(P0, watcher);
        // "Draw a card. Flashback {2}{U}" in P0's graveyard, "~ deals 3 damage to target player
        // or planeswalker." in P1's.
        let think = t.graveyard(P0, "Think Twice");
        let spike = t.graveyard(P1, "Lava Spike");
        t.answer_targets(P0, &[obj(spike)]);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        let attack = vec![(wrexial, Entity::Player(P1))];
        t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
        let hand = t.hand_size(P0);
        t.advance_to(P0, Step::CombatDamage);
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - 5 - 3, "{watcher}: {}", t.dump_log());
        assert_eq!(t.hand_size(P0) - hand, usize::from(any), "{watcher}");
        t.advance_to(P0, Step::PostcombatMain);
        t.lands(P0, "Island", 3);
        let hand = t.hand_size(P0);
        t.cast(P0, think)
            .method(CastMethod::Keyword(keywords::KeywordKind::Flashback))
            .go();
        t.resolve_all();
        assert_eq!(t.hand_size(P0) - hand, 2, "{watcher}: {}", t.dump_log());
    }
}

// --- 9. Payments with several mana abilities that cost mana ------------------------------------

#[test]
fn a_mana_ability_that_costs_mana_pays_for_another() {
    cr!("605.3a", "601.2g", "106.4");
    // "{U/R}, {T}: Add {U}{U}, {U}{R}, or {R}{R}." makes the {U} for "{W/U}, {T}: Add {W}{W},
    // {W}{U}, or {U}{U}.", also if none of the mana it makes is needed otherwise.
    let lands = ["Mystic Gate", "Cascade Bluffs", "Mountain"];
    check(
        &lands,
        &["{W}", "{W}{W}{U}", "{W}{U}{R}", "{C}{C}{R}"],
        &["{W}{W}{U}{1}", "{W}{C}", "{B}"],
    );
    let mut t = main_phase();
    for land in lands {
        t.battlefield(P0, land);
    }
    let giant = t.battlefield(P1, "Hill Giant");
    let swords = t.hand(P0, "Swords to Plowshares");
    assert!(can_cast(&mut t, P0, swords, CastMethod::Normal));
    t.cast(P0, swords).target(obj(giant)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 23);
    // "{2}, {T}: Add one mana of any color."
    check(
        &["Celestial Prism", "Izzet Signet", "Forest"],
        &["{B}", "{U}{R}"],
        &["{B}{1}", "{C}"],
    );
    // Three in a row: the Swamp pays for the Izzet Signet, that for the Dimir Signet, and that
    // for the Mossfire Valley.
    check(
        &["Izzet Signet", "Dimir Signet", "Mossfire Valley", "Swamp"],
        &["{R}{W/U}{R}{G}", "{R}{R}{G}{B}"],
        &["{R}{R}{G}{G}", "{5}"],
    );
    // The Plains pays for the Rugged Prairie, and that for the Cascade Bluffs: the Badlands is
    // needed for {B}.
    check(
        &["Rugged Prairie", "Cascade Bluffs", "Badlands", "Plains"],
        &["{B}{U}", "{1}{U}{R}{B}"],
        &["{B}{B}{U}"],
    );
    let signets = ["Izzet", "Golgari", "Selesnya", "Boros", "Dimir"].map(|s| format!("{s} Signet"));
    let mut all: Vec<&str> = signets.iter().map(|s| s.as_str()).collect();
    all.push("Wastes");
    check(&all, &["{1}{W}{U}{B}{R}{G}"], &["{7}", "{C}{W}"]);
}

#[test]
fn objects_taken_for_mana_pay_for_several_mana_abilities_that_cost_mana() {
    cr!("605.3a", "601.2g", "118.3", "106.4");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // "{T}, Sacrifice a creature: Add {B}{B}." pays for both Signets, or for one that pays for
    // the other.
    let mine = ["Phyrexian Tower", "Memnite", "Boros Signet", "Izzet Signet"];
    check(
        &mine,
        &["{2}{R}{U}", "{W}{R}{U}{R}", "{B}{W}{U}{R}"],
        &["{B}{B}{U}{R}", "{C}{W}{U}{R}", "{5}"],
    );
    // Kykar costs {1}{U}{R}{W}. ({U}{R}{W} would take only the Tower's {C}.)
    let (mut t, kykar) = with_spell(&mine, &[], &[], "Kykar, Wind's Fury");
    assert!(can_cast(&mut t, P0, kykar, CastMethod::Normal));
    t.cast(P0, kykar).go();
    assert!(t.in_graveyard(P0, "Memnite"));
    let (mut t, charm) = with_spell(&mine, &[], &[], "Jeskai Charm");
    t.cast(P0, charm)
        .modes(&[1])
        .target(Entity::Player(P1))
        .go();
    assert!(!t.in_graveyard(P0, "Memnite"));
    // An artifact is sacrificed for {C}{C} once its own mana has been made, also for the other
    // Signet, and the Ironworks last.
    let works = [
        "Golgari Signet",
        "Izzet Signet",
        "Krark-Clan Ironworks",
        "Llanowar Elves",
    ];
    check(
        &works,
        &["{3}{G}{R}{U}{B}", "{6}{G}{U}{R}", "{9}"],
        &["{7}{G}{U}{R}", "{G}{G}{B}{B}"],
    );
    // The creature makes its own mana, or is tapped for the Drum's, before it's sacrificed.
    check(
        &[
            "Golgari Signet",
            "Prophetic Prism",
            "Ashnod's Altar",
            "Llanowar Elves",
        ],
        &["{U}{B}{G}{C}"],
        &["{U}{B}{G}{C}{C}", "{U}{W}"],
    );
    check(
        &[
            "Izzet Signet",
            "Boros Signet",
            "Phyrexian Tower",
            "Springleaf Drum",
            "Memnite",
        ],
        &["{3}{B}{G}", "{R}{G}{R}{B}"],
        &["{4}{B}{G}", "{B}{B}{G}{G}"],
    );
    // "{B}, {T}, Sacrifice a creature: Add {C}{C}{C}." is the first of two itself.
    check(
        &["Transmogrant Altar", "Izzet Signet", "Swamp", "Memnite"],
        &["{U}{R}{C}{C}"],
        &["{U}{R}{C}{C}{C}", "{B}{U}"],
    );
}

#[test]
fn a_creature_is_tapped_for_mana_before_it_is_sacrificed_for_a_signet() {
    cr!("605.3a", "601.2g", "118.3");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // "{T}, Tap an untapped creature you control: Add one mana of any color.", then "Sacrifice a
    // creature: Add {C}{C}." for the Signet's {1}.
    let mine = [
        "Izzet Signet",
        "Ashnod's Altar",
        "Springleaf Drum",
        "Memnite",
    ];
    check(
        &mine,
        &["{R}{G}", "{G}{U}{R}", "{C}{G}{U}{R}"],
        &["{G}{G}", "{C}{C}{G}{U}{R}"],
    );
    let (mut t, charm) = with_spell(&mine, &[], &[], "Temur Charm");
    assert!(can_cast(&mut t, P0, charm, CastMethod::Normal));
    t.cast(P0, charm).modes(&[2]).go();
    assert!(t.in_graveyard(P0, "Memnite"));
}

#[test]
fn a_land_is_sacrificed_for_mana_it_could_make_before_what_that_mana_counts() {
    cr!("106.7", "605.3a", "601.2g");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // "Sacrifice a land: Add one mana of any type the sacrificed land could produce.": red only
    // as long as there's devotion to red, and green only as long as there's a creature.
    check(
        &[
            "Nykthos, Shrine to Nyx",
            "Squandered Resources",
            "Skirk Prospector",
        ],
        &["{C}{R}{R}", "{C}{G}{R}", "{R}{R}"],
        &["{C}{R}{R}{R}", "{C}{U}"],
    );
    check(
        &["Gaea's Cradle", "Squandered Resources", "Blood Pet"],
        &["{G}{G}{B}"],
        &["{G}{G}{G}", "{G}{G}{B}{B}"],
    );
    // Reflecting Pool could produce black mana only as long as Nykthos could.
    check(
        &[
            "Nykthos, Shrine to Nyx",
            "Squandered Resources",
            "Hill Giant",
            "Reflecting Pool",
        ],
        &["{B}{R}{C}{B}", "{B}{B}{G}", "{B}{B}{C}{C}"],
        &["{B}{B}{G}{R}", "{B}{B}{B}{B}"],
    );
    // With Nykthos's own mana too: its {2} isn't paid with the Goblin that gives it devotion to
    // red, or the Goblin is sacrificed after it.
    check(
        &[
            "Squandered Resources",
            "Illuminor Szeras",
            "Nykthos, Shrine to Nyx",
            "Raging Goblin",
            "Ornithopter",
            "Island",
        ],
        &["{G}{R}", "{U}{U}{R}"],
        &["{G}{R}{R}", "{R}{R}{R}"],
    );
    check(
        &[
            "Illuminor Szeras",
            "Squandered Resources",
            "Nykthos, Shrine to Nyx",
            "Raging Goblin",
            "Island",
            "Dryad Arbor",
        ],
        &["{2}{R}{R}", "{3}{R}{R}"],
        &["{2}{R}{R}{R}"],
    );
    // And with several mana abilities that cost mana.
    check(
        &[
            "Izzet Signet",
            "Golgari Signet",
            "Nykthos, Shrine to Nyx",
            "Squandered Resources",
            "Hill Giant",
            "Reflecting Pool",
            "Island",
            "Island",
        ],
        &["{U}{R}{B}{G}{B}{B}{B}", "{U}{R}{B}{G}{B}{B}{B}{B}"],
        &["{U}{R}{B}{G}{B}{B}{B}{B}{B}"],
    );
    check(
        &[
            "Dimir Signet",
            "Boros Signet",
            "Reflecting Pool",
            "Plains",
            "Gaea's Cradle",
            "Squandered Resources",
            "Island",
            "Island",
            "Blood Pet",
        ],
        &["{3}{U}{U}{U}{G}{B}{G}{B}"],
        &["{B}{B}{B}"],
    );
}

#[test]
fn a_land_is_a_swamp_until_what_makes_it_one_is_sacrificed() {
    cr!("605.3a", "601.2g", "118.3");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // "{T}, Sacrifice a Swamp: Add {B}{B}{B}{B}.": the Island, a Swamp because of Urborg, before
    // Urborg is sacrificed to Squandered Resources.
    check(
        &[
            "Squandered Resources",
            "Lake of the Dead",
            "Urborg, Tomb of Yawgmoth",
            "Island",
        ],
        &["{U}{B}{B}{B}{B}{B}{B}{B}", "{U}{U}{B}{B}{B}{B}{B}{B}"],
        &["{U}{B}{B}{B}{B}{B}{B}{B}{B}", "{U}{U}{U}"],
    );
    // However many mana abilities it takes.
    let mut permanents = vec!["Swamp"; 21];
    permanents.push("Squandered Resources");
    check(&permanents, &["{42}"], &["{43}"]);
}

/// [`check`], with another part of the cost, paid once the mana abilities are activated (CR
/// 601.2g-h): `n` creatures of P0's sacrificed, or with `tap`, untapped ones tapped.
fn check_with(permanents: &[&str], n: usize, tap: bool, yes: &[&str], no: &[&str]) {
    let mut t = TestGame::new(2);
    for p in permanents {
        supported(p);
        t.battlefield(P0, p);
    }
    let filter = Filter::and(vec![
        Filter::creature(),
        Filter::ControlledBy(PlayerRel::You),
    ]);
    let count = Value::c(n as i32);
    let part = if tap {
        CostPart::TapUntapped { filter, count }
    } else {
        CostPart::Sacrifice { filter, count }
    };
    let ctx = Ctx::new(None, P0);
    let spend = SpendContext {
        cost_needs: cost_needs::cost_needs(&t.g, P0, &[part], None, &ctx),
        ..Default::default()
    };
    for (cost, payable) in [(yes, true), (no, false)]
        .iter()
        .flat_map(|(costs, payable)| costs.iter().map(|c| (*c, *payable)))
    {
        let mana = ManaCost::parse(cost).unwrap();
        let planned = plan_payment(&t.g, P0, &mana, &spend, None).is_some();
        let mut after = t.g.clone();
        let paid = pay_mana(&mut after, P0, &mana, &spend, None).is_some();
        let left = |o: &&ObjectId| after.is_live(**o) && !(tap && after.obj(**o).tapped);
        let left = spend.cost_needs[0].pool.iter().filter(left).count();
        let of = format!("{permanents:?}: {cost} and {n} creatures (tapped: {tap})");
        assert_eq!(planned, payable, "planned: {of}");
        assert_eq!(paid && left >= n, payable, "paid: {of}");
    }
}

#[test]
fn mana_for_several_mana_abilities_leaves_what_the_rest_of_the_cost_takes() {
    cr!("601.2g", "601.2h", "605.3a", "118.3");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Llanowar Elves are tapped for the Boros Signet's {1}, whose {W} pays the Dimir Signet's, and
    // Skirk Prospector for the cost: it isn't sacrificed to itself for {R}.
    let signets = [
        "Boros Signet",
        "Dimir Signet",
        "Skirk Prospector",
        "Llanowar Elves",
        "Underground Sea",
    ];
    check_with(
        &signets,
        1,
        true,
        &["{U}{U}{R}{B}", "{U}{B}{R}{R}"],
        &["{U}{U}{U}"],
    );
    // Thermopod is sacrificed for {R}, or for the cost, not both.
    let mine = [
        "Izzet Signet",
        "Transmogrant Altar",
        "Prophetic Prism",
        "Thermopod",
        "Elvish Visionary",
    ];
    check_with(
        &mine,
        1,
        false,
        &["{R}{R}", "{R}{U}"],
        &["{R}{R}{R}", "{R}{C}"],
    );
    // The Elves, the only creature, can't make {G} before they're tapped for the cost.
    let mine = [
        "Prophetic Prism",
        "Dimir Signet",
        "School of the Unseen",
        "Ashnod's Altar",
        "Wastes",
        "Swamp",
        "Llanowar Elves",
    ];
    check_with(
        &mine,
        1,
        true,
        &["{3}{G}", "{C}{G}"],
        &["{4}{G}", "{G}{G}{G}"],
    );
    // Without that cost, they make {G}, and are then sacrificed to Ashnod's Altar.
    check(&mine, &["{C}{G}{B}{W}{R}"], &["{C}{G}{B}{W}{R}{U}"]);
    // Skyshroud Elf is tapped for {G}, then sacrificed to Phyrexian Altar for {U}, and Skirk
    // Prospector is left.
    let mine = [
        "Golgari Signet",
        "Skyshroud Elf",
        "Boros Signet",
        "Skirk Prospector",
        "Phyrexian Altar",
        "Forest",
    ];
    check_with(
        &mine,
        1,
        true,
        &["{W}{G}{U}{B}{W}"],
        &["{W}{G}{U}{B}{W}{W}"],
    );
}

#[test]
fn many_mana_abilities_that_cost_mana_pay_for_one_cost() {
    cr!("605.3a", "601.2g", "106.4");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Each Signet makes one mana more than it costs: eight of the ten pay for {10} with two lands.
    let signets = [
        "Azorius Signet",
        "Boros Signet",
        "Dimir Signet",
        "Golgari Signet",
        "Gruul Signet",
        "Izzet Signet",
        "Orzhov Signet",
        "Rakdos Signet",
        "Selesnya Signet",
        "Simic Signet",
        "Swamp",
        "Forest",
    ];
    check(
        &signets,
        &["{8}", "{10}", "{W}{U}{B}{R}{G}{3}", "{W}{W}{W}{W}{3}"],
        &["{W}{W}{W}{W}{W}{3}", "{C}{W}{U}"],
    );
    // Which of several alike makes no difference.
    let alike = [
        &["Boros Signet"; 3][..],
        &["Simic Signet"; 3],
        &["Dimir Signet"; 2],
        &["Orzhov Signet"; 2],
        &["Llanowar Elves", "Snow-Covered Mountain"],
        &["Ashnod's Altar", "Springleaf Drum"],
    ];
    check(&alike.concat(), &["{B}{G}{B}{R}{G}{R}"], &["{C}{C}{C}"]);
}

#[test]
fn an_order_without_enough_objects_doesnt_end_the_search_for_others() {
    cr!("601.2g", "605.3a", "118.3");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Jaspera Sentinel is tapped for Springleaf Drum's {B}, for Transmogrant Altar, whose {C}{C}
    // {C} takes one of the three creatures; another is tapped for the cost.
    let mine = [
        "Prophetic Prism",
        "Transmogrant Altar",
        "School of the Unseen",
        "Jaspera Sentinel",
        "Springleaf Drum",
        "Skyshroud Elf",
        "Llanowar Elves",
    ];
    check_with(
        &mine,
        1,
        true,
        &["{2}{G}{W}", "{2}{U}{R}", "{3}{U}{R}"],
        &["{4}{U}{R}"],
    );
    // Both creatures are sacrificed for the cost, so Krark-Clan Ironworks takes the tapped Izzet
    // Signet or itself: {G} for the Signet, {U} for Mystic Gate, {C}{C} for the School.
    let mine = [
        "Izzet Signet",
        "Mystic Gate",
        "School of the Unseen",
        "Krark-Clan Ironworks",
        "Thermopod",
        "Llanowar Elves",
    ];
    check_with(&mine, 2, false, &["{W}{R}{W}{W}"], &["{R}{R}{R}"]);
    // School of the Unseen's {C}, then one Signet pays for the other.
    let mine = [
        "School of the Unseen",
        "Izzet Signet",
        "Boros Signet",
        "Ashnod's Altar",
        "Skyshroud Elf",
    ];
    check_with(&mine, 1, true, &["{2}{R}", "{W}{R}{U}"], &["{3}{R}"]);
    // Both Crystal Quarries, "{5}, {T}: Add {W}{U}{B}{R}{G}.", make a {B}, the first paying for
    // most of the second, with what Krark-Clan Ironworks makes; one creature is left untapped.
    let mine = [
        "Crystal Quarry",
        "Crystal Quarry",
        "Transmogrant Altar",
        "Selesnya Signet",
        "Skirk Prospector",
        "Krark-Clan Ironworks",
        "Skirk Prospector",
        "Taiga",
        "Llanowar Elves",
    ];
    check_with(&mine, 1, true, &["{B}{B}{R}"], &["{B}{B}{B}{B}"]);
    // Both Wastes are tapped, and then sacrificed to Squandered Resources, for the {2} of the
    // Schools, which are then sacrificed to it, too.
    let mine = [
        "School of the Unseen",
        "School of the Unseen",
        "Jaspera Sentinel",
        "Squandered Resources",
        "Springleaf Drum",
        "Wastes",
        "Raging Goblin",
        "Wastes",
        "Llanowar Elves",
    ];
    check(
        &mine,
        &["{U}{G}{B}{G}{R}{G}"],
        &["{U}{G}{B}{G}{R}{G}{G}{G}"],
    );
}

#[test]
fn what_pays_for_the_first_mana_ability_leaves_the_others_what_they_take() {
    cr!("601.2g", "605.3a", "118.3");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // {G} or {C} for the Golgari Signet and the School; Blood Pet, sacrificed for its own {B}, isn't
    // the creature Ashnod's Altar takes.
    let mine = [
        "School of the Unseen",
        "Golgari Signet",
        "Ashnod's Altar",
        "Blood Pet",
        "Memnite",
        "Llanowar Elves",
        "Isamaru, Hound of Konda",
    ];
    check(&mine, &["{R}{B}{B}{C}"], &["{R}{R}"]);
    // The Elves are tapped for {G}, and then sacrificed to Phyrexian Altar, for the {2} of Nykthos,
    // whose {W}{W}{W} pays for the Signet, too, or whose {2} the Signet pays part of.
    let mine = [
        "Phyrexian Altar",
        "Llanowar Elves",
        "Nykthos, Shrine to Nyx",
        "Glorious Anthem",
        "Honor of the Pure",
        "Golgari Signet",
    ];
    check(
        &mine,
        &["{W}{W}{B}{G}", "{W}{W}{W}{B}"],
        &["{W}{W}{W}{B}{G}"],
    );
}

#[test]
fn a_mana_ability_that_costs_mana_is_paid_with_the_mana_planned_for_it() {
    cr!("601.2g", "605.3a", "106.4");
    // Izzet Boilerworks ("{T}: Add {U}{R}."): one of its mana pays for the Golgari Signet, whose
    // {B} or {G} pays for the Boros Signet (or the other way round), and the other for the spell.
    check(
        &["Izzet Boilerworks", "Golgari Signet", "Boros Signet"],
        &["{U}{B}{R}{W}", "{R}{R}{B}{W}", "{U}{B}{G}{W}"],
        &["{U}{U}{B}{W}", "{U}{B}{B}{W}"],
    );
}

#[test]
fn nothing_is_taken_for_several_mana_abilities_unless_it_has_to_be() {
    cr!("601.2g", "605.3a");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // Two Signets pay with the lands' mana, for which Transmogrant Altar ("{B}, {T}, Sacrifice a
    // creature: Add {C}{C}{C}.") would take Memnite.
    let altar = [
        "Transmogrant Altar",
        "Izzet Signet",
        "Golgari Signet",
        "Swamp",
        "Forest",
        "Memnite",
    ];
    // The Selesnya Signet's {W} pays for the Izzet Signet, whose {R} Skirk Prospector could make.
    let prospector = [
        "Izzet Signet",
        "Skirk Prospector",
        "Selesnya Signet",
        "Mystic Gate",
        "Llanowar Elves",
        "Swamp",
    ];
    // Ashnod's Altar makes the {1} and the {C}, but pays for neither the Elf nor the Signet.
    let ashnod = [
        "Skyshroud Elf",
        "Memnite",
        "Snow-Covered Mountain",
        "Swamp",
        "Dimir Signet",
        "Boros Signet",
        "Raging Goblin",
        "Ashnod's Altar",
    ];
    for (mine, cost, taken) in [
        (&altar[..], "{2}{U}{R}", 0),
        (&altar, "{3}{U}{R}", 1),
        (&prospector, "{R}{G}{C}{G}{U}", 0),
        (&ashnod, "{1}{G}{C}{W}{W}", 1),
    ] {
        let mut t = TestGame::new(2);
        for c in mine {
            t.battlefield(P0, c);
        }
        let mana = ManaCost::parse(cost).unwrap();
        let spend = SpendContext::default();
        assert!(
            pay_mana(&mut t.g, P0, &mana, &spend, None).is_some(),
            "{cost}"
        );
        let left = t.g.permanents().filter(|o| o.controller == P0).count();
        assert_eq!(mine.len() - left, taken, "{mine:?}: {cost}");
    }
}

#[test]
fn a_mana_ability_that_costs_mana_and_an_object_takes_only_one() {
    cr!("605.3a", "601.2g", "118.3");
    interp!("repeatable-mana-abilities-planned-per-activation");
    // "{B}, {T}, Sacrifice a creature: Add {C}{C}{C}."
    check(
        &["Transmogrant Altar", "Swamp", "Memnite"],
        &["{C}{C}{C}", "{3}"],
        &["{C}{C}{C}{B}", "{4}"],
    );
    // "{B}, {T}, Discard a card: Add {B}{B}{B}." (Not the one being cast.)
    let mine = ["Bog Witch", "Swamp"];
    for (others, castable) in [(&[][..], false), (&["Grizzly Bears"], true)] {
        let (mut t, geralf) = with_spell(&mine, &[], others, "Geralf's Messenger");
        assert_eq!(
            can_cast(&mut t, P0, geralf, CastMethod::Normal),
            castable,
            "{others:?}"
        );
        if castable {
            t.cast(P0, geralf).go();
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }
    }
}

#[test]
fn a_mana_ability_that_costs_mana_is_activated_more_than_once() {
    cr!("605.3a", "601.2g", "106.4");
    // "{T}: Add {G}." "{1}: Add {R} or {W}." and "{T}: Add {C}{C}."
    check(
        &["Skyshroud Elf", "Sol Ring"],
        &["{1}{R}{R}", "{R}{W}{R}", "{G}{R}{W}"],
        &["{R}{R}{R}{1}", "{U}"],
    );
    // "{T}: Add three mana of any one color.": one {U} for a Signet, whose {G} pays for the
    // other, or one for each.
    check(
        &["Selesnya Signet", "Golgari Signet", "Gilded Lotus"],
        &["{R/G}{B/W}{W}{U}{G}", "{U}{U}{B}{G}{W}"],
        &["{U}{U}{U}{G}", "{U}{R}"],
    );
}

#[test]
fn the_permanent_that_gives_the_mana_ability_is_sacrificed_after_one_that_pays_for_a_signet() {
    cr!("605.3b", "604.2", "611.3a");
    // "All Slivers have 'Sacrifice this permanent: Add {B}{B}.'": the Metallic Sliver first,
    // for the Signet's {1}, then the Basal Sliver.
    for slivers in [
        ["Basal Sliver", "Metallic Sliver"],
        ["Metallic Sliver", "Basal Sliver"],
    ] {
        check(
            &[&slivers[..], &["Izzet Signet"]].concat(),
            &["{U}{R}{B}{B}{B}", "{B}{B}{B}{B}"],
            &["{U}{R}{B}{B}{B}{B}"],
        );
    }
    // "All Slivers have '{T}: Add one mana of any color.'": both are tapped for mana first.
    check(
        &["Basal Sliver", "Gemhide Sliver"],
        &["{G}{R}{B}{B}{B}{B}"],
        &["{G}{R}{W}{B}{B}{B}"],
    );
}

#[test]
fn a_creature_tapped_for_mana_may_then_be_sacrificed() {
    cr!("118.3", "601.2g", "601.2h", "605.3a");
    ruling!(
        "Village Rites",
        "You must sacrifice exactly one creature to cast this spell"
    );
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // "{T}, Tap an untapped creature you control: Add one mana of any color.", and "As an
    // additional cost to cast this spell, sacrifice a creature."
    let rites = ["Springleaf Drum", "Grizzly Bears"];
    let reap = ["Swamp", "Springleaf Drum", "Grizzly Bears"];
    for (mine, spell) in [(&rites[..], "Village Rites"), (&reap[..], "Altar's Reap")] {
        assert!(listed(mine, &[], &[], spell), "{spell}");
        assert!(!listed(&mine[..mine.len() - 1], &[], &[], spell), "{spell}");
        let (mut t, card) = with_spell(mine, &[], &[], spell);
        t.cast(P0, card).go();
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Grizzly Bears"), "{spell}");
        assert_eq!(t.hand_size(P0), 2, "{spell}");
    }
    // One creature is sacrificed for {W}, and the other tapped for {W} and then exiled.
    let mine = ["Springleaf Drum", "Phyrexian Altar"];
    let mine = times(4, "Plains", &[&mine[..], &["Grizzly Bears"; 2]].concat());
    assert!(listed(&mine, &[], &[], "Fear of Abduction"));
    assert!(!listed(&mine[1..], &[], &[], "Fear of Abduction"));
    let (mut t, fear) = with_spell(&mine, &[], &[], "Fear of Abduction");
    t.cast(P0, fear).go();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert!(t.in_exile("Grizzly Bears"));
    // Sacrificed for mana: to another mana ability, or to its own.
    let altar = "Ashnod's Altar";
    check(
        &["Springleaf Drum", altar, "Grizzly Bears"],
        &["{C}{C}{U}"],
        &["{4}", "{C}{C}{C}"],
    );
    check(
        &["Springleaf Drum", "Springleaf Drum", altar, "Grizzly Bears"],
        &["{C}{C}{U}"],
        &["{4}"],
    );
    check(&["Jaspera Sentinel", "Blood Pet"], &["{U}{B}"], &["{U}{U}"]);
    check(
        &["Survivors' Encampment", "Thermopod"],
        &["{U}{R}"],
        &["{U}{R}{1}"],
    );
}

#[test]
fn a_creature_sacrificed_for_mana_isnt_there_to_be_tapped() {
    cr!("601.2g", "601.2h", "702.78a", "118.3");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // Two Mountains, Springleaf Drum and "Sacrifice a Goblin: Add {R}." pay for Burn Trail.
    // Its conspire cost taps the two Giants, so the Drum must tap the Goblin before it's
    // sacrificed.
    let mine = ["Skirk Prospector", "Hill Giant", "Hill Giant"];
    let mine = [&mine[..], &["Springleaf Drum", "Mountain", "Mountain"]].concat();
    for giants in [2, 1] {
        let (mut t, trail) = with_spell(&mine[..], &[], &[], "Burn Trail");
        if giants == 1 {
            let giant = t.named_on_battlefield("Hill Giant")[0];
            t.g.obj_mut(giant).tapped = true;
            t.g.recompute();
        }
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, trail).target(Entity::Player(P1)).go();
        let conspire = offers(&t).iter().any(|(name, _)| name.contains("conspire"));
        assert_eq!(conspire, giants == 2);
        assert!(t.in_graveyard(P0, "Skirk Prospector"));
        t.settle();
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - 3 * giants, "{}", t.dump_log());
    }
    // New Blood ({2}{B}{B}): "As an additional cost to cast this spell, tap an untapped Vampire
    // you control." Ashnod's Altar sacrifices another creature.
    for (mine, can) in [
        (&["Vampire Interloper"][..], false),
        (&["Vampire Interloper", "Memnite"], true),
    ] {
        let mine = [&["Swamp", "Swamp", "Ashnod's Altar"][..], mine].concat();
        let (mut t, blood) = with_spell(&mine, &["Rhox"], &[], "New Blood");
        let castable = can_cast(&mut t, P0, blood, CastMethod::Normal);
        assert_eq!(castable, can, "{mine:?}");
        assert_eq!(t.cast(P0, blood).try_go().is_ok(), can, "{mine:?}");
        let vampire = t.named_on_battlefield("Vampire Interloper")[0];
        assert_eq!(t.obj(vampire).tapped, can, "{mine:?}");
    }
}

#[test]
fn an_untapped_creature_to_be_sacrificed_isnt_tapped_for_mana() {
    cr!("601.2g", "602.2b", "118.3");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // "Sacrifice an untapped creature: Enchanted creature gets +2/+0 until end of turn.", for
    // {2} more with Suppression Field: a Mountain, and a creature tapped for mana by its own
    // ability or by Springleaf Drum's.
    for (mine, can) in [
        (&["Llanowar Elves"][..], false),
        (&["Llanowar Elves", "Memnite"], true),
        (&["Springleaf Drum", "Memnite"], false),
        (&["Springleaf Drum", "Memnite", "Memnite"], true),
    ] {
        let mut t = main_phase();
        let giant = t.battlefield(P1, "Hill Giant");
        let betrothed = t.battlefield(P0, "Betrothed of Fire");
        t.attach(betrothed, obj(giant));
        for name in ["Suppression Field", "Mountain"].iter().chain(mine) {
            t.battlefield(P0, name);
        }
        t.settle();
        t.g.turn.priority = Some(P0);
        let listed =
            t.g.legal_actions(P0)
                .iter()
                .any(|a| matches!(a, Action::Activate { source, .. } if *source == betrothed));
        assert_eq!(listed, can, "{mine:?}");
        assert_eq!(t.activate(P0, betrothed, 0, &[]).is_ok(), can, "{mine:?}");
    }
}

// --- 10. What could be paid for -----------------------------------------------------------------

/// P0's main phase, with `mine` on the battlefield (`theirs`: P1's), `hand` in P0's hand and
/// the card `spell` there too.
fn with_spell(mine: &[&str], theirs: &[&str], hand: &[&str], spell: &str) -> (TestGame, ObjectId) {
    supported(spell);
    let mut t = main_phase();
    for name in mine {
        t.battlefield(P0, name);
    }
    for name in theirs {
        t.battlefield(P1, name);
    }
    for name in hand {
        t.hand(P0, name);
    }
    let spell = t.hand(P0, spell);
    t.settle();
    (t, spell)
}

/// Whether P0 could cast the card `spell` of [`with_spell`].
fn listed(mine: &[&str], theirs: &[&str], hand: &[&str], spell: &str) -> bool {
    let (mut t, spell) = with_spell(mine, theirs, hand, spell);
    can_cast(&mut t, P0, spell, CastMethod::Normal)
}

/// The optional costs P0 was offered, each with the most times it could be paid.
fn offers(t: &TestGame) -> Vec<(String, Option<u32>)> {
    let offer = |(_, d): &(PlayerId, Decision)| match d {
        Decision::OptionalCost { name, max, .. } => Some((name.clone(), *max)),
        _ => None,
    };
    t.asked().iter().filter_map(offer).collect()
}

/// `n` times the card `name`, and `more`.
fn times<'a>(n: usize, name: &'a str, more: &[&'a str]) -> Vec<&'a str> {
    let mut all = vec![name; n];
    all.extend(more);
    all
}

#[test]
fn a_spell_must_be_payable_with_one_of_its_modes_whatever_is_spliced_onto_it() {
    cr!("700.2h", "702.172a", "601.2b", "601.2h", "702.47a");
    ruling!(
        "Jailbreak Scheme",
        "You must choose at least one of the listed modes and pay its associated additional cost in order to cast a spell with spree."
    );
    interp!("castability-is-optimistic");
    // {U}, "+ {3} — ...", "+ {2} — ...". Everdream: "Splice onto instant or sorcery {2}{U}".
    for hand in [&[][..], &["Everdream"], &["Everdream", "Splicer's Skill"]] {
        for (islands, castable) in [(1, false), (2, false), (3, true)] {
            let mine = times(islands, "Island", &["Memnite"]);
            assert_eq!(
                listed(&mine, &[], hand, "Jailbreak Scheme"),
                castable,
                "{islands} Islands, {hand:?}"
            );
        }
    }
    // Phantom Interference ({U}): "+ {1} — Counter target spell unless its controller pays {2}."
    // can be chosen only while there's a spell to target; "+ {3} — Create a 2/2 ..." always.
    for (islands, spell, castable) in [(2, false, false), (2, true, true), (4, false, true)] {
        let mine = times(islands, "Island", &[]);
        let (mut t, card) = with_spell(&mine, &["Mountain"], &[], "Phantom Interference");
        if spell {
            let bolt = t.hand(P1, "Lightning Bolt");
            t.cast(P1, bolt).target(P0).go();
        }
        let can = can_cast(&mut t, P0, card, CastMethod::Normal);
        assert_eq!(can, castable, "{islands} Islands, a spell: {spell}");
    }
}

#[test]
fn an_additional_cost_is_offered_only_if_a_mode_could_be_paid_for_too() {
    cr!("700.2h", "702.172a", "601.2b", "601.2f", "601.2h", "702.47a", "702.56a");
    interp!("unaffordable-choices-arent-offered");
    // Trash the Town {G}, "+ {2} — ...", "+ {1} — ...", "+ {1} — ...", and Everdream's splice
    // cost {2}{U}: at least five mana.
    for (forests, offered) in [(2, false), (3, false), (4, true)] {
        let mine = times(forests, "Forest", &["Island", "Memnite"]);
        let (mut t, spell) = with_spell(&mine, &[], &["Everdream"], "Trash the Town");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, spell).go();
        let splice = || ("splice".to_string(), Some(1));
        let all: Vec<_> = offers(&t).into_iter().map(|(n, _)| (n, Some(1))).collect();
        assert_eq!(all, Vec::from_iter(offered.then(splice)), "{forests}");
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0) - hand, usize::from(offered), "{forests}");
    }
    // Djinn Illuminatus: "Each instant and sorcery spell you cast has replicate. The replicate
    // cost is equal to its mana cost." Jailbreak Scheme with a mode that costs {2} and the
    // rest of the mana for replicate's {U}.
    for (islands, most) in [(3, None), (4, Some(1)), (5, Some(2))] {
        let mine = times(islands, "Island", &["Djinn Illuminatus"]);
        let (mut t, spell) = with_spell(&mine, &[], &[], "Jailbreak Scheme");
        let all = Answer::Number(most.unwrap_or(0).into());
        t.answer(P0, DecisionKind::OptionalCost, all);
        t.cast(P0, spell).go();
        let asked: Vec<_> = offers(&t).into_iter().map(|(_, max)| max).collect();
        assert_eq!(asked, Vec::from_iter(most.map(Some)), "{islands} Islands");
        assert_eq!(untapped_lands(&t, P0), 0, "{islands} Islands");
    }
}

#[test]
fn x_is_a_mana_value_that_can_be_sacrificed() {
    cr!("107.3a", "601.2b", "601.2h", "118.3", "734.1");
    ruling!(
        "Nahiri's Sacrifice",
        "You choose the value of X, the targets, and how damage will be divided as you cast Nahiri's Sacrifice."
    );
    interp!("unaffordable-choices-arent-offered");
    // "As an additional cost to cast this spell, sacrifice an artifact or creature with mana
    // value X. Nahiri's Sacrifice deals X damage divided as you choose among any number of
    // target creatures." With a Hill Giant and a Grizzly Bears, X is 4 or 2.
    for (x, sacrificed) in [(None, "Hill Giant"), (Some(2), "Grizzly Bears")] {
        let mine = ["Mountain", "Mountain", "Hill Giant", "Grizzly Bears"];
        let (mut t, spell) = with_spell(&mine, &["Rhox"], &[], "Nahiri's Sacrifice");
        let rhox = t.named_on_battlefield("Rhox")[0];
        let cast = t.cast(P0, spell).target(obj(rhox));
        match x {
            None => cast.go(),
            Some(x) => cast.x(x).go(),
        };
        assert_eq!(offered_x_max(&t, P0), Some(4));
        assert!(t.in_graveyard(P0, sacrificed), "{x:?}: {}", t.dump_log());
        t.resolve_all();
        let damage = t.obj(rhox).damage;
        assert_eq!(damage, if x.is_none() { 4 } else { 2 }, "{x:?}");
    }
    // Nothing has mana value 3 (or 9): such a casting is illegal, and reversed.
    for x in [3, 9] {
        let mine = ["Mountain", "Mountain", "Hill Giant", "Grizzly Bears"];
        let (mut t, spell) = with_spell(&mine, &["Rhox"], &[], "Nahiri's Sacrifice");
        let rhox = t.named_on_battlefield("Rhox")[0];
        let cast = t.cast(P0, spell).target(obj(rhox)).x(x).try_go();
        assert!(cast.is_err(), "{x}: {}", t.dump_log());
        assert_eq!(untapped_lands(&t, P0), 2, "{x}");
        assert!(t.in_hand(P0, "Nahiri's Sacrifice"), "{x}");
    }
}

#[test]
fn delve_and_convoke_help_to_pay_for_a_splice_cost() {
    cr!("702.47a", "601.2f", "702.66a", "702.66b", "702.51a", "702.51b");
    ruling!(
        "Treasure Cruise",
        "It can also be used to pay for additional costs that include generic mana."
    );
    ruling!(
        "Chord of Calling",
        "When calculating a spell's total cost, include any alternative costs, additional costs, or anything else that increases or reduces the cost to cast the spell."
    );
    // Everdream: "Draw a card. Splice onto instant or sorcery {2}{U}". Treasure Cruise {7}{U}
    // with it: {9}{U}{U}.
    for (islands, cards, offered) in [(3, 8, true), (2, 9, true), (2, 8, false), (2, 7, false)] {
        let mine = times(islands, "Island", &[]);
        let (mut t, cruise) = with_spell(&mine, &[], &["Everdream"], "Treasure Cruise");
        for _ in 0..cards {
            t.graveyard(P0, "Memnite");
        }
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        assert_eq!(t.cast(P0, cruise).try_go().is_ok(), islands + cards >= 8);
        assert_eq!(offers(&t).len(), usize::from(offered), "{islands} {cards}");
        let hand = t.hand_size(P0);
        t.resolve_all();
        let drawn = 3 + usize::from(offered);
        assert_eq!(t.hand_size(P0) - hand, drawn, "{islands} {cards}");
    }
    // Sprout Swarm {1}{G}, "Buyback {3}": a Forest, an Island and three Grizzly Bears pay for
    // the buyback or the splice, {4}{G} or {3}{G}{U}.
    for (bears, offered) in [(2, false), (3, true)] {
        let mine = times(bears, "Grizzly Bears", &["Forest", "Island"]);
        let (mut t, swarm) = with_spell(&mine, &[], &["Everdream"], "Sprout Swarm");
        for pay in [false, true] {
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(pay));
        }
        t.cast(P0, swarm).go();
        let names: Vec<_> = offers(&t).into_iter().map(|(name, _)| name).collect();
        let expected = if offered {
            &["buyback", "splice"][..]
        } else {
            &[]
        };
        assert_eq!(names, expected, "{bears} Grizzly Bears");
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0) - hand, usize::from(offered), "{bears}");
    }
}

#[test]
fn a_splice_no_target_leaves_payable_isnt_offered() {
    cr!("702.47a", "702.47b", "601.2b", "601.2c", "601.2f", "118.3");
    interp!("unaffordable-choices-arent-offered");
    let asked = |mine: &[&str], theirs: &[&str], hand: &[&str], spell: &str| {
        let (mut t, spell) = with_spell(mine, theirs, hand, spell);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, spell).go();
        let splices = offers(&t).into_iter().filter(|(name, _)| name == "splice");
        splices.count()
    };
    // March of Otherworldly Light ({X}{W}, "Exile target artifact, creature, or enchantment
    // with mana value X or less.") with a Bonesplitter to exile needs X = 1; Everdream's splice
    // cost is {2}{U}.
    for (plains, splices) in [(3, 0), (4, 1)] {
        let mine = times(plains, "Plains", &["Island"]);
        let theirs = ["Bonesplitter"];
        let n = asked(
            &mine,
            &theirs,
            &["Everdream"],
            "March of Otherworldly Light",
        );
        assert_eq!(n, splices, "{plains} Plains");
    }
    // Lightning Bolt with only creatures of an opponent's Callaphe ("Creatures and enchantments
    // you control have 'Spells your opponents cast that target this permanent cost {1} more to
    // cast.'") to target would cost {1}{R} (and Splicer's Skill {3}{W}), but it may target a
    // player; Barrel Down Sokenzan ({2}{R}) only a creature.
    for (lands, spell, splices) in [
        (4, "Lightning Bolt", 1),
        (6, "Barrel Down Sokenzan", 0),
        (7, "Barrel Down Sokenzan", 1),
    ] {
        let mine = times(lands, "Plains", &["Mountain"]);
        let theirs = ["Callaphe, Beloved of the Sea"];
        let n = asked(&mine, &theirs, &["Splicer's Skill"], spell);
        assert_eq!(n, splices, "{spell} with {lands} Plains");
    }
}

/// Cards with splice onto Arcane that have targets, none of which two Forests could pay for.
const DEAR_SPLICES: [&str; 8] = [
    "Consuming Vortex",
    "Overblaze",
    "Wear Away",
    "Strange Inversion",
    "Soulless Revival",
    "Glacial Ray",
    "Dampen Thought",
    "Into the Fray",
];

#[test]
fn a_card_that_makes_a_spell_payable_is_found_among_many_to_splice() {
    cr!("702.47a", "702.47b", "601.2b", "601.2c", "601.2f", "118.3");
    interp!("castability-is-optimistic");
    // Kodama's Reach ({2}{G}) with Kodama's Might ({G}) spliced onto it targets a creature, for
    // which Killian takes off {2}: two Forests pay for that, and for nothing else.
    let mine = ["Forest", "Forest", "Killian, Ink Duelist"];
    let theirs = ["Grizzly Bears", "Bonesplitter"];
    for others in 0..=DEAR_SPLICES.len() {
        let mut hand = DEAR_SPLICES[..others].to_vec();
        assert!(!listed(&mine, &theirs, &hand, "Kodama's Reach"), "{others}");
        hand.push("Kodama's Might");
        assert!(listed(&mine, &theirs, &hand, "Kodama's Reach"), "{others}");
    }
    let mut hand = DEAR_SPLICES.to_vec();
    hand.push("Kodama's Might");
    let (mut t, reach) = with_spell(&mine, &theirs, &hand, "Kodama's Reach");
    t.graveyard(P0, "Hill Giant");
    let hand_size = t.hand_size(P0);
    t.cast(P0, reach).go();
    assert_eq!(offers(&t), [("splice".to_string(), None)]);
    assert_eq!((t.hand_size(P0), t.g.stack.len()), (hand_size - 1, 1));
    assert_eq!(untapped_lands(&t, P0), 0);
}

/// Each card in a hand that could be spliced onto a spell, or not, is another spell with other
/// targets: they aren't all tried, neither to list it nor as it's cast.
#[test]
fn a_spell_with_many_cards_to_splice_and_many_targets_is_judged_fast() {
    cr!("702.47a", "702.47b", "601.2b", "601.2c", "601.2f", "118.3");
    interp!("castability-is-optimistic");
    interp!("unaffordable-choices-arent-offered");
    // Sickening Shoal ({X}{B}{B}) has targets of its own, and Hinata makes it and what's
    // spliced onto it cheaper for each.
    let mine = ["Mountain", "Island", "Swamp", "Hinata, Dawn-Crowned"];
    let theirs = [
        "Grizzly Bears",
        "Hill Giant",
        "Bonesplitter",
        "Glorious Anthem",
    ]
    .repeat(5);
    let more = ["Kodama's Might", "Lifted by Clouds", "Blessed Breath"];
    let hand = [&DEAR_SPLICES[..], &more].concat();
    let (mut t, shoal) = with_spell(&mine, &theirs, &hand, "Sickening Shoal");
    let start = Instant::now();
    assert!(!can_cast(&mut t, P0, shoal, CastMethod::Normal));
    let took = start.elapsed();
    assert!(took < Duration::from_secs(1), "to list it: {took:?}");
    t.battlefield(P0, "Swamp");
    t.settle();
    let start = Instant::now();
    t.cast(P0, shoal).go();
    let took = start.elapsed();
    assert!(took < Duration::from_secs(5), "to cast it: {took:?}");
    assert_eq!(t.g.stack.len(), 1);
}

#[test]
fn a_cost_is_offered_if_what_is_chosen_after_it_makes_the_spell_payable() {
    cr!("601.2b", "601.2c", "601.2f", "702.56a", "702.47a", "702.174a");
    interp!("unaffordable-choices-arent-offered");
    // Djinn Illuminatus gives each spell replicate, for its mana cost. Kodama's Reach ({2}{G})
    // has a creature to target only with Kodama's Might ({G}) spliced onto it, for which Killian
    // takes off {2}: five Forests pay for replicating it once.
    let most = |t: &TestGame| {
        let offered = offers(t).into_iter();
        let mut replicate = offered.filter(|(name, _)| name.starts_with("replicate"));
        replicate.next().and_then(|(_, most)| most)
    };
    // (Hinata and Battlefield Thaumaturge take off {1} each.)
    let killian = &["Djinn Illuminatus", "Killian, Ink Duelist"][..];
    let two = &[
        "Djinn Illuminatus",
        "Hinata, Dawn-Crowned",
        "Battlefield Thaumaturge",
    ];
    for (forests, helpers, hand, times_paid) in [
        (5, killian, &["Kodama's Might"][..], Some(1)),
        (5, killian, &["Everdream"], None),
        (4, killian, &["Kodama's Might"], None),
        (5, two, &["Kodama's Might"], Some(1)),
        (5, two, &["Everdream"], None),
        (4, two, &["Kodama's Might"], None),
    ] {
        let mine = times(forests, "Forest", helpers);
        let (mut t, reach) = with_spell(&mine, &[], hand, "Kodama's Reach");
        let number = Answer::Number(times_paid.unwrap_or(0).into());
        t.answer(P0, DecisionKind::OptionalCost, number);
        t.cast(P0, reach).go();
        let what = format!("{forests} Forests, {helpers:?}, {hand:?}");
        assert_eq!(most(&t), times_paid, "{what}");
        assert!(!t.g.stack.is_empty(), "{what}: {}", t.dump_log());
    }
    // Into the Flood Maw ({U}) may target an artifact only if its gift is promised. (Hinata: "Spells
    // you cast cost {1} less to cast for each target.")
    let mine = times(4, "Island", &["Djinn Illuminatus", "Hinata, Dawn-Crowned"]);
    let (mut t, maw) = with_spell(&mine, &["Sol Ring"], &[], "Into the Flood Maw");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(3));
    t.cast(P0, maw).go();
    assert_eq!(most(&t), Some(3));
    t.resolve_all();
    assert_eq!(t.hand_size(P1), 1, "{}", t.dump_log());
}

#[test]
fn x_is_what_the_targets_of_a_spliced_card_leave_payable() {
    cr!("107.3a", "601.2b", "601.2f", "702.47a", "702.47b", "702.47c");
    interp!("unaffordable-choices-arent-offered");
    // Nourishing Shoal ({X}{G}{G}, "You gain X life.") with Kodama's Might ({G}) spliced onto it
    // targets a creature: Killian takes off {2} for it, Hinata ("for each target") and
    // Battlefield Thaumaturge ("for each creature it targets") {1}.
    for (creature, spliced, most) in [
        ("Killian, Ink Duelist", true, 4),
        ("Killian, Ink Duelist", false, 3),
        ("Hinata, Dawn-Crowned", true, 3),
        ("Hinata, Dawn-Crowned", false, 3),
        ("Battlefield Thaumaturge", true, 3),
        ("Grizzly Bears", true, 2),
    ] {
        let mine = times(5, "Forest", &[creature]);
        let (mut t, shoal) = with_spell(&mine, &[], &["Kodama's Might"], "Nourishing Shoal");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(spliced));
        t.cast(P0, shoal).x(most).go();
        let what = format!("{creature}, spliced: {spliced}");
        assert_eq!(offered_x_max(&t, P0), Some(most), "{what}");
        let life = t.life(P0);
        t.resolve_all();
        assert_eq!(t.life(P0), life + most as i32, "{what}");
        let tapped = t.g.permanents().filter(|o| o.tapped).count();
        assert_eq!(tapped, 5, "{what}");
    }
}

#[test]
fn a_card_isnt_spliced_onto_itself_to_make_it_cheaper() {
    cr!("702.47a", "601.2f", "601.3");
    ruling!(
        "Torrent of Stone",
        "A card with a splice ability can’t be spliced onto itself because the spell is on the stack (and not in your hand) when you reveal the cards you want to splice onto it."
    );
    // Torrent of Stone ({3}{R}, "Splice onto Arcane—Sacrifice two Mountains."). With Hinata it
    // costs {2}{R} with one target, and {1}{R} with two.
    let mine = ["Hinata, Dawn-Crowned", "Mountain", "Mountain"];
    let theirs = ["Hill Giant", "Grizzly Bears"];
    let torrent = "Torrent of Stone";
    assert!(!listed(&mine, &theirs, &[], torrent));
    let (mut t, spell) = with_spell(&mine, &theirs, &[torrent], torrent);
    assert!(can_cast(&mut t, P0, spell, CastMethod::Normal));
    let giant = t.named_on_battlefield("Hill Giant")[0];
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    t.cast(P0, spell).target(giant).target(bears).go();
    assert!(t.named_on_battlefield("Mountain").is_empty());
    t.resolve_all();
    assert!(!t.on_battlefield(giant) && !t.on_battlefield(bears));
}

#[test]
fn only_a_spell_cast_for_its_awaken_cost_has_the_land_as_a_target() {
    cr!("702.113a", "702.113b", "601.2c", "601.2f", "601.3");
    interp!("castability-is-optimistic");
    // Mire's Malice ({3}{B}, "Target opponent discards two cards. Awaken 3—{5}{B}"). Hinata:
    // "Spells you cast cost {1} less to cast for each target." Killian: "Spells you cast that
    // target a creature cost {2} less to cast." (Dryad Arbor is a creature that makes {G}.)
    let hinata = ["Hinata, Dawn-Crowned"];
    let killian = ["Killian, Ink Duelist", "Dryad Arbor"];
    for (mine, swamps, normal, awakened) in [
        (&hinata[..], 2, false, false),
        (&hinata, 3, true, false),
        (&hinata, 4, true, true),
        (&killian, 2, false, false),
        (&killian, 3, true, true),
    ] {
        let land = *mine.get(1).unwrap_or(&"Swamp");
        let mine = times(swamps, "Swamp", mine);
        let awaken = CastMethod::Keyword(keywords::KeywordKind::Awaken);
        for (method, can, lands) in [(CastMethod::Normal, normal, 0), (awaken, awakened, 1)] {
            let case = format!("{mine:?}, {method:?}");
            let (mut t, malice) = with_spell(&mine, &[], &[], "Mire's Malice");
            t.hand(P1, "Memnite");
            let land = t.named_on_battlefield(land)[0];
            assert_eq!(can_cast(&mut t, P0, malice, method.clone()), can, "{case}");
            let mut cast = t.cast(P0, malice).method(method).target(P1);
            for _ in 0..lands {
                cast = cast.target(land);
            }
            assert_eq!(cast.try_go().is_ok(), can, "{case}");
            t.resolve_all();
            assert_eq!(t.hand_size(P1), usize::from(!can), "{case}");
            let counters = if can { 3 * lands } else { 0 };
            assert_eq!(t.counters(land, types::counters::PLUS1), counters, "{case}");
        }
    }
}

#[test]
fn a_spell_costs_less_only_for_targets_it_could_have() {
    cr!("601.2c", "601.2f", "601.3", "700.2c");
    interp!("castability-is-optimistic");
    // Hinata: "Spells you cast cost {1} less to cast for each target." Battlefield Thaumaturge:
    // "Each instant and sorcery spell you cast costs {1} less to cast for each creature it
    // targets."
    let hinata = ["Hinata, Dawn-Crowned"];
    let thaumaturge = ["Battlefield Thaumaturge"];
    // {2}{B}: "Return up to two target creature cards from your graveyard to your hand."
    let salvage = ("Soul Salvage", "Swamp");
    // {3}{G}{G}: "Return up to two target nonland permanent cards from your graveyard to your
    // hand, then return up to two target land cards from your graveyard to the battlefield
    // tapped."
    let weft = ("Pull Through the Weft", "Forest");
    // {3}{B}{G}: "Return up to one target creature card from your graveyard to the battlefield.
    // Return up to one target permanent card from your graveyard to your hand."
    let revival = ("Badlands Revival", "Overgrown Tomb");
    // {3}{R}: "Choose one — • Exile target land creature. • Consuming Sinkhole deals 4 damage to
    // target player or planeswalker."
    let sinkhole = ("Consuming Sinkhole", "Mountain");
    // {2}{W}: "Tap up to two target creatures. Draw a card." (Gladecover Scout has hexproof.)
    let repel = ("Repel the Darkness", "Plains");
    // {2}{B}: "Target player discards two cards."
    let rot = ("Mind Rot", "Swamp");
    // (P1's permanents, the cards in P0's graveyard, the lands needed, and what's targeted then.)
    type Case<'a> = (
        &'a [&'a str],
        (&'a str, &'a str),
        &'a [&'a str],
        usize,
        usize,
        &'a [&'a str],
    );
    let cases: &[Case] = &[
        (&hinata, salvage, &["Memnite"], 0, 3, &[]),
        (&hinata, salvage, &["Memnite"], 1, 2, &["Ornithopter"]),
        (&hinata, salvage, &["Memnite"], 3, 1, &["Ornithopter"; 2]),
        (&hinata, weft, &["Memnite"], 4, 3, &["Ornithopter"; 2]),
        (&hinata, revival, &["Memnite"], 1, 4, &["Ornithopter"]),
        (&hinata, sinkhole, &["Dryad Arbor"], 0, 3, &["Dryad Arbor"]),
        (
            &thaumaturge,
            repel,
            &["Gladecover Scout", "Sol Ring"],
            0,
            2,
            &thaumaturge,
        ),
        (
            &thaumaturge,
            repel,
            &["Memnite"],
            0,
            1,
            &["Memnite", thaumaturge[0]],
        ),
        (&thaumaturge, rot, &["Memnite"], 0, 3, &["P1"]),
    ];
    for &(mine, (spell, land), theirs, cards, lands, targets) in cases {
        for n in [lands - 1, lands] {
            let case = format!("{spell}, {n} lands, {theirs:?}, {cards} cards");
            let (mut t, card) = with_spell(&times(n, land, mine), theirs, &[], spell);
            for _ in 0..cards {
                t.graveyard(P0, "Ornithopter");
            }
            let can = can_cast(&mut t, P0, card, CastMethod::Normal);
            assert_eq!(can, n == lands, "{case}");
            if !can {
                continue;
            }
            let mut graveyard = t.g.player(P0).graveyard.iter();
            let found = |name: &&str| match *name {
                "P1" => Entity::Player(P1),
                "Ornithopter" => obj(*graveyard.next().unwrap()),
                name => obj(t.named_on_battlefield(name)[0]),
            };
            let targets: Vec<Entity> = targets.iter().map(found).collect();
            let cast = t.cast(P0, card).modes(&[0]).targets(&targets).targets(&[]);
            assert!(cast.try_go().is_ok(), "{case}");
        }
    }
}

#[test]
fn a_spell_costs_less_for_every_target_it_could_have() {
    cr!("601.2b", "601.2c", "601.2f", "700.2d", "700.2e", "702.42a");
    interp!("castability-is-optimistic");
    // Hinata: "Spells you cast cost {1} less to cast for each target." Fiery Confluence
    // ({2}{R}{R}): "Choose three. You may choose the same mode more than once. • Fiery Confluence
    // deals 1 damage to each creature. • Fiery Confluence deals 2 damage to each opponent. •
    // Destroy target artifact."
    let (hinata, rings) = ("Hinata, Dawn-Crowned", ["Sol Ring", "Sol Ring"]);
    for (mountains, rings, can) in [
        (1, &rings[..], false),
        (2, &rings, true),
        (2, &rings[1..], false),
    ] {
        let mine = times(mountains, "Mountain", &[hinata]);
        let (mut t, confluence) = with_spell(&mine, rings, &[], "Fiery Confluence");
        let case = format!("{mountains} Mountains, {rings:?}");
        assert_eq!(
            can_cast(&mut t, P0, confluence, CastMethod::Normal),
            can,
            "{case}"
        );
        if can {
            let targets = t.named_on_battlefield("Sol Ring");
            let cast = t.cast(P0, confluence).modes(&[1, 2, 2]);
            cast.target(targets[0]).target(targets[1]).go();
            t.resolve_all();
            assert_eq!(t.life(P1), 18, "{}", t.dump_log());
            assert!(t.named_on_battlefield("Sol Ring").is_empty());
        }
    }
    // Evangelize ({4}{W}): "Gain control of target creature of an opponent's choice they
    // control." Fatal Lore ({2}{B}{B}): "An opponent chooses one — • You draw three cards. • You
    // destroy up to two target creatures that player controls. ..."
    for (spell, land, needed, reducer) in [
        ("Evangelize", "Plains", 4, hinata),
        ("Evangelize", "Plains", 4, "Battlefield Thaumaturge"),
        ("Evangelize", "Plains", 3, "Killian, Ink Duelist"),
        ("Fatal Lore", "Swamp", 2, hinata),
        ("Fatal Lore", "Swamp", 2, "Battlefield Thaumaturge"),
        ("Fatal Lore", "Swamp", 2, "Killian, Ink Duelist"),
    ] {
        for lands in [needed - 1, needed] {
            let case = format!("{spell}, {reducer}, {lands} lands");
            let giants = ["Hill Giant", "Hill Giant"];
            let (mut t, card) = with_spell(&times(lands, land, &[reducer]), &giants, &[], spell);
            let can = can_cast(&mut t, P0, card, CastMethod::Normal);
            assert_eq!(can, lands == needed, "{case}");
            if can {
                let targets = objects(&t.named_on_battlefield("Hill Giant"));
                t.answer(P1, DecisionKind::Modes, Answer::Indices(vec![1]));
                t.answer_targets(P1, &targets[..1]);
                assert!(
                    t.cast(P0, card).targets(&targets).try_go().is_ok(),
                    "{case}"
                );
            }
        }
    }
    // Grab the Reins ({3}{R}): "Choose one — • Until end of turn, you gain control of target
    // creature and it gains haste. • Sacrifice a creature. Grab the Reins deals damage equal to
    // that creature's power to any target. Entwine {2}{R}"
    for mountains in [4, 5] {
        let mine = times(mountains, "Mountain", &[hinata]);
        let (mut t, reins) = with_spell(&mine, &["Hill Giant"], &[], "Grab the Reins");
        let giant = t.named_on_battlefield("Hill Giant")[0];
        let entwined = mountains == 5;
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(entwined));
        t.cast(P0, reins).modes(&[0]).target(giant).target(P1).go();
        assert_eq!(!offers(&t).is_empty(), entwined, "{mountains} Mountains");
        t.resolve_all();
        // (Hinata, sacrificed, is a 4/4.)
        let life = if entwined { 16 } else { 20 };
        assert_eq!(t.life(P1), life, "{mountains} Mountains\n{}", t.dump_log());
    }
}

/// Whether P0 could cast the card `spell` of [`with_spell`] with `method`, checked by casting it.
fn castable(mut t: TestGame, spell: ObjectId, method: &CastMethod) -> bool {
    let listed = can_cast(&mut t, P0, spell, method.clone());
    let cast = t.cast(P0, spell).method(method.clone()).try_go();
    assert_eq!(cast.is_ok(), listed, "{cast:?}\n{}", t.dump_log());
    listed
}

#[test]
fn a_card_has_the_targets_of_the_spell_it_would_be() {
    cr!("601.3e", "601.2c", "702.11d", "702.16b", "702.103b");
    cr!("709.3a", "709.3b", "716.3a");
    ruling!(
        "Spite // Malice",
        "The characteristics of the half you didn't cast are ignored while the spell is on the stack."
    );
    ruling!(
        "Nyxborn Triton",
        "On the stack, a spell with bestow is either a creature spell or an Aura spell. It's never both"
    );
    ruling!(
        "Shanna, Sisay's Legacy",
        "Spells your opponents control can target Shanna."
    );
    ruling!(
        "Emrakul, the Aeons Torn",
        "Emrakul can't be the target of colored Aura spells"
    );
    ruling!(
        "Tetsuo Umezawa",
        "it only applies to Aura spells when they are being cast"
    );
    let bestow = CastMethod::Keyword(keywords::KeywordKind::Bestow);
    let (normal, half) = (CastMethod::Normal, CastMethod::Half);
    for (spell, method, land, creature, can) in [
        // A blue creature card; its Adventure Swift Spiral ({1}{W}), an instant: "Exile target
        // nontoken creature. ..." Protection from blue, from creatures, from white.
        ("Twining Twins", &half(1), "Plains", "Guma", true),
        (
            "Twining Twins",
            &half(1),
            "Plains",
            "Beloved Chaplain",
            true,
        ),
        ("Twining Twins", &half(1), "Plains", "Black Knight", false),
        // Hexproof from white. Hexproof from black: Consign ({1}{U}) is blue, the card also black.
        (
            "Twining Twins",
            &half(1),
            "Plains",
            "Knight of Malice",
            false,
        ),
        (
            "Consign // Oblivion",
            &half(0),
            "Island",
            "Knight of Grace",
            true,
        ),
        // {1}{G}{W} combined; Wax ({G}): "Target creature gets +2/+2 until end of turn."
        // Protection from white, from black and from green.
        ("Wax // Wane", &half(0), "Forest", "Black Knight", true),
        ("Wax // Wane", &half(0), "Forest", "Mirran Crusader", false),
        // Blue and black combined; Malice ({3}{B}): "Destroy target nonblack creature. ..."
        ("Spite // Malice", &half(1), "Swamp", "Guma", true),
        (
            "Spite // Malice",
            &half(1),
            "Swamp",
            "Mirran Crusader",
            false,
        ),
        // Bestowed, it's an Aura spell and not a creature spell.
        (
            "Nyxborn Triton",
            &bestow,
            "Island",
            "Beloved Chaplain",
            true,
        ),
        ("Nyxborn Triton", &bestow, "Island", "Guma", false),
        // "~ can't be the target of abilities your opponents control.", "... of black or red
        // spells your opponents control.", "... of spells unless it attacked or blocked this
        // turn.", "... of Aura spells."; "protection from spells that are one or more colors".
        ("Murder", &normal, "Swamp", "Shanna, Sisay's Legacy", true),
        ("Murder", &normal, "Swamp", "Fiendslayer Paladin", false),
        ("Unsummon", &normal, "Island", "Fiendslayer Paladin", true),
        ("Unsummon", &normal, "Island", "Lurker", false),
        ("Unsummon", &normal, "Island", "Tetsuo Umezawa", true),
        ("Claustrophobia", &normal, "Island", "Tetsuo Umezawa", false),
        (
            "Claustrophobia",
            &normal,
            "Island",
            "Emrakul, the Aeons Torn",
            false,
        ),
    ] {
        let (t, card) = with_spell(&[land; 5], &[creature], &[], spell);
        assert_eq!(castable(t, card, method), can, "{spell} for {creature}");
    }
    // "You and creatures you control have protection from the chosen card type." Expensive
    // Taste ({2}{B}), the Adventure of a creature card: "Exile the top two cards of target
    // opponent's library face down. ..."
    use types::CardType;
    for (chosen, can) in [(CardType::Creature, true), (CardType::Instant, false)] {
        let (mut t, card) = with_spell(&["Swamp"; 3], &[], &[], "Decadent Dragon");
        let i = CardType::ALL.iter().position(|c| *c == chosen).unwrap();
        t.answer(P1, DecisionKind::Option, Answer::Index(i));
        t.enter(P1, "Serra's Emissary");
        assert_eq!(
            castable(t, card, &half(1)),
            can,
            "protection from {chosen:?}"
        );
    }
    // "This turn and next turn, creatures can't attack, and players and permanents can't be the
    // targets of spells or activated abilities."
    let lands = ["Plains", "Plains", "Swamp", "Swamp", "Swamp"];
    for spell in ["Mind Rot", "Murder"] {
        let (mut t, card) = with_spell(&lands, &["Hill Giant"], &[], spell);
        assert!(can_cast(&mut t, P0, card, CastMethod::Normal));
        cast_resolve(&mut t, P0, "Peace Talks", &[]);
        assert!(!castable(t, card, &CastMethod::Normal), "{spell}");
    }
    // "... You and permanents you control gain hexproof from blue and from black until end of
    // turn. ..." Expensive Taste is black, its card red.
    let (mut t, card) = with_spell(&["Swamp"; 3], &[], &[], "Decadent Dragon");
    assert!(can_cast(&mut t, P0, card, half(1)));
    t.g.turn.priority = Some(P1);
    cast_resolve(&mut t, P1, "Veil of Summer", &[]);
    assert!(!castable(t, card, &half(1)));
}

#[test]
fn a_spell_would_be_controlled_by_the_player_casting_it() {
    cr!("109.5", "112.2", "601.2c", "702.16k");
    ruling!(
        "True-Name Nemesis",
        "Protection from a player means that True-Name Nemesis has protection from each object controlled by that player."
    );
    // P0 may cast Doom Blade ("Destroy target nonblack creature") from P1's hand. Sen Triplets
    // is black; True-Name Nemesis is the only possible target.
    for (nemesis, chosen, can) in [
        (P0, P1, true),
        (P0, P0, false),
        (P1, P1, true),
        (P1, P0, false),
    ] {
        let (mut t, blade) = sen_triplets("Doom Blade");
        t.lands(P0, "Swamp", 2);
        t.answer_choose(nemesis, &[Entity::Player(chosen)]);
        let id = t.enter(nemesis, "True-Name Nemesis");
        assert_eq!(t.obj_now(id).choices.player, Some(chosen));
        assert_eq!(
            castable(t, blade, &CastMethod::Normal),
            can,
            "{nemesis:?}'s with protection from {chosen:?}"
        );
    }
}

/// Whether the first activated ability of `source` can be activated by P0, checked by
/// activating it.
fn activatable(mut t: TestGame, source: ObjectId) -> bool {
    t.g.turn.priority = Some(P0);
    let listed =
        t.g.legal_actions(P0)
            .iter()
            .any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source));
    let activated = t.activate(P0, source, 0, &[]);
    assert_eq!(activated.is_ok(), listed, "{activated:?}\n{}", t.dump_log());
    listed
}

#[test]
fn an_ability_has_the_targets_of_an_activated_ability() {
    cr!("602.2a", "602.2b", "601.2c", "702.11d", "113.3b");
    ruling!(
        "Volatile Stormdrake",
        "Volatile Stormdrake can't be the target of any activated or triggered abilities your opponents control."
    );
    ruling!(
        "Peace Talks",
        "Activated abilities contain a colon. They\u{2019}re generally written"
    );
    // "{T}: Destroy target tapped creature." The Drake has "hexproof from activated and
    // triggered abilities".
    for (creature, whose, can) in [
        ("Hill Giant", P1, true),
        ("Volatile Stormdrake", P1, false),
        ("Volatile Stormdrake", P0, true),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let assassin = t.battlefield(P0, "Royal Assassin");
        let id = t.battlefield(whose, creature);
        t.g.tap(id);
        t.settle();
        assert_eq!(activatable(t, assassin), can, "{whose:?}'s {creature}");
    }
    // "{X}{U}{U}, {T}: Return target creature with mana value X to its owner's hand." The least
    // X with a target is her own mana value 4, not the Drake's 2.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let linessa = t.battlefield(P0, "Linessa, Zephyr Mage");
    t.lands(P0, "Island", 6);
    t.battlefield(P1, "Volatile Stormdrake");
    assert!(activatable(t, linessa));
    // "... players and permanents can't be the targets of spells or activated abilities." "{T}:
    // This creature deals 1 damage to any target."
    for peace in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let sorcerer = t.battlefield(P0, "Prodigal Sorcerer");
        if peace {
            t.lands(P0, "Plains", 2);
            cast_resolve(&mut t, P0, "Peace Talks", &[]);
        }
        assert_eq!(activatable(t, sorcerer), !peace);
    }
}

#[test]
fn a_cost_counts_the_targets_the_spell_could_have() {
    cr!("601.2f", "601.3e", "702.47a");
    ruling!(
        "Shanna, Sisay's Legacy",
        "Spells your opponents control can target Shanna."
    );
    interp!("castability-is-optimistic");
    // Hate Mirage ({3}{R}): "Choose up to two target creatures you don't control. ..." Hinata,
    // Dawn-Crowned: {1} less for each target; Killian, Ink Duelist: {2} less if it targets a
    // creature. Fiendslayer Paladin "can't be the target of black or red spells your opponents
    // control."
    for (mine, theirs, lands) in [
        ("Hinata, Dawn-Crowned", "Hill Giant", 3),
        ("Hinata, Dawn-Crowned", "Fiendslayer Paladin", 4),
        ("Killian, Ink Duelist", "Hill Giant", 2),
        ("Killian, Ink Duelist", "Fiendslayer Paladin", 4),
    ] {
        for n in [lands - 1, lands] {
            let mountains = times(n, "Mountain", &[mine]);
            let can = listed(&mountains, &[theirs], &[], "Hate Mirage");
            assert_eq!(can, n == lands, "{mine}, {theirs}, {n} Mountains");
        }
    }
    // Horobi's Whisper ("... destroy target nonblack creature. Splice onto Arcane—Exile four
    // cards from your graveyard.") spliced onto Kodama's Reach ({2}{G}) has a target, so Killian
    // makes it cheaper: Shanna "can't be the target of abilities your opponents control."
    let mine = ["Killian, Ink Duelist", "Forest"];
    let theirs = ["Shanna, Sisay's Legacy"];
    for (cards, can) in [(0, false), (4, true)] {
        let (mut t, reach) = with_spell(&mine, &theirs, &["Horobi's Whisper"], "Kodama's Reach");
        for _ in 0..cards {
            t.graveyard(P0, "Memnite");
        }
        let castable = castable(t, reach, &CastMethod::Normal);
        assert_eq!(castable, can, "{cards} cards");
    }
}

#[test]
fn an_aura_spell_that_cant_target_an_untapped_creature_needs_a_tapped_one() {
    cr!("303.4a", "601.2c", "601.2f", "601.3");
    ruling!(
        "Enthralling Hold",
        "The middle ability of Enthralling Hold affects only the choice of target as the spell is cast."
    );
    ruling!(
        "Dream Leash",
        "The restriction that the permanent must be tapped is checked only if you cast Dream Leash as a spell."
    );
    interp!("castability-is-optimistic");
    // Enthralling Hold ({3}{U}{U}): "Enchant creature / You can't choose an untapped creature as
    // this spell's target as you cast it. ..." Dream Leash ({3}{U}{U}) says the same of
    // permanents. Killian, Ink Duelist: {2} less if it targets a creature.
    for (spell, creature, tapped, can) in [
        ("Enthralling Hold", "Hill Giant", false, false),
        ("Enthralling Hold", "Hill Giant", true, true),
        ("Dream Leash", "Hill Giant", false, false),
        ("Dream Leash", "Hill Giant", true, true),
        ("Dream Leash", "Bonesplitter", true, false),
    ] {
        for (mine, can) in [
            (
                ["Island"; 5].to_vec(),
                tapped && spell == "Dream Leash" || can,
            ),
            (times(3, "Island", &["Killian, Ink Duelist"]), can),
        ] {
            let (mut t, card) = with_spell(&mine, &[creature], &[], spell);
            let id = t.named_on_battlefield(creature)[0];
            if tapped {
                t.g.tap(id);
            }
            let context = format!("{spell}, {creature}, {tapped}, {mine:?}");
            assert_eq!(castable(t, card, &CastMethod::Normal), can, "{context}");
        }
    }
}

#[test]
fn an_arcane_spell_has_only_the_targets_a_card_could_give_it() {
    cr!("702.47a", "702.47b", "601.2c", "601.2f", "601.3");
    ruling!(
        "Horobi's Whisper",
        "You choose all targets for the spell after revealing cards you want to splice, including any targets required by the text of any of those cards."
    );
    interp!("castability-is-optimistic");
    // Killian: "Spells you cast that target a creature cost {2} less to cast." Part the Veil
    // ({3}{U}, "Return all creatures you control to their owner's hand.") targets one only with
    // a card spliced onto it: Horobi's Whisper ("destroy target nonblack creature. Splice onto
    // Arcane—Exile four cards from your graveyard."), not Everdream or Evermind.
    let mine = ["Killian, Ink Duelist", "Island", "Swamp"];
    let whisper = ["Horobi's Whisper"];
    for (hand, cards, castable) in [
        (&[][..], 0, false),
        (&["Evermind", "Everdream"], 0, false),
        (&whisper, 3, false),
        (&whisper, 4, true),
    ] {
        let (mut t, veil) = with_spell(&mine, &["Grizzly Bears"], hand, "Part the Veil");
        for _ in 0..cards {
            t.graveyard(P0, "Memnite");
        }
        let context = format!("{hand:?}, {cards} cards");
        let can = can_cast(&mut t, P0, veil, CastMethod::Normal);
        assert_eq!(can, castable, "{context}");
        assert_eq!(t.cast(P0, veil).try_go().is_ok(), castable, "{context}");
        t.resolve_all();
        let gone = t.named_on_battlefield("Grizzly Bears").is_empty();
        assert_eq!(gone, castable, "{context}");
    }
}

#[test]
fn a_spell_whose_targets_depend_on_a_cost_needs_them_paid_or_not() {
    cr!("601.2c", "601.3", "702.33a", "702.174m");
    ruling!(
        "Into the Flood Maw",
        "Some instant or sorcery spells require alternative or additional targets if the gift was promised. You ignore these targeting requirements if the gifts aren’t promised for those spells."
    );
    interp!("castability-is-optimistic");
    // "Return target creature an opponent controls to its owner's hand. If the gift was
    // promised, instead return target nonland permanent an opponent controls to its owner's
    // hand."
    let maw = "Into the Flood Maw";
    assert!(!listed(&["Island", "Memnite"], &["Forest"], &[], maw));
    assert!(listed(&["Island"], &["Bonesplitter"], &[], maw));
    assert!(listed(&["Island"], &["Memnite"], &[], maw));
    // "Counter target creature spell. If the gift was promised, instead counter target spell."
    let islands = ["Island", "Island"];
    assert!(!listed(&islands, &["Memnite"], &[], "Long River's Pull"));
    // "Fight with Fire deals 5 damage to target creature. If this spell was kicked, it deals 10
    // damage divided as you choose among any number of targets instead." ({2}{R}, kicker
    // {5}{R}): without a creature it must be kicked.
    for (mountains, creature, castable) in [
        (3, false, false),
        (8, false, false),
        (9, false, true),
        (3, true, true),
    ] {
        let theirs = if creature { "Grizzly Bears" } else { "Forest" };
        let mine = times(mountains, "Mountain", &[]);
        let context = format!("{mountains} Mountains, {theirs}");
        let fight = "Fight with Fire";
        assert_eq!(listed(&mine, &[theirs], &[], fight), castable, "{context}");
    }
}

#[test]
fn a_reduction_is_counted_only_while_its_target_or_its_cost_is_possible() {
    cr!("118.3", "601.2b", "601.2f", "601.3", "109.2");
    ruling!(
        "Hamlet Glutton",
        "Bargain represents an optional additional cost."
    );
    interp!("castability-is-optimistic");
    // Hamlet Glutton ({5}{G}{G}): "Bargain (You may sacrifice an artifact, enchantment, or token
    // as you cast this spell.) This spell costs {2} less to cast if it's bargained."
    let forests = |n, more: &[&'static str]| times(n, "Forest", more);
    for (mine, castable) in [
        (forests(5, &["Grizzly Bears"]), false),
        (forests(5, &["Bonesplitter"]), true),
        (forests(4, &["Bonesplitter"]), false),
        (forests(7, &[]), true),
    ] {
        assert_eq!(
            listed(&mine, &[], &[], "Hamlet Glutton"),
            castable,
            "{mine:?}"
        );
    }
    // Bite Down on Crime ({3}{G}): "As an additional cost to cast this spell, you may collect
    // evidence 6. This spell costs {2} less to cast if evidence was collected."
    for (evidence, castable) in [(&["Rhox"][..], true), (&["Hill Giant"], false)] {
        let mine = forests(2, &["Memnite"]);
        let (mut t, bite) = with_spell(&mine, &["Memnite"], &[], "Bite Down on Crime");
        for name in evidence {
            t.graveyard(P0, name);
        }
        let can = can_cast(&mut t, P0, bite, CastMethod::Normal);
        assert_eq!(can, castable, "{evidence:?}");
    }
    // Killian ("Spells you cast that target a creature cost {2} less to cast.") doesn't make
    // Soulless Revival ({1}{B}, "Return target creature card from your graveyard to your hand.")
    // cheaper.
    let mine = ["Killian, Ink Duelist", "Swamp"];
    let (mut t, revival) = with_spell(&mine, &[], &[], "Soulless Revival");
    t.graveyard(P0, "Memnite");
    assert!(!can_cast(&mut t, P0, revival, CastMethod::Normal));
    t.battlefield(P0, "Swamp");
    assert!(can_cast(&mut t, P0, revival, CastMethod::Normal));
}

#[test]
fn a_spell_only_a_greater_x_makes_payable_can_be_cast() {
    cr!("202.3e", "107.3a", "601.2b", "601.2f", "601.3");
    interp!("castability-is-optimistic");
    // The Scarlet Witch (2/3): "Instant and sorcery spells you cast with mana value 4 or greater
    // cost {X} less to cast, where X is The Scarlet Witch's power." Stroke of Genius ({X}{2}{U})
    // costs {2}{U} for X = 0, but {1}{U} for X = 1.
    for (islands, castable) in [(1, false), (2, true)] {
        let mine = times(islands, "Island", &["The Scarlet Witch"]);
        let (mut t, stroke) = with_spell(&mine, &[], &[], "Stroke of Genius");
        let can = can_cast(&mut t, P0, stroke, CastMethod::Normal);
        assert_eq!(can, castable, "{islands} Islands");
        if castable {
            let stroke = t.cast(P0, stroke).target(P0).go();
            assert_eq!(x_of(&t, stroke), Some(1));
        }
    }
}

#[test]
fn a_cost_is_paid_only_as_often_as_an_x_with_a_target_allows() {
    cr!("601.2b", "601.2c", "601.2f", "702.56a", "107.3a");
    ruling!(
        "Djinn Illuminatus",
        "If you cast an instant or sorcery spell that has {X} in its mana cost, the value of X in the spell's replicate cost will be the same as the value of X you chose for its mana cost."
    );
    interp!("unaffordable-choices-arent-offered");
    // Disembowel ({X}{B}, "Destroy target creature with mana value X.") with replicate {X}{B}:
    // to destroy creatures with mana value 1, {1}{B} each. (With X = 0, five Swamps would pay
    // for it four times more.)
    for (swamps, most) in [(5, Some(1)), (6, Some(2)), (3, None)] {
        let mine = times(swamps, "Swamp", &["Djinn Illuminatus"]);
        let theirs = ["Raging Goblin", "Llanowar Elves", "Savannah Lions"];
        let (mut t, spell) = with_spell(&mine, &theirs, &[], "Disembowel");
        let times = most.unwrap_or(0);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(times.into()));
        let spell = t.cast(P0, spell).go();
        let asked: Vec<_> = offers(&t).into_iter().map(|(_, max)| max).collect();
        assert_eq!(asked, Vec::from_iter(most.map(Some)), "{swamps} Swamps");
        assert_eq!(x_of(&t, spell), Some(1), "{swamps} Swamps");
        assert_eq!(
            untapped_lands(&t, P0) as u32,
            swamps as u32 - 2 * (times + 1)
        );
    }
}

#[test]
fn a_gift_without_which_the_spell_cant_be_paid_for_is_promised_by_default() {
    cr!("702.174a", "702.174k", "601.2b", "601.2f");
    interp!("unaffordable-choices-arent-offered");
    // Wildfire Howl ({1}{R}{R}) has a target only if the gift was promised, and then Hinata
    // ("Spells you cast cost {1} less to cast for each target.") makes it cost {R}{R}.
    for (mountains, needed) in [(2, true), (3, false)] {
        let mine = times(mountains, "Mountain", &["Hinata, Dawn-Crowned"]);
        assert!(listed(&mine, &[], &[], "Wildfire Howl"));
        assert!(!listed(&mine[1..], &[], &[], "Wildfire Howl") || !needed);
        let (mut t, howl) = with_spell(&mine, &[], &[], "Wildfire Howl");
        t.cast(P0, howl).go();
        let min = t.asked().iter().find_map(|(_, d)| match d {
            Decision::OptionalCost { min, .. } => Some(*min),
            _ => None,
        });
        assert_eq!(min, Some(u32::from(needed)), "{mountains} Mountains");
        t.resolve_all();
        assert_eq!(t.hand_size(P1), usize::from(needed), "{}", t.dump_log());
        assert_eq!(untapped_lands(&t, P0), 0);
    }
}

#[test]
fn creatures_that_make_the_mana_arent_there_to_be_tapped_for_teamwork() {
    cr!("702.194a", "601.2b", "601.2g", "601.2h", "118.3");
    interp!("unaffordable-choices-arent-offered");
    // Heroic Teamwork ({2}{W}) with teamwork 3 ("you may tap any number of creatures you
    // control with total power 3 or more").
    for (mine, taps) in [
        (&["Plains", "Grizzly Bears", "Llanowar Elves"][..], Some(2)),
        (&["Grizzly Bears", "Llanowar Elves"], None),
        // With one more creature the Elves are free to make the mana, or the Drum to tap one.
        (&["Grizzly Bears", "Llanowar Elves", "Memnite"], Some(3)),
        (&["Springleaf Drum", "Memnite", "Hill Giant"], Some(2)),
        (&["Springleaf Drum", "Hill Giant", "Memnite"], Some(2)),
        (&["Springleaf Drum", "Grizzly Bears", "Memnite"], None),
        // The Myr is needed for the mana, and the others have enough power between them.
        (&["Palladium Myr", "Grizzly Bears", "Memnite"], Some(3)),
        (&["Palladium Myr", "Memnite"], None),
    ] {
        let mine = times(2, "Plains", mine);
        let (mut t, heroic) = with_spell(&mine, &["Rhox"], &[], "Heroic Teamwork");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, heroic).go();
        assert_eq!(offers(&t).len(), usize::from(taps.is_some()), "{mine:?}");
        let tapped = t.g.permanents().filter(|o| o.is_creature() && o.tapped);
        assert_eq!(tapped.count(), taps.unwrap_or(1), "{mine:?}");
    }
}

#[test]
fn mana_abilities_leave_the_life_the_rest_of_the_cost_takes() {
    cr!("601.2g", "601.2h", "119.4", "118.3b");
    // Bitter Triumph ({1}{B}): "As an additional cost to cast this spell, discard a card or
    // pay 3 life." Tarnished Citadel makes {C}, or {B} and 3 damage; Mana Confluence makes {B}
    // for 1 life. Only {C} and that {B} leave 3 life of 5.
    let lands = ["Tarnished Citadel", "Mana Confluence"];
    let with_life = |life| {
        let (mut t, triumph) = with_spell(&lands, &["Rhox"], &[], "Bitter Triumph");
        t.g.players[0].life = life;
        (t, triumph)
    };
    for life in [2, 3, 4, 5, 6, 7] {
        let (mut t, triumph) = with_life(life);
        let castable = can_cast(&mut t, P0, triumph, CastMethod::Normal);
        assert_eq!(castable, life >= 4, "{life} life");
    }
    // Ancient Tomb ("{T}: Add {C}{C}. This land deals 2 damage to you.") pays for a Signet, too.
    let mine = ["Ancient Tomb", "Izzet Signet", "Rakdos Signet"];
    for life in [3, 4, 5] {
        let (mut t, triumph) = with_spell(&mine, &["Rhox"], &[], "Bitter Triumph");
        t.g.players[0].life = life;
        let castable = can_cast(&mut t, P0, triumph, CastMethod::Normal);
        assert_eq!(castable, life == 5, "{life} life");
    }
    let (mut t, triumph) = with_life(5);
    let rhox = t.g.permanents().find(|o| o.is_creature()).unwrap().id;
    t.cast(P0, triumph).target(rhox).go();
    assert_eq!(t.life(P0), 1);
    t.resolve_all();
    assert!(!t.on_battlefield(rhox));
    // Mana Confluence's life is paid before Ancient Tomb deals its damage (the last this player
    // does, but it's a payment).
    let mine = [
        "Ancient Tomb",
        "Izzet Signet",
        "Golgari Signet",
        "Mana Confluence",
    ];
    let (mut t, elemental) = with_spell(&mine, &[], &[], "Fusion Elemental");
    t.g.players[0].life = 2;
    assert!(can_cast(&mut t, P0, elemental, CastMethod::Normal));
    t.cast(P0, elemental).go();
    assert_eq!(t.life(P0), -1);
    // So too if both pay for the same mana ability: "{5}, {T}: Add {W}{U}{B}{R}{G}."
    let mine = [
        "Ancient Tomb",
        "Crystal Quarry",
        "Golgari Signet",
        "Swamp",
        "Forest",
        "Mana Confluence",
    ];
    let mut t = TestGame::new(2);
    for c in mine {
        t.battlefield(P0, c);
    }
    t.g.players[0].life = 2;
    let mana = ManaCost::parse("{U}{B}{B}{R}{G}{G}").unwrap();
    assert!(pay_mana(&mut t.g, P0, &mana, &SpendContext::default(), None).is_some());
    assert_eq!(t.life(P0), -1);
    // Ashiok: "If you would pay life while your library has at least that many cards in it, exile
    // that many cards from the top of your library instead." No life is gone then.
    for ashiok in [false, true] {
        let mine: &[&str] = match ashiok {
            true => &["Swamp", "Mana Confluence", "Ashiok, Wicked Manipulator"],
            false => &["Swamp", "Mana Confluence"],
        };
        let (mut t, triumph) = with_spell(mine, &["Rhox"], &[], "Bitter Triumph");
        t.g.players[0].life = 3;
        let castable = can_cast(&mut t, P0, triumph, CastMethod::Normal);
        assert_eq!(castable, ashiok);
        if ashiok {
            let library = t.library_size(P0);
            let rhox = t.named_on_battlefield("Rhox")[0];
            t.cast(P0, triumph).target(rhox).go();
            assert_eq!((t.life(P0), library - t.library_size(P0)), (3, 4));
        }
    }
}

#[test]
fn convoke_by_default_leaves_what_the_rest_of_the_cost_takes() {
    cr!("702.51a", "702.194a", "601.2g", "601.2h", "119.4", "118.3");
    // Stoke the Flames ({2}{R}{R}) costs 3 life more as it targets Terror of the Peaks: of 4 life,
    // 1 is left for a Mana Confluence, so the Giant pays for the last {1}. Ancient Ziggurat's
    // mana can't be spent on it (which the check whether it can be cast doesn't look at).
    let mine = times(2, "Mana Confluence", &["Mountain", "Mountain"]);
    let mine = [&mine[..], &["Ancient Ziggurat", "Hill Giant"]].concat();
    let theirs = ["Terror of the Peaks"];
    let (mut t, stoke) = with_spell(&mine, &theirs, &[], "Stoke the Flames");
    t.g.players[0].life = 4;
    let terror = t.named_on_battlefield("Terror of the Peaks")[0];
    t.cast(P0, stoke).target(terror).go();
    assert_eq!(t.life(P0), 0);
    let giant = t.named_on_battlefield("Hill Giant")[0];
    assert!(t.obj(giant).tapped);
    // Wand of the Worldsoul: "The next spell you cast this turn has convoke." Heroic Teamwork
    // ({2}{W}) with teamwork 3: the Elves, with power 3, are tapped for that and not for mana,
    // which the Memnite pays for.
    let mine = ["Llanowar Elves", "Memnite", "Ancient Ziggurat"];
    let mine = [&mine[..], &["Plains", "Plains", "Wand of the Worldsoul"]].concat();
    let (mut t, heroic) = with_spell(&mine, &[], &[], "Heroic Teamwork");
    let elves = t.named_on_battlefield("Llanowar Elves")[0];
    t.g.add_counters(obj(elves), types::counters::PLUS1, 2, None);
    let wand = t.named_on_battlefield("Wand of the Worldsoul")[0];
    t.g.obj_mut(wand).tapped = false;
    t.activate(P0, wand, 1, &[]).unwrap();
    t.resolve_all();
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.cast(P0, heroic).target(elves).go();
    let memnite = t.named_on_battlefield("Memnite")[0];
    assert!(t.obj(memnite).tapped && t.obj(elves).tapped);
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1, "{}", t.dump_log());
}

#[test]
fn several_mana_abilities_that_cost_mana_are_paid_with_what_takes_the_least_life() {
    cr!("605.3a", "601.2g", "601.2h", "119.4");
    // Fire Covenant ({1}{B}{R}): "As an additional cost to cast this spell, pay X life." City of
    // Brass pays for Izzet Signet, and its {U} for Dimir Signet: Treasonous Ogre's "Pay 3 life:
    // Add {R}" would leave too little.
    let mine = [
        "Treasonous Ogre",
        "City of Brass",
        "Izzet Signet",
        "Dimir Signet",
    ];
    let (mut t, covenant) = with_spell(&mine, &["Rhox"], &[], "Fire Covenant");
    t.g.players[0].life = 5;
    let rhox = t.named_on_battlefield("Rhox")[0];
    let covenant = t.cast(P0, covenant).target(rhox).x(4).go();
    assert_eq!(x_of(&t, covenant), Some(4));
    assert_eq!(t.life(P0), 1);
}

// --- 11. What the mana may be spent on, and a permanent chosen for the total cost ---------------

#[test]
fn x_is_no_more_than_the_black_mana_that_may_be_spent_on_it() {
    cr!("107.3a", "601.2b", "601.2h", "118.3");
    ruling!(
        "Drain Life",
        "Cost reducers can be used to reduce the X part of the mana cost."
    );
    interp!("default-numbers");
    // Consume Spirit and Drain Life ({X}{1}{B}): "Spend only black mana on X."
    let islands = ["Island"; 3];
    for (mine, most) in [
        (&["Swamp", "Swamp"][..], 1),
        (&["Swamp"], 0),
        (&["Swamp", "Swamp", "Izzet Signet"], 1),
        (&["Swamp", "Swamp", "Rakdos Signet"], 2),
        // "Spells cost {1} less to cast."
        (&["Swamp", "Swamp", "Helm of Awakening"], 2),
        (&["Swamp", "Swamp", "Trinisphere"], 1),
    ] {
        for name in ["Consume Spirit", "Drain Life"] {
            let mine = [mine, &islands].concat();
            let (mut t, spell) = with_spell(&mine, &[], &[], name);
            let spell = t.cast(P0, spell).target(P1).go();
            let x = (offered_x_max(&t, P0), x_of(&t, spell));
            assert_eq!(x, (Some(most), Some(most as i32)), "{name}: {mine:?}");
            let (mut t, spell) = with_spell(&mine, &[], &[], name);
            let more = t.cast(P0, spell).target(P1).x(most + 1).try_go();
            assert!(more.is_err(), "{name}: {mine:?}");
        }
    }
    // Wand of the Worldsoul: "The next spell you cast this turn has convoke." Two Giants pay for
    // X = 2, and the lands for {1}{B}.
    let mine = ["Swamp", "Island", "Hill Giant", "Hill Giant"];
    let mine = [&mine[..], &["Wand of the Worldsoul"]].concat();
    let (mut t, spell) = with_spell(&mine, &[], &[], "Consume Spirit");
    let wand = t.named_on_battlefield("Wand of the Worldsoul")[0];
    t.g.obj_mut(wand).tapped = false;
    t.activate(P0, wand, 1, &[]).unwrap();
    t.resolve_all();
    let spell = t.cast(P0, spell).target(P1).go();
    let x = (offered_x_max(&t, P0), x_of(&t, spell));
    assert_eq!(x, (Some(2), Some(2)));
    // Void Winnower ("Your opponents can't cast spells with even mana values.") leaves X = 1 the
    // least, which takes two black mana.
    for (more, castable) in [("Island", false), ("Swamp", true)] {
        let mine = ["Swamp", "Ancient Tomb", more];
        let castable_now = listed(&mine, &["Void Winnower"], &[], "Consume Spirit");
        assert_eq!(castable_now, castable, "{mine:?}");
    }
}

#[test]
fn x_counts_mana_of_any_type_if_that_may_be_spent() {
    cr!("107.3a", "601.2b", "601.2h", "609.4", "609.4b", "118.14");
    interp!(
        "default-numbers",
        "only-as-colorless-before-other-spend-permissions"
    );
    // Hydroid Krasis ({X}{G}{U}) with Vizier of the Menagerie: "You can spend mana of any type to
    // cast creature spells."
    let lands = [&["Island"; 3][..], &["Swamp"; 3]].concat();
    let mine = [&lands[..], &["Vizier of the Menagerie"]].concat();
    assert!(!listed(&lands, &[], &[], "Hydroid Krasis"));
    let (mut t, krasis) = with_spell(&mine, &[], &[], "Hydroid Krasis");
    let krasis = t.cast(P0, krasis).go();
    let x = (offered_x_max(&t, P0), x_of(&t, krasis));
    assert_eq!(x, (Some(4), Some(4)));
    // Hostage Taker: "You may cast that card for as long as it remains exiled, and mana of any
    // type can be spent to cast that spell."
    let mut t = main_phase();
    for land in &lands {
        t.battlefield(P0, land);
    }
    let krasis = t.battlefield(P1, "Hydroid Krasis");
    t.g.add_counters(obj(krasis), types::counters::PLUS1, 1, None);
    t.settle();
    t.enter(P0, "Hostage Taker");
    t.resolve_all();
    assert_eq!(t.zone(krasis), Zone::Exile, "{}", t.dump_log());
    let card = t.g.current(krasis);
    let krasis = t.cast(P0, card).go();
    let x = (offered_x_max(&t, P0), x_of(&t, krasis));
    assert_eq!(x, (Some(4), Some(4)));
    // Consume Spirit ({X}{1}{B}): "Spend only black mana on X." Chromatic Orrery ("{T}: Add
    // {C}{C}{C}{C}{C}.") and Mycosynth Lattice let mana be spent as though it were mana of any
    // color.
    for (more, most) in [("Chromatic Orrery", 6), ("Mycosynth Lattice", 1)] {
        let (mut t, spirit) = with_spell(&times(3, "Island", &[more]), &[], &[], "Consume Spirit");
        let spirit = t.cast(P0, spirit).target(P1).go();
        let x = (offered_x_max(&t, P0), x_of(&t, spirit));
        assert_eq!(x, (Some(most), Some(most as i32)), "{more}");
    }
    // Gonti, Lord of Luxury: "You may cast that card for as long as it remains exiled, and mana of
    // any type can be spent to cast that spell."
    let exiled = |mine: &[&str], spell: &str| {
        let mut t = main_phase();
        for name in mine {
            t.battlefield(P0, name);
        }
        for _ in 0..3 {
            t.library_top(P1, "Island");
        }
        let card = t.library_top(P1, spell);
        t.answer_choose(P0, &[obj(card)]);
        t.enter(P0, "Gonti, Lord of Luxury");
        t.resolve_all();
        assert_eq!(t.zone(card), Zone::Exile, "{}", t.dump_log());
        let card = t.g.current(card);
        (t, card)
    };
    // (Celestial Dawn: "You may spend white mana as though it were mana of any color. You may
    // spend other mana only as though it were colorless mana.")
    for (mine, most) in [
        (times(5, "Island", &[]), 3),
        (times(2, "Island", &["Sol Ring"]), 2),
        (times(2, "Island", &["Sol Ring", "Celestial Dawn"]), 1),
    ] {
        let (mut t, spirit) = exiled(&mine, "Consume Spirit");
        let spirit = t.cast(P0, spirit).target(P1).go();
        let x = (offered_x_max(&t, P0), x_of(&t, spirit));
        assert_eq!(x, (Some(most), Some(most as i32)), "{mine:?}");
    }
    // Emblazoned Golem ({2}, kicker {X}): "Spend only colored mana on X. No more than one mana of
    // each color may be spent this way."
    for (islands, most) in [(4, 2), (8, 5)] {
        let (mut t, golem) = exiled(&times(islands, "Island", &[]), "Emblazoned Golem");
        let golem = t.cast(P0, golem).kicked(true).go();
        let x = (offered_x_max(&t, P0), x_of(&t, golem));
        assert_eq!(x, (Some(most), Some(most as i32)), "{islands} Islands");
    }
}

#[test]
fn a_spell_with_restricted_payment_is_listed_only_if_that_mana_can_be_made() {
    cr!("601.2h", "118.3", "118.9");
    ruling!(
        "Imperiosaur",
        "won’t allow you to spend mana from a source other than a basic land to cast it."
    );
    ruling!(
        "Myr Superion",
        "Myr Superion can be cast only with mana produced by the abilities of one or more creatures on the battlefield"
    );
    interp!("castability-is-optimistic");
    // "Spend only mana produced by basic lands to cast this spell." / "Spend only mana produced
    // by creatures to cast this spell." (Vizier of the Menagerie: "You can spend mana of any type
    // to cast creature spells.")
    let vizier = "Vizier of the Menagerie";
    for (name, mine, payable) in [
        ("Imperiosaur", times(4, "Forest", &[]), true),
        (
            "Imperiosaur",
            times(3, "Forest", &["Llanowar Elves"]),
            false,
        ),
        (
            "Imperiosaur",
            times(3, "Forest", &["Command Tower", "City of Brass"]),
            false,
        ),
        ("Imperiosaur", times(4, "Island", &[vizier]), true),
        (
            "Imperiosaur",
            times(3, "Island", &["City of Brass", vizier]),
            false,
        ),
        (
            "Myr Superion",
            vec!["Llanowar Elves", "Elvish Mystic", "Forest"],
            true,
        ),
        (
            "Myr Superion",
            times(3, "Forest", &["Elvish Mystic"]),
            false,
        ),
    ] {
        let (t, spell) = with_spell(&mine, &[], &[], name);
        let castable = castable(t, spell, &CastMethod::Normal);
        assert_eq!(castable, payable, "{name}: {mine:?}");
    }
    // So too with mana already in the pool.
    for (creature, payable) in [("Elvish Mystic", true), ("Forest", false)] {
        let mine = ["Llanowar Elves", creature];
        let (mut t, myr) = with_spell(&mine, &[], &[], "Myr Superion");
        for id in mine.map(|name| t.named_on_battlefield(name)[0]) {
            tap_for_mana(&mut t, P0, id);
        }
        assert_eq!(pool_total(&t, P0), 2);
        let castable = castable(t, myr, &CastMethod::Normal);
        assert_eq!(castable, payable, "{mine:?}");
    }
    // Security Rhox: "You may pay {R}{G} rather than pay this spell's mana cost. Spend only mana
    // produced by Treasures to cast it this way."
    for treasures in 0..=2 {
        let (mut t, rhox) = with_spell(&["Forest", "Mountain"], &[], &[], "Security Rhox");
        for _ in 0..treasures {
            cast_resolve(&mut t, P0, "Strike It Rich", &[]);
        }
        t.g.turn.priority = Some(P0);
        let actions = t.g.legal_actions(P0);
        let by_treasure = actions.iter().find_map(|a| match a {
            Action::Cast { card, method } if *card == rhox => match method {
                CastMethod::Alternative(_) => Some(method.clone()),
                _ => None,
            },
            _ => None,
        });
        assert_eq!(by_treasure.is_some(), treasures == 2, "{treasures}");
        if let Some(method) = by_treasure {
            let lands = untapped_lands(&t, P0);
            t.cast(P0, rhox).method(method).go();
            assert_eq!(untapped_lands(&t, P0), lands);
            assert!(t.named_on_battlefield("Treasure").is_empty());
        }
    }
}

const HARMONIZE: CastMethod = CastMethod::Keyword(KeywordKind::Harmonize);
const OFFERING: CastMethod = CastMethod::Keyword(KeywordKind::Offering);
const EMERGE: CastMethod = CastMethod::Keyword(KeywordKind::Emerge);

/// [`with_spell`], with the card in the graveyard instead if it's cast from there (`method`).
fn to_cast(
    mine: &[&str],
    theirs: &[&str],
    spell: &str,
    method: &CastMethod,
) -> (TestGame, ObjectId) {
    let (mut t, card) = with_spell(mine, theirs, &[], spell);
    if *method != HARMONIZE {
        return (t, card);
    }
    t.g.player_mut(P0).hand.retain(|c| *c != card);
    let card = t.graveyard(P0, spell);
    (t, card)
}

#[test]
fn x_is_what_the_creature_chosen_for_harmonize_leaves_payable() {
    cr!("702.180a", "702.180b", "107.3a", "601.2b", "601.2f", "601.2h");
    interp!("default-numbers");
    // Nature's Rhythm: "Harmonize {X}{G}{G}{G}{G}", with six Forests.
    for (creatures, chosen, most) in [
        (&["Rhox"][..], Some("Rhox"), 7),
        (&["Rhox"], None, 2),
        (&["Llanowar Elves", "Grizzly Bears"], None, 3),
        (
            &["Llanowar Elves", "Grizzly Bears"],
            Some("Grizzly Bears"),
            5,
        ),
        // (Tapped for harmonize, it isn't for mana.)
        (
            &["Llanowar Elves", "Grizzly Bears"],
            Some("Llanowar Elves"),
            3,
        ),
    ] {
        let mine = times(6, "Forest", creatures);
        let (mut t, rhythm) = to_cast(&mine, &[], "Nature's Rhythm", &HARMONIZE);
        let chosen = chosen.map(|c| t.named_on_battlefield(c)[0]);
        t.answer_choose(P0, &objects(&Vec::from_iter(chosen)));
        let rhythm = t.cast(P0, rhythm).method(HARMONIZE).go();
        let x = (offered_x_max(&t, P0), x_of(&t, rhythm));
        assert_eq!(
            x,
            (Some(most), Some(most as i32)),
            "{creatures:?} {chosen:?}"
        );
        assert!(chosen.is_none_or(|c| t.obj(c).tapped));
    }
}

#[test]
fn a_minimum_total_cost_applies_after_what_the_chosen_permanent_takes_off() {
    cr!("601.2f", "702.180a", "702.48a", "702.48c", "702.119a");
    ruling!(
        "Trinisphere",
        "Finally, apply Trinisphere's effect if the mana component of the spell's cost is less than three mana."
    );
    ruling!(
        "Unending Whisper",
        "then apply any cost reductions (such as the cost reduction from tapping a creature)."
    );
    // Harmonize {5}{U} with Rhox (5/5); Patron of the Moon ({5}{U}{U}) offered Meloku the Clouded
    // Mirror ({4}{U}); emerge {5}{U}{U} with Rhox ({4}{G}{G}).
    for (spell, method, creature, [plain, minimum, more]) in [
        ("Unending Whisper", HARMONIZE, "Rhox", [1, 3, 2]),
        (
            "Patron of the Moon",
            OFFERING,
            "Meloku the Clouded Mirror",
            [2, 3, 3],
        ),
        ("Elder Deep-Fiend", EMERGE, "Rhox", [2, 3, 2]),
    ] {
        for (theirs, mana) in [
            (&[][..], plain),
            (&["Trinisphere"], minimum),
            (&["Sphere of Resistance"], more),
        ] {
            let what = format!("{spell} with {theirs:?}");
            let mine = times(mana - 1, "Island", &[creature]);
            let (t, card) = to_cast(&mine, theirs, spell, &method);
            assert!(!castable(t, card, &method), "{what}: {mine:?}");
            let mine = times(mana + 1, "Island", &[creature]);
            let (mut t, card) = to_cast(&mine, theirs, spell, &method);
            assert!(can_cast(&mut t, P0, card, method.clone()), "{what}");
            let cast = t.cast(P0, card).method(method.clone()).go();
            assert_eq!(mana_spent(&t, cast), mana, "{what}");
        }
    }
}

#[test]
fn the_permanent_chosen_by_default_leaves_a_cost_that_can_be_paid() {
    cr!("702.180b", "702.48b", "702.119c", "601.2b", "601.2g", "601.2h", "118.3");
    interp!("default-cost-helpers");
    // Winternight Stories, harmonize {4}{U}: a Palladium Myr ({T}: Add {C}{C}) tapped for it
    // isn't for mana.
    for (creatures, taps) in [
        (["Grizzly Bears", "Palladium Myr"], "Grizzly Bears"),
        (["Palladium Myr", "Grizzly Bears"], "Grizzly Bears"),
        (["Palladium Myr", "Centaur Courser"], "Centaur Courser"),
    ] {
        let mine = times(1, "Island", &creatures);
        let (mut t, stories) = to_cast(&mine, &[], "Winternight Stories", &HARMONIZE);
        assert!(can_cast(&mut t, P0, stories, HARMONIZE), "{creatures:?}");
        t.cast(P0, stories).method(HARMONIZE).go();
        let all_tapped = t.g.permanents().all(|o| o.tapped);
        assert!(all_tapped, "{taps} for {creatures:?}");
    }
    let mine = times(3, "Island", &["Llanowar Elves"]);
    let (t, stories) = to_cast(&mine, &[], "Winternight Stories", &HARMONIZE);
    assert!(!castable(t, stories, &HARMONIZE));
    // Of two Elves, one that came this turn, that one is tapped for harmonize.
    for sick_first in [false, true] {
        let mine = times(3, "Island", &[]);
        let (mut t, stories) = to_cast(&mine, &[], "Winternight Stories", &HARMONIZE);
        for sick in [sick_first, !sick_first] {
            let elves = t.battlefield(P0, "Llanowar Elves");
            t.g.obj_mut(elves).summoning_sick = sick;
        }
        assert!(castable(t, stories, &HARMONIZE), "{sick_first}");
    }
    // Patron of the Akki ({4}{R}{R}) with three Forests: Goblin Ringleader ({3}{R}) leaves an {R}
    // to pay, Goblin Chainwhirler ({R}{R}{R}) {3}.
    let mine = ["Goblin Ringleader", "Goblin Chainwhirler"];
    let mine = times(3, "Forest", &mine);
    let (mut t, patron) = to_cast(&mine, &[], "Patron of the Akki", &OFFERING);
    assert!(can_cast(&mut t, P0, patron, OFFERING));
    t.cast(P0, patron).method(OFFERING).go();
    assert!(t.named_on_battlefield("Goblin Chainwhirler").is_empty());
    // Of two that take as much off, one without a mana ability.
    for creatures in [
        ["Palladium Myr", "Trained Armodon"],
        ["Trained Armodon", "Palladium Myr"],
    ] {
        let mine = times(4, "Island", &creatures);
        let (mut t, fiend) = to_cast(&mine, &[], "Elder Deep-Fiend", &EMERGE);
        t.cast(P0, fiend).method(EMERGE).go();
        assert!(
            t.named_on_battlefield("Trained Armodon").is_empty(),
            "{creatures:?}"
        );
    }
    // Elder Deep-Fiend, emerge {5}{U}{U}: Phyrexian Altar can't sacrifice the Rhox too.
    for (more, payable) in [(&[][..], false), (&["Memnite"], true)] {
        let mine = [&["Island", "Phyrexian Altar", "Rhox"], more].concat();
        let (t, fiend) = to_cast(&mine, &[], "Elder Deep-Fiend", &EMERGE);
        assert_eq!(castable(t, fiend, &EMERGE), payable, "{mine:?}");
    }
}

#[test]
fn a_permanent_that_leaves_a_cost_that_cant_be_paid_isnt_offered() {
    cr!("702.119c", "702.180b", "601.2b", "601.2h", "734.1");
    interp!("unaffordable-choices-arent-offered");
    let creatures = ["Memnite", "Grizzly Bears", "Hill Giant", "Rhox"];
    for (spell, method, islands, offered, least) in [
        // Emerge {5}{U}{U}.
        (
            "Elder Deep-Fiend",
            EMERGE,
            3,
            &["Hill Giant", "Rhox"][..],
            1,
        ),
        ("Elder Deep-Fiend", EMERGE, 7, &creatures, 1),
        // Harmonize {5}{U}: without a creature too with enough mana.
        ("Unending Whisper", HARMONIZE, 3, &["Hill Giant", "Rhox"], 1),
        ("Unending Whisper", HARMONIZE, 6, &creatures, 0),
    ] {
        let mine = times(islands, "Island", &creatures);
        let (mut t, card) = to_cast(&mine, &[], spell, &method);
        t.cast(P0, card).method(method.clone()).go();
        let asked = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::ChooseEntities {
                prompt,
                candidates,
                min,
                ..
            } if prompt.contains("emerge") || prompt.contains("harmonize") => {
                Some((candidates, min))
            }
            _ => None,
        });
        let (candidates, min) = asked.expect("asked for a creature");
        let name = |e: &Entity| t.g.obj(e.object().unwrap()).chars.name.to_string();
        let candidates: Vec<String> = candidates.iter().map(name).collect();
        assert_eq!(
            (candidates, min),
            (offered.iter().map(|n| n.to_string()).collect(), least)
        );
    }
    // Another answer is only an illegal casting.
    let mine = times(3, "Island", &creatures);
    let (mut t, fiend) = to_cast(&mine, &[], "Elder Deep-Fiend", &EMERGE);
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    t.answer_choose(P0, &[obj(bears)]);
    assert!(t.cast(P0, fiend).method(EMERGE).try_go().is_err());
    assert!(t.on_battlefield(bears) && t.zone(fiend) == Zone::Hand(P0));
}

#[test]
fn a_cost_is_offered_as_often_as_the_chosen_permanent_leaves_it_payable() {
    cr!("601.2b", "601.2f", "702.119a", "702.119c", "118.8");
    interp!("unaffordable-choices-arent-offered");
    // Chorus of the Conclave ({4}{G}{G}{W}{W}): "As an additional cost to cast creature spells, you
    // may pay any amount of mana. If you do, that creature enters with that many additional +1/+1
    // counters on it." Of emerge's {5}{U}{U} and that, the Chorus' sacrifice takes {8} off, the
    // Rhox's {6}.
    for (islands, by_chorus, by_rhox) in [(3, 4, 2), (5, 6, 4)] {
        let mine = times(islands, "Island", &["Chorus of the Conclave", "Rhox"]);
        let (mut t, fiend) = to_cast(&mine, &[], "Elder Deep-Fiend", &EMERGE);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(by_chorus));
        t.cast(P0, fiend).method(EMERGE).go();
        let most: Vec<_> = offers(&t).into_iter().map(|(_, max)| max).collect();
        assert_eq!(most, [Some(by_chorus as u32)], "{islands} Islands");
        assert_eq!(untapped_lands(&t, P0), 0);
        assert!(t.named_on_battlefield("Chorus of the Conclave").is_empty());
        // One less than the Rhox allows leaves both to choose from.
        let (mut t, fiend) = to_cast(&mine, &[], "Elder Deep-Fiend", &EMERGE);
        let rhox = t.named_on_battlefield("Rhox")[0];
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(by_rhox - 1));
        t.answer_choose(P0, &[obj(rhox)]);
        t.cast(P0, fiend).method(EMERGE).go();
        assert_eq!(untapped_lands(&t, P0), 1, "{islands} Islands");
        assert!(!t.on_battlefield(rhox));
    }
}

#[test]
fn the_permanent_to_be_sacrificed_is_there_as_mana_abilities_are_activated() {
    cr!("702.48b", "702.119c", "601.2f", "601.2g", "601.2h");
    ruling!(
        "Elder Deep-Fiend",
        "Its abilities may affect the spell’s cost, be activated to generate mana, and so on."
    );
    for (spell, method, payable, unpayable) in [
        // {7}{R}{R} less {4}, three of it paid with the Dynamo's {C}{C}{C}.
        (
            "Blast-Furnace Hellkite",
            OFFERING,
            &["Mountain", "Mountain", "Thran Dynamo"][..],
            &["Mountain", "Thran Dynamo"][..],
        ),
        // {6}{G}{G} less {1}{G}, and the Sustainer makes {G}.
        (
            "Patron of the Orochi",
            OFFERING,
            &[
                "Forest",
                "Forest",
                "Forest",
                "Forest",
                "Forest",
                "Orochi Sustainer",
            ],
            &["Forest", "Forest", "Forest", "Forest", "Orochi Sustainer"],
        ),
        // {5}{U}{U} less {3}, two of it paid with the Myr's {C}{C}.
        (
            "Elder Deep-Fiend",
            EMERGE,
            &["Island", "Island", "Palladium Myr"],
            &["Island", "Palladium Myr"],
        ),
        // Herald of Kozilek ({1}{U}{R}): "Colorless spells you cast cost {1} less to cast."
        (
            "Elder Deep-Fiend",
            EMERGE,
            &["Island", "Island", "Island", "Herald of Kozilek"],
            &["Island", "Island", "Herald of Kozilek"],
        ),
    ] {
        for (mine, payable) in [(payable, true), (unpayable, false)] {
            let (t, card) = to_cast(mine, &[], spell, &method);
            assert_eq!(castable(t, card, &method), payable, "{spell}: {mine:?}");
        }
        let (mut t, card) = to_cast(payable, &[], spell, &method);
        let gone = t.named_on_battlefield(payable[payable.len() - 1])[0];
        t.cast(P0, card).method(method).go();
        assert!(!t.on_battlefield(gone) && untapped_lands(&t, P0) == 0);
    }
}

#[test]
fn what_cant_be_sacrificed_to_cast_spells_isnt_chosen_for_one() {
    cr!("601.2h", "118.3", "702.48a", "702.119a", "702.180a");
    ruling!(
        "Angel of Jubilation",
        "or sacrifice a creature (as Fling does), that spell or ability can’t be cast or activated."
    );
    ruling!(
        "Yasharn, Implacable Earth",
        "or sacrifice a permanent (such as Kazuul’s Fury or Spare Supplies), that spell or ability can’t be cast or activated."
    );
    // "Players can't pay life or sacrifice creatures [nonland permanents] to cast spells or
    // activate abilities."
    let [none, angel, yasharn] = [
        "Hill Giant",
        "Angel of Jubilation",
        "Yasharn, Implacable Earth",
    ];
    for (spell, method, mine, castable_under) in [
        (
            "Patron of the Moon",
            OFFERING,
            times(6, "Island", &["Meloku the Clouded Mirror"]),
            &[none][..],
        ),
        (
            "Elder Deep-Fiend",
            EMERGE,
            times(6, "Island", &["Rhox"]),
            &[none],
        ),
        (
            "Blast-Furnace Hellkite",
            OFFERING,
            times(8, "Mountain", &["Mind Stone"]),
            &[none, angel],
        ),
        (
            "Unending Whisper",
            HARMONIZE,
            times(1, "Island", &["Rhox"]),
            &[none, angel, yasharn],
        ),
    ] {
        for other in [none, angel, yasharn] {
            let (t, card) = to_cast(&mine, &[other], spell, &method);
            let castable = castable(t, card, &method);
            assert_eq!(
                castable,
                castable_under.contains(&other),
                "{spell}, {other}"
            );
        }
    }
}

#[test]
fn a_creature_tapped_as_the_costs_are_paid_isnt_taken_for_mana() {
    cr!("702.180b", "601.2g", "601.2h", "605.3a", "118.3");
    // Nature's Rhythm, harmonize {X}{G}{G}{G}{G} with Rhox (5/5): Ashnod's Altar sacrifices the
    // Bears and the Prospector for {C}{C} each, but not the Rhox.
    let mine = [
        "Rhox",
        "Grizzly Bears",
        "Skirk Prospector",
        "Ashnod's Altar",
    ];
    let mine = times(4, "Forest", &mine);
    let (mut t, rhythm) = to_cast(&mine, &[], "Nature's Rhythm", &HARMONIZE);
    let rhythm = t.cast(P0, rhythm).method(HARMONIZE).go();
    let x = (offered_x_max(&t, P0), x_of(&t, rhythm));
    assert_eq!(x, (Some(9), Some(9)));
    let rhox = t.named_on_battlefield("Rhox")[0];
    assert!(t.obj(rhox).tapped);
    // Unending Whisper, harmonize {5}{U}, the Bears tapped for {2} of it: Springleaf Drum taps the
    // Memnite and Ashnod's Altar sacrifices it, whichever of the creatures came first.
    for creatures in [["Grizzly Bears", "Memnite"], ["Memnite", "Grizzly Bears"]] {
        let mine = ["Springleaf Drum", "Ashnod's Altar"];
        let mine = [&times(1, "Island", &mine)[..], &creatures].concat();
        let (mut t, whisper) = to_cast(&mine, &[], "Unending Whisper", &HARMONIZE);
        assert!(can_cast(&mut t, P0, whisper, HARMONIZE), "{creatures:?}");
        t.cast(P0, whisper).method(HARMONIZE).go();
        assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
        assert!(t.named_on_battlefield("Memnite").is_empty());
    }
    // So too with twenty creatures and two Altars, found in time: all but the Rhox make {C}{C}.
    let mut mine = times(4, "Forest", &["Phyrexian Altar", "Ashnod's Altar", "Rhox"]);
    for name in [
        "Grizzly Bears",
        "Skirk Prospector",
        "Llanowar Elves",
        "Memnite",
    ] {
        mine.extend([name; 5]);
    }
    let (mut t, rhythm) = to_cast(&mine, &[], "Nature's Rhythm", &HARMONIZE);
    let from = Instant::now();
    assert!(can_cast(&mut t, P0, rhythm, HARMONIZE));
    let listed = from.elapsed();
    let rhythm = t.cast(P0, rhythm).method(HARMONIZE).go();
    let all = from.elapsed();
    // (The Elves make {G} each before they're sacrificed.)
    assert_eq!(x_of(&t, rhythm), Some(5 + 40 + 5));
    assert!(listed < Duration::from_secs(1), "listed in {listed:?}");
    assert!(all < Duration::from_secs(20), "cast in {all:?}");
}

#[test]
fn x_counts_what_mana_abilities_that_cost_mana_make_beyond_that() {
    cr!("107.3a", "601.2b", "601.2g", "605.3a", "602.2b");
    interp!("default-numbers");
    // Blaze ({X}{R}).
    for (mine, most) in [
        (times(3, "Mountain", &["Izzet Signet", "Izzet Signet"]), 4),
        (
            times(
                3,
                "Mountain",
                &["Izzet Signet", "Boros Signet", "Rakdos Signet"],
            ),
            5,
        ),
        // (A Signet needs mana to make some.)
        (vec!["Mountain", "Izzet Signet"], 1),
        // "{2}, {T}: Choose a color. Add an amount of mana of that color equal to your devotion
        // to that color." {R}{R}{R} and {R/G}{R/G}{R/G}.
        (
            times(
                5,
                "Mountain",
                &[
                    "Nykthos, Shrine to Nyx",
                    "Goblin Chainwhirler",
                    "Boggart Ram-Gang",
                ],
            ),
            8,
        ),
        // "{2}, {T}: Add {B} for each Swamp you control."
        (
            times(6, "Swamp", &["Mountain", "Mountain", "Cabal Coffers"]),
            11,
        ),
    ] {
        let (mut t, blaze) = with_spell(&mine, &[], &[], "Blaze");
        let blaze = t.cast(P0, blaze).target(P1).go();
        let x = (offered_x_max(&t, P0), x_of(&t, blaze));
        assert_eq!(x, (Some(most), Some(most as i32)), "{mine:?}");
    }
    // Helix Pinnacle: "{X}: Put X tower counters on this enchantment."
    let mut t = main_phase();
    for name in times(3, "Mountain", &["Izzet Signet", "Boros Signet"]) {
        t.battlefield(P0, name);
    }
    let pinnacle = t.battlefield(P0, "Helix Pinnacle");
    t.answer(P0, DecisionKind::X, Answer::Number(5));
    t.activate(P0, pinnacle, 0, &[]).unwrap();
    assert_eq!(offered_x_max(&t, P0), Some(5));
    t.resolve_all();
    assert_eq!(t.counters(pinnacle, "tower"), 5);
    // Selvala, Heart of the Wilds: "{G}, {T}: Add X mana in any combination of colors, where X is
    // the greatest power among creatures you control." Without {G} it makes none. (Celestial Dawn:
    // "You may spend white mana as though it were mana of any color.")
    for (land, most) in [("Forest", 7), ("Island", 3), ("Celestial Dawn", 6)] {
        let mut t = main_phase();
        let selvala = ["Selvala, Heart of the Wilds", "Rhox", land];
        for name in times(2, "Island", &selvala) {
            t.battlefield(P0, name);
        }
        let pinnacle = t.battlefield(P0, "Helix Pinnacle");
        t.answer(P0, DecisionKind::X, Answer::Number(most));
        t.activate(P0, pinnacle, 0, &[]).unwrap();
        assert_eq!(offered_x_max(&t, P0), Some(most), "{land}");
        t.resolve_all();
        assert_eq!(t.counters(pinnacle, "tower") as i64, most, "{land}");
    }
    // Cabal Coffers counts tapped Swamps too, but its {2} must be there to pay.
    for (untapped, most) in [(1, 1), (2, 5)] {
        let mut t = main_phase();
        t.battlefield(P0, "Cabal Coffers");
        for k in 0..5 {
            let swamp = t.battlefield(P0, "Swamp");
            t.g.obj_mut(swamp).tapped = k >= untapped;
        }
        let pinnacle = t.battlefield(P0, "Helix Pinnacle");
        t.answer(P0, DecisionKind::X, Answer::Number(most));
        t.activate(P0, pinnacle, 0, &[]).unwrap();
        assert_eq!(offered_x_max(&t, P0), Some(most), "{untapped} untapped");
        t.resolve_all();
        assert_eq!(t.counters(pinnacle, "tower") as i64, most);
    }
}

#[test]
fn an_amount_paid_on_resolution_counts_what_signets_make() {
    cr!("107.3", "608.2d", "605.3a", "118.12");
    interp!("default-numbers");
    // Decree of Justice: "When you cycle this card, you may pay {X}. If you do, create X 1/1 white
    // Soldier creature tokens." Three Plains and two Signets are left once it's cycled.
    let mut t = main_phase();
    for name in times(6, "Plains", &["Izzet Signet", "Boros Signet"]) {
        t.battlefield(P0, name);
    }
    let decree = t.hand(P0, "Decree of Justice");
    t.answer(P0, DecisionKind::X, Answer::Number(5));
    t.answer_yes(P0, true);
    t.activate(P0, decree, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(offered_x_max(&t, P0), Some(5), "{}", t.dump_log());
    let soldiers = t.g.permanents().filter(|o| o.is_token()).count();
    assert_eq!(soldiers, 5, "{}", t.dump_log());
    // Minds Aglow ({U}): "Starting with you, each player may pay any amount of mana. Each player
    // draws X cards, where X is the total amount of mana paid this way."
    let mine = times(4, "Island", &["Izzet Signet", "Boros Signet"]);
    let (mut t, aglow) = with_spell(&mine, &[], &[], "Minds Aglow");
    t.answer(P0, DecisionKind::X, Answer::Number(5));
    let hand = t.hand_size(P1);
    t.cast(P0, aglow).go();
    t.resolve_all();
    assert_eq!(offered_x_max(&t, P0), Some(5), "{}", t.dump_log());
    assert_eq!(t.hand_size(P1), hand + 5, "{}", t.dump_log());
}

#[test]
fn a_cards_mana_cost_can_be_paid_with_mana_spent_as_any_color() {
    cr!("118.3", "118.12a", "602.2b", "609.4b");
    ruling!(
        "Mycosynth Lattice",
        "third ability lets players spend even colorless mana as though it had a color."
    );
    // Flash: "You may put a creature card from your hand onto the battlefield. If you do, sacrifice
    // it unless you pay its mana cost reduced by {2}." Grizzly Bears' {1}{G} is {G} then.
    for (lattice, kept) in [(true, true), (false, false)] {
        let mine = times(3, "Island", &["Mycosynth Lattice"][..usize::from(lattice)]);
        let (mut t, flash) = with_spell(&mine, &[], &["Grizzly Bears"], "Flash");
        let bears = t.hand(P0, "Grizzly Bears");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &objects(&[bears]));
        t.answer_yes(P0, true);
        t.cast(P0, flash).go();
        t.resolve_all();
        let there = t.on_battlefield(t.g.current(bears));
        assert_eq!(there, kept, "{}", t.dump_log());
    }
    // Back from the Brink: "Exile a creature card from your graveyard and pay its mana cost: Create
    // a token that's a copy of that card."
    for (other, usable) in [("Mycosynth Lattice", true), ("Ornithopter", false)] {
        let mut t = main_phase();
        for name in times(2, "Island", &["Back from the Brink", other]) {
            t.battlefield(P0, name);
        }
        t.graveyard(P0, "Grizzly Bears");
        let brink = t.named_on_battlefield("Back from the Brink")[0];
        let listed =
            t.g.legal_actions(P0)
                .into_iter()
                .any(|a| matches!(a, Action::Activate { source, .. } if source == brink));
        assert_eq!(listed, usable, "{other}");
        assert_eq!(t.activate(P0, brink, 0, &[]).is_ok(), usable, "{other}");
        t.resolve_all();
        let bears = t.named_on_battlefield("Grizzly Bears").len();
        assert_eq!(bears, usize::from(usable), "{}", t.dump_log());
    }
}

#[test]
fn a_permanents_own_mana_can_pay_its_mana_cost_to_keep_it() {
    cr!("118.12a", "605.3a", "601.2g");
    // Pendrell Flux: "Enchanted creature has 'At the beginning of your upkeep, sacrifice this
    // creature unless you pay its mana cost.'" Disruption Aura has the same for an artifact.
    let boards = [
        ("Pendrell Flux", "Llanowar Elves", true),
        ("Pendrell Flux", "Boreal Druid", false),
        ("Disruption Aura", "Sol Ring", true),
        ("Disruption Aura", "Worn Powerstone", false),
    ];
    for (aura, name, kept) in boards {
        supported(aura);
        supported(name);
        let mut t = TestGame::new(2);
        let enchanted = t.battlefield(P0, name);
        let aura = t.battlefield(P1, aura);
        assert!(t.g.attach(aura, obj(enchanted)));
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(
            t.on_battlefield(enchanted),
            kept,
            "{name}: {}",
            t.dump_log()
        );
        assert!(
            !kept || t.g.obj(enchanted).tapped,
            "{name}: {}",
            t.dump_log()
        );
    }
}

#[test]
fn mana_spent_as_any_color_could_pay_for_a_spell_cast_if_able() {
    cr!("601.2g", "609.4b", "702.33a");
    interp!("cast-if-able-mana-abilities-default");
    ruling!(
        "Wild Evocation",
        "Or the player may choose to activate no mana abilities, thus making the card impossible to cast because the additional mana can't be paid."
    );
    // Kavu Titan ("Kicker {2}{G}") revealed to Wild Evocation, kicked, with Chromatic Orrery ("You
    // may spend mana as though it were mana of any color." "{T}: Add {C}{C}{C}{C}{C}.").
    for tapping in [true, false] {
        let mut t = TestGame::new(2);
        for name in ["Wild Evocation", "Chromatic Orrery"] {
            supported(name);
            t.battlefield(P0, name);
        }
        t.hand(P0, "Kavu Titan");
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer_yes(P0, tapping);
        t.resolve_all();
        let asked = t.asked().iter().any(|(_, d)| {
            matches!(d, Decision::YesNo { prompt, .. } if prompt.contains("Activate mana abilities"))
        });
        assert!(asked, "{}", t.dump_log());
        let titan = t.named_on_battlefield("Kavu Titan")[0];
        assert_eq!(t.pt(titan), if tapping { (5, 5) } else { (2, 2) });
        let orrery = t.named_on_battlefield("Chromatic Orrery")[0];
        assert_eq!(t.g.obj(orrery).tapped, tapping, "{}", t.dump_log());
    }
}

#[test]
fn what_a_costs_actions_are_done_to_isnt_taken_for_its_mana() {
    cr!("601.2g", "601.2h", "118.3", "701.4a", "701.68b");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    ruling!(
        "Lethal Sting",
        "can’t put any -1/-1 counters on any creature you control, you can’t cast Lethal Sting."
    );
    let pet = "Blood Pet"; // "Sacrifice this creature: Add {B}."
    let prospector = "Skirk Prospector"; // "Sacrifice a Goblin: Add {R}."
    let automaton = "Universal Automaton"; // a changeling
    for (spell, mine, hand, payable) in [
        // {3}{R}{R} and "blight X".
        (
            "Soul Immolation",
            times(2, "Mountain", &["Ancient Tomb", "Ancient Tomb", pet]),
            &[][..],
            true,
        ),
        ("Soul Immolation", times(4, "Mountain", &[pet]), &[], false),
        // {2}{B} and "put a -1/-1 counter on a creature you control".
        (
            "Lethal Sting",
            times(2, "Swamp", &[pet, "Krark-Clan Ironworks"]),
            &[],
            true,
        ),
        ("Lethal Sting", times(2, "Swamp", &[pet]), &[], false),
        // (Melira's Keepers: "This creature can't have counters put on it.")
        (
            "Lethal Sting",
            times(
                2,
                "Swamp",
                &["Melira's Keepers", pet, "Krark-Clan Ironworks"],
            ),
            &[],
            true,
        ),
        (
            "Lethal Sting",
            times(2, "Swamp", &["Melira's Keepers", pet]),
            &[],
            false,
        ),
        // {3}{G} and "behold an Elf and exile it".
        (
            "Champions of the Perfect",
            times(3, "Forest", &[prospector, automaton]),
            &[],
            true,
        ),
        (
            "Champions of the Perfect",
            times(2, "Forest", &[prospector, automaton]),
            &[],
            false,
        ),
        // {1}{G} and "choose a creature you control or reveal a creature card from your hand"
        // (Skirge Familiar: "Discard a card: Add {B}.").
        (
            "Monstrous Emergence",
            vec!["Forest", "Phyrexian Altar", "Memnite", "Memnite"],
            &[],
            true,
        ),
        (
            "Monstrous Emergence",
            vec!["Forest", "Phyrexian Altar", "Memnite"],
            &[],
            false,
        ),
    ] {
        let (t, card) = with_spell(&mine, &["Hill Giant"], hand, spell);
        let castable = castable(t, card, &CastMethod::Normal);
        assert_eq!(castable, payable, "{spell}: {mine:?}");
    }
    // {B} and "behold a Dragon or pay {1}": the Island is discarded for {B}, not the Dragon.
    let hand = ["Shivan Dragon", "Island"];
    let (mut t, exhale) = with_spell(
        &["Skirge Familiar"],
        &["Hill Giant"],
        &hand,
        "Caustic Exhale",
    );
    let giant = t.named_on_battlefield("Hill Giant")[0];
    t.cast(P0, exhale).target(giant).go();
    let left: Vec<_> =
        t.g.player(P0)
            .hand
            .iter()
            .map(|c| t.g.obj(*c).chars.name.clone())
            .collect();
    assert_eq!(left, ["Shivan Dragon"], "{}", t.dump_log());
    // "{B}, Remove X +1/+1 counters from among creatures you control: Target creature gets -X/-X
    // until end of turn."
    for (on_bears, on_giant, x, payable) in [
        (2, 0, 2, true),
        (0, 2, 2, true),
        (1, 1, 2, false),
        (1, 1, 1, true),
    ] {
        let mut t = main_phase();
        supported("Retribution of the Ancients");
        let retribution = t.battlefield(P0, "Retribution of the Ancients");
        t.battlefield(P0, "Phyrexian Altar"); // "Sacrifice a creature: Add one mana of any color."
        let mine = ["Grizzly Bears", "Hill Giant"].map(|name| t.battlefield(P0, name));
        for (creature, n) in mine.into_iter().zip([on_bears, on_giant]) {
            t.g.add_counters(obj(creature), types::counters::PLUS1, n, None);
        }
        let target = t.battlefield(P1, "Ancient Brontodon");
        t.settle();
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        let done = t.activate(P0, retribution, 0, &[obj(target)]);
        assert_eq!(
            done.is_ok(),
            payable,
            "{on_bears}, {on_giant}: {done:?}\n{}",
            t.dump_log()
        );
        t.resolve_all();
        let size = 9 - if payable { x as i32 } else { 0 };
        assert_eq!(t.pt(target), (size, size), "{}", t.dump_log());
    }
}

#[test]
fn the_permanent_a_cost_removes_counters_from_isnt_taken_for_its_mana() {
    cr!("601.2g", "602.2b", "118.3", "107.3a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // "{2}, {T}, Remove X counters from an artifact or creature you control: Choose one. • Put X
    // charge counters on target artifact. ...", with Ashnod's Altar ("Sacrifice a creature: Add
    // {C}{C}.").
    for (others, most) in [(&["Memnite"][..], 2), (&[], 0)] {
        supported("Moxite Refinery");
        let mut t = main_phase();
        let refinery = t.battlefield(P0, "Moxite Refinery");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.add_counters(obj(bears), types::counters::PLUS1, 2, None);
        for name in ["Ashnod's Altar"].iter().chain(others) {
            t.battlefield(P0, name);
        }
        let ring = t.battlefield(P1, "Sol Ring");
        t.settle();
        t.answer(P0, DecisionKind::X, Answer::Number(most));
        let done = t.activate(P0, refinery, 0, &[obj(ring)]);
        assert!(done.is_ok(), "{done:?}\n{}", t.dump_log());
        assert_eq!(offered_x_max(&t, P0), Some(most));
        t.resolve_all();
        assert_eq!(t.counters(ring, "charge"), most as u32);
        assert_eq!(t.on_battlefield(bears), most > 0, "{}", t.dump_log());
    }
    // "{1}{R}, Remove a time counter from a permanent you control or suspended card you own: This
    // creature gets +2/+0 until end of turn."
    supported("Rift Elemental");
    supported("Keldon Marauders");
    let mut t = main_phase();
    let marauders = t.battlefield(P0, "Keldon Marauders");
    t.g.add_counters(obj(marauders), "time", 2, None);
    for name in ["Memnite", "Phyrexian Altar", "Mountain"] {
        t.battlefield(P0, name);
    }
    let elemental = t.battlefield(P0, "Rift Elemental");
    t.settle();
    let done = t.activate(P0, elemental, 0, &[]);
    assert!(done.is_ok(), "{done:?}\n{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.counters(marauders, "time"), 1, "{}", t.dump_log());
    assert_eq!(t.pt(elemental), (3, 1), "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Memnite"), "{}", t.dump_log());
}

/// Activates the ability of P0's `source` whose cost has other parts than mana, if P0 could,
/// with `mine` on the battlefield and `cards` in P0's graveyard.
fn activated(source: &str, mine: &[&str], cards: &[&str]) -> (TestGame, bool) {
    supported(source);
    let mut t = main_phase();
    for name in mine {
        t.battlefield(P0, name);
    }
    for name in cards {
        t.graveyard(P0, name);
    }
    let source = t.battlefield(P0, source);
    t.settle();
    t.g.recompute();
    let ability = t.g.obj(source).chars.abilities.iter().find_map(|a| {
        let AbilityKind::Activated(act) = &a.kind else {
            return None;
        };
        let asks = act.cost.mana.is_some() && !act.cost.parts.is_empty();
        (asks && !act.is_mana_ability).then_some(a.uid)
    });
    let ability = ability.expect("an ability with such a cost");
    let action = Action::Activate { source, ability };
    let listed = t.g.legal_actions(P0).contains(&action);
    let done = t.g.activate_ability(P0, source, ability);
    assert_eq!(done.is_ok(), listed, "{done:?}\n{}", t.dump_log());
    t.resolve_all();
    (t, listed)
}

#[test]
fn what_a_cost_exiles_as_evidence_or_forages_isnt_taken_for_its_mana() {
    cr!("701.59a", "701.59b", "701.61a", "601.2g", "602.2b", "118.3");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // "{3}{G}, {T}, Collect evidence 4", with Molt Tender's "{T}, Exile a card from your graveyard:
    // Add one mana of any color."
    let (bears, giant) = ("Grizzly Bears", "Hill Giant"); // mana values 2 and 4
    for (cards, payable) in [
        (&[giant, bears][..], true),
        (&[giant], false),
        (&[bears, bears], false),
        (&[bears, bears, bears], true),
    ] {
        let mine = times(3, "Forest", &["Molt Tender"]);
        let (t, done) = activated("Hedge Whisperer", &mine, cards);
        assert_eq!(done, payable, "{cards:?}: {}", t.dump_log());
    }
    // An optional one: {3}{G}, {2} less if evidence 6 was collected (the Dragon's).
    let mine = ["Forest", "Molt Tender", "Hill Giant"];
    let (mut t, bite) = with_spell(&mine, &["Grizzly Bears"], &[], "Bite Down on Crime");
    let mine = t.named_on_battlefield("Hill Giant")[0];
    let theirs = t.named_on_battlefield("Grizzly Bears")[0];
    for name in ["Shivan Dragon", "Memnite"] {
        t.graveyard(P0, name);
    }
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.cast(P0, bite).targets(&[obj(mine), obj(theirs)]).go();
    assert!(t.g.player(P0).graveyard.is_empty(), "{}", t.dump_log());
    // "{2}, Forage", with Krark-Clan Ironworks' "Sacrifice an artifact: Add {C}{C}.": the
    // Gingerbrute, a Food, isn't that artifact.
    let mine = ["Gingerbrute", "Krark-Clan Ironworks", "Memnite"];
    let (t, done) = activated("Camellia, the Seedmiser", &mine, &[]);
    assert!(done, "{}", t.dump_log());
    let left: usize = mine.iter().map(|n| t.named_on_battlefield(n).len()).sum();
    assert_eq!(left, 1, "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Gingerbrute"));
}

#[test]
fn a_food_that_cant_be_sacrificed_for_a_cost_isnt_foraged_with() {
    cr!("701.61a", "118.3", "601.2h", "602.2b");
    ruling!(
        "Yasharn, Implacable Earth",
        "or sacrifice a permanent (such as Kazuul’s Fury or Spare Supplies), that spell or ability can’t be cast or activated."
    );
    ruling!(
        "Yasharn, Implacable Earth",
        "Other things may still cause players to pay life or sacrifice creatures, such as a resolving spell or ability."
    );
    // "Players can't pay life or sacrifice nonland permanents to cast spells or activate abilities."
    let mine = [
        "Forest",
        "Forest",
        "Gingerbrute",
        "Yasharn, Implacable Earth",
    ];
    let camellia = "Camellia, the Seedmiser"; // "{2}, Forage"
    assert!(activated(camellia, &mine[..3], &[]).1);
    assert!(!activated(camellia, &mine, &[]).1);
    let (t, done) = activated(camellia, &mine, &["Shock", "Memnite", "Island"]);
    assert!(done, "{}", t.dump_log());
    assert_eq!(t.named_on_battlefield("Gingerbrute").len(), 1);
    assert!(t.g.player(P0).graveyard.is_empty());
    // Bushy Bodyguard: "When this creature enters, you may forage. If you do, put two +1/+1
    // counters on it."
    supported("Bushy Bodyguard");
    let mut t = main_phase();
    for name in mine {
        t.battlefield(P0, name);
    }
    t.answer_yes(P0, true);
    let bodyguard = t.enter(P0, "Bushy Bodyguard");
    t.resolve_all();
    assert_eq!(t.pt(bodyguard), (4, 3), "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Gingerbrute"));
}

#[test]
fn a_waterbend_cost_is_paid_together_with_the_spells_mana() {
    cr!("701.67a", "701.67b", "601.2b", "601.2f", "601.2g", "601.2h", "118.3", "119.4");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    interp!("default-cost-helpers");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Spirit Water Revival",
        "that artifact or creature won't be on the battlefield when you pay the spell's costs, so you won't be able to tap it for waterbend."
    );
    let waterbend = (String::from("waterbend"), None);
    // {1}{U}{U}, and "you may waterbend {6}": three lands make four mana, and the four artifacts
    // and creatures are tapped or, creatures only, sacrificed to Thermopod for {R}. That's eight of
    // nine, also with Ancient Tomb's mana in the pool already. With a Memnite, it's nine.
    let mine = [
        "Island",
        "Island",
        "Ancient Tomb",
        "Thermopod",
        "White Knight",
        "Treasure Map",
        "Vampire Nighthawk",
        "Memnite",
    ];
    for tomb_first in [false, true] {
        for (mine, payable) in [(&mine[..7], false), (&mine[..], true)] {
            let (mut t, revival) = with_spell(mine, &[], &[], "Spirit Water Revival");
            if tomb_first {
                let tomb = t.named_on_battlefield("Ancient Tomb")[0];
                tap_for_mana(&mut t, P0, tomb);
            }
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
            t.cast(P0, revival).go();
            assert_eq!(offers(&t).contains(&waterbend), payable, "{mine:?}");
            let left = t.g.permanents().filter(|o| o.controller == P0 && !o.tapped);
            let left = left.count() + pool_total(&t, P0);
            assert_eq!(left == 0, payable, "{}", t.dump_log());
        }
    }
    // {1}{B}{B}, and "you may waterbend {4}", at 3 life: the Confluences' life is paid before
    // Ancient Tomb's damage. At 2 life, only two of them can be activated.
    let mine = [
        &times(3, "Mana Confluence", &["Ancient Tomb"])[..],
        &["Swamp"; 2],
    ]
    .concat();
    for (life, payable) in [(3, true), (2, false)] {
        let (mut t, bending) = with_spell(&mine, &[], &[], "Ruinous Waterbending");
        t.g.players[0].life = life;
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(payable));
        t.cast(P0, bending).go();
        assert_eq!(offers(&t).contains(&waterbend), payable, "{life} life");
        assert_eq!(untapped_lands(&t, P0) == 0, payable, "{}", t.dump_log());
    }
    // {U}{U} and waterbend {5}: the Memnite chosen for it isn't tapped for Springleaf Drum's mana.
    let mine = times(
        5,
        "Island",
        &["Springleaf Drum", "Memnite", "Grizzly Bears"],
    );
    let (mut t, whip) = with_spell(&mine, &[], &[], "Water Whip");
    let memnite = t.named_on_battlefield("Memnite")[0];
    t.answer_choose(P0, &[obj(memnite)]);
    t.cast(P0, whip).go();
    let untapped = |o: &&object::GameObject| o.controller == P0 && !o.tapped;
    assert_eq!(t.g.permanents().filter(untapped).count(), 0);
}

#[test]
fn mana_for_a_waterbend_cost_is_spent_on_the_spell() {
    cr!("701.67b", "601.2f", "601.2h", "106.6");
    ruling!(
        "Water Whip",
        "you may tap an untapped artifact or creature you control rather than pay one generic mana in that total cost"
    );
    // {U}{U} and "As an additional cost to cast this spell, waterbend {5}": Tablet of Discovery's
    // "{T}: Add {R}{R}. Spend this mana only to cast instant and sorcery spells." pays for two.
    let mine = times(5, "Island", &["Tablet of Discovery"]);
    assert!(!listed(&mine[1..], &[], &[], "Water Whip"));
    let (mut t, whip) = with_spell(&mine, &[], &[], "Water Whip");
    t.cast(P0, whip).go();
    assert_eq!(untapped_lands(&t, P0), 0);
    // {3}{U/B} and "you may waterbend {2}": none of that {R}{R} pays for a creature spell, so all
    // six permanents pay {1} or {B} each, and the half isn't {U}, for which Springleaf Drum would
    // tap the Memnite.
    supported("Katara, Seeking Revenge");
    let mine = [
        "Swamp",
        "Swamp",
        "Swamp",
        "Springleaf Drum",
        "Memnite",
        "Tablet of Discovery",
    ];
    let (mut t, katara) = with_spell(&mine, &[], &[], "Katara, Seeking Revenge");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.cast(P0, katara).go();
    assert!(t.g.permanents().all(|o| o.controller != P0 || o.tapped));
    // Aberrant Manawurm: "Whenever you cast an instant or sorcery spell, this creature gets +X/+0
    // until end of turn, where X is the amount of mana spent to cast that spell." It's tapped
    // rather than one mana paid, or not.
    supported("Aberrant Manawurm");
    for (tapped, power) in [(true, 2 + 6), (false, 2 + 7)] {
        let mine = times(7, "Island", &["Aberrant Manawurm"]);
        let (mut t, whip) = with_spell(&mine, &[], &[], "Water Whip");
        let wurm = t.named_on_battlefield("Aberrant Manawurm")[0];
        t.answer_choose(P0, &[obj(wurm)][..usize::from(tapped)]);
        t.cast(P0, whip).go();
        t.resolve();
        assert_eq!(t.pt(wurm), (power, 5), "{}", t.dump_log());
        assert_eq!(t.g.obj(wurm).tapped, tapped);
        assert_eq!(untapped_lands(&t, P0), usize::from(tapped));
    }
}

#[test]
fn a_creature_tapped_for_its_own_ability_isnt_tapped_for_waterbend() {
    cr!("701.67a", "118.3", "602.2b");
    // "Waterbend {3}, {T}: Tap target creature an opponent controls."
    supported("North Pole Patrol");
    for (more, payable) in [(&[][..], false), (&["Memnite"], true), (&["Island"], true)] {
        let mut t = main_phase();
        let patrol = t.battlefield(P0, "North Pole Patrol");
        for name in ["Island", "Island"].iter().chain(more) {
            t.battlefield(P0, name);
        }
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.settle();
        let done = t.activate(P0, patrol, 1, &[obj(bears)]);
        assert_eq!(done.is_ok(), payable, "{more:?}: {done:?}");
        // Only the Memnite could be tapped for it.
        let asked = |(_, d): &(PlayerId, Decision)| match d {
            Decision::ChooseEntities { candidates, .. } => candidates.len() == 1,
            _ => false,
        };
        assert_eq!(t.asked().iter().any(asked), more == ["Memnite"]);
        t.resolve_all();
        assert_eq!(t.g.obj(bears).tapped, payable);
    }
}

#[test]
fn the_greatest_x_of_a_waterbend_cost_is_found_fast() {
    cr!("701.67a", "107.3a", "601.2b", "601.2g", "601.2h", "602.2b");
    interp!("default-numbers");
    ruling!(
        "Katara, Water Tribe's Hope",
        "you may tap an untapped artifact or creature you control rather than pay one generic mana in that total cost"
    );
    // "Waterbend {X}: Creatures you control have base power and toughness X/X until end of turn.
    // X can't be 0." 20 Islands and ten Elves make 30 mana. The 31 other creatures and the
    // Springleaf Drum are tapped or, creatures only, sacrificed to Thermopod for {R}, as the
    // Elves are, once they're tapped for mana.
    supported("Katara, Water Tribe's Hope");
    let mut t = main_phase();
    for name in times(20, "Island", &["Springleaf Drum", "Thermopod"]) {
        t.battlefield(P0, name);
    }
    for _ in 0..10 {
        for name in ["Memnite", "Grizzly Bears", "Llanowar Elves"] {
            t.battlefield(P0, name);
        }
    }
    let katara = t.battlefield(P0, "Katara, Water Tribe's Hope");
    t.settle();
    t.answer(P0, DecisionKind::X, Answer::Number(63));
    let start = Instant::now();
    let done = t.activate(P0, katara, 0, &[]);
    let took = start.elapsed();
    assert!(done.is_ok(), "{done:?}\n{}", t.dump_log());
    assert!(took < Duration::from_secs(5), "took {took:?}");
    assert_eq!(offered_x_max(&t, P0), Some(63));
    // Everything is used up.
    assert_eq!((untapped_lands(&t, P0), pool_total(&t, P0)), (0, 0));
    let untapped = |o: &&object::GameObject| o.controller == P0 && !o.tapped;
    assert_eq!(t.g.permanents().filter(untapped).count(), 0);
}

#[test]
fn a_creature_tapped_for_its_mana_can_be_returned_for_web_slinging() {
    cr!("702.188a", "601.2b", "601.2g", "601.2h", "602.2b");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    ruling!(
        "Spider-Sense",
        "if you tap a creature with a mana ability to pay part of the spell's web-slinging cost, you could also return that creature to your hand"
    );
    let web = CastMethod::Keyword(KeywordKind::WebSlinging);
    // Web-slinging {W}: "You may cast this spell for {W} if you also return a tapped creature you
    // control to its owner's hand."
    let spider = "Spider-Man, Web-Slinger";
    let [pilgrim, elves, drum] = ["Avacyn's Pilgrim", "Llanowar Elves", "Springleaf Drum"];
    let [magus, selvala] = ["Magus of the Coffers", "Selvala, Heart of the Wilds"];
    for (mine, returned) in [
        (vec![pilgrim], Some(pilgrim)),
        (vec!["Plains", "Plains", pilgrim], Some(pilgrim)),
        // Its {G} pays for nothing, but it's tapped.
        (vec!["Plains", elves], Some(elves)),
        (vec![elves], None),
        // The Drum taps it.
        (vec!["Plains", drum, "Memnite"], Some("Memnite")),
        (vec![drum, "Memnite"], Some("Memnite")),
        (vec!["Plains", "Plains", "Memnite"], None),
        // "{T}, Sacrifice this creature: Add {C}{C}." leaves nothing to return.
        (vec!["Plains", "Generator Servant"], None),
        // Mana abilities that cost mana: "{1}, {T}: Add one mana of any color." and "{2}, {T}: Add
        // {B} for each Swamp you control."
        (vec!["Island", "Rootrider Faun"], Some("Rootrider Faun")),
        (vec!["Plains", "Swamp", magus], None),
        (vec!["Plains", "Swamp", "Swamp", magus], Some(magus)),
        // "{G}, {T}: Add X mana in any combination of colors, where X is the greatest power among
        // creatures you control.": the Giant's is counted no more once it pays that {G}.
        (
            vec!["Plains", "Phyrexian Altar", "Hill Giant", selvala],
            Some(selvala),
        ),
        // The one that's returned isn't sacrificed for the mana.
        (vec!["Phyrexian Altar", elves], None),
        (vec!["Phyrexian Altar", elves, "Memnite"], Some(elves)),
    ] {
        let (mut t, spell) = with_spell(&mine, &[], &[], spider);
        assert_eq!(can_cast(&mut t, P0, spell, web.clone()), returned.is_some());
        let cast = t.cast(P0, spell).method(web.clone()).try_go();
        assert_eq!(cast.is_ok(), returned.is_some(), "{mine:?}: {cast:?}");
        if let Some(name) = returned {
            assert!(t.in_hand(P0, name), "{mine:?}\n{}", t.dump_log());
        }
    }
    // The creature that's tapped already is needed for its mana, "Sacrifice this creature: Add {B}."
    // or "Sacrifice this creature: Add one mana of any color.", for web-slinging {1}{G}{W} and {W}.
    // So another has to be tapped, and one Swamp doesn't pay the {2} the Magus asks for.
    for (mine, spider, returned) in [
        (
            vec!["Blood Pet", "Mana Confluence", elves],
            "Spider-Man India",
            Some(elves),
        ),
        (vec!["Wild Cantor", elves], spider, Some(elves)),
        (
            vec!["Wild Cantor", "Swamp", "Swamp", magus],
            spider,
            Some(magus),
        ),
        (vec!["Wild Cantor", "Swamp", magus], spider, None),
    ] {
        let (mut t, spell) = with_spell(&mine, &[], &[], spider);
        let tapped = t.named_on_battlefield(mine[0])[0];
        t.g.obj_mut(tapped).tapped = true;
        assert_eq!(can_cast(&mut t, P0, spell, web.clone()), returned.is_some());
        let cast = t.cast(P0, spell).method(web.clone()).try_go();
        assert_eq!(cast.is_ok(), returned.is_some(), "{mine:?}: {cast:?}");
        if let Some(name) = returned {
            assert!(t.in_hand(P0, name), "{}", t.dump_log());
            assert!(t.in_graveyard(P0, mine[0]), "{}", t.dump_log());
        }
    }
    // Which one is up to the payer.
    for chosen in [pilgrim, elves] {
        let (mut t, spell) = with_spell(&["Plains", pilgrim, elves], &[], &[], spider);
        let creature = t.named_on_battlefield(chosen)[0];
        t.answer_choose(P0, &[obj(creature)]);
        t.cast(P0, spell).method(web.clone()).go();
        assert!(t.in_hand(P0, chosen), "{}", t.dump_log());
        assert_eq!(untapped_lands(&t, P0), usize::from(chosen == pilgrim));
    }
    for chosen in ["Memnite", "Grizzly Bears"] {
        let mine = ["Plains", drum, "Memnite", "Grizzly Bears"];
        let (mut t, spell) = with_spell(&mine, &[], &[], spider);
        let creature = t.named_on_battlefield(chosen)[0];
        t.answer_choose(P0, &[obj(creature)]);
        t.cast(P0, spell).method(web.clone()).go();
        assert!(t.in_hand(P0, chosen), "{}", t.dump_log());
    }
    // "{2}, Return a tapped creature you control to its owner's hand: Put this card from your hand
    // onto the battlefield. Activate only as a sorcery."
    for (creature, payable) in [(elves, true), ("Memnite", false)] {
        let mine = times(2, "Forest", &[creature]);
        let (mut t, retreat) = with_spell(&mine, &[], &[], "Urban Retreat");
        t.g.turn.priority = Some(P0);
        let of = |a: &Action| matches!(a, Action::Activate { source, .. } if *source == retreat);
        assert_eq!(t.g.legal_actions(P0).iter().any(of), payable, "{creature}");
        let done = t.activate(P0, retreat, 1, &[]);
        assert_eq!(done.is_ok(), payable, "{creature}: {done:?}");
        t.resolve_all();
        let there = t.named_on_battlefield("Urban Retreat").len();
        assert_eq!(there, usize::from(payable), "{}", t.dump_log());
        assert_eq!(t.in_hand(P0, creature), payable);
    }
}

#[test]
fn a_creature_another_permanent_taps_for_mana_can_be_untapped_for_a_cost() {
    cr!("601.2g", "601.2h", "602.2b", "118.3");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    ruling!(
        "Halo Fountain",
        "Activating mana abilities is done before paying costs when activating an ability."
    );
    // "{W}, {T}, Untap a tapped creature you control: ...", then "{W}{W}, {T}, Untap two tapped
    // creatures you control: Draw a card." A Springleaf Drum taps only one creature.
    let drum = "Springleaf Drum";
    for (ability, mine, payable) in [
        (0, vec![drum, "Memnite"], true),
        (0, vec!["Plains", "Memnite"], false),
        (1, vec!["Plains", drum, "Memnite", "Memnite"], false),
        (1, vec!["Plains", drum, drum, "Memnite", "Memnite"], true),
        (1, vec!["Plains", drum, "Memnite", "Llanowar Elves"], true),
    ] {
        let mut t = main_phase();
        let fountain = t.battlefield(P0, "Halo Fountain");
        for name in &mine {
            t.battlefield(P0, name);
        }
        t.library_top(P0, "Island");
        t.settle();
        let uid = t.obj_now(fountain).chars.abilities[ability].uid;
        let of = |a: &Action| matches!(a, Action::Activate { source, ability } if *source == fountain && *ability == uid);
        t.g.turn.priority = Some(P0);
        let listed = t.g.legal_actions(P0).iter().any(of);
        assert_eq!(listed, payable, "{ability} {mine:?}");
        let done = t.activate(P0, fountain, ability, &[]);
        assert_eq!(done.is_ok(), payable, "{ability} {mine:?}: {done:?}");
    }
}

#[test]
fn a_spell_cast_for_its_mutate_cost_needs_a_creature_to_mutate_onto() {
    cr!("702.140a", "601.2c", "601.3", "702.18a");
    // Mutate {1}{G}{G}: "put it over or under target non-Human creature you own."
    let mutate = CastMethod::Keyword(KeywordKind::Mutate);
    for (creature, theirs, payable) in [
        (None, None, false),
        (Some("White Knight"), None, false),
        (None, Some("Grizzly Bears"), false),
        // It has shroud.
        (Some("Blastoderm"), None, false),
        (Some("Grizzly Bears"), None, true),
    ] {
        let mine = times(3, "Forest", &Vec::from_iter(creature));
        let (t, spell) = with_spell(&mine, &Vec::from_iter(theirs), &[], "Gemrazer");
        assert_eq!(castable(t, spell, &mutate), payable, "{creature:?}");
    }
}

#[test]
fn a_creature_that_cant_have_counters_put_on_it_cant_be_blighted() {
    cr!("701.68b", "614.17b", "601.2b", "608.2d");
    ruling!(
        "Bogslither's Embrace",
        "If you can't place -1/-1 counters on any creatures you control"
    );
    ruling!(
        "Solemnity",
        "requires putting counters on an artifact, creature, enchantment, or land, that cost can’t be paid."
    );
    ruling!(
        "Melira's Keepers",
        "can't have any kind of counters placed on it"
    );
    let [solemnity, keepers] = ["Solemnity", "Melira's Keepers"];
    // {1}{B} and "blight 1 or pay {3}".
    for (mine, payable) in [
        (times(2, "Swamp", &["Hill Giant"]), true),
        (times(2, "Swamp", &["Hill Giant", solemnity]), false),
        (times(5, "Swamp", &["Hill Giant", solemnity]), true),
        (times(2, "Swamp", &[keepers]), false),
        (times(2, "Swamp", &[keepers, "Hill Giant"]), true),
    ] {
        let (t, embrace) = with_spell(&mine, &["Rhox"], &[], "Bogslither's Embrace");
        let castable = castable(t, embrace, &CastMethod::Normal);
        assert_eq!(castable, payable, "{mine:?}");
    }
    // {R} and "you may blight 1".
    for (creature, offered) in [(keepers, false), ("Hill Giant", true)] {
        let (mut t, strike) = with_spell(&["Mountain", creature], &["Rhox"], &[], "Cinder Strike");
        let rhox = t.named_on_battlefield("Rhox")[0];
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, strike).target(rhox).go();
        assert_eq!(!offers(&t).is_empty(), offered, "{creature}");
        t.resolve_all();
        assert_eq!(
            t.g.obj(rhox).damage,
            if offered { 4 } else { 2 },
            "{creature}"
        );
    }
    // "Whenever this creature attacks, blight 1.", an instruction: the creature that can have the
    // counter gets it.
    let mut t = TestGame::new(2);
    let [urchin, keepers] = ["Shadow Urchin", keepers].map(|name| t.battlefield(P0, name));
    t.advance_to(P0, Step::BeginningOfCombat);
    t.answer_choose(P0, &[obj(keepers)]);
    t.attack(&[(urchin, Entity::Player(P1))], &[]);
    assert_eq!(
        t.counters(urchin, types::counters::MINUS1),
        1,
        "{}",
        t.dump_log()
    );
}

#[test]
fn one_creature_may_pay_for_two_parts_of_a_cost() {
    cr!("601.2h", "701.68a", "702.153a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    ruling!(
        "Falco Spara, Pactweaver",
        "you may remove a counter from a creature then sacrifice it to pay the casualty cost."
    );
    // (Phyrexian Altar: "Sacrifice a creature: Add one mana of any color.")
    let altar = ["Phyrexian Altar", "Memnite"];
    for makes_mana in [&["Mountain"][..], &altar] {
        // Cinder Strike ({R}, "you may blight 1") with casualty 2 from Anhelo, the Painter, a 3/3
        // with Bonesplitter: Anhelo is blighted, then sacrificed.
        let mut t = main_phase();
        for name in makes_mana {
            t.battlefield(P0, name);
        }
        supported("Anhelo, the Painter");
        let anhelo = t.battlefield(P0, "Anhelo, the Painter");
        let splitter = t.battlefield(P0, "Bonesplitter");
        assert!(t.g.attach(splitter, obj(anhelo)));
        let rhox = t.battlefield(P1, "Rhox");
        let strike = t.hand(P0, "Cinder Strike");
        t.settle();
        for _ in 0..2 {
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        }
        t.cast(P0, strike).target(rhox).go();
        assert_eq!(offers(&t).len(), 2, "{makes_mana:?}: {:?}", offers(&t));
        assert!(!t.on_battlefield(anhelo), "{}", t.dump_log());
    }
    for makes_mana in [&["Swamp"][..], &altar] {
        // Village Rites ("As an additional cost to cast this spell, sacrifice a creature.") with
        // Falco Spara, Pactweaver: "You may cast spells from the top of your library by removing a
        // counter from a creature you control in addition to paying their other costs."
        let mut t = main_phase();
        for name in makes_mana {
            t.battlefield(P0, name);
        }
        supported("Falco Spara, Pactweaver");
        let falco = t.battlefield(P0, "Falco Spara, Pactweaver");
        t.g.add_counters(obj(falco), types::counters::PLUS1, 1, None);
        let rites = t.library_top(P0, "Village Rites");
        t.settle();
        let ways = options(&mut t, P0, rites);
        assert_eq!(ways.len(), 1, "{ways:?}");
        let method = ways[0].method.clone();
        assert!(castable(t, rites, &method), "{makes_mana:?}");
    }
}

#[test]
fn a_permanent_tapped_for_its_own_cost_isnt_tapped_for_the_rest_of_it() {
    cr!("118.3", "601.2g", "601.2h", "602.2b");
    // "{1}, {T}, Tap an untapped creature you control: Create a 1/1 green and white Elf Warrior
    // creature token."
    supported("Selesnya Evangel");
    for (more, payable) in [
        (&["Llanowar Elves"][..], false),
        (&["Llanowar Elves", "Forest"], true),
        (&["Llanowar Elves", "Memnite"], true),
        (&["Phyrexian Altar", "Memnite"], false),
        (&["Phyrexian Altar", "Memnite", "Memnite"], true),
    ] {
        let mut t = main_phase();
        let evangel = t.battlefield(P0, "Selesnya Evangel");
        for name in more {
            t.battlefield(P0, name);
        }
        t.settle();
        t.g.turn.priority = Some(P0);
        let actions = t.g.legal_actions(P0);
        let listed = actions
            .iter()
            .any(|a| matches!(a, Action::Activate { source, .. } if *source == evangel));
        assert_eq!(listed, payable, "{more:?}");
        let done = t.activate(P0, evangel, 0, &[]);
        assert_eq!(done.is_ok(), payable, "{more:?}: {done:?}");
    }
}

#[test]
fn what_a_cost_untaps_isnt_sacrificed_for_its_mana() {
    cr!("118.3", "601.2g", "601.2h", "602.2b", "107.6");
    ruling!(
        "Halo Fountain",
        "Untapping creatures is part of the cost of all of Halo Fountain's abilities."
    );
    ruling!(
        "Crackleburr",
        "To activate either ability, you'll need Crackleburr plus two other creatures."
    );
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // Halo Fountain: "{W}, {T}, Untap a tapped creature you control: ..." and "{W}{W}, {T}, Untap
    // two tapped creatures you control: ...". Crackleburr: "{U/R}{U/R}, {Q}, Untap two tapped blue
    // creatures you control: Return target creature to its owner's hand."
    let [fountain, crackleburr] = ["Halo Fountain", "Crackleburr"];
    for (source, index, tapped, untapped, payable) in [
        (fountain, 0, &["Memnite"][..], &["Memnite"][..], true),
        (fountain, 0, &["Memnite"], &[], false),
        (fountain, 1, &["Memnite"; 2], &["Memnite"; 2], true),
        (fountain, 1, &["Memnite"; 2], &["Memnite"], false),
        (
            crackleburr,
            1,
            &["Vedalken Entrancer"; 2],
            &["Memnite"; 2],
            true,
        ),
        (
            crackleburr,
            1,
            &["Vedalken Entrancer"; 2],
            &["Memnite"],
            false,
        ),
    ] {
        supported(source);
        let mut t = main_phase();
        t.library_top(P0, "Island");
        t.battlefield(P0, "Phyrexian Altar");
        let used = t.battlefield(P0, source);
        t.g.obj_mut(used).tapped = source == crackleburr;
        let mut kept = Vec::new();
        for name in tapped {
            let creature = t.battlefield(P0, name);
            t.g.obj_mut(creature).tapped = true;
            kept.push(creature);
        }
        for name in untapped {
            t.battlefield(P0, name);
        }
        let giant = t.battlefield(P1, "Hill Giant");
        t.settle();
        let targets = [obj(giant)];
        let targets = &targets[..usize::from(source == crackleburr)];
        let ability = t.g.obj(used).chars.abilities.iter();
        let ability = ability.filter(|a| matches!(a.kind, AbilityKind::Activated(_)));
        let uid = ability.map(|a| a.uid).nth(index).expect("the ability");
        let action = Action::Activate {
            source: used,
            ability: uid,
        };
        t.g.turn.priority = Some(P0);
        let listed = t.g.legal_actions(P0).contains(&action);
        assert_eq!(listed, payable, "{source} {index}: {untapped:?}");
        let done = t.activate(P0, used, index, targets);
        assert_eq!(done.is_ok(), payable, "{source} {index}: {done:?}");
        if payable {
            let is_untapped = |o: &ObjectId| t.on_battlefield(*o) && !t.g.obj(*o).tapped;
            assert!(kept.iter().all(is_untapped), "{}", t.dump_log());
        }
    }
}

#[test]
fn counters_to_remove_from_many_creatures_are_kept_fast() {
    cr!("107.3a", "601.2b", "601.2g", "601.2h", "602.2b");
    // Retribution of the Ancients ("{B}, Remove X +1/+1 counters from among creatures you
    // control"), its {B} made by sacrificing a creature to Phyrexian Altar: one of the 25, each
    // with another number of counters, which has the only one that isn't removed.
    let mut t = main_phase();
    let retribution = t.battlefield(P0, "Retribution of the Ancients");
    t.battlefield(P0, "Phyrexian Altar");
    for n in 1..=25 {
        let creature = t.battlefield(P0, "Hill Giant");
        t.g.add_counters(obj(creature), types::counters::PLUS1, n, None);
    }
    let colossus = t.battlefield(P1, "Blightsteel Colossus");
    t.settle();
    let start = Instant::now();
    let done = t.activate(P0, retribution, 0, &[obj(colossus)]);
    let took = start.elapsed();
    assert!(done.is_ok(), "{done:?}\n{}", t.dump_log());
    assert!(took < Duration::from_secs(5), "took {took:?}");
    assert_eq!(offered_x_max(&t, P0), Some(324));
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 24);
}

#[test]
fn a_permanent_is_tapped_for_the_mana_of_its_own_cost_by_another() {
    cr!("118.3", "601.2g", "601.2h", "602.2b");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // Springleaf Drum: "{T}, Tap an untapped creature you control: Add one mana of any color."
    // Qasali Pridemage: "{1}, Sacrifice this creature: Destroy target artifact or enchantment."
    // Scavenger Folk: "{G}, {T}, Sacrifice this creature: Destroy target artifact."
    for (source, mine, payable) in [
        ("Qasali Pridemage", &[][..], false),
        ("Qasali Pridemage", &["Springleaf Drum"], true),
        ("Scavenger Folk", &["Springleaf Drum"], false),
        ("Scavenger Folk", &["Springleaf Drum", "Memnite"], true),
    ] {
        let mut t = main_phase();
        for name in mine {
            t.battlefield(P0, name);
        }
        let ring = t.battlefield(P1, "Sol Ring");
        let o = t.battlefield(P0, source);
        t.settle();
        t.g.turn.priority = Some(P0);
        let listed = |a: &Action| matches!(a, Action::Activate { source, .. } if *source == o);
        assert_eq!(
            t.g.legal_actions(P0).iter().any(listed),
            payable,
            "{source} {mine:?}"
        );
        let done = t.activate(P0, o, 0, &[obj(ring)]);
        assert_eq!(done.is_ok(), payable, "{source} {mine:?}: {done:?}");
        t.resolve_all();
        assert_eq!(t.in_graveyard(P1, "Sol Ring"), payable, "{source}");
        assert_eq!(t.in_graveyard(P0, source), payable, "{source}");
        // Scavenger Folk's own {T} taps it, so the Drum taps the Memnite.
        assert!(!t.in_graveyard(P0, "Memnite"));
    }
    // A face-down creature is tapped for the {G} that turns it face up (702.37e).
    supported("Branchsnap Lorian");
    let mut t = main_phase();
    let lorian = t.hand(P0, "Branchsnap Lorian");
    for _ in 0..3 {
        t.battlefield(P0, "Plains");
    }
    t.settle();
    let method = CastMethod::FaceDown(KeywordKind::Morph);
    t.cast(P0, lorian).method(method).go();
    t.resolve_all();
    let lorian = t.g.current(lorian);
    let up = Action::Special(SpecialAction::TurnFaceUp { obj: lorian });
    t.g.turn.priority = Some(P0);
    assert!(!t.g.legal_actions(P0).contains(&up));
    let drum = t.battlefield(P0, "Springleaf Drum");
    t.settle();
    t.g.turn.priority = Some(P0);
    assert!(t.g.legal_actions(P0).contains(&up));
    assert!(t.g.perform_action(P0, up).is_ok());
    assert!(!t.g.obj(lorian).face_down && t.g.obj(lorian).tapped && t.g.obj(drum).tapped);
}
