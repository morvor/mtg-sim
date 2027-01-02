//! Restrictions and special actions of the casting / playing family printed as one ability:
//! "[restrictions]. [Who] may [cost] for that player to ignore this effect until end of
//! turn." (CR 116.2d; `patterns/r116_special_actions.rs`), with the player phrases the
//! cast patterns use ("a player who controls more permanents than each other player").

use super::*;

impl Renderer<'_> {
    /// "a player who controls more permanents than each other player" for the filter
    /// `patterns::cast_prohibitions::controls_more_than_each_other` builds.
    fn most_controlling_player(&mut self, pf: &PlayerFilter) -> Option<String> {
        let f = Filter::Permanent;
        let built = crate::oracle::patterns::cast_prohibitions::controls_more_than_each_other(f);
        (format!("{pf:?}") == format!("{built:?}"))
            .then(|| "a player who controls more permanents than each other player".to_string())
    }

    /// The subject of a restriction on players.
    fn restricted_players(&mut self, pf: &PlayerFilter) -> String {
        match self.most_controlling_player(pf) {
            Some(s) => s,
            None => self.player_filter_subject(pf),
        }
    }

    /// "artifact, creature, or enchantment spells" (a list of card types), or the spell
    /// noun.
    fn cast_kinds(&mut self, f: &Filter) -> String {
        if let Filter::Or(v) = f {
            let words: Option<Vec<String>> = v
                .iter()
                .map(|x| match x {
                    Filter::Type(t) => Some(t.word().to_string()),
                    _ => None,
                })
                .collect();
            if let Some(w) = words.filter(|w| w.len() > 1) {
                return format!("{} spells", join_list(&w, "or"));
            }
        }
        self.spell_noun_plural(f)
    }

    /// The restrictions of an "ignore this effect" ability, as one sentence.
    fn ignorable_restrictions(&mut self, rs: &[&Restriction]) -> Option<String> {
        match rs {
            [Restriction::CantPlayLands(a), Restriction::CantCast { who: b, what }]
                if format!("{a:?}") == format!("{b:?}") =>
            {
                let s = self.restricted_players(a);
                let k = self.cast_kinds(what);
                Some(format!("{s} can't play lands or cast {k}"))
            }
            [Restriction::CantCast { who, what }] => {
                let s = self.restricted_players(who);
                let k = self.cast_kinds(what);
                Some(format!("{s} can't cast {k}"))
            }
            [Restriction::CantSearch(who)] => {
                let s = self.restricted_players(who);
                Some(format!("{s} can't search libraries"))
            }
            _ => None,
        }
    }

    /// "[restrictions]. [Who] may [cost] for that player to ignore this effect until end
    /// of turn." (one ability on the card: the restrictions and the special action that
    /// ignores them, compiled from the same text).
    pub(crate) fn ignore_this_effect_group(
        &mut self,
        abilities: &[Ability],
    ) -> Option<(usize, String)> {
        let first = abilities.first()?;
        let mut rs: Vec<&Restriction> = Vec::new();
        let mut n = 0;
        for a in abilities {
            // The restrictions are compiled from the first sentence of the text, the
            // special action from all of it.
            if a.text != first.text && !a.text.starts_with(first.text.trim_end_matches('.')) {
                return None;
            }
            match &a.kind {
                AbilityKind::Static(StaticAbility {
                    effect: StaticEffect::Restriction(r),
                    condition: None,
                    ..
                }) => {
                    rs.push(r);
                    n += 1;
                }
                AbilityKind::Static(StaticAbility {
                    effect: StaticEffect::SpecialAction(def),
                    condition: None,
                    ..
                }) if matches!(def.action, SpecialActionEffect::IgnoreSourceEffects) => {
                    let head = self.ignorable_restrictions(&rs)?;
                    let restricted = rs.iter().find_map(|r| match r {
                        Restriction::CantPlayLands(p)
                        | Restriction::CantCast { who: p, .. }
                        | Restriction::CantSearch(p) => Some(format!("{p:?}")),
                        _ => None,
                    });
                    let who = if matches!(def.who, PlayerFilter::Any) {
                        "Any player".to_string()
                    } else if restricted.as_deref() == Some(&format!("{:?}", def.who)) {
                        "That player".to_string()
                    } else {
                        return None;
                    };
                    let c = self.cost_as_payment(&def.cost);
                    let c = c.replacen(
                        "sacrifice a permanent",
                        "sacrifice a permanent {opt:of their choice}",
                        1,
                    );
                    return Some((
                        n + 1,
                        format!(
                            "{}. {who} may {c} for that player to ignore this effect until end of turn.",
                            capitalize(&head)
                        ),
                    ));
                }
                _ => return None,
            }
        }
        None
    }
}

