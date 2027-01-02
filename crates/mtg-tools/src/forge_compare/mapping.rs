//! The vocabulary shared by the two summaries, and the representation rules.
//!
//! Two layers:
//! * **Vocabulary** (the functions below): each engine's names for the same thing are
//!   translated to one canonical token — Forge's API `DealDamage` and our
//!   `Effect::DealDamage` both become `damage`, Forge's `ChangeZone` to the exile zone and
//!   our `Effect::Exile` both become `exile`. A name with no translation passes through as
//!   `forge:Name` / `ours:Name`, so it shows up as a difference until it is translated.
//!   These are our own tables of the key names we need, written from the script format's
//!   documented meaning; no Forge source is copied.
//! * **Representation rules** ([`RULES`]): whole-ability rewrites for things the two
//!   engines write differently but that behave the same (a Forge activated ability that
//!   only adds mana is our mana ability; a Forge Aura's `SP$ Attach` is the targeting the
//!   Enchant keyword gives the Aura spell; ...). Each rule can be switched off, so the
//!   tool counts how many differences each one absorbs (the mapping-noise rate).

use super::summary::{Ability, Face, Kind};
use super::tree::Node;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Forge,
    Ours,
}

/// A keyword name in canonical form: lowercase, no spaces, hyphens or apostrophes.
pub fn keyword_name(side: Side, n: &str) -> String {
    let n = n.trim();
    let n = n.strip_prefix("HIDDEN ").unwrap_or(n);
    let base: String = n
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    let base = match (side, base.as_str()) {
        // Forge writes "Protection from red", "Protection:Card.Red:red", ...
        (_, b) if b.starts_with("protection") => "protection".to_string(),
        (_, b) if b.starts_with("landwalk") || b.ends_with("walk") && b.len() > 4 => {
            "landwalk".to_string()
        }
        (_, b) if b.starts_with("hexproof") => "hexproof".to_string(),
        (_, b) if b.ends_with("cycling") => "cycling".to_string(),
        (_, b) if b.starts_with("partner") => "partner".to_string(),
        (_, "megamorph") => "morph".to_string(),
        (_, "multikicker") => "kicker".to_string(),
        (_, "daybound" | "nightbound") => "dayboundandnightbound".to_string(),
        (_, b) => b.to_string(),
    };
    base
}

/// What a Forge `Count$...` (or other variable) amount counts.
pub fn forge_count(sv: &str) -> String {
    forge_value_class(sv)
}

