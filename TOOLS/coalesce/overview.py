#!/usr/bin/env python3
"""Aggregate rust-code-analysis's per-file reports for one run into two files beside them:

- OVERVIEW.md: the trouble makers. Largest and most tangled files and functions, the house marks ([adhoc],
  [domain], [junction]) per file and per function, the tests (functions in a `#[cfg(test)]` module) apart, and the
  worst offenders (tangle weighted by debt).
- SUMMARY.md: the main stats, each folded over every file into one row, beside another run's (BASELINE unless one
  is given) and the change.

Layout: TOOLS/coalesce/metrics/<run>/src/**/*.rs.json are the analyser's reports, a file by its path under src/
(BASELINE is the run kept to measure against, the others are named by date and time); <run>/marks.tsv is every mark
with its line, <run>/tests.tsv where each `#[cfg(test)]` module lies, and <run>/commit what was measured, all taken
at the same moment (measure.sh). Ported from the last tree's COALESCE/, for a tree with directories under src/ and
tests in modules where it had checks named `check*`.

Usage, from the repository root (measure.sh's header has every option):

    TOOLS/coalesce/measure.sh --temp --against HEAD                 # checking a step: the uncommitted change
    TOOLS/coalesce/measure.sh --summary                             # how far we've come: a kept run, vs BASELINE
    TOOLS/coalesce/measure.sh                                       # a new run, kept; writes both files
    TOOLS/coalesce/measure.sh --temp --overview                     # measure, print OVERVIEW.md, delete the run
    python3 -I TOOLS/coalesce/overview.py TOOLS/coalesce/metrics/BASELINE   # (re)write one run's two files
    python3 -I TOOLS/coalesce/overview.py <run> <against-run>       # SUMMARY.md's change against another run
    python3 -I TOOLS/coalesce/overview.py --tests <dir holding src>  # where the tests lie, as tests.tsv

A mark belongs to the innermost named function whose lines hold it, or else to the first function starting within
NEAR lines below it (a mark in the comment above a function); otherwise to the file alone. A function is a test where
a `#[cfg(test)]` module holds it.
"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
RUNS = os.path.join(HERE, "metrics")
KINDS = ("adhoc", "domain", "junction")
TOP = 15
NEAR = 6


def tests_in(root):
    """Where each `#[cfg(test)]` module lies in the .rs files under root/src: (file, first, last), the file by its
    path under src/, found by counting braces from the module's opening line; or, for `#[cfg(test)] mod name;`,
    the whole of the file it names."""
    src = os.path.join(root, "src")
    out = []
    for dirpath, _, names in os.walk(src):
        for name in sorted(names):
            if not name.endswith(".rs"):
                continue
            lines = open(os.path.join(dirpath, name), encoding="utf-8").read().split("\n")
            here = dirpath if name in ("mod.rs", "main.rs", "lib.rs") else os.path.join(dirpath, name[:-3])
            for k in range(len(lines) - 1):
                named = re.match(r"\s*mod (\w+);", lines[k + 1])
                if lines[k].strip() == "#[cfg(test)]" and named:
                    for path in (os.path.join(here, named.group(1) + ".rs"), os.path.join(here, named.group(1), "mod.rs")):
                        if os.path.exists(path):
                            whole = open(path, encoding="utf-8").read().split("\n")
                            out.append((os.path.relpath(path, src), 1, len(whole)))
    for dirpath, _, names in os.walk(src):
        for name in sorted(names):
            if not name.endswith(".rs"):
                continue
            path = os.path.join(dirpath, name)
            lines = open(path, encoding="utf-8").read().split("\n")
            file = os.path.relpath(path, src)
            i = 0
            while i < len(lines):
                if lines[i].strip() == "#[cfg(test)]" and i + 1 < len(lines) and re.match(r"\s*mod \w+ \{", lines[i + 1]):
                    depth, j = 0, i + 1
                    while j < len(lines):
                        depth += lines[j].count("{") - lines[j].count("}")
                        if depth == 0:
                            break
                        j += 1
                    out.append((file, i + 1, j + 1))
                    i = j
                i += 1
    return out


def marks_of(run):
    """The run's snapshot (marks.tsv): (file, line, kind)."""
    path = os.path.join(run, "marks.tsv")
    if not os.path.exists(path):
        return []
    rows = [line.rstrip("\n").split("\t") for line in open(path, encoding="utf-8")][1:]
    return [(r[0], int(r[1]), r[2]) for r in rows if len(r) == 3 and r[2] in KINDS]


