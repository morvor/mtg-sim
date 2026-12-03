//! Arboria: "Creatures can't attack a player unless that player cast a spell or put a
//! nontoken permanent onto the battlefield during their last turn." (CR 508.1c).
//!
//! What matters is what the player did, not the results: a countered spell still counts,
//! and so does a permanent that left (rulings). Planeswalkers can still be attacked.

use super::{active, marker, ManualAbility};
use crate::events::Event;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::linked_notes::{LinkKey, Noted};
use crate::object::Zone;
use crate::types::{Entity, ObjectId, PlayerId};

const NO_ATTACK: &str = "card:Arboria:creatures can't attack players who did nothing last turn";
/// Records `[player, turn]`: the turns each player began.
const TURNS: &str = "card:Arboria:turns";
/// Records `[player, turn]`: turns in which the player cast a spell or put a nontoken
/// permanent onto the battlefield.
const ACTED: &str = "card:Arboria:acted";
const TEXT: &str = "Creatures can't attack a player unless that player cast a spell or put a nontoken permanent onto the battlefield during their last turn.";

inventory::submit! { ManualAbility {
    card: "Arboria",
    face: 0,
    text: TEXT,
    build: |_| vec![marker(NO_ATTACK, TEXT)],
    reason: "can't attack a player who didn't cast a spell or put a nontoken permanent onto the battlefield during their last turn: unique",
} }

fn record(g: &mut Game, key: &str, p: PlayerId) {
    let row = vec![Noted::Player(p), Noted::Turn(g.turn.number)];
    g.linked_notes.insert(LinkKey::rule(key), row);
}

/// Whether `p` may be attacked: they acted during their last turn.
fn acted_last_turn(g: &Game, p: PlayerId) -> bool {
    let now = g.turn.number;
    let last = g
        .linked_notes
        .records(&LinkKey::rule(TURNS))
        .iter()
        .filter(|r| r[0] == Noted::Player(p))
        .filter_map(|r| r[1].turn())
        .filter(|t| *t < now || p != g.turn.active)
        .max();
    last.is_some_and(|t| {
        g.linked_notes
            .contains(&LinkKey::rule(ACTED), &[Noted::Player(p), Noted::Turn(t)])
    })
}

struct Rules;

impl KeywordRules for Rules {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn on_event(&self, g: &mut Game, ev: &Event) {
        match ev {
            Event::TurnBegan { active, .. } => record(g, TURNS, *active),
            Event::SpellCast { player, .. } if *player == g.turn.active => {
                record(g, ACTED, *player)
            }
            Event::ZoneChange {
                new,
                to: Zone::Battlefield,
                by: Some(p),
                ..
            } if *p == g.turn.active && !g.obj(*new).is_token() => record(g, ACTED, *p),
            _ => {}
        }
    }
    fn attack_declaration_ok(&self, g: &Game, decl: &[(ObjectId, Entity)]) -> bool {
        if active(g, NO_ATTACK).is_empty() {
            return true;
        }
        decl.iter().all(|(_, d)| match d {
            Entity::Player(p) => acted_last_turn(g, *p),
            Entity::Object(_) => true,
        })
    }
}

inventory::submit! { KeywordRegistration(&Rules) }
