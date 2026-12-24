//! Situations of RulesGuru's questions of batch rg-10 (docs/rulesguru/README.md), in our own
//! words: replacement effects that modify how permanents enter the battlefield.

use crate::r_residue_counters_common::*;
use crate::r_s01_common::tokens;
use crate::r_s05_common::colors;
use crate::r_s24_common::choose_creature_type;
use mtg_engine::decision::Answer;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color, ColorSet};
use mtg_engine::*;

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The one permanent with this name.
fn the(t: &TestGame, name: &str) -> ObjectId {
    let on = t.named_on_battlefield(name);
    assert_eq!(on.len(), 1, "{name}: {on:?}");
    on[0]
}

#[test]
fn traxos_returned_from_a_yixlid_jailer_graveyard_enters_tapped() {
    cr!("614.12", "113.6h");
    rulesguru!(197);
    ruling!(
        "Yixlid Jailer",
        "What matters is that these cards will have these abilities on the battlefield."
    );
    supported("Traxos, Scourge of Kroog");
    let mut t = game();
    t.battlefield(P1, "Yixlid Jailer");
    let traxos = t.graveyard(P0, "Traxos, Scourge of Kroog");
    cast_new(&mut t, P0, "Zombify", &[obj(traxos)]);
    t.resolve_all();
    assert!(tapped(&t, the(&t, "Traxos, Scourge of Kroog")));
}

#[test]
fn rusted_relic_enters_tapped_when_it_enters_as_a_creature() {
    cr!("614.12");
    rulesguru!(298);
    supported("Rusted Relic");
    supported("Kinjalli's Sunwing");
    // "This artifact is a 5/5 Golem artifact creature as long as you control three or more
    // artifacts": with three others it would exist as a creature on the battlefield.
    for (others, creature) in [(3, true), (1, false)] {
        let mut t = game();
        t.battlefield(P1, "Kinjalli's Sunwing");
        for _ in 0..others {
            t.battlefield(P0, "Mind Stone");
        }
        cast_new(&mut t, P0, "Rusted Relic", &[]);
        t.resolve_all();
        let relic = the(&t, "Rusted Relic");
        assert_eq!(t.obj_now(relic).is_creature(), creature);
        assert_eq!(tapped(&t, relic), creature);
    }
}

#[test]
fn a_god_without_devotion_doesnt_enter_as_a_creature() {
    cr!("614.12");
    rulesguru!(679);
    ruling!(
        "Erebos, God of the Dead",
        "Because replacement effects are considered before the God is on the battlefield, the mana symbols in its mana cost won't be counted when determining this."
    );
    supported("Erebos, God of the Dead");
    // The others' devotion to black: none; four, which Erebos's own {B} makes five, but only
    // once it's on the battlefield; six.
    let merchant = "Gray Merchant of Asphodel";
    for (others, creature, enters_tapped) in [
        (&[][..], false, false),
        (&[merchant, merchant], true, false),
        (&[merchant, merchant, "Vampire Nighthawk"], true, true),
    ] {
        let mut t = game();
        t.battlefield(P1, "Urabrask the Hidden");
        for name in others {
            t.battlefield(P0, name);
        }
        cast_new(&mut t, P0, "Erebos, God of the Dead", &[]);
        t.resolve_all();
        let erebos = the(&t, "Erebos, God of the Dead");
        assert_eq!(t.obj_now(erebos).is_creature(), creature, "{others:?}");
        assert_eq!(tapped(&t, erebos), enters_tapped, "{others:?}");
    }
}

