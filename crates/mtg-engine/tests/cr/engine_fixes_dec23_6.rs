//! Engine fixes of item engine-fixes-dec23-6: a melded or merged permanent counted as one
//! object or as its cards, the defending player no attacking creature says, a discarded card
//! in a hidden zone, the choice made as a copy of Primal Clay enters, draws replaced ("if you
//! don't draw a card this way"), a spell cast from an opponent's hand, and payments with
//! several mana abilities that need each other or cost mana.

use crate::r601_audit_common::can_cast;
use crate::r614_audit_common::{cast_resolve, mana_for, obj, supported};
use mtg_engine::card::card;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::Variant;
use mtg_engine::mana::{ManaCost, SpendContext};
use mtg_engine::mana_abilities::{pay_mana, plan_payment};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Graf Rats and Midnight Scavengers melded into Chittering Host under `p`'s control.
fn chittering_host(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let rats = t.exile(p, "Graf Rats");
    let scavengers = t.exile(p, "Midnight Scavengers");
    let back = card("Chittering Host");
    let host = merge::meld(&mut t.g, rats, scavengers, back, p).expect("meld");
    t.g.recompute();
    t.g.flush_events();
    t.resolve_all();
    host
}

/// A merged permanent of two cards: Cubwarden's mutating spell on a Hill Giant.
fn merged(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let giant = t.battlefield(p, "Hill Giant");
    let cub = t.exile(p, "Cubwarden");
    merge::merge(&mut t.g, cub, giant, true);
    t.g.recompute();
    t.settle();
    giant
}

/// The tokens named `name` on the battlefield.
fn tokens(t: &TestGame, name: &str) -> Vec<ObjectId> {
    t.named_on_battlefield(&format!("{name} Token"))
}

fn creatures(t: &TestGame, p: PlayerId) -> usize {
    let theirs = t.g.permanents().filter(|o| o.controller == p);
    theirs.filter(|o| o.chars.is_creature()).count()
}

// --- 1. Objects and cards that changed zones -------------------------------------------------

#[test]
fn a_melded_or_merged_permanent_destroyed_this_way_is_one_creature() {
    cr!("713.8e", "731.3");
    // One melded or merged permanent and one Grizzly Bears: two creatures.
    for make in [chittering_host, merged] {
        // "You gain 1 life for each creature destroyed this way."
        let mut t = main_phase();
        make(&mut t, P1);
        t.battlefield(P1, "Grizzly Bears");
        cast_resolve(&mut t, P0, "Fumigate", &[]);
        assert_eq!(creatures(&t, P1), 0);
        assert_eq!(t.graveyard_size(P1), 3);
        assert_eq!(t.life(P0), 22);
        // "Sacrifice all creatures you control, then create that many 4/4 red Hellion creature
        // tokens."
        let mut t = main_phase();
        make(&mut t, P0);
        t.battlefield(P0, "Grizzly Bears");
        cast_resolve(&mut t, P0, "Hellion Eruption", &[]);
        assert_eq!(creatures(&t, P0), 2, "{}", t.dump_log());
        // "Exile all creatures. Incubate X, where X is the number of creatures exiled this way."
        let mut t = main_phase();
        make(&mut t, P1);
        t.battlefield(P1, "Grizzly Bears");
        cast_resolve(&mut t, P0, "Sunfall", &[]);
        let incubators = tokens(&t, "Incubator");
        assert_eq!(incubators.len(), 1);
        assert_eq!(t.counters(incubators[0], types::counters::PLUS1), 2);
    }
}

#[test]
fn god_eternal_bontu_draws_a_card_for_each_permanent_sacrificed() {
    cr!("713.8e");
    let mut t = main_phase();
    let host = chittering_host(&mut t, P0);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[obj(host), obj(bears)]);
    cast_resolve(&mut t, P0, "God-Eternal Bontu", &[]);
    assert_eq!(t.graveyard_size(P0), 3, "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), 2, "{}", t.dump_log());
}