/// A counter kind in canonical form: `+1/+1` and Forge's `P1P1` are `p1p1`, `-1/-1` and
/// `M1M1` are `m1m1`, others lowercase letters and digits.
pub fn counter_kind(k: &str) -> String {
    let k = k.trim();
    // "+1/+0", "-0/-1": Forge's P1P0, M0M1.
    if let Some((p, t)) = k.split_once('/') {
        // (No `split_at`: an empty or non-ASCII part mustn't panic.)
        let sign = |x: &str| {
            if let Some(n) = x.strip_prefix('+') {
                Some(format!("p{n}"))
            } else {
                x.strip_prefix('-').map(|n| format!("m{n}"))
            }
        };
        if let (Some(a), Some(b)) = (sign(p), sign(t)) {
            return format!("{a}{b}");
        }
    }
    k.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

/// A Forge cost amount: a literal, `X` (or an X chosen as the cost is paid), or `var`.
pub fn forge_amount(n: &str) -> String {
    let n = n.trim();
    if n.parse::<i64>().is_ok() {
        n.to_string()
    } else if n == "X" || n == "XChoice" || n.is_empty() {
        if n.is_empty() {
            "1".into()
        } else {
            "X".into()
        }
    } else {
        "var".into()
    }
}

/// The card types a Forge `Valid` list names (`Creature.Other,Artifact` -> `artifact/creature`).
pub fn forge_kinds(what: &str) -> String {
    const TYPES: &[&str] = &[
        "Creature",
        "Artifact",
        "Land",
        "Enchantment",
        "Planeswalker",
        "Instant",
        "Sorcery",
        "Battle",
        "Kindred",
    ];
    let mut v: Vec<String> = what
        .split([',', ';'])
        // A comma inside a card name ("Card.namedLinessa, Zephyr Mage").
        .filter(|alt| !alt.starts_with(' '))
        .map(|alt| {
            // "Artifact.Creature": an artifact creature, the most specific type first (as
            // ours keeps it).
            if alt.split(['.', '+']).skip(1).any(|q| q == "Creature") {
                return "creature".to_string();
            }
            let mut segs = alt.split(['.', '+']);
            let b = segs.next().unwrap_or("").trim();
            match b {
                // "Card.Creature": a creature card.
                "Card" | "Permanent" => match segs.next() {
                    Some(t) if TYPES.contains(&t) => t.to_lowercase(),
                    _ if b == "Permanent" => "permanent".to_string(),
                    _ => "card".to_string(),
                },
                "" | "Any" => "card".to_string(),
                b => b.to_lowercase(),
            }
        })
        .collect();
    v.sort();
    v.dedup();
    v.join("/")
}

/// Forge cost parts `Head<n/what>`, with the amount after `#` (see
/// [`super::summary::cost_base`]).
pub fn forge_cost_part(head: &str, n: &str, what: &str) -> String {
    let is_self = what == "CARDNAME" || what.starts_with("Card.Self") || what == "NICKNAME";
    let amt = forge_amount(n);
    let of = |base: &str| {
        let mut k = forge_kinds(what);
        // `Sac<1/Card.token>`: a permanent.
        if k == "card" && matches!(base, "sac" | "return" | "tapcreatures" | "untapcreatures") {
            k = "permanent".into();
        }
        format!("{base}#{amt} {k}")
    };
    match head {
        "Sac" => {
            if is_self {
                "sac:self".into()
            } else {
                of("sac")
            }
        }
        "Discard" => {
            if is_self {
                "discard:self".into()
            } else if what == "Hand" {
                "discard:hand".into()
            } else {
                of("discard")
            }
        }
        "PayLife" => format!("life#{amt}"),
        "SubCounter" if what == "LOYALTY" && n == "0" => "loyalty:+0".into(),
        "SubCounter" if what == "LOYALTY" => format!("loyalty:-{n}"),
        "AddCounter" if what == "LOYALTY" => format!("loyalty:+{n}"),
        "SubCounter" => format!("counters-#{amt} {}", counter_kind(what)),
        "AddCounter" => format!("counters+#{amt} {}", counter_kind(what)),
        "Exile" | "ExileFromGrave" | "ExileFromHand" | "ExileFromStack" | "ExileFromTop"
        | "ExileAnyGrave" | "ExileSameGrave" => {
            if is_self {
                "exile:self".into()
            } else {
                let zone = match head {
                    "Exile" => "battlefield",
                    "ExileFromHand" => "hand",
                    "ExileFromStack" => "stack",
                    "ExileFromTop" => "library",
                    _ => "graveyard",
                };
                format!("{}@{zone}", of("exile"))
            }
        }
        "Return" => {
            if is_self {
                "return:self".into()
            } else {
                of("return")
            }
        }
        "tapXType" => of("tapcreatures"),
        "untapYType" => of("untapcreatures"),
        "PayEnergy" => format!("energy#{amt}"),
        "Reveal" => of("reveal"),
        "Mill" => format!("mill#{amt}"),
        "Exert" => "exert".into(),
        "PutCardToLib" => of("putonlibrary"),
        // `RemoveAnyCounter<N/Type/Valid/desc>`: a counter type, or `Any`.
        "RemoveAnyCounter" if what != "Any" => format!("counters-#{amt} {}", counter_kind(what)),
        "RemoveAnyCounter" => format!("counters-#{amt} any"),
        "CollectEvidence" => format!("collectevidence#{amt}"),
        "Forage" => "forage".into(),
        "PayShards" => "shards".into(),
        "Draw" => format!("draw#{amt}"),
        _ => format!("forge:cost:{head}"),
    }
}

/// Target kinds of a Forge `ValidTgts$` (comma-separated alternatives, qualifiers after
/// a dot), with `TgtZone$` and `TargetType$`.
pub fn forge_target_kinds(valid: &str, zone: Option<&str>, ttype: Option<&str>) -> String {
    let mut kinds: Vec<String> = valid
        .split(',')
        .map(|alt| {
            let base = alt.split(['.', '+']).next().unwrap_or("").trim();
            match base {
                "Any" => "any".to_string(),
                "Player" | "Opponent" => "player".to_string(),
                "Card" | "Permanent" => {
                    if base == "Permanent" {
                        "permanent".to_string()
                    } else {
                        "card".to_string()
                    }
                }
                b => b.to_lowercase(),
            }
        })
        .collect();
    if let Some(t) = ttype {
        if t.contains("SpellAbility") {
            kinds = vec!["spell-or-ability".into()];
        } else if t.contains("Spell") || t.contains("Activated") || t.contains("Triggered") {
            kinds = vec![if t.contains("Spell") && !t.contains("Activated") {
                "spell".into()
            } else {
                "spell-or-ability".into()
            }];
        }
    }
    kinds.sort();
    kinds.dedup();
    let mut s = kinds.join("/");
    if let Some(z) = zone {
        let z = z.to_lowercase();
        if z != "battlefield" {
            if z == "stack" {
                s = "spell".into();
            } else {
                s = format!("{s}@{z}");
            }
        }
    }
    s
}

/// Forge effect APIs → canonical effect tags.
pub fn forge_effect(api: &str, p: &super::forge::P) -> Vec<String> {
    let t = |s: &str| vec![s.to_string()];
    match api {
        "Tap" if p.is_true("ETB") => t("r:entertapped"),
        "PutCounter" if p.is_true("ETB") => t("r:enterwithcounters"),
        "DealDamage" | "DamageAll" | "EachDamage"
            if p.is_true("ReplaceDying") || p.has("ReplaceDyingDefined") =>
        {
            vec!["damage".into(), "effect".into()]
        }
        "DealDamage" | "DamageAll" | "EachDamage" if p.is_true("NoRegen") => {
            vec!["damage".into(), "modify".into()]
        }
        "PutCounter" if p.has("Monstrosity") => t("kwa:monstrosity"),
        "PutCounter" if p.has("Adapt") => t("kwa:adapt"),
        "PutCounter" if p.has("Bolster") => t("kwa:bolster"),
        "PutCounter" if p.has("Support") => t("kwa:support"),
        "AlterAttribute" if p.get("Attributes").is_some_and(|a| a.contains("Prepared")) => {
            t("prepared")
        }
        "GainControl" => {
            let mut v = vec!["gaincontrol".to_string()];
            if p.is_true("Untap") {
                v.push("untap".into());
            }
            if p.has("AddKWs") {
                v.push("modify".into());
            }
            v
        }
        "DealDamage" | "DamageAll" | "EachDamage" => t("damage"),
        "Destroy" | "DestroyAll" => t("destroy"),
        "ChangeZone" | "ChangeZoneAll" => {
            let dest = p.get("Destination").unwrap_or("?");
            let origin = p.get("Origin").unwrap_or("");
            let hidden = p.has("ChangeType") && api == "ChangeZone" || p.is_true("Hidden");
            if hidden && origin.split(',').any(|o| o == "Library") {
                return t("search");
            }
            if dest == "Library" && p.is_true("Shuffle") {
                return t("shuffle");
            }
            t(&zone_tag(dest))
        }
        "Draw" => t("draw"),
        "Discard" => match p.get("Mode") {
            Some(m) if m.starts_with("Reveal") || m.starts_with("Look") => {
                vec!["reveal".into(), "discard".into()]
            }
            _ => t("discard"),
        },
        "Mill" => t("mill"),
        "GainLife" => t("gainlife"),
        "LoseLife" => t("loselife"),
        "SetLife" => t("setlife"),
        "Poison" => t("poison"),
        "Pump" | "PumpAll" | "Animate" | "AnimateAll" | "Debuff" | "Protection"
        | "ProtectionAll" | "AlterAttribute" => t("modify"),
        "PutCounter" | "PutCounterAll" | "MultiplyCounter" => {
            let ct = p.get("CounterType").unwrap_or("");
            if matches!(ct, "ENERGY" | "POISON" | "EXPERIENCE" | "RAD" | "TICKET")
                || p.get("Defined")
                    .is_some_and(|d| d.starts_with("You") || d.starts_with("Player"))
                    && !ct.is_empty()
                    && ct == ct.to_uppercase()
                    && matches!(ct, "ENERGY" | "POISON" | "EXPERIENCE" | "RAD" | "TICKET")
            {
                t("playercounters")
            } else {
                t("counters+")
            }
        }
        "RemoveCounter" | "RemoveCounterAll" => t("counters-"),
        "MoveCounter" => t("countersmove"),
        "Token" | "CopyPermanent" => t("token"),
        "Clone" => t("becomecopy"),
        "Counter" => t("counter"),
        "CopySpellAbility" => t("copyspell"),
        "Tap" | "TapAll" => t("tap"),
        "Untap" | "UntapAll" => t("untap"),
        "TapOrUntap" | "TapOrUntapAll" => t("taporuntap"),
        "Sacrifice" | "SacrificeAll" => t("sacrifice"),
        "GainControlVariant" => t("gaincontrol"),
        "ExchangeControl" => t("exchangecontrol"),
        "Scry" => t("scry"),
        "Surveil" => t("surveil"),
        "Dig"
            if p.get("DestinationZone") == Some("Exile")
                && p.get("ChangeNum").is_none_or(|n| n == "All") =>
        {
            t("exile")
        }
        "Dig" | "DigUntil" | "DigMultiple" | "PeekAndReveal" | "RearrangeTopOfLibrary" => t("dig"),
        "Reveal" | "RevealHand" => t("reveal"),
        "Shuffle" => t("shuffle"),
        "Mana" | "ManaReflected" => t("mana"),
        "Regenerate" | "RegenerateAll" => t("regenerate"),
        "PreventDamage" | "PreventDamageAll" | "Fog" => t("prevent"),
        "Fight" => t("fight"),
        "Attach" => t("attach"),
        "PermanentCreature" | "PermanentNoncreature" => t("forge:PermanentCreature"),
        "Unattach" | "UnattachAll" => t("unattach"),
        "SetState" => match p.get("Mode") {
            Some("Transform") => t("transform"),
            Some("TurnFaceUp") | Some("TurnFace") => t("turnfaceup"),
            Some("Flip") => t("flip"),
            _ => t("setstate"),
        },
        "AddTurn" => t("extraturn"),
        "AddPhase" => t("extraphase"),
        "DelayedTrigger" => t("delayed"),
        "ImmediateTrigger" => t("reflexive"),
        "Effect" if p.get("Name").is_some_and(|n| n.contains("Emblem")) => t("emblem"),
        "Effect" => t("effect"),
        "Play" => t("cast"),
        "LosesGame" => t("losegame"),
        "WinsGame" => t("wingame"),
        "Phases" => t("phaseout"),
        "BecomeMonarch" => t("monarch"),
        "TakeInitiative" => t("initiative"),
        "Goad" => t("kwa:goad"),
        "Explore" => t("kwa:explore"),
        "Investigate" => t("kwa:investigate"),
        "Amass" => t("kwa:amass"),
        "Venture" => t("kwa:venture"),
        "Connive" => t("kwa:connive"),
        "Proliferate" => t("kwa:proliferate"),
        "Manifest" => t("kwa:manifest"),
        "ManifestDread" => t("kwa:manifestdread"),
        "Cloak" => t("kwa:cloak"),
        "Incubate" => t("kwa:incubate"),
        "Discover" => t("kwa:discover"),
        "Learn" => t("kwa:learn"),
        "Detain" => t("kwa:detain"),
        "Endure" => t("kwa:endure"),
        "Earthbend" => t("kwa:earthbend"),
        "Airbend" => t("kwa:airbend"),
        "Clash" => t("kwa:clash"),
        "RingTemptsYou" => t("kwa:theringtemptsyou"),
        "OpenAttraction" => t("kwa:openattraction"),
        "Radiation" => t("radiation"),
        "FlipCoin" => t("flipcoin"),
        "RollDice" => t("rolldice"),
        "TwoPiles" => t("piles"),
        "Vote" => t("kwa:vote"),
        "Fight " => t("fight"),
        "RemoveFromCombat" => t("removefromcombat"),
        "MustBlock" => t("modify"),
        "ChangeTargets" => t("changetargets"),
        "SkipTurn" | "SkipPhase" => t("skip"),
        "ExchangeLife" | "ExchangeLifeVariant" => t("exchangelife"),
        "ChangeText" => t("changetext"),
        "Balance" => t("balance"),
        "AddOrRemoveCounter" => t("counters+"),
        "DayTime" => t("daynight"),
        "EndTurn" => t("endturn"),
        "ControlPlayer" => t("controlplayer"),
        "Abandon" | "Planeswalk" | "ChaosEnsues" | "SetInMotion" => t("planechase"),
        "ReplaceEffect" | "ReplaceDamage" | "ReplaceSplitDamage" | "ReplaceCounter"
        | "ReplaceToken" | "ReplaceMana" => t("replacevalue"),
        "Encode" => t("encode"),
        "Seek" | "MakeCard" | "Draft" | "Conjure" | "Intensify" | "Perpetual" => t("digital"),
        // Bookkeeping, choices and plumbing: no effect of their own. (`EndOfTurn` only
        // carries an `AtEOT$` parameter, "sacrifice it at the beginning of the next end
        // step", read in `forge::chain`; ending the turn is `EndTurn`.)
        "EndOfTurn"
        | "Cleanup"
        | "StoreSVar"
        | "Bookkeeping"
        | "TargetOnly"
        | "Charm"
        | "GenericChoice"
        | "Branch"
        | "Repeat"
        | "RepeatEach"
        | "ChooseCard"
        | "ChooseType"
        | "ChooseColor"
        | "ChoosePlayer"
        | "NameCard"
        | "ChooseNumber"
        | "ChooseSource"
        | "ChooseDirection"
        | "Nothing"
        | "StoreMap"
        | "ChooseEvenOdd"
        | "ChooseSector"
        | "ChooseCardsForPiles" => {
            vec![]
        }
        other => vec![format!("forge:{other}")],
    }
}

fn zone_tag(dest: &str) -> String {
    match dest {
        "Exile" => "exile".into(),
        "Hand" => "move:hand".into(),
        "Battlefield" => "move:battlefield".into(),
        "Graveyard" => "move:graveyard".into(),
        "Library" => "move:library".into(),
        "Stack" => "cast".into(),
        "Command" => "move:command".into(),
        other => format!("move:{}", other.to_lowercase()),
    }
}

/// What a static ability an Forge `Effect` carries does, for modes other than continuous.
pub fn forge_effect_static(mode: &str) -> Vec<String> {
    // Restrictions an effect imposes for a while: our `AddRestriction` (tagged `modify`).
    match mode {
        "ReduceCost" | "RaiseCost" | "Continuous" => vec!["effect".into()],
        _ => vec!["modify".into()],
    }
}

/// The duration of a Forge effect: `Duration$` if given, else what the API's effect lasts
/// by default (`default`, turned into "until end of turn" by a representation rule).
pub fn forge_duration(api: &str, d: Option<&str>, p: &super::forge::P) -> Option<String> {
    let lasting = matches!(
        api,
        "Pump"
            | "PumpAll"
            | "Animate"
            | "AnimateAll"
            | "Debuff"
            | "Protection"
            | "ProtectionAll"
            | "Effect"
            | "PreventDamage"
            | "Fog"
            | "MustBlock"
    );
    if api == "GainControl" {
        return Some(match p.get("LoseControl") {
            Some(l) if l.contains("EOT") => "eot".into(),
            Some("LeavesPlay") => "whilesource".into(),
            Some(l)
                if l.split(',')
                    .all(|x| matches!(x.trim(), "LeavesPlay" | "LoseControl")) =>
            {
                "whilecontrol".into()
            }
            Some(l)
                if l.contains(',') || l.contains("Untap") || l.contains("StaticCommandCheck") =>
            {
                "whilecondition".into()
            }
            Some(l) if l.contains("LeavesPlay") || l.contains("LoseControl") => {
                "whilesource".into()
            }
            Some(l) if l.contains("Untap") => "untaps".into(),
            _ => "perm".into(),
        });
    }
    if !lasting && d.is_none() {
        return None;
    }
    Some(match d {
        None => "forge:default".into(),
        Some(d) => duration_tag_forge(d),
    })
}

fn duration_tag_forge(d: &str) -> String {
    match d {
        "Permanent" => "perm".into(),
        "Perpetual" => "perpetual".into(),
        "UntilEndOfTurn" | "EOT" | "EndOfTurn" | "End" => "eot".into(),
        "UntilEndOfCombat" => "combat".into(),
        "UntilYourNextTurn" => "yournextturn".into(),
        "UntilTheEndOfYourNextTurn" => "endyournextturn".into(),
        "UntilHostLeavesPlay" | "AsLongAsInPlay" => "whilesource".into(),
        // "this turn" for an effect whose object is the source: the effect ends either way
        // when the source leaves (CR 400.7).
        "UntilHostLeavesPlayOrEOT" => "eot".into(),
        "AsLongAsControl" | "UntilLoseControlOfHost" => "whilecontrol".into(),
        "UntilUntaps" | "UntilTargetedUntaps" | "UntilUnattached" => "whilecondition".into(),
        "UntilTheEndOfYourNextUntap" => "nextuntap".into(),
        "UntilYourNextUpkeep" | "UntilYourNextEndStep" => "yournextstep".into(),
        other => format!("forge:{other}"),
    }
}

/// Our `Duration` variants → canonical tags.
pub fn our_duration(variant: &str) -> String {
    match variant {
        "EndOfTurn" | "ThisTurn" => "eot".into(),
        "EndOfCombat" => "combat".into(),
        "UntilYourNextTurn" => "yournextturn".into(),
        "UntilEndOfYourNextTurn" => "endyournextturn".into(),
        "WhileSourceOnBattlefield" | "UntilSourceLeavesBattlefield" => "whilesource".into(),
        "WhileYouControlSource" => "whilecontrol".into(),
        "WhileCondition" => "whilecondition".into(),
        "Permanent" => "perm".into(),
        "ThroughNextUntapStep" | "ThroughYourNextUntapStep" | "ThroughNextUntapSteps" => {
            "nextuntap".into()
        }
        "UntilYourNextStep" => "yournextstep".into(),
        other => format!("ours:{other}"),
    }
}

/// Forge static modes → canonical tags.
pub fn forge_static(mode: &str, p: &super::forge::P) -> Vec<String> {
    let t = |s: &str| vec![s.to_string()];
    match mode {
        "Continuous" => {
            let mut v = Vec::new();
            if p.has("AddPower")
                || p.has("AddToughness")
                || p.has("SetPower")
                || p.has("SetToughness")
            {
                v.push("pt".to_string());
            }
            if p.has("AddKeyword")
                || p.has("AddHiddenKeyword")
                || p.has("RemoveKeyword")
                || p.has("RemoveAllAbilities")
            {
                v.push("abilities".to_string());
            }
            if p.has("AddAbility")
                || p.has("AddTrigger")
                || p.has("AddStaticAbility")
                || p.has("AddReplacementEffects")
            {
                v.push("abilities".to_string());
            }
            if p.has("AddType")
                || p.has("RemoveType")
                || p.has("RemoveCardTypes")
                || p.has("AddAllCreatureTypes")
                || p.has("RemoveSubTypes")
                || p.has("RemoveCreatureTypes")
            {
                v.push("types".to_string());
            }
            if p.has("SetColor") || p.has("AddColor") {
                v.push("color".to_string());
            }
            if p.has("GainControl") {
                v.push("control".to_string());
            }
            if p.has("MayPlay") {
                v.push("mayplay".to_string());
            }
            if p.has("MayLookAt") {
                v.push("lookattop".to_string());
            }
            if p.get("Affected").is_some_and(|a| {
                a.starts_with("You") || a.starts_with("Player") || a.starts_with("Opponent")
            }) {
                v.retain(|x| x != "abilities");
                v.push("playereffect".to_string());
            }
            if v.is_empty() {
                v.push("forge:Continuous".into());
            }
            v.sort();
            v.dedup();
            v
        }
        "ReduceCost" => t("costless"),
        "RaiseCost" => t("costmore"),
        "SetCost" => t("costset"),
        "CantBlockBy" | "CantBlock" | "MinMaxBlocker" | "CantAttack" | "CantAttackUnless"
        | "CantBlockUnless" | "MustAttack" | "MustBlock" | "CanAttackDefender"
        | "AttackRestrict" | "BlockRestrict" | "AttackRequirement" | "PlayerMustAttack" => {
            t("combatrule")
        }
        "CantBeCast" | "CantBeActivated" | "CantPlayLand" => t("cantcast"),
        "CantTarget" => t("canttarget"),
        "CastWithFlash" => t("flashpermission"),
        "AlternativeCost" | "OptionalCost" => t("altcost"),
        "CantGainLife" | "CantChangeLife" | "CantPayLife" => t("liferule"),
        "Panharmonicon" => t("extratrigger"),
        other => vec![format!("forge:S:{other}")],
    }
}

/// Our `Effect` variants (with the node, for those that need their payload) → tags.
pub fn our_effect(variant: &str, node: &Node) -> Vec<String> {
    let t = |s: &str| vec![s.to_string()];
    match variant {
        "DealDamage" | "DealDamageExcess" | "DealDividedDamage" | "DealDamageDividedAmong" => {
            t("damage")
        }
        "Destroy" => t("destroy"),
        "Exile" | "ExileUntil" => t("exile"),
        "Sacrifice" | "SacrificeObjects" => t("sacrifice"),
        // "Puts a vow counter on a creature they control and sacrifices the rest."
        "KeepAndSacrificeRest" => match node.field("counter") {
            Some(Node::Unit) | None => t("sacrifice"),
            Some(_) => vec!["counters+".into(), "sacrifice".into()],
        },
        "Move" => vec![our_move_tag(node)],
        "Tap" => t("tap"),
        "Untap" => t("untap"),
        "Fight" => t("fight"),
        "AddCounters" | "PutCountersOf" | "DistributeCounters" | "PutEventCounters" => {
            t("counters+")
        }
        // Counters removed from among objects, or moved onto `to` (CR 122.5).
        "CountersFromAmong" => match node.field("to") {
            Some(Node::Unit) | None => t("counters-"),
            Some(_) => t("countersmove"),
        },
        "RemoveCounters" | "RemoveCountersUpTo" => t("counters-"),
        "MoveCounters" => t("countersmove"),
        "Modify" | "AddRestriction" => t("modify"),
        "GainControl" => t("gaincontrol"),
        "ExchangeControl" => t("exchangecontrol"),
        "CreateToken" | "CreateTokenWithPT" | "CreateTokenAttached" | "CreateTokenCopy" => {
            t("token")
        }
        "CounterSpell" => t("counter"),
        "CopySpell" | "CopySpellExcept" | "CopySpellRetargeted" => t("copyspell"),
        "BecomeCopy" | "BecomeCopyExcept" => t("becomecopy"),
        "Transform" => t("transform"),
        "Regenerate" | "RegenerateWith" => t("regenerate"),
        "Attach" | "AttachAsCreature" => t("attach"),
        "Unattach" => t("unattach"),
        "PhaseOut" | "PhaseOutUntil" => t("phaseout"),
        "TurnFaceUp" => t("turnfaceup"),
        "TurnFaceDown" => t("turnfacedown"),
        "RemoveFromCombat" => t("removefromcombat"),
        "Draw" => t("draw"),
        "Discard" | "DiscardHand" => t("discard"),
        "Mill" => t("mill"),
        "GainLife" => t("gainlife"),
        "LoseLife" => t("loselife"),
        "SetLife" => t("setlife"),
        "ExchangeLifeTotals" => t("exchangelife"),
        "AddMana" | "AddManaWithSpentTrigger" | "PersistentMana" | "CombatMana" => t("mana"),
        // Poison and rad counters: Forge's own effects (`Poison`, `Radiation`).
        "AddPlayerCounters" => match node.field("kind").and_then(Node::as_str) {
            Some("poison") => t("poison"),
            Some("rad") => t("radiation"),
            _ => t("playercounters"),
        },
        "Scry" => t("scry"),
        "Surveil" => t("surveil"),
        "Search" | "SearchCards" => t("search"),
        "Shuffle" | "ShuffleInto" | "ShuffleIntoLibrary" => t("shuffle"),
        "Dig" | "DigStep" | "RevealUntil" => t("dig"),
        "RevealHand" | "LookAtHand" => t("reveal"),
        "ExtraTurn" | "ExtraTurnWith" => t("extraturn"),
        "ExtraCombat" | "AddTurnParts" => t("extraphase"),
        "Skip" => t("skip"),
        "DelayedTrigger" | "AtNext" | "DuringNext" => t("delayed"),
        "Reflexive" => t("reflexive"),
        "CreateEmblem" => t("emblem"),
        "CastCard" | "PlayCard" => t("cast"),
        "GrantPlayPermission" | "WithPlayTerms" => t("mayplay"),
        "WinGame" => t("wingame"),
        "LoseGame" => t("losegame"),
        "PreventDamage" | "PreventDividedDamage" => t("prevent"),
        "BecomeMonarch" => t("monarch"),
        "TakeInitiative" => t("initiative"),
        "AddPlayerEffect" | "AddReplacement" => t("effect"),
        "ChangeTargets" | "ReselectTargetsAtRandom" => t("changetargets"),
        "ChangeText" => t("changetext"),
        "RollDice" => t("rolldice"),
        "FlipCoins" => t("flipcoin"),
        "Piles" | "LeftRightPiles" => t("piles"),
        "SetDayNight" => t("daynight"),
        "RestartGame" => t("restart"),
        "BecomeAttacking" | "TokensJoinCombat" => t("attacking"),
        "KeywordAction" | "KeywordActionEx" => vec![our_keyword_action(node)],
        "EnterTapped" => t("r:entertapped"),
        "EnterWithCounters" => t("r:enterwithcounters"),
        "EnterPrepared" | "SetPrepared" => t("prepared"),
        "EnterAs" | "EnterCopyExceptions" | "EnterCopyExtra" | "OnEntry" => vec![],
        "Custom" | "Procedure" => t("custom"),
        // Plumbing: sequencing, conditions, choices, bookkeeping.
        "Noop"
        | "ResolvesDespiteIllegalTargets"
        | "Seq"
        | "If"
        | "May"
        | "PayOptional"
        | "ForEach"
        | "ForEachPlayer"
        | "InTurnOrder"
        | "ChooseForEachPlayer"
        | "AddToPlayerTally"
        | "AsPlayer"
        | "Repeat"
        | "RepeatProcess"
        | "RepeatThisProcess"
        | "ChooseOne"
        | "Store"
        | "StoreValue"
        | "Note"
        | "NoteManaSpent"
        | "SetX"
        | "Choose"
        | "NoteLinked"
        | "ChooseSource"
        | "ChooseCounterKind"
        | "ForEachCounterKind"
        | "SelfReplace"
        | "SpendAnyTypeMana"
        | "ChooseAttackedBy" => vec![],
        other => vec![format!("ours:{other}")],
    }
}

fn our_move_tag(node: &Node) -> String {
    // Effect::Move { what, to: Destination { zone, .. }, .. }
    let mut zone = None;
    if let Some(to) = node.field("to") {
        to.walk(&mut |n| {
            if zone.is_none() {
                if let Some(("ZoneKind", v)) = n.variant() {
                    zone = Some(v);
                    return false;
                }
            }
            true
        });
    }
    match zone {
        Some("Exile") => "exile".into(),
        Some("Hand") => "move:hand".into(),
        Some("Battlefield") => "move:battlefield".into(),
        Some("Graveyard") => "move:graveyard".into(),
        Some("Library") => "move:library".into(),
        Some("Command") => "move:command".into(),
        Some("Stack") => "cast".into(),
        Some(z) => format!("move:{}", z.to_lowercase()),
        None => "move:?".into(),
    }
}

fn our_keyword_action(node: &Node) -> String {
    let mut name = None;
    node.walk(&mut |n| {
        if name.is_none() {
            if let Some(("KeywordAction", v)) = n.variant() {
                name = Some(v);
                return false;
            }
        }
        true
    });
    match name {
        // Converting follows the rules of transforming (CR 701.28a): Forge's `SetState`.
        Some("Convert") => "transform".into(),
        Some(v) => format!("kwa:{}", v.to_lowercase()),
        None => "kwa:?".into(),
    }
}

/// What a value other than a literal is, for the `number` field: `X`, a property of an
/// object (`prop`), a value referring to an earlier event or choice (`ref`), or a count.
pub fn our_value_class(v: &str) -> &'static str {
    match v {
        "PowerOf" | "ToughnessOf" | "ManaValueOf" | "LoyaltyOf" | "CountersOn" | "BasePowerOf" => {
            "prop"
        }
        "Prev" | "Var" | "EventAmount" | "Chosen" | "OfChosen" | "TimesKicked" | "ManaSpent"
        | "ColorsSpent" | "PlayerTally" => "ref",
        _ => "count",
    }
}

