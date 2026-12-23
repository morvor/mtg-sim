//! Scenarios built with our engine's `TestGame` from real cards: the reference's own test
//! inputs (crates/mtg-replace-ref/tests/reference) as far as they can be built, and the
//! reference's debatable readings. Each runs with the replacement log captured; the
//! records are compared like any other.

use mtg_engine::ability::LibraryPosition;
use mtg_engine::decision::Answer;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::replace_log::{capture, Record};
use mtg_engine::replacement::{EtbInfo, MoveEv};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

pub struct Scenario {
    pub name: &'static str,
    /// The reference test (or reading) it mirrors.
    pub mirrors: &'static str,
    pub run: fn(&mut TestGame),
}

/// Runs a scenario, returning the records it produced. A scenario that panics (a card
/// our engine can't do what the scenario asks of) produces the records made so far.
pub fn run(s: &Scenario) -> Vec<Record> {
    run_to_the_end(s).unwrap_or_else(|recs| {
        eprintln!("scenario {} panicked", s.name);
        recs
    })
}

/// Runs a scenario, returning the records it produced, those made so far as the error if it
/// panics.
pub fn run_to_the_end(s: &Scenario) -> Result<Vec<Record>, Vec<Record>> {
    let mut done = false;
    let (_, recs) = capture(s.name, || {
        let f = s.run;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut t = TestGame::new(2);
            f(&mut t);
        }));
        done = r.is_ok();
    });
    if done {
        Ok(recs)
    } else {
        Err(recs)
    }
}

/// Casts `name` (put into `p`'s hand) with `n` of `land` to pay for it, targeting
/// `targets`, and resolves it.
fn cast(t: &mut TestGame, p: PlayerId, name: &str, land: &str, n: usize, targets: &[Entity]) {
    t.lands(p, land, n);
    let c = t.hand(p, name);
    t.g.turn.priority = Some(p);
    let mut b = t.cast(p, c);
    for e in targets {
        b = b.target(*e);
    }
    b.go();
    t.resolve();
}

fn bolt(t: &mut TestGame, p: PlayerId, target: impl Into<Entity>) {
    cast(t, p, "Lightning Bolt", "Mountain", 1, &[target.into()]);
}

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

/// Moves `objs` onto the battlefield at the same time (one simultaneous zone change), put
/// there by `by` under `controller`'s control (`None`: the default).
fn enter_together(t: &mut TestGame, objs: &[ObjectId], by: PlayerId, controller: Option<PlayerId>) {
    let moves = objs
        .iter()
        .map(|o| MoveEv {
            obj: *o,
            to: Zone::Battlefield,
            pos: LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: Some(by),
            etb: EtbInfo {
                controller,
                ..Default::default()
            },
            source: None,
        })
        .collect();
    t.g.move_objects(moves);
    t.settle();
}

/// Answers the next choice among replacement effects (CR 616.1) with option `index`.
fn pick(t: &mut TestGame, p: PlayerId, index: usize) {
    t.answer(p, DecisionKind::Replacement, Answer::Index(index));
}

/// Mox Diamond is a creature Grumgully gives a counter.
const CREATURE_MOX: [(PlayerId, &str); 2] = [
    (P0, "March of the Machines"),
    (P0, "Grumgully, the Generous"),
];

/// P0 casts Mox Diamond, discarding a land card for it, with `others` on the battlefield;
/// the effect with index `first` is applied first.
fn mox_diamond_with(t: &mut TestGame, others: &[(PlayerId, &str)], first: usize) {
    for (p, c) in others {
        t.battlefield(*p, c);
    }
    let f = t.hand(P0, "Forest");
    pick(t, P0, first);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(f)]);
    cast(t, P0, "Mox Diamond", "Island", 2, &[]);
}

/// P0 plays Heart of Yavimaya, sacrificing a Forest, with Root Maze ("Artifacts and lands
/// enter tapped.") and Spelunking ("Lands you control enter untapped."), applying the
/// effects named `first` before the third.
fn heart_with_root_maze_and_spelunking(t: &mut TestGame, first: [&str; 2]) {
    t.battlefield(P0, "Root Maze");
    t.battlefield(P0, "Spelunking");
    let f = t.battlefield(P0, "Forest");
    let h = t.hand(P0, "Heart of Yavimaya");
    // The options are in the order Root Maze's, Spelunking's, Heart of Yavimaya's.
    let mut left = vec!["Root Maze", "Spelunking", "Heart of Yavimaya"];
    for name in first {
        let i = left.iter().position(|l| *l == name).expect("an option");
        left.remove(i);
        pick(t, P0, i);
    }
    t.answer_choose(P0, &[o(f)]);
    let _ = t.play_land(P0, h);
}

/// P1 casts `spell` and P0 gains control of it with `with`, paid for with `islands`. The
/// spell is still on the stack.
fn take(t: &mut TestGame, spell: &str, with: &str, islands: usize) {
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Forest", 2);
    let c = t.hand(P1, spell);
    let id = t.cast(P1, c).go();
    cast(t, P0, with, "Island", islands, &[o(id)]);
}