#[test]
fn cards_returned_to_your_hand_this_way_are_counted_as_cards() {
    cr!("713.8e", "731.3");
    ruling!(
        "Paradoxical Outcome",
        "If a melded or merged permanent is returned to your hand this way, you'll draw a card for each of its components that are cards."
    );
    // Two cards of the one permanent, and the Bears: three cards returned, three drawn.
    for make in [chittering_host, merged] {
        let mut t = TestGame::new(2);
        let one = make(&mut t, P0);
        let bears = t.battlefield(P0, "Grizzly Bears");
        supported("Paradoxical Outcome");
        mana_for(&mut t, P0, "Paradoxical Outcome");
        let spell = t.hand(P0, "Paradoxical Outcome");
        t.set_step(P0, Step::PrecombatMain);
        t.answer_targets(P0, &[obj(one), obj(bears)]);
        t.cast(P0, spell).go();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), 6, "{}", t.dump_log());
    }
}

// --- 2. The defending player without an attacking creature -----------------------------------

#[test]
fn the_controller_chooses_the_defending_player_of_an_equipped_creature_that_isnt_attacking() {
    cr!("508.5a");
    supported("Kusari-Gama");
    // P0 attacks P1 and P2 with others, and the equipped Prodigal Sorcerer ("{T}: ~ deals 1
    // damage to any target.") pings the creature P2 blocks with. No creature Kusari-Gama's
    // ability refers to is attacking, so P0 chooses which defending player it means.
    for (chosen, damaged) in [(P1, [1, 0]), (P2, [0, 1])] {
        let mut t = TestGame::new(3);
        let home = t.battlefield(P0, "Prodigal Sorcerer");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let gama = t.battlefield(P0, "Kusari-Gama");
        assert!(t.g.attach(gama, obj(home)));
        let wall = t.battlefield(P2, "Wall of Stone");
        let theirs = [P1, P2].map(|p| t.battlefield(p, "Ancient Brontodon"));
        t.set_step(P0, Step::BeginningOfCombat);
        let attacks = vec![(bears, Entity::Player(P1)), (giant, Entity::Player(P2))];
        t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attacks));
        t.answer(
            P2,
            DecisionKind::Blockers,
            Answer::Blockers(vec![(wall, giant)]),
        );
        t.advance_to(P0, Step::DeclareBlockers);
        t.answer_choose(P0, &[Entity::Player(chosen)]);
        t.activate(P0, home, 0, &[obj(wall)]).unwrap();
        t.resolve_all();
        let damage = theirs.map(|o| t.obj_now(o).damage);
        assert_eq!(damage, damaged, "{chosen:?}: {}", t.dump_log());
    }
}

#[test]
fn an_effect_on_attacking_creatures_needs_no_choice_of_defending_player() {
    // "Each attacking creature gets +1/+0 until end of turn for each nonbasic land defending
    // player controls."
    cr!("508.5", "508.5a");
    supported("Mercadia's Downfall");
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Mutavault");
    t.lands(P2, "Mishra's Factory", 2);
    mana_for(&mut t, P0, "Mercadia's Downfall");
    let downfall = t.hand(P0, "Mercadia's Downfall");
    t.set_step(P0, Step::BeginningOfCombat);
    let attacks = vec![(bears, Entity::Player(P1)), (giant, Entity::Player(P2))];
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attacks));
    t.advance_to(P0, Step::DeclareAttackers);
    t.cast(P0, downfall).go();
    t.resolve_all();
    assert_eq!(
        (t.pt(bears), t.pt(giant)),
        ((3, 2), (5, 3)),
        "{}",
        t.dump_log()
    );
    let which = |(_, d): &(PlayerId, Decision)| {
        matches!(d, Decision::ChooseEntities { candidates, .. }
            if candidates.contains(&Entity::Player(P1)))
    };
    assert!(!t.offered().iter().any(which), "{:?}", t.offered());
}

// --- 3. A discarded card in a hidden zone ----------------------------------------------------

#[test]
fn an_effect_doesnt_know_the_card_it_had_discarded_onto_the_library() {
    cr!("701.9c");
    supported("Library of Leng");
    // Neither "a land card" nor "a nonland card" describes a card whose characteristics are
    // undefined.
    for leng in [false, true] {
        for (found, land) in [("Forest", true), ("Hill Giant", false)] {
            for (name, asks_land) in [("Silvan Reveler", true), ("Raffine's Informant", false)] {
                let mut t = TestGame::new(2);
                if leng {
                    t.battlefield(P0, "Library of Leng");
                    t.answer_yes(P0, true);
                }
                t.library_top(P0, "Island");
                let card = t.hand(P0, found);
                t.answer_choose(P0, &[obj(card)]);
                let creature = cast_resolve(&mut t, P0, name, &[]);
                let what = format!("{name}, {found}, {leng}: {}", t.dump_log());
                assert_eq!(
                    t.in_graveyard(P0, found) || t.on_battlefield(card),
                    !leng,
                    "{what}"
                );
                let done = if asks_land {
                    // "If you discard a land card this way, put it from your graveyard onto the
                    // battlefield tapped."
                    t.on_battlefield(card)
                } else {
                    // Connive: "If you discarded a nonland card, put a +1/+1 counter on it."
                    t.counters(t.g.current(creature), types::counters::PLUS1) == 1
                };
                assert_eq!(done, !leng && land == asks_land, "{what}");
            }
        }
    }
}

