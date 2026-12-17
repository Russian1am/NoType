from pathlib import Path
from collections import defaultdict
from statistics import median, mean
import csv, os, zipfile, fnmatch

w = Path(os.environ.get("W", Path(__file__).resolve().parent))


def series(root, pattern):
    return (
        f
        for f in sorted(root.iterdir(), key=lambda p: p.name)
        if fnmatch.fnmatch(f.name, pattern)
    )


def samples(root):
    d = defaultdict(list)
    for f in (root / "geometry.tsv", root / "scale.tsv", *series(root, "active*.tsv")):
        for row in f.read_text().splitlines():
            k, x = row.split()
            d[k].append(float(x))
    for f in series(root, "layout?.tsv"):
        for row in f.read_text().splitlines():
            k, x = row.split()
            if k.startswith(("layout_", "warm_")):
                d["check_" + k].append(float(x))
    for f in series(root, "paced*.tsv"):
        for row in f.read_text().splitlines():
            k, x = row.split()
            d["paced_" + k].append(float(x))
    for row in (root / "paired.tsv").read_text().splitlines():
        k, x = row.split()
        d["AB_" + k].append(float(x))
    for f in series(root, "pair*.csv"):
        for k, x, y, z in csv.reader(f.open()):
            d["AB_" + k].append(float(x))
            d["AB95_" + k].append(float(y))
            d["AB99_" + k].append(float(z))
    for f in series(root, "heap*.txt"):
        for line in f.read_text().splitlines():
            if line.startswith("calls to allocation functions:"):
                d["allocations"].append(int(line.split()[4]))
    for row in csv.reader(
        (w / ("before.csv" if root.name == "pre" else "after.csv")).open()
    ):
        if row[0] != "metric":
            d["stress_" + row[0]].append(float(row[1]))
    for k in ("frame_us", "press_us", "draw_us", "snapshot_us", "release_us"):
        assert len(d[k]) == 540, (k, len(d[k]))
        assert len(d["paced_" + k]) == 720, (k, len(d["paced_" + k]))
    return d


def quant(a, q):
    return sorted(a)[int(len(a) * q)]


def metrics():
    if (w / "samples.zip").exists():
        with zipfile.ZipFile(w / "samples.zip") as archive:
            a, b = [samples(zipfile.Path(archive) / ph) for ph in ["pre", "post"]]
    else:
        a, b = [samples(w / ph) for ph in ["pre", "post"]]
    for k in sorted(a):
        if k not in b:
            continue
        for name, op in [
            ("median", median),
            ("mean", mean),
            ("p95", lambda v: quant(v, 0.95)),
            ("p99", lambda v: quant(v, 0.99)),
        ]:
            if name != "median" and not k.endswith("_us"):
                continue
            x, y = op(a[k]), op(b[k])
            yield k, name, len(a[k]), len(b[k]), round(x, 6), round(y, 6), (
                round(x / y, 4) if y else ""
            ), (round((1 - y / x) * 100, 3) if x else "")


if __name__ == "__main__":
    import sys

    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(
        [
            "metric",
            "stat",
            "n_before",
            "n_after",
            "before",
            "after",
            "ratio_before_after",
            "reduction_pct",
        ]
    )
    writer.writerows(metrics())
