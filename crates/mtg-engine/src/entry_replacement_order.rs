//! The order in which the replacement effects that modify how several permanents enter
//! the battlefield at the same time are applied (CR 616.1, 616.1e–g, 614.12).
//!
//! Each permanent's own effects ("As this creature enters, ...", "This creature enters
//! with ...") are applied one at a time, in the order their controller chooses: the CR's
//! example of two Voice of All tokens created at once ("the effects of the two Voice of
//! All tokens may be applied in either order", 616.1g) and Thief of Blood's ruling ("If
//! more than one Thief of Blood enters the battlefield at the same time, you can apply
//! the replacement effect of any of them.") give that choice to the player, whichever
//! permanent each effect modifies. Players choose in APNAP order (616.1), each for the
//! permanents that would enter under their control (`entering-would-be-controller-chooses`):
//! `Game::move_objects` already handles the moves player by player.
//!
//! Which effects modify how each of them enters is determined as their entering is
//! proposed, before any of those effects is applied (614.12; [`Game::entry_snapshot`]):
//! an effect that applied then still applies whatever applying another permanent's effects
//! did to what generated it, made it leave the battlefield (Rhythm of the Wild's ruling: "If
//! Rhythm of the Wild leaves the battlefield at the same time that a nontoken creature
//! enters the battlefield (most likely because that creature has a replacement effect, such
//! as that of Rescuer Sphinx), that creature still gets a +1/+1 counter or haste.") or
//! turned it face down (Ixidron's; decided by the user, Nov 20). So a Rescuer Sphinx
//! returning Rhythm of the Wild doesn't take riot away from a creature entering with it,
//! and Ixidron turning Grumgully, the Generous face down doesn't take Grumgully's counter
//! away from one, whichever is applied first. (What such an effect counts, Master
//! Biomancer's power, is still counted as it's applied.)
//!
//! The order matters only when applying one permanent's effects can change what another's
//! do: one of them acts on the game as it's applied (Thief of Blood removes every
//! counter, Sutured Ghoul exiles cards from a graveyard, Ixidron turns creatures face
//! down, Lotus Vale's "sacrifice two untapped lands instead") and another one reads the
//! game or acts on it too (Golgari Grave-Troll counts the creature cards in its owner's
//! graveyard, Clone chooses a creature to copy, a second Thief of Blood, an effect another
//! permanent generates, which can count something about that permanent). Choices,
//! conditions and life or energy payments (paid once all the choices are made, CR 614.12b,
//! `entry_costs.rs`) change nothing as they're made, so
//! permanents with only such effects, or only effects that read the game, are applied in
//! the order of the moves without a question. When the order can matter, the player is
//! asked, before each of those permanents' effects are applied, which of the remaining
//! ones comes next (616.1f: "this process is repeated"), with the next one in the order
//! of the moves as the default (interpretation `simultaneous-entries-ordered-by-controller`).

use crate::ability::{CostPart, Effect, ReplacementAction, Value};
use crate::decision::{Answer, Decision};
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::{EntrySnapshot, MoveEv, ReplEvent};
use crate::types::PlayerId;
use std::rc::Rc;

/// What applying a replacement effect that modifies how a permanent enters does besides
/// modifying that permanent's entering.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Reach {
    /// Nothing that depends on the game or changes it: "enters tapped", "enters with two
    /// +1/+1 counters on it" (the permanent's own abilities).
    Plain,
    /// Reads the game or asks for a choice, but changes nothing as it's applied: "enters
    /// with a +1/+1 counter for each creature card in your graveyard", "you may have it
    /// enter as a copy of any creature on the battlefield", "choose a color", "enters
    /// tapped unless a player has 13 or less life", "you may pay 2 life" (paid later). An
    /// effect another permanent generates ("Each other creature you control enters with a
    /// number of additional +1/+1 counters on it equal to Master Biomancer's power") can
    /// depend on that permanent too.
    Reads,
    /// Changes the game as it's applied, but moves no object to another zone: puts a
    /// counter on an artifact, taps permanents to pay a cost.
    Acts,
    /// May move objects it chooses to another zone as it's applied: exiles or sacrifices
    /// objects, returns a permanent to its owner's hand (CR 614.13a restricts what it can
    /// choose, [`moves_objects`]).
    Moves,
}

/// Whether an "as [this] enters" effect may move objects it chooses to another zone (CR
/// 614.13a restricts only choices of "objects that will also change zones"). Unknown
/// effects may: only effects known to move nothing (choosing and remembering, counters,
/// what it enters with or as, the host it enters attached to) don't.
pub(crate) fn moves_objects(e: &Effect) -> bool {
    effect_reach(e) == Reach::Moves
}