// --- 4. The choice of a copy of Primal Clay --------------------------------------------------

#[test]
fn a_cursed_mirror_that_copied_primal_clay_stays_what_its_choice_made_it() {
    cr!("613.2a", "614.12", "707.2", "205.1b");
    interp!("as-enters-choice-outlasts-the-copy-effect");
    ruling!(
        "Cursed Mirror",
        "Any \"As [this creature] enters the battlefield\" or \"[This creature] enters the battlefield with\" abilities of the copied creature will also work."
    );
    use mtg_engine::keywords::KeywordKind::*;
    for name in ["Primal Clay", "Primal Plasma"] {
        supported(name);
        for (pick, pt, keyword) in [
            (0, (3, 3), None),
            (1, (2, 2), Some(Flying)),
            (2, (1, 6), Some(Defender)),
        ] {
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            t.answer(P1, DecisionKind::Option, Answer::Index(0));
            let clay = cast_resolve(&mut t, P1, name, &[]);
            let clay = t.g.current(clay);
            t.set_step(P0, Step::PrecombatMain);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(clay)]);
            t.answer(P0, DecisionKind::Option, Answer::Index(pick));
            let mirror = cast_resolve(&mut t, P0, "Cursed Mirror", &[]);
            t.advance_to(P1, Step::Upkeep);
            let now = t.obj_now(t.g.current(mirror));
            let what = format!("{name} {pick}: {}", t.dump_log());
            assert_eq!(now.chars.name.as_str(), "Cursed Mirror", "{what}");
            assert!(
                now.chars.is_creature() && now.is(types::CardType::Artifact),
                "{what}"
            );
            assert!(!now.has_keyword(Haste), "{what}");
            for k in [Flying, Defender] {
                assert_eq!(now.has_keyword(k), keyword == Some(k), "{what}");
            }
            assert_eq!(t.pt(t.g.current(mirror)), pt, "{what}");
        }
    }
}

// --- 5. Draws replaced -----------------------------------------------------------------------

/// P0 with a library whose top cards are Forests, and Underrealm Lich ("If you would draw a
/// card, instead look at the top three cards of your library, then put one into your hand and
/// the rest into your graveyard.") if `lich`.
fn drawing(lich: bool) -> TestGame {
    let mut t = TestGame::new(2);
    for _ in 0..12 {
        t.library_top(P0, "Forest");
    }
    if lich {
        supported("Underrealm Lich");
        t.battlefield(P0, "Underrealm Lich");
    }
    t.set_step(P0, Step::PrecombatMain);
    t
}

#[test]
fn a_replaced_draw_isnt_a_card_drawn_this_way() {
    cr!("608.2c", "614.6", "121.2");
    interp!("put-a-card-this-way-asks-where-it-went");
    for lich in [false, true] {
        // "When this creature enters, draw a card if you control a creature with a counter on it.
        // If you don't draw a card this way, put a +1/+1 counter on this creature."
        for counter in [false, true] {
            let mut t = drawing(lich);
            let bears = t.battlefield(P0, "Grizzly Bears");
            if counter {
                t.g.add_counters(obj(bears), types::counters::CHARGE, 1, None);
            }
            let envoy = cast_resolve(&mut t, P0, "Trade Route Envoy", &[]);
            let got = t.counters(t.g.current(envoy), types::counters::PLUS1);
            assert_eq!(got, u32::from(lich || !counter), "{lich} {counter}");
            assert_eq!(t.hand_size(P0), usize::from(counter), "{lich} {counter}");
        }
        // "... you may draw X cards ... If you draw one or more cards this way, discard two
        // cards."
        let mut t = drawing(lich);
        t.answer_yes(P0, true);
        for l in ["Plains", "Island", "Swamp"] {
            t.lands(P0, l, 1);
        }
        t.lands(P0, "Wastes", 4);
        let archaic = t.hand(P0, "Transcendent Archaic");
        supported("Transcendent Archaic");
        t.cast(P0, archaic).go();
        t.resolve_all();
        assert_eq!(
            t.hand_size(P0),
            if lich { 3 } else { 1 },
            "{}",
            t.dump_log()
        );
        // "Whenever ~ attacks, draw cards equal to the number of cards in defending player's
        // hand minus the number of cards in your hand. If you didn't draw cards this way, you
        // may put a creature card from your hand onto the battlefield."
        supported("Mr. Foxglove");
        let mut t = drawing(lich);
        let fox = t.battlefield(P0, "Mr. Foxglove");
        t.hand(P0, "Grizzly Bears");
        t.hand(P1, "Shock");
        t.hand(P1, "Shock");
        t.answer_yes(P0, true);
        t.set_step(P0, Step::BeginningOfCombat);
        t.attack(&[(fox, Entity::Player(P1))], &[]);
        t.resolve_all();
        assert_eq!(
            t.named_on_battlefield("Grizzly Bears").len(),
            usize::from(lich)
        );
    }
}

