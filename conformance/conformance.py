#!/usr/bin/env python3
"""Differential conformance suite: Spec42 against the OMG pilot implementation.

The pilot (``jupyter-sysml-kernel``, EPL-2.0) is used only as a test oracle. Its answers are
committed under ``oracle/`` so ordinary CI never needs Java; ``oracle`` regenerates them from the
pinned pilot jar and CI checks that the committed files are reproducible.

Subcommands (run ``python3 conformance/conformance.py <cmd> -h``):

  fetch      Download the pinned pilot package and the pinned pilot repository paths (explicit,
             pinned, sha256-verified network step; nothing else in this tool touches the network).
  oracle     Run the pilot on every available suite and write ``oracle/<suite>.json``.
  run        Run a Spec42 binary on every available suite and write ``<out>/spec42/<suite>.json``.
  compare    Compare Spec42 output with the oracle and write ``<out>/report.json`` and ``report.md``.
  check      Fail if the report's findings and the baseline differ in any way (the ratchet), or if
             a suite's folder gives other findings when it is opened alone.
  baseline   Write the current report's divergences as the new baseline.
  guard      Fail if a baseline gains divergences compared with another baseline (PR guard).
  diff       List divergences added and removed between two reports or baselines.

A divergence is one of:
  FN          the pilot reports an error and Spec42 reports nothing within +-line_tolerance lines;
  SEV         the pilot reports an error and Spec42 reports only warnings/infos there;
  FP_ERROR    Spec42 reports an error where the pilot reports nothing (+-line_tolerance);
  FP_WARNING  Spec42 reports a warning/info where the pilot reports nothing.
Its identity is (kind, file, line, code); messages are informative only.

A FP_WARNING whose code is a documented Spec42 rule in ``own_rules.json`` is reported as OWN
instead: a finding the pilot does not look for, kept on purpose. OWN findings are kept in the
baseline, but they are not divergences: ``guard`` lets a baseline gain them. An error is never OWN.

A FP_ERROR listed occurrence by occurrence in ``spec_rules.json`` is reported as SPEC instead: a
corpus model that violates a specification rule the pilot does not check, reviewed by hand against
``docs/spec-interpretations.md``. The specification is the reference; the pilot is the second
opinion. SPEC findings are kept in the baseline like OWN, and a listed occurrence that no longer
appears fails ``compare`` so the list cannot go stale.

A workspace suite may name ``folders``. ``run`` then also checks each folder alone, and ``check``
requires the same findings as in the whole workspace: a file must not depend on models that happen
to be open next to it.

Only the Python standard library is used.
"""
from __future__ import annotations

import argparse
import collections
import concurrent.futures
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
SOURCES = json.loads((HERE / "sources.json").read_text(encoding="utf-8"))
DEFAULT_CACHE = REPO / ".cache" / "conformance"
KINDS = ("FN", "SEV", "FP_ERROR", "FP_WARNING")
OWN = "OWN"
SPEC = "SPEC"


def load_own_rules() -> dict[str, dict]:
    """The documented Spec42 rules, by code. Each must name its basis and an existing fixture."""
    data = json.loads((HERE / "own_rules.json").read_text(encoding="utf-8"))
    rules = {}
    for rule in data["rules"]:
        missing = [f for f in ("code", "basis", "fixture", "evidence") if not rule.get(f)]
        if missing:
            raise SystemExit(f"own_rules.json: entry {rule.get('code')!r} lacks {missing}")
        if not (REPO / rule["fixture"]).is_file():
            raise SystemExit(f"own_rules.json: fixture {rule['fixture']} for {rule['code']} does not exist")
        if rule["code"] in rules:
            raise SystemExit(f"own_rules.json: duplicate code {rule['code']}")
        rules[rule["code"]] = rule
    return rules