/// Our replacement actions → effect tags (containers have none of their own).
pub fn our_replacement_action(a: &str) -> Vec<String> {
    let t = |s: &str| vec![s.to_string()];
    match a {
        "Instead" | "Also" | "AlsoFirst" | "Then" | "AsEnters" => vec![],
        "EnterTapped" => t("r:entertapped"),
        "EnterUntapped" => t("r:enteruntapped"),
        "EnterAttacking" => t("r:enterattacking"),
        "EnterWithCounters" => t("r:enterwithcounters"),
        "EnterAsCopy" => t("becomecopy"),
        "EnterUnderControl" => t("gaincontrol"),
        "EnterTransformed" => t("transform"),
        "MoveInstead" | "RevealAndMoveInstead" => t("r:moveinstead"),
        "Prevent" | "PreventAmount" | "PreventPerSource" | "PreventPortion" | "PreventAndThen" => {
            t("prevent")
        }
        "Multiply" | "Add" | "Subtract" | "PlusTokens" | "ManaTypeInstead" | "ManaChange" => {
            t("replacevalue")
        }
        "TokensInstead" | "TokensInsteadOf" | "TokenCopiesInstead" => t("token"),
        "Redirect" | "RedirectNext" => t("redirect"),
        "Regenerate" => t("regenerate"),
        "LifeFloor" => t("lifefloor"),
        other => vec![format!("ours:RA:{other}")],
    }
}

/// What a Forge SVar amount is (see [`our_value_class`]).
pub fn forge_value_class(sv: &str) -> String {
    let s = sv.trim();
    if s.contains("xPaid") {
        return "X".into();
    }
    let prop = [
        "CardPower",
        "CardToughness",
        "CardManaCost",
        "CardCounters",
        "CardLoyalty",
    ];
    let (head, rest) = s.split_once('$').unwrap_or((s, ""));
    if head == "Number" {
        return "ref".into();
    }
    if prop.iter().any(|p| rest.starts_with(p)) {
        return "prop".into();
    }
    if matches!(
        head,
        "TriggerCount"
            | "Remembered"
            | "SVar"
            | "Imprinted"
            | "TriggeredCard"
            | "Targeted"
            | "TriggeredObject"
            | "ReplaceCount"
            | "Kicked"
            | "Chosen"
    ) {
        if rest.contains("CardPower")
            || rest.contains("CardToughness")
            || rest.contains("CardManaCost")
        {
            return "prop".into();
        }
        return "ref".into();
    }
    if head == "Count" && (rest.starts_with("ChosenNumber") || rest.starts_with("TimesKicked")) {
        return "ref".into();
    }
    "count".into()
}