/// Makes `card` its owner's commander, in a Commander game; its owner puts it into the command
/// zone instead of a hand or library if `command` (CR 903.9b).
fn commander(t: &mut TestGame, card: ObjectId, command: bool) {
    t.g.config.variant = Variant::Commander;
    t.g.obj_mut(card).is_commander = true;
    t.g.dirty = true;
    let owner = t.g.obj(card).owner;
    t.answer_yes(owner, command);
}

#[test]
fn a_commander_put_into_the_command_zone_wasnt_put_into_or_returned_to_the_hand() {
    cr!("608.2c", "614.6", "903.9b");
    interp!("put-a-card-this-way-asks-where-it-went");
    ruling!(
        "Puppet Master",
        "You only get the opportunity to pay {U}{U}{U} (and thus to return Puppet Master to its owner's hand) if the creature card actually gets returned to its owner's hand."
    );
    for command in [false, true] {
        // "... search your library for a Food card, reveal it, put it into your hand, then
        // shuffle. If you don't put a card into your hand this way, create a Food token."
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let food = t.library_top(P0, "Pizza Face, Gastromancer");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(food)]);
        mana_for(&mut t, P0, "Courier of Comestibles");
        let courier = t.hand(P0, "Courier of Comestibles");
        t.cast(P0, courier).go();
        commander(&mut t, food, command);
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Pizza Face, Gastromancer"), !command);
        let foods = tokens(&t, "Food").len();
        assert_eq!(foods, usize::from(command), "{}", t.dump_log());
        // "When enchanted creature dies, return that card to its owner's hand. If that card is
        // returned to its owner's hand this way, you may pay {U}{U}{U}. If you do, return this
        // card to its owner's hand."
        let mut t = main_phase();
        let hound = t.battlefield(P0, "Isamaru, Hound of Konda");
        cast_resolve(&mut t, P0, "Puppet Master", &[obj(hound)]);
        t.lands(P0, "Island", 3);
        // It stays in the graveyard (CR 903.9a) until the ability returns it.
        commander(&mut t, hound, false);
        t.answer_yes(P0, command);
        t.answer_yes(P0, true);
        t.g.destroy(hound, None);
        t.settle();
        t.resolve_all();
        let log = t.dump_log();
        assert_eq!(t.in_hand(P0, "Isamaru, Hound of Konda"), !command, "{log}");
        assert_eq!(t.in_hand(P0, "Puppet Master"), !command, "{log}");
    }
}

// --- 8. Spells cast from an opponent's hand --------------------------------------------------

/// P0's Sen Triplets lets them play cards from P1's hand this turn; it's P0's main phase.
pub fn sen_triplets(name: &str) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Sen Triplets");
    let theirs = t.hand(P1, name);
    t.advance_to(P0, Step::Upkeep);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    (t, theirs)
}

