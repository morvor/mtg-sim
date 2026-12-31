//! State kept by the rules of keyword abilities (CR 702) that isn't a characteristic or
//! status of any object: designations of players and what happened earlier in the game.
//! Kept in [`crate::game::Game::kw_state`].

use crate::types::*;
use smol_str::SmolStr;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct KeywordState {
    /// Players who have an enduring story (CR 702.195b): once a player gets it, they keep
    /// it for the rest of the game.
    pub enduring_story: BTreeSet<PlayerId>,
    /// The names of the spells each player controlled that have resolved this game, for
    /// "if this is the first time a spell you control with this spell's name has resolved
    /// this game" (paradigm, CR 702.192a).
    pub resolved_spell_names: BTreeMap<PlayerId, BTreeSet<SmolStr>>,
    /// How many times each power-up ability (the permanent, the ability by
    /// `ability_origin::counted_as`) has been activated (CR 702.193a: "Activate this ability
    /// only once").
    pub power_up_activations: BTreeMap<(ObjectId, u64), u32>,
    /// The mana spent on each cost paid by a resolving "you may pay [cost]", in order
    /// (see `kw/payment_mana.rs`: "for each {B} or {R} spent this way").
    pub payments: Vec<Vec<crate::mana::ManaType>>,
    /// While one instruction copies a spell for each of several objects (one copy event,
    /// `copy::begin_copy_event`): each spell copied in it, with the player who copied it
    /// and the copy effect's exceptions, whose added copies ("instead copy it that many
    /// times plus an additional time") are made once, as the instruction ends. `None`
    /// otherwise.
    pub copy_event: Option<Vec<(ObjectId, PlayerId, Vec<crate::ability::Modification>)>>,
    /// During a state-based action check: the sector designations chosen for the creatures
    /// without one as the check began (CR 704.5u), given with the check's other actions,
    /// after its zone changes (`kw/space_sculptor.rs`).
    pub pending_sectors: Vec<(ObjectId, SmolStr)>,
}
