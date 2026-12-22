#![allow(dead_code)]
pub use mtg_stack_ref::cards::{self, Card};
pub use mtg_stack_ref::*;

pub const P0: PlayerId = 0;
pub const P1: PlayerId = 1;
pub const P2: PlayerId = 2;

/// Casts a card, panicking on an illegal announcement.
pub fn cast(g: &mut Game, player: PlayerId, card: Card, ann: Announcement) -> ObjId {
    g.cast(player, card.0, card.1, ann)
        .expect("legal announcement")
}

/// Whether the announcement is legal (an illegal one is reversed).
pub fn legal(g: &mut Game, player: PlayerId, card: Card, ann: Announcement) -> bool {
    let n = g.objects.len();
    let r = g.cast(player, card.0, card.1, ann);
    match r {
        Ok(id) => {
            // undo: take it off the stack again
            g.stack.retain(|s| *s != id);
            g.objects.truncate(n);
            true
        }
        Err(_) => {
            assert_eq!(
                g.objects.len(),
                n,
                "an illegal announcement leaves nothing behind"
            );
            false
        }
    }
}

pub fn ts(t: &[TargetRef]) -> Vec<Vec<TargetRef>> {
    vec![t.to_vec()]
}

pub fn damage_to(events: &[Event], t: TargetRef) -> i32 {
    events
        .iter()
        .map(|e| match e {
            Event::Damage { to, amount, .. } if *to == t => *amount,
            _ => 0,
        })
        .sum()
}

pub fn resolved(events: &[Event], id: ObjId) -> bool {
    events.contains(&Event::Resolved(id))
}