/// An amount of ours: a literal, `X`, or `var` (a count or a reference).
pub fn our_amount(v: Option<&Node>) -> String {
    match v {
        None => "1".into(),
        Some(v) => match v.variant() {
            Some(("Value", "Const")) => v
                .payload()
                .and_then(Node::as_int)
                .map(|i| i.to_string())
                .unwrap_or("var".into()),
            Some(("Value", "X")) => "X".into(),
            _ => "var".into(),
        },
    }
}

/// Our cost parts → canonical tags, with the amount after `#` (see
/// [`super::summary::cost_base`]).
pub fn our_cost_part(variant: &str, node: &Node) -> String {
    let count = || our_amount(node.field("count"));
    let kinds = || {
        node.field("filter")
            .map(|f| super::ours::filter_kinds(f).join("/"))
            .unwrap_or("card".into())
    };
    let of = |base: &str| {
        let mut k = kinds();
        // A permanent with no type named ("Sacrifice a token"): Forge's `Permanent`.
        if k == "card" && matches!(base, "sac" | "return" | "tapcreatures" | "untapcreatures") {
            k = "permanent".into();
        }
        format!("{base}#{} {k}", count())
    };
    let newtype_amount = || our_amount(node.payload());
    match variant {
        "Tap" => "tap".into(),
        "Untap" => "untap".into(),
        "PayLife" => format!("life#{}", newtype_amount()),
        "Loyalty" => {
            let n = node.payload().and_then(Node::as_int).unwrap_or(0);
            if n >= 0 {
                format!("loyalty:+{n}")
            } else {
                format!("loyalty:{n}")
            }
        }
        "SacrificeSelf" => "sac:self".into(),
        "Sacrifice" => of("sac"),
        "DiscardSelf" => "discard:self".into(),
        "Discard" if matches!(node.field("random"), Some(Node::Bool(true))) => {
            format!("discard#{} random", count())
        }
        "Discard" => of("discard"),
        "DiscardHand" => "discard:hand".into(),
        "ExileSelf" => "exile:self".into(),
        "Exile" => {
            let zone = node
                .field("zone")
                .and_then(Node::variant)
                .map(|(_, z)| z.to_lowercase())
                .unwrap_or("?".into());
            let mut e = of("exile");
            if zone == "battlefield" && e.ends_with(" card") {
                e = format!("{} permanent", e.trim_end_matches(" card"));
            }
            format!("{e}@{zone}")
        }
        "ReturnToHand" => of("return"),
        "ReturnSelfToHand" => "return:self".into(),
        "RemoveCounters" | "RemoveCountersFromAmong" | "RemoveCountersFromOne" => {
            let kind = node
                .field("kind")
                .map(|k| match k {
                    Node::Str(s) => counter_kind(s),
                    Node::Unit => "any".into(),
                    other => other.as_str().map(counter_kind).unwrap_or("any".into()),
                })
                .unwrap_or("any".into());
            format!("counters-#{} {kind}", count())
        }
        "AddCounters" => {
            let kind = node
                .field("kind")
                .and_then(Node::as_str)
                .map(counter_kind)
                .unwrap_or("?".into());
            format!("counters+#{} {kind}", count())
        }
        "TapUntapped" => of("tapcreatures"),
        "TapTotalPower" => "tapcreatures".into(),
        "UntapTapped" => of("untapcreatures"),
        "PayEnergy" => format!("energy#{}", newtype_amount()),
        // "Pay {E}{E}" and other player counters (the kind is a string, "energy").
        "PayPlayerCounters" => match node.field("kind").and_then(Node::as_str) {
            Some(k) if k.eq_ignore_ascii_case("energy") => format!("energy#{}", count()),
            _ => "playercounters".into(),
        },
        "Mill" => format!("mill#{}", newtype_amount()),
        "RevealFromHand" => of("reveal"),
        "RevealSelf" => "reveal".into(),
        "ExertSelf" => "exert".into(),
        "CollectEvidence" => format!(
            "collectevidence#{}",
            node.payload()
                .and_then(Node::as_int)
                .map(|i| i.to_string())
                .unwrap_or("var".into())
        ),
        "CollectEvidenceOf" => "collectevidence#var".into(),
        "Forage" => "forage".into(),
        "PutFromHandOnLibrary" => of("putonlibrary"),
        // "Sacrifice any number of creatures": as many as the player chooses, an X.
        "AnyNumberOf" => match node.field("part") {
            Some(part) => match part.variant() {
                Some((_, pv)) => {
                    let inner = our_cost_part(pv, part);
                    match inner.split_once('#') {
                        Some((b, rest)) => {
                            let k = rest.split_once(' ').map(|(_, k)| k).unwrap_or("");
                            format!("{b}#X {k}").trim_end().to_string()
                        }
                        None => inner,
                    }
                }
                None => "ours:cost:AnyNumberOf".into(),
            },
            None => "ours:cost:AnyNumberOf".into(),
        },
        other => format!("ours:cost:{other}"),
    }
}

/// Forge trigger tokens (`forge:Mode[:Origin>Dest][:self]`) and ours
/// (`ours:Variant[...][:self]`) → canonical trigger events.
pub fn canonical_trigger(raw: &str) -> String {
    let (base, is_self) = match raw.strip_suffix(":self") {
        Some(b) => (b, true),
        None => (raw, false),
    };
    let s = |t: &str| {
        if is_self {
            format!("{t}:self")
        } else {
            t.to_string()
        }
    };
    let t = match base {
        // Forge.
        "forge:ChangesZone:Any>Battlefield" | "forge:ChangesZoneAll:Any>Battlefield" => s("etb"),
        "forge:ChangesZone:Battlefield>Graveyard"
        | "forge:ChangesZoneAll:Battlefield>Graveyard" => s("dies"),
        "forge:ChangesZone:Battlefield>Any" | "forge:ChangesZoneAll:Battlefield>Any" => s("ltb"),
        "forge:Phase:Upkeep" => "upkeep".into(),
        "forge:Phase:Draw" => "drawstep".into(),
        "forge:Phase:End of Turn" | "forge:Phase:End Of Turn" => "endstep".into(),
        "forge:Phase:Cleanup" | "ours:BeginningOf:Cleanup" => "cleanup".into(),
        "forge:Phase:Main1,Main2" => "main".into(),
        "forge:Phase:Declare Attackers" | "ours:BeginningOf:DeclareAttackers" => {
            "declareattackers".into()
        }
        "ours:LoseControl" | "forge:ChangesController" => s("losecontrol"),
        "forge:TurnBegin" | "ours:TurnBegins" => "turnbegin".into(),
        "forge:Phase:BeginCombat" => "begincombat".into(),
        "forge:Phase:Main1" | "forge:Phase:Main2" => "main".into(),
        "forge:Phase:EndCombat" => "endcombat".into(),
        "forge:Attacks" => s("attacks"),
        "forge:Blocks" => s("blocks"),
        "forge:AttackerBlocked" => s("becomesblocked"),
        "forge:AttackerUnblocked" => s("unblocked"),
        "forge:SpellCast" | "forge:SpellCastOrCopy" => "cast".into(),
        "forge:DamageDone" | "forge:DamageDoneOnce" => s("damage"),
        "forge:Drawn" => "draw".into(),
        "forge:Discarded" => "discard".into(),
        "forge:LifeGained" => "gainlife".into(),
        "forge:LifeLost" => "loselife".into(),
        "forge:BecomesTarget" => s("becomestarget"),
        "forge:Sacrificed" => s("sacrificed"),
        "forge:Taps" => s("tapped"),
        "forge:Untaps" => s("untapped"),
        "forge:TapsForMana" => s("tappedformana"),
        "forge:CounterAdded" | "forge:CounterAddedOnce" => s("counters"),
        "forge:Cycled" => s("cycled"),
        "forge:LandPlayed" => "landplayed".into(),
        "forge:TurnFaceUp" => s("turnedfaceup"),
        "forge:AbilityCast" => "activate".into(),
        "forge:AttackersDeclared" => "attackwith".into(),
        "forge:Transformed" => s("transforms"),
        "forge:Always" => "state".into(),
        "forge:R:Moved:Any>Battlefield" | "forge:R:Moved:Hand>Battlefield" => s("r:etb"),
        "forge:R:Moved:Battlefield>Graveyard" => s("r:dies"),
        "forge:R:Moved:Any>Graveyard" => s("r:tograveyard"),
        "forge:R:Moved:Any>Exile" => s("r:toexile"),
        "forge:R:Moved:Any>Hand" => s("r:tohand"),
        "forge:R:Moved:Any>Library" => s("r:tolibrary"),
        "forge:R:DamageDone" => s("r:damage"),
        "forge:R:Draw" | "forge:R:DrawCards" => "r:draw".into(),
        "forge:R:GainLife" => "r:gainlife".into(),
        "forge:R:LifeReduced" => "r:loselife".into(),
        "forge:R:AddCounter" => s("r:counters"),
        "forge:R:CreateToken" => "r:token".into(),
        "forge:R:Destroy" => s("r:destroy"),
        "forge:R:GameLoss" => "r:losegame".into(),
        "forge:R:ProduceMana" => s("r:mana"),
        "forge:R:Mill" => "r:mill".into(),
        "forge:R:TurnFaceUp" => s("r:turnfaceup"),
        "forge:R:Transform" => s("r:transform"),
        // Ours.
        "ours:R:EntersBattlefield" => s("r:etb"),
        "ours:R:Dies" => s("r:dies"),
        "ours:R:ZoneChange:Any>Graveyard" => s("r:tograveyard"),
        "ours:R:ZoneChange:Any>Exile" => s("r:toexile"),
        "ours:R:ZoneChange:Any>Hand" => s("r:tohand"),
        "ours:R:ZoneChange:Any>Library" => s("r:tolibrary"),
        "ours:R:ZoneChange:Battlefield>Graveyard" => s("r:dies"),
        "ours:R:Damage" | "ours:R:NoncombatDamage" => s("r:damage"),
        "ours:R:Draw" | "ours:R:DrawCards" => "r:draw".into(),
        "ours:R:GainLife" => "r:gainlife".into(),
        "ours:R:LoseLife" | "ours:R:LifeLossFromDamage" | "ours:R:LifeReducedTo" => {
            "r:loselife".into()
        }
        "ours:R:PutCounters" | "ours:R:PutCountersBy" | "ours:R:PutCountersMatching" => {
            s("r:counters")
        }
        "ours:R:CreateTokens"
        | "ours:R:CreateTokensByEffect"
        | "ours:R:CreateTokensMatching"
        | "ours:R:TokensCreatedBy" => "r:token".into(),
        "ours:R:Destroy" => s("r:destroy"),
        "ours:R:LoseGame" => "r:losegame".into(),
        "ours:R:ProduceMana" => s("r:mana"),
        "ours:R:Mill" => "r:mill".into(),
        "ours:R:TurnedFaceUp" => s("r:turnfaceup"),
        "ours:R:Transforms" => s("r:transform"),
        "ours:YouSacrifice" => s("sacrificed"),
        "ours:AttacksRecipient" => s("attacks"),
        "ours:PlayerAttacksWith"
        | "forge:AttackersDeclaredOneTarget"
        | "ours:PlayerAttacked"
        | "ours:PlayerAttacksRecipient" => "attackwith".into(),
        "ours:Custom:mutates" | "forge:Mutates" => s("mutates"),
        "forge:DamageDealtOnce" => s("damage"),
        "forge:Phase:Main" => "main".into(),
        "ours:CommitCrime" | "forge:CommitCrime" => "crime".into(),
        "ours:Custom:exploit:this exploits a creature" | "forge:Exploited" => "exploits".into(),
        "ours:PlayerAction:scry" | "forge:Scry" => "scry".into(),
        "ours:PlayerAction:surveil" | "forge:Surveil" => "surveil".into(),
        // "When ~ becomes monstrous": only its own monstrosity can (CR 701.37).
        "ours:PlayerAction:monstrous" | "forge:BecomeMonstrous" => "monstrous".into(),
        "ours:PlayerAction:ring tempts" | "forge:RingTemptsYou" => "ringtempts".into(),
        "ours:PlayerAction:fully unlock" | "forge:FullyUnlock" => "fullyunlock".into(),
        "ours:CountersPutBy" | "forge:CounterPlayerAddedAll" => s("counters"),
        "forge:DiscardedAll" => "discard".into(),
        "ours:Expend" | "forge:ManaExpend" => "expend".into(),
        "ours:PlayerDealtDamage" => "dealtdamage".into(),
        "ours:CounterThreshold" => s("counters"),
        "ours:DayNightChanges" | "forge:DayTimeChanges" => "daynight".into(),
        "ours:RollDie" | "forge:RolledDie" | "forge:RolledDieOnce" => "rolldie".into(),
        "ours:FlipCoin" | "forge:FlippedCoin" => "flipcoin".into(),
        "ours:PlayerLoses" | "forge:LosesGame" => "losegame".into(),
        "forge:UnlockDoor" => s("unlockdoor"),
        "ours:AttacksAlone" | "forge:AttacksAlone" => s("attacksalone"),
        "ours:NthSpellCast" => "cast".into(),
        "ours:BlockedByCreature" => s("becomesblocked"),
        "forge:AttackerBlockedByCreature" => s("becomesblocked"),
        "ours:BlocksCreature" => s("blocks"),
        "forge:R:BeginPhase" => "r:step".into(),
        "ours:R:SkipStep" => "r:step".into(),
        "ours:IsDealtDamage" => s("dealtdamage"),
        "forge:DamageDoneTarget" | "forge:DamageDoneOnceTarget" => s("dealtdamage"),
        "ours:State" | "ours:StateOf" => "state".into(),
        "ours:EntersBattlefield" => s("etb"),
        "ours:Dies" => s("dies"),
        "ours:LeavesBattlefield" => s("ltb"),
        "ours:BeginningOf:Upkeep" => "upkeep".into(),
        "ours:BeginningOf:Draw" => "drawstep".into(),
        "ours:BeginningOf:End" => "endstep".into(),
        "ours:BeginningOf:BeginningOfCombat" => "begincombat".into(),
        "ours:BeginningOf:PrecombatMain" | "ours:BeginningOf:PostcombatMain" => "main".into(),
        "ours:BeginningOf:EndOfCombat" => "endcombat".into(),
        "ours:Attacks" => s("attacks"),
        "ours:Blocks" => s("blocks"),
        "ours:BecomesBlocked" => s("becomesblocked"),
        "ours:AttacksUnblocked" => s("unblocked"),
        "ours:CastSpell" => "cast".into(),
        "ours:DealsDamage" => s("damage"),
        "ours:Draws" => "draw".into(),
        "ours:Discards" => "discard".into(),
        "ours:GainsLife" => "gainlife".into(),
        "ours:LosesLife" => "loselife".into(),
        "ours:BecomesTarget" => s("becomestarget"),
        "ours:Sacrificed" => s("sacrificed"),
        "ours:BecomesTapped" => s("tapped"),
        "ours:BecomesUntapped" => s("untapped"),
        "ours:TappedForMana" | "ours:TappedForManaOfType" => s("tappedformana"),
        "ours:CountersPut" => s("counters"),
        "ours:Cycled" => s("cycled"),
        "ours:LandPlayed" => "landplayed".into(),
        "ours:TurnedFaceUp" => s("turnedfaceup"),
        "ours:AbilityActivated" => "activate".into(),
        "ours:PlayerAttacks" => "attackwith".into(),
        "ours:Transforms" => s("transforms"),
        other => {
            for pre in [
                "forge:ChangesZone:",
                "forge:ChangesZoneAll:",
                "ours:ZoneChange:",
            ] {
                if let Some(z) = other.strip_prefix(pre) {
                    return s(&format!("zone:{}", z.to_lowercase()));
                }
            }
            if other.starts_with("ours:Custom:door unlocked") {
                return "unlockdoor:self".into();
            }
            if let Some(n) = other.strip_prefix("forge:Chapter:") {
                return format!("chapter:{n}");
            }
            if let Some(n) = other.strip_prefix("ours:Custom:chapter:") {
                return format!("chapter:{n}");
            }
            return raw.to_string();
        }
    };
    t
}

