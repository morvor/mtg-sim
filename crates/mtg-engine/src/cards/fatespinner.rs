//! Fatespinner: "At the beginning of each opponent's upkeep, that player chooses draw
//! step, main phase, or combat phase. The player skips each instance of the chosen step
//! or phase this turn." (CR 614.1b, 614.10).

use super::{map_effect, parse, ManualAbility};
use crate::ability::{Effect, PlayerRef};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::linked_notes::{LinkKey, Noted};
use crate::turn::Step;
use crate::types::PlayerId;

const CHOOSE: &str = "card:Fatespinner:that player chooses a step or phase to skip";
/// Records `[player, turn, choice]`, choice 0 = draw step, 1 = main phase, 2 = combat phase.
const SKIPS: &str = "card:Fatespinner:chosen skips";
const TEXT: &str = "At the beginning of each opponent's upkeep, that player chooses draw step, main phase, or combat phase. The player skips each instance of the chosen step or phase this turn.";

inventory::submit! { ManualAbility {
    card: "Fatespinner",
    face: 0,
    text: TEXT,
    build: |ctx| {
        parse(ctx, "At the beginning of each opponent's upkeep, that player draws a card.")
            .iter()
            .map(|a| map_effect(a, TEXT, |_| Effect::Custom(CHOOSE.into())))
            .collect()
    },
    reason: "an opponent chooses a step or phase to skip each instance of this turn: unique",
} }

struct Rules;

impl KeywordRules for Rules {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name != CHOOSE {
            return false;
        }
        let Some(p) = g.eval_player(&PlayerRef::TriggerPlayer, ctx) else {
            return true;
        };
        let choice = g.ask_option(
            p,
            ctx.source,
            "Choose a step or phase to skip this turn",
            vec![
                "draw step".to_string(),
                "main phase".to_string(),
                "combat phase".to_string(),
            ],
        );
        let turn = g.turn.number;
        let key = LinkKey::rule(SKIPS);
        g.linked_notes.retain(&key, |r| r[1] == Noted::Turn(turn));
        g.linked_notes.push(
            key,
            vec![Noted::Player(p), Noted::Turn(turn), Noted::Number(choice as i64)],
        );
        g.log(|_| format!("{p} chooses to skip the {}", ["draw step", "main phase", "combat phase"][choice]));
        true
    }

    /// Each instance this turn, even one added after the ability resolved.
    fn skips_step(&self, g: &Game, step: Step, active: PlayerId) -> bool {
        let turn = g.turn.number;
        g.linked_notes
            .records(&LinkKey::rule(SKIPS))
            .iter()
            .filter(|r| r[0] == Noted::Player(active) && r[1] == Noted::Turn(turn))
            .any(|r| match r[2].number().unwrap_or(-1) {
                0 => step == Step::Draw,
                1 => step.is_main(),
                _ => step.is_combat(),
            })
    }
}

inventory::submit! { KeywordRegistration(&Rules) }
