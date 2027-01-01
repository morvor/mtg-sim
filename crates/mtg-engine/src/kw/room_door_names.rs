//! "different names among unlocked doors of Rooms you control" (Central Elevator //
//! Promising Stairs, CR 709.5): the distinct names of the Rooms the controller controls that
//! have an unlocked door. A Room doesn't have the name of a locked half (CR 709.5), and a name
//! that's in neither half counts too: Spy Kit's on a Room that's a creature (CR 612.7;
//! interpretation `names-among-unlocked-doors-are-the-rooms-names`).

use super::{KeywordRegistration, KeywordRules};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;

/// `Value::Custom`: the number of different names among the unlocked doors of Rooms the
/// controller controls.
pub const DIFFERENT_DOOR_NAMES: &str = "rooms:different names among unlocked doors you control";

pub struct RoomDoorNames;

impl KeywordRules for RoomDoorNames {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_value(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<i64> {
        if name != DIFFERENT_DOOR_NAMES {
            return None;
        }
        let rooms = g.battlefield.iter().filter(|o| {
            g.obj(**o).controller == ctx.controller
                && crate::rooms::is_room(g, **o)
                && crate::rooms::unlocked(g, **o) != [false, false]
        });
        let names = crate::names::number_of_names(rooms.map(|o| &g.obj(*o).chars));
        Some(names as i64)
    }
}

inventory::submit! { KeywordRegistration(&RoomDoorNames) }