#[test]
fn a_spell_cast_from_an_opponents_hand_is_cast_from_anywhere_other_than_your_hand() {
    cr!("601.2a", "603.2", "601.2f", "402.1");
    ruling!(
        "Virulent Swipe",
        "or from your opponent\u{2019}s hand due to Sen Triplets"
    );
    for c in [
        "Vega, the Watcher",
        "Sage of the Beyond",
        "Shadow of the Goblin",
    ] {
        supported(c);
    }
    for own in [false, true] {
        // "Whenever you cast a spell from anywhere other than your hand, draw a card."
        let (mut t, theirs) = sen_triplets("Hill Giant");
        t.battlefield(P0, "Vega, the Watcher");
        t.battlefield(P0, "Shadow of the Goblin");
        let giant = if own {
            t.hand(P0, "Hill Giant")
        } else {
            theirs
        };
        mana_for(&mut t, P0, "Hill Giant");
        let before = t.hand_size(P0) - usize::from(own);
        t.cast(P0, giant).go();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), before + usize::from(!own), "own: {own}");
        assert_eq!(t.life(P1), if own { 20 } else { 19 }, "own: {own}");
        // "Spells you cast from anywhere other than your hand cost {2} less to cast."
        let (mut t, theirs) = sen_triplets("Hill Giant");
        t.battlefield(P0, "Sage of the Beyond");
        t.lands(P0, "Mountain", 2);
        let giant = if own {
            t.hand(P0, "Hill Giant")
        } else {
            theirs
        };
        assert_eq!(t.cast(P0, giant).try_go().is_ok(), !own, "own: {own}");
        // "Whenever you play a land ... from anywhere other than your hand".
        let (mut t, theirs) = sen_triplets("Forest");
        t.battlefield(P0, "Shadow of the Goblin");
        let forest = if own { t.hand(P0, "Forest") } else { theirs };
        t.play_land(P0, forest).unwrap();
        t.resolve_all();
        assert_eq!(t.life(P1), if own { 20 } else { 19 }, "own: {own}");
        // "If this spell was cast from anywhere other than your hand, put a +1/+1 counter on
        // that creature."
        let (mut t, theirs) = sen_triplets("Otterball Antics");
        let antics = if own {
            t.hand(P0, "Otterball Antics")
        } else {
            theirs
        };
        mana_for(&mut t, P0, "Otterball Antics");
        t.cast(P0, antics).go();
        t.resolve_all();
        let otter = tokens(&t, "Otter")[0];
        let counters = t.counters(otter, types::counters::PLUS1);
        assert_eq!(counters, u32::from(!own), "own: {own}");
    }
}

#[test]
fn wash_away_cant_counter_a_spell_cast_from_its_owners_hand_by_another_player() {
    cr!("601.2a", "115.1", "402.1");
    // "Counter target spell [that wasn't cast from its owner's hand]."
    let (mut t, theirs) = sen_triplets("Hill Giant");
    mana_for(&mut t, P0, "Hill Giant");
    let giant = t.cast(P0, theirs).go();
    let wash = t.hand(P0, "Wash Away");
    t.lands(P0, "Island", 1);
    assert!(t.cast(P0, wash).target(obj(giant)).try_go().is_err());
}

// --- 9. Payments with several mana abilities -------------------------------------------------

/// Whether P0 can pay `cost` (a planned payment); it's then made, on a copy of the game.
fn payable(t: &TestGame, cost: &str) -> bool {
    let c = ManaCost::parse(cost).unwrap();
    let spend = SpendContext::default();
    let planned = plan_payment(&t.g, P0, &c, &spend, None).is_some();
    let paid = pay_mana(&mut t.g.clone(), P0, &c, &spend, None).is_some();
    assert_eq!(planned, paid, "{cost}: planned {planned}, paid {paid}");
    planned
}

pub(crate) fn check(permanents: &[&str], yes: &[&str], no: &[&str]) {
    let mut t = TestGame::new(2);
    for p in permanents {
        supported(p);
        t.battlefield(P0, p);
    }
    for c in yes {
        assert!(payable(&t, c), "{permanents:?}: {c} should be payable");
    }
    for c in no {
        assert!(!payable(&t, c), "{permanents:?}: {c} shouldn't be payable");
    }
}

#[test]
fn the_permanent_that_gives_the_mana_ability_is_sacrificed_last() {
    cr!("605.3b", "601.2h", "613.1f");
    // "All Slivers have 'Sacrifice this permanent: Add {B}{B}.'"
    check(
        &["Basal Sliver", "Metallic Sliver"],
        &["{B}{B}{B}{B}", "{B}{B}"],
        &["{B}{B}{B}{B}{B}"],
    );
    check(
        &["Metallic Sliver", "Basal Sliver"],
        &["{B}{B}{B}{B}"],
        &["{5}"],
    );
    check(
        &["Basal Sliver", "Basal Sliver"],
        &["{B}{B}{B}{B}"],
        &["{5}"],
    );
    check(
        &["Basal Sliver", "Metallic Sliver", "Basal Sliver"],
        &["{B}{B}{B}{B}{B}{B}"],
        &["{7}"],
    );
}

