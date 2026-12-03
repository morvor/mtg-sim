//! "Note the name of target instant or sorcery card in your graveyard and put it onto the
//! battlefield face down. It's a 3/3 creature with ..." (`patterns/noted_name_face_down.rs`).

use super::players::Case;
use super::*;
use crate::oracle::patterns::noted_name_face_down::NOTE_NAME;

impl Renderer<'_> {
    /// The note and the move that follows it, as one instruction (how many effects).
    pub(crate) fn noted_name_seq(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Custom(n), m @ Effect::Move {
            what: Sel::Target(0),
            ..
        }, ..] = v
        else {
            return None;
        };
        if n != NOTE_NAME {
            return None;
        }
        let t = self.sel(&Sel::Target(0), Case::Obj);
        let mv = self.effect(m);
        let mv = mv.replacen(
            "return it to the battlefield",
            "put it onto the battlefield",
            1,
        );
        Some((format!("note the name of {t} and {mv}"), 2))
    }
}