#[test]
fn devouring_both_paragons_still_leaves_their_counters() {
    cr!("614.12", "614.12a", "616.1", "702.82a");
    rulesguru!(384);
    interp!("entry-effects-of-a-leaving-source");
    supported("Thunder-Thrash Elder");
    // Devour 3 on both Paragons is six counters, and the Paragons give one each.
    let mut t = game();
    let a = t.battlefield(P0, "Bramblewood Paragon");
    let b = t.battlefield(P0, "Bramblewood Paragon");
    t.answer_choose(P0, &[obj(a), obj(b)]);
    cast_new(&mut t, P0, "Thunder-Thrash Elder", &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
    assert_eq!(plus1(&t, the(&t, "Thunder-Thrash Elder")), 8);
}

#[test]
fn body_double_can_copy_a_card_returning_with_it() {
    cr!("614.12a", "614.13a", "707.2");
    rulesguru!(428);
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    supported("Ever After");
    supported("Body Double");
    // The choice is made while both cards are still in the graveyard, and moves nothing.
    let mut t = game();
    let merfolk = t.graveyard(P0, "Merfolk of the Pearl Trident");
    let double = t.graveyard(P0, "Body Double");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(merfolk)]);
    cast_slots(&mut t, P0, "Ever After", &[&[obj(merfolk), obj(double)]]);
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Merfolk of the Pearl Trident").len(),
        2
    );
    let double = t.g.current(double);
    let o = t.obj_now(double);
    assert_eq!(o.chars.name, "Merfolk of the Pearl Trident");
    assert!(o.chars.has_subtype("Merfolk") && o.chars.has_subtype("Zombie"));
    let mut blue_black = ColorSet::single(Color::Blue);
    blue_black.insert(Color::Black);
    assert_eq!(colors(&t, double), blue_black);
}

#[test]
fn three_counters_for_blaster_from_a_biomancer_and_michelangelo() {
    cr!("614.12", "614.5", "616.2", "122.6");
    rulesguru!(447);
    ruling!(
        "Michelangelo, Weirdness to 11",
        "If a creature you control would enter the battlefield with a number of +1/+1 counters on it, it enters with that many plus one instead."
    );
    ruling!(
        "Blaster, Combat DJ // Blaster, Morale Booster",
        "Converting into Blaster, Morale Booster from Blaster, Combat DJ does not cause it to get counters from its modular ability."
    );
    supported("Michelangelo, Weirdness to 11");
    supported("Blaster, Combat DJ");
    // Blaster gives modular to other artifact creatures, not to itself: two counters from
    // Master Biomancer, "plus one" from Michelangelo.
    let mut t = game();
    t.battlefield(P0, "Michelangelo, Weirdness to 11");
    t.battlefield(P0, "Master Biomancer");
    cast_new(&mut t, P0, "Blaster, Combat DJ", &[]);
    t.resolve();
    let front = "Blaster, Combat DJ";
    assert_eq!(plus1(&t, the(&t, front)), 3);
    // "Whenever you put one or more +1/+1 counters on Blaster, convert it." (CR 122.6)
    t.resolve_all();
    assert!(t.named_on_battlefield(front).is_empty());
    assert_eq!(plus1(&t, the(&t, "Blaster, Morale Booster")), 3);
}

#[test]
fn counters_from_a_biomancer_trigger_the_entering_creatures_own_abilities() {
    cr!("122.6", "122.6a", "603.6d", "614.1d");
    ruling!(
        "Fathom Mage",
        "If Fathom Mage enters with a +1/+1 counter on it (perhaps due to Master Biomancer), its last ability will trigger once for each +1/+1 counter it entered with."
    );
    // Entering "as a Mutant" is part of the same event as entering with the counters.
    for (name, triggers) in [
        ("Fathom Mage", 2),
        ("Exemplar of Light", 1),
        ("Blaster, Combat DJ", 1),
    ] {
        supported(name);
        let mut t = game();
        t.battlefield(P0, "Master Biomancer");
        let c = t.enter(P0, name);
        t.settle();
        assert_eq!(plus1(&t, c), 2, "{name}");
        assert!(t.g.obj(c).chars.has_subtype("Mutant"), "{name}");
        assert_eq!(t.stack_len(), triggers, "{name}");
    }
}

#[test]
fn creatures_entering_together_as_mutants_enter_in_one_event() {
    cr!("603.2c", "603.6a", "603.6d", "614.1d");
    ruling!(
        "Soul Warden",
        "If this creature enters at the same time as one or more other creatures, its ability will trigger for each of those other creatures."
    );
    supported("Kambal, Profiteering Mayor");
    supported("Soul Warden");
    // Kambal: "Whenever one or more tokens you control enter, each opponent loses 1 life and
    // you gain 1 life." Once for the two Soldiers, though Master Biomancer's effect has each
    // of them enter as a Mutant.
    let mut t = game();
    t.battlefield(P0, "Master Biomancer");
    t.battlefield(P0, "Kambal, Profiteering Mayor");
    cast_new(&mut t, P0, "Raise the Alarm", &[]);
    t.resolve();
    let soldiers = tokens(&t, P0);
    assert_eq!(soldiers.len(), 2);
    for s in soldiers {
        assert_eq!(plus1(&t, s), 2);
        assert!(t.g.obj(s).chars.has_subtype("Mutant"));
    }
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (21, 19));

    // Each of two Soul Wardens sees the other one enter.
    let mut t = game();
    t.battlefield(P0, "Master Biomancer");
    enter_together(&mut t, &[(P0, "Soul Warden"), (P0, "Soul Warden")]);
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
}