// ---------------------------------------------------------------------------
// Representation rules
// ---------------------------------------------------------------------------

/// A whole-face rewrite applied to both summaries of a matched card face before diffing.
pub struct Rule {
    pub id: &'static str,
    pub what: &'static str,
    pub apply: fn(ours: &mut Face, forge: &mut Face, card: &CardInfo),
}

/// What rules may need to know about the card.
pub struct CardInfo {
    pub type_line: String,
}

fn cost_effect(part: &str) -> Option<&'static str> {
    let part = super::summary::cost_base(part);
    let head = part.split(':').next().unwrap_or(part);
    Some(match head {
        "sac" => "sacrifice",
        "discard" => "discard",
        "exile" => "exile",
        "tap" | "tapcreatures" => "tap",
        "untap" | "untapcreatures" => "untap",
        "return" => "move:hand",
        "counters-" => "counters-",
        "counters+" => "counters+",
        "life" => "paylife",
        "reveal" => "reveal",
        "mill" => "mill",
        "energy" => "payenergy",
        "draw" => "draw",
        _ => return None,
    })
}

fn split_anyof(face: &mut Face) {
    let mut out = Vec::new();
    for a in face.abilities.drain(..) {
        let t = a.trigger.clone().unwrap_or_default();
        let alts = if let Some(x) = t
            .strip_prefix("ours:AnyOf[")
            .and_then(|t| t.strip_suffix(']'))
        {
            Some(x.split('|').map(str::to_string).collect::<Vec<_>>())
        } else if let Some(rest) = t.strip_prefix("ours:BlocksOrBecomesBlocked") {
            Some(vec![
                format!("ours:Blocks{rest}"),
                format!("ours:BecomesBlocked{rest}"),
            ])
        } else if let Some(ch) = t
            .strip_prefix("ours:Custom:chapter:")
            .filter(|c| c.contains(','))
        {
            Some(
                ch.split(',')
                    .map(|c| format!("ours:Custom:chapter:{c}"))
                    .collect(),
            )
        } else {
            None
        };
        match alts {
            Some(alts) if a.kind == Kind::Triggered => {
                for t in alts {
                    let mut b = a.clone();
                    if b.zone.as_deref() == Some("anywhere") {
                        // Each event's own zone: cycling from the hand, casting on the
                        // stack, the rest on the battlefield.
                        b.zone = match canonical_trigger(&t).as_str() {
                            "cycled:self" => Some("anywhere".into()),
                            "cast" => Some("stack".into()),
                            _ => None,
                        };
                    }
                    b.trigger = Some(t);
                    out.push(b);
                }
            }
            _ => out.push(a),
        }
    }
    face.abilities = out;
}

fn merge_spells(face: &mut Face) {
    let idx: Vec<usize> = face
        .abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| a.kind == Kind::Spell)
        .map(|(i, _)| i)
        .collect();
    if idx.len() < 2 {
        return;
    }
    let mut merged = face.abilities[idx[0]].clone();
    for &i in &idx[1..] {
        let b = face.abilities[i].clone();
        merged.extend_extra(&b);
        merged.cost.extend(b.cost);
        merged.targets.extend(b.targets);
        merged.effects.extend(b.effects);
        merged.numbers.extend(b.numbers);
        merged.durations.extend(b.durations);
        merged.optional |= b.optional;
        merged.grants.extend(b.grants);
        merged.raw.extend(b.raw);
        merged.text = format!("{} {}", merged.text, b.text);
    }
    for &i in idx[1..].iter().rev() {
        face.abilities.remove(i);
    }
    face.abilities[idx[0]] = merged;
}

