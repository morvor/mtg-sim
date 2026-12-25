//! cards7-trek: the Star Trek cards of card-support round 7 (`oracle/patterns/trek_7.rs` and
//! the grammar files it names), each card played. Assimilate, beam me up and dilemma cards
//! are in `trek_7_mechanics.rs`.

use super::structure_seed_common::supported;
use mtg_engine::ability::*;
use mtg_engine::eval::Ctx;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const P1P1: &str = "+1/+1";

/// Adds mana of each letter of `s` to `p`'s pool.
pub fn mana(t: &mut TestGame, p: PlayerId, s: &str) {
    for c in s.chars() {
        let ty = match c {
            'W' => ManaType::W,
            'U' => ManaType::U,
            'B' => ManaType::B,
            'R' => ManaType::R,
            'G' => ManaType::G,
            _ => ManaType::C,
        };
        t.g.players[p.idx()].mana_pool.add_type(ty, 1);
    }
}

/// `n` lands of `p`'s with different names, tapped.
pub fn differently_named(t: &mut TestGame, p: PlayerId, n: usize) {
    let names = [
        "Plains",
        "Island",
        "Swamp",
        "Mountain",
        "Forest",
        "Wastes",
        "Snow-Covered Forest",
        "Quicksand",
    ];
    for name in &names[..n] {
        let l = t.battlefield(p, name);
        t.g.objects[l.0 as usize].tapped = true;
    }
}

fn main_phase(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn on_field(t: &TestGame, name: &str) -> Vec<ObjectId> {
    t.named_on_battlefield(name)
}

// --- Chief Montgomery Scott -----------------------------------------------------------

const SCOTT: &str = "Chief Montgomery Scott";

/// Scott's ability with X differently named lands, putting `card` onto the battlefield.
fn scott(t: &mut TestGame, x: usize, card: &str) -> ObjectId {
    let s = t.battlefield(P0, SCOTT);
    differently_named(t, P0, x);
    let c = t.hand(P0, card);
    mana(t, P0, "CCCCCC");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[c.into()]);
    t.activate(P0, s, 0, &[]).unwrap();
    t.resolve_all();
    t.g.current(c)
}

#[test]
fn scott_gives_a_creature_counters_for_differently_named_lands() {
    cr!("614.1c", "614.15", "201.2b", "608.2c");
    ruling!(
        "Chief Montgomery Scott",
        "count each land you control once, but only if its English name isn't exactly the same as another land you've already counted this way"
    );
    supported(SCOTT);
    // Three names, one of them twice: X is 3.
    let mut t = main_phase(2);
    t.battlefield(P0, "Plains");
    let bears = scott(&mut t, 3, "Grizzly Bears");
    assert!(t.on_battlefield(bears));
    assert_eq!(t.counters(bears, P1P1), 3);
    assert_eq!(t.counters(bears, "charge"), 0);
    assert_eq!(t.pt(bears), (5, 5));
    // An opponent's lands don't count.
    let mut t = main_phase(2);
    differently_named(&mut t, P1, 4);
    let bears = scott(&mut t, 1, "Grizzly Bears");
    assert_eq!(t.counters(bears, P1P1), 1);
}

#[test]
fn scott_gives_a_spacecraft_charge_counters() {
    cr!("614.15", "614.12", "702.184a");
    interp!("entering-counters-dont-count-as-it-enters");
    interp!("conditional-entry-of-an-instruction-judged-after-copy-effects");
    // Borg Cube isn't a creature as it enters: only charge counters.
    let mut t = main_phase(2);
    let cube = scott(&mut t, 4, "Borg Cube");
    assert_eq!(t.counters(cube, "charge"), 4);
    assert_eq!(t.counters(cube, P1P1), 0);
    // Galvanizing Sawship is an artifact creature at 3+: it is one once it has entered with
    // three charge counters, but wasn't as it entered.
    let mut t = main_phase(2);
    let sawship = scott(&mut t, 3, "Galvanizing Sawship");
    assert_eq!(t.counters(sawship, "charge"), 3);
    assert_eq!(t.counters(sawship, P1P1), 0);
    assert_eq!(t.pt(sawship), (6, 5));
    // With March of the Machines ("Each noncreature artifact is an artifact creature with
    // power and toughness each equal to its mana value"), a Spacecraft enters as a creature:
    // it gets both.
    let mut t = main_phase(2);
    t.battlefield(P0, "March of the Machines");
    let cube = scott(&mut t, 2, "Borg Cube");
    assert_eq!(t.counters(cube, "charge"), 2);
    assert_eq!(t.counters(cube, P1P1), 2);
    assert_eq!(t.pt(cube), (9, 9));
    // A Clone enters as what it copies: a creature, or a Galvanizing Sawship, which is no
    // creature before it has charge counters.
    for (copied, plus, charge) in [("Grizzly Bears", 2, 0), ("Galvanizing Sawship", 0, 2)] {
        let mut t = main_phase(2);
        let s = t.battlefield(P0, SCOTT);
        differently_named(&mut t, P0, 2);
        let model = t.battlefield(P1, copied);
        t.g.objects[model.0 as usize]
            .counters
            .insert("charge".into(), 3);
        t.g.recompute();
        let clone = t.hand(P0, "Clone");
        mana(&mut t, P0, "CCCCCC");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[clone.into()]);
        t.answer_choose(P0, &[model.into()]);
        t.activate(P0, s, 0, &[]).unwrap();
        t.resolve_all();
        let clone = t.g.current(clone);
        assert_eq!(t.obj_now(clone).name(), copied);
        let counters = (t.counters(clone, P1P1), t.counters(clone, "charge"));
        assert_eq!(counters, (plus, charge), "{copied}");
    }
}