#[test]
fn dearly_departed_leaving_the_graveyard_still_gives_a_human_entering_with_it_a_counter() {
    cr!("614.4", "614.12", "113.6b");
    rulesguru!(451);
    supported("Dearly Departed");
    let mut t = game();
    let departed = t.graveyard(P0, "Dearly Departed");
    let human = t.graveyard(P0, "Cabal Evangel");
    cast_slots(&mut t, P0, "Ever After", &[&[obj(departed), obj(human)]]);
    t.resolve_all();
    assert_eq!(plus1(&t, the(&t, "Cabal Evangel")), 1);
    assert_eq!(plus1(&t, the(&t, "Dearly Departed")), 0);
}

#[test]
fn dearly_departed_is_human_enough_only_if_it_is_one_on_the_battlefield() {
    cr!("614.12", "613.1d", "113.6b", "400.7");
    rulesguru!(653, 1018);
    ruling!(
        "Dearly Departed",
        "You'll consider any effects affecting a creature entering under your control."
    );
    ruling!(
        "Xenograft",
        "Replacement effects that modify creatures of a certain type as they enter the battlefield will apply (or not apply) after you apply this effect."
    );
    supported("Ashes of the Fallen");
    // Ashes of the Fallen makes it a Human only in the graveyard; Xenograft makes it one as it
    // would exist on the battlefield. The effect is that of the card in the graveyard, another
    // object than the permanent it becomes (CR 400.7), so it may be one about each Human.
    for (enchantment, counters) in [("Ashes of the Fallen", 0), ("Xenograft", 1)] {
        let mut t = game();
        choose_creature_type(&mut t, P0, "Human");
        t.enter(P0, enchantment);
        t.settle();
        let departed = t.graveyard(P0, "Dearly Departed");
        t.g.recompute();
        assert_eq!(
            t.obj_now(departed).chars.has_subtype("Human"),
            counters == 0
        );
        cast_new(&mut t, P0, "Resurrection", &[obj(departed)]);
        t.resolve_all();
        assert_eq!(
            plus1(&t, the(&t, "Dearly Departed")),
            counters,
            "{enchantment}"
        );
    }
}

#[test]
fn rhizome_lurcher_put_onto_the_battlefield_counts_itself_in_the_graveyard() {
    cr!("614.12", "614.1c");
    rulesguru!(554);
    ruling!(
        "Rhizome Lurcher",
        "If you return Rhizome Lurcher from your graveyard to the battlefield, its undergrowth ability counts itself."
    );
    supported("Rhizome Lurcher");
    let mut t = game();
    let lurcher = t.graveyard(P0, "Rhizome Lurcher");
    cast_new(&mut t, P0, "Fated Return", &[obj(lurcher)]);
    t.resolve_all();
    assert_eq!(plus1(&t, the(&t, "Rhizome Lurcher")), 1);
}

#[test]
fn a_devoured_sunwing_still_taps_the_creature_entering_with_the_devourer() {
    cr!("614.12", "614.12a", "702.82a");
    rulesguru!(607);
    interp!("entry-effects-of-a-leaving-source");
    supported("Preyseizer Dragon");
    supported("Show and Tell");
    let mut t = game();
    let sunwing = t.battlefield(P0, "Kinjalli's Sunwing");
    let dragon = t.hand(P0, "Preyseizer Dragon");
    let guard = t.hand(P1, "Nyxborn Seaguard");
    t.answer_yes(P0, true);
    t.answer_yes(P1, true);
    t.answer_choose(P0, &[obj(dragon)]);
    t.answer_choose(P0, &[obj(sunwing)]);
    t.answer_choose(P1, &[obj(guard)]);
    cast_new(&mut t, P0, "Show and Tell", &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(sunwing));
    assert_eq!(plus1(&t, the(&t, "Preyseizer Dragon")), 2);
    assert!(tapped(&t, the(&t, "Nyxborn Seaguard")));
    assert!(!tapped(&t, the(&t, "Preyseizer Dragon")));
}

