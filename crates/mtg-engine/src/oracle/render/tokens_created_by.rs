//! "If you would create one or more tokens, ..." (Xorn, Tippy-Toe, Jinnie Fay, Flitwing),
//! "If you would create a Food token, ..." (Bilbo, Academy Manufactor, Fisher's Talent), "If
//! an opponent would create one or more tokens, ..." (Halving Season): replacement effects
//! that ask who would create the tokens (`ReplacementEvent::TokensCreatedBy`), which isn't
//! what "would be created under your control" asks (`ReplacementEvent::CreateTokens`).

use super::*;

impl Renderer<'_> {
    pub(crate) fn tokens_created_by(
        &mut self,
        who: &PlayerFilter,
        tokens: &Filter,
        action: &ReplacementAction,
        optional: bool,
    ) -> String {
        use ReplacementAction as A;
        let w = match who {
            PlayerFilter::You => "you".to_string(),
            PlayerFilter::Opponent => "an opponent".to_string(),
            PlayerFilter::Any => "a player".to_string(),
            other => self.player_filter_subject(other),
        };
        // "instead create ...", "you may instead create ...", "they create ... instead".
        let does = match (who, optional) {
            (PlayerFilter::You, false) => "",
            (PlayerFilter::You, true) => "you may ",
            (_, false) => "they ",
            (_, true) => "they may ",
        };
        // "a Food token", "a Clue, Food, or Treasure token": the kinds named one by one.
        let kinds: Option<Vec<String>> = match tokens {
            Filter::Subtype(s) => Some(vec![s.to_string()]),
            Filter::Or(v) => v
                .iter()
                .map(|f| match f {
                    Filter::Subtype(s) => Some(s.to_string()),
                    _ => None,
                })
                .collect(),
            _ => None,
        };
        if let Some(kinds) = kinds {
            let kind = with_article(&format!("{} token", join_list(&kinds, "or")));
            let then = match action {
                // "instead create a Food token and a Treasure token".
                A::PlusTokens {
                    spec,
                    count: Value::EventAmount,
                } => {
                    let (d, tail) = self.token_desc(spec);
                    let plus = with_article(&format!("{d} token"));
                    format!("instead {does}create {kind} and {plus}{tail}")
                }
                A::TokensInstead { spec } => {
                    let (d, tail) = self.token_desc(spec);
                    let other = with_article(&format!("{d} token"));
                    format!("{does}create {other}{tail} instead")
                }
                A::TokensInsteadOf { specs, each: true } => {
                    let made: Vec<String> = specs.iter().map(|s| self.token_desc(s).0).collect();
                    if made != kinds {
                        return self.gap("one of each of other tokens than those named");
                    }
                    format!("instead {does}create one of each")
                }
                other => self.replacement_then(other, ""),
            };
            return format!("if {w} would create {kind}, {then}");
        }
        let n = match tokens {
            Filter::Any => "tokens".to_string(),
            f => self.noun(f, Num::Many),
        };
        let then = match action {
            // "instead create those tokens plus an additional Map token".
            A::PlusTokens {
                spec,
                count: Value::Const(1),
            } => {
                let (d, tail) = self.token_desc(spec);
                format!("instead {does}create those tokens plus an additional {d} token{tail}")
            }
            A::TokensInstead { spec } => {
                let (d, tail) = self.token_desc(spec);
                format!("{does}create that many {d} tokens{tail} instead")
            }
            A::TokensInsteadOf { specs, each: false } => {
                let list: Vec<String> = specs
                    .iter()
                    .map(|s| {
                        let (d, tail) = self.token_desc(s);
                        format!("that many {d} tokens{tail}")
                    })
                    .collect();
                format!("{does}instead create {}", list.join(" or "))
            }
            // Half rounded down remains when half rounded up is taken away (see
            // `r122_counters_put_by.rs`).
            A::Subtract(Value::Div(a, 2, up)) if matches!(a.as_ref(), Value::EventAmount) => {
                let r = if *up { "down" } else { "up" };
                format!(
                    "{does}create half that many of each of those kinds of tokens instead, rounded {r}"
                )
            }
            other => self.replacement_then(other, ""),
        };
        format!("if {w} would create one or more {n}, {then}")
    }
}