#[test]
fn scott_may_put_nothing_and_only_a_creature_or_spacecraft() {
    cr!("608.2d", "614.1c");
    let mut t = main_phase(2);
    let s = t.battlefield(P0, SCOTT);
    differently_named(&mut t, P0, 2);
    let bears = t.hand(P0, "Grizzly Bears");
    t.hand(P0, "Mind Stone");
    mana(&mut t, P0, "CCCCCC");
    t.answer_yes(P0, false);
    t.activate(P0, s, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Hand(P0));
    // With only a Mind Stone in hand there's nothing to put onto the battlefield.
    let mut t = main_phase(2);
    t.battlefield(P0, SCOTT);
    let stone = scott(&mut t, 2, "Mind Stone");
    assert_eq!(t.zone(stone), Zone::Hand(P0));
    // A creature entering later in the turn gets nothing.
    let mut t = main_phase(2);
    scott(&mut t, 2, "Grizzly Bears");
    let giant = t.enter(P0, "Hill Giant");
    assert_eq!(t.counters(giant, P1P1), 0);
}

// --- Jean-Luc, Mon Capitaine ----------------------------------------------------------

const PICARD: &str = "Jean-Luc, Mon Capitaine";

#[test]
fn jean_luc_gives_faeries_counters_for_creature_types() {
    cr!("614.1c", "614.12", "205.3m");
    ruling!(
        "Jean-Luc, Mon Capitaine",
        "Don't consider Borg creatures at all when counting creature types for federation abilities"
    );
    supported(PICARD);
    let mut t = main_phase(2);
    let picard = t.battlefield(P0, PICARD);
    assert!(t.obj_now(picard).has_keyword(KeywordKind::Flying));
    t.battlefield(P0, "Llanowar Elves");
    t.battlefield(P0, "Assimilation Assessor");
    t.battlefield(P1, "Grizzly Bears");
    // Human, Officer, Elf and Druid; not Borg, not the opponent's Bear, and not the
    // Faerie's own type (creatures you "already" control).
    let sprite = t.hand(P0, "Cloud Sprite");
    mana(&mut t, P0, "U");
    t.cast(P0, sprite).go();
    t.resolve_all();
    let sprite = t.g.current(sprite);
    assert_eq!(t.counters(sprite, P1P1), 4);
    assert_eq!(t.pt(sprite), (5, 5));
    // The next one counts the first one's type.
    let second = t.enter(P0, "Cloud Sprite");
    assert_eq!(t.counters(second, P1P1), 5);
    // Not other creatures, nor an opponent's Faeries.
    let bears = t.enter(P0, "Grizzly Bears");
    assert_eq!(t.counters(bears, P1P1), 0);
    let theirs = t.enter(P1, "Cloud Sprite");
    assert_eq!(t.counters(theirs, P1P1), 0);
}

#[test]
fn jean_luc_doesnt_count_creatures_entering_at_the_same_time() {
    cr!("614.12");
    ruling!(
        "Jean-Luc, Mon Capitaine",
        "If a Faerie you control enters at the same time as other non-Borg creatures you control, those non-Borg creatures are not considered"
    );
    let mut t = main_phase(2);
    t.battlefield(P0, PICARD);
    let sprite = t.graveyard(P0, "Cloud Sprite");
    t.graveyard(P0, "Grizzly Bears");
    t.graveyard(P1, "Llanowar Elves");
    let rise = t.hand(P0, "Rise of the Dark Realms");
    mana(&mut t, P0, "CCCCCCCBB");
    t.cast(P0, rise).go();
    t.resolve_all();
    assert_eq!(on_field(&t, "Llanowar Elves").len(), 1);
    // Only Jean-Luc's Human and Officer.
    assert_eq!(t.counters(t.g.current(sprite), P1P1), 2);
}