def load_spec_rules() -> dict[tuple, dict]:
    """Reviewed corpus violations of specification rules, by (suite, file, line, code)."""
    data = json.loads((HERE / "spec_rules.json").read_text(encoding="utf-8"))
    occurrences = {}
    for rule in data["rules"]:
        missing = [f for f in ("code", "rule_id", "basis", "fixture", "occurrences") if not rule.get(f)]
        if missing:
            raise SystemExit(f"spec_rules.json: entry {rule.get('code')!r} lacks {missing}")
        if not (REPO / rule["fixture"]).is_file():
            raise SystemExit(f"spec_rules.json: fixture {rule['fixture']} for {rule['code']} does not exist")
        for occurrence in rule["occurrences"]:
            gaps = [f for f in ("suite", "file", "line", "review") if not occurrence.get(f)]
            if gaps:
                raise SystemExit(f"spec_rules.json: an occurrence of {rule['code']} lacks {gaps}")
            k = (occurrence["suite"], occurrence["file"], occurrence["line"], rule["code"])
            if k in occurrences:
                raise SystemExit(f"spec_rules.json: duplicate occurrence {k}")
            occurrences[k] = rule
    return occurrences


SEVERITY = {1: "error", 2: "warning", 3: "info", 4: "hint"}


# --------------------------------------------------------------------------------------------
# helpers


def log(*args):
    print(*args, file=sys.stderr, flush=True)


def write_json(path: Path, data) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True) + "\n", encoding="utf-8")