def regions_of(run):
    """The run's snapshot of where the tests lie (tests.tsv): (file, first, last)."""
    path = os.path.join(run, "tests.tsv")
    if not os.path.exists(path):
        return []
    rows = [line.rstrip("\n").split("\t") for line in open(path, encoding="utf-8")][1:]
    return [(r[0], int(r[1]), int(r[2])) for r in rows if len(r) == 3]


def commit_of(run):
    path = os.path.join(run, "commit")
    return open(path).read().strip() if os.path.exists(path) else "?"


def reports(run):
    """Each file's report: (file by its path under src/, the report)."""
    metrics = os.path.join(run, "src")
    out = []
    for dirpath, _, names in os.walk(metrics):
        for name in sorted(names):
            if name.endswith(".rs.json"):
                path = os.path.join(dirpath, name)
                out.append((os.path.relpath(path, metrics)[: -len(".json")], json.load(open(path))))
    return sorted(out)


def walk(space, file, tests, out):
    """Every named function in a file (closures apart), with its own metrics and lines; a test where a test module
    holds it."""
    name = space.get("name") or "<anonymous>"
    if space.get("kind") == "function" and name != "<anonymous>":
        m, line = space["metrics"], space.get("start_line", 0)
        out.append({
            "file": file, "name": name, "line": line, "end": space.get("end_line", 0),
            "sloc": m["loc"]["sloc"], "cyclomatic": m["cyclomatic"]["sum"], "cognitive": m["cognitive"]["sum"],
            "nargs": m["nargs"]["total_functions"], "exits": m["nexits"]["sum"],
            "test": any(f == file and first <= line <= last for f, first, last in tests),
            **dict.fromkeys(KINDS, 0),
        })
    for s in space.get("spaces", []):
        walk(s, file, tests, out)


def place(mark, funcs):
    """The function a mark belongs to: the innermost holding it, else the first starting just below it."""
    file, line, _ = mark
    mine = [f for f in funcs if f["file"] == file]
    holding = [f for f in mine if f["line"] <= line <= f["end"]]
    if holding:
        return min(holding, key=lambda f: f["end"] - f["line"])
    below = [f for f in mine if 0 < f["line"] - line <= NEAR]
    return min(below, key=lambda f: f["line"]) if below else None


def table(rows, cols, title, note=None):
    lines = [f"## {title}", ""] + ([note, ""] if note else [])
    lines += ["| " + " | ".join(h for h, _ in cols) + " |", "|" + "---|" * len(cols)]
    for r in rows:
        lines.append("| " + " | ".join(fmt(r) for _, fmt in cols) + " |")
    return lines + [""]


def newest():
    runs = [d for d in os.listdir(RUNS) if os.path.isdir(os.path.join(RUNS, d, "src"))]
    dated = sorted(d for d in runs if d != "BASELINE")
    return os.path.join(RUNS, dated[-1] if dated else "BASELINE")


def score(r):
    """Tangle weighted by debt: cognitive × (1 + [adhoc] + ½·[domain]). A heuristic, said as one."""
    return r["cog" if "cog" in r else "cognitive"] * (1 + r["adhoc"] + 0.5 * r["domain"])