#[test]
fn jean_lucs_ability_doesnt_apply_to_himself() {
    cr!("614.12");
    ruling!(
        "Jean-Luc, Mon Capitaine",
        "If Jean-Luc will be a Faerie on the battlefield (Q, you scamp), his last ability won't apply to himself."
    );
    let mut t = main_phase(2);
    // Arcane Adaptation, with Faerie: "Creatures you control are the chosen type in addition
    // to their other types."
    let faerie = subtype_lists().creature.iter().position(|c| c == "Faerie");
    t.answer(P0, DecisionKind::Option, Answer::Index(faerie.unwrap()));
    t.enter(P0, "Arcane Adaptation");
    t.battlefield(P0, "Grizzly Bears");
    let picard = t.enter(P0, PICARD);
    assert!(t.obj_now(picard).chars.has_subtype("Faerie"));
    assert_eq!(t.counters(picard, P1P1), 0);
    // A Grizzly Bears entering now is a Faerie: Bear, Faerie, Human and Officer.
    let bears = t.enter(P0, "Grizzly Bears");
    assert_eq!(t.counters(bears, P1P1), 4);
}

// --- Commander Spock ------------------------------------------------------------------

const SPOCK: &str = "Commander Spock";

/// Spock enters with `x` differently named lands and `top` on top of the library; `yes`
/// answers whether to cast or put the card.
fn spock(x: usize, top: &str, yes: bool) -> (TestGame, ObjectId, usize) {
    let mut t = main_phase(2);
    differently_named(&mut t, P0, x);
    let c = t.library_top(P0, top);
    let hand = t.hand_size(P0);
    t.answer_yes(P0, yes);
    t.enter(P0, SPOCK);
    (t, c, hand)
}

#[test]
fn spock_casts_the_revealed_card_for_free_while_his_ability_resolves() {
    cr!("608.2g", "601.3e", "118.9", "701.20a");
    ruling!(
        "Commander Spock",
        "You cast the card while Commander Spock's ability is resolving and still on the stack. You can't wait to play it later in the turn. Timing restrictions based on its types are ignored."
    );
    supported(SPOCK);
    // Divination (mana value 3) with three names: cast, and no card drawn but by it.
    let (mut t, c, hand) = spock(3, "Divination", true);
    t.settle();
    t.resolve();
    assert_eq!(t.zone(t.g.current(c)), Zone::Stack);
    assert_eq!(t.hand_size(P0), hand);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 2);
    // Two names: it can't be cast; still on top, it's drawn.
    let (mut t, c, hand) = spock(2, "Divination", true);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(c)), Zone::Hand(P0));
    assert_eq!(t.hand_size(P0), hand + 1);
    // Declined: drawn.
    let (mut t, c, hand) = spock(3, "Divination", false);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(c)), Zone::Hand(P0));
    assert_eq!(t.hand_size(P0), hand + 1);
}

#[test]
fn spock_puts_a_land_onto_the_battlefield_tapped_or_draws_it() {
    cr!("608.2c", "400.7");
    let (mut t, c, hand) = spock(0, "Forest", true);
    t.resolve_all();
    let land = t.g.current(c);
    assert_eq!(t.zone(land), Zone::Battlefield);
    assert!(t.obj_now(land).tapped);
    assert_eq!(t.hand_size(P0), hand);
    let (mut t, c, hand) = spock(0, "Forest", false);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(c)), Zone::Hand(P0));
    assert_eq!(t.hand_size(P0), hand + 1);
    // An empty library: nothing is revealed, nothing is on top of it, and nothing is drawn
    // (CR 704.5b would make P0 lose).
    let mut t = main_phase(2);
    t.g.players[P0.idx()].library.clear();
    t.enter(P0, SPOCK);
    t.resolve_all();
    assert!(!t.has_lost(P0));
}