#[test]
fn a_payment_with_several_mana_abilities_that_cost_mana() {
    cr!("605.3a", "601.2g", "106.4");
    let signets = ["Izzet Signet", "Golgari Signet"];
    // {1} for each: two lands.
    let with = |more: &[&'static str]| [&signets[..], more].concat();
    check(
        &with(&["Wastes", "Wastes"]),
        &["{U}{R}{B}{G}", "{U}{B}", "{4}"],
        &["{U}{U}", "{5}", "{W}"],
    );
    // One land: the Izzet Signet's {U} pays for the Golgari Signet.
    check(
        &with(&["Wastes"]),
        &["{R}{B}{G}", "{U}{B}{G}", "{U}{R}{B}"],
        &["{U}{R}{B}{G}", "{4}"],
    );
    check(&with(&["Sol Ring"]), &["{U}{R}{B}{G}"], &["{5}"]);
    check(&with(&[]), &[], &["{1}"]);
    // The Island is needed for its {U}: the Wastes and a Signet pay for the Signets.
    check(
        &with(&["Island", "Wastes"]),
        &["{U}{U}{B}{G}", "{U}{U}{R}{B}"],
        &["{U}{U}{U}"],
    );
    // Three of them.
    check(
        &with(&["Selesnya Signet", "Wastes"]),
        &["{U}{B}{W}{G}", "{R}{B}{W}"],
        &["{U}{R}{B}{G}{W}"],
    );
    let filters = ["Fetid Heath", "Mystic Gate", "Plains"];
    check(&filters, &["{B}{U}{U}", "{W}{B}{1}"], &["{B}{U}{U}{1}"]);
    // "{1}: Add one mana of any color. Activate only once each turn."
    let scarecrows = [["Shire Scarecrow"; 3], ["Swamp"; 3]].concat();
    check(&scarecrows, &["{R/G}{R/G}{R/G}"], &["{R/G}{R/G}{R/G}{B}"]);
}

// --- 10. Costs that depend on choices -------------------------------------------------------

/// Whether `card` is among the spells P0 could cast now.
fn listed(t: &mut TestGame, card: ObjectId) -> bool {
    can_cast(t, P0, card, CastMethod::Normal)
}

/// The fewest times each optional cost P0 was asked about must be paid.
fn least_asked(t: &TestGame) -> Vec<(String, u32)> {
    let min = |(_, d): &(PlayerId, Decision)| match d {
        Decision::OptionalCost { name, min, .. } => Some((name.clone(), *min)),
        _ => None,
    };
    t.asked().iter().filter_map(min).collect()
}

#[test]
fn life_paid_for_mana_isnt_there_to_be_paid_for_a_target() {
    cr!("119.4", "601.2c", "601.2f", "601.2h");
    interp!("unaffordable-choices-arent-offered");
    // Terror of the Peaks: "Spells your opponents cast that target this creature cost an
    // additional 3 life to cast." Gut Shot's {R/P} costs 2 life without a Mountain.
    for (life, mountain, offered) in [(4, 0, false), (5, 0, true), (3, 1, true), (2, 1, false)] {
        let mut t = main_phase();
        let terror = t.battlefield(P1, "Terror of the Peaks");
        t.lands(P0, "Mountain", mountain);
        t.g.players[0].life = life;
        let shot = t.hand(P0, "Gut Shot");
        assert!(listed(&mut t, shot));
        t.cast(P0, shot).go();
        let candidates = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates),
            _ => None,
        });
        let has = candidates.unwrap().contains(&obj(terror));
        assert_eq!(has, offered, "{life} life, {mountain} Mountains");
    }
    // Electrolyze with Mana Confluence ("{T}, Pay 1 life: Add one mana of any color.") and 3
    // life: any targets but Terror of the Peaks.
    let mut t = main_phase();
    let terror = t.battlefield(P1, "Terror of the Peaks");
    for l in ["Mana Confluence", "Mountain", "Island"] {
        t.battlefield(P0, l);
    }
    t.g.players[0].life = 3;
    let spell = t.hand(P0, "Electrolyze");
    assert!(listed(&mut t, spell));
    let spell = t.cast(P0, spell).go();
    let chosen = &t.obj(spell).stack.as_ref().unwrap().chosen;
    let all: Vec<Entity> = chosen.iter().flat_map(|m| m.targets.concat()).collect();
    assert!(!all.is_empty() && !all.contains(&obj(terror)), "{all:?}");
}