pub static RULES: &[Rule] = &[
    Rule {
        id: "forge-mana-ability",
        what: "A Forge activated ability whose only effect is adding mana (no target) is a mana ability (CR 605.1a)",
        apply: |_o, f, _c| {
            for a in &mut f.abilities {
                if a.kind == Kind::Activated
                    && a.targets.is_empty()
                    && a.effects.iter().any(|e| e == "mana")
                {
                    a.kind = Kind::Mana;
                }
            }
        },
    },
    Rule {
        id: "forge-default-duration",
        what: "Forge's Pump/Animate/Effect/Protection/Debuff effects last until end of turn unless Duration$ says otherwise",
        apply: |_o, f, _c| {
            for a in &mut f.abilities {
                if a.durations.remove("forge:default") {
                    a.durations.insert("eot".into());
                }
            }
        },
    },
    Rule {
        id: "spell-paragraphs",
        what: "An instant or sorcery's paragraphs are one spell ability (CR 113.3a): we compile one per paragraph, Forge chains them",
        apply: |o, f, _c| {
            merge_spells(o);
            merge_spells(f);
        },
    },
    Rule {
        id: "forge-spell-cost",
        what: "Forge writes the card's mana cost (and additional costs) in an `SP$` line's Cost$; ours is the card's (CR 601.2f); a Forge `SP$ PermanentCreature`/`PermanentNoncreature` line is the permanent spell itself",
        apply: |_o, f, _c| {
            let mut add = BTreeSet::new();
            f.abilities.retain(|a| {
                let permanent = a.kind == Kind::Spell
                    && a.effects.iter().any(|e| {
                        e == "forge:PermanentCreature" || e == "forge:PermanentNoncreature"
                    });
                if permanent {
                    add.extend(a.cost.iter().filter(|c| !c.starts_with("mana:")).cloned());
                }
                !permanent
            });
            for a in &mut f.abilities {
                if a.kind == Kind::Spell {
                    let extra: Vec<String> =
                        a.cost.iter().filter(|c| !c.starts_with("mana:")).cloned().collect();
                    add.extend(extra);
                    a.cost.clear();
                }
            }
            if !add.is_empty() {
                let mut s = Ability::new(Kind::Static, "additional cost (from the spell's Cost$)");
                s.effects.push("addcost".into());
                s.cost = add;
                s.zone = Some("anywhere".into());
                f.abilities.push(s);
            }
        },
    },
    Rule {
        id: "additional-cost",
        what: "\"As an additional cost to cast ~, ...\": our static cost modifier, Forge's spell Cost$ or a RaiseCost static with Cost$; both become one additional-cost ability with the cost's parts",
        apply: |o, f, _c| {
            for a in &mut o.abilities {
                let parts: BTreeSet<String> = a
                    .raw
                    .iter()
                    .filter_map(|r| r.strip_prefix("addcost:").map(str::to_string))
                    .collect();
                if a.kind == Kind::Static && !parts.is_empty() {
                    a.effects = vec!["addcost".into()];
                    a.cost = parts;
                    a.numbers.clear();
                }
            }
            for a in &mut f.abilities {
                if a.kind == Kind::Static
                    && a.effects.iter().any(|e| e == "costmore")
                    && !a.cost.is_empty()
                {
                    a.effects = vec!["addcost".into()];
                    a.zone = Some("anywhere".into());
                }
            }
            // One ability per side.
            for face in [o, f] {
                let idx: Vec<usize> = face
                    .abilities
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a.effects == ["addcost"])
                    .map(|(i, _)| i)
                    .collect();
                if idx.len() > 1 {
                    let mut all = BTreeSet::new();
                    for &i in &idx {
                        all.extend(face.abilities[i].cost.clone());
                    }
                    face.abilities[idx[0]].cost = all;
                    for &i in idx[1..].iter().rev() {
                        face.abilities.remove(i);
                    }
                }
            }
        },
    },
    Rule {
        id: "optional-cost-effects",
        what: "\"You may [pay a cost]. If you do, ...\" while resolving: our PayOptional's cost, Forge's sub-ability Cost$ or UnlessCost$; both count the cost's actions as effects",
        apply: |o, f, _c| {
            for face in [o, f] {
                for a in &mut face.abilities {
                    let extra: Vec<&'static str> = a
                        .raw
                        .iter()
                        .filter_map(|r| r.strip_prefix("paycost:"))
                        .filter_map(cost_effect)
                        .collect();
                    for e in extra {
                        if !a.effects.iter().any(|x| x == e) {
                            a.effects.push(e.to_string());
                        }
                    }
                }
            }
        },
    },
    Rule {
        id: "forge-etb-keywords",
        what: "Forge's `K:etbCounter` and `K:ETBReplacement` are shorthands for replacement effects of the permanent entering (CR 614.1c); ours are replacement effects",
        apply: |_o, f, _c| {
            for a in &mut f.abilities {
                if a.kind == Kind::Keyword
                    && matches!(a.keyword.as_deref(), Some("etbcounter" | "etbreplacement"))
                {
                    a.kind = Kind::Replacement;
                    a.keyword = None;
                    a.trigger = Some(if a.raw.contains("etb-other") {
                        "forge:R:Moved:Any>Battlefield".into()
                    } else {
                        "forge:R:Moved:Any>Battlefield:self".into()
                    });
                }
            }
        },
    },
    Rule {
        id: "forge-cant-happen-replacements",
        what: "Forge writes \"doesn't untap during its controller's untap step\" and \"can't be countered\" as replacement effects of the event; ours are restrictions (statics)",
        apply: |_o, f, _c| {
            for a in &mut f.abilities {
                if a.kind != Kind::Replacement {
                    continue;
                }
                let t = a.trigger.clone().unwrap_or_default();
                let tag = if t.starts_with("forge:R:Untap") {
                    "doesntuntap"
                } else if t.starts_with("forge:R:Counter") {
                    "cantbecountered"
                } else {
                    continue;
                };
                // "This spell can't be countered" functions on the stack (CR 113.6g);
                // "Spells you control can't be countered" is a permanent's.
                let own = t.ends_with(":self");
                a.kind = Kind::Static;
                a.trigger = None;
                a.effects = vec![tag.into()];
                if tag == "cantbecountered" && own {
                    a.zone = Some("stack".into());
                }
            }
        },
    },
    Rule {
        id: "trigger-alternatives",
        what: "\"When ~ enters or attacks\": one triggered ability with alternative events for us (CR 603.2c), one trigger line per event for Forge",
        apply: |o, _f, _c| split_anyof(o),
    },
    Rule {
        id: "forge-trigger-qualifiers",
        what: "Forge writes many intervening-if conditions as qualifiers of the trigger's own parameters (Card.Self+counters_EQ0_TIME, DefendingPlayerPoisoned$)",
        apply: |o, f, _c| {
            let ours_if: Vec<(Option<String>, bool)> = o
                .abilities
                .iter()
                .filter(|a| a.kind == Kind::Triggered)
                .map(|a| (a.trigger.as_deref().map(canonical_trigger), a.intervening_if))
                .collect();
            for a in &mut f.abilities {
                if a.kind == Kind::Triggered
                    && !a.intervening_if
                    && a.raw.contains("trigger-qualified")
                {
                    let t = a.trigger.as_deref().map(canonical_trigger);
                    if ours_if.iter().any(|(ot, oi)| *oi && *ot == t) {
                        a.intervening_if = true;
                    }
                }
            }
        },
    },
    Rule {
        id: "hidden-zone-choice",
        what: "\"You may search/put a card from a hidden zone\": Forge's hidden-zone ChangeZone lets the player find nothing unless Mandatory$ (as CR 701.23b allows for searches); ours writes the \"you may\"",
        apply: |o, f, _c| {
            let ours_may_hidden = o.abilities.iter().any(|a| {
                a.raw
                    .iter()
                    .any(|r| matches!(r.as_str(), "may:search" | "may:move:battlefield" | "may:move:hand"))
            });
            if !ours_may_hidden {
                return;
            }
            for a in &mut f.abilities {
                if a.raw.contains("hidden-optional") {
                    a.optional = true;
                }
            }
        },
    },
    Rule {
        // Before forge-text-keywords, which turns Forge's keyword lines of rules text
        // (these among them) into statics.
        id: "deck-construction",
        what: "Deck-construction and commander rules on cards (partner variants, \"Choose a Background\", \"Doctor's companion\", \"A deck can have any number of cards named ~\", \"~ can be your commander\"): Forge checks them in its deck code, ours are statics; not part of a game",
        apply: |o, f, _c| {
            let deck = |t: &str| {
                let t = t.to_lowercase();
                t.contains("choose a background")
                    || t.contains("doctor's companion")
                    || t.contains("a deck can have")
                    || t.contains("can be your commander")
                    || t.contains("deck can have up to")
            };
            o.abilities.retain(|a| !(a.kind == Kind::Static && deck(&a.text)));
            f.abilities.retain(|a| {
                !(a.kind == Kind::Keyword
                    && matches!(
                        a.keyword.as_deref(),
                        Some(
                            "chooseabackground"
                                | "doctorscompanion"
                                | "adeckcanhaveanynumberofcardsnamedcardname"
                                | "cardnamecanbeyourcommander"
                                | "decklimit"
                        )
                    ))
            });
        },
    },
    Rule {
        id: "forge-text-keywords",
        what: "Forge writes many static abilities as keyword lines of rules text (\"CARDNAME must be blocked if able.\", \"You may choose not to untap CARDNAME ...\", \"Prevent all damage that would be dealt to CARDNAME.\"); ours are statics or replacement effects",
        apply: |o, f, _c| {
            for a in &mut f.abilities {
                if a.kind != Kind::Keyword {
                    continue;
                }
                let k = a.keyword.clone().unwrap_or_default();
                if !(k.contains("cardname") || k.len() > 24) {
                    continue;
                }
                if k.starts_with("prevent") {
                    a.kind = Kind::Replacement;
                    a.trigger = Some("forge:R:DamageDone:self".into());
                    a.effects = vec!["prevent".into()];
                } else {
                    a.kind = Kind::Static;
                    a.effects = vec![if k.contains("choosenottountap") {
                        "untapchoice".into()
                    } else if k.contains("block") || k.contains("attack") {
                        "combatrule".into()
                    } else {
                        "textkw".into()
                    }];
                }
                a.keyword = None;
            }
            for a in &mut o.abilities {
                if a.kind == Kind::Static && a.text.contains("choose not to untap") {
                    a.effects = vec!["untapchoice".into()];
                }
            }
        },
    },
    Rule {
        id: "class-levels",
        what: "Class levels (CR 717): ours are level-up activated abilities and level-gated abilities, Forge's are `K:Class` lines; not compared",
        apply: |o, f, c| {
            if !c.type_line.contains("Class") {
                return;
            }
            o.abilities.retain(|a| {
                !(a.effects.iter().any(|e| e == "ours:SetClassLevel") || a.text.contains("Level "))
            });
            f.abilities.retain(|a| a.keyword.as_deref() != Some("class"));
        },
    },
    Rule {
        id: "backup-keyword",
        what: "Backup N (CR 702.165): our keyword expands to its triggered ability, Forge keeps `K:Backup`; not compared",
        apply: |o, f, _c| {
            o.abilities.retain(|a| !a.text.starts_with("Backup"));
            f.abilities.retain(|a| a.keyword.as_deref() != Some("backup"));
        },
    },
    Rule {
        id: "strive",
        what: "Strive (\"costs {N} more to cast for each target beyond the first\"): Forge's `K:Strive` keyword, our cost-increasing static",
        apply: |_o, f, _c| {
            for a in &mut f.abilities {
                if a.keyword.as_deref() == Some("strive") {
                    a.kind = Kind::Static;
                    a.keyword = None;
                    a.effects = vec!["addcost".into()];
                    a.zone = Some("anywhere".into());
                }
            }
        },
    },
    Rule {
        id: "forge-alternate-additional-cost",
        what: "\"As an additional cost to cast ~, [cost] or [cost]\": Forge's `K:AlternateAdditionalCost`, our additional-cost static with a choice of costs",
        apply: |_o, f, _c| {
            for a in &mut f.abilities {
                if a.keyword.as_deref() == Some("alternateadditionalcost") {
                    a.kind = Kind::Static;
                    a.keyword = None;
                    a.effects = vec!["addcost".into()];
                    a.zone = Some("anywhere".into());
                }
            }
        },
    },
    Rule {
        id: "opaque-custom-effects",
        what: "Our named custom behaviors (`Effect::Custom`) say nothing comparable about what they do: the abilities that use one aren't compared on effect kinds",
        apply: |o, f, _c| {
            let _ = f;
            for a in &mut o.abilities {
                if a.effects.iter().any(|e| e == "custom") {
                    a.raw.insert("opaque".into());
                    a.effects.retain(|e| e != "custom");
                }
            }
        },
    },
    Rule {
        id: "permanent-is-default",
        what: "An effect with no duration lasts indefinitely: Forge's `Duration$ Permanent` (and a gain of control with no end) and our `Duration::Permanent` are the absence of a duration",
        apply: |o, f, _c| {
            for face in [o, f] {
                for a in &mut face.abilities {
                    a.durations.remove("perm");
                }
            }
        },
    },
    Rule {
        id: "forge-hidden-keywords",
        what: "Forge grants restrictions as hidden text keywords (\"HIDDEN CARDNAME can't block.\", \"This card doesn't untap during your next untap step.\" with Duration$ Permanent); ours are restrictions with their own duration",
        apply: |_o, f, _c| {
            for a in &mut f.abilities {
                let untap = a.grants.iter().any(|g| g.contains("doesntuntapduringyournextuntapstep"));
                a.grants.retain(|g| !(g.contains("cardname") || g.contains("thiscard") || g.len() > 24));
                if untap {
                    a.durations.remove("perm");
                    a.durations.insert("nextuntap".into());
                }
            }
        },
    },
    Rule {
        id: "cast-restrictions",
        what: "\"Cast ~ only during combat\" and the like: our static, Forge's activation restrictions on the spell line",
        apply: |o, f, _c| {
            if f.abilities.iter().any(|a| a.raw.contains("cast-restricted")) {
                o.abilities
                    .retain(|a| !(a.kind == Kind::Static && a.effects.iter().any(|e| e == "ours:S:CastOnlyIf")));
            }
        },
    },
    Rule {
        id: "forge-bookkeeping",
        what: "Forge's internal triggers (`Static$ True` cleanups with no game effect), statics that only give its AI a hint (`AddSVar$`), and deferred sticker sheets",
        apply: |_o, f, _c| {
            f.abilities.retain(|a| {
                !(a.kind == Kind::Triggered && a.raw.contains("static-trigger") && a.effects.is_empty())
                    && !(a.kind == Kind::Static && a.raw.contains("ai-hint"))
                    && a.keyword.as_deref() != Some("stickersheet")
            });
        },
    },
    Rule {
        id: "changeling-static",
        what: "Changeling (CR 702.73a): our keyword comes with its characteristic-defining static; Forge's keyword alone",
        apply: |o, _f, _c| {
            o.abilities
                .retain(|a| !(a.kind == Kind::Static && a.text.starts_with("Changeling")));
        },
    },
    Rule {
        id: "one-paragraph-abilities",
        what: "One Oracle paragraph we compile into several abilities of the same kind (\"gets -2/-0. It gets -6/-0 instead as long as ...\", \"enters with six counters. It escapes with twelve ... instead\"): Forge writes one",
        apply: |o, f, _c| {
            let count = |face: &Face, k: Kind| face.abilities.iter().filter(|a| a.kind == k).count();
            let excess: Vec<Kind> = [Kind::Static, Kind::Replacement]
                .into_iter()
                .filter(|k| count(o, *k) > count(f, *k))
                .collect();
            let mut out: Vec<Ability> = Vec::new();
            for a in o.abilities.drain(..) {
                match out.iter_mut().find(|b| {
                    excess.contains(&a.kind)
                        && b.kind == a.kind
                        && b.text == a.text
                        && b.keyword.is_none()
                        && matches!(a.kind, Kind::Static | Kind::Replacement)
                }) {
                    Some(b) => {
                        b.extend_extra(&a);
                        for e in a.effects {
                            if !b.effects.contains(&e) {
                                b.effects.push(e);
                            }
                        }
                        b.numbers.extend(a.numbers);
                        b.durations.extend(a.durations);
                        b.grants.extend(a.grants);
                        b.raw.extend(a.raw);
                        b.optional |= a.optional;
                        b.cost.extend(a.cost);
                    }
                    None => out.push(a),
                }
            }
            o.abilities = out;
        },
    },
    Rule {
        id: "choice-up-to",
        what: "\"You may choose/cast a card from among them\": our choice of up to one (`Sel::Choose { up_to }`), Forge's optional choice",
        apply: |o, f, _c| {
            if f.abilities.iter().any(|a| a.optional) {
                for a in &mut o.abilities {
                    if a.raw.contains("choose-up-to") {
                        a.optional = true;
                    }
                }
            }
        },
    },
    Rule {
        id: "self-trigger-controller",
        what: "\"When ~ dies, create/draw ...\": Forge names the player as the triggering card's controller (`TriggeredCardController`), which for a trigger on the source itself is the ability's controller (CR 603.3a); ours says you",
        apply: |_o, f, _c| {
            for a in &mut f.abilities {
                let own = a
                    .trigger
                    .as_deref()
                    .is_some_and(|t| canonical_trigger(t).ends_with(":self"));
                if !own {
                    continue;
                }
                a.players = a
                    .players
                    .iter()
                    .map(|x| x.replace("@trigger-card-controller", "@you"))
                    // Your own choice or payment isn't another player's.
                    .filter(|x| !matches!(x.as_str(), "unless@you" | "choose@you"))
                    .collect();
            }
        },
    },
    Rule {
        id: "implicit-chooser",
        what: "A player who sacrifices, discards, searches or exiles from their own zone chooses what (CR 701.21a, 701.9a, 701.23a): one side names that chooser explicitly (`choose@X`), the other leaves it implicit in the action (`sacrifice@X`)",
        apply: |o, f, _c| {
            for face in [o, f] {
                for a in &mut face.abilities {
                    let actors: BTreeSet<String> = a
                        .players
                        .iter()
                        .filter_map(|x| x.split_once('@'))
                        .filter(|(t, _)| {
                            !matches!(*t, "choose" | "unless" | "separate" | "choosepile")
                        })
                        .map(|(_, w)| some_player(w))
                        .collect();
                    a.players.retain(|x| match x.split_once('@') {
                        Some(("choose", w)) => !actors.contains(w),
                        _ => true,
                    });
                }
            }
        },
    },
    Rule {
        id: "hidden-zone-choice-other",
        what: "\"Its controller may search their library ...\": our optional action by that player (`unless@X`), Forge's hidden-zone search that player may fail to find (CR 701.23b) unless `Mandatory$`",
        apply: |o, f, _c| {
            let ours: BTreeSet<String> = o
                .abilities
                .iter()
                .flat_map(|a| a.players.iter())
                .filter_map(|x| x.strip_prefix("unless@"))
                .filter(|w| {
                    o.abilities
                        .iter()
                        .any(|a| a.players.contains(&format!("search@{w}")))
                })
                .map(str::to_string)
                .collect();
            for a in &mut f.abilities {
                if !a.raw.contains("hidden-optional") {
                    continue;
                }
                for w in &ours {
                    if a.players.contains(&format!("search@{w}")) {
                        a.players.insert(format!("unless@{w}"));
                    }
                }
            }
        },
    },
    Rule {
        id: "forge-self-move-zones",
        what: "A trigger or replacement on the object's own move from a zone other than the battlefield (\"When ~ is put into a graveyard from anywhere\", \"When you discard ~\", \"If ~ would be put into a graveyard from anywhere\"): ours states the zone it functions in (CR 113.6k, 603.6, 603.10), Forge derives it from the event",
        apply: |o, f, _c| {
            let self_move = |t: &str| {
                let c = canonical_trigger(t);
                c.ends_with(":self")
                    && (c.starts_with("zone:")
                        || c.starts_with("r:")
                        || c.starts_with("discard")
                        || c.starts_with("cycled"))
            };
            let forge_none: BTreeSet<String> = f
                .abilities
                .iter()
                .filter(|a| a.zone.is_none())
                .filter_map(|a| a.trigger.as_deref())
                .filter(|t| self_move(t))
                .map(canonical_trigger)
                .collect();
            for a in &mut o.abilities {
                let Some(t) = a.trigger.as_deref() else {
                    continue;
                };
                if self_move(t) && forge_none.contains(&canonical_trigger(t)) {
                    a.zone = None;
                }
            }
        },
    },
    Rule {
        id: "forge-cda-flag",
        what: "Forge marks statics that function in every zone (\"~ has flash as long as ...\", \"If this spell was kicked, it has split second\") `CharacteristicDefining$`; CR 604.3a's characteristic-defining abilities define colors, subtypes, power or toughness",
        apply: |_o, f, _c| {
            for a in &mut f.abilities {
                if a.cda
                    && !a
                        .effects
                        .iter()
                        .any(|e| matches!(e.as_str(), "pt" | "color" | "types"))
                {
                    a.cda = false;
                }
            }
        },
    },
    Rule {
        id: "trigger-player-family",
        what: "\"That player\" of a triggered ability: the triggering player, the triggering object's controller, the active player of \"each player's upkeep\" or the enchanted permanent's controller on that player's step; each engine names the same player one of these ways (Forge `TriggeredPlayer`/`TriggeredCardController`, ours `TriggerPlayer`/`ControllerAsTriggered`/`ActivePlayer`)",
        apply: |o, f, _c| {
            for face in [o, f] {
                for a in &mut face.abilities {
                    if a.kind != Kind::Triggered {
                        continue;
                    }
                    a.players = a
                        .players
                        .iter()
                        .map(|x| match x.split_once('@') {
                            Some((t, w))
                                if matches!(
                                    w,
                                    "trigger-controller"
                                        | "trigger-card-controller"
                                        | "trigger-owner"
                                        | "active"
                                        | "attached-controller"
                                ) =>
                            {
                                format!("{t}@trigger-player")
                            }
                            _ => x.clone(),
                        })
                        .collect();
                }
            }
        },
    },
];

