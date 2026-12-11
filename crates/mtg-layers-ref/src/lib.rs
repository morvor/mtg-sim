//! A clean-room reference implementation of the Magic: The Gathering layer system
//! (Comprehensive Rules 613, with 611, 612, 205, 208, 305.7, 707 and 708 where they feed it).
//!
//! It exists to be compared against the engine in `crates/mtg-engine` by a differential
//! harness: it shares no code with that engine and was written from the rules text alone.
//! See the crate README for the model, the JSON input format, and every reading taken where
//! the rules are ambiguous.
//!
//! ```
//! use mtg_layers_ref::{compute, model::*};
//! let state = GameState {
//!     players: vec![],
//!     objects: vec![Object::new(
//!         "bear",
//!         0,
//!         1,
//!         Characteristics::creature("Grizzly Bears", "{1}{G}", &["Bear"], 2, 2),
//!     )
//!     .with_counter("+1/+1", 1)],
//!     effects: vec![],
//! };
//! let out = compute(&state).unwrap();
//! assert_eq!(out.get("bear").unwrap().pt(), Some((3, 3)));
//! ```

pub mod engine;
pub mod mana;
pub mod model;
pub mod output;
pub mod subtype_lists;
pub mod subtypes;

pub use engine::Layer;
pub use model::GameState;
pub use output::{ComputedObject, ComputedPlayer, ComputedState, TraceStep};

use std::collections::HashSet;
use std::fmt;

/// An invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    DuplicateObjectId(String),
    DuplicateEffectId(String),
    /// `referenced_by` names an object id that isn't in the state.
    UnknownObject {
        referenced_by: String,
        id: String,
    },
    Json(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::DuplicateObjectId(id) => write!(f, "duplicate object id {id:?}"),
            Error::DuplicateEffectId(id) => write!(f, "duplicate effect id {id:?}"),
            Error::UnknownObject { referenced_by, id } => {
                write!(f, "{referenced_by} refers to unknown object {id:?}")
            }
            Error::Json(e) => write!(f, "invalid JSON: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// Checks ids and the object references the computation follows.
pub fn validate(state: &GameState) -> Result<(), Error> {
    use model::{Affects, Modification};
    let mut ids = HashSet::new();
    for o in &state.objects {
        if !ids.insert(o.id.as_str()) {
            return Err(Error::DuplicateObjectId(o.id.clone()));
        }
    }
    let check = |by: &str, id: &str| -> Result<(), Error> {
        if ids.contains(id) {
            Ok(())
        } else {
            Err(Error::UnknownObject {
                referenced_by: by.to_string(),
                id: id.to_string(),
            })
        }
    };
    for o in &state.objects {
        if let Some(a) = &o.attached_to {
            check(&format!("object {:?} attached_to", o.id), a)?;
        }
    }
    let mut eids = HashSet::new();
    for e in &state.effects {
        if !eids.insert(e.id.as_str()) {
            return Err(Error::DuplicateEffectId(e.id.clone()));
        }
        let by = format!("effect {:?}", e.id);
        if let Some(s) = &e.source {
            check(&by, s)?;
        }
        if let Affects::Objects(list) = &e.affects {
            for id in list {
                check(&by, id)?;
            }
        }
        for m in &e.mods {
            match m {
                Modification::Copy(c) => {
                    if let Some(s) = &c.source {
                        check(&by, s)?;
                    }
                }
                Modification::FullText { of, .. } => check(&by, of)?,
                _ => {}
            }
        }
    }
    Ok(())
}

/// Computes every object's characteristics and every player's abilities.
pub fn compute(state: &GameState) -> Result<ComputedState, Error> {
    validate(state)?;
    Ok(engine::compute_state(state))
}

/// Parses a [`GameState`] from JSON.
pub fn from_json(json: &str) -> Result<GameState, Error> {
    serde_json::from_str(json).map_err(|e| Error::Json(e.to_string()))
}

/// JSON in, JSON out: parses a [`GameState`], computes it, and serializes the
/// [`ComputedState`].
pub fn compute_json(json: &str) -> Result<String, Error> {
    let state = from_json(json)?;
    let out = compute(&state)?;
    serde_json::to_string_pretty(&out).map_err(|e| Error::Json(e.to_string()))
}
