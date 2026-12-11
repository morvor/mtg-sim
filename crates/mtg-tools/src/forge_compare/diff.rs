//! Aligning the two summaries' abilities and diffing them field by field.

use super::mapping::canonical_trigger;
use super::summary::{cost_base, cost_bases, fmt_set, Ability, Face, Kind};
use std::collections::{BTreeMap, BTreeSet};

/// One typed difference.
#[derive(Clone, Debug)]
pub struct Diff {
    pub face: String,
    /// The ability's label (kind, or keyword name), from whichever side has it.
    pub ability: String,
    pub kind: Kind,
    pub class: &'static str,
    pub ours: String,
    pub forge: String,
    pub our_text: String,
    pub forge_text: String,
}

/// The field classes, in the order the summary prints them.
pub const CLASSES: &[&str] = &[
    "missing-ours",
    "missing-forge",
    "kind",
    "cost",
    "trigger-event",
    "trigger-condition",
    "zone",
    "target",
    "effect-kinds",
    "number",
    "number-kind",
    "duration",
    "optional",
    "grants",
    "cost-amount",
    "player",
    "loses",
    "restriction",
    "token",
    "copy-exception",
    "created-trigger",
    "cda",
];

fn jaccard(a: &BTreeSet<&str>, b: &BTreeSet<&str>) -> f64 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let i = a.intersection(b).count() as f64;
    let u = a.union(b).count() as f64;
    i / u
}

fn trig(a: &Ability) -> Option<String> {
    a.trigger.as_deref().map(canonical_trigger)
}

fn score(o: &Ability, f: &Ability) -> f64 {
    let mut s = 0.0;
    if o.keyword.is_some() && o.keyword == f.keyword {
        s += 10.0;
    }
    s += 4.0 * jaccard(&o.effect_set(), &f.effect_set());
    if trig(o) == trig(f) {
        s += 3.0;
    }
    if cost_bases(&o.cost) == cost_bases(&f.cost) {
        s += 2.0;
    }
    if o.cost == f.cost {
        s += 0.5;
    }
    if o.cda == f.cda && o.zone == f.zone {
        s += 0.5;
    }
    let ot: BTreeSet<&str> = o.targets.iter().map(String::as_str).collect();
    let ft: BTreeSet<&str> = f.targets.iter().map(String::as_str).collect();
    s += jaccard(&ot, &ft);
    s
}

/// Pairs abilities: first within the same kind (and keyword name), best score first; then
/// the rest across kinds when their effects overlap. Returns (pairs, unmatched ours,
/// unmatched Forge).
pub fn align(ours: &Face, forge: &Face) -> (Vec<(usize, usize)>, Vec<usize>, Vec<usize>) {
    let mut cands = Vec::new();
    for (i, o) in ours.abilities.iter().enumerate() {
        for (j, f) in forge.abilities.iter().enumerate() {
            if o.kind != f.kind {
                continue;
            }
            if o.kind == Kind::Keyword && o.keyword != f.keyword {
                continue;
            }
            cands.push((score(o, f), i, j));
        }
    }
    cands.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap()
            .then(a.1.cmp(&b.1))
            .then(a.2.cmp(&b.2))
    });
    let mut used_o = vec![false; ours.abilities.len()];
    let mut used_f = vec![false; forge.abilities.len()];
    let mut pairs = Vec::new();
    for (_, i, j) in &cands {
        if used_o[*i] || used_f[*j] {
            continue;
        }
        used_o[*i] = true;
        used_f[*j] = true;
        pairs.push((*i, *j));
    }
    // Across kinds: effects in common (not keywords).
    let mut cross = Vec::new();
    for (i, o) in ours.abilities.iter().enumerate() {
        if used_o[i] || o.kind == Kind::Keyword || o.effects.is_empty() {
            continue;
        }
        for (j, f) in forge.abilities.iter().enumerate() {
            if used_f[j] || f.kind == Kind::Keyword || f.effects.is_empty() {
                continue;
            }
            let jac = jaccard(&o.effect_set(), &f.effect_set());
            if jac >= 0.5 {
                cross.push((jac, i, j));
            }
        }
    }
    cross.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap()
            .then(a.1.cmp(&b.1))
            .then(a.2.cmp(&b.2))
    });
    for (_, i, j) in cross {
        if used_o[i] || used_f[j] {
            continue;
        }
        used_o[i] = true;
        used_f[j] = true;
        pairs.push((i, j));
    }
    pairs.sort();
    let uo = (0..ours.abilities.len()).filter(|i| !used_o[*i]).collect();
    let uf = (0..forge.abilities.len()).filter(|j| !used_f[*j]).collect();
    (pairs, uo, uf)
}

