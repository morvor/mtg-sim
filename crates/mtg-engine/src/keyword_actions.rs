//! Keyword actions (CR 701) implemented in code.

/// `Event::Custom` name of a player investigating (CR 701.16a): "whenever you
/// investigate".
pub const INVESTIGATED: &str = "investigate";

/// `Event::Custom` name of a creature fighting (CR 701.14a), about that creature and its
/// controller: "whenever a creature you control fights".
pub const FOUGHT: &str = "fight";

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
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
                    // "Whenever you investigate": each time (Erdwal Illuminator).
                    g.emit(crate::events::Event::Custom {
                        name: INVESTIGATED.into(),
                        player: Some(p),
                        obj: None,
                        amount: 0,
                    });
                    if let Some(spec) = crate::tokens::predefined("Clue") {
                        let chars = crate::tokens::token_characteristics(&spec);
                        g.create_tokens(
                            p,
                            crate::replacement::TokenCreate {
                                chars,
                                card: None,
                                tapped: false,
                                attacking: None,
                                copy_of: None,
                                copy_exceptions: vec![],
                            },
                            1,
                            ctx.source,
                        );
                    }
                }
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

/// CR 701.61a: forage — exile three cards from your graveyard or sacrifice a Food.
/// Returns false if impossible. See `kwa/evidence_forage.rs`.
pub fn forage(g: &mut Game, p: PlayerId, src: Option<ObjectId>, ctx: &Ctx) -> bool {
    crate::kwa::evidence_forage::forage(g, p, src, ctx)
}
