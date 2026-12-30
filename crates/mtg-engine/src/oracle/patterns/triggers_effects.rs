//! Effect clauses that refer back to a triggered ability's event: "sacrifice it" (the
//! source, for self triggers), "you gain that much life", "that player loses that much
//! life" (CR 603.2, 608.2h — "that much" is the amount from the trigger event).

use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::patterns::EffectPattern;
use crate::oracle::phrases::*;

inventory::submit! {
    EffectPattern { name: "sacrifice it (self trigger)", priority: 100, parse: sacrifice_it }
}
inventory::submit! {
    EffectPattern { name: "gain/lose that much life", priority: 100, parse: that_much_life }
}

inventory::submit! {
    EffectPattern { name: "deals that much damage", priority: 100, parse: that_much_damage }
}

inventory::submit! {
    EffectPattern { name: "[object] that player controls (trigger player)", priority: 150, parse: that_player_controls }
}

inventory::submit! {
    EffectPattern { name: "[player] gets N poison/experience counters, you get {E}", priority: 100, parse: player_gets_counters }
}

inventory::submit! {
    EffectPattern { name: "doesn't untap during its controller's next untap step", priority: 100, parse: doesnt_untap_next }
}

/// "it doesn't untap during its controller's next untap step", "target creature an
/// opponent controls doesn't untap during its controller's next untap step", "those
/// creatures don't untap during their controllers' next untap steps" (CR 502.3).
fn doesnt_untap_next(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (subject, yours) = [
        (
            " doesn't untap during its controller's next untap step",
            false,
        ),
        (
            " don't untap during their controllers' next untap steps",
            false,
        ),
        (" doesn't untap during your next untap step", true),
        (" don't untap during your next untap step", true),
    ]
    .iter()
    .find_map(|(s, yours)| l.strip_suffix(s).map(|r| (r, *yours)))?;
    let what = match subject {
        "~" => Sel::This,
        "enchanted creature" | "equipped creature" | "enchanted permanent" | "enchanted land" => {
            Sel::AttachedTo
        }
        "it" | "that creature" | "that permanent" | "that land" | "they" | "those creatures"
        | "those permanents" => {
            // A plural pronoun never refers to the source by default.
            let plural = matches!(subject, "they" | "those creatures" | "those permanents");
            if matches!(b.it, Sel::None) || (plural && matches!(b.it, Sel::This)) {
                return None;
            }
            b.it.clone()
        }
        _ => {
            let (spec, tail) = parse_any_target(subject)?;
            if !end(tail).is_empty() || matches!(spec.what, TargetKind::Player(_)) {
                return None;
            }
            Sel::Target(b.add_target(spec, subject))
        }
    };
    Some(Effect::AddRestriction {
        restriction: Restriction::DoesntUntap(Filter::In(Box::new(what))),
        duration: if yours {
            Duration::ThroughYourNextUntapStep
        } else {
            Duration::ThroughNextUntapStep
        },
    })
}

/// "that player gets two poison counters", "defending player gets a poison counter", "you
/// get an experience counter", "you get {E}{E}" (energy counters, CR 107.14, 122.1).
fn player_gets_counters(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (who, rest) = if let Some(r) = l.strip_prefix("you get ") {
        (PlayerRef::You, r)
    } else if let Some(r) = l.strip_prefix("that player gets ") {
        if !b.in_trigger || matches!(b.it_player, PlayerRef::Iterated | PlayerRef::NoSinglePlayer) {
            return None;
        }
        (b.it_player.clone(), r)
    } else if let Some(r) = l.strip_prefix("defending player gets ") {
        (PlayerRef::DefendingPlayer, r)
    } else if let Some(r) = l.strip_prefix("each opponent gets ") {
        (PlayerRef::EachOpponent, r)
    } else if let Some(r) = l.strip_prefix("each player gets ") {
        (PlayerRef::EachPlayer, r)
    } else {
        return None;
    };
    // "{e}{e}{e}"
    let rest = rest.trim();
    if rest.starts_with("{e}") {
        let n = rest.matches("{e}").count();
        if rest.replace("{e}", "").trim().is_empty() {
            return Some(Effect::AddPlayerCounters {
                who,
                kind: crate::types::counters::ENERGY.into(),
                n: Value::c(n as i32),
            });
        }
        return None;
    }
    // "that player gets an additional poison counter" (Necrogen Rotpriest): one more.
    let (n, r) = match rest.strip_prefix("an additional ") {
        Some(r) => (Value::c(1), r),
        None => parse_number(rest)?,
    };
    let (kind, r) = r.trim_start().split_once(' ')?;
    if !super::r122_player_counter_phrases::player_counter_kind(kind) {
        return None;
    }
    if !matches!(end(r), "counter" | "counters") {
        return None;
    }
    Some(Effect::AddPlayerCounters {
        who,
        kind: kind.into(),
        n,
    })
}