pub fn all() -> Vec<Scenario> {
    vec![
        // ---- zones: Rest in Peace, Leyline of the Void, Anafenza, Kalitas, Containment
        // Priest, Progenitus ----
        Scenario {
            name: "rest_in_peace_bolted_bear",
            mirrors: "cards_zones::rest_in_peace_cards_and_tokens_never_reach_a_graveyard",
            run: |t| {
                t.battlefield(P0, "Rest in Peace");
                let bear = t.battlefield(P1, "Grizzly Bears");
                bolt(t, P0, bear);
            },
        },
        Scenario {
            name: "rest_in_peace_token_dies",
            mirrors: "cards_zones::rest_in_peace_cards_and_tokens_never_reach_a_graveyard",
            run: |t| {
                t.battlefield(P1, "Rest in Peace");
                cast(t, P0, "Raise the Alarm", "Plains", 2, &[]);
                let tok = t.named_on_battlefield("Soldier Token");
                if let Some(x) = tok.first() {
                    bolt(t, P1, *x);
                }
            },
        },
        Scenario {
            name: "rest_in_peace_discard",
            mirrors: "cards_zones::rest_in_peace_discard_is_still_a_discard",
            run: |t| {
                t.battlefield(P0, "Rest in Peace");
                t.hand(P1, "Grizzly Bears");
                t.hand(P1, "Shock");
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
            },
        },
        Scenario {
            name: "rest_in_peace_destroyed_itself",
            mirrors: "cards_zones::rest_in_peace_destroyed_by_a_spell",
            run: |t| {
                let rip = t.battlefield(P1, "Rest in Peace");
                cast(t, P0, "Disenchant", "Plains", 2, &[o(rip)]);
            },
        },
        Scenario {
            name: "rest_in_peace_mill",
            mirrors: "cards_zones::rest_in_peace_cards_and_tokens_never_reach_a_graveyard",
            run: |t| {
                t.battlefield(P0, "Rest in Peace");
                cast(t, P0, "Thought Scour", "Island", 1, &[pl(P1)]);
            },
        },
        Scenario {
            name: "leyline_of_the_void_discard_both",
            mirrors: "cards_zones::leyline_of_the_void_rulings",
            run: |t| {
                t.battlefield(P0, "Leyline of the Void");
                t.hand(P1, "Grizzly Bears");
                t.hand(P1, "Shock");
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
                let bear = t.battlefield(P0, "Grizzly Bears");
                bolt(t, P1, bear);
            },
        },
        Scenario {
            name: "leyline_of_the_void_opponent_token",
            mirrors: "cards_zones::leyline_of_the_void_rulings",
            run: |t| {
                t.battlefield(P0, "Leyline of the Void");
                t.set_step(P1, Step::PrecombatMain);
                cast(t, P1, "Raise the Alarm", "Plains", 2, &[]);
                let tok = t.named_on_battlefield("Soldier Token");
                if let Some(x) = tok.first() {
                    bolt(t, P1, *x);
                }
            },
        },
        Scenario {
            name: "anafenza_creature_dies_and_discard",
            mirrors: "cards_zones::anafenza_discard_and_tokens",
            run: |t| {
                t.battlefield(P0, "Anafenza, the Foremost");
                let bear = t.battlefield(P1, "Grizzly Bears");
                bolt(t, P0, bear);
                t.hand(P1, "Hill Giant");
                t.hand(P1, "Shock");
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
            },
        },
        Scenario {
            name: "anafenza_stolen_creature",
            mirrors: "cards_zones::anafenza_checks_the_card_in_the_zone_it_leaves",
            run: |t| {
                // A creature P1 owns that P0 controls dies.
                t.battlefield(P0, "Anafenza, the Foremost");
                let bear = t.battlefield(P0, "Grizzly Bears");
                t.g.objects[bear.0 as usize].owner = P1;
                bolt(t, P1, bear);
            },
        },
        Scenario {
            name: "kalitas_bolted_bear",
            mirrors: "cards_zones::kalitas_rulings",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                let bear = t.battlefield(P1, "Grizzly Bears");
                bolt(t, P0, bear);
            },
        },
        Scenario {
            name: "kalitas_dying_at_the_same_time",
            mirrors: "cards_zones::kalitas_dying_at_the_same_time",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                t.battlefield(P1, "Grizzly Bears");
                t.battlefield(P1, "Hill Giant");
                t.battlefield(P0, "Memnite");
                cast(t, P0, "Day of Judgment", "Plains", 4, &[]);
            },
        },
        Scenario {
            name: "kalitas_sacrificed_at_the_same_time",
            mirrors: "cards_zones::kalitas_sacrificed_at_the_same_time",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                t.battlefield(P1, "Grizzly Bears");
                cast(t, P0, "Diabolic Edict", "Swamp", 2, &[pl(P1)]);
            },
        },
        Scenario {
            name: "containment_priest_reanimated_and_cast",
            mirrors: "cards_zones::containment_priest_itself_and_cast_creatures",
            run: |t| {
                t.battlefield(P0, "Containment Priest");
                let g = t.graveyard(P1, "Hill Giant");
                cast(t, P0, "Reanimate", "Swamp", 1, &[o(g)]);
                cast(t, P0, "Grizzly Bears", "Forest", 2, &[]);
                cast(t, P0, "Raise the Alarm", "Plains", 2, &[]);
            },
        },
        Scenario {
            name: "progenitus_discarded",
            mirrors: "corpus: Progenitus",
            run: |t| {
                t.hand(P1, "Progenitus");
                t.hand(P1, "Shock");
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
            },
        },
        Scenario {
            name: "progenitus_and_rest_in_peace",
            mirrors: "corpus: Progenitus with Rest in Peace (616.1e)",
            run: |t| {
                t.battlefield(P0, "Rest in Peace");
                t.hand(P1, "Progenitus");
                t.hand(P1, "Shock");
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
            },
        },
        // ---- counters and tokens ----
        Scenario {
            name: "doubling_season_tokens_and_counters",
            mirrors: "cards_counters::doubling_season_two_of_them_quadruple",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                cast(t, P0, "Raise the Alarm", "Plains", 2, &[]);
                let bear = t.battlefield(P0, "Grizzly Bears");
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(bear)]);
            },
        },
        Scenario {
            name: "two_doubling_seasons",
            mirrors: "cards_counters::doubling_season_two_of_them_quadruple",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Doubling Season");
                let bear = t.battlefield(P0, "Grizzly Bears");
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(bear)]);
            },
        },
        Scenario {
            name: "doubling_season_opponents_creature",
            mirrors: "cards_counters (controller filter)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                let bear = t.battlefield(P1, "Grizzly Bears");
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(bear)]);
            },
        },
        Scenario {
            name: "hardened_scales_then_doubling_season",
            mirrors: "cards_counters::hardened_scales_and_doubling_season_in_either_order",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Hardened Scales");
                let bear = t.battlefield(P0, "Grizzly Bears");
                pick(t, P0, 1);
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(bear)]);
            },
        },
        Scenario {
            name: "doubling_season_then_hardened_scales",
            mirrors: "cards_counters::hardened_scales_and_doubling_season_in_either_order",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Hardened Scales");
                let bear = t.battlefield(P0, "Grizzly Bears");
                pick(t, P0, 0);
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(bear)]);
            },
        },
        // (A permanent's entry, CR 616.1e-f, 616.2: the effects modifying how many counters
        // are put are ordered among the "enters with" effects, each applied once.)
        Scenario {
            name: "doubling_season_between_two_enters_with_effects",
            mirrors: "register entering-counter-modifiers-after-enters-with",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Grumgully, the Generous");
                // Its own two counters, Doubling Season, then Grumgully's: 5.
                pick(t, P0, 0);
                pick(t, P0, 1);
                cast(t, P0, "Spike Feeder", "Forest", 3, &[]);
            },
        },
        Scenario {
            name: "hardened_scales_between_two_enters_with_effects",
            mirrors: "register entering-counter-modifiers-after-enters-with",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Hardened Scales");
                t.battlefield(P0, "Grumgully, the Generous");
                // Grumgully's counter, Hardened Scales, its own two, then Doubling Season: 8.
                pick(t, P0, 1);
                pick(t, P0, 2);
                cast(t, P0, "Spike Feeder", "Forest", 3, &[]);
            },
        },
        Scenario {
            name: "planeswalker_with_oath_of_gideon_and_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (loyalty, CR 306.5b)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Oath of Gideon");
                // Oath of Gideon's counter, Doubling Season, then its loyalty.
                pick(t, P0, 1);
                pick(t, P0, 1);
                cast(t, P0, "Ajani Goldmane", "Plains", 4, &[]);
            },
        },
        Scenario {
            name: "two_modular_abilities_and_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 702.43b)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Blaster, Combat DJ // Blaster, Morale Booster");
                // One modular 1 (no question: nothing tells the two apart), then Doubling
                // Season, then the other modular 1.
                pick(t, P0, 1);
                cast(t, P0, "Arcbound Worker", "Wastes", 1, &[]);
            },
        },
        Scenario {
            name: "saga_with_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 715.3a)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                cast(t, P0, "History of Benalia", "Plains", 3, &[]);
            },
        },
        Scenario {
            name: "battle_with_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 310.4b)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                cast(t, P0, "Invasion of Segovia", "Island", 3, &[]);
            },
        },
        Scenario {
            name: "read_ahead_saga_with_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 715.3b)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.answer(P0, DecisionKind::Number, Answer::Number(2));
                cast(t, P0, "The Elder Dragon War", "Mountain", 4, &[]);
            },
        },
        // (Copies of a permanent the rules have enter with counters, CR 614.12, 707.2.)
        Scenario {
            name: "tokens_copying_a_planeswalker_with_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 306.5b, 707.2)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                let ajani = t.battlefield(P0, "Ajani Goldmane");
                cast(t, P0, "Mythos of Illuna", "Island", 4, &[o(ajani)]);
            },
        },
        Scenario {
            name: "copy_enchantment_copies_a_saga_with_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 616.1c, 715.3a)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                let saga = t.battlefield(P0, "History of Benalia");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(saga)]);
                cast(t, P0, "Copy Enchantment", "Island", 3, &[]);
            },
        },
        Scenario {
            name: "solemnity_over_an_entry_with_counters",
            mirrors: "cards_counters (a \"can't\" effect, CR 614.17c)",
            run: |t| {
                t.battlefield(P0, "Solemnity");
                t.battlefield(P0, "Doubling Season");
                cast(t, P0, "Spike Feeder", "Forest", 3, &[]);
            },
        },
        Scenario {
            name: "doubling_season_and_noncombat_wither",
            mirrors: "cards_counters::doubling_season_and_counters_from_wither_damage (reading 5)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                let giant = t.battlefield(P0, "Hill Giant");
                cast(t, P0, "Puncture Blast", "Mountain", 3, &[o(giant)]);
            },
        },
        Scenario {
            name: "doubling_season_and_combat_wither",
            mirrors: "cards_counters::doubling_season_and_counters_from_wither_damage (reading 5)",
            run: |t| {
                t.battlefield(P1, "Doubling Season");
                let ripper = t.battlefield(P0, "Sickle Ripper");
                let giant = t.battlefield(P1, "Hill Giant");
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&[(ripper, pl(P1))], &[(giant, ripper)]);
            },
        },
        Scenario {
            name: "vizier_of_remedies_wither",
            mirrors: "cards_counters::vizier_of_remedies_wither_damage",
            run: |t| {
                t.battlefield(P0, "Vizier of Remedies");
                let giant = t.battlefield(P0, "Hill Giant");
                cast(t, P1, "Puncture Blast", "Mountain", 3, &[o(giant)]);
            },
        },
        Scenario {
            name: "solemnity_counters_and_wither",
            mirrors: "cards_counters::solemnity_infect_and_wither_damage",
            run: |t| {
                t.battlefield(P0, "Solemnity");
                let giant = t.battlefield(P0, "Hill Giant");
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(giant)]);
                cast(t, P1, "Puncture Blast", "Mountain", 3, &[o(giant)]);
            },
        },
        Scenario {
            name: "melira_infect",
            mirrors: "cards_counters::melira_rulings",
            run: |t| {
                t.battlefield(P1, "Melira, Sylvok Outcast");
                let elf = t.battlefield(P0, "Glistener Elf");
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&[(elf, pl(P1))], &[]);
            },
        },
        // ---- damage ----
        Scenario {
            name: "furnace_bolt_face",
            mirrors: "common::furnace",
            run: |t| {
                t.battlefield(P1, "Furnace of Rath");
                bolt(t, P0, P1);
            },
        },
        Scenario {
            name: "two_furnaces",
            mirrors: "cards_damage::furnace_of_rath_two_of_them_and_the_source",
            run: |t| {
                t.battlefield(P1, "Furnace of Rath");
                t.battlefield(P0, "Furnace of Rath");
                bolt(t, P0, P1);
            },
        },
        Scenario {
            name: "furnace_and_mending_hands",
            mirrors: "cards_damage::furnace_of_rath_and_mending_hands_in_either_order",
            run: |t| {
                t.battlefield(P1, "Furnace of Rath");
                cast(t, P1, "Mending Hands", "Plains", 1, &[pl(P1)]);
                bolt(t, P0, P1);
            },
        },
        Scenario {
            name: "torbran_bolt_and_combat",
            mirrors: "cards_damage::torbran_divides_then_adds",
            run: |t| {
                t.battlefield(P0, "Torbran, Thane of Red Fell");
                let bear = t.battlefield(P1, "Hill Giant");
                bolt(t, P0, P1);
                bolt(t, P0, bear);
            },
        },
        Scenario {
            name: "gisela_both_ways",
            mirrors: "cards_damage::gisela_doubles_from_any_source_and_divides_first",
            run: |t| {
                t.battlefield(P0, "Gisela, Blade of Goldnight");
                bolt(t, P0, P1);
                bolt(t, P1, P0);
            },
        },
        Scenario {
            name: "gisela_and_furnace",
            mirrors: "cards_damage::gisela_prevention_and_another_effect_in_the_recipients_order",
            run: |t| {
                t.battlefield(P0, "Gisela, Blade of Goldnight");
                t.battlefield(P1, "Furnace of Rath");
                bolt(t, P1, P0);
            },
        },
        Scenario {
            name: "worship_lethal_bolt",
            mirrors: "cards_damage::worship_reduces_the_life_total_to_one_not_the_damage",
            run: |t| {
                t.battlefield(P0, "Worship");
                t.battlefield(P0, "Grizzly Bears");
                t.g.players[0].life = 3;
                bolt(t, P1, P0);
            },
        },
        Scenario {
            name: "fortune_thief_at_one_and_below",
            mirrors: "cards_damage::fortune_thief_doesnt_apply_below_one_life",
            run: |t| {
                t.battlefield(P0, "Fortune Thief");
                t.g.players[0].life = 1;
                bolt(t, P1, P0);
                t.g.players[0].life = 0;
                bolt(t, P1, P0);
            },
        },
        Scenario {
            name: "pariah_redirects",
            mirrors: "cards_damage::pariah_multiple_and_combat_damage",
            run: |t| {
                let giant = t.battlefield(P0, "Hill Giant");
                let pariah = t.battlefield(P0, "Pariah");
                t.g.objects[pariah.0 as usize].attached_to = Some(o(giant));
                t.g.recompute();
                bolt(t, P1, P0);
            },
        },
        Scenario {
            name: "soul_scar_mage_bolt",
            mirrors: "cards_damage::soul_scar_mage_order_with_other_effects",
            run: |t| {
                t.battlefield(P0, "Soul-Scar Mage");
                let giant = t.battlefield(P1, "Hill Giant");
                bolt(t, P0, giant);
            },
        },
        Scenario {
            name: "soul_scar_mage_and_furnace",
            mirrors: "cards_damage::soul_scar_mage_order_with_other_effects",
            run: |t| {
                t.battlefield(P0, "Soul-Scar Mage");
                t.battlefield(P1, "Furnace of Rath");
                let giant = t.battlefield(P1, "Hill Giant");
                bolt(t, P0, giant);
            },
        },
        Scenario {
            name: "fog_combat",
            mirrors: "cr615::r615_1_prevented_damage_isnt_dealt",
            run: |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                t.lands(P1, "Forest", 1);
                let fog = t.hand(P1, "Fog");
                t.set_step(P0, Step::BeginningOfCombat);
                t.g.turn.priority = Some(P1);
                t.cast(P1, fog).go();
                t.resolve();
                t.attack(&[(a, pl(P1))], &[]);
            },
        },
        Scenario {
            name: "mending_hands_combat_two_sources",
            mirrors: "cr615 shields (reading 2)",
            run: |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Hill Giant");
                cast(t, P1, "Mending Hands", "Plains", 1, &[pl(P1)]);
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
            },
        },
        Scenario {
            name: "two_noble_vestiges_combat_three_sources",
            mirrors: "cr615 shields (reading 2): what the first shield prevented isn't there for the second",
            run: |t| {
                let attackers = ["Raging Goblin", "Grizzly Bears", "Hill Giant"]
                    .map(|name| (t.battlefield(P0, name), pl(P1)));
                for _ in 0..2 {
                    let vestige = t.battlefield(P1, "Noble Vestige");
                    t.g.turn.priority = Some(P1);
                    let _ = t.activate(P1, vestige, 0, &[pl(P1)]);
                    t.resolve();
                }
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&attackers, &[]);
            },
        },
        Scenario {
            name: "zealous_inquisitor_three_redirections_two_blockers",
            mirrors: "each \"the next 1 damage ... is dealt to target creature instead\" for damage of two sources, one of them to the Inquisitor itself",
            run: |t| {
                let inquisitor = t.battlefield(P0, "Zealous Inquisitor");
                let bears = t.battlefield(P1, "Grizzly Bears");
                let giant = t.battlefield(P1, "Hill Giant");
                t.lands(P0, "Plains", 6);
                for to in [giant, inquisitor, giant] {
                    t.g.turn.priority = Some(P0);
                    let _ = t.activate(P0, inquisitor, 0, &[Entity::Object(to)]);
                    t.resolve();
                }
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(
                    &[(inquisitor, pl(P1))],
                    &[(bears, inquisitor), (giant, inquisitor)],
                );
            },
        },
        Scenario {
            name: "stuffy_doll_enters",
            mirrors: "cards_damage::stuffy_doll_choice_and_damage_beyond_toughness",
            run: |t| {
                cast(t, P0, "Stuffy Doll", "Mountain", 5, &[]);
            },
        },
        // ---- draws ----
        Scenario {
            name: "thought_reflection_draw",
            mirrors: "cards_draw::thought_reflection_doubles_each_draw_once",
            run: |t| {
                t.battlefield(P0, "Thought Reflection");
                cast(t, P0, "Divination", "Island", 3, &[]);
            },
        },
        Scenario {
            name: "laboratory_maniac_empty_library",
            mirrors: "cards_draw::laboratory_maniac_cant_win_but_draw_still_replaced",
            run: |t| {
                t.battlefield(P0, "Laboratory Maniac");
                t.g.players[0].library.clear();
                cast(t, P0, "Opt", "Island", 1, &[]);
            },
        },
        Scenario {
            name: "notion_thief_opponent_draws",
            mirrors: "cards_draw::notion_thief_other_instructions_still_happen",
            run: |t| {
                t.battlefield(P0, "Notion Thief");
                cast(t, P0, "Inspiration", "Island", 4, &[pl(P1)]);
            },
        },
        Scenario {
            name: "notion_thief_first_draw_in_draw_step",
            mirrors: "cards_draw::notion_thief_first_draw_in_their_draw_step (reading 13)",
            run: |t| {
                t.battlefield(P0, "Notion Thief");
                t.advance_to(P1, Step::Draw);
                cast(t, P1, "Opt", "Island", 1, &[]);
            },
        },
        Scenario {
            name: "underrealm_lich_draw",
            mirrors: "cards_draw::underrealm_lich_rulings",
            run: |t| {
                t.battlefield(P0, "Underrealm Lich");
                cast(t, P0, "Opt", "Island", 1, &[]);
            },
        },
        Scenario {
            name: "underrealm_lich_and_rest_in_peace",
            mirrors: "cards_draw::underrealm_lich_and_rest_in_peace",
            run: |t| {
                t.battlefield(P0, "Underrealm Lich");
                t.battlefield(P1, "Rest in Peace");
                cast(t, P0, "Opt", "Island", 1, &[]);
            },
        },
        Scenario {
            name: "words_of_worship_and_wilding",
            mirrors: "cards_draw::words_cycle_choose_which_to_use_for_each_draw",
            run: |t| {
                let w = t.battlefield(P0, "Words of Worship");
                let b = t.battlefield(P0, "Words of Wilding");
                t.lands(P0, "Forest", 2);
                let _ = t.activate(P0, w, 0, &[]);
                t.resolve();
                let _ = t.activate(P0, b, 0, &[]);
                t.resolve();
                cast(t, P0, "Divination", "Island", 3, &[]);
            },
        },
        // ---- entering ----
        Scenario {
            name: "clone_copies_a_bear",
            mirrors: "cards_enter::clone_gets_the_copied_creatures_as_enters_abilities",
            run: |t| {
                let bear = t.battlefield(P1, "Grizzly Bears");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(bear)]);
                cast(t, P0, "Clone", "Island", 4, &[]);
            },
        },
        Scenario {
            name: "clone_copies_nothing",
            mirrors: "cards_enter::clone_copying_nothing",
            run: |t| {
                t.battlefield(P1, "Grizzly Bears");
                t.answer_yes(P0, false);
                cast(t, P0, "Clone", "Island", 4, &[]);
            },
        },
        Scenario {
            name: "metamorph_copies_an_artifact",
            mirrors: "cards_enter::metamorph_copying_a_noncreature_artifact_or_nothing",
            run: |t| {
                let m = t.battlefield(P1, "Memnite");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(m)]);
                cast(t, P0, "Phyrexian Metamorph", "Island", 4, &[]);
            },
        },
        Scenario {
            // An "enter as a copy ..., except ..." ability translated by its shape
            // (`ast::effect_of_parts`): it's an artifact, so Kismet has it enter tapped.
            name: "copy_artifact_copies_an_artifact_under_kismet",
            mirrors: "cards_enter::metamorph_copying_a_noncreature_artifact_or_nothing",
            run: |t| {
                t.battlefield(P1, "Kismet");
                let m = t.battlefield(P1, "Memnite");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(m)]);
                cast(t, P0, "Copy Artifact", "Island", 2, &[]);
            },
        },
        Scenario {
            name: "essence_of_the_wild_bear",
            mirrors: "cards_enter::essence_of_the_wild_external_effects_and_two_essences",
            run: |t| {
                t.battlefield(P0, "Essence of the Wild");
                cast(t, P0, "Grizzly Bears", "Forest", 2, &[]);
            },
        },
        Scenario {
            name: "essence_of_the_wild_and_clone",
            mirrors: "cards_enter::essence_of_the_wild_and_clone_in_either_order",
            run: |t| {
                t.battlefield(P0, "Essence of the Wild");
                t.battlefield(P1, "Grizzly Bears");
                cast(t, P0, "Clone", "Island", 4, &[]);
            },
        },
        Scenario {
            name: "spelunking_guildgate",
            mirrors: "cards_enter::spelunking_order_with_a_lands_own_enters_tapped",
            run: |t| {
                t.battlefield(P0, "Spelunking");
                let g = t.hand(P0, "Dimir Guildgate");
                pick(t, P0, 1);
                let _ = t.play_land(P0, g);
            },
        },
        Scenario {
            name: "heart_of_yavimaya_with_a_forest",
            mirrors: "cards_enter::heart_of_yavimaya_however_it_enters",
            run: |t| {
                let f = t.battlefield(P0, "Forest");
                let h = t.hand(P0, "Heart of Yavimaya");
                t.answer_choose(P0, &[o(f)]);
                let _ = t.play_land(P0, h);
            },
        },
        Scenario {
            name: "heart_of_yavimaya_without_a_forest",
            mirrors: "cards_enter::heart_of_yavimaya_however_it_enters",
            run: |t| {
                let h = t.hand(P0, "Heart of Yavimaya");
                let _ = t.play_land(P0, h);
            },
        },
        Scenario {
            name: "lotus_vale_two_untapped",
            mirrors: "cards_enter::lotus_vale_never_enters_without_the_sacrifice",
            run: |t| {
                t.lands(P0, "Forest", 2);
                let v = t.hand(P0, "Lotus Vale");
                let _ = t.play_land(P0, v);
            },
        },
        Scenario {
            name: "lotus_vale_one_untapped",
            mirrors: "cards_enter::lotus_vale_never_enters_without_the_sacrifice (reading 4)",
            run: |t| {
                let l = t.lands(P0, "Forest", 2);
                t.g.objects[l[1].0 as usize].tapped = true;
                let v = t.hand(P0, "Lotus Vale");
                let _ = t.play_land(P0, v);
            },
        },
        Scenario {
            name: "lotus_vale_one_untapped_and_leyline_of_the_void",
            mirrors: "cards_enter::lotus_vale_never_enters_without_the_sacrifice (reading 4)",
            run: |t| {
                t.battlefield(P1, "Leyline of the Void");
                t.lands(P0, "Forest", 1);
                let v = t.hand(P0, "Lotus Vale");
                let _ = t.play_land(P0, v);
            },
        },
        Scenario {
            name: "mox_diamond_discard",
            mirrors: "cards_enter::mox_diamond_discard_or_never_enter",
            run: |t| {
                let f = t.hand(P0, "Forest");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(f)]);
                cast(t, P0, "Mox Diamond", "Island", 2, &[]);
            },
        },
        Scenario {
            name: "mox_diamond_decline",
            mirrors: "cards_enter::mox_diamond_discard_or_never_enter",
            run: |t| {
                t.hand(P0, "Forest");
                t.answer_yes(P0, false);
                cast(t, P0, "Mox Diamond", "Island", 2, &[]);
            },
        },
        Scenario {
            name: "mox_diamond_discard_with_rest_in_peace",
            mirrors: "reading 4: a cost replaced in part counts as done",
            run: |t| {
                t.battlefield(P1, "Rest in Peace");
                let f = t.hand(P0, "Forest");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(f)]);
                cast(t, P0, "Mox Diamond", "Island", 2, &[]);
            },
        },
        // What was settled about an entry its own "instead" replaces (register
        // `settled-entry-survives-its-own-instead`): in each order.
        Scenario {
            name: "mox_diamond_tapped_by_manglehorn_before_the_discard",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| mox_diamond_with(t, &[(P1, "Manglehorn")], 0),
        },
        Scenario {
            name: "mox_diamond_tapped_by_manglehorn_after_the_discard",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| mox_diamond_with(t, &[(P1, "Manglehorn")], 1),
        },
        Scenario {
            name: "creature_mox_diamond_given_grumgullys_counter_before_the_discard",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| mox_diamond_with(t, &CREATURE_MOX, 0),
        },
        Scenario {
            name: "creature_mox_diamond_given_grumgullys_counter_after_the_discard",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| mox_diamond_with(t, &CREATURE_MOX, 1),
        },
        Scenario {
            name: "gather_specimens_takes_a_creature_mox_diamond",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| {
                t.battlefield(P0, "March of the Machines");
                t.battlefield(P1, "Grumgully, the Generous");
                cast(t, P1, "Gather Specimens", "Island", 6, &[]);
                let f = t.hand(P1, "Forest");
                t.answer_yes(P1, true);
                t.answer_choose(P1, &[o(f)]);
                cast(t, P0, "Mox Diamond", "Island", 2, &[]);
            },
        },
        Scenario {
            name: "two_vesuvas_returned_together",
            mirrors: "two cards that may enter as copies, each still in the graveyard",
            run: |t| {
                t.battlefield(P1, "Root Maze");
                t.battlefield(P1, "Orb of Dreams");
                let city = t.battlefield(P1, "City of Brass");
                let [a, b] = [0, 1].map(|_| t.graveyard(P0, "Vesuva"));
                // One copies City of Brass, the other nothing.
                t.answer_choose(P0, &[o(city)]);
                t.answer_choose(P0, &[]);
                enter_together(t, &[a, b], P0, Some(P0));
            },
        },
        Scenario {
            name: "heart_of_yavimaya_tapped_untapped_then_paid_for",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| heart_with_root_maze_and_spelunking(t, ["Root Maze", "Spelunking"]),
        },
        Scenario {
            name: "heart_of_yavimaya_untapped_paid_for_then_tapped",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| heart_with_root_maze_and_spelunking(t, ["Spelunking", "Heart of Yavimaya"]),
        },
        Scenario {
            name: "soldevi_excavations_with_a_tapped_and_an_untapped_island",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| {
                t.battlefield(P1, "Kismet");
                let tapped = t.battlefield(P0, "Island");
                t.g.obj_mut(tapped).tapped = true;
                t.battlefield(P0, "Island");
                let s = t.hand(P0, "Soldevi Excavations");
                pick(t, P0, 0);
                let _ = t.play_land(P0, s);
            },
        },
        Scenario {
            name: "the_other_lands_that_cost_a_land_with_kismet",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| {
                t.battlefield(P1, "Kismet");
                for (land, cost, n) in [
                    ("Balduvian Trading Post", "Mountain", 1),
                    ("Kjeldoran Outpost", "Plains", 1),
                    ("Lake of the Dead", "Swamp", 1),
                    ("Scorched Ruins", "Forest", 2),
                ] {
                    t.lands(P0, cost, n);
                    let l = t.hand(P0, land);
                    pick(t, P0, 0);
                    let _ = t.play_land(P0, l);
                    t.g.players[0].lands_played_this_turn = 0;
                }
            },
        },
        Scenario {
            name: "heart_of_yavimaya_sacrifices_a_grumgully_that_is_a_forest",
            mirrors: "reading 3: an entry effect whose source is sacrificed for the entry",
            run: |t| {
                t.battlefield(P0, "Ashaya, Soul of the Wild");
                t.battlefield(P0, "Nature's Revolt");
                let g = t.battlefield(P0, "Grumgully, the Generous");
                let h = t.hand(P0, "Heart of Yavimaya");
                pick(t, P0, 1);
                t.answer_choose(P0, &[o(g)]);
                let _ = t.play_land(P0, h);
            },
        },
        // An entry sent to another zone takes nothing of how it was to enter there.
        Scenario {
            name: "manifested_card_exiled_by_containment_priest",
            mirrors: "cr614: an entry replaced by a move elsewhere",
            run: |t| {
                t.battlefield(P1, "Containment Priest");
                t.library_top(P0, "Runeclaw Bear");
                cast(t, P0, "Soul Summons", "Plains", 2, &[]);
            },
        },
        Scenario {
            name: "an_aura_enters_as_containment_priest_exiles_a_creature",
            mirrors: "Show and Tell: what the Aura enchants isn't a replacement's choice",
            run: |t| {
                let bear = t.battlefield(P0, "Runeclaw Bear");
                t.battlefield(P0, "Containment Priest");
                let aura = t.hand(P0, "Pacifism");
                let other = t.hand(P0, "Grizzly Bears");
                t.answer_choose(P0, &[o(bear)]);
                enter_together(t, &[aura, other], P0, Some(P0));
            },
        },
        Scenario {
            name: "loyal_cathar_returned_into_containment_priests_exile",
            mirrors: "cr614: an entry replaced by a move elsewhere",
            run: |t| {
                let cathar = t.battlefield(P0, "Loyal Cathar");
                t.battlefield(P1, "Containment Priest");
                bolt(t, P0, cathar);
                t.advance_to(P0, Step::End);
                t.resolve_all();
            },
        },
        // The owner may not have the card shuffled back forever (CR 733.3).
        Scenario {
            name: "helm_of_obedience_mills_darksteel_colossus_into_leyline_of_the_void",
            mirrors: "tests/cards/paper_loops.rs",
            run: |t| {
                let helm = t.battlefield(P0, "Helm of Obedience");
                t.battlefield(P0, "Leyline of the Void");
                t.lands(P0, "Plains", 1);
                t.g.player_mut(P1).library.clear();
                for c in ["Darksteel Colossus", "Island"] {
                    t.library_top(P1, c);
                }
                for _ in 0..20 {
                    pick(t, P1, 1);
                }
                t.answer(P0, DecisionKind::X, Answer::Number(1));
                let _ = t.activate(P0, helm, 0, &[pl(P1)]);
                t.resolve();
            },
        },
        Scenario {
            name: "grindstone_mills_darksteel_colossus_and_progenitus_into_leyline_of_the_void",
            mirrors: "tests/cr/r701_017c_milled_card_shuffled_back.rs",
            run: |t| {
                let blue = Color::ALL.iter().position(|c| *c == Color::Blue);
                t.answer(P0, DecisionKind::Option, Answer::Index(blue.unwrap_or(0)));
                t.enter(P0, "Painter's Servant");
                t.battlefield(P0, "Leyline of the Void");
                let stone = t.battlefield(P0, "Grindstone");
                t.lands(P0, "Wastes", 3);
                t.g.player_mut(P1).library.clear();
                for c in ["Darksteel Colossus", "Progenitus"] {
                    t.library_top(P1, c);
                }
                for _ in 0..20 {
                    pick(t, P1, 1);
                }
                let _ = t.activate(P0, stone, 0, &[pl(P1)]);
                t.resolve();
            },
        },
        // A permanent spell another player gained control of enters as theirs (CR 110.2b).
        Scenario {
            name: "commandeered_mox_diamond_under_its_casters_manglehorn",
            mirrors: "reading 7: the player who will control it",
            run: |t| {
                t.battlefield(P1, "Manglehorn");
                take(t, "Mox Diamond", "Commandeer", 7);
                let f = t.hand(P0, "Forest");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(f)]);
                t.resolve();
            },
        },
        Scenario {
            name: "taken_bears_with_both_players_grumgullys",
            mirrors: "reading 7: the player who will control it",
            run: |t| {
                for p in [P0, P1] {
                    t.battlefield(p, "Grumgully, the Generous");
                    t.battlefield(p, "Doubling Season");
                }
                take(t, "Grizzly Bears", "Aethersnatch", 6);
                t.resolve();
            },
        },
        Scenario {
            name: "taken_bears_gather_specimens_would_take",
            mirrors: "reading 7: the player who will control it",
            run: |t| {
                t.battlefield(P0, "Grumgully, the Generous");
                take(t, "Grizzly Bears", "Aethersnatch", 6);
                cast(t, P1, "Gather Specimens", "Island", 6, &[]);
                t.resolve();
            },
        },
        Scenario {
            name: "lotus_vale_returned_tapped",
            mirrors: "reading 3: what the instruction says about how the land enters",
            run: |t| {
                t.graveyard(P0, "Lotus Vale");
                t.lands(P0, "Forest", 4);
                let c = t.hand(P0, "Splendid Reclamation");
                t.g.turn.priority = Some(P0);
                t.cast(P0, c).go();
                t.lands(P0, "Plains", 2);
                t.resolve();
            },
        },
        Scenario {
            name: "lotus_vale_entering_with_a_land_and_a_copy_of_it",
            mirrors: "reading 3: a replacing sequence and the step's other events",
            run: |t| {
                t.lands(P0, "Forest", 4);
                let vale = t.graveyard(P0, "Lotus Vale");
                let land = t.graveyard(P0, "Plains");
                let copy = t.graveyard(P0, "Vesuva");
                enter_together(t, &[vale, land, copy], P0, None);
            },
        },
        Scenario {
            name: "lotus_vale_paid_for_as_a_land_enters",
            mirrors: "reading 3: what entered first is offered for the sequence's cost",
            run: |t| {
                t.lands(P0, "Forest", 2);
                let vale = t.graveyard(P0, "Lotus Vale");
                let land = t.graveyard(P0, "Plains");
                enter_together(t, &[vale, land], P0, None);
            },
        },
        Scenario {
            name: "lotus_vale_not_paid_for_as_a_land_enters",
            mirrors: "reading 3: a replacing sequence that puts the object elsewhere",
            run: |t| {
                let vale = t.graveyard(P0, "Lotus Vale");
                let land = t.graveyard(P0, "Plains");
                enter_together(t, &[vale, land], P0, None);
            },
        },
        Scenario {
            name: "two_lotus_vales_entering_together",
            mirrors: "reading 3: two replacing sequences",
            run: |t| {
                t.lands(P0, "Forest", 2);
                let a = t.graveyard(P0, "Lotus Vale");
                let b = t.graveyard(P0, "Lotus Vale");
                enter_together(t, &[a, b], P0, None);
            },
        },
        Scenario {
            name: "two_sheltered_valleys_entering_together",
            mirrors: "reading 3: two replacing sequences",
            run: |t| {
                let a = t.graveyard(P0, "Sheltered Valley");
                let b = t.graveyard(P0, "Sheltered Valley");
                enter_together(t, &[a, b], P0, None);
            },
        },
        Scenario {
            name: "sheltered_valley_second",
            mirrors: "cards_enter::sheltered_valley_sacrifices_the_others_first",
            run: |t| {
                t.battlefield(P0, "Sheltered Valley");
                let v = t.hand(P0, "Sheltered Valley");
                let _ = t.play_land(P0, v);
            },
        },
        Scenario {
            name: "land_equilibrium_opponent_plays",
            mirrors: "cards_enter::land_equilibrium_however_and_under_whoever",
            run: |t| {
                t.battlefield(P0, "Land Equilibrium");
                t.lands(P0, "Forest", 1);
                t.lands(P1, "Forest", 1);
                t.set_step(P1, Step::PrecombatMain);
                let l = t.hand(P1, "Forest");
                let _ = t.play_land(P1, l);
            },
        },
        Scenario {
            name: "land_equilibrium_and_heart_of_yavimaya",
            mirrors: "cards_enter::land_equilibrium_and_the_lands_own_replacement (reading 12)",
            run: |t| {
                t.battlefield(P0, "Land Equilibrium");
                t.lands(P0, "Plains", 2);
                let f = t.battlefield(P1, "Forest");
                t.lands(P1, "Plains", 1);
                t.set_step(P1, Step::PrecombatMain);
                let h = t.hand(P1, "Heart of Yavimaya");
                pick(t, P1, 1);
                t.answer_choose(P1, &[o(f)]);
                let _ = t.play_land(P1, h);
            },
        },
        Scenario {
            name: "breeding_pool_pay",
            mirrors: "cards_enter::breeding_pool_paid_by_the_player_who_will_control_it",
            run: |t| {
                let b = t.hand(P0, "Breeding Pool");
                t.answer_yes(P0, true);
                let _ = t.play_land(P0, b);
            },
        },
        Scenario {
            name: "breeding_pool_decline",
            mirrors: "cards_enter::breeding_pool_put_onto_the_battlefield_tapped",
            run: |t| {
                let b = t.hand(P0, "Breeding Pool");
                t.answer_yes(P0, false);
                let _ = t.play_land(P0, b);
            },
        },
        Scenario {
            name: "breeding_pool_with_spelunking",
            mirrors: "cards_enter::spelunking_order_with_a_lands_own_enters_tapped",
            run: |t| {
                t.battlefield(P0, "Spelunking");
                let b = t.hand(P0, "Breeding Pool");
                t.answer_yes(P0, false);
                let _ = t.play_land(P0, b);
            },
        },
        Scenario {
            name: "thunder_thrash_elder_devours",
            mirrors: "cr614::devour (reading 3)",
            run: |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Memnite");
                t.answer_choose(P0, &[o(a), o(b)]);
                cast(t, P0, "Thunder-Thrash Elder", "Mountain", 3, &[]);
            },
        },
        Scenario {
            name: "two_devourers_entering_together",
            mirrors: "cr614::r614_13b_creatures_entering_together_cant_share_a_devoured_creature (reading 3)",
            run: |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Memnite");
                let e1 = t.graveyard(P0, "Thunder-Thrash Elder");
                let e2 = t.graveyard(P0, "Thunder-Thrash Elder");
                t.answer_choose(P0, &[o(a)]);
                t.answer_choose(P0, &[o(b)]);
                enter_together(t, &[e1, e2], P0, None);
            },
        },
        Scenario {
            name: "kalitas_and_soul_warden_dying_together",
            mirrors: "reading 3: a replacement's sequence and the step's other events",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                t.battlefield(P0, "Soul Warden");
                t.battlefield(P1, "Grizzly Bears");
                cast(t, P0, "Day of Judgment", "Plains", 4, &[]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "darkness_crystal_exiling_rampaging_ferocidon",
            mirrors: "reading 3: a \"can't\" effect of the creature whose dying is replaced",
            run: |t| {
                t.battlefield(P1, "The Darkness Crystal");
                let f = t.battlefield(P0, "Rampaging Ferocidon");
                bolt(t, P1, f);
            },
        },
        Scenario {
            name: "darkness_crystal_exiling_plague_drone",
            mirrors: "reading 3: a replacement effect of the creature whose dying is replaced",
            run: |t| {
                t.battlefield(P0, "The Darkness Crystal");
                let d = t.battlefield(P1, "Plague Drone");
                cast(t, P0, "Murder", "Swamp", 3, &[o(d)]);
            },
        },
        Scenario {
            name: "lotus_vale_entering_as_a_forest_returns_to_hand",
            mirrors: "corpus: Lotus Vale, with an object that leaves in the same event",
            run: |t| {
                let vale = t.hand(P0, "Lotus Vale");
                let forest = t.battlefield(P0, "Forest");
                t.battlefield(P0, "Swamp");
                let mv = |obj, to, controller| MoveEv {
                    obj,
                    to,
                    pos: LibraryPosition::Top,
                    cause: MoveCause::Effect,
                    by: Some(P0),
                    etb: EtbInfo {
                        controller,
                        ..Default::default()
                    },
                    source: None,
                };
                t.g.move_objects(vec![
                    mv(vale, Zone::Battlefield, Some(P0)),
                    mv(forest, Zone::Hand(P0), None),
                ]);
                t.settle();
            },
        },
        Scenario {
            name: "land_equilibrium_first_then_heart",
            mirrors: "cards_enter::land_equilibrium_and_the_lands_own_replacement (reading 12)",
            run: |t| {
                t.battlefield(P0, "Land Equilibrium");
                t.lands(P0, "Plains", 2);
                let f = t.battlefield(P1, "Forest");
                t.lands(P1, "Plains", 1);
                t.set_step(P1, Step::PrecombatMain);
                let h = t.hand(P1, "Heart of Yavimaya");
                pick(t, P1, 0);
                t.answer_choose(P1, &[o(f)]);
                let _ = t.play_land(P1, h);
            },
        },
        Scenario {
            name: "breeding_pool_entering_under_another_players_control",
            mirrors: "cards_enter::breeding_pool_paid_by_the_player_who_will_control_it (reading 7)",
            run: |t| {
                let b = t.graveyard(P1, "Breeding Pool");
                t.answer_yes(P0, true);
                t.answer_yes(P1, true);
                enter_together(t, &[b], P0, Some(P0));
            },
        },
        Scenario {
            name: "notion_thief_after_a_draw_from_an_empty_library",
            mirrors: "cards_draw::notion_thief_first_draw_in_their_draw_step (reading 13)",
            run: |t| {
                t.battlefield(P0, "Notion Thief");
                t.battlefield(P1, "Platinum Angel");
                t.g.players[1].library.clear();
                t.advance_to(P1, Step::Draw);
                cast(t, P1, "Opt", "Island", 1, &[]);
            },
        },
        Scenario {
            name: "black_vise_enters",
            mirrors: "corpus: Black Vise",
            run: |t| {
                cast(t, P0, "Black Vise", "Island", 1, &[]);
            },
        },
    ]
}