/// Our `Restriction` variants → static tags.
pub fn our_restriction(r: &str) -> String {
    match r {
        "CantCast" | "CantActivate" | "CantPlayLands" | "CantPlayLandCards" => "cantcast".into(),
        "CantBeTargeted" | "PlayerCantBeTargeted" => "canttarget".into(),
        "DoesntUntap" | "DoesntUntapDuringUntapStepOf" => "doesntuntap".into(),
        "CantBeCountered" => "cantbecountered".into(),
        "CantGainLife" | "CantLoseLife" => "liferule".into(),
        r if r.contains("Attack")
            || r.contains("Block")
            || r.starts_with("Must")
            || r == "Goaded"
            || r == "MinBlockers"
            || r == "MaxBlockedBy"
            || r == "ExtraBlocks"
            || r == "CanBlockOnly" =>
        {
            "combatrule".into()
        }
        other => format!("ours:R:{other}"),
    }
}

// ---------------------------------------------------------------------------
// forge-compare-2: players, restrictions, tokens
// ---------------------------------------------------------------------------

/// Effect tags whose acting (or receiving) player is compared (`draw@each-opp`).
pub fn is_who_tag(t: &str) -> bool {
    matches!(
        t,
        "draw"
            | "discard"
            | "mill"
            | "gainlife"
            | "loselife"
            | "setlife"
            | "sacrifice"
            | "token"
            | "scry"
            | "surveil"
            | "search"
            | "extraturn"
            | "poison"
            | "playercounters"
            | "radiation"
            | "monarch"
            | "initiative"
            | "gaincontrol"
            | "wingame"
            | "losegame"
            | "skip"
    ) || t.starts_with("kwa:")
        && !matches!(
            t,
            "kwa:goad"
                | "kwa:detain"
                | "kwa:vote"
                | "kwa:adapt"
                | "kwa:monstrosity"
                // Forge's `Defined$` names the cards manifested or cloaked.
                | "kwa:manifest"
                | "kwa:cloak"
                // A permanent connives, explores, endures (its controller acts).
                | "kwa:connive"
                | "kwa:explore"
                | "kwa:endure"
        )
}

/// "An opponent chooses / may pay": one opponent, whichever way each engine writes it.
pub fn some_player(w: &str) -> String {
    match w {
        "each-opp" => "opp".into(),
        other => other.into(),
    }
}

/// The objects a selection names, as the owner/controller prefix of a player token.
fn sel_prefix(sel: Option<&Node>) -> &'static str {
    match sel.and_then(Node::variant) {
        Some((_, "Target" | "AllTargets")) => "target",
        Some((
            _,
            "TriggerObject" | "TriggerLki" | "TriggerOtherObject" | "TriggerObjects"
            | "TriggerSpell",
        )) => "trigger",
        Some((_, "AttachedTo" | "AttachedToThis" | "AttachedAsItLeft")) => "attached",
        Some((_, "This")) => "self",
        _ => "object",
    }
}

/// Our `PlayerRef` → a player token (`you`, `target`, `each-opp`, `target-controller`, ...).
pub fn our_player(w: &Node, iter: Option<&str>, you: Option<&str>) -> String {
    let Some((_, v)) = w.variant() else {
        return "?".into();
    };
    let p = w.payload();
    match v {
        "You" => you.unwrap_or("you").into(),
        "Owner" => "owner".into(),
        "EachOpponent" => "each-opp".into(),
        "EachPlayer" => "each-player".into(),
        "EachOtherPlayer" => "each-other".into(),
        "Target" => "target".into(),
        "ControllerOf" => match sel_prefix(p) {
            "self" => "you".into(),
            s => format!("{s}-controller"),
        },
        "ControllerAsTriggered" => "trigger-controller".into(),
        "OwnerOf" => match sel_prefix(p) {
            "self" => "owner".into(),
            s => format!("{s}-owner"),
        },
        "TriggerPlayer" | "TriggerPlayers" | "TriggerMover" => "trigger-player".into(),
        "ActivePlayer" | "AttackingPlayer" => "active".into(),
        "DefendingPlayer" => "defending".into(),
        "ChosenPlayer" | "Var" | "ChosenOpponent" => "chosen".into(),
        "Iterated" => iter.unwrap_or("iterated").into(),
        "Monarch" => "monarch".into(),
        "LinkedNoted" => "noted".into(),
        "Seat" => "seat".into(),
        "Player" => "fixed".into(),
        "Each" => match p.and_then(Node::variant) {
            Some((_, "Opponent")) => "each-opp".into(),
            Some((_, "Any")) => "each-player".into(),
            Some((_, "NotYou")) => "each-other".into(),
            Some((_, "You" | "Controller")) => "you".into(),
            _ => "each:filtered".into(),
        },
        other => format!("ours:{other}"),
    }
}

/// A Forge defined-player string (`You`, `Player.Opponent`, `TargetedController`, ...; `A &
/// B` lists several) → player tokens. `iter` is the player of an enclosing `RepeatEach`
/// (its `Remembered`).
pub fn forge_player(d: &str, iter: Option<&str>) -> Vec<String> {
    d.split(" & ")
        .flat_map(|d| {
            let one = forge_player_one(d, iter);
            one.split('&').map(str::to_string).collect::<Vec<_>>()
        })
        .collect()
}