#[test]
fn a_gift_without_which_there_is_no_target_is_promised_by_default() {
    cr!("601.2b", "601.2c", "702.174a");
    interp!("unaffordable-choices-arent-offered");
    // "Return target creature an opponent controls ... If the gift was promised, instead return
    // target nonland permanent an opponent controls".
    for (theirs, needed) in [("Bonesplitter", 1), ("Grizzly Bears", 0)] {
        let mut t = main_phase();
        let permanent = t.battlefield(P1, theirs);
        t.lands(P0, "Island", 1);
        let maw = t.hand(P0, "Into the Flood Maw");
        assert!(listed(&mut t, maw));
        t.cast(P0, maw).go();
        let mins: Vec<u32> = least_asked(&t).into_iter().map(|(_, m)| m).collect();
        assert_eq!(mins, [needed], "{theirs}");
        t.resolve_all();
        assert!(!t.on_battlefield(permanent), "{theirs}");
        assert_eq!(tokens(&t, "Fish").len() as u32, needed, "{theirs}");
    }
}

#[test]
fn a_splice_without_which_the_spell_cant_be_paid_for_is_made_by_default() {
    cr!("601.2b", "601.2f", "702.47a", "702.47b");
    interp!("unaffordable-choices-arent-offered");
    // Killian: "Spells you cast that target a creature cost {2} less to cast." Kodama's Reach
    // ({2}{G}) targets one only with Kodama's Might ({G}) spliced onto it: {G}{G}.
    for (forests, castable, needed) in [(1, false, 0), (2, true, 1), (4, true, 0)] {
        let mut t = main_phase();
        let killian = t.battlefield(P0, "Killian, Ink Duelist");
        t.lands(P0, "Forest", forests);
        let reach = t.hand(P0, "Kodama's Reach");
        t.hand(P0, "Kodama's Might");
        assert_eq!(t.cast(P0, reach).try_go().is_ok(), castable, "{forests}");
        if castable {
            assert_eq!(
                least_asked(&t),
                [("splice".to_string(), needed)],
                "{forests}"
            );
            assert_eq!(t.pt(killian), (2, 2));
            t.resolve_all();
            let size = if needed == 1 { (4, 4) } else { (2, 2) };
            assert_eq!(t.pt(killian), size, "{forests}");
        }
    }
    // Hinata: "Spells you cast cost {1} less to cast for each target." With Torrent of Stone
    // ("Splice onto Arcane—Sacrifice two Mountains"), Kodama's Reach costs {1}{G}.
    // One Mountain is tapped, so there's no more than two mana.
    for hinata in [false, true] {
        let mut t = main_phase();
        if hinata {
            t.battlefield(P0, "Hinata, Dawn-Crowned");
        }
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Forest", 1);
        let mountains = [0, 1].map(|_| t.battlefield(P0, "Mountain"));
        t.g.tap(mountains[0]);
        let reach = t.hand(P0, "Kodama's Reach");
        t.hand(P0, "Torrent of Stone");
        assert_eq!(listed(&mut t, reach), hinata);
        t.answer_targets(P0, &[obj(bears)]);
        assert_eq!(t.cast(P0, reach).try_go().is_ok(), hinata);
        t.resolve_all();
        assert_eq!(!t.on_battlefield(bears), hinata);
    }
    // Evermind ("Splice onto Arcane {1}{U}") is offered though only the target of Torrent of
    // Stone, offered after it, leaves it payable: {2}{G} + {1}{U} - {1} with four lands.
    let mut t = main_phase();
    t.battlefield(P0, "Hinata, Dawn-Crowned");
    t.battlefield(P1, "Grizzly Bears");
    for l in ["Forest", "Island", "Mountain", "Mountain"] {
        t.battlefield(P0, l);
    }
    let reach = t.hand(P0, "Kodama's Reach");
    t.hand(P0, "Evermind");
    t.hand(P0, "Torrent of Stone");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.cast(P0, reach).go();
    let min = |(_, d): &(PlayerId, Decision)| match d {
        Decision::OptionalCost { source, min, .. } => {
            Some((t.obj(*source).chars.name.to_string(), *min))
        }
        _ => None,
    };
    let asked: Vec<(String, u32)> = t.asked().iter().filter_map(min).collect();
    let splice = |card: &str, min| (card.to_string(), min);
    assert_eq!(
        asked,
        [splice("Evermind", 0), splice("Torrent of Stone", 1)]
    );
}