/// P0 puts these cards onto the battlefield from the library with one Genesis Wave.
fn genesis_wave(t: &mut TestGame, cards: &[&str]) {
    let ids = stack_library(t, P0, cards);
    let fill = 4 - cards.len();
    // The rest of the revealed cards are filler, put into the graveyard.
    assert!(t.library_size(P0) >= fill + cards.len());
    t.lands(P0, "Forest", 7);
    let wave = t.hand(P0, "Genesis Wave");
    let es: Vec<Entity> = ids.iter().map(|i| obj(*i)).collect();
    t.answer(P0, DecisionKind::X, Answer::Number(4));
    t.cast(P0, wave).go();
    t.answer_choose_moved(P0, &es);
}

#[test]
fn phylactery_lich_entering_with_solemnity_still_puts_its_counter() {
    cr!("614.17a", "614.17d", "614.1c");
    rulesguru!(680);
    ruling!(
        "Solemnity",
        "If an artifact, creature, enchantment, or land would enter the battlefield with counters on it at the same time that Solemnity enters the battlefield, Solemnity doesn’t stop it from getting those counters."
    );
    supported("Phylactery Lich");
    supported("Solemnity");
    // Clockwork Beetle (0/0) gets the two +1/+1 counters it enters with as well.
    for cards in [
        ["Phylactery Lich", "Solemnity", "Clockwork Beetle"],
        ["Solemnity", "Phylactery Lich", "Clockwork Beetle"],
        ["Clockwork Beetle", "Solemnity", "Phylactery Lich"],
    ] {
        let mut t = game();
        let myr = t.battlefield(P0, "Alpha Myr");
        genesis_wave(&mut t, &cards);
        t.answer_choose(P0, &[obj(myr)]);
        t.resolve_all();
        the(&t, "Solemnity");
        assert_eq!(t.counters(myr, "phylactery"), 1, "{cards:?}");
        the(&t, "Phylactery Lich");
        assert_eq!(plus1(&t, the(&t, "Clockwork Beetle")), 2, "{cards:?}");
    }
}

#[test]
fn humility_entering_with_phylactery_lich_doesnt_yet_let_a_tatterkite_have_a_counter() {
    cr!("614.17a", "613.1f", "614.12");
    rulesguru!(682);
    ruling!(
        "Tatterkite",
        "Tatterkite's ability prevents any kind of counter from being placed on it, not just -1/-1 counters."
    );
    supported("Tatterkite");
    for cards in [
        ["Phylactery Lich", "Humility"],
        ["Humility", "Phylactery Lich"],
    ] {
        let mut t = game();
        let kite = t.battlefield(P0, "Tatterkite");
        genesis_wave(&mut t, &cards);
        t.answer_choose(P0, &[obj(kite)]);
        t.resolve_all();
        assert!(t.on_battlefield(kite));
        assert_eq!(t.counters(kite, "phylactery"), 0, "{cards:?}");
        // Under Humility the Lich has no "sacrifice this" ability.
        assert_eq!(t.pt(the(&t, "Phylactery Lich")), (1, 1));
    }
}