def totals(run):
    """The main stats of a run, folded over every file: (name, value) in a fixed order."""
    t = dict.fromkeys(("lines", "code", "comments", "functions", "closures", "cyclomatic", "cognitive"), 0.0)
    funcs, tests = [], regions_of(run)
    for file, d in reports(run):
        m = d["metrics"]
        for k, v in (("lines", m["loc"]["sloc"]), ("code", m["loc"]["ploc"]), ("comments", m["loc"]["cloc"]),
                     ("functions", m["nom"]["functions"]), ("closures", m["nom"]["closures"]),
                     ("cyclomatic", m["cyclomatic"]["sum"]), ("cognitive", m["cognitive"]["sum"])):
            t[k] += v
        walk(d, file, tests, funcs)
    t["files"] = len(reports(run))
    tested = [f for f in funcs if f["test"]]
    t["tests' functions"], t["test lines"] = len(tested), sum(f["sloc"] for f in tested)
    for k in KINDS:
        t[f"[{k}]"] = sum(1 for mk in marks_of(run) if mk[2] == k)
    return list(t.items())


def summary(run, base):
    """SUMMARY.md's text: one row per stat, beside another run's (`base`)."""
    rows = totals(run)
    against = (dict(totals(base)) if os.path.isdir(os.path.join(base, "src"))
               and os.path.abspath(run) != os.path.abspath(base) else None)
    label = os.path.basename(os.path.normpath(base))
    if label == "run":  # a commit measured for the comparison alone
        label = commit_of(base)
    n = lambda x: f"{x:,.0f}"
    title = f"{os.path.basename(run)} ({commit_of(run)})"
    head = f"| stat | {os.path.basename(run)} |" + (f" {label} | change |" if against else "")
    lines = [f"# Summary of the source: {title}", ""]
    if against:
        lines += [f"Against {label} ({commit_of(base)}).", ""]
    lines += [head, "|---|---|" + ("---|---|" if against else "")]
    for k, v in rows:
        line = f"| {k} | {n(v)} |"
        if against:
            d = v - against.get(k, 0)
            line += f" {n(against.get(k, 0))} | {'+' if d > 0 else ''}{n(d) if d else '0'} |"
        lines.append(line)
    return "\n".join(lines) + "\n"


