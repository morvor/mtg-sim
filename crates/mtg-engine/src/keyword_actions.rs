//! Keyword actions (CR 701) implemented in code.

/// `Event::Custom` name of a player investigating (CR 701.16a): "whenever you
/// investigate".
pub const INVESTIGATED: &str = "investigate";

/// Named effect: its controller has investigated, the Clue being created with what others create
/// (`simultaneous.rs`).
pub const HAS_INVESTIGATED: &str = "has investigated";

/// `Event::Custom` name of a creature fighting (CR 701.14a), about that creature and its
/// controller: "whenever a creature you control fights".
pub const FOUGHT: &str = "fight";

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::replacement::TokenCreate;
use crate::types::*;

impl Game {
    /// Each of these creatures fought (CR 701.14a), at the same time.
    pub(crate) fn emit_fought(&mut self, creatures: &[ObjectId]) {
        for &c in creatures {
            self.emit(crate::events::Event::Custom {
                name: FOUGHT.into(),
                player: Some(self.obj(c).controller),
                obj: Some(c),
                amount: 0,
            });
        }
    }
}

/// "Whenever you investigate": each time (Erdwal Illuminator).
pub(crate) fn investigated(g: &mut Game, p: PlayerId) {
    g.emit(crate::events::Event::Custom {
        name: INVESTIGATED.into(),
        player: Some(p),
        obj: None,
        amount: 0,
    });
}

/// The Clue token `p` creates each time they investigate (CR 701.16a), as
/// [`Game::create_tokens_together`] takes it.
pub(crate) fn clue(
    p: PlayerId,
    source: Option<ObjectId>,
) -> Option<(PlayerId, TokenCreate, u32, Option<ObjectId>)> {
    let clue = TokenCreate {
        chars: crate::tokens::token_characteristics(&crate::tokens::predefined("Clue")?),
        card: None,
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    Some((p, clue, 1, source))
}

pub fn perform(
    g: &mut Game,
    action: KeywordAction,
    who: &PlayerRef,
    what: &Sel,
    n: &Value,
    ctx: &mut Ctx,
) {
    // Keyword actions implemented in the `kwa/` registry.
    if crate::kwa::perform(g, action, who, what, n, ctx) {
        return;
    }
    let players = g.eval_players(who, ctx);
    let objs = g.resolve_objects(what, ctx);
    let k = g.eval_value(n, ctx).max(0) as u32;
    match action {
        // CR 701.16a: create a Clue token ("investigate X times" with X = 0: none).
        KeywordAction::Investigate => {
            for i in 0..k {
                // Investigating several times is sequential: each Clue is created by its
                // own event, so "whenever one or more tokens enter" triggers once per Clue
                // (Tamiyo Meets the Story Circle's ruling; CR 603.2c; register
                // `sequential-investigations-are-separate-events`). Players investigating
                // at the same time still do so simultaneously (CR 101.4): one event for
                // each round of their investigations.
                if i > 0 {
                    g.end_event_batch();
                }
                for &p in &players {
                    investigated(g, p);
                }
                let clue = |p: &PlayerId| clue(*p, ctx.source);
                g.create_tokens_together(players.iter().filter_map(clue).collect());
            }
        }
        // CR 701.34a: proliferate.
        KeywordAction::Proliferate => {
            let before = g.events.len();
            for p in players {
                crate::keyword_actions_impl::proliferate(g, p, ctx);
            }
            // "Proliferate, then choose any number of permanents you control that had a
            // counter put on them this way." (CR 608.2c): what it put counters on.
            let mut got: Vec<Entity> = Vec::new();
            for ev in &g.events[before.min(g.events.len())..] {
                if let crate::events::Event::CountersAdded { target, n, .. } = ev {
                    if *n > 0 && matches!(target, Entity::Object(_)) && !got.contains(target) {
                        got.push(*target);
                    }
                }
            }
            ctx.set_var(crate::ability::vars::IT, got);
        }
        // CR 701.4a: behold a [quality].
        KeywordAction::Behold => {
            let quality = crate::behold::quality(what);
            for p in players {
                crate::behold::behold(g, p, &quality, k.max(1), ctx);
            }
        }
        other => crate::keyword_actions_impl::perform(g, other, &players, &objs, k, ctx),
    }
}

/// CR 701.59a: collect evidence N — exile cards with total mana value N or greater from
/// your graveyard. Returns false if impossible. See `kwa/evidence_forage.rs`.
pub fn collect_evidence(g: &mut Game, p: PlayerId, n: u32, src: Option<ObjectId>) -> bool {
    crate::kwa::evidence_forage::collect_evidence(g, p, n, src)
}