pub fn diff_faces(ours: &Face, forge: &Face, out: &mut Vec<Diff>) {
    let (pairs, uo, uf) = align(ours, forge);
    for i in uo {
        let o = &ours.abilities[i];
        out.push(Diff {
            face: ours.name.clone(),
            ability: o.label(),
            kind: o.kind,
            class: "missing-forge",
            ours: describe(o),
            forge: "-".into(),
            our_text: o.text.clone(),
            forge_text: String::new(),
        });
    }
    for j in uf {
        let f = &forge.abilities[j];
        out.push(Diff {
            face: ours.name.clone(),
            ability: f.label(),
            kind: f.kind,
            class: "missing-ours",
            ours: "-".into(),
            forge: describe(f),
            our_text: String::new(),
            forge_text: f.text.clone(),
        });
    }
    for (i, j) in pairs {
        diff_pair(&ours.name, &ours.abilities[i], &forge.abilities[j], out);
    }
}

/// A short description of an unmatched ability.
fn describe(a: &Ability) -> String {
    let mut s = a.label();
    if let Some(t) = trig(a) {
        s.push_str(&format!(" on {t}"));
    }
    if !a.effects.is_empty() {
        s.push_str(&format!(": {}", a.effects.join(", ")));
    }
    s
}

fn diff_pair(face: &str, o: &Ability, f: &Ability, out: &mut Vec<Diff>) {
    let mut push = |class: &'static str, ours: String, forge: String| {
        out.push(Diff {
            face: face.to_string(),
            ability: o.label(),
            kind: o.kind,
            class,
            ours,
            forge,
            our_text: o.text.clone(),
            forge_text: f.text.clone(),
        });
    };
    if o.kind != f.kind {
        push("kind", o.kind.name().into(), f.kind.name().into());
    }
    let (ocb, fcb) = (cost_bases(&o.cost), cost_bases(&f.cost));
    if ocb != fcb {
        push("cost", fmt_set(&ocb), fmt_set(&fcb));
    }
    // Amounts of the cost parts both sides have.
    let by_base = |c: &BTreeSet<String>| -> BTreeMap<String, BTreeSet<String>> {
        let mut m: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for x in c {
            m.entry(cost_base(x).to_string())
                .or_default()
                .insert(x.clone());
        }
        m
    };
    let (om, fm) = (by_base(&o.cost), by_base(&f.cost));
    let (mut oa, mut fa) = (BTreeSet::new(), BTreeSet::new());
    for (b, ov) in &om {
        if let Some(fv) = fm.get(b) {
            if ov != fv {
                oa.extend(ov.iter().cloned());
                fa.extend(fv.iter().cloned());
            }
        }
    }
    if oa != fa {
        push("cost-amount", fmt_set(&oa), fmt_set(&fa));
    }
    let (to, tf) = (trig(o), trig(f));
    if to != tf {
        push(
            "trigger-event",
            to.unwrap_or("-".into()),
            tf.unwrap_or("-".into()),
        );
    }
    if o.kind == Kind::Triggered
        && f.kind == Kind::Triggered
        && o.intervening_if != f.intervening_if
    {
        push(
            "trigger-condition",
            if o.intervening_if {
                "intervening-if"
            } else {
                "-"
            }
            .into(),
            if f.intervening_if {
                "intervening-if"
            } else {
                "-"
            }
            .into(),
        );
    }
    if o.zone != f.zone {
        push(
            "zone",
            o.zone.clone().unwrap_or("-".into()),
            f.zone.clone().unwrap_or("-".into()),
        );
    }
    let mut ot = merge_targets(&o.targets);
    let mut ft = merge_targets(&f.targets);
    ot.sort();
    ft.sort();
    if ot != ft {
        push("target", list(&ot), list(&ft));
    }
    let (oe, fe) = (o.effect_set(), f.effect_set());
    if oe != fe && !o.raw.contains("opaque") {
        push(
            "effect-kinds",
            join(oe.difference(&fe).copied()),
            join(fe.difference(&oe).copied()),
        );
    }
    // Literal numbers and X are compared exactly; what a variable number counts is
    // classified differently by the two engines often enough to be its own class.
    let lit = |s: &BTreeSet<String>| -> BTreeSet<String> {
        s.iter()
            .filter(|n| n.parse::<i64>().is_ok() || *n == "X")
            .cloned()
            .collect()
    };
    let var = |s: &BTreeSet<String>| -> BTreeSet<String> {
        s.iter()
            .filter(|n| n.parse::<i64>().is_err() && *n != "X")
            .cloned()
            .collect()
    };
    if lit(&o.numbers) != lit(&f.numbers) {
        push(
            "number",
            fmt_set(&lit(&o.numbers)),
            fmt_set(&lit(&f.numbers)),
        );
    }
    if var(&o.numbers) != var(&f.numbers) {
        push(
            "number-kind",
            fmt_set(&var(&o.numbers)),
            fmt_set(&var(&f.numbers)),
        );
    }
    if o.durations != f.durations {
        push("duration", fmt_set(&o.durations), fmt_set(&f.durations));
    }
    if o.optional != f.optional {
        push(
            "optional",
            if o.optional { "may" } else { "-" }.into(),
            if f.optional { "may" } else { "-" }.into(),
        );
    }
    if o.grants != f.grants {
        push("grants", fmt_set(&o.grants), fmt_set(&f.grants));
    }
    let (op, fp) = player_sets(&o.players, &f.players);
    if op != fp {
        push("player", fmt_set(&op), fmt_set(&fp));
    }
    if o.loses != f.loses {
        push("loses", fmt_set(&o.loses), fmt_set(&f.loses));
    }
    if o.restrictions != f.restrictions {
        push(
            "restriction",
            fmt_set(&o.restrictions),
            fmt_set(&f.restrictions),
        );
    }
    if !o.tokens.is_empty() && !f.tokens.is_empty() && o.tokens != f.tokens {
        push("token", fmt_set(&o.tokens), fmt_set(&f.tokens));
    }
    if o.copy_except != f.copy_except {
        push(
            "copy-exception",
            fmt_set(&o.copy_except),
            fmt_set(&f.copy_except),
        );
    }
    // A delayed trigger's "when it ..." subject is the object the effect names, which
    // neither side marks the same way: compared without `:self`.
    let unself = |s: &BTreeSet<String>| -> BTreeSet<String> {
        s.iter()
            .map(|x| x.trim_end_matches(":self").to_string())
            .collect()
    };
    let (oc, fc) = (unself(&o.created_triggers), unself(&f.created_triggers));
    if !oc.is_empty() && !fc.is_empty() && oc != fc {
        push("created-trigger", fmt_set(&oc), fmt_set(&fc));
    }
    if o.kind == Kind::Static && f.kind == Kind::Static && o.cda != f.cda {
        push(
            "cda",
            if o.cda { "cda" } else { "-" }.into(),
            if f.cda { "cda" } else { "-" }.into(),
        );
    }
}