def main():
    if len(sys.argv) > 2 and sys.argv[1] == "--tests":
        print("file\tfirst\tlast")
        for file, first, last in tests_in(sys.argv[2]):
            print(f"{file}\t{first}\t{last}")
        return 0
    run = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else newest()
    base = os.path.abspath(sys.argv[2]) if len(sys.argv) > 2 else os.path.join(RUNS, "BASELINE")
    marks, tests = marks_of(run), regions_of(run)

    files, funcs = [], []
    for file, d in reports(run):
        m = d["metrics"]
        files.append({
            "file": file, "sloc": m["loc"]["sloc"], "ploc": m["loc"]["ploc"], "cloc": m["loc"]["cloc"],
            "fns": m["nom"]["functions"], "closures": m["nom"]["closures"],
            "cyc": m["cyclomatic"]["sum"], "cyc_max": m["cyclomatic"]["max"],
            "cog": m["cognitive"]["sum"], "cog_max": m["cognitive"]["max"], **dict.fromkeys(KINDS, 0),
        })
        mine = []
        walk(d, file, tests, mine)
        files[-1]["test_lines"] = sum(f["sloc"] for f in mine if f["test"])
        funcs += mine

    by_file = {f["file"]: f for f in files}
    loose = 0
    for mk in marks:
        if mk[0] in by_file:
            by_file[mk[0]][mk[2]] += 1
        f = place(mk, funcs)
        if f:
            f[mk[2]] += 1
        else:
            loose += 1

    n = lambda x: f"{x:,.0f}"
    tot = {k: sum(f[k] for f in files) for k in ("sloc", "ploc", "cloc", "fns", "closures", "cyc", "cog") + KINDS}
    tested = [f for f in funcs if f["test"]]
    code = [f for f in funcs if not f["test"]]
    out = [f"# Overview of the source: {os.path.basename(run)} ({commit_of(run)}; rust-code-analysis, plus the "
           f"house marks)", "",
           f"{len(files)} files, {len(funcs)} named functions, {len(tested)} of them in the tests (`#[cfg(test)]` "
           f"modules, holding {n(sum(f['sloc'] for f in tested))} lines).", "",
           f"- lines: {n(tot['sloc'])} (code {n(tot['ploc'])}, comments {n(tot['cloc'])})",
           f"- functions {n(tot['fns'])}, closures {n(tot['closures'])}",
           f"- cyclomatic {n(tot['cyc'])}, cognitive {n(tot['cog'])}",
           f"- marks: [adhoc] {tot['adhoc']}, [domain] {tot['domain']}, [junction] {tot['junction']}"
           f" ({loose} at file level, the rest placed in functions)", ""]

    mcols = [("adhoc", lambda r: str(r["adhoc"] or "")), ("domain", lambda r: str(r["domain"] or "")),
             ("junction", lambda r: str(r["junction"] or ""))]
    fcols = [("file", lambda r: r["file"]), ("lines", lambda r: n(r["sloc"])), ("code", lambda r: n(r["ploc"])),
             ("of which tests", lambda r: n(r["test_lines"])), ("fns", lambda r: n(r["fns"])),
             ("closures", lambda r: n(r["closures"])), ("cyclomatic", lambda r: n(r["cyc"])),
             ("worst cyc.", lambda r: n(r["cyc_max"])), ("cognitive", lambda r: n(r["cog"])),
             ("worst cog.", lambda r: n(r["cog_max"]))] + mcols
    gcols = [("function", lambda r: f"`{r['name']}`"), ("where", lambda r: f"{r['file']}:{r['line']}"),
             ("lines", lambda r: n(r["sloc"])), ("cyclomatic", lambda r: n(r["cyclomatic"])),
             ("cognitive", lambda r: n(r["cognitive"])), ("args", lambda r: n(r["nargs"])),
             ("exits", lambda r: n(r["exits"]))] + mcols
    caption = ("Score = cognitive × (1 + [adhoc] + ½·[domain]): tangle weighted by debt. A heuristic to point at "
               "where folding pays most, not a measure of quality.")

    out += table(sorted(code, key=lambda r: -score(r))[:TOP], gcols + [("score", lambda r: n(score(r)))],
                 f"Worst offenders: functions (top {TOP}, tests apart)", caption)
    out += table(sorted(files, key=lambda r: -score(r))[:TOP], fcols + [("score", lambda r: n(score(r)))],
                 f"Worst offenders: files (top {TOP})", caption)
    out += table(sorted(files, key=lambda r: -r["sloc"])[:TOP], fcols, f"Largest files (top {TOP} by lines)")
    out += table(sorted(code, key=lambda r: -r["cognitive"])[:TOP], gcols,
                 f"Most tangled functions, tests apart (top {TOP} by cognitive)")
    out += table(sorted(tested, key=lambda r: -r["sloc"])[:TOP], gcols, f"Largest tests (top {TOP} by lines)")
    out += table(sorted(code, key=lambda r: -r["sloc"])[:TOP], gcols,
                 f"Longest functions, tests apart (top {TOP} by lines)")
    out += table(sorted(code, key=lambda r: -r["nargs"])[:TOP], gcols, f"Most arguments (top {TOP})")
    marked = sorted((f for f in funcs if f["adhoc"] + f["domain"] + f["junction"]),
                    key=lambda r: (-r["adhoc"], -r["domain"], -r["junction"], -r["cognitive"]))
    if marked:
        out += table(marked, gcols, "Every function carrying a mark")

    open(os.path.join(run, "OVERVIEW.md"), "w", encoding="utf-8").write("\n".join(out) + "\n")
    open(os.path.join(run, "SUMMARY.md"), "w", encoding="utf-8").write(summary(run, base))
    return 0


if __name__ == "__main__":
    sys.exit(main())