#[test]
fn spock_counts_the_mana_value_of_the_spell() {
    cr!("601.3e", "202.3e", "107.3b", "709.3", "709.4");
    ruling!(
        "Commander Spock",
        "If the revealed card has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
    );
    ruling!(
        "Commander Spock",
        "you must choose 0 as the value of X when casting it without paying its mana cost"
    );
    ruling!(
        "Commander Spock",
        "you can't choose to cast it for any alternative costs. You can, however, pay additional costs, such as kicker"
    );
    // Blaze ({X}{R}): mana value 1, cast with X = 0.
    let (mut t, c, _) = spock(1, "Blaze", true);
    t.answer_targets(P0, &[P1.into()]);
    t.settle();
    t.resolve();
    assert_eq!(t.zone(t.g.current(c)), Zone::Stack);
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    // Fire // Ice: the card's mana value is 4, but the spell is one half, of mana value 2
    // (Ice draws a card).
    let (mut t, c, _) = spock(2, "Fire // Ice", true);
    t.settle();
    t.resolve();
    assert_eq!(t.zone(t.g.current(c)), Zone::Stack);
    let (mut t, c, _) = spock(1, "Fire // Ice", true);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(c)), Zone::Hand(P0));
    // Burst Lightning ({R}, kicker {4}): the kicker may be paid.
    let (mut t, _, _) = spock(1, "Burst Lightning", true);
    mana(&mut t, P0, "CCCC");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.answer(P0, DecisionKind::OptionalCost, Answer::Index(1));
    t.answer_targets(P0, &[P1.into()]);
    t.resolve_all();
    assert_eq!(t.life(P1), 20 - 4);
}

#[test]
fn spock_triggers_as_he_attacks_too() {
    cr!("508.1m", "603.2");
    let mut t = main_phase(2);
    let spock = t.battlefield(P0, SPOCK);
    let c = t.library_top(P0, "Forest");
    t.answer_yes(P0, true);
    t.attack(&[(spock, P1.into())], &[]);
    assert_eq!(t.zone(t.g.current(c)), Zone::Battlefield);
}

// --- The Beacon of Kahless ------------------------------------------------------------

const BEACON: &str = "The Beacon of Kahless";

#[test]
fn the_beacon_adds_mana_for_opponents_attacked_this_turn() {
    cr!("605.1a", "508.6", "106.4");
    ruling!(
        "The Beacon of Kahless",
        "Opponents you attacked this turn that left the game later in the turn are still counted by battlefront abilities."
    );
    supported(BEACON);
    let mut t = main_phase(4);
    let beacon = t.battlefield(P0, BEACON);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let wurm = t.battlefield(P0, "Craw Wurm");
    // P1, attacked by two creatures, counts once; P2 loses the game because of it.
    t.g.players[P2.idx()].life = 6;
    t.attack(
        &[(bears, P1.into()), (giant, P1.into()), (wurm, P2.into())],
        &[],
    );
    assert!(t.has_lost(P2));
    t.advance_to(P0, Step::PostcombatMain);
    // Red: the fourth color.
    t.answer(P0, DecisionKind::Option, Answer::Index(3));
    t.activate(P0, beacon, 1, &[]).unwrap();
    assert_eq!(t.stack_len(), 0);
    let pool = &t.g.player(P0).mana_pool;
    assert_eq!((pool.count(ManaType::R), pool.mana.len()), (2, 2));
}

#[test]
fn the_beacon_doesnt_count_attacks_on_planeswalkers_and_battles() {
    cr!("508.6", "605.1a");
    ruling!(
        "The Beacon of Kahless",
        "Battlefront abilities won't count an opponent if you attacked only planeswalkers that player controlled and/or battles that player protected and not the player themself."
    );
    // P1's planeswalker and a battle P1 protects are attacked, and P2: one opponent.
    let mut t = main_phase(3);
    let beacon = t.battlefield(P0, BEACON);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let wurm = t.battlefield(P0, "Craw Wurm");
    let gideon = t.battlefield(P1, "Gideon Jura");
    t.answer_choose(P0, &[P1.into()]);
    let siege = t.enter(P0, "Invasion of Segovia");
    t.resolve_all();
    assert_eq!(battle::protector(&t.g, siege), Some(P1));
    t.attack(
        &[
            (bears, gideon.into()),
            (giant, siege.into()),
            (wurm, P2.into()),
        ],
        &[],
    );
    assert_eq!((t.life(P1), t.life(P2)), (20, 14));
    assert_eq!(
        (t.counters(gideon, "loyalty"), t.counters(siege, "defense")),
        (4, 1)
    );
    t.advance_to(P0, Step::PostcombatMain);
    t.answer(P0, DecisionKind::Option, Answer::Index(3));
    t.activate(P0, beacon, 1, &[]).unwrap();
    let pool = &t.g.player(P0).mana_pool;
    assert_eq!((pool.count(ManaType::R), pool.mana.len()), (1, 1));
    // Its first ability adds one mana of any color.
    let mut t = main_phase(2);
    let beacon = t.battlefield(P0, BEACON);
    t.answer(P0, DecisionKind::Option, Answer::Index(4));
    t.activate(P0, beacon, 0, &[]).unwrap();
    let pool = &t.g.player(P0).mana_pool;
    assert_eq!((pool.count(ManaType::G), pool.mana.len()), (1, 1));
}