#[test]
fn a_suncleanser_devoured_in_the_event_still_stops_the_counter() {
    cr!("614.17a", "614.12a", "702.82a");
    rulesguru!(681);
    interp!("counter-choice-excludes-what-cant-have-them");
    supported("Suncleanser");
    supported("Skullmulcher");
    supported("Boneyard Parley");
    // The Suncleanser is on the battlefield as the event is about to happen, so its effect on
    // the Thresher exists for the counter that would be put on it, whichever of the two
    // entries is worked out first. A Sol Ring can have the counter.
    for mulcher_first in [true, false] {
        for ring in [false, true] {
            let mut t = game();
            let thresher = t.battlefield(P0, "Razorfield Thresher");
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
            t.answer_targets(P0, &[obj(thresher)]);
            let cleanser = t.enter(P0, "Suncleanser");
            t.resolve_all();
            let ring = ring.then(|| t.battlefield(P0, "Sol Ring"));
            let mut cards = [
                obj(t.graveyard(P0, "Phylactery Lich")),
                obj(t.graveyard(P0, "Skullmulcher")),
            ];
            if mulcher_first {
                cards.reverse();
            }
            cast_slots(&mut t, P0, "Boneyard Parley", &[&cards]);
            // P1 puts both in the first pile, which P0 takes.
            t.answer_choose_moved(P1, &cards);
            // The Thresher isn't among the artifacts to choose from.
            let choices = [Some(cleanser), ring];
            let order = if mulcher_first { [0, 1] } else { [1, 0] };
            for c in order.iter().filter_map(|i| choices[*i]) {
                t.answer_choose(P0, &[obj(c)]);
            }
            t.resolve();
            assert_eq!(
                plus1(&t, the(&t, "Skullmulcher")),
                1,
                "devoured the Suncleanser"
            );
            assert!(t.in_graveyard(P0, "Suncleanser"));
            assert_eq!(t.counters(thresher, "phylactery"), 0);
            if let Some(ring) = ring {
                assert_eq!(t.counters(ring, "phylactery"), 1);
            }
            t.resolve_all();
            assert_eq!(t.in_graveyard(P0, "Phylactery Lich"), ring.is_none());
        }
    }
}

#[test]
fn a_volraths_shapeshifter_enters_as_the_top_card_of_the_graveyard_would() {
    cr!("614.12", "613.1c", "612.6");
    rulesguru!(1078);
    ruling!(
        "Volrath's Shapeshifter",
        "The ability that sets its characteristics is a text-changing effect."
    );
    supported("Steel Dromedary");
    let mut t = game();
    t.graveyard(P0, "Steel Dromedary");
    cast_new(&mut t, P0, "Volrath's Shapeshifter", &[]);
    t.resolve_all();
    let v = the(&t, "Steel Dromedary");
    assert!(tapped(&t, v));
    assert_eq!(plus1(&t, v), 2);
    assert_eq!(t.pt(v), (4, 4));
}

#[test]
fn a_primal_vigor_returned_for_rescuer_sphinx_still_doubles_its_counter() {
    cr!("614.12", "614.12a", "616.2");
    rulesguru!(1095);
    interp!("entry-effects-of-a-leaving-source");
    supported("Primal Vigor");
    let mut t = game();
    let vigor = t.battlefield(P0, "Primal Vigor");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(vigor)]);
    cast_new(&mut t, P0, "Rescuer Sphinx", &[]);
    t.resolve_all();
    assert!(t.in_hand(P0, "Primal Vigor"));
    assert_eq!(plus1(&t, the(&t, "Rescuer Sphinx")), 2);
}

#[test]
fn arcane_adaptation_enters_as_a_wolf_under_opalescence() {
    cr!("614.12", "613.1d");
    rulesguru!(1180);
    ruling!(
        "Arcane Adaptation",
        "Replacement effects that modify creatures of a certain type as they enter the battlefield will apply after you apply Arcane Adaptation’s effect."
    );
    supported("Arcane Adaptation");
    supported("Opalescence");
    // Opalescence makes it a creature and its own ability, once the type is chosen, a Wolf.
    for (ty, counters) in [("Wolf", 1), ("Goblin", 0)] {
        let mut t = game();
        t.battlefield(P0, "Arlinn, Voice of the Pack");
        t.battlefield(P0, "Opalescence");
        choose_creature_type(&mut t, P0, ty);
        cast_new(&mut t, P0, "Arcane Adaptation", &[]);
        t.resolve_all();
        let a = the(&t, "Arcane Adaptation");
        assert_eq!(plus1(&t, a), counters, "{ty}");
        assert_eq!(t.pt(a), (3 + counters as i32, 3 + counters as i32));
    }
}

