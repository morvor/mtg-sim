//! "If you would pay life while your library has at least that many cards in it, exile
//! that many cards from the top of your library instead." (Ashiok, Wicked Manipulator): a
//! replacement effect on paying life (CR 119.4, 614.1a), compiled to a
//! `StaticEffect::Custom` (see `oracle/patterns/r119_pay_life_exile_instead.rs`).
//!
//! It isn't optional, and it doesn't let a player pay more life than their life total
//! (that's checked before it applies). Cards entering the battlefield from that library
//! (a land played from the top of it, paying life as it enters) aren't counted or exiled
//! (CR 614.13b).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::LibraryPosition;
use crate::events::MoveCause;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::Zone;
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::*;

/// `StaticEffect::Custom` name of the ability.
pub const PAY_LIFE_EXILE_INSTEAD: &str = "pay life: exile that many from library instead";

pub struct PayLifeExileInstead;

/// The permanent whose ability applies to `p`'s paying `n` life, with the cards it exiles.
fn exiled_instead(g: &Game, p: PlayerId, n: u32) -> Option<(ObjectId, Vec<ObjectId>)> {
    let mut customs = g.statics.customs.iter();
    let (source, _, _) =
        customs.find(|(_, ctl, name)| *ctl == p && name == PAY_LIFE_EXILE_INSTEAD)?;
    // The library's cards from the top, leaving out any entering the battlefield.
    let library = g.player(p).library.iter().rev().copied();
    let cards: Vec<ObjectId> = library
        .filter(|c| !g.entering.contains(c))
        .take(n as usize)
        .collect();
    (cards.len() == n as usize).then_some((*source, cards))
}

impl KeywordRules for PayLifeExileInstead {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn replaces_paying_life(&self, g: &Game, p: PlayerId, n: u32) -> bool {
        exiled_instead(g, p, n).is_some()
    }

    fn pay_life_instead(&self, g: &mut Game, p: PlayerId, n: u32) -> bool {
        if g.dirty {
            g.recompute();
        }
        let Some((source, cards)) = exiled_instead(g, p, n) else {
            return false;
        };
        g.log(|g| {
            format!(
                "{} exiles {n} cards instead of paying life ({})",
                p,
                g.describe(source)
            )
        });
        let moves = cards
            .iter()
            .map(|c| MoveEv {
                obj: *c,
                to: Zone::Exile,
                pos: LibraryPosition::Top,
                cause: MoveCause::Effect,
                by: Some(p),
                etb: EtbInfo::default(),
                source: Some(source),
            })
            .collect();
        g.move_objects(moves);
        true
    }
}

inventory::submit! { KeywordRegistration(&PayLifeExileInstead) }