/// How far an effect performed while a permanent enters reaches (see [`Reach`]). Unknown
/// effects move objects: asking needlessly costs a question, not asking when it matters
/// costs the player a choice.
fn effect_reach(e: &Effect) -> Reach {
    match e {
        Effect::Noop
        | Effect::EnterTapped
        | Effect::EnterPrepared
        | Effect::EnterCopyExceptions(_)
        | Effect::EnterAs(_) => Reach::Plain,
        Effect::EnterWithCounters { n, .. } => value_reach(n),
        Effect::Seq(v) => v.iter().map(effect_reach).max().unwrap_or(Reach::Plain),
        Effect::If {
            then, otherwise, ..
        } => effect_reach(then)
            .max(effect_reach(otherwise))
            .max(Reach::Reads),
        Effect::May { effect, .. } => effect_reach(effect).max(Reach::Reads),
        Effect::ChooseOne { options, .. } => options
            .iter()
            .map(|(_, e)| effect_reach(e))
            .max()
            .unwrap_or(Reach::Plain)
            .max(Reach::Reads),
        // Costs other than life and energy are paid as they're chosen (`entry_costs.rs`).
        Effect::PayOptional {
            cost,
            then,
            otherwise,
            ..
        } => {
            let own = if cost.mana.is_some() {
                Reach::Moves
            } else {
                cost.parts
                    .iter()
                    .map(cost_part_reach)
                    .max()
                    .unwrap_or(Reach::Reads)
            };
            own.max(effect_reach(then)).max(effect_reach(otherwise))
        }
        Effect::ChooseCounterKind { then, .. } => effect_reach(then).max(Reach::Reads),
        // The host it enters attached to: it changes only how it enters.
        Effect::Custom(name) if name == crate::kw::enters_attached::ENTER_ATTACHED_TO_CHOSEN => {
            Reach::Reads
        }
        // "As Sin enters, remove all counters from any number of artifacts, creatures, and
        // enchantments" moves none of them.
        Effect::AddCounters { .. } | Effect::RemoveCounters { .. } => Reach::Acts,
        // Remembering a choice or a number, and effects on the entering permanent itself,
        // performed once it has entered.
        Effect::Choose { .. }
        | Effect::ChooseSource { .. }
        | Effect::Store { .. }
        | Effect::StoreValue { .. }
        | Effect::Note { .. }
        | Effect::NoteLinked { .. }
        | Effect::NoteManaSpent { .. }
        | Effect::SetX { .. }
        | Effect::OnEntry(_) => Reach::Reads,
        Effect::EnterCopyExtra { effect, .. } => effect_reach(effect).max(Reach::Reads),
        // "As this artifact enters, you may have it become a copy of any creature on the
        // battlefield until end of turn" (Cursed Mirror): like Clone's, the copied object
        // stays where it is.
        Effect::BecomeCopy { .. } | Effect::BecomeCopyExcept { .. } => Reach::Reads,
        _ => Reach::Moves,
    }
}

/// How far paying part of a cost as a permanent enters reaches.
fn cost_part_reach(p: &CostPart) -> Reach {
    match p {
        // Life and energy are paid once every entering permanent's choices are made
        // (CR 614.12b); revealing a card changes nothing.
        CostPart::PayLife(_) | CostPart::PayEnergy(_) | CostPart::RevealFromHand { .. } => {
            Reach::Reads
        }
        CostPart::TapUntapped { .. }
        | CostPart::UntapTapped { .. }
        | CostPart::RemoveCountersFromAmong { .. }
        | CostPart::RemoveCountersFromOne { .. }
        | CostPart::PayPlayerCounters { .. } => Reach::Acts,
        _ => Reach::Moves,
    }
}

fn value_reach(v: &Value) -> Reach {
    if matches!(v, Value::Const(_)) {
        Reach::Plain
    } else {
        Reach::Reads
    }
}

/// How far a replacement effect that modifies how a permanent enters reaches.
fn action_reach(a: &ReplacementAction) -> Reach {
    match a {
        ReplacementAction::EnterTapped | ReplacementAction::EnterUntapped => Reach::Plain,
        ReplacementAction::EnterWithCounters(_, n) => value_reach(n),
        ReplacementAction::AsEnters(e) => effect_reach(e),
        // What's done instead of (or besides) entering is done as the effect is applied:
        // "If this land would enter, sacrifice two untapped lands instead. If you do, put
        // this land onto the battlefield." (Lotus Vale), "you may discard a land card
        // instead" (Mox Diamond).
        ReplacementAction::Instead(e)
        | ReplacementAction::Also(e)
        | ReplacementAction::PreventAndThen(_, e) => effect_reach(e).max(Reach::Reads),
        ReplacementAction::Then(a, e) => action_reach(a).max(effect_reach(e)),
        // A copy, control or face-down choice reads the game; an event replaced by another
        // (exiled instead) doesn't change it as it's chosen.
        _ => Reach::Reads,
    }
}

