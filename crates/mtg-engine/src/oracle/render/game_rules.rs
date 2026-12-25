//! Rule-modifying effects ([`GameRule`]): as static abilities ([`StaticEffect::Rule`]) and
//! as effects a resolving spell or ability creates for a duration
//! ([`PlayerModification::Rule`]); and the replacement effects of the same family
//! (copying a spell an additional time, countering a spell, exchanging a die result,
//! preventing damage caused by spells and abilities that target an object).

use super::effects::join_words;
use super::nouns::Det;
use super::players::Case;
use super::*;

impl Renderer<'_> {
    /// "[colors] permanents and spells" of a [`GameRule::ColorlessDamageSources`] filter.
    fn colored_kinds(&mut self, f: &Filter) -> Option<String> {
        let Filter::And(v) = f else {
            return None;
        };
        let [colors, kinds] = v.as_slice() else {
            return None;
        };
        let color_words: Vec<String> = match colors {
            Filter::Color(c) => vec![c.word().to_string()],
            Filter::Or(cs) => cs
                .iter()
                .map(|c| match c {
                    Filter::Color(c) => Some(c.word().to_string()),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()?,
            _ => return None,
        };
        let colors = match color_words.as_slice() {
            [a] => a.clone(),
            [a, b] => format!("{a} and/or {b}"),
            [init @ .., last] => format!("{}, and/or {last}", init.join(", ")),
            [] => return None,
        };
        let kinds = match kinds {
            Filter::Permanent => "permanents",
            Filter::Spell => "spells",
            Filter::Or(k) if matches!(k.as_slice(), [Filter::Permanent, Filter::Spell]) => {
                "permanents and spells"
            }
            _ => return None,
        };
        Some(format!("{colors} {kinds}"))
    }

    /// A player filter as the subject of a rule.
    fn rule_players(&mut self, pf: &PlayerFilter) -> (String, bool) {
        match pf {
            PlayerFilter::You => ("you".into(), true),
            PlayerFilter::Opponent => ("{alt:each opponent|your opponents}".into(), false),
            PlayerFilter::Any => ("{alt:each player|players}".into(), false),
            other => (self.player_filter_subject(other), false),
        }
    }

    /// A static ability's rule.
    pub(crate) fn game_rule(&mut self, r: &GameRule) -> String {
        match r {
            GameRule::TappedForPowerAs { who, how } => {
                let s = self.noun_det(who, Det::Each);
                let how: Vec<&str> = how.iter().map(|n| n.as_str()).collect();
                let does = tapped_for_power_as(&how);
                does.map(|d| format!("{s} {d}"))
                    .unwrap_or_else(|| self.gap(format!("{r:?}")))
            }
            GameRule::CantBeAttacked(f) => {
                let s = self.affected_subject(f);
                format!("{s} can't be attacked")
            }
            GameRule::PlayersCantBeAttacked { who, except } => {
                let (w, _) = self.rule_players(who);
                let e = except.as_ref().map_or(String::new(), |f| {
                    let n = self.noun(f, Num::Many).replace(" or ", " and/or ");
                    format!(" except by {n}")
                });
                format!("{w} can't be attacked{e}")
            }
            GameRule::AttacksWithoutTapping(f) => {
                let n = self.noun(f, Num::Many);
                format!("attacking doesn't cause {n} to tap")
            }
            GameRule::LethalDamageByPower(f) => {
                let n = self.noun(f, Num::Many);
                format!(
                    "lethal damage dealt to {n} is determined by their power rather than their toughness"
                )
            }
            GameRule::LethalDamageOnlyFromOneSource(f) => {
                let s = self.affected_subject(f);
                format!(
                    "{s} can't be destroyed by lethal damage unless lethal damage dealt by a single source is marked on it"
                )
            }
            GameRule::DamageAsThoughInfect(pf) => {
                let (w, _) = self.rule_players(pf);
                format!("all damage is dealt to {w} as though its source had infect")
            }
            GameRule::ColorlessDamageSources(f) => match self.colored_kinds(f) {
                Some(n) => format!("{n} are colorless sources of damage"),
                None => self.gap(format!("GameRule::ColorlessDamageSources({f:?})")),
            },
            GameRule::CountersCantBeRemoved { kind, from } => {
                let n = self.noun(from, Num::Many);
                format!("{kind} counters can't be removed from {n}")
            }
            GameRule::SurvivesZeroLoyalty(f) => {
                let n = self.noun(f, Num::Many);
                format!("{n} aren't put into their owners' graveyards for having 0 loyalty")
            }
            GameRule::CantBeCounteredBy { what, by } => {
                let w = self.spell_noun_plural(what);
                let b = self.spell_noun_plural(by);
                format!("{w} can't be countered by {b}")
            }
            GameRule::CommanderTaxInLife { life } => {
                let me = self.me();
                format!(
                    "rather than pay {{2}} for each previous time you've cast {me} from the command zone this game, pay {life} life that many times"
                )
            }
            GameRule::RevealsDrawnCards(pf) => {
                let (w, you) = self.rule_players(pf);
                if you {
                    "you reveal each card you draw".into()
                } else {
                    format!("{w} reveals each card they draw")
                }
            }
            GameRule::DrawFromBottom(pf) => {
                let (w, you) = self.rule_players(pf);
                if you {
                    "you draw cards from the bottom of your library rather than the top".into()
                } else {
                    format!("{w} draw cards from the bottom of their libraries rather than the top")
                }
            }
            GameRule::DamageLeavesOneLoyalty(f) => {
                let n = self.noun_det(f, Det::A);
                format!(
                    "if damage dealt to {n} would result in all loyalty counters on it being removed, instead all but one of those counters are removed"
                )
            }
            GameRule::MaxVenturesPerTurn { who, max } => {
                let (w, _) = self.rule_players(who);
                let times = match max {
                    1 => "once".to_string(),
                    2 => "twice".to_string(),
                    n => format!("{n} times"),
                };
                format!("{w} can't venture into the dungeon more than {times} each turn")
            }
            GameRule::AdaptsAsThoughNoCounters(f) => {
                let s = self.affected_subject(f);
                format!("{s} adapts as though it had no +1/+1 counters on it")
            }
            GameRule::ExtraLoyaltyActivation(f) => {
                let n = self.noun(f, Num::One);
                format!(
                    "for each {n}, you may activate one of its loyalty abilities once each turn as though none of its loyalty abilities have been activated this turn"
                )
            }
            GameRule::NegativePowerAssignsAsPositive(f) => {
                if !matches!(f, Filter::Source) {
                    return self.gap(format!("GameRule::NegativePowerAssignsAsPositive({f:?})"));
                }
                let me = self.me();
                format!(
                    "if {me}'s power is negative, {{alt:it|he|she}} assigns combat damage as though {{alt:its|his|her}} power were positive"
                )
            }
            GameRule::CantBeTargetedByOnly { what, only } => {
                let s = self.affected_subject(what);
                let o = self.noun(only, Num::Many);
                format!(
                    "{s} can't be the target of spells that can target only {o} or of abilities that can target only {o}"
                )
            }
            GameRule::AssignsCombatDamageOf(f) => {
                let n = self.noun(f, Num::One);
                format!(
                    "rather than the attacking player, you assign the combat damage of each {n}. You can divide that creature's combat damage as you choose among any of the creatures blocking it"
                )
            }
            GameRule::AssignsCombatDamageAmong {
                what: Filter::Source,
                player: false,
                divided: false,
                unblocked_only: true,
            } => {
                let me = self.me();
                format!(
                    "if {me} is unblocked, you may have it assign its combat damage to a creature defending player controls"
                )
            }
            GameRule::AssignsCombatDamageAmong {
                what: Filter::Source,
                player: true,
                divided: true,
                unblocked_only: false,
            } => {
                let me = self.me();
                format!(
                    "you may assign {me}'s combat damage divided as you choose among defending player and/or any number of creatures they control"
                )
            }
            r @ GameRule::AssignsCombatDamageAmong { .. } => self.gap(format!("{r:?}")),
            GameRule::BlockersByRandomPiles => "instead of declaring blockers, each defending player chooses any number of creatures they control and divides them into a number of piles equal to the number of attacking creatures for whom that player is the defending player. Creatures those players control that can block additional creatures may likewise be put into additional piles. Assign each pile to a different one of those attacking creatures at random. Each creature in a pile that can block the creature that pile is assigned to does so".into(),
            GameRule::MinimumSpellCost { what, mana } => {
                let n = self.spell_noun_one(what);
                let m = super::number_word(*mana as i32);
                format!(
                    "each {n} that would cost less than {m} mana to cast costs {m} mana to cast"
                )
            }
            GameRule::CastOnlyFromOwn { what, zone } => {
                if !matches!(what, Filter::Source) {
                    return self.gap(format!("GameRule::CastOnlyFromOwn({what:?})"));
                }
                let z = match zone {
                    ZoneKind::Graveyard => "graveyard",
                    _ => return self.gap(format!("GameRule::CastOnlyFromOwn({zone:?})")),
                };
                let me = self.me();
                format!("{me} can't be cast from anywhere other than your {z}")
            }
            GameRule::CantCastSharingColorWithLastSpell(who) => {
                let (p, _) = self.rule_players(who);
                format!(
                    "{p} can't cast spells that share a color with the spell most recently cast this turn"
                )
            }
            GameRule::CastWhileSearching(Filter::Source) => {
                let me = self.me();
                format!("while you're searching your library, you may cast {me} from your library")
            }
            GameRule::SearchFoundExiled {
                searchers: PlayerFilter::Opponent,
            } => "while an opponent is searching their library, they exile each card they find. You may play those cards for as long as they remain exiled, and you may spend mana as though it were mana of any color to cast them".to_string(),
            GameRule::CastWhileSearching(_)
            | GameRule::SearchFoundExiled { .. }
            | GameRule::RevealedAndUnplayable { .. }
            | GameRule::OnlyMoreSpellsThisTurn { .. }
            | GameRule::SpendAnyTypeForOneSpell
            | GameRule::TapForManaOthers { .. } => self.gap(format!("{r:?} as a static ability")),
        }
    }

    /// A rule a resolving spell or ability creates for the players `who` for `duration`.
    pub(crate) fn game_rule_effect(
        &mut self,
        who: &PlayerRef,
        rule: &GameRule,
        condition: Option<&Condition>,
        once: bool,
        duration: &Duration,
    ) -> String {
        // A rule for another player ("Until your next turn, target player can't be
        // attacked."): the rule as worded for "you", reworded for that player; the
        // duration stays the effect's controller's ("your next turn").
        if !matches!(who, PlayerRef::You) {
            let r = self.game_rule(rule);
            let Some(vp) = r.strip_prefix("you ") else {
                return self.gap(format!("PlayerModification::Rule for {who:?}"));
            };
            if condition.is_some() || once {
                return self.gap(format!("PlayerModification::Rule for {who:?}"));
            }
            let vp = format!(" {vp} ")
                .replace(" your ", " their ")
                .replace(" you ", " they ");
            let s = self.with_subject(who, vp.trim(), false);
            let d = self.duration(duration);
            return join_words(&[s, d]);
        }
        let cond = condition.map(|c| match c {
            // "if ~ is untapped" (only a permanent is: CR 110.5).
            Condition::SelMatches(Sel::This, Filter::And(v))
                if matches!(v.as_slice(), [Filter::Permanent, Filter::Untapped]) =>
            {
                let me = self.me();
                format!("{me} is untapped")
            }
            c => self.condition(c),
        });
        let cond = cond.map_or(String::new(), |c| format!(" if {c}"));
        match (rule, once, duration) {
            (GameRule::BlockersByRandomPiles, false, Duration::EndOfTurn) => {
                let r = self.game_rule(rule);
                format!("this turn, {r}{cond}")
            }
            (GameRule::TapForManaOthers { what, spend }, false, Duration::EndOfTurn)
                if cond.is_empty() =>
            {
                let n = self.noun(what, Num::Many);
                let s = match spend {
                    Some(r) => format!(". {}", self.mana_restriction(r)),
                    None => String::new(),
                };
                format!("until end of turn, you may tap {n} for mana{s}")
            }
            (GameRule::SpendAnyTypeForOneSpell, false, Duration::EndOfTurn) if cond.is_empty() => {
                "for one spell this turn, you may spend mana as though it were mana of any type to pay that spell's mana cost".to_string()
            }
            (GameRule::OnlyMoreSpellsThisTurn { n, .. }, false, Duration::EndOfTurn)
                if cond.is_empty() =>
            {
                let w = super::number_word(*n as i32);
                let s = if *n == 1 { "spell" } else { "spells" };
                format!("you can cast only {w} more {s} this turn")
            }
            (GameRule::AttacksWithoutTapping(f), false, Duration::EndOfCombat) => {
                let n = self.noun(f, Num::Many);
                format!("attacking doesn't cause {n} to tap this combat{cond}")
            }
            (GameRule::CantBeCounteredBy { what, by }, false, Duration::EndOfTurn) => {
                let w = self.spell_noun_plural(what);
                let b = self.spell_noun_plural(by);
                format!("{w} can't be countered by {b} this turn{cond}")
            }
            (GameRule::AdaptsAsThoughNoCounters(Filter::In(s)), true, Duration::EndOfTurn) => {
                let n = self.sel(s, Case::Subj);
                format!(
                    "the next time {n} adapts this turn, it adapts as though it had no +1/+1 counters on it{cond}"
                )
            }
            (GameRule::ExtraLoyaltyActivation(f), false, Duration::EndOfTurn) => {
                let n = self.noun(f, Num::One);
                format!(
                    "for each {n}, you may activate one of its loyalty abilities once this turn as though none of its loyalty abilities have been activated this turn{cond}"
                )
            }
            _ => {
                let r = self.game_rule(rule);
                let d = self.duration(duration);
                let next = if once { "the next time: " } else { "" };
                join_words(&[format!("{next}{r}{cond}"), d])
            }
        }
    }

    /// "If you would copy a spell one or more times, instead copy it that many times plus
    /// an additional time. You may choose new targets for the additional copy."
    pub(crate) fn copy_spell_replacement(
        &mut self,
        who: &PlayerFilter,
        action: &ReplacementAction,
    ) -> String {
        let (w, _) = self.rule_players(who);
        match action {
            ReplacementAction::Add(Value::Const(1)) => format!(
                "if {w} would copy a spell one or more times, instead copy it that many times plus an additional time. You may choose new targets for the additional copy"
            ),
            other => self.gap(format!("CopySpell with {other:?}")),
        }
    }

    /// "If a spell or ability you control would counter a spell, instead exile that spell
    /// and you may play that card without paying its mana cost."
    pub(crate) fn countered_replacement(
        &mut self,
        what: &Filter,
        by: &PlayerFilter,
        action: &ReplacementAction,
    ) -> String {
        let (w, _) = self.rule_players(by);
        let controls = if w == "you" {
            "you control"
        } else {
            "an opponent controls"
        };
        let spell = self.spell_noun(what, Det::A);
        let then = match action {
            ReplacementAction::Instead(e) => match e.as_ref() {
                Effect::Seq(v) => match v.as_slice() {
                    [Effect::Exile {
                        what: Sel::TriggerObject,
                        face_down: false,
                        ..
                    }, Effect::PlayCard {
                        who: PlayerRef::You,
                        what: Sel::Var(vars::IT),
                        free: true,
                        optional: true,
                    }] => Some("play"),
                    [Effect::Exile {
                        what: Sel::TriggerObject,
                        face_down: false,
                        ..
                    }, Effect::CastCard {
                        who: PlayerRef::You,
                        what: Sel::Var(vars::IT),
                        free: true,
                        optional: true,
                    }] => Some("cast"),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        };
        match then {
            Some(verb) => format!(
                "if a spell or ability {controls} would counter {spell}, instead exile that spell and you may {verb} that card without paying its mana cost"
            ),
            None => {
                let then = self.replacement_then(action, "it");
                format!("if a spell or ability {controls} would counter {spell}, {then}")
            }
        }
    }

    /// "If a spell or ability that targets that creature would cause a source to deal
    /// damage to that creature this turn, prevent that damage."
    pub(crate) fn targeting_damage_prevention(
        &mut self,
        f: &Filter,
        duration: &Duration,
    ) -> String {
        let (n, again) = match f {
            Filter::In(s) => (self.sel(s, Case::Obj), self.sel(s, Case::Obj)),
            other => (self.noun_det(other, Det::A), "it".to_string()),
        };
        let d = match duration {
            Duration::EndOfTurn => " this turn".to_string(),
            Duration::Permanent => String::new(),
            other => format!(" {}", self.duration(other)),
        };
        format!(
            "if a spell or ability that targets {n} would cause a source to deal damage to {again}{d}, prevent that damage"
        )
    }

    /// "If you would roll one or more six-sided dice, instead roll them and you may
    /// exchange one result with ~'s base power or base toughness."
    pub(crate) fn exchange_die_static(&mut self, who: PlayerRel, sides: u32) -> String {
        let w = self.rel_subject(who);
        let kind = match sides {
            4 => "four-sided".to_string(),
            6 => "six-sided".into(),
            8 => "eight-sided".into(),
            10 => "ten-sided".into(),
            12 => "twelve-sided".into(),
            20 => "twenty-sided".into(),
            n => format!("{n}-sided"),
        };
        let me = self.me();
        format!(
            "if {w} would roll one or more {kind} dice, instead roll them and you may exchange one result with {me}'s base power or base toughness"
        )
    }
}

impl Renderer<'_> {
    /// "Roll a six-sided die twice. Its base power becomes the first result and its base
    /// toughness becomes the second result." (as Vedalken Squirrel-Whacker enters): two
    /// rolls whose results are kept and the power and toughness it enters with.
    pub(crate) fn rolled_base_pt(&mut self, v: &[Effect]) -> Option<String> {
        use crate::oracle::patterns::dice_coins_5::{FIRST_RESULT, SECOND_RESULT};
        let [Effect::RollDice(a), Effect::StoreValue {
            var: va,
            value: Value::Custom(ra),
        }, Effect::RollDice(b), Effect::StoreValue {
            var: vb,
            value: Value::Custom(rb),
        }, Effect::EnterAs(mods)] = v
        else {
            return None;
        };
        let plain = |d: &crate::dice::DieRoll| {
            matches!(d.who, PlayerRef::You)
                && matches!(d.count, Value::Const(1))
                && d.bonus.is_none()
                && d.table.is_empty()
        };
        let result = |r: &str| r == crate::dice::THE_RESULT;
        if !(plain(a) && plain(b) && a.sides == b.sides && result(ra) && result(rb))
            || (*va, *vb) != (FIRST_RESULT, SECOND_RESULT)
        {
            return None;
        }
        let [Modification::SetPT(Some(Value::Var(p)), Some(Value::Var(t)))] = mods.as_slice()
        else {
            return None;
        };
        if (*p, *t) != (FIRST_RESULT, SECOND_RESULT) {
            return None;
        }
        let kind = match a.sides {
            6 => "six-sided".to_string(),
            20 => "twenty-sided".into(),
            n => format!("{n}-sided"),
        };
        Some(format!(
            "roll a {kind} die twice. Its base power becomes the first result and its base toughness becomes the second result"
        ))
    }
}

/// "As long as [condition], ~ can't be attacked." + "As long as [condition], ~ has
/// "[ability]"." = "As long as [condition], ~ can't be attacked and has "[ability]"."
/// (one ability on the card, The Aetherspark).
pub(super) fn join_cant_be_attacked(a: &str, b: &str) -> Option<String> {
    // "You may cast ~ from your graveyard." + "~ can't be cast from anywhere other than
    // your graveyard." = "You may cast ~ from your graveyard, but not from anywhere else."
    // (one ability on the card, Haakon, Stromgald Scourge).
    if let Some(z) = b
        .strip_prefix("~ can't be cast from anywhere other than your ")
        .map(|z| z.trim_end_matches('.'))
    {
        let permission = format!("You may cast ~ from your {z}");
        if a.trim_end_matches('.') == permission {
            return Some(format!("{permission}, but not from anywhere else."));
        }
    }
    let head = a.strip_suffix(" can't be attacked")?;
    let rest = b.strip_prefix(head)?.strip_prefix(" has \"")?;
    Some(format!("{head} can't be attacked and has \"{rest}."))
}

/// What the statics of `kw/crew.rs` named `names` say of a creature: "crews Vehicles and
/// stations permanents as though its power were two greater", "stations permanents using its
/// toughness rather than its power".
pub(super) fn tapped_for_power_as(names: &[&str]) -> Option<String> {
    let mut verbs = Vec::new();
    let mut how = None;
    for n in names {
        let (kw, h) = n.strip_prefix("tap_total_power:")?.split_once(':')?;
        let (h, verb) = match (kw, h.strip_suffix(":Spacecraft")) {
            ("Station", Some(h)) => (h, "stations Spacecraft"),
            ("Station", None) => (h, "stations permanents"),
            ("Crew", None) => (h, "crews Vehicles"),
            ("Saddle", None) => (h, "saddles Mounts"),
            _ => return None,
        };
        if *how.get_or_insert(h) != h {
            return None;
        }
        verbs.push(verb);
    }
    let how = how?;
    let how = if how == "toughness" {
        "using its toughness rather than its power".to_string()
    } else if let Some(n) = how.strip_prefix('+') {
        let n = number_word(n.parse().ok()?);
        format!("as though its power were {n} greater")
    } else {
        let n = match how {
            "x2" => "doubled",
            "x3" => "tripled",
            _ => return None,
        };
        format!("as though {{alt:its|his|her}} power were {n}")
    };
    Some(format!("{} {how}", verbs.join(" and ")))
}
