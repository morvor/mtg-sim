//! Piles of exiled cards (`patterns/r700_exiled_piles.rs`, CR 700.3): "Exile any number of
//! them in a face-down pile and the rest in a face-up pile." (a separation into two piles
//! and the exile of each) and "Put that pile into your hand." (the chosen pile).

use super::players::Case;
use super::*;
use crate::piles::{PileAction, CHOSEN, OTHER, PILE_A, PILE_B};

impl Renderer<'_> {
    /// The instructions at the start of `v` said as one, and how many effects it takes.
    pub(crate) fn piles_seq(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        if let [Effect::Piles(a), Effect::Piles(b), Effect::Piles(c), ..] = v {
            if let (
                PileAction::Separate {
                    what,
                    separator: PlayerRef::You,
                    count: 0,
                    face_down: false,
                    own: false,
                },
                PileAction::ExileAsPile {
                    what: Sel::Var(pa),
                    pile: 0,
                    face_down: true,
                    seen_by: Some(PlayerRef::You),
                },
                PileAction::ExileAsPile {
                    what: Sel::Var(pb),
                    pile: 1,
                    face_down: false,
                    seen_by: None,
                },
            ) = (a.as_ref(), b.as_ref(), c.as_ref())
            {
                if *pa == PILE_A && *pb == PILE_B {
                    let w = self.sel(what, Case::Obj);
                    return Some((
                        format!(
                            "exile any number of {w} in a face-down pile and the rest in a face-up pile"
                        ),
                        3,
                    ));
                }
            }
        }
        if let [Effect::Move {
            what: Sel::Var(p),
            to,
        }, rest @ ..] = v
        {
            let other_follows =
                matches!(rest.first(), Some(Effect::Move { what: Sel::Var(o), .. }) if *o == OTHER);
            let plain = Destination::zone(to.zone);
            if *p == CHOSEN && !other_follows && format!("{to:?}") == format!("{plain:?}") {
                let zone = match to.zone {
                    ZoneKind::Hand => "your hand",
                    ZoneKind::Graveyard => "your graveyard",
                    _ => return None,
                };
                return Some((format!("put that pile into {zone}"), 1));
            }
        }
        None
    }
}