#[test]
fn an_optional_cost_no_target_leaves_payable_isnt_offered() {
    cr!("601.2b", "601.2f", "118.3", "702.33a");
    interp!("unaffordable-choices-arent-offered");
    // Hinata: "Spells your opponents cast cost {1} more to cast for each target." Into the Roil
    // ({1}{U}, kicker {1}{U}) with only an opponent's Hinata to return.
    for (islands, offered) in [(3, false), (4, false), (5, true)] {
        let mut t = main_phase();
        let hinata = t.battlefield(P1, "Hinata, Dawn-Crowned");
        t.lands(P0, "Island", islands);
        let roil = t.hand(P0, "Into the Roil");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, roil).go();
        assert_eq!(!least_asked(&t).is_empty(), offered, "{islands} Islands");
        t.resolve_all();
        assert!(!t.on_battlefield(hinata));
    }
    // Replicate: Pyromatics {1}{R}, "Replicate {1}{R}".
    let mut t = main_phase();
    t.battlefield(P1, "Hinata, Dawn-Crowned");
    t.lands(P0, "Mountain", 4);
    let spell = t.hand(P0, "Pyromatics");
    t.cast(P0, spell).go();
    assert!(least_asked(&t).is_empty(), "{:?}", least_asked(&t));
}

#[test]
fn a_cost_a_spell_needs_is_needed_beside_one_a_permanent_gives_it() {
    cr!("601.2b", "601.2f", "702.56a");
    // March of Otherworldly Light ({X}{W}): "you may exile any number of white cards from your
    // hand. This spell costs {2} less to cast for each card exiled this way." To exile a
    // creature with mana value 2 with one Plains, one card. Djinn Illuminatus gives it
    // replicate.
    for djinn in [false, true] {
        let mut t = main_phase();
        if djinn {
            t.battlefield(P0, "Djinn Illuminatus");
        }
        t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Plains", 1);
        let march = t.hand(P0, "March of Otherworldly Light");
        t.hand(P0, "Savannah Lions");
        assert!(listed(&mut t, march));
        t.cast(P0, march).go();
        assert!(
            t.in_exile("Savannah Lions"),
            "{djinn}: {:?}",
            least_asked(&t)
        );
        t.resolve_all();
        assert!(t.in_exile("Grizzly Bears"), "{djinn}");
    }
}

#[test]
fn a_reduction_for_mana_value_counts_x() {
    cr!("202.3e", "107.3a", "601.2b", "601.2f");
    // The Scarlet Witch: "Instant and sorcery spells you cast with mana value 4 or greater cost
    // {X} less to cast, where X is The Scarlet Witch's power." March of
    // Otherworldly Light {X}{W} with X = 4 costs {2}{W}.
    let mut t = main_phase();
    t.battlefield(P0, "The Scarlet Witch");
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Plains", 3);
    let march = t.hand(P0, "March of Otherworldly Light");
    assert!(listed(&mut t, march));
    t.cast(P0, march).x(4).target(obj(giant)).go();
    t.resolve_all();
    assert!(t.in_exile("Hill Giant"), "{}", t.dump_log());
    // Without her, X can be at most 2.
    let mut t = main_phase();
    t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Plains", 3);
    let march = t.hand(P0, "March of Otherworldly Light");
    assert!(!listed(&mut t, march));
    // While costs are announced: Comet Storm {X}{R}{R} ("Multikicker {1}") with two Mountains
    // and a Witch with power 3, kicked once: {1}{R}{R} for X = 0, but {R}{R} for X = 2.
    let mut t = main_phase();
    let witch = t.battlefield(P0, "The Scarlet Witch");
    t.g.add_counters(obj(witch), types::counters::PLUS1, 1, None);
    t.lands(P0, "Mountain", 2);
    let storm = t.hand(P0, "Comet Storm");
    assert!(listed(&mut t, storm));
    t.cast(P0, storm).go();
    assert_eq!(least_asked(&t), [("multikicker".to_string(), 0)]);
}
