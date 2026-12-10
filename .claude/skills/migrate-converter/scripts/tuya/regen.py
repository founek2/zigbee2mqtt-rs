#!/usr/bin/env python3
"""regen.py: rerun an improved emit.py over the scripts it generated earlier, without losing
hand edits.

    TUYA_DEFS=all_defs.json python3 regen.py --out DIR [--since REF] [--apply]

A script counts as generated when its header names the herdsman-converters definition it ports
and emit.py still translates that model. The emit.py of REF (default HEAD: the committed
translator, before the changes in the working tree) and the current one both write every such
model into DIR/old and DIR/new. Then, per script:

* old output == the file in devices/ and new output differs: nobody touched the script, so it is
  `replaced` by the new output (with --apply; listed only without);
* old output != the file: the script was edited by hand. When the new output differs from the
  old one, the change is listed under `review` (a diff of old -> new) to apply by hand;
* the new emit.py no longer translates a model the old one did: listed under `lost`.

Scripts already equal to the new output count as `unchanged`.

Afterwards run validate-converters and cmp.sh for the replaced models, and the tests.
"""
import difflib, glob, json, os, re, shutil, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 5))
HEADER = "Port of the zigbee-herdsman-converters definition"


def file_name(model):
    return re.sub(r"[^a-z0-9]", "_", model.lower()) + ".rhai"


def emit(pipeline, models_file, out, defs):
    os.makedirs(out, exist_ok=True)
    r = subprocess.run([sys.executable, os.path.join(pipeline, "emit.py"), "--models-file", models_file],
                       cwd=ROOT, env={**os.environ, "TUYA_DEFS": defs, "TUYA_OUT": out},
                       capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(r.stderr)
    return set(json.loads(r.stdout)["ok"])


def old_pipeline(ref):
    """The pipeline of `ref`, next to this one (its scripts find the repository by their path)."""
    rel = os.path.relpath(HERE, ROOT)
    dest = os.path.join(os.path.dirname(HERE), ".tuya_" + re.sub(r"\W", "_", ref))
    shutil.rmtree(dest, ignore_errors=True)
    os.makedirs(dest)
    names = subprocess.run(["git", "ls-tree", "--name-only", ref, rel + "/"], cwd=ROOT,
                           capture_output=True, text=True, check=True).stdout.split()
    for name in names:
        blob = subprocess.run(["git", "show", f"{ref}:{name}"], cwd=ROOT, capture_output=True, check=True).stdout
        with open(os.path.join(dest, os.path.basename(name)), "wb") as f:
            f.write(blob)
    return dest


def main(argv):
    if "--out" not in argv:
        sys.exit(__doc__)
    out = os.path.abspath(argv[argv.index("--out") + 1])
    ref = argv[argv.index("--since") + 1] if "--since" in argv else "HEAD"
    apply = "--apply" in argv
    defs = os.path.abspath(os.environ.get("TUYA_DEFS", "tuya_defs.json"))
    known = {d["model"] for d in json.load(open(defs))}

    scripts = {}
    for path in sorted(glob.glob(os.path.join(ROOT, "devices", "*", "*.rhai"))):
        src = open(path).read()
        if HEADER in src:
            for model in re.findall(r'^    model: "([^"]+)"', src, re.M):
                if model in known:
                    scripts[model] = path
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    models_file = os.path.join(out, "models.txt")
    open(models_file, "w").write("\n".join(scripts) + "\n")

    old = old_pipeline(ref)
    try:
        old_ok = emit(old, models_file, os.path.join(out, "old"), defs)
    finally:
        shutil.rmtree(old, ignore_errors=True)
    new_ok = emit(HERE, models_file, os.path.join(out, "new"), defs)

    report = {"replaced" if apply else "to_replace": [], "review": {}, "lost": sorted(old_ok - new_ok),
              "unchanged": 0, "hand_ported": len(scripts) - len(old_ok)}
    for model in sorted(old_ok & new_ok):
        before = open(os.path.join(out, "old", file_name(model))).read()
        after = open(os.path.join(out, "new", file_name(model))).read()
        current = open(scripts[model]).read()
        if before == after or current == after:
            report["unchanged"] += 1
        elif current == before:
            report["replaced" if apply else "to_replace"].append(os.path.relpath(scripts[model], ROOT))
            if apply:
                open(scripts[model], "w").write(after)
        else:
            diff = difflib.unified_diff(before.splitlines(), after.splitlines(), "old emit", "new emit", lineterm="")
            report["review"][os.path.relpath(scripts[model], ROOT)] = "\n".join(diff)
    print(json.dumps(report, indent=1))


if __name__ == "__main__":
    main(sys.argv[1:])