/// "destroy target artifact that player controls", "goad target creature that player
/// controls", "cast target instant or sorcery card from that player's graveyard" (Deluxe
/// Dragster): objects controlled by (cards in the graveyard of) the trigger's player
/// ("whenever a player casts …", "whenever ~ deals combat damage to a player"). The
/// phrase is rewritten to "the triggering player controls" ("... player's graveyard"),
/// which the phrase parser reads as the trigger's player. Only when the clause has no
/// player target of its own and "that player" is still the trigger's player.
fn that_player_controls(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    if !b.in_trigger
        || !matches!(b.it_player, PlayerRef::TriggerPlayer)
        || !(l.contains("that player controls")
            || l.contains("that opponent controls")
            || l.contains("from that player's graveyard"))
        || l.contains("target player")
        || l.contains("target opponent")
    {
        return None;
    }
    let s = l
        .replace("that player controls", "the triggering player controls")
        .replace("that opponent controls", "the triggering player controls")
        .replace(
            "from that player's graveyard",
            "from the triggering player's graveyard",
        );
    let e = crate::oracle::effects::parse_clause(&s, b)?;
    b.it_player = PlayerRef::TriggerPlayer;
    Some(e)
}

/// "it deals that much damage to any target", "~ deals that much damage to each
/// opponent", "~ deals that much damage to that player".
fn that_much_damage(l: &str, b: &mut Builder) -> Option<Effect> {
    if !b.in_trigger {
        return None;
    }
    let l = end(l);
    let (source, rest) = if let Some(r) = l.strip_prefix("~ deals that much damage to ") {
        (Sel::This, r)
    } else if let Some(r) = l.strip_prefix("it deals that much damage to ") {
        (b.it.clone(), r)
    } else {
        return None;
    };
    // "That much" is an amount the trigger event has; a "whenever you cast" trigger's
    // "it" (the spell) has none ("If eight or more mana was spent to cast that spell,
    // sacrifice ~ and it deals that much damage", see `opus.rs`).
    if matches!(source, Sel::None | Sel::TriggerSpell) {
        return None;
    }
    let to = match rest {
        "each opponent" => Sel::Players(PlayerRef::EachOpponent),
        "each player" => Sel::Players(PlayerRef::EachPlayer),
        "you" => Sel::Players(PlayerRef::You),
        "that player" => Sel::Players(b.it_player.clone()),
        // "the chosen player" (see `choice_grammar::player_phrase`).
        _ if rest.starts_with("the chosen player") => {
            let (who, tail) = super::choice_grammar::player_phrase(rest, b)?;
            if !end(&tail).is_empty() {
                return None;
            }
            Sel::Players(who)
        }
        _ => {
            let (spec, tail) = parse_any_target(rest)?;
            if !end(tail).is_empty() {
                return None;
            }
            let text = rest.to_string();
            Sel::Target(b.add_target(spec, &text))
        }
    };
    Some(Effect::DealDamage {
        source,
        amount: Value::EventAmount,
        to,
    })
}

inventory::submit! {
    EffectPattern { name: "you draw N cards", priority: 100, parse: you_draw }
}
inventory::submit! {
    EffectPattern { name: "remove N counters from ~/it", priority: 100, parse: remove_counters }
}

inventory::submit! {
    EffectPattern { name: "of their choice / they (that player)", priority: 150, parse: their_choice_and_they }
}

/// "that player sacrifices a creature of their choice" (the sacrificing player always
/// chooses, CR 701.21a) and "they lose 1 life" (they = that player).
fn their_choice_and_they(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    if l.contains(" of their choice") {
        let s = l.replace(" of their choice", "");
        if s.contains("sacrifice") {
            return crate::oracle::effects::parse_clause(&s, b);
        }
        return None;
    }
    // "they [verb]": the trigger's player.
    let r = l.strip_prefix("they ")?;
    if !b.in_trigger || matches!(b.it_player, PlayerRef::Iterated | PlayerRef::NoSinglePlayer) {
        return None;
    }
    let (verb, rest) = split_word(r);
    let third = match verb {
        "lose" => "loses",
        "gain" => "gains",
        "draw" => "draws",
        "discard" => "discards",
        "sacrifice" => "sacrifices",
        "mill" => "mills",
        _ => return None,
    };
    crate::oracle::effects::parse_clause(&format!("that player {third} {rest}"), b)
}

