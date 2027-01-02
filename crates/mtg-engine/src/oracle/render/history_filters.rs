//! Objects and players described by what happened to them ([`Filter::History`],
//! [`PlayerFilter::History`]): "creature that fought this turn", "card in a graveyard that
//! was put there from a library this turn", "player who lost life this turn". The history
//! condition is worded about "~" (the object) or "you" (the player) and made a relative
//! clause.

use super::*;

/// The condition with `from` (a JSON string such as `"Iterated"`) replaced by `to`
/// wherever it appears as a plain string, and the tested object as the source.
fn reworded(c: &Condition, tested_as_source: bool, iterated_as_you: bool) -> Option<Condition> {
    let mut json = serde_json::to_value(c).ok()?;
    let tested = serde_json::to_value(Filter::In(Box::new(Sel::Var(vars::TESTED)))).ok()?;
    fn walk(v: &mut serde_json::Value, tested: &serde_json::Value, t: bool, i: bool) {
        use serde_json::Value as J;
        if t && *v == *tested {
            *v = J::String("Source".into());
            return;
        }
        match v {
            J::String(s) if i && s == "Iterated" => *s = "You".into(),
            J::Array(a) => a.iter_mut().for_each(|x| walk(x, tested, t, i)),
            J::Object(m) => m.values_mut().for_each(|x| walk(x, tested, t, i)),
            _ => {}
        }
    }
    walk(&mut json, &tested, tested_as_source, iterated_as_you);
    serde_json::from_value(json).ok()
}

impl Renderer<'_> {
    /// "that fought this turn" for [`Filter::History`].
    pub(crate) fn history_filter_clause(&mut self, c: &Condition) -> String {
        if let Some(s) = self.history7_filter(c) {
            return s;
        }
        let Some(c2) = reworded(c, true, false) else {
            return self.gap("history filter");
        };
        let s = self.condition(&c2);
        // "a creature dealt damage this turn by a source you controlled".
        if let Some(r) = s.strip_prefix("~ was dealt ") {
            return format!("{{opt:that was}} dealt {r}");
        }
        // "a card ... that was discarded this turn": a player discarded it (CR 701.9a).
        if let Some(r) = s.strip_prefix("a player discarded ~ ") {
            return format!("that was discarded {r}");
        }
        match s.strip_prefix("~ ") {
            Some(r) => format!("that {r}"),
            None => format!("such that {s}"),
        }
    }

    /// "who lost life this turn" for [`PlayerFilter::History`].
    pub(crate) fn history_player_clause(&mut self, c: &Condition) -> String {
        // "a player you noted for cards named ~" (CR 905.2b).
        if matches!(c, Condition::Custom(n) if n == crate::kw::draft_4::NOTED_PLAYER) {
            return "you noted for cards named ~".into();
        }
        // (A condition that isn't about the player described would read as if it were.)
        let theirs = matches!(c, Condition::Custom(_))
            || serde_json::to_string(c).is_ok_and(|j| j.contains("\"Iterated\""));
        let Some(c2) = reworded(c, false, true).filter(|_| theirs) else {
            return self.gap("history player filter");
        };
        // "each player ~ attacked this turn".
        if let Condition::Compare(
            Value::EventsThisTurn(t, Tally::Events),
            Cmp::Ge,
            Value::Const(1),
        ) = c
        {
            if let TriggerCond::AttacksRecipient {
                attacker: Filter::Source,
                recipient: DamageRecipient::Player(PlayerRel::Iterated),
            } = t.as_ref()
            {
                let m = self.me();
                return format!("{m} attacked this turn");
            }
        }
        let s = self.condition(&c2);
        if let Some(r) = s.strip_prefix("you've ") {
            // "who cast one or more sorcery spells this turn" (Backdraft).
            if let Some(n) = r
                .strip_prefix("cast a ")
                .or_else(|| r.strip_prefix("cast an "))
                .and_then(|n| n.strip_suffix(" this turn"))
                .filter(|n| n.ends_with(" spell") && !n.contains('{'))
            {
                return format!(
                    "{{alt:who has {r}|who cast one or more {} this turn}}",
                    plural(n)
                );
            }
            return format!("who has {r}");
        }
        if let Some(r) = s.strip_prefix("you were ") {
            return format!("who was {r}");
        }
        match s.strip_prefix("you ") {
            Some(r) => format!("who {r}"),
            None => format!("such that {s}"),
        }
    }

    /// [`Value::AsTurnBegan`]: "that player's life total as the turn began".
    pub(crate) fn as_turn_began(&mut self, stat: TurnStartStat, who: &PlayerRef) -> String {
        use super::players::Case;
        match stat {
            TurnStartStat::Life => {
                let p = self.player(who, Case::Poss);
                format!("{p} life total as the turn began")
            }
            TurnStartStat::HandSize => {
                let p = self.player(who, Case::Poss);
                format!("the number of cards in {p} hand at the beginning of this turn")
            }
            TurnStartStat::UntappedLands => {
                let p = self.player(who, Case::Subj);
                format!("the number of untapped lands {p} controlled at the beginning of this turn")
            }
            TurnStartStat::Monarch => self.gap("monarch as the turn began"),
        }
    }
}