impl Renderer<'_> {
    /// "If a card that has a cycling ability would [move] and it wasn't cycled, [instead]"
    /// (`patterns/cast_cycled_replacement.rs`): the plain replacement with the cycling
    /// quality and the condition put back.
    pub(crate) fn unless_cycled_replacement(&mut self, def: &ReplacementDef) -> Option<String> {
        let ReplacementEvent::Where { event, cond } = &def.event else {
            return None;
        };
        let Condition::Not(c) = cond else {
            return None;
        };
        if !matches!(c.as_ref(), Condition::Custom(n) if n == crate::kw::cycled_event::CYCLED) {
            return None;
        }
        let ReplacementEvent::ZoneChange { filter, from, to } = event.as_ref() else {
            return None;
        };
        let Filter::And(v) = filter else {
            return None;
        };
        let cycling = |x: &Filter| matches!(x, Filter::HasKeyword(k) if *k == crate::keywords::KeywordKind::Cycling);
        if !v.iter().any(cycling) {
            return None;
        }
        // "If a card that has a cycling ability would be put into your graveyard from
        // anywhere": a card goes only to its owner's graveyard (CR 400.3).
        let rest: Vec<&Filter> = v.iter().filter(|x| !cycling(x)).collect();
        let own_card = rest
            .iter()
            .all(|x| matches!(x, Filter::Card | Filter::OwnedBy(PlayerRel::You)))
            && rest
                .iter()
                .any(|x| matches!(x, Filter::OwnedBy(PlayerRel::You)));
        if !own_card || from.is_some() || *to != Some(ZoneKind::Graveyard) {
            return None;
        }
        let then = self.replacement_then(&def.action, "it");
        Some(format!(
            "if a card that has a cycling ability would be put into your graveyard from anywhere and it wasn't cycled, {then}"
        ))
    }
}

impl Renderer<'_> {
    /// "Until end of turn, if one or more creatures would enter from exile or after being
    /// cast from exile, their owners shuffle them into their libraries instead."
    /// (`patterns/cast_enter_from_exile.rs`).
    pub(crate) fn enter_from_exile_shuffled(&mut self, def: &ReplacementDef) -> Option<String> {
        let ReplacementEvent::Where { event, cond } = &def.event else {
            return None;
        };
        let ReplacementEvent::EntersBattlefield(kind) = event.as_ref() else {
            return None;
        };
        let from_exile = crate::oracle::patterns::cast_enter_from_exile::from_exile();
        if !matches!(cond, Condition::SelMatches(Sel::TriggerObject, f)
            if format!("{f:?}") == format!("{from_exile:?}"))
        {
            return None;
        }
        let ReplacementAction::MoveInstead(to) = &def.action else {
            return None;
        };
        if to.zone != ZoneKind::Library || to.position != LibraryPosition::Shuffled {
            return None;
        }
        let n = self.noun(kind, Num::Many);
        Some(format!(
            "until end of turn, if one or more {n} would enter from exile or after being cast from exile, their owners shuffle them into their libraries instead"
        ))
    }
}

/// The rendered line `line` cut before the sentence that starts with `at` (any case), with
/// `tail` in its place.
fn replace_from(line: &str, at: &str, tail: &str) -> Option<String> {
    let i = line.to_lowercase().find(&at.to_lowercase())?;
    Some(format!("{}{tail}", &line[..i]))
}

/// "If that spell would be put into your graveyard, exile it instead": from anywhere and
/// however long it takes.
fn exiled_instead(e: &Effect) -> bool {
    let Effect::AddReplacement {
        def,
        duration: Duration::Permanent,
        uses: None,
    } = e
    else {
        return false;
    };
    let spell = |f: &Filter| matches!(f, Filter::In(s) if matches!(s.as_ref(), Sel::Var(v) if *v == vars::IT));
    !def.optional
        && matches!(&def.action, ReplacementAction::MoveInstead(d) if d.zone == ZoneKind::Exile)
        && matches!(&def.event, ReplacementEvent::ZoneChange {
            filter,
            from: None,
            to: Some(ZoneKind::Graveyard),
        } if spell(filter))
}

