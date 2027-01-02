//! # mtg-engine
//!
//! A Magic: The Gathering rules engine for simulations, implementing the Comprehensive
//! Rules (see `data/comprehensive-rules.txt`) over Scryfall oracle card data.
//!
//! ## Architecture
//!
//! * [`game::Game`] holds the entire game state. Objects live in an arena indexed by
//!   [`types::ObjectId`]; every zone change creates a new object (CR 400.7) and the old one
//!   remains as last known information.
//! * [`ability`] is the data language card text compiles into; [`oracle`] is the
//!   compiler from Scryfall oracle text; [`resolve`] interprets effects.
//! * Characteristics are computed by the layer system in [`layers`] (CR 613).
//! * Events ([`events`]) drive triggered abilities ([`triggers`], CR 603); proposed events
//!   pass through replacement effects ([`replacement`], CR 614–616) before happening.
//! * [`turn`] runs the turn structure and priority loop; [`sba`] performs state-based
//!   actions; [`casting`] handles casting/activation/costs; [`combat`] handles combat.
//! * Players make choices through the [`decision::Agent`] trait.
//! * Keyword abilities are implemented in [`keyword_impls`] and the [`kw`] registry.
//! * [`testing`] provides a harness for rules tests.

pub mod ability;
pub mod ability_grants;
pub mod ability_origin;
pub mod acquired_links;
pub mod actions;
pub mod activation_costs;
pub mod adventure;
pub mod agents;
pub mod aggregates;
pub mod alike_tokens;
pub mod ante;
pub mod apnap;
pub mod as_though;
pub mod attach;
pub mod attack_choice;
pub mod attraction_cards;
pub mod battle;
pub mod behold;
pub mod bidding;
pub mod block_choice;
pub mod card;
pub mod card_gone;
pub mod card_parts;
pub mod card_tiers;
pub mod cards;
pub mod cases;
pub mod cast_faces;
pub mod cast_rules;
pub mod casting;
pub mod casual;
pub mod choices;
pub mod choosing_opponent;
pub mod chosen_object_value;
pub mod classes;
pub mod combat;
pub mod combat_export;
pub mod commander_rules;
pub mod control_change;
pub mod copy;
pub mod copy_rules;
pub mod cost_choices;
pub mod cost_effects;
pub mod cost_needs;
pub mod cost_order;
pub mod cost_rules;
pub mod cost_sets;
pub mod costs_export;
pub mod counter_replacement;
pub mod counter_rules;
pub mod counters_together;
pub mod counts_as_named;
pub mod create_rules;
pub mod custom;
pub mod damage_together;
pub mod decision;
pub mod deck;
pub mod default_x;
mod defending_player;
pub mod defined_x_costs;
pub mod delayed_batches;
pub mod designations;
pub mod destinations;
pub mod dfc;
pub mod dice;
pub mod dice_exchange;
pub mod dig_steps;
pub mod discard_rules;
pub mod draft;
pub mod draw_rules;
pub mod dungeons;
pub mod duration_refs;
pub mod duration_windows;
pub mod end_turn;
pub mod entering_counters;
pub mod entry_actions;
pub mod entry_costs;
pub mod entry_replacement_order;
pub mod eval;
pub mod event_causes;
pub mod event_feed;
pub mod events;
pub mod excess_damage;
pub mod exchange;
pub mod facedown;
pub mod flip;
pub mod followup_loops;
pub mod for_each_events;
pub mod game;
pub mod game_end;
pub mod game_rules;
pub mod game_terms;
pub mod granted_by;
pub mod granted_captures;
pub mod history_query;
pub mod hybrid_halves;
pub mod impossible_options;
pub mod joint_costs;
pub mod kept_mana_abilities;
pub mod keyword_actions;
pub mod keyword_actions_impl;
pub mod keyword_impls;
pub mod keywords;
pub mod kw;
pub mod kwa;
pub(crate) mod layer_independence;
pub mod layers;
pub mod layers_export;
pub mod leaves_with_loser;
pub mod legend_rule;
pub mod library;
mod life_payments;
pub mod life_totals;
pub mod limited_basics;
pub mod linked_notes;
mod linked_statics;
pub mod liveness;
pub mod lookback_reads;
pub mod mana;
pub mod mana_abilities;
pub mod mana_change;
pub mod mana_value;
pub mod match_play;
pub mod merge;
pub mod mill_rules;
pub mod modal_history;
pub mod mode_players;
pub mod monarch_initiative;
pub mod mulligan;
pub mod multiplayer;
pub(crate) mod must_target;
pub mod names;
pub mod next_spell;
pub mod next_turn;
pub mod noted_mana;
pub mod object;
pub mod once_each_turn;
pub mod one_move;
pub mod opening_hand;
pub mod oracle;
pub mod oracle_ext;
pub(crate) mod pay_times;
pub mod payment_rules;
pub mod per_object_order;
pub mod per_player_targets;
pub mod permissions;
pub mod piles;
pub mod planechase;
pub mod player_control;
pub mod prevention;
pub mod procedures;
pub mod prohibitions;
pub mod prompts;
pub mod properties;
pub mod radiation;
pub mod random_acts;
pub mod record_file;
pub mod relational;
pub mod repeat_process;
pub mod replace_log;
pub mod replacement;
pub mod resolve;
pub mod restart;
pub mod reveal;
pub mod reveal_library;
pub mod reversal;
pub mod rooms;
pub mod rule_statics;
pub mod saga;
pub mod sba;
pub mod scry_rules;
pub mod search_rules;
pub mod seats;
pub mod settle_export;
pub mod shortcuts;
pub mod shuffle_rules;
pub mod simultaneous;
pub mod skip;
pub mod special_actions;
pub mod spell_choice;
pub mod spell_costs;
pub mod spell_preview;
pub mod spells_cast_before;
pub mod splice;
pub mod stack;
pub mod stack_ability_filters;
pub mod stack_export;
pub mod start;
pub mod static_copy;
pub mod step_durations;
pub mod stickers;
pub mod structure;
pub mod subgame;
pub mod subtype_gain;
pub mod tallies;
pub(crate) mod target_costs;
pub mod target_groups;
pub mod target_rules;
pub mod teams;
pub mod testing;
pub mod text_change;
pub mod token_limit;
pub mod tokens;
pub mod tokens_predefined;
pub mod transform_rules;
pub mod trigger_limits;
pub mod trigger_timing;
pub mod trigger_x;
pub mod triggers;
pub mod turn;
pub mod turn_order_choices;
pub mod turn_start;
pub mod turn_structure;
pub mod types;
pub mod untap_choice;
pub mod untap_limits;
pub mod until;
pub mod variants;
pub mod x_cost_filters;
pub mod zones;

pub use card::{card, CardDb, CardDef};
pub use decision::{Action, Agent, Answer, Decision};
pub use game::{Game, GameConfig, GameResult};
pub use types::{Entity, ObjectId, PlayerId};

/// Re-export of the data crate (CR, Scryfall) and its citation macros.
pub use mtg_data;
pub use mtg_data::{cr, cr_example, interp, release_note, rulesguru, ruling};