def read_json(path: Path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def suite_by_name(name: str) -> dict:
    for s in SOURCES["suites"]:
        if s["name"] == name:
            return s
    raise SystemExit(f"unknown suite {name!r}")


def suite_root(suite: dict, cache: Path) -> Path | None:
    """Directory holding the suite's sources, or None when the suite is unavailable here."""
    if suite["source"] == "pilot_repo":
        root = cache / "pilot-repo" / suite["root"]
        return root if root.is_dir() else None
    if suite["source"] == "local":
        value = os.environ.get(suite["env"])
        return Path(value).resolve() if value and Path(value).is_dir() else None
    raise SystemExit(f"unknown source {suite['source']!r}")


def suite_state_dir(suite: dict) -> Path:
    """Where the suite's oracle and baseline live.

    Repository suites keep them in this directory. Local suites (sources outside the repository)
    keep them in ``$CONFORMANCE_LOCAL_STATE/<suite>/`` when that is set, else next to their
    sources in ``<root>/.conformance/``, so nothing about them is committed here.
    """
    if suite["source"] == "local":
        state = os.environ.get("CONFORMANCE_LOCAL_STATE")
        if state:
            return Path(state).resolve() / suite["name"]
        return Path(os.environ[suite["env"]]).resolve() / ".conformance"
    return HERE


def oracle_path(suite: dict) -> Path:
    return suite_state_dir(suite) / "oracle" / f"{suite['name']}.json"


def baseline_path(suite: dict) -> Path:
    return suite_state_dir(suite) / "baseline" / f"{suite['name']}.json"


def selected_suites(names: list[str] | None, cache: Path) -> list[dict]:
    out = []
    for s in SOURCES["suites"]:
        if names and s["name"] not in names:
            continue
        if suite_root(s, cache) is None:
            why = f"set {s['env']}" if s["source"] == "local" else "run `fetch` first"
            if names:
                raise SystemExit(f"suite {s['name']} is unavailable ({why})")
            log(f"skip {s['name']}: sources unavailable ({why})")
            continue
        out.append(s)
    return out


def suite_files(suite: dict, root: Path) -> list[str]:
    files = sorted(p.relative_to(root).as_posix() for p in root.glob(suite["glob"]) if p.is_file())
    files = [f for f in files if not any(part.startswith(".") for part in Path(f).parts)]
    files = [f for f in files if f not in set(suite.get("exclude", []))]
    if not files:
        raise SystemExit(f"suite {suite['name']}: no files match {suite['glob']} under {root}")
    return files


def stage(suite: dict, root: Path, work: Path) -> dict[str, Path]:
    """Copy the suite into ``work`` as plain ``.sysml`` files.

    workspace mode: one tree, ``work/<rel>``; per-file mode: ``work/NNNN/<basename>.sysml``,
    so each file is validated alone. Returns {suite-relative id: staged path}.
    """
    if work.exists():
        shutil.rmtree(work)
    staged = {}
    for i, rel in enumerate(suite_files(suite, root)):
        name = rel[:-3] if rel.endswith(".xt") else rel
        if suite["mode"] == "workspace":
            dest = work / name
        else:
            dest = work / f"{i:04d}" / Path(name).name
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(root / rel, dest)
        staged[rel] = dest
    return staged


def normalize(diags: list[dict]) -> list[dict]:
    return sorted(diags, key=lambda d: (d["file"], d["line"], d["severity"], d["code"], d["message"]))


# --------------------------------------------------------------------------------------------
# fetch


def cmd_fetch(args) -> None:
    cache = Path(args.cache)
    cache.mkdir(parents=True, exist_ok=True)
    pilot = SOURCES["pilot"]
    kernel = cache / "pilot" / pilot["version"]
    if args.corpora_only:
        pass
    elif not (kernel / pilot["jar"]).is_file():
        pkg = cache / "downloads" / Path(urllib.parse.urlparse(pilot["package_url"]).path).name
        if not pkg.is_file() or sha256(pkg) != pilot["package_sha256"]:
            pkg.parent.mkdir(parents=True, exist_ok=True)
            log(f"download {pilot['package_url']}")
            urllib.request.urlretrieve(pilot["package_url"], pkg)
        digest = sha256(pkg)
        if digest != pilot["package_sha256"]:
            raise SystemExit(f"pilot package sha256 mismatch: {digest}")
        extract_conda(pkg, pilot["kernel_dir"], kernel)
    if not args.corpora_only:
        log(f"pilot {pilot['version']}: {kernel}")

    repo = SOURCES["pilot_repo"]
    dest = cache / "pilot-repo"
    head = None
    if (dest / ".git").is_dir():
        head = subprocess.run(["git", "-C", str(dest), "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    if head != repo["commit"]:
        if dest.exists():
            shutil.rmtree(dest)
        run(["git", "clone", "--quiet", "--depth", "1", "--branch", repo["tag"], "--filter=blob:none",
             "--sparse", repo["url"], str(dest)])
        run(["git", "-C", str(dest), "sparse-checkout", "set", *repo["paths"]])
        head = subprocess.run(["git", "-C", str(dest), "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
        if head != repo["commit"]:
            raise SystemExit(f"tag {repo['tag']} is {head}, expected {repo['commit']}")
    log(f"pilot repository {repo['tag']} ({head[:10]}): {dest}")


def extract_conda(pkg: Path, member_prefix: str, dest: Path) -> None:
    """Extract ``member_prefix`` from a .conda (zip holding pkg-*.tar.zst) into ``dest``."""
    tmp = dest.parent / (dest.name + ".tmp")
    if tmp.exists():
        shutil.rmtree(tmp)
    tmp.mkdir(parents=True)
    with zipfile.ZipFile(pkg) as z:
        inner = next(n for n in z.namelist() if n.startswith("pkg-") and n.endswith(".tar.zst"))
        z.extract(inner, tmp)
    tar_path = tmp / inner[: -len(".zst")]
    if shutil.which("zstd"):
        run(["zstd", "-q", "-d", str(tmp / inner), "-o", str(tar_path)])
    else:
        try:
            import zstandard  # type: ignore
        except ImportError:
            raise SystemExit("need the `zstd` command or the `zstandard` Python package")
        with open(tmp / inner, "rb") as src, open(tar_path, "wb") as out:
            zstandard.ZstdDecompressor().copy_stream(src, out)
    with tarfile.open(tar_path) as t:
        members = [m for m in t.getmembers() if m.name.startswith(member_prefix + "/")]
        t.extractall(tmp / "x", members=members, filter="data")
    if dest.exists():
        shutil.rmtree(dest)
    shutil.move(str(tmp / "x" / member_prefix), str(dest))
    shutil.rmtree(tmp)


def run(cmd, **kw):
    log("$ " + " ".join(str(c) for c in cmd))
    return subprocess.run(cmd, check=True, **kw)


# --------------------------------------------------------------------------------------------
# oracle (pilot)


def pilot_classpath(cache: Path) -> tuple[Path, Path, Path]:
    pilot = SOURCES["pilot"]
    kernel = cache / "pilot" / pilot["version"]
    jar = kernel / pilot["jar"]
    if not jar.is_file():
        raise SystemExit("pilot jar missing; run `fetch` first")
    classes = cache / "pilot-driver" / pilot["version"]
    stamp = classes / ".sources-sha256"
    drivers = sorted((HERE / "pilot").glob("*.java"))
    digest = hashlib.sha256(b"".join(p.read_bytes() for p in drivers)).hexdigest()
    if not stamp.is_file() or stamp.read_text() != digest:
        if classes.exists():
            shutil.rmtree(classes)
        classes.mkdir(parents=True)
        run(["javac", "-nowarn", "-cp", str(jar), "-d", str(classes), *map(str, drivers)])
        stamp.write_text(digest)
    return jar, classes, kernel / pilot["library_dir"]


def parse_pilot(stdout: str, staged: dict[str, Path]) -> tuple[list[dict], list[str]]:
    back = {str(p.resolve()): rel for rel, p in staged.items()}
    diags, seen = [], set()
    for line in stdout.splitlines():
        parts = line.split("\t")
        if parts[0] == "@@FILE":
            seen.add(back[str(Path(parts[1]).resolve())])
        elif parts[0] == "@@EXC":
            raise SystemExit(f"pilot failed on {parts[1]}: {parts[2]}")
        elif parts[0] == "@@ISSUE":
            _, f, sev, ln, _col, code, msg = (parts + [""] * 7)[:7]
            if code.startswith("org."):
                code = code.split(".")[-1]
            diags.append({"file": back[str(Path(f).resolve())], "line": int(ln), "severity": sev.lower(),
                          "code": code or msg, "message": msg})
    missing = sorted(set(staged) - seen)
    return normalize(diags), missing


def cmd_oracle(args) -> None:
    cache = Path(args.cache)
    jar, classes, library = pilot_classpath(cache)
    cp = os.pathsep.join([str(classes), str(jar)])
    for suite in selected_suites(args.suite, cache):
        root = suite_root(suite, cache)
        work = cache / "work" / "pilot" / suite["name"]
        staged = stage(suite, root, work)
        java = ["java", f"-Xss{args.stack}", "-Xmx2g", "-cp", cp]
        if suite["mode"] == "workspace":
            cmd = java + ["org.omg.sysml.interactive.ConformanceWorkspace", str(library), str(work)]
        else:
            listing = work / "files.txt"
            listing.write_text("\n".join(str(p) for p in staged.values()) + "\n", encoding="utf-8")
            cmd = java + ["org.omg.sysml.interactive.ConformancePerFile", str(library), str(listing)]
        log(f"pilot: {suite['name']} ({len(staged)} files, {suite['mode']})")
        res = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8")
        if res.returncode != 0:
            raise SystemExit(f"pilot exited {res.returncode}:\n{res.stderr[-4000:]}")
        diags, missing = parse_pilot(res.stdout, staged)
        if missing:
            raise SystemExit(f"pilot produced no result for {len(missing)} files, e.g. {missing[:3]}")
        out = {
            "suite": suite["name"],
            "oracle": f"pilot {SOURCES['pilot']['version']}",
            "inputs": inputs_identity(suite, root, staged),
            "files": sorted(staged),
            "diagnostics": diags,
        }
        write_json(oracle_path(suite), out)
        log(f"  {sum(d['severity'] == 'error' for d in diags)} errors, "
            f"{sum(d['severity'] != 'error' for d in diags)} other -> {oracle_path(suite)}")


def inputs_identity(suite: dict, root: Path, staged: dict[str, Path]) -> dict:
    h = hashlib.sha256()
    for rel in sorted(staged):
        h.update(rel.encode() + b"\0" + (root / rel).read_bytes() + b"\0")
    ident = {"files": len(staged), "sha256": h.hexdigest(), "mode": suite["mode"]}
    if suite["source"] == "pilot_repo":
        ident["pilot_repo_commit"] = SOURCES["pilot_repo"]["commit"]
    return ident


# --------------------------------------------------------------------------------------------
# run (spec42)


def finding(d: dict) -> tuple:
    return (d["file"], d["line"], d["severity"], d["code"])


def folder_differences(whole: list[dict], by_folder: list[dict]) -> list[dict]:
    """Findings that appear only in the whole workspace or only when a folder is opened alone."""
    all_open = collections.Counter(map(finding, whole))
    alone = collections.Counter(map(finding, by_folder))
    return [dict(zip(("file", "line", "severity", "code"), k), only=only)
            for only, counts in (("whole workspace", all_open - alone), ("folder alone", alone - all_open))
            for k in sorted(counts.elements())]


def run_folders(binary: str, suite: dict, work: Path, staged: dict[str, Path]) -> list[dict]:
    outside = sorted(f for f in staged if Path(f).parts[0] not in suite["folders"])
    if outside:
        raise SystemExit(f"suite {suite['name']}: files outside `folders` in sources.json: {outside[:3]}")
    return [d for folder in suite["folders"]
            for d in parse_spec42(spec42_check(binary, work / folder), staged)]


def spec42_check(binary: str, directory: Path) -> dict:
    res = subprocess.run([binary, "check", str(directory), "--format", "json"], capture_output=True,
                         text=True, encoding="utf-8")
    try:
        return json.loads(res.stdout)
    except json.JSONDecodeError:
        raise SystemExit(f"spec42 check {directory} exited {res.returncode} without JSON:\n"
                         f"{res.stdout[-2000:]}\n{res.stderr[-2000:]}")


def parse_spec42(report: dict, staged: dict[str, Path]) -> list[dict]:
    back = {str(p.resolve()): rel for rel, p in staged.items()}
    diags = []
    for doc in report.get("documents", []):
        path = str(Path(urllib.parse.unquote(urllib.parse.urlparse(doc["uri"]).path)).resolve())
        rel = back.get(path)
        if rel is None:
            continue  # library documents
        for d in doc.get("diagnostics", []):
            diags.append({"file": rel, "line": d["range"]["start"]["line"] + 1,
                          "severity": SEVERITY.get(d.get("severity"), "warning"),
                          "code": d.get("code") or "", "message": d.get("message", "")})
    return diags


def cmd_run(args) -> None:
    cache = Path(args.cache)
    out_dir = Path(args.out)
    binary = shutil.which(args.spec42) or args.spec42
    if not Path(binary).is_file():
        raise SystemExit(f"spec42 binary not found: {args.spec42}")
    for suite in selected_suites(args.suite, cache):
        root = suite_root(suite, cache)
        work = cache / "work" / "spec42" / suite["name"]
        staged = stage(suite, root, work)
        log(f"spec42: {suite['name']} ({len(staged)} files, {suite['mode']})")
        extra = {}
        if suite["mode"] == "workspace":
            diags = parse_spec42(spec42_check(binary, work), staged)
            if suite.get("folders"):
                by_folder = run_folders(binary, suite, work, staged)
                extra["folder_differences"] = folder_differences(diags, by_folder)
        else:
            def check_file(item: tuple[str, Path]) -> list[dict]:
                rel, path = item
                return parse_spec42(spec42_check(binary, path.parent), {rel: path})

            with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
                diags = [d for found in pool.map(check_file, staged.items()) for d in found]
        write_json(out_dir / "spec42" / f"{suite['name']}.json",
                   {"suite": suite["name"], "inputs": inputs_identity(suite, root, staged),
                    "files": sorted(staged), "diagnostics": normalize(diags), **extra})


# --------------------------------------------------------------------------------------------
# compare


def compare_suite(suite: dict, oracle: dict, s42: dict, tol: int) -> dict:
    if oracle["inputs"]["sha256"] != s42["inputs"]["sha256"]:
        raise SystemExit(f"suite {suite['name']}: oracle was produced from different inputs; rerun `oracle`")
    by_file_p = collections.defaultdict(list)
    by_file_s = collections.defaultdict(list)
    for d in oracle["diagnostics"]:
        by_file_p[d["file"]].append(d)
    for d in s42["diagnostics"]:
        by_file_s[d["file"]].append(d)

    own_rules = load_own_rules()
    spec_rules = load_spec_rules()
    div = []
    own = []
    spec = []
    m = collections.Counter()
    exercises = []
    for f in oracle["files"]:
        p, s = by_file_p.get(f, []), by_file_s.get(f, [])
        perr = [x for x in p if x["severity"] == "error"]
        plines = {x["line"] for x in p}
        m["files"] += 1
        if perr:
            m["pilot_error_files"] += 1
            if not s:
                m["silent_files"] += 1
        elif any(y["severity"] == "error" for y in s):
            m["fp_error_files"] += 1
        caught_any = False
        for x in perr:
            m["pilot_errors"] += 1
            hit = [y for y in s if abs(y["line"] - x["line"]) <= tol]
            if not hit:
                div.append(dict(kind="FN", file=f, line=x["line"], code=x["code"], message=x["message"]))
                continue
            caught_any = True
            m["caught"] += 1
            if any(y["severity"] == "error" for y in hit):
                m["caught_as_error"] += 1
            else:
                div.append(dict(kind="SEV", file=f, line=x["line"], code=x["code"], message=x["message"]))
        for y in s:
            if not any(abs(y["line"] - ln) <= tol for ln in plines):
                if y["severity"] == "error" and (suite["name"], f, y["line"], y["code"]) in spec_rules:
                    spec.append(dict(kind=SPEC, file=f, line=y["line"], code=y["code"], message=y["message"]))
                    continue
                if y["severity"] == "error":
                    kind = "FP_ERROR"
                elif y["code"] in own_rules:
                    own.append(dict(kind=OWN, file=f, line=y["line"], code=y["code"], message=y["message"]))
                    continue
                else:
                    kind = "FP_WARNING"
                div.append(dict(kind=kind, file=f, line=y["line"], code=y["code"], message=y["message"]))
        marker = suite.get("exercise_marker")
        if marker and marker in f:
            exercises.append({"file": f, "pilot_errors": len(perr), "caught": caught_any})
    for d in div:
        m[d["kind"]] += 1
    m[OWN] = len(own)
    m[SPEC] = len(spec)
    seen = {(suite["name"], d["file"], d["line"], d["code"]) for d in spec}
    stale = sorted(k for k in spec_rules if k[0] == suite["name"] and k not in seen)
    if stale:
        raise SystemExit("spec_rules.json lists occurrences that are no longer reported as errors "
                         "the pilot does not report; review and remove them: "
                         + "; ".join(f"{k[1]}:{k[2]} {k[3]}" for k in stale))
    order = lambda d: (d["kind"], d["file"], d["line"], d["code"], d["message"])  # noqa: E731
    div.sort(key=order)
    own.sort(key=order)
    spec.sort(key=order)
    summary = {k: m.get(k, 0) for k in ("files", "pilot_errors", "pilot_error_files", "caught", "caught_as_error",
                                       "silent_files", "fp_error_files", *KINDS, OWN, SPEC)}
    if suite.get("exercise_marker"):
        summary["exercises"] = len(exercises)
        summary["exercises_caught"] = sum(e["caught"] for e in exercises)
    by_cat = {k: dict(collections.Counter(d["code"] for d in div if d["kind"] == k).most_common()) for k in KINDS}
    by_cat[OWN] = dict(collections.Counter(d["code"] for d in own).most_common())
    by_cat[SPEC] = dict(collections.Counter(d["code"] for d in spec).most_common())
    return {"suite": suite["name"], "title": suite["title"], "summary": summary, "by_category": by_cat,
            "divergences": div, "own_findings": own, "spec_findings": spec,
            "folder_differences": s42.get("folder_differences", [])}


def cmd_compare(args) -> None:
    cache = Path(args.cache)
    out_dir = Path(args.out)
    tol = SOURCES["line_tolerance"]
    report = {"line_tolerance": tol, "suites": {}}
    for suite in selected_suites(args.suite, cache):
        s42_file = out_dir / "spec42" / f"{suite['name']}.json"
        if not oracle_path(suite).is_file():
            raise SystemExit(f"no oracle for {suite['name']} at {oracle_path(suite)}; run `oracle`")
        if not s42_file.is_file():
            raise SystemExit(f"no Spec42 output for {suite['name']}; run `run`")
        report["suites"][suite["name"]] = compare_suite(suite, read_json(oracle_path(suite)), read_json(s42_file), tol)
    write_json(out_dir / "report.json", report)
    md = render_markdown(report)
    (out_dir / "report.md").write_text(md, encoding="utf-8")
    print(md)


def render_markdown(report: dict, regressions: dict | None = None) -> str:
    lines = ["# Conformance report (Spec42 vs pilot)", "",
             "| Suite | Files | Pilot errors | Caught (as error) | FN | SEV | FP error | FP warning | Own rules | Spec rules | Silent files | Exercises |",
             "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"]
    for name, r in report["suites"].items():
        s = r["summary"]
        ex = f"{s['exercises_caught']}/{s['exercises']}" if "exercises" in s else ""
        lines.append(f"| {name} | {s['files']} | {s['pilot_errors']} | {s['caught']} ({s['caught_as_error']}) | "
                     f"{s['FN']} | {s['SEV']} | {s['FP_ERROR']} | {s['FP_WARNING']} | {s.get(OWN, 0)} | {s.get(SPEC, 0)} | "
                     f"{s['silent_files']} | {ex} |")
    for name, r in report["suites"].items():
        lines += ["", f"## {name}: {r['title']}"]
        for kind in (*KINDS, OWN, SPEC):
            cats = r["by_category"].get(kind, {})
            if cats:
                lines.append(f"- **{kind}**: " + ", ".join(f"{c or '(no code)'} {n}" for c, n in cats.items()))
    return "\n".join(lines) + "\n"


# --------------------------------------------------------------------------------------------
# baseline, ratchet, guard, diff


def key(d: dict) -> tuple:
    return (d["kind"], d["file"], d["line"], d["code"])


def load_divergences(path: Path) -> dict[str, list[dict]]:
    """Accept a report (``suites`` -> ``divergences``) or a single-suite baseline."""
    data = read_json(path)
    if "suites" in data:
        return {n: r["divergences"] for n, r in data["suites"].items()}
    return {data["suite"]: data["divergences"]}


def multiset_delta(old: list[dict], new: list[dict]) -> tuple[list[dict], list[dict]]:
    """(added, removed) between two divergence lists, by identity, counting duplicates."""
    oc = collections.Counter(map(key, old))
    nc = collections.Counter(map(key, new))
    added, removed = [], []
    for d in new:
        k = key(d)
        if nc[k] > oc.get(k, 0):
            added.append(d)
            nc[k] -= 1
    nc = collections.Counter(map(key, new))
    for d in old:
        k = key(d)
        if oc[k] > nc.get(k, 0):
            removed.append(d)
            oc[k] -= 1
    return added, removed


def fmt(d: dict) -> str:
    return f"  {d['kind']:<10} {d['file']}:{d['line']}  {d['code']}  {d['message'][:100]}"


def cmd_baseline(args) -> None:
    cache = Path(args.cache)
    report = read_json(Path(args.out) / "report.json")
    for name, r in report["suites"].items():
        suite = suite_by_name(name)
        if args.suite and name not in args.suite:
            continue
        if suite_root(suite, cache) is None:
            continue
        write_json(baseline_path(suite), {"suite": name, "summary": r["summary"], "by_category": r["by_category"],
                                          "divergences": r["divergences"],
                                          "own_findings": r.get("own_findings", []),
                                          "spec_findings": r.get("spec_findings", [])})
        log(f"baseline {name}: {len(r['divergences'])} divergences -> {baseline_path(suite)}")


FINDING_LISTS = (("divergences", "divergence(s)"), ("own_findings", "own-rule finding(s)"),
                 ("spec_findings", "spec-rule finding(s)"))


def check_suite(name: str, base: dict, report: dict) -> list[str]:
    """Every way the report and the baseline differ, one message each; empty when they match."""
    problems = []
    for field, label in FINDING_LISTS:
        added, removed = multiset_delta(base.get(field, []), report.get(field, []))
        if added:
            problems.append("\n".join([f"{name}: {len(added)} new {label} not in the baseline; fix them, or "
                                       "review them and run `baseline`", *map(fmt, added)]))
        if removed:
            problems.append("\n".join([f"{name}: {len(removed)} {label} no longer reported; run `baseline` and "
                                       "commit, so that they cannot come back unnoticed", *map(fmt, removed)]))
    differences = report.get("folder_differences", [])
    if differences:
        problems.append("\n".join([
            f"{name}: {len(differences)} finding(s) depend on which other models are open",
            *(f"  only in the {d['only']}: {d['file']}:{d['line']}  {d['severity']} {d['code']}"
              for d in differences)]))
    return problems


def cmd_check(args) -> None:
    report = read_json(Path(args.out) / "report.json")
    failed = False
    for name, r in report["suites"].items():
        bp = baseline_path(suite_by_name(name))
        if not bp.is_file():
            raise SystemExit(f"no baseline for {name} at {bp}; run `baseline`")
        problems = check_suite(name, read_json(bp), r)
        for problem in problems:
            failed = True
            print(f"::error::{problem}")
        if not problems:
            print(f"{name}: matches the baseline ({len(r['divergences'])} divergences)")
    if failed:
        raise SystemExit(1)


def cmd_guard(args) -> None:
    """Compare two baseline directories (e.g. the PR base and head): no suite may gain divergences."""
    old_dir, new_dir = Path(args.old), Path(args.new)
    if not any(old_dir.glob("*.json")):
        print(f"no baseline in {old_dir}: nothing to guard (the base predates the suite)")
        return
    failed = False
    for new_file in sorted(new_dir.glob("*.json")):
        old_file = old_dir / new_file.name
        new_data = read_json(new_file)
        old_data = read_json(old_file) if old_file.is_file() else {}
        new = new_data["divergences"]
        old = old_data.get("divergences", [])
        added, removed = multiset_delta(old, new)
        print(f"{new_file.stem}: {len(old)} -> {len(new)} divergences (+{len(added)} -{len(removed)})")
        own_old, own_new = old_data.get("own_findings", []), new_data.get("own_findings", [])
        if own_old or own_new:
            own_added, own_removed = multiset_delta(own_old, own_new)
            print(f"{new_file.stem}: {len(own_old)} -> {len(own_new)} own-rule findings "
                  f"(+{len(own_added)} -{len(own_removed)}; not divergences)")
        if added:
            failed = True
            print(f"::error::{new_file.stem}: the baseline gains {len(added)} divergence(s)")
            print("\n".join(fmt(d) for d in added))
    if failed and not args.allow_regression:
        raise SystemExit(1)


def cmd_diff(args) -> None:
    old, new = load_divergences(Path(args.old)), load_divergences(Path(args.new))
    for name in sorted(set(old) | set(new)):
        added, removed = multiset_delta(old.get(name, []), new.get(name, []))
        print(f"## {name}: +{len(added)} -{len(removed)}")
        for d in added:
            print("+" + fmt(d)[1:])
        for d in removed:
            print("-" + fmt(d)[1:])


# --------------------------------------------------------------------------------------------


def main(argv=None) -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--cache", default=str(DEFAULT_CACHE), help="download and work directory")
    sub = ap.add_subparsers(dest="cmd", required=True)

    def with_suites(p):
        p.add_argument("--suite", action="append", help="limit to this suite (repeatable)")
        return p

    p = sub.add_parser("fetch")
    p.add_argument("--corpora-only", action="store_true", help="skip the pilot package (not needed by `run`)")
    p.set_defaults(func=cmd_fetch)
    p = with_suites(sub.add_parser("oracle"))
    p.add_argument("--stack", default="64m", help="JVM thread stack size")
    p.set_defaults(func=cmd_oracle)
    for name, func in (("run", cmd_run), ("compare", cmd_compare), ("check", cmd_check), ("baseline", cmd_baseline)):
        p = with_suites(sub.add_parser(name))
        p.add_argument("--out", default=str(REPO / "target" / "conformance"), help="output directory")
        if name == "run":
            p.add_argument("--spec42", default=str(REPO / "target" / "release" / "spec42"), help="spec42 binary")
        p.set_defaults(func=func)
    p = sub.add_parser("guard")
    p.add_argument("old")
    p.add_argument("new")
    p.add_argument("--allow-regression", action="store_true")
    p.set_defaults(func=cmd_guard)
    p = sub.add_parser("diff")
    p.add_argument("old")
    p.add_argument("new")
    p.set_defaults(func=cmd_diff)
    args = ap.parse_args(argv)
    args.func(args)


if __name__ == "__main__":
    main()