impl Renderer<'_> {
    /// Abilities whose last instruction the casting patterns compiled from a paraphrase
    /// (`patterns/cast_other_type.rs`, `cast_from_zone_grants.rs`): the rest rendered as
    /// usual, that instruction in its own words.
    pub(crate) fn cast_rules_line(&mut self, abilities: &[Ability]) -> Option<(usize, String)> {
        let a = abilities.first()?;
        // Firestorm Phoenix: the replacement, then the rule about the card it returned.
        if let AbilityKind::Static(s) = &a.kind {
            if let StaticEffect::Replacement(def) = &s.effect {
                if let ReplacementAction::Then(inner, e) = &def.action {
                    if let Effect::AddPlayerEffect {
                        effect:
                            PlayerModification::Rule {
                                rule: GameRule::RevealedAndUnplayable { .. },
                                ..
                            },
                        ..
                    } = e.as_ref()
                    {
                        let mut s2 = s.clone();
                        if let StaticEffect::Replacement(d) = &mut s2.effect {
                            d.action = (**inner).clone();
                        }
                        let plain = AbilityDef::new(AbilityKind::Static(s2), &a.text);
                        let line = self.ability(&plain);
                        let line = line.trim_end_matches('.');
                        return Some((
                            1,
                            format!("{line}. Until that player's next turn, that player plays with that card revealed in their hand and can't play it."),
                        ));
                    }
                }
            }
        }
        let body = match &a.kind {
            AbilityKind::Activated(act) => &act.body,
            AbilityKind::Triggered(t) => &t.body,
            AbilityKind::Spell(s) => &s.body,
            _ => return None,
        };
        // Unbound Flourishing: "a permanent spell with a mana cost that contains {X}".
        if matches!(&body.effect, Effect::Custom(n) if n == crate::kw::double_x::DOUBLE_X) {
            let line = self.ability(a).replacen(
                "with {X} in its mana cost",
                "with {alt:{X} in its mana cost|a mana cost that contains {X}}",
                1,
            );
            return Some((1, line));
        }
        // Gale, Waterdeep Prodigy.
        let other_type = body.targets.iter().any(|t| {
            matches!(&t.what, TargetKind::Object(Filter::And(v))
                if v.iter().any(|f| matches!(f, Filter::Custom(n) if n == crate::kw::other_type::OTHER_TYPE)))
        });
        if other_type {
            if !matches!(&body.effect, Effect::Seq(v) if v.last().is_some_and(exiled_instead)) {
                return None;
            }
            let line = self.ability(a).replacen(
                "card in your graveyard of the other type",
                "card of the other type from your graveyard",
                1,
            );
            let line = replace_from(
                &line,
                ". if it would be put ",
                ". If a spell cast from your graveyard this way would be put into your graveyard, exile it instead.",
            )?;
            return Some((1, line));
        }
        let Effect::Seq(v) = &body.effect else {
            return None;
        };
        let Some(Effect::WithPlayTerms { terms, effect }) = v.last() else {
            return None;
        };
        let Effect::GrantPlayPermission {
            what,
            free: true,
            duration: Duration::EndOfTurn,
            ..
        } = effect.as_ref()
        else {
            return None;
        };
        // Temporal Aperture.
        if terms.while_on_top {
            let gaps = self.gaps.len();
            let line = self.ability(a);
            self.gaps.truncate(gaps);
            let line = replace_from(
                &line,
                ". you may play it ",
                ". Until end of turn, for as long as that card remains on top of your library, play with the top card of your library revealed and you may play that card without paying its mana cost.",
            )?;
            return Some((1, line));
        }
        // Triple Triad.
        if let Sel::Matching(exiled, Filter::Or(f)) = what {
            let yours = Sel::Matching(exiled.clone(), Filter::OwnedBy(PlayerRel::You));
            let lesser = Filter::ManaValue(Cmp::Lt, Box::new(Value::ManaValueOf(Box::new(yours))));
            if format!("{f:?}") == format!("{:?}", vec![Filter::OwnedBy(PlayerRel::You), lesser]) {
                let line = self.ability(a);
                let line = replace_from(
                    &line,
                    ". you may play ",
                    ". Until end of turn, you may play the card you own exiled this way and each other card exiled this way with lesser mana value than it without paying their mana costs.",
                )?;
                return Some((1, line));
            }
        }
        None
    }
}