// --- Starfleet Academy ----------------------------------------------------------------

#[test]
fn starfleet_academys_last_ability_is_a_mana_ability() {
    cr!("605.1a", "605.3b", "205.3m");
    ruling!(
        "Starfleet Academy",
        "Starfleet Academy's last ability is a mana ability. It doesn't use the stack and can't be responded to."
    );
    ruling!(
        "Starfleet Academy",
        "Don't consider Borg creatures at all when counting creature types for federation abilities"
    );
    supported("Starfleet Academy");
    let mut t = main_phase(2);
    let academy = t.battlefield(P0, "Starfleet Academy");
    t.battlefield(P0, "Llanowar Elves");
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "The Borg Queen");
    mana(&mut t, P0, "CCCCC");
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.activate(P0, academy, 1, &[]).unwrap();
    assert_eq!(t.stack_len(), 0);
    // Elf, Druid and Bear.
    let pool = &t.g.player(P0).mana_pool;
    assert_eq!((pool.count(ManaType::U), pool.mana.len()), (3, 3));
    let mut t = main_phase(2);
    let academy = t.battlefield(P0, "Starfleet Academy");
    t.activate(P0, academy, 0, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::C), 1);
}

// --- Sarek, Federation Ambassador -----------------------------------------------------

/// Sarek's ability at the beginning of combat with `others`: the cards drawn, and the +1/+1
/// counters on Sarek. (`thief`: P1 controls Notion Thief.)
fn sarek(others: &[&str], thief: bool) -> (usize, u32) {
    let mut t = main_phase(2);
    let sarek = t.battlefield(P0, "Sarek, Federation Ambassador");
    for o in others {
        t.battlefield(P0, o);
    }
    if thief {
        t.battlefield(P1, "Notion Thief");
    }
    let hand = t.hand_size(P0);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    let drawn = t.hand_size(P0) - hand;
    let c = t.counters(sarek, P1P1);
    for o in others {
        assert_eq!(t.counters(on_field(&t, o)[0], P1P1), c);
    }
    (drawn, c)
}

