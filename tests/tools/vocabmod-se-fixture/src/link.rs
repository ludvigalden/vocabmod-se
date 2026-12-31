//! Linking the committed tree: the whole module is read as `kdlith vet
//! data` reads it, by the kdlith the workspace pins, and every reference
//! that names nothing is held against the ones a scenario leaves open.
//! The tool's own readings bind one entry at a time and link nothing.

use std::collections::BTreeMap;
use std::path::Path;

use vocab_proc::{CheckScope, DiagnosticRecord, Extensions, ReadOptions};

use kdlith_engine::{DataReader, LinkInputs, check_reading};
use kdlith_model::Item;

/// The code of a reference that names nothing.
const UNRESOLVED: &str = "KDLITH-REF001";

/// Read and link `entry` under `schema`, both within `repo`. Returns every
/// difference from `open` as a human-readable line: a reference that names
/// nothing and is not listed, a listed one that names something or is gone,
/// and any other diagnostic of the reading.
pub(crate) fn judge(repo: &Path, schema: &str, entry: &str, open: &[String]) -> Vec<String> {
    let records = match link(repo, &repo.join(schema), &repo.join(entry)) {
        Ok(records) => records,
        Err(e) => return vec![format!("link: {e}")],
    };
    let mut failures = Vec::new();
    let mut texts = BTreeMap::new();
    let mut expected: BTreeMap<&str, i64> = BTreeMap::new();
    for name in open {
        *expected.entry(name).or_default() += 1;
    }
    let mut found = Vec::new();
    for record in &records {
        match unresolved(repo, record, &mut texts) {
            Some(name) => found.push(name),
            None => failures.push(format!("link: {}", shown(record))),
        }
    }
    for name in &found {
        match expected.get_mut(name.as_str()) {
            Some(left) if *left > 0 => *left -= 1,
            _ => failures.push(format!("link: names nothing and is not listed: {name}")),
        }
    }
    for (name, left) in expected {
        for _ in 0..left {
            failures.push(format!("link: listed as open, but it is not: {name}"));
        }
    }
    failures
}

/// Every diagnostic of the reading and of linking it.
fn link(repo: &Path, schema: &Path, entry: &Path) -> Result<Vec<DiagnosticRecord>, String> {
    let options = ReadOptions::new()
        .with_root(repo)
        .with_max_invocations(100_000);
    let definition = vocab_proc::load_with(
        &[schema],
        &Extensions::standard(),
        CheckScope::Complete,
        options.clone(),
    )
    .map_err(|records| {
        let first = records.first().map(shown).unwrap_or_default();
        format!("{} is refused: {first}", schema.display())
    })?;
    let mut inputs = LinkInputs::new(&definition);
    let mut records = Vec::new();
    let mut items = 0usize;
    DataReader::new(&definition)
        .read(&[entry], &options, &mut |item: Item| {
            items += 1;
            if let Item::Diagnostic(record) = &item {
                records.push((**record).clone());
            }
            inputs.observe(&item);
        })
        .map_err(|e| format!("reading {}: {e}", entry.display()))?;
    if items == 0 {
        return Err(format!("reading {} gave nothing", entry.display()));
    }
    records.extend(check_reading(&inputs).diagnostics);
    Ok(records)
}

/// The name a scenario lists a reference that names nothing by: its file,
/// the first two words of the declaration that holds it, and the reference.
fn unresolved(
    repo: &Path,
    record: &DiagnosticRecord,
    texts: &mut BTreeMap<String, String>,
) -> Option<String> {
    if record.code != UNRESOLVED {
        return None;
    }
    let message = record.message.as_deref()?;
    let reference = message.strip_prefix("reference ")?.split(" in ").next()?;
    let path = record.source_path.as_deref()?;
    let line = usize::try_from(record.line?).ok()?;
    if !texts.contains_key(path) {
        let text = std::fs::read_to_string(repo.join(path)).ok()?;
        texts.insert(path.to_string(), text);
    }
    let holder = texts[path]
        .lines()
        .take(line)
        .filter(|line| line.starts_with(|c: char| c.is_ascii_alphabetic()))
        .last()?;
    let (node, rest) = holder.split_once(' ')?;
    let id = rest.strip_prefix('"')?.split('"').next()?;
    let path = Path::new(path);
    let path = path.strip_prefix(repo).unwrap_or(path).display();
    Some(format!("{path}: {node} \"{id}\" -> {reference}"))
}

fn shown(record: &DiagnosticRecord) -> String {
    format!(
        "{} {}:{} {}",
        record.code,
        record.source_path.as_deref().unwrap_or("?"),
        record.line.unwrap_or(0),
        record.message.as_deref().unwrap_or("")
    )
}
