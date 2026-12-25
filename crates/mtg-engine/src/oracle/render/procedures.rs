//! Wordings of the one-shot procedures of `oracle/patterns/procedures.rs`
//! ([`Effect::Procedure`], `crate::procedures`).

use super::players::Case;
use super::*;
use crate::procedures::Procedure;

/// "artifact, creature, and land".
fn type_list(kinds: &[crate::types::CardType]) -> String {
    let words: Vec<String> = kinds
        .iter()
        .map(|k| format!("{k:?}").to_lowercase())
        .collect();
    join_list(&words, "and")
}

/// An instruction a chosen player performs, said of them: "they put ... they control".
fn said_of_them(s: &str) -> String {
    s.replace(" you control", " they control")
        .replace(" your ", " their ")
}

/// The filter without "you control".
fn without_you_control(f: &Filter) -> Filter {
    match f {
        Filter::And(v) => {
            let rest: Vec<Filter> = v
                .iter()
                .filter(|f| !matches!(f, Filter::ControlledBy(PlayerRel::You)))
                .cloned()
                .collect();
            match rest.as_slice() {
                [one] => one.clone(),
                _ => Filter::And(rest),
            }
        }
        f => f.clone(),
    }
}

impl Renderer<'_> {
    /// [`Effect::Procedure`]'s wording.
    pub(crate) fn procedure_effect(&mut self, e: &Effect) -> Option<String> {
        if let Some(s) = self.skips_each_instance(e) {
            return Some(s);
        }
        let Effect::Procedure(p) = e else {
            return None;
        };
        Some(match p.as_ref() {
            Procedure::PhaseInAndOut { kind } => {
                let n = match kind {
                    Some(k) => format!("{}s", format!("{k:?}").to_lowercase()),
                    None => "permanents".into(),
                };
                format!("simultaneously, all phased-out {n} phase in and all {n} with phasing phase out")
            }
            Procedure::ToggleTapped { who, kinds } => {
                let p = self.player(who, Case::Subj);
                let l = type_list(kinds);
                format!("{p} simultaneously untaps each tapped {l} they control and taps each untapped {l} they control")
            }
            Procedure::OneAtATime { what, each, .. } => {
                let many = self.noun(what, Num::Many);
                let one = self.noun(what, Num::One);
                let base = without_you_control(what);
                let bases = self.noun(&base, Num::Many);
                let base1 = self.noun(&base, Num::One);
                let Effect::Modify {
                    mods,
                    duration: Duration::EndOfTurn,
                    ..
                } = each.as_ref()
                else {
                    return None;
                };
                let [Modification::ModifyPT(Value::Mul(p, _), Value::Mul(t, _))] = mods.as_slice()
                else {
                    return None;
                };
                let (Value::Const(p), Value::Const(t)) = (p.as_ref(), t.as_ref()) else {
                    return None;
                };
                format!("choose {many} one at a time until each {one} has been chosen. Each of those {bases} gets +{p}/+{t} until end of turn for each {base1} chosen before it")
            }
            Procedure::TapToSave { tap, per, save } => {
                let tap = self.noun(tap, Num::Many);
                let num = if *per == 1 { Num::One } else { Num::Many };
                let chosen = self.noun(save, num);
                let save = self.noun(save, Num::Many);
                let n = number_word(*per as i32);
                format!("each player may tap any number of untapped {tap} they control. For each creature tapped this way, that player chooses up to {n} {chosen}. Then destroy all {save} that weren't chosen this way by any player")
            }
            Procedure::KeepOneOfEachColor { discard } => {
                let d = self.noun(discard, Num::Many);
                format!("each player reveals their hand, chooses one card of each color from it, then discards all other {d}")
            }
            Procedure::LookAtHandTopAndFaceDown { who } => {
                let p = self.player(who, Case::Poss);
                format!("look at {p} hand, the top card of that player's library, and any face-down creatures they control")
            }
            Procedure::DamageTheyMayRedirect { amount } => {
                let me = self.me();
                let n = self.value(amount);
                let t = self.target_mention(0, Case::Obj);
                format!("{me} deals {n} damage to {t}. That player or that planeswalker's controller may choose a creature they control and have ~ deal that damage to it instead")
            }
            Procedure::DoublingCoinFlips { opponent, stake } => {
                let o = self.player(opponent, Case::Subj);
                format!("flip a coin. If you win the flip, you gain {stake} life and {o} loses {stake} life, and you decide whether to flip again. If you lose the flip, you lose {stake} life and that opponent gains {stake} life, and that player decides whether to flip again. Double the life stakes with each flip")
            }
            Procedure::DifferentPlayers(steps) => {
                let parts: Vec<String> = steps.iter().map(|(_, e)| self.effect(e)).collect();
                let mut s = String::new();
                for (i, part) in parts.iter().enumerate() {
                    match i {
                        0 => s.push_str(&format!("choose a player. They {}", said_of_them(part))),
                        1 => s.push_str(&format!(". Choose a second player to {part}")),
                        2 => s.push_str(&format!(". Then choose a third player to {part}")),
                        _ => return None,
                    }
                }
                s
            }
            Procedure::AlternatingPicks { n } => {
                let n = number_word(*n as i32);
                format!("reveal the top {n} cards of your library. Put one of them into your hand. Then choose an opponent. They put one on the bottom of your library. Then you put one into your hand. Then they put one on the bottom of your library. Put the other into your hand")
            }
            Procedure::ColorPairPicks { n } => {
                let n = number_word(*n as i32);
                format!("reveal the top {n} cards of your library. For each color pair, choose a card that's exactly those colors from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order")
            }
            Procedure::ReturnAurasOnto { onto } => {
                let o = self.noun(onto, Num::Many);
                format!("return each Aura card from your graveyard to the battlefield. Only {o} can be enchanted this way")
            }
            Procedure::PayLifeOrPutBack { n, life } => {
                let n = number_word(*n as i32);
                format!("choose {n} cards in your hand drawn this turn. For each of those cards, pay {life} life or put the card on top of your library")
            }
            Procedure::CreateThenFightDifferent { create, .. } => {
                let c = self.effect(create);
                format!("{c}. Each of those tokens fights a different one of those creatures")
            }
            Procedure::ExileTopThenDamageEach => {
                // The targets, said as printed ("any number of target creatures,
                // planeswalkers, and/or players").
                let t = self.targets.first()?.text.clone();
                if let Some(i) = self.introduced.first_mut() {
                    *i = true;
                }
                let me = self.me();
                format!("choose {t}. For each of them, exile the top card of your library, then {me} deals damage equal to that card's mana value to that permanent or player")
            }
            Procedure::SearchThenTheyName { .. } => {
                "search that player's library for a card, then that player chooses a card name. If you searched for a creature card that doesn't have that name, you may put it onto the battlefield under your control. Then that player shuffles".into()
            }
            Procedure::ReverseTurnOrder => "reverse the game's turn order".into(),
            Procedure::HighestLifeTotalWins { tie_is_draw } => {
                let mut s = "the player with the highest life total wins the game".to_string();
                if *tie_is_draw {
                    s.push_str(". If two or more players are tied for highest life total, the game is a draw");
                }
                s
            }
            Procedure::EnterAsCopyOfOneExiled { what, counter } => {
                let n = self.noun(what, Num::Many);
                format!("you may exile two {n} from graveyards. If you do, it enters as a copy of one of those cards with a number of additional {counter} counters on it equal to the power of the other card")
            }
            // Worded with the copy effect it belongs to.
            Procedure::CopyEffectLasts(_) => return None,
            // "Those permanents", "that player milled this way": what an earlier
            // instruction was about.
            Procedure::OpponentForEach { what, .. } if !matches!(what, Sel::Var(vars::IT)) => {
                return None
            }
            Procedure::CastOneOfEachPlayers { from } if !matches!(from, Sel::Var(vars::IT)) => {
                return None
            }
            Procedure::OpponentForEach { gain_control, .. } => {
                let mut s = "for each of those permanents, choose a different opponent".to_string();
                if *gain_control {
                    s.push_str(
                        ". Each opponent gains control of the permanent for which they were chosen",
                    );
                }
                s
            }
            Procedure::CastOneOfEachPlayers { .. } => "for each player, you may cast a card that player milled this way without paying its mana cost".into(),
            Procedure::PlanarTopTwo => "look at the top two cards of your planar deck, put one on the bottom of your planar deck and the other on top".into(),
            Procedure::Redeal { first, then } => {
                let a = type_list(first);
                let b = type_list(then);
                format!("each player shuffles all permanents they own into their library, then reveals that many cards from the top of their library. Each player puts all {a} cards revealed this way onto the battlefield, then does the same for {b} cards, then puts all cards revealed this way that weren't put onto the battlefield on the bottom of their library")
            }
        })
    }

    /// "that player chooses draw step, main phase, or combat phase. The player skips each
    /// instance of the chosen step or phase this turn." (`skips_each_instance` options).
    fn skips_each_instance(&mut self, e: &Effect) -> Option<String> {
        let Effect::ChooseOne { who, options } = e else {
            return None;
        };
        let mut words = Vec::new();
        for (w, o) in options {
            let Effect::AsPlayer { who: w2, effect } = o else {
                return None;
            };
            let Effect::AddReplacement {
                def,
                duration: Duration::EndOfTurn,
                uses: None,
            } = effect.as_ref()
            else {
                return None;
            };
            if format!("{w2:?}") != format!("{who:?}")
                || !matches!(
                    def.event,
                    ReplacementEvent::SkipStep {
                        whose: PlayerRel::You,
                        ..
                    }
                )
            {
                return None;
            }
            words.push(w.clone());
        }
        let p = self.player(who, Case::Subj);
        let l = join_list(&words, "or");
        Some(format!(
            "{p} chooses {l}. The player skips each instance of the chosen step or phase this turn"
        ))
    }

    /// Static abilities of the procedures' grammar: "All instances of color words in the
    /// text of spells and permanents are changed to the chosen color word."
    pub(crate) fn procedure_static(&mut self, e: &StaticEffect) -> Option<String> {
        let StaticEffect::Continuous { affected, mods } = e else {
            return None;
        };
        let [Modification::ColorWordsToChosen] = mods.as_slice() else {
            return None;
        };
        let what = match affected {
            Filter::Or(v) if matches!(v.as_slice(), [Filter::Permanent, Filter::SpellOnStack]) => {
                "spells and permanents"
            }
            Filter::Permanent => "permanents",
            _ => return None,
        };
        Some(format!(
            "all instances of color words in the text of {what} are changed to the chosen color word"
        ))
    }

    /// "As ~ enters or is turned face up, you may choose another creature on the
    /// battlefield. If you do, until ~ is turned face down, it becomes a copy of that
    /// creature, except ...": the three abilities
    /// `oracle/patterns/procedures.rs` (`a_copy_until_turned_face_down`) makes of it, as
    /// one line. Returns how many abilities it took and the line.
    pub(crate) fn copy_until_face_down_group(
        &mut self,
        abilities: &[Ability],
    ) -> Option<(usize, String)> {
        let [a, b, c, ..] = abilities else {
            return None;
        };
        let replacement = |x: &Ability| match &x.kind {
            AbilityKind::Static(StaticAbility {
                effect: StaticEffect::Replacement(d),
                condition: None,
                ..
            }) => Some(d.clone()),
            _ => None,
        };
        let (ra, rb, rc) = (replacement(a)?, replacement(b)?, replacement(c)?);
        let ReplacementAction::EnterAsCopy {
            optional: true,
            tapped: false,
            ..
        } = ra.action
        else {
            return None;
        };
        let ReplacementAction::AsEnters(eb) = &rb.action else {
            return None;
        };
        let Effect::Seq(v) = eb.as_ref() else {
            return None;
        };
        let [Effect::EnterCopyExceptions(mods), Effect::EnterCopyExtra { effect, .. }] =
            v.as_slice()
        else {
            return None;
        };
        if !matches!(effect.as_ref(), Effect::Procedure(p) if matches!(p.as_ref(), Procedure::CopyEffectLasts(_)))
        {
            return None;
        }
        let (ReplacementEvent::TurnedFaceUp, ReplacementAction::AsEnters(ec)) =
            (&rc.event, &rc.action)
        else {
            return None;
        };
        let Effect::BecomeCopyExcept {
            of: Sel::Choose { filter, .. },
            ..
        } = ec.as_ref()
        else {
            return None;
        };
        let noun = match filter {
            Filter::And(v)
                if v.iter()
                    .any(|f| matches!(f, Filter::Type(crate::types::CardType::Creature))) =>
            {
                "creature"
            }
            _ => return None,
        };
        let ex = self.exceptions(mods);
        // A quoted ability's own period ends the sentence.
        let stop = if ex.ends_with(".\"") { "" } else { "." };
        Some((
            3,
            format!("As ~ enters or is turned face up, you may choose another {noun} on the battlefield. If you do, until ~ is turned face down, it becomes a copy of that {noun}, except {ex}{stop}"),
        ))
    }
}