#[test]
fn sarek_draws_a_card_for_every_five_creature_types() {
    cr!("603.2b", "608.2h", "614.6", "121.2");
    ruling!(
        "Sarek, Federation Ambassador",
        "If there are between five and nine creature types among non-Borg creatures you control, you'll draw one card. If there are between ten and fourteen creature types among non-Borg creatures you control, you'll draw two cards, and so on."
    );
    ruling!(
        "Sarek, Federation Ambassador",
        "Don't consider Borg creatures at all when counting creature types for federation abilities"
    );
    supported("Sarek, Federation Ambassador");
    // Sarek is a Vulcan Advisor.
    let four = ["Llanowar Elves"];
    let four_and_borg = ["Llanowar Elves", "The Borg Queen"];
    let five = ["Llanowar Elves", "Grizzly Bears"];
    // Goblin Warrior, Merfolk, Cat.
    let nine = [
        "Llanowar Elves",
        "Grizzly Bears",
        "Goblin Piker",
        "Merfolk of the Pearl Trident",
        "Savannah Lions",
    ];
    assert_eq!(sarek(&four, false), (0, 0));
    assert_eq!(sarek(&four_and_borg, false), (0, 0));
    assert_eq!(sarek(&five, false), (1, 0));
    assert_eq!(sarek(&nine, false), (1, 0));
    let more = |v: &[&'static str]| [&nine[..], v].concat();
    let ten = more(&["Craw Wurm"]);
    assert_eq!(sarek(&ten, false), (2, 0));
    // Fifteen: Giant, Elemental, Angel, Spider, Ape.
    let fifteen = more(&[
        "Craw Wurm",
        "Hill Giant",
        "Air Elemental",
        "Serra Angel",
        "Giant Spider",
        "Kird Ape",
    ]);
    assert_eq!(sarek(&fifteen, false), (3, 2));
    // Notion Thief: the opponent draws the cards instead, so P0 drew none this way.
    assert_eq!(sarek(&fifteen, true), (0, 0));
}

// --- Ensign Pavel Chekov --------------------------------------------------------------

const CHEKOV: &str = "Ensign Pavel Chekov";

#[test]
fn chekov_lets_you_play_a_land_card_of_each_opponent() {
    cr!("608.2d", "611.2a", "305.1");
    ruling!(
        "Ensign Pavel Chekov",
        "You may play lands cards only during your main phase while the stack is empty and only if you have an available land play remaining."
    );
    supported(CHEKOV);
    let mut t = main_phase(3);
    differently_named(&mut t, P0, 3);
    // P1's top three: Forest, Swamp, Shock (and a Plains below them); P2's: an Island.
    let plains = t.library_top(P1, "Plains");
    let shock = t.library_top(P1, "Shock");
    let swamp = t.library_top(P1, "Swamp");
    let forest = t.library_top(P1, "Forest");
    let island = t.library_top(P2, "Island");
    t.answer_choose_moved(P0, &[swamp.into()]);
    t.answer_choose_moved(P0, &[island.into()]);
    let chekov = t.enter(P0, CHEKOV);
    t.resolve_all();
    let now = |t: &TestGame, c: ObjectId| t.g.current(c);
    for c in [shock, swamp, forest, island] {
        assert_eq!(t.zone(now(&t, c)), Zone::Exile);
    }
    assert_eq!(t.zone(now(&t, plains)), Zone::Library(P1));
    // Not the cards that weren't chosen.
    mana(&mut t, P0, "R");
    let s = now(&t, shock);
    assert!(t.cast(P0, s).targets(&[P1.into()]).try_go().is_err());
    t.clear_answers();
    let f = now(&t, forest);
    assert!(t.play_land(P0, f).is_err());
    let s = now(&t, swamp);
    t.play_land(P0, s).unwrap();
    assert_eq!(t.obj_now(s).controller, P0);
    // One land play a turn, and only during P0's main phase; the permission remains while
    // the card is exiled, even without Chekov.
    let i = now(&t, island);
    assert!(t.play_land(P0, i).is_err());
    t.g.destroy(chekov, None);
    t.advance_to(P1, Step::PrecombatMain);
    assert!(t.play_land(P0, i).is_err());
    t.advance_to(P0, Step::Upkeep);
    assert!(t.play_land(P0, i).is_err());
    t.advance_to(P0, Step::PrecombatMain);
    t.play_land(P0, i).unwrap();
    assert_eq!(t.zone(now(&t, island)), Zone::Battlefield);
}

#[test]
fn chekov_counts_your_lands_once_as_the_ability_resolves() {
    cr!("608.2h", "201.2b");
    ruling!(
        "Ensign Pavel Chekov",
        "The value of X is calculated only once, as Ensign Chekov's ability resolves."
    );
    let mut t = main_phase(3);
    differently_named(&mut t, P0, 2);
    let sizes = [t.library_size(P1), t.library_size(P2)];
    let exiled = |t: &TestGame| [P1, P2].map(|p| sizes[p.idx() - 1] - t.library_size(p));
    t.enter(P0, CHEKOV);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    // A third name before the ability resolves; a fourth afterwards changes nothing.
    t.battlefield(P0, "Quicksand");
    t.resolve_all();
    assert_eq!(exiled(&t), [3, 3]);
    t.battlefield(P0, "Snow-Covered Forest");
    t.settle();
    t.resolve_all();
    assert_eq!(exiled(&t), [3, 3]);
}

#[test]
fn chekov_with_no_land_card_exiled() {
    cr!("608.2d");
    let mut t = main_phase(2);
    differently_named(&mut t, P0, 1);
    let bears = t.library_top(P1, "Grizzly Bears");
    t.enter(P0, CHEKOV);
    t.resolve_all();
    let b = t.g.current(bears);
    assert_eq!(t.zone(b), Zone::Exile);
    mana(&mut t, P0, "GG");
    assert!(t.cast(P0, b).try_go().is_err());
}

// --- Seven of Nine, Unassimilated -----------------------------------------------------

const SEVEN: &str = "Seven of Nine, Unassimilated";

#[test]
fn seven_of_nine_discards_unless_you_control_five_differently_named_lands() {
    cr!("505.1a", "608.2c", "201.2b");
    supported(SEVEN);
    for (names, copies, kept) in [(4, 3, false), (5, 0, true)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::Upkeep);
        t.battlefield(P0, SEVEN);
        differently_named(&mut t, P0, names);
        t.lands(P0, "Plains", copies);
        t.hand(P0, "Shock");
        let hand = t.hand_size(P0);
        // Only Seven of Nine's draw: the first turn has none (CR 103.8a).
        t.advance_to(P0, Step::PrecombatMain);
        t.resolve_all();
        assert_eq!(t.hand_size(P0) - hand, usize::from(kept));
        assert_eq!(t.graveyard_size(P0), usize::from(!kept));
    }
}

