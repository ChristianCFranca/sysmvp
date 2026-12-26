# OMG example models

The OMG publishes its SysML examples, training models and validation models with the pilot
implementation. SysMVP checks all of them on every pull request, in the `Conformance ratchet` job
([`conformance.yml`](../../.github/workflows/conformance.yml)).

There is one list of accepted findings: [`conformance/baseline/omg-corpus.json`](../../conformance/baseline/omg-corpus.json).
The job fails when

- a finding appears that the list does not have, of any severity;
- a listed finding is no longer reported, so that a fixed problem cannot come back unnoticed;
- a folder (`examples`, `training` or `validation`) gives other findings when it is opened alone
  than when all three are open together.

After reviewing a change, record it with `python3 conformance/conformance.py baseline` and commit
the file. [`conformance/README.md`](../../conformance/README.md) has the commands and says how each
kind of finding is reviewed: a model that violates the specification goes to `spec_rules.json`,
and a warning of SysMVP's own to `own_rules.json`.

## Nightly report

The `SysML release validation` job of [`nightly.yml`](../../.github/workflows/nightly.yml) runs
SysMVP on the models of the release pinned in `config/standard-library.json`, KerML examples
included, and uploads the diagnostics as the `omg-corpus-report` artifact. It is a report, not a
gate. To reproduce it:

```bash
cargo build --locked -p server --bin spec42
node scripts/report-omg-corpus.mjs target/debug/spec42 path/to/SysML-v2-Release .cache/omg-corpus-report
```

Until 2026-12-26 this job compared the SysML models with a list of its own. Nobody updated that
list when new rules came in, so the job failed every night without saying anything new. On the same
models, both lists held the same findings, and the pull request job now covers what only the nightly
job did.
