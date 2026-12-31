# Fixture suite

Declarative black-box scenarios for the vocabmod-se CLI, run by the
harness at `tests/tools/vocabmod-se-fixture` (its `--fx-*` options
document the interface). Each scenario directory carries a strict
`scenario.json` manifest: ordered `steps` (tool runs judged by exit code
and stream substrings, deliberate corruptions, and linking the
committed tree) and `checks` the harness itself judges over the scratch
tree (byte determinism, emitted file shape, OMOP Athena-complementary
invariants with an independent line-scan census of the committed tree,
manifest and row-count reconciliation). The tool under test never
interprets an expectation.

Scenarios that read the whole corpus (a ~40 s reading per invocation)
declare `heavy: true`: a default run executes only the fast
scenarios, and the full suite runs under `--fx-heavy`. The suite keeps
exactly one full-table OMOP scenario (`omop/determinism-full`); every
other OMOP scenario scopes with `--tables`/`--system` to bound runtime.

`links/whole-tree` lists every reference of the committed tree that names
nothing, each by its file, its mapping and the reference. A new one
fails, and so does a listed one that has been mended: take its line out.

`index/loinc-targets` holds every LOINC target of the committed tree
against the form of a LOINC code, check digit included. An answer code has
`LA` first. It looks no code up.

Some expectations pin exact row counts (the assessed-gate tables, the
`TRIAGE_SE` concept count). These are census pins: their expected values
come from independently verified counts over the committed tree, and a
deliberate corpus change updates them the way a census does.