fn forge_player_one(d: &str, iter: Option<&str>) -> String {
    let d = d.trim();
    let t = match d {
        "You" | "Activator" | "Player.You" | "Player.Activator" => "you",
        "Player" | "Player.Any" => "each-player",
        "Opponent" | "Player.Opponent" | "Opponents" => "each-opp",
        "Player.Other" | "Player.NotYou" | "Player.Other+NotYou" => "each-other",
        "TargetedAndYou" => return "target&you".into(),
        "Targeted" | "TargetedPlayer" | "ParentTarget" | "ThisTargetedPlayer" => "target",
        "TriggeredTarget" | "ReplacedPlayer" => "trigger-player",
        "TriggeredAttackingPlayer" => "active",
        "TargetedController"
        | "ParentTargetedController"
        | "TargetedCardController"
        | "ThisTargetedController" => "target-controller",
        "TargetedOwner" | "ParentTargetedOwner" | "TargetedCardOwner" => "target-owner",
        "TriggeredPlayer" | "TriggeredActivator" | "TriggeredCause" => "trigger-player",
        // The triggering card's controller: for a trigger on the source itself, the
        // ability's controller (see the `self-trigger-controller` rule).
        "TriggeredCardController" => "trigger-card-controller",
        "ImprintedController" | "RememberedController" => "object-controller",
        "ImprintedOwner" | "RememberedOwner" => "object-owner",
        "TargetedOrController" => "target-controller",
        "TriggeredDefendingPlayer" | "DefendingPlayer" => "defending",
        "ChosenPlayer" | "Player.Chosen" | "Player.IsChosen" => "chosen",
        "Remembered" | "Player.IsRemembered" | "RememberedPlayer" => {
            return iter.unwrap_or("chosen").to_string()
        }
        "ActivePlayer" | "Player.Active" => "active",
        "EnchantedController" | "EquippedController" | "AttachedController" => {
            "attached-controller"
        }
        "EnchantedOwner" | "EquippedOwner" => "attached-owner",
        "CardOwner" | "SelfOwner" => "owner",
        // "~'s controller": ours `ControllerOf(This)`, also read as `you`.
        "CardController" => "you",
        "Monarch" | "Player.Monarch" => "monarch",
        d if d.starts_with("Player.Opponent") || d.starts_with("Opponent") => "each-opp",
        d if d.starts_with("Triggered") && d.ends_with("Controller") => "trigger-controller",
        d if d.starts_with("Triggered") && d.ends_with("Owner") => "trigger-owner",
        d if d.starts_with("Player.") => "each:filtered",
        other => return format!("forge:{other}"),
    };
    t.to_string()
}

/// A created token: `token:P/T keywords [ability kinds]`.
pub fn token_token(pt: &str, kws: &BTreeSet<String>, mut kinds: BTreeSet<String>) -> String {
    // A power or toughness that isn't a number (X, a count, Forge's `*` defined by a
    // static or the effect) is `v`; no power and toughness at all likewise.
    let v = |x: &str| {
        if x.parse::<i64>().is_ok() {
            x.to_string()
        } else {
            "v".to_string()
        }
    };
    let pt = match pt.split_once('/') {
        Some((p, t)) => format!("{}/{}", v(p), v(t)),
        None => "v/v".into(),
    };
    // Keywords some engine expands into abilities of their own: changeling's
    // characteristic-defining static (CR 702.73a), vanishing's and fading's counters.
    if kws.contains("changeling") {
        kinds.remove("static");
    }
    if kws.contains("vanishing") || kws.contains("fading") {
        kinds.remove("replacement");
    }
    let mut s = format!("token:{pt}");
    if !kws.is_empty() {
        s.push(' ');
        s.push_str(&kws.iter().cloned().collect::<Vec<_>>().join(","));
    }
    if !kinds.is_empty() {
        s.push_str(&format!(
            " [{}]",
            kinds.into_iter().collect::<Vec<_>>().join(",")
        ));
    }
    s
}

/// Our `Restriction` variants → restriction tokens (`cant:block`, `must:attack`).
pub fn our_restriction_tokens(v: &str, _node: &Node) -> Vec<String> {
    let t = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    match v {
        "CantAttack" | "CantAttackPlayer" | "CantAttackPermanents" | "CantAttackPlayerAgain" => {
            t(&["cant:attack"])
        }
        "CantBlock" => t(&["cant:block"]),
        "CantAttackOrBlock" => t(&["cant:attack", "cant:block"]),
        "CantAttackAlone" | "CantAttackUnlessOthersAttack" => t(&["cant:attackalone"]),
        "CantBlockAlone" | "CantBlockUnlessOthersBlock" => t(&["cant:blockalone"]),
        "CantBeBlocked" => t(&["cant:beblocked"]),
        // "~ can't block creatures with power greater than ~'s": the blocker is this.
        "CantBeBlockedBy"
            if _node
                .payload()
                .and_then(|p| p.field("blocker"))
                .is_some_and(super::ours::filter_is_self) =>
        {
            t(&["cant:block"])
        }
        "CanBlockOnly" => t(&["cant:block"]),
        "CantBeBlockedBy" | "MinBlockers" | "MaxBlockedBy" => t(&["cant:beblockedby"]),
        "MustAttack" | "MustAttackPlayer" | "MustAttackObject" | "PlayerMustAttack" => {
            t(&["must:attack"])
        }
        "MustBlock" | "MustBlockAttacker" => t(&["must:block"]),
        "MustBeBlocked" | "MustBeBlockedByAll" | "MustBeBlockedBy" => t(&["must:beblocked"]),
        // Goad is a keyword action (CR 701.15), compared as an effect.
        "Goaded" => vec![],
        "CantBeTargeted" | "PlayerCantBeTargeted" => t(&["cant:betargeted"]),
        "CantCast" | "MaxSpellsPerTurn" | "MaxSpellsOfKindPerTurn" | "SorcerySpeedOnly" => {
            t(&["cant:cast"])
        }
        "CantActivate" => t(&["cant:activate"]),
        "CantBeCountered" => t(&["cant:becountered"]),
        "CantBeCopied" => t(&["cant:becopied"]),
        "DoesntUntap" | "DoesntUntapDuringUntapStepOf" => t(&["cant:untap"]),
        "MaxUntaps" => t(&["untaplimit"]),
        "CantGainLife" => t(&["cant:gainlife"]),
        "CantLoseLife" => t(&["cant:loselife"]),
        "CantLoseGame" => t(&["cant:losegame"]),
        "CantWinGame" => t(&["cant:wingame"]),
        "CantBeSacrificed" | "CantCauseSacrifice" => t(&["cant:besacrificed"]),
        "CantBeRegenerated" => t(&["cant:beregenerated"]),
        "DamageCantBePrevented"
        | "SourceDamageCantBePrevented"
        | "DamageToCantBePreventedOrRedirected"
        | "SourceDamageToCantBePreventedOrRedirected"
        | "CombatDamageCantBePrevented" => t(&["cant:prevent"]),
        "CantTransform" => t(&["cant:transform"]),
        "CantTurnFaceUp" => t(&["cant:turnfaceup"]),
        "CantSearch" => t(&["cant:search"]),
        "CantPlayLands" | "CantPlayLandCards" => t(&["cant:playland"]),
        "CantEnterBattlefield" | "CantEnter" | "CantEnterFrom" => t(&["cant:enter"]),
        "MaxDrawsPerTurn" => t(&["cant:draw"]),
        "AttackCost" => t(&["attackcost"]),
        "BlockCost" | "BlockCostAgainst" => t(&["blockcost"]),
        "CantPayToCastOrActivate" => t(&["cant:pay"]),
        // "can't become untapped", "can't be enchanted", "can't phase in", ...
        "CantBe" => match _node
            .payload()
            .and_then(|p| p.field("action"))
            .and_then(Node::variant)
            .map(|(_, a)| a)
        {
            Some("Untapped") => t(&["cant:untap"]),
            Some("PhasedIn" | "PhasedOut") => t(&["cant:phase"]),
            Some("Equipped" | "EnchantedByOtherAuras" | "Enchanted" | "NewlyEnchanted") => {
                t(&["cant:attach"])
            }
            Some("ControlGainedByOthers") => t(&["cant:gaincontrol"]),
            Some(a) => vec![format!("cant:ours:{a}")],
            None => vec![],
        },
        "AttackOnlyAlone" => t(&["cant:attackalone"]),
        _ => vec![],
    }
}

/// A Forge static mode (with its parameters) → restriction tokens.
pub fn forge_restriction_static(mode: &str, p: &super::forge::P) -> Vec<String> {
    let t = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let is_self = |k: &str| {
        p.get(k).is_some_and(|v| {
            v.split(',')
                .any(|a| a.split(['.', '+']).any(|q| q == "Self"))
        })
    };
    match mode {
        "CantAttack" => t(&["cant:attack"]),
        "CantBlock" => t(&["cant:block"]),
        "CantAttackUnless" if p.has("Cost") => t(&["attackcost"]),
        "CantAttackUnless" => t(&["cant:attack"]),
        "CantBlockUnless" if p.has("Cost") => t(&["blockcost"]),
        "CantBlockUnless" => t(&["cant:block"]),
        "CantBlockBy" => {
            if p.has("ValidBlocker") && (is_self("ValidBlocker") || !p.has("ValidAttacker")) {
                t(&["cant:block"])
            } else if p.has("ValidBlocker") {
                t(&["cant:beblockedby"])
            } else {
                t(&["cant:beblocked"])
            }
        }
        "MinMaxBlocker" => t(&["cant:beblockedby"]),
        "MustAttack" | "PlayerMustAttack" => t(&["must:attack"]),
        "MustBlock" => t(&["must:block"]),
        "CantBeCast" | "CantPlay" => t(&["cant:cast"]),
        "CantBeActivated" => t(&["cant:activate"]),
        "CantTarget" => t(&["cant:betargeted"]),
        "CantGainLife" => t(&["cant:gainlife"]),
        "CantLoseLife" => t(&["cant:loselife"]),
        "CantChangeLife" => t(&["cant:gainlife", "cant:loselife"]),
        "CantPreventDamage" => t(&["cant:prevent"]),
        "CantRegenerate" => t(&["cant:beregenerated"]),
        "CantPlayLand" => t(&["cant:playland"]),
        "CantSacrifice" => t(&["cant:besacrificed"]),
        "CantPutCounter" => t(&["cant:counters"]),
        "CantDraw" => t(&["cant:draw"]),
        "CantAttach" => t(&["cant:attach"]),
        "CantTransform" => t(&["cant:transform"]),
        "CantBeCopied" => t(&["cant:becopied"]),
        "CantGainControl" => t(&["cant:gaincontrol"]),
        "CantExile" => t(&["cant:beexiled"]),
        "CantDiscard" => t(&["cant:discard"]),
        "CantPayLife" => t(&["cant:paylife"]),
        "CantPhaseIn" | "CantPhaseOut" => t(&["cant:phase"]),
        m if m.starts_with("Cant") => vec![format!("forge:{m}")],
        _ => vec![],
    }
}

/// Restriction tokens of a text keyword (Forge's hidden keywords, "CARDNAME can't block.").
pub fn text_restrictions(text: &str) -> Vec<String> {
    let s = text.to_lowercase();
    let mut out = Vec::new();
    let mut push = |t: &str| out.push(t.to_string());
    if s.contains("can't attack or block alone") {
        push("cant:attackalone");
        push("cant:blockalone");
    } else if s.contains("can't attack or block") {
        push("cant:attack");
        push("cant:block");
    } else {
        if s.contains("can't attack alone") {
            push("cant:attackalone");
        } else if s.contains("can't attack") {
            push("cant:attack");
        }
        if s.contains("can't block alone") {
            push("cant:blockalone");
        } else if s.contains("can't block") {
            push("cant:block");
        }
    }
    if s.contains("can't be blocked by") || s.contains("can't be blocked except") {
        push("cant:beblockedby");
    } else if s.contains("can't be blocked") {
        push("cant:beblocked");
    }
    for (pat, t) in [
        ("can't be countered", "cant:becountered"),
        ("can't be the target", "cant:betargeted"),
        ("doesn't untap", "cant:untap"),
        ("don't untap", "cant:untap"),
        ("can't be regenerated", "cant:beregenerated"),
        ("can't be prevented", "cant:prevent"),
        ("can't transform", "cant:transform"),
        ("can't gain life", "cant:gainlife"),
        ("can't lose life", "cant:loselife"),
        ("can't lose the game", "cant:losegame"),
        ("can't win the game", "cant:wingame"),
        ("can't be sacrificed", "cant:besacrificed"),
        ("attacks each combat if able", "must:attack"),
        ("attack each combat if able", "must:attack"),
        ("blocks each combat if able", "must:block"),
        ("must be blocked", "must:beblocked"),
        ("able to block", "must:beblocked"),
        ("can't cast", "cant:cast"),
        ("can't play lands", "cant:playland"),
        ("can't have counters", "cant:counters"),
        ("can't be enchanted", "cant:attach"),
        ("can't be equipped", "cant:attach"),
        ("can't be turned face up", "cant:turnfaceup"),
        ("can't become untapped", "cant:untap"),
        ("can't phase", "cant:phase"),
    ] {
        if s.contains(pat) {
            push(t);
        }
    }
    out.sort();
    out.dedup();
    out
}
