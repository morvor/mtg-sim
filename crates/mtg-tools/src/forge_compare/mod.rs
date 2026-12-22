//! `forge-compare --forge PATH [--card NAME] [--report OUT.tsv] [--summary] [--dump]
//! [--raw] [--without RULE,..] [--examples CLASS[:N]] [--tier TIER]`: the static
//! card-by-card comparison with Forge (item forge-compare-1).
//!
//! Forge (GPL-3.0) is never copied into this repository: its card scripts are read at run
//! time from the checkout given with `--forge` (the repository root, or its
//! `forge-gui/res/cardsfolder`). Each card both engines have is reduced on both sides to a
//! neutral summary ([`summary`]): per face, per ability its kind, cost parts, trigger
//! event, targets, effect kinds, numbers, durations, optionality and granted keywords.
//! Abilities are aligned ([`diff::align`]) and diffed field by field. The vocabulary
//! translation and the representation rules are in [`mapping`]; each rule's share of the
//! raw differences is measured by switching it off.
//!
//! * `--card NAME`: only that card (with `--dump`, print both summaries).
//! * `--report PATH`: the remaining differences as TSV (default `target/forge-compare.tsv`).
//! * `--summary`: counts per field class, ability kind and tier; matching; rule absorption.
//! * `--raw`: no representation rules.
//! * `--without RULE[,RULE..]`: switch off the named representation rules (repeatable), so
//!   the report lists the differences they absorb.
//! * `--examples CLASS[:N]`: print N (default 20) remaining differences of a class.
//! * `--tier TIER`: only cards of that tier (unsupported, compiled, round-trip, verified).

pub mod diff;
pub mod forge;
pub mod mapping;
pub mod ours;
pub mod summary;
pub mod tree;

use mtg_engine::card::CardDef;
use mtg_engine::card_tiers::TierTable;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use summary::Face;

struct Opts {
    forge: Option<PathBuf>,
    card: Option<String>,
    report: PathBuf,
    summary: bool,
    dump: bool,
    raw: bool,
    without: Vec<String>,
    examples: Vec<(String, usize)>,
    tier: Option<String>,
}