#[test]
fn seven_of_nines_base_power_and_toughness_have_no_duration() {
    cr!("611.2a", "613.4b", "602.5", "514.2");
    ruling!(
        "Seven of Nine, Unassimilated",
        "Seven of Nine's last ability has no duration. If it resolves, it will remain in effect until the game ends, Seven of Nine leaves the battlefield, or some subsequent effect changes her base power and/or toughness, whichever comes first."
    );
    let mut t = main_phase(2);
    let seven = t.battlefield(P0, SEVEN);
    differently_named(&mut t, P0, 6);
    t.lands(P0, "Plains", 2);
    mana(&mut t, P0, "CCCCCCU");
    assert!(t.activate(P0, seven, 0, &[]).is_err());
    let snow = t.battlefield(P0, "Snow-Covered Forest");
    t.activate(P0, seven, 0, &[]).unwrap();
    // The condition is checked only as it's activated.
    t.g.destroy(snow, None);
    t.resolve_all();
    assert_eq!(t.pt(seven), (7, 9));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.pt(seven), (7, 9));
    // Turn to Frog: base 1/1 until end of turn, then 7/9 again.
    let frog = t.hand(P0, "Turn to Frog");
    mana(&mut t, P0, "CU");
    t.cast(P0, frog).target(seven).go();
    t.resolve_all();
    assert_eq!(t.pt(seven), (1, 1));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(seven), (7, 9));
}

// --- Infinite Diversity ---------------------------------------------------------------

const DIVERSITY: &str = "Infinite Diversity";

/// Infinite Diversity cast with `target` in the graveyard and creatures of `types`.
fn diversity(t: &mut TestGame, target: &str) -> ObjectId {
    let c = t.graveyard(P0, target);
    let d = t.hand(P0, DIVERSITY);
    mana(t, P0, "CCCCCCCRR");
    t.cast(P0, d).target(c).go();
    t.settle();
    c
}

#[test]
fn infinite_diversity_casts_copies_of_the_exiled_card() {
    cr!("707.12", "707.12a", "608.2g", "704.5e");
    ruling!(
        "Infinite Diversity",
        "You cast the copies while Infinite Diversity is resolving and still on the stack. You can't wait to cast them later in the turn."
    );
    ruling!(
        "Infinite Diversity",
        "Don't consider Borg creatures at all when counting creature types for federation abilities"
    );
    supported(DIVERSITY);
    let mut t = main_phase(2);
    // Elf, Druid and Bear: three copies of Shock.
    t.battlefield(P0, "Llanowar Elves");
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "The Borg Queen");
    let shock = diversity(&mut t, "Shock");
    for _ in 0..3 {
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[P1.into()]);
    }
    t.resolve();
    assert_eq!(t.stack_len(), 3);
    assert!(t.in_exile(DIVERSITY));
    t.resolve_all();
    assert_eq!(t.life(P1), 20 - 6);
    assert_eq!(t.zone(t.g.current(shock)), Zone::Exile);
    // The card itself stays exiled, and the copies are gone.
    assert_eq!(t.g.find_in_zone(Zone::Exile, "Shock").len(), 1);
}

#[test]
fn infinite_diversity_counts_creature_types_once_as_it_resolves() {
    cr!("608.2h", "707.12", "118.8");
    ruling!(
        "Infinite Diversity",
        "The value of X is calculated only once, as Infinite Diversity resolves."
    );
    // Bear, Giant and Cat: three copies of Village Rites ("As an additional cost to cast this
    // spell, sacrifice a creature. / Draw two cards."), though each one cast leaves fewer
    // creature types. An Elf Druid that leaves before it resolves doesn't count.
    let mut t = main_phase(2);
    let creatures = ["Grizzly Bears", "Hill Giant", "Savannah Lions"].map(|n| t.battlefield(P0, n));
    let elves = t.battlefield(P0, "Llanowar Elves");
    diversity(&mut t, "Village Rites");
    t.g.destroy(elves, None);
    let hand = t.hand_size(P0);
    for c in creatures {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[c.into()]);
    }
    t.resolve();
    assert_eq!(t.stack_len(), 3);
    for c in creatures {
        assert_eq!(t.zone(t.g.current(c)), Zone::Graveyard(P0));
    }
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 6);
}