/// Which-player entries are compared for the effects both sides have (`draw@...` only when
/// both have a `draw@`); choices and payments by another player (`choose@`, `unless@`,
/// recorded only when not the controller's) always.
pub fn player_sets(
    o: &BTreeSet<String>,
    f: &BTreeSet<String>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let tag = |x: &String| x.split('@').next().unwrap_or("").to_string();
    let ot: BTreeSet<String> = o.iter().map(tag).collect();
    let ft: BTreeSet<String> = f.iter().map(tag).collect();
    let keep = |x: &String| {
        let t = tag(x);
        matches!(t.as_str(), "choose" | "unless") || (ot.contains(&t) && ft.contains(&t))
    };
    (
        o.iter().filter(|x| keep(x)).cloned().collect(),
        f.iter().filter(|x| keep(x)).cloned().collect(),
    )
}

/// "target creature ... another target creature" (two slots) and Forge's one slot of two
/// targets: slots of the same kinds are summed.
fn merge_targets(v: &[String]) -> Vec<String> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    for t in v {
        let (k, rest) = t.split_once('[').unwrap_or((t, "1..1]"));
        let (min, max) = rest
            .trim_end_matches(']')
            .split_once("..")
            .unwrap_or(("1", "1"));
        match out.iter_mut().find(|(ok, _, _)| ok == k) {
            Some(e) => {
                let add = |a: &str, b: &str| match (a.parse::<i64>(), b.parse::<i64>()) {
                    (Ok(x), Ok(y)) => (x + y).to_string(),
                    _ => "n".to_string(),
                };
                e.1 = add(&e.1, min);
                e.2 = add(&e.2, max);
            }
            None => out.push((k.to_string(), min.to_string(), max.to_string())),
        }
    }
    out.into_iter()
        .map(|(k, a, b)| format!("{k}[{a}..{b}]"))
        .collect()
}

fn list(v: &[String]) -> String {
    if v.is_empty() {
        "-".into()
    } else {
        v.join("; ")
    }
}

fn join<'a>(it: impl Iterator<Item = &'a str>) -> String {
    let v: Vec<&str> = it.collect();
    if v.is_empty() {
        "-".into()
    } else {
        v.join(", ")
    }
}