fn parse(args: &[String]) -> Opts {
    let mut o = Opts {
        forge: None,
        card: None,
        report: super::repo_root().join("target/forge-compare.tsv"),
        summary: false,
        dump: false,
        raw: false,
        without: vec![],
        examples: vec![],
        tier: None,
    };
    let mut i = 0;
    while i < args.len() {
        let next = |i: &mut usize| -> String {
            *i += 1;
            args.get(*i).cloned().unwrap_or_default()
        };
        match args[i].as_str() {
            "--forge" => o.forge = Some(PathBuf::from(next(&mut i))),
            "--card" => o.card = Some(next(&mut i).to_lowercase()),
            "--report" => o.report = PathBuf::from(next(&mut i)),
            "--summary" => o.summary = true,
            "--dump" => o.dump = true,
            "--raw" => o.raw = true,
            "--without" => o
                .without
                .extend(next(&mut i).split(',').map(|r| r.trim().to_string())),
            "--tier" => o.tier = Some(next(&mut i)),
            "--examples" => {
                let v = next(&mut i);
                let (c, n) = match v.split_once(':') {
                    Some((c, n)) => (c.to_string(), n.parse().unwrap_or(20)),
                    None => (v, 20),
                };
                o.examples.push((c, n));
            }
            other => {
                eprintln!("forge-compare: unknown argument {other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    o
}

/// One card face both engines have, summarized on both sides.
struct Pair {
    card: String,
    tier: String,
    info: mapping::CardInfo,
    ours: Face,
    forge: Face,
    forge_mode: Option<String>,
}

pub fn run(args: &[String]) {
    let o = parse(args);
    if let Some(bad) = o
        .without
        .iter()
        .find(|w| !mapping::RULES.iter().any(|r| r.id == w.as_str()))
    {
        eprintln!("forge-compare: unknown rule {bad} (see `--summary` for the rule ids)");
        std::process::exit(2);
    }
    let Some(forge_path) = o.forge.clone() else {
        eprintln!("usage: mtg-tools forge-compare --forge <forge checkout> [--card NAME] [--report OUT.tsv] [--summary] [--dump] [--raw] [--without RULE,..] [--examples CLASS[:N]] [--tier TIER]");
        std::process::exit(2);
    };
    let t0 = std::time::Instant::now();
    let forge_cards = match forge::load_all(&forge_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("forge-compare: {e}");
            std::process::exit(1);
        }
    };
    forge::load_tokens(&forge_path);
    let tiers = TierTable::global();
    let mut pairs: Vec<Pair> = Vec::new();
    let mut ours_total = 0usize;
    let mut only_ours: Vec<String> = Vec::new();
    let mut face_mismatch: Vec<String> = Vec::new();
    let mut per_tier_cards: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut matched_forge: std::collections::HashSet<String> = Default::default();
    let mut seen = std::collections::HashSet::new();
    for c in mtg_data::cards().iter() {
        if !crate::roundtrip::counted(c) {
            continue;
        }
        if !seen.insert(c.name.to_lowercase()) {
            continue;
        }
        if let Some(n) = &o.card {
            if c.name.to_lowercase() != *n && !c.name.to_lowercase().split(" // ").any(|f| f == n) {
                continue;
            }
        }
        let tier = tiers
            .recorded(&c.name)
            .map(|t| t.tier.name().to_string())
            .unwrap_or_else(|| "unlisted".into());
        if o.tier.as_ref().is_some_and(|t| *t != tier) {
            continue;
        }
        ours_total += 1;
        let def = CardDef::from_scryfall(c);
        let front = def.faces[0].chars.name.to_lowercase();
        let Some(fc) = forge_cards
            .get(&front)
            .or_else(|| forge_cards.get(&def.name.to_lowercase()))
        else {
            only_ours.push(def.name.to_string());
            per_tier_cards.entry(tier).or_default().1 += 1;
            continue;
        };
        matched_forge.insert(front.clone());
        per_tier_cards.entry(tier.clone()).or_default().0 += 1;
        let our_faces = ours::summarize(&def);
        let mut any = false;
        for (k, of) in our_faces.into_iter().enumerate() {
            let ff = fc
                .faces
                .iter()
                .find(|f| f.name.eq_ignore_ascii_case(&of.name))
                .or_else(|| fc.faces.get(k));
            let Some(ff) = ff else {
                face_mismatch.push(format!("{} / {}", def.name, of.name));
                continue;
            };
            any = true;
            let info = mapping::CardInfo {
                type_line: ff.types.clone(),
            };
            pairs.push(Pair {
                card: def.name.to_string(),
                tier: tier.clone(),
                info,
                ours: of,
                forge: forge::summarize_face(ff),
                forge_mode: fc.mode.clone(),
            });
        }
        if !any {
            face_mismatch.push(def.name.to_string());
        }
    }
    let load_time = t0.elapsed();

    if o.dump {
        for p in &pairs {
            println!("== {} ({}) ==", p.card, p.tier);
            if let Some(m) = &p.forge_mode {
                println!(" forge layout: {m}");
            }
            println!(" ours:\n{}", summary::dump(&p.ours));
            println!(" forge:\n{}", summary::dump(&p.forge));
            let (mut oc, mut fc) = (p.ours.clone(), p.forge.clone());
            for (r, on) in mapping::RULES.iter().zip(rules_on(&o)) {
                if on {
                    (r.apply)(&mut oc, &mut fc, &p.info);
                }
            }
            let mut d = Vec::new();
            diff::diff_faces(&oc, &fc, &mut d);
            for x in &d {
                println!(
                    " DIFF {} [{}] {}: ours {} | forge {}",
                    x.face, x.ability, x.class, x.ours, x.forge
                );
            }
        }
        return;
    }

    let enabled_all = rules_on(&o);
    let diffs = run_diffs(&pairs, &enabled_all);
    write_report(&o.report, &diffs);
    println!(
        "forge-compare: {} Forge scripts; {} of our cards ({} matched by name, {} not in Forge); {} faces compared; {} differences remaining -> {} ({:.1}s)",
        forge_cards.len(),
        ours_total,
        ours_total - only_ours.len(),
        only_ours.len(),
        pairs.len(),
        diffs.len(),
        o.report.display(),
        load_time.as_secs_f64()
    );
    for (class, n) in &o.examples {
        println!("\n## examples: {class}");
        for (card, tier, d) in diffs.iter().filter(|(_, _, d)| d.class == class).take(*n) {
            println!(
                "- {card} ({tier}) / {} [{}]: ours {} | forge {}\n    ours: {}\n    forge: {}",
                d.face, d.ability, d.ours, d.forge, d.our_text, d.forge_text
            );
        }
    }
    if !o.summary {
        return;
    }
    if !only_ours.is_empty() {
        only_ours.sort();
        println!("\nOur cards with no Forge script: {}", only_ours.join("; "));
    }
    let raw = run_diffs(&pairs, &vec![false; mapping::RULES.len()]);
    println!("\n# Summary\n");
    println!("Forge card scripts: {}", forge_cards.len());
    println!(
        "Our cards (paper, legal somewhere{}): {ours_total}",
        o.tier
            .as_ref()
            .map(|t| format!(", tier {t}"))
            .unwrap_or_default()
    );
    println!(
        "Matched by name: {}; only ours: {}; Forge-only scripts: {}",
        ours_total - only_ours.len(),
        only_ours.len(),
        forge_cards.len() - matched_forge.len()
    );
    println!(
        "Faces compared: {}; faces with no Forge counterpart: {}",
        pairs.len(),
        face_mismatch.len()
    );
    println!("\n| tier | cards matched | not in Forge | differing cards | differences |\n|---|---|---|---|---|");
    let mut by_tier_diff: BTreeMap<&str, (std::collections::HashSet<&str>, usize)> =
        BTreeMap::new();
    for (card, tier, _) in &diffs {
        let e = by_tier_diff.entry(tier.as_str()).or_default();
        e.0.insert(card.as_str());
        e.1 += 1;
    }
    for (t, (m, n)) in &per_tier_cards {
        let (dc, dn) = by_tier_diff
            .get(t.as_str())
            .map(|(s, n)| (s.len(), *n))
            .unwrap_or((0, 0));
        println!("| {t} | {m} | {n} | {dc} | {dn} |");
    }
    let differing: std::collections::HashSet<&str> =
        diffs.iter().map(|(c, _, _)| c.as_str()).collect();
    println!(
        "\nCards with no difference: {} of {}",
        (ours_total - only_ours.len()).saturating_sub(differing.len()),
        ours_total - only_ours.len()
    );
    println!(
        "\nRaw differences (no representation rules): {}\nRemaining (all rules): {}\nAbsorbed: {} ({:.1}% of raw)",
        raw.len(),
        diffs.len(),
        raw.len().saturating_sub(diffs.len()),
        100.0 * (raw.len().saturating_sub(diffs.len())) as f64 / raw.len().max(1) as f64
    );
    println!("\n| field class | raw | remaining |\n|---|---|---|");
    let count =
        |v: &[(String, String, diff::Diff)], c: &str| v.iter().filter(|x| x.2.class == c).count();
    for c in diff::CLASSES {
        println!("| {c} | {} | {} |", count(&raw, c), count(&diffs, c));
    }
    println!("\n| ability kind | remaining |\n|---|---|");
    let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, _, d) in &diffs {
        *by_kind.entry(d.kind.name()).or_default() += 1;
    }
    for (k, n) in by_kind {
        println!("| {k} | {n} |");
    }
    println!(
        "\n| class × kind | {} |\n|---|{}",
        KINDS.join(" | "),
        "---|".repeat(KINDS.len())
    );
    for c in diff::CLASSES {
        let row: Vec<String> = KINDS
            .iter()
            .map(|k| {
                diffs
                    .iter()
                    .filter(|x| x.2.class == *c && x.2.kind.name() == *k)
                    .count()
                    .to_string()
            })
            .collect();
        println!("| {c} | {} |", row.join(" | "));
    }
    if !o.raw {
        println!(
            "\n| rule | absorbed (differences that reappear without it) | what |\n|---|---|---|"
        );
        for (i, r) in mapping::RULES.iter().enumerate() {
            let mut en = enabled_all.clone();
            en[i] = false;
            let n = run_diffs(&pairs, &en).len();
            println!(
                "| {} | {} | {} |",
                r.id,
                n.saturating_sub(diffs.len()),
                r.what
            );
        }
    }
    println!("\n## Most frequent remaining differences (class: ours | forge)\n");
    let mut freq: HashMap<String, usize> = HashMap::new();
    for (_, _, d) in &diffs {
        *freq
            .entry(format!(
                "{} [{}]: {} | {}",
                d.class,
                d.kind.name(),
                d.ours,
                d.forge
            ))
            .or_default() += 1;
    }
    let mut freq: Vec<_> = freq.into_iter().collect();
    freq.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (k, n) in freq.iter().take(60) {
        println!("{n:6}  {k}");
    }
}

/// Which representation rules are on: all but `--without`'s, none with `--raw`.
fn rules_on(o: &Opts) -> Vec<bool> {
    mapping::RULES
        .iter()
        .map(|r| !o.raw && !o.without.iter().any(|w| w == r.id))
        .collect()
}

const KINDS: &[&str] = &[
    "spell",
    "activated",
    "mana",
    "loyalty",
    "triggered",
    "static",
    "replacement",
    "keyword",
];

fn run_diffs(pairs: &[Pair], enabled: &[bool]) -> Vec<(String, String, diff::Diff)> {
    let mut out = Vec::new();
    let mut d = Vec::new();
    for p in pairs {
        let (mut oc, mut fc) = (p.ours.clone(), p.forge.clone());
        for (r, on) in mapping::RULES.iter().zip(enabled) {
            if *on {
                (r.apply)(&mut oc, &mut fc, &p.info);
            }
        }
        d.clear();
        diff::diff_faces(&oc, &fc, &mut d);
        for x in d.drain(..) {
            out.push((p.card.clone(), p.tier.clone(), x));
        }
    }
    out
}

fn write_report(path: &std::path::Path, diffs: &[(String, String, diff::Diff)]) {
    let mut s =
        String::from("card\ttier\tface\tability\tkind\tclass\tours\tforge\tour_text\tforge_text\n");
    let clean = |t: &str| t.replace(['\t', '\n'], " ");
    for (card, tier, d) in diffs {
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            card,
            tier,
            d.face,
            d.ability,
            d.kind.name(),
            d.class,
            clean(&d.ours),
            clean(&d.forge),
            clean(&d.our_text),
            clean(&d.forge_text)
        ));
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(path, s) {
        eprintln!("forge-compare: can't write {}: {e}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up card in the script format (not a Forge script): a spell with a sub-ability
    /// and a triggered ability whose execute SVar has a cost of its own.
    const SCRIPT: &str = "Name:Test Card\nManaCost:1 R\nTypes:Creature Test\nPT:2/2\n\
        T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigA | TriggerDescription$ test\n\
        SVar:TrigA:AB$ Draw | Cost$ Discard<1/Card> | NumCards$ 2\n\
        A:AB$ DealDamage | Cost$ 2 R T | ValidTgts$ Creature,Planeswalker | NumDmg$ 3 | SubAbility$ DBPump\n\
        SVar:DBPump:DB$ Pump | Defined$ Self | NumAtt$ +1\n";

    #[test]
    fn forge_script_summary() {
        let card = forge::parse(SCRIPT, PathBuf::from("test.txt"));
        assert_eq!(card.faces[0].name, "Test Card");
        let f = forge::summarize_face(&card.faces[0]);
        let a = f
            .abilities
            .iter()
            .find(|a| a.kind == summary::Kind::Activated)
            .unwrap();
        assert!(a.cost.contains("tap"));
        assert!(a.cost.contains("mana:{2}{R}"));
        assert_eq!(a.targets, vec!["creature/planeswalker[1..1]".to_string()]);
        assert_eq!(a.effects, vec!["damage".to_string(), "modify".to_string()]);
        assert!(a.numbers.contains("3"));
        assert!(a.durations.contains("forge:default"));
        let t = f
            .abilities
            .iter()
            .find(|a| a.kind == summary::Kind::Triggered)
            .unwrap();
        assert_eq!(
            mapping::canonical_trigger(t.trigger.as_deref().unwrap()),
            "etb:self"
        );
        // A sub-ability with its own cost is an optional payment.
        assert!(t.optional);
        assert!(t.raw.contains("paycost:discard#1 card"));
    }

    #[test]
    fn ours_summary_of_a_real_card() {
        let def = mtg_engine::card::card("Lightning Bolt");
        let faces = ours::summarize(&def);
        let a = &faces[0].abilities[0];
        assert_eq!(a.kind, summary::Kind::Spell);
        assert_eq!(a.targets, vec!["any[1..1]".to_string()]);
        assert_eq!(a.effects, vec!["damage".to_string()]);
        assert!(a.numbers.contains("3"));
    }

    /// A made-up script (not a Forge script): a sub-ability whose cost is paid if able
    /// (`Mandatory`), and an `EndOfTurn` line that only holds a delayed sacrifice.
    #[test]
    fn forge_mandatory_costs_and_end_of_turn_holders() {
        let script = "Name:Test Two\nManaCost:2\nTypes:Artifact\n\
            T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | Execute$ TrigA | TriggerDescription$ test\n\
            SVar:TrigA:AB$ Draw | Cost$ Mandatory Sac<1/CARDNAME> | NumCards$ 2 | SubAbility$ DBHold\n\
            SVar:DBHold:DB$ EndOfTurn | Defined$ Self | AtEOT$ Sacrifice\n";
        let card = forge::parse(script, PathBuf::from("test.txt"));
        let f = forge::summarize_face(&card.faces[0]);
        let t = &f.abilities[0];
        assert_eq!(t.kind, summary::Kind::Triggered);
        assert!(!t.optional);
        assert!(t.raw.contains("paycost:sac:self"));
        assert!(!t.raw.iter().any(|r| r.contains("Mandatory")));
        assert!(t.effects.iter().any(|e| e == "delayed"));
        assert!(!t.effects.iter().any(|e| e == "endturn"));
    }

    #[test]
    fn ours_nested_replacement_actions_batched_attacks_and_energy() {
        let card = |n: &str| ours::summarize(&mtg_engine::card::card(n));
        // "If a creature an opponent controls would die, exile it instead. When you do, ...":
        // the exile is nested in the replacement's `Then`.
        let faces = card("Head of the Hunt");
        let r = faces[0]
            .abilities
            .iter()
            .find(|a| a.kind == summary::Kind::Replacement)
            .unwrap();
        assert!(r.effects.iter().any(|e| e == "exile"));
        // "Whenever one or more creatures you control attack": once per declaration.
        let faces = card("Angelic Guardian");
        let t = faces[0]
            .abilities
            .iter()
            .find(|a| a.kind == summary::Kind::Triggered)
            .unwrap();
        assert_eq!(
            mapping::canonical_trigger(t.trigger.as_deref().unwrap()),
            "attackwith"
        );
        // "{T}, Pay {E}: Add one mana of any color."
        let faces = card("Aether Hub");
        assert!(faces[0]
            .abilities
            .iter()
            .any(|a| a.cost.contains("energy#1")));
    }

    /// A made-up script (not a Forge script) exercising the fields forge-compare-2 added:
    /// cost amounts, players, lost keywords, `AtEOT$` variants, Forecast and extra
    /// activation zones.
    #[test]
    fn forge_compare_2_fields_from_a_script() {
        let script = "Name:Test Three\nManaCost:2 B\nTypes:Creature Test\nPT:2/2\n\
            A:AB$ Draw | Cost$ 1 Sac<2/Creature> PayLife<3> SubCounter<1/P1P1> | Defined$ Player.Opponent | SpellDescription$ a\n\
            A:AB$ Debuff | Cost$ T | ValidTgts$ Creature | Keywords$ Flying | SubAbility$ DBTok | SpellDescription$ b\n\
            SVar:DBTok:DB$ Token | TokenScript$ none_such | TokenOwner$ TargetedController | AtEOT$ SacrificeCombat\n\
            A:AB$ Pump | Cost$ 1 Reveal<1/CARDNAME> | Forecast$ True | Defined$ Self | NumAtt$ +1 | SpellDescription$ c\n\
            A:AB$ ChangeZone | Cost$ 2 | Origin$ Graveyard,Exile | Destination$ Battlefield | ActivationZone$ Graveyard | AdditionalActivationZone$ Exile | SpellDescription$ d\n\
            A:AB$ ChooseCard | Cost$ 3 | Chooser$ Opponent | Choices$ Creature | UnlessCost$ 2 | SpellDescription$ e\n";
        let card = forge::parse(script, PathBuf::from("test.txt"));
        let f = forge::summarize_face(&card.faces[0]);
        let a = |d: &str| {
            f.abilities
                .iter()
                .find(|a| a.text.ends_with(&format!(":{d}")))
                .unwrap_or_else(|| panic!("no ability {d}"))
        };
        let draw = a("a");
        assert!(draw.cost.contains("sac#2 creature"));
        assert!(draw.cost.contains("life#3"));
        assert!(draw.cost.contains("counters-#1 p1p1"));
        assert!(draw.players.contains("draw@each-opp"));
        let debuff = a("b");
        assert!(debuff.loses.contains("flying"));
        assert!(!debuff.grants.contains("flying"));
        assert!(debuff.players.contains("token@target-controller"));
        // "Sacrifice it at end of combat": a sacrifice in a delayed trigger at end of combat.
        assert!(debuff.effects.iter().any(|e| e == "sacrifice"));
        assert!(debuff.created_triggers.contains("delayed:endcombat"));
        assert_eq!(a("c").zone.as_deref(), Some("hand"));
        assert_eq!(a("d").zone.as_deref(), Some("graveyardorexile"));
        let choose = a("e");
        assert!(choose.players.contains("choose@opp"));
        // `UnlessPayer$` defaults to the targeted object's controller.
        assert!(choose.players.contains("unless@target-controller"));
    }

    /// "Spells you control can't be countered" is a permanent's ability (battlefield); only
    /// "This spell can't be countered" functions on the stack.
    #[test]
    fn cant_be_countered_functions_on_the_stack_only_for_the_spell_itself() {
        let script = "Name:Test Four\nManaCost:2 G\nTypes:Creature Test\nPT:2/2\n\
            R:Event$ Counter | ValidCard$ Card.Self | ValidSA$ Spell | Layer$ CantHappen | Description$ x\n\
            R:Event$ Counter | ValidCard$ Creature.YouCtrl | ValidSA$ Spell | Layer$ CantHappen | Description$ y\n";
        let card = forge::parse(script, PathBuf::from("test.txt"));
        let mut f = forge::summarize_face(&card.faces[0]);
        let mut o = summary::Face {
            name: f.name.clone(),
            abilities: vec![],
        };
        let rule = mapping::RULES
            .iter()
            .find(|r| r.id == "forge-cant-happen-replacements")
            .unwrap();
        (rule.apply)(
            &mut o,
            &mut f,
            &mapping::CardInfo {
                type_line: String::new(),
            },
        );
        let zone = |d: &str| {
            f.abilities
                .iter()
                .find(|a| a.text.ends_with(d))
                .unwrap()
                .zone
                .clone()
        };
        assert_eq!(
            zone(":x").as_deref().or(zone("x").as_deref()),
            Some("stack")
        );
        assert_eq!(zone("y"), None);
        assert!(f
            .abilities
            .iter()
            .all(|a| a.restrictions.contains("cant:becountered")));
    }

    /// Odd input to the new helpers: no panics, and the usual spellings agree.
    #[test]
    fn forge_compare_2_helpers_take_odd_input() {
        assert_eq!(mapping::counter_kind("+1/+1"), "p1p1");
        assert_eq!(mapping::counter_kind("P1P1"), "p1p1");
        assert_eq!(mapping::counter_kind("-0/-1"), "m0m1");
        for odd in ["", "/", "+/", "/-", "é/ü", "+1/", " ", "LOYALTY"] {
            let _ = mapping::counter_kind(odd);
        }
        assert_eq!(mapping::forge_amount(""), "1");
        assert_eq!(mapping::forge_amount("XChoice"), "X");
        assert_eq!(mapping::forge_amount("SVarName"), "var");
        assert_eq!(forge::forge_zone("Graveyard,Exile"), "graveyardorexile");
        assert_eq!(forge::forge_zone("All"), "anywhere");
        assert_eq!(forge::forge_zone(""), "");
        assert_eq!(mapping::forge_player("", None), vec!["forge:".to_string()]);
        assert_eq!(
            mapping::forge_player("TargetedAndYou", None),
            vec!["target".to_string(), "you".to_string()]
        );
        assert_eq!(
            mapping::forge_player("Remembered", Some("each-opp")),
            vec!["each-opp".to_string()]
        );
        let none = std::collections::BTreeSet::new;
        assert_eq!(mapping::token_token("", &none(), none()), "token:v/v");
        assert_eq!(mapping::token_token("*/3", &none(), none()), "token:v/3");
        // Cost parts with odd arguments (`Sac<>`, `PayLife<>`, an unknown head).
        for (head, n, what) in [
            ("Sac", "", ""),
            ("PayLife", "", ""),
            ("SubCounter", "1", ""),
            ("Nope", "", ""),
        ] {
            let _ = mapping::forge_cost_part(head, n, what);
        }
        // Token scripts from a folder that doesn't exist: none loaded.
        assert_eq!(forge::load_tokens(&PathBuf::from("/nonexistent/forge")), 0);
    }

    #[test]
    fn ours_forge_compare_2_fields_of_real_cards() {
        let card = |n: &str| ours::summarize(&mtg_engine::card::card(n));
        // "Whenever ~ attacks, target creature defending player controls gets -2/-0 and
        // loses flying until your next turn.": a lost keyword, not a granted one.
        let faces = card("Fear of Falling");
        let t = faces[0]
            .abilities
            .iter()
            .find(|a| a.kind == summary::Kind::Triggered)
            .unwrap();
        assert!(t.loses.contains("flying"));
        assert!(!t.grants.contains("flying"));
        // "Each opponent loses 1 life and you gain 1 life" (`AsPlayer`: "you" is that
        // opponent).
        let faces = card("Postmortem Professor");
        assert!(
            faces[0]
                .abilities
                .iter()
                .any(|a| a.players.contains("loselife@each-opp")
                    && a.players.contains("gainlife@you"))
        );
        // "Sacrifice a creature: Add {C}{C}."
        let faces = card("Ashnod's Altar");
        assert!(faces[0]
            .abilities
            .iter()
            .any(|a| a.cost.contains("sac#1 creature")));
        // "Create two 1/1 white Kor Soldier creature tokens."
        let faces = card("Raise the Alarm");
        assert!(faces[0].abilities[0].tokens.contains("token:1/1"));
        // An activated ability that exiles the card from the graveyard (CR 113.6m).
        let faces = card("Say Its Name");
        assert!(faces[0]
            .abilities
            .iter()
            .any(|a| a.kind == summary::Kind::Activated && a.zone.as_deref() == Some("graveyard")));
    }

    #[test]
    fn identical_summaries_have_no_differences() {
        let def = mtg_engine::card::card("Grizzly Bears");
        let faces = ours::summarize(&def);
        let mut d = Vec::new();
        diff::diff_faces(&faces[0], &faces[0], &mut d);
        assert!(d.is_empty());
    }
}