#[test]
fn a_land_entering_doesnt_look_at_what_it_will_be_for_unless_you_control() {
    cr!("614.12", "614.1d");
    rulesguru!(1414, 6676, 7215);
    ruling!(
        "Dragonskull Summit",
        "As this is entering, it checks for lands that are already on the battlefield."
    );
    ruling!(
        "Minas Tirith",
        "The legendary creature must already be on the battlefield as the land enters the battlefield."
    );
    supported("Spymaster's Vault");
    supported("Minas Tirith");
    // "Unless you control a Swamp", with the opponent's Urborg making every land one; "unless
    // you control a legendary creature", with Nature's Revolt making lands creatures: the land
    // entering isn't controlled by anyone yet. A second one finds the first.
    for (static_, land) in [
        ("Urborg, Tomb of Yawgmoth", "Spymaster's Vault"),
        ("Urborg, Tomb of Yawgmoth", "Dragonskull Summit"),
        ("Nature's Revolt", "Minas Tirith"),
    ] {
        let mut t = game();
        t.battlefield(if land == "Minas Tirith" { P0 } else { P1 }, static_);
        let card = t.hand(P0, land);
        t.play_land(P0, card).unwrap();
        t.settle();
        assert!(tapped(&t, t.g.current(card)), "{land}");
        // The check is of the lands P0 already controls.
        let second = t.enter(P0, land);
        assert!(!tapped(&t, second), "a second {land}");
    }
}

#[test]
fn riot_two_additional_counters_and_hardened_scales_make_four() {
    cr!("616.1", "614.5", "702.136a");
    rulesguru!(1660);
    interp!("entering-counters-one-event");
    supported("Rhythm of the Wild");
    supported("Renata, Called to the Hunt");
    let mut t = game();
    for name in [
        "Rhythm of the Wild",
        "Grumgully, the Generous",
        "Renata, Called to the Hunt",
        "Hardened Scales",
    ] {
        t.battlefield(P0, name);
    }
    // Riot: the counter.
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    cast_new(&mut t, P0, "Lathnu Sailback", &[]);
    t.resolve_all();
    assert_eq!(plus1(&t, the(&t, "Lathnu Sailback")), 4);
}

#[test]
fn vorinclex_entering_isnt_doubled_by_himself() {
    cr!("614.12", "616.1", "616.1e", "614.16");
    rulesguru!(2569);
    interp!("entering-counter-modifiers-after-enters-with");
    supported("Vorinclex, Monstrous Raider");
    // Two from Master Biomancer; Conclave Mentor's "plus one" and Doubling Season's "twice
    // that many" in the order chosen. Vorinclex's own effect is about any permanent.
    for (first, n) in [("Conclave Mentor", 6), ("Doubling Season", 5)] {
        let mut t = game();
        for name in ["Master Biomancer", "Conclave Mentor", "Doubling Season"] {
            t.battlefield(P0, name);
        }
        prefer_replacement(&mut t, P0, first);
        prefer_replacement(&mut t, P0, "Master Biomancer");
        cast_new(&mut t, P0, "Vorinclex, Monstrous Raider", &[]);
        t.resolve_all();
        assert_eq!(
            plus1(&t, the(&t, "Vorinclex, Monstrous Raider")),
            n,
            "{first}"
        );
    }
}

#[test]
fn a_phantasmal_image_of_an_undying_creature_comes_back_with_a_new_choice() {
    cr!("702.93a", "603.10a", "707.5");
    rulesguru!(2053);
    supported("Phantasmal Image");
    supported("Vengeful Vampire");
    let mut t = game();
    let vampire = t.battlefield(P0, "Vengeful Vampire");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(vampire)]);
    cast_new(&mut t, P0, "Phantasmal Image", &[]);
    t.resolve_all();
    let image = t
        .named_on_battlefield("Vengeful Vampire")
        .into_iter()
        .find(|i| *i != vampire)
        .expect("the copy");
    assert_eq!(plus1(&t, image), 0);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears)]);
    destroy(&mut t, image);
    t.resolve_all();
    let back = t.g.current(image);
    assert!(t.on_battlefield(back) && back != image);
    assert_eq!(t.obj_now(back).chars.name, "Grizzly Bears");
    assert!(t.obj_now(back).chars.has_subtype("Illusion"));
    assert_eq!(plus1(&t, back), 1);
    assert_eq!(t.pt(back), (3, 3));
}