/// "you draw a card" (with an explicit subject, as in "you draw a card and you lose 1
/// life").
fn you_draw(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("you draw ")?;
    let (n, tail) = parse_card_count(r)?;
    if !end(tail).is_empty() {
        return None;
    }
    Some(Effect::Draw {
        who: PlayerRef::You,
        n,
    })
}

/// "remove a -1/-1 counter from ~", "remove a +1/+1 counter from it".
fn remove_counters(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("remove ")?;
    let (n, r) = parse_number(r)?;
    let (kind, r) = crate::oracle::costs::counter_kind(r)?;
    let r = strip(r, "counters")
        .or_else(|| strip(r, "counter"))?
        .strip_prefix("from ")?;
    let what = match r {
        "~" => Sel::This,
        "it" if matches!(b.it, Sel::This | Sel::TriggerObject) => b.it.clone(),
        // "remove a +1/+1 counter from target creature an opponent controls" (Bloodcrazed
        // Hoplite): one target object, nothing after it.
        _ if r.starts_with("target ") || r.starts_with("another target ") => {
            let saved = b.targets.len();
            match crate::oracle::effects::object_ref(r, b) {
                Some((sel @ Sel::Target(_), tail)) if end(&tail).is_empty() => sel,
                _ => {
                    b.targets.truncate(saved);
                    return None;
                }
            }
        }
        _ => return None,
    };
    Some(Effect::RemoveCounters {
        what,
        kind: Some(kind),
        n,
    })
}

/// "sacrifice it" where "it" is the ability's source; "sacrifice that permanent" /
/// "sacrifice that creature" / "sacrifice it" for the trigger's object (only if you control
/// it: CR 701.21a, a player can sacrifice only permanents they control).
fn sacrifice_it(l: &str, b: &mut Builder) -> Option<Effect> {
    if !b.in_trigger {
        return None;
    }
    let what = end(l).strip_prefix("sacrifice ")?;
    if what == "it" && matches!(b.it, Sel::This) {
        return Some(Effect::SacrificeObjects { what: Sel::This });
    }
    if !matches!(
        what,
        "it" | "that permanent" | "that creature" | "that land"
    ) {
        return None;
    }
    let it = b.it.clone();
    if !matches!(it, Sel::TriggerObject | Sel::TriggerOtherObject) {
        return None;
    }
    Some(Effect::If {
        cond: Condition::SelMatches(it.clone(), Filter::ControlledBy(PlayerRel::You)),
        then: Box::new(Effect::SacrificeObjects { what: it }),
        otherwise: Box::new(Effect::Noop),
    })
}

/// "you gain that much life", "that player loses that much life", "each opponent loses
/// that much life", "target opponent loses that much life".
fn that_much_life(l: &str, b: &mut Builder) -> Option<Effect> {
    if !b.in_trigger {
        return None;
    }
    let l = end(l);
    let (who, rest) = if let Some(r) = l.strip_prefix("that player ") {
        (b.it_player.clone(), r.to_string())
    } else if let Some(r) = l.strip_prefix("gain ").or_else(|| l.strip_prefix("lose ")) {
        // Imperative: "gain that much life".
        let verb = &l[..l.len() - r.len()];
        (PlayerRef::You, format!("{}s {r}", verb.trim()))
    } else if let Some(r) = l
        .strip_prefix("its controller ")
        .or_else(|| l.strip_prefix("their controller "))
    {
        // "Whenever a Sliver deals damage, its controller gains that much life.": the
        // controller of the trigger's object (not a target).
        if super::oracle_hardening_referents::is_no_referent(&b.it) {
            return None;
        }
        (
            PlayerRef::ControllerOf(Box::new(b.it.clone())),
            r.to_string(),
        )
    } else {
        let with_space = format!("{l} ");
        let (who, spec, rest) = parse_player(&with_space)?;
        if matches!(who, PlayerRef::TriggerPlayer) {
            return None;
        }
        let who = match spec {
            Some(spec) => {
                let slot = b.add_target(spec, "target player");
                b.it_player = PlayerRef::Target(slot);
                PlayerRef::Target(slot)
            }
            None => who,
        };
        (who, rest.trim().to_string())
    };
    let rest = rest.trim();
    let gain = if let Some(r) = rest
        .strip_prefix("gains ")
        .or_else(|| rest.strip_prefix("gain "))
    {
        (r == "that much life").then_some(true)?
    } else if let Some(r) = rest
        .strip_prefix("loses ")
        .or_else(|| rest.strip_prefix("lose "))
    {
        (r == "that much life").then_some(false)?
    } else {
        return None;
    };
    let n = Value::EventAmount;
    Some(if gain {
        Effect::GainLife { who, n }
    } else {
        Effect::LoseLife { who, n }
    })
}
