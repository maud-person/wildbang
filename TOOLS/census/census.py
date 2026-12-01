"""BAG counted, for the census (census.sh runs it): what wildbang does not say of its own texts. The rest of a census
is wildbang's own to say (`--census`, `--gate-summary-to-bangex-md`).

    python3 -I census.py bag <BAG dir>          each file of BAG/, as bag.tsv
    python3 -I census.py bag-marks <BAG dir>    each house mark of BAG/, as bag-marks.tsv
"""

import os
import re
import sys


MARK = re.compile(r"\[(adhoc|domain|junction)\]")


def remark(line):
    """A line's remark, after its `;`, or nothing."""
    return line[line.index(";"):] if ";" in line else ""


def bag(directory):
    print("file\tlines\tsaid\tnames\tadhoc\tdomain\tjunction")
    for name in sorted(os.listdir(directory)):
        # The texts of BAG/, not what is kept beside them (GEMS/, the knobs' searches).
        if not os.path.isfile(os.path.join(directory, name)):
            continue
        lines = open(os.path.join(directory, name), encoding="utf-8").read().split("\n")
        said = [l for l in lines if l.strip() and not l.strip().startswith((";", "#"))]
        names = sum(l.count("(set ") for l in said)
        marks = [m for l in lines for m in MARK.findall(remark(l))]
        counts = "\t".join(str(marks.count(k)) for k in ("adhoc", "domain", "junction"))
        print(f"{name}\t{len(lines)}\t{len(said)}\t{names}\t{counts}")


def bag_marks(directory):
    """Every house mark in a remark of BAG/, its file, line and the sentence it begins."""
    print("file\tline\tmark\tsays")
    for name in sorted(os.listdir(directory)):
        path = os.path.join(directory, name)
        if not os.path.isfile(path):
            continue
        for k, line in enumerate(open(path, encoding="utf-8").read().split("\n"), 1):
            for m in MARK.finditer(remark(line)):
                says = remark(line)[m.end():].lstrip(" ;").split(":")[0].split(". ")[0].strip()
                print(f"{name}\t{k}\t{m.group(1)}\t{says}")


if __name__ == "__main__":
    if sys.argv[1] == "bag":
        bag(sys.argv[2])
    elif sys.argv[1] == "bag-marks":
        bag_marks(sys.argv[2])