/// For one `Game::move_objects`: the replacement effects that modify how each of the
/// permanents entering the battlefield together enters, determined as that event is
/// proposed, and the players who choose the order in which those of their permanents are
/// applied.
#[derive(Default)]
pub(crate) struct EntryOrder {
    /// Per move (an index into the moves): the effects determined as the event was
    /// proposed (`None`: not entering the battlefield, or entering alone).
    snaps: Vec<Option<Rc<EntrySnapshot>>>,
    /// Per player: the moves whose effects they order (in the order of the moves), and
    /// those not yet applied.
    choosers: Vec<(PlayerId, Vec<usize>, Vec<usize>)>,
}

impl EntryOrder {
    /// For the moves (indices into `moves`, processed in `order`): when two or more
    /// objects enter the battlefield together, the effects that would modify how each one
    /// enters, and the moves whose effects their controller orders: for each player with
    /// two or more permanents entering whose effects reach beyond themselves, one of which
    /// changes the game as it's applied (see the module docs).
    pub(crate) fn new(g: &mut Game, moves: &[MoveEv], order: &[usize]) -> EntryOrder {
        let entering: Vec<usize> = order
            .iter()
            .copied()
            .filter(|i| moves[*i].to == Zone::Battlefield)
            .collect();
        if entering.len() < 2 {
            return EntryOrder::default();
        }
        let mut snaps: Vec<Option<Rc<EntrySnapshot>>> = vec![None; moves.len()];
        for i in &entering {
            snaps[*i] = Some(g.entry_snapshot(&moves[*i]));
        }
        let mut by_player: Vec<(PlayerId, Vec<usize>)> = Vec::new();
        for i in entering {
            let p = g.affected_player(&ReplEvent::Move(moves[i].clone()));
            match by_player.iter_mut().find(|(q, _)| *q == p) {
                Some((_, v)) => v.push(i),
                None => by_player.push((p, vec![i])),
            }
        }
        let mut choosers = Vec::new();
        for (p, mine) in by_player {
            if mine.len() < 2 {
                continue;
            }
            let mut reaching = Vec::new();
            let mut acts = false;
            for i in mine {
                let reach = snaps[i]
                    .as_ref()
                    .into_iter()
                    .flat_map(|s| s.effects())
                    .map(|(_, a, own)| {
                        let r = action_reach(a);
                        if own {
                            r
                        } else {
                            r.max(Reach::Reads)
                        }
                    })
                    .max()
                    .unwrap_or(Reach::Plain);
                if reach > Reach::Plain {
                    reaching.push(i);
                    acts |= reach >= Reach::Acts;
                }
            }
            if reaching.len() >= 2 && acts {
                choosers.push((p, reaching.clone(), reaching));
            }
        }
        EntryOrder { snaps, choosers }
    }

    /// The effects that would modify how the object of move `i` enters, determined as the
    /// event was proposed, to apply them with (`Game::replace_entering`).
    pub(crate) fn snapshot(&self, i: usize) -> Option<Rc<EntrySnapshot>> {
        self.snaps.get(i).cloned().flatten()
    }

    /// The move whose replacement effects are applied in the place of move `slot` (the next
    /// one in the order of the moves): `slot` itself, unless it's one of the permanents
    /// whose order their controller chooses; then the one they choose among those of theirs
    /// not yet applied (CR 616.1, 616.1f), by default the first of them in the order of the
    /// moves.
    pub(crate) fn pick(&mut self, g: &mut Game, moves: &[MoveEv], slot: usize) -> usize {
        let Some(k) = self
            .choosers
            .iter()
            .position(|(_, all, _)| all.contains(&slot))
        else {
            return slot;
        };
        let (p, _, left) = &self.choosers[k];
        let p = *p;
        let left = left.clone();
        if left.is_empty() {
            return slot;
        }
        let pick = if left.len() < 2 {
            0
        } else {
            // "Thief of Blood #61: As ~ enters, remove all counters from all permanents. ..."
            let options: Vec<String> = left
                .iter()
                .map(|i| {
                    let obj = moves[*i].obj;
                    let name = format!("{}: ", g.obj(obj).chars.name);
                    let texts: Vec<String> = self.snaps[*i]
                        .as_ref()
                        .into_iter()
                        .flat_map(|s| s.effects())
                        .map(|(t, _, _)| t.strip_prefix(name.as_str()).unwrap_or(t).to_string())
                        .collect();
                    format!("{}: {}", g.describe(obj), texts.join(" / "))
                })
                .collect();
            match g.ask(p, Decision::ChooseReplacement { options }) {
                Answer::Index(i) if i < left.len() => i,
                _ => 0,
            }
        };
        let i = left[pick];
        self.choosers[k].2.retain(|x| *x != i);
        i
    }
}