#[test]
fn infinite_diversitys_copies_may_be_declined() {
    cr!("707.12a", "704.5e", "118.8");
    ruling!(
        "Infinite Diversity",
        "If you don't want to cast one or more of the copies, you can choose not to; the copies you don't cast cease to exist the next time state-based actions are performed."
    );
    ruling!(
        "Infinite Diversity",
        "you must choose 0 as the value of X when casting it without paying its mana cost"
    );
    ruling!(
        "Infinite Diversity",
        "If the spell has any mandatory additional costs, you must pay those."
    );
    let mut t = main_phase(2);
    t.battlefield(P0, "Llanowar Elves");
    diversity(&mut t, "Shock");
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[P1.into()]);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert_eq!(t.life(P1), 20 - 2);
    assert_eq!(t.g.find_in_zone(Zone::Exile, "Shock").len(), 1);
    // X is 0.
    let mut t = main_phase(2);
    t.battlefield(P0, "Grizzly Bears");
    diversity(&mut t, "Blaze");
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[P1.into()]);
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    // Village Rites: "As an additional cost to cast this spell, sacrifice a creature."
    let mut t = main_phase(2);
    t.battlefield(P0, "Grizzly Bears");
    diversity(&mut t, "Village Rites");
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!(t.hand_size(P0), hand + 2);
    // Without creatures there are no copies.
    let mut t = main_phase(2);
    diversity(&mut t, "Shock");
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    assert!(t.in_exile("Shock") && t.in_exile(DIVERSITY));
}

// --- The Promise of Kahless -----------------------------------------------------------

#[test]
fn the_promise_of_kahless_returns_all_but_the_sacrificed_creature() {
    cr!("118.12", "701.21a", "400.7", "608.2c");
    supported("The Promise of Kahless");
    let cast = |t: &mut TestGame, yes: bool, sacrifice: ObjectId| {
        let c = t.hand(P0, "The Promise of Kahless");
        mana(t, P0, "CCCCB");
        t.answer_yes(P0, yes);
        t.answer_choose(P0, &[sacrifice.into()]);
        t.cast(P0, c).go();
        t.resolve_all();
    };
    let setup = || {
        let mut t = main_phase(2);
        let worf = t.battlefield(P0, "Worf, Son of Mogh");
        t.battlefield(P0, "Elvish Warrior");
        // A Klingon that's no Warrior, a Warrior that's no Klingon, and others.
        t.graveyard(P0, "Warship Flight Crew");
        t.graveyard(P0, "Goblin Piker");
        t.graveyard(P0, "Grizzly Bears");
        t.graveyard(P1, "Goblin Piker");
        (t, worf)
    };
    let (mut t, worf) = setup();
    cast(&mut t, true, worf);
    assert_eq!(t.zone(t.g.current(worf)), Zone::Graveyard(P0));
    let field = |t: &TestGame, n: &str| on_field(t, n).len();
    assert_eq!(field(&t, "Warship Flight Crew"), 1);
    assert_eq!(field(&t, "Goblin Piker"), 1);
    assert_eq!(field(&t, "Grizzly Bears"), 0);
    // Declined: nothing returns.
    let (mut t, worf) = setup();
    cast(&mut t, false, worf);
    assert!(t.on_battlefield(worf));
    assert_eq!(field(&t, "Goblin Piker"), 0);
    // Nothing to sacrifice.
    let mut t = main_phase(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.graveyard(P0, "Goblin Piker");
    cast(&mut t, true, bears);
    assert!(t.on_battlefield(bears));
    assert_eq!(field(&t, "Goblin Piker"), 0);
}

/// `p` gains control of the permanent for good.
pub fn steal(t: &mut TestGame, id: ObjectId, p: PlayerId) {
    let mut ctx = Ctx::new(None, p);
    ctx.set_var(vars::USER + 1, vec![Entity::Object(id)]);
    t.g.exec(
        &Effect::GainControl {
            what: Sel::Var(vars::USER + 1),
            who: PlayerRef::You,
            duration: Duration::Permanent,
        },
        &mut ctx,
    );
    t.g.recompute();
    assert_eq!(t.g.obj(id).controller, p);
}

pub fn exile(t: &mut TestGame, id: ObjectId) {
    t.g.move_object(id, Zone::Exile, MoveCause::Effect, Some(P0));
    t.settle();
}

pub const BEAM: CastMethod = CastMethod::Keyword(KeywordKind::BeamMeUp);