#[test]
fn geralfs_messenger_comes_back_from_a_yixlid_jailer_graveyard_tapped() {
    cr!("702.93a", "603.10a", "614.12");
    rulesguru!(3721);
    ruling!(
        "Yixlid Jailer",
        "that ability triggers from the battlefield and isn't affected by Yixlid Jailer."
    );
    supported("Geralf's Messenger");
    let mut t = game();
    t.battlefield(P0, "Yixlid Jailer");
    let messenger = t.battlefield(P1, "Geralf's Messenger");
    t.answer_targets(P1, &[Entity::Player(P0)]);
    cast_new(&mut t, P0, "Claim the Precious", &[obj(messenger)]);
    t.resolve_all();
    let back = the(&t, "Geralf's Messenger");
    assert_eq!(t.obj_now(back).controller, P1);
    assert!(tapped(&t, back));
    assert_eq!(plus1(&t, back), 1);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn a_god_that_isnt_a_creature_cant_be_copied_by_sakashima() {
    cr!("707.5", "109.2", "614.12a");
    rulesguru!(3743);
    supported("Sakashima the Impostor");
    supported("Athreos, God of Passage");
    // Devotion 5 to white and black (Athreos's two and three Savannah Lions), then 7.
    for (lions, creature) in [(3, false), (5, true)] {
        let mut t = game();
        let athreos = t.battlefield(P0, "Athreos, God of Passage");
        for _ in 0..lions {
            t.battlefield(P0, "Savannah Lions");
        }
        t.g.recompute();
        assert_eq!(t.obj_now(athreos).is_creature(), creature);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(athreos)]);
        cast_new(&mut t, P0, "Sakashima the Impostor", &[]);
        t.resolve_all();
        let sakashima = the(&t, "Sakashima the Impostor");
        let copied = t.obj_now(sakashima).chars.has_subtype("God")
            || t.obj_now(sakashima).is(CardType::Enchantment);
        assert_eq!(copied, creature);
    }
}

#[test]
fn murktide_regent_without_abilities_enters_without_counters() {
    cr!("614.12", "613.1f");
    rulesguru!(4536);
    supported("Murktide Regent");
    for dressed in [true, false] {
        let mut t = game();
        for _ in 0..5 {
            t.graveyard(P0, "Opt");
        }
        t.lands(P0, "Island", 2);
        let regent = t.hand(P0, "Murktide Regent");
        t.cast(P0, regent).go();
        assert_eq!(t.graveyard_size(P0), 0, "five cards were delved");
        if dressed {
            cast_new(&mut t, P1, "Dress Down", &[]);
        }
        t.resolve_all();
        let regent = the(&t, "Murktide Regent");
        assert_eq!(plus1(&t, regent), if dressed { 0 } else { 5 });
    }
}

#[test]
fn superior_spider_man_without_abilities_copies_nothing() {
    cr!("614.12", "613.1f");
    rulesguru!(6817);
    supported("Superior Spider-Man");
    let mut t = game();
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears)]);
    cast_new(&mut t, P0, "Superior Spider-Man", &[]);
    cast_new(&mut t, P1, "Dress Down", &[]);
    t.resolve_all();
    let spidey = the(&t, "Superior Spider-Man");
    assert!(!t.obj_now(spidey).chars.has_subtype("Bear"));
    assert_eq!(t.pt(spidey), (4, 4));
    assert_eq!(t.g.current(bears), bears, "still in the graveyard");
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
}

#[test]
fn two_giadas_entering_together_dont_count_each_other() {
    cr!("614.12", "614.1c");
    rulesguru!(6657);
    supported("Kayla's Reconstruction");
    supported("Giada, Font of Hope");
    let mut t = game();
    let cards = stack_library(&mut t, P0, &["Giada, Font of Hope", "Giada, Font of Hope"]);
    t.lands(P0, "Plains", 5);
    let kayla = t.hand(P0, "Kayla's Reconstruction");
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.cast(P0, kayla).go();
    t.answer_choose_moved(P0, &[obj(cards[0]), obj(cards[1])]);
    // Before the legend rule takes one of them.
    t.g.resolve_top();
    t.g.recompute();
    let both = t.named_on_battlefield("Giada, Font of Hope");
    assert_eq!(both.len(), 2);
    for g in both {
        assert_eq!(plus1(&t, g), 0);
        assert!(t.obj_now(g).is(CardType::Creature));
    }
}
