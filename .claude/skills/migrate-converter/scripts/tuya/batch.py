#!/usr/bin/env python3
"""batch.py: emit, validate and compare many definitions at once; copy only the identical ones.

    TUYA_DEFS=defs.json python3 batch.py MODELS_FILE --out DIR [--apply]

MODELS_FILE has one model per line (e.g. `node ../coverage.js --missing | cut -f2`). Each model
goes through the same steps as a hand port:

1. emit.py translates it into DIR (skipped with the reason when something isn't translatable);
2. validate-converters loads every emitted script (failures are reported and dropped);
3. cmp.sh (compare.py) diffs it against herdsman-converters.

`--apply` copies the scripts that compare `identical` to devices/<brand>/ (never overwriting a
script). Everything else stays in DIR for a look. Prints a JSON report.
"""
import json, os, re, subprocess, sys, unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 5))
DEVICES = os.path.join(ROOT, "devices")
# vendors spelled differently in herdsman than our brand folder (SKILL.md, step 3)
ALIASES = {"aurora": "aurora_lighting", "robb_smarrt": "robb", "third_reality_inc": "third_reality"}


def brand_folder(vendor):
    """devices/<brand>: accents dropped (`Nobé` -> `nobe`), runs of other characters one `_`,
    none at the edges (`SMaBiT (Bitron Video)` -> `smabit_bitron_video`); an existing folder
    spelled the older way (`Sinopé` -> `sinop`) is kept."""
    plain = unicodedata.normalize("NFKD", vendor).encode("ascii", "ignore").decode().lower()
    name = re.sub(r"[^a-z0-9]+", "_", plain).strip("_")
    name = ALIASES.get(name, name)
    legacy = re.sub(r"[^a-z0-9]", "_", vendor.lower()).strip("_")
    if not os.path.isdir(os.path.join(DEVICES, name)) and os.path.isdir(os.path.join(DEVICES, legacy)):
        return legacy
    return name


def run(cmd, env=None):
    return subprocess.run(cmd, cwd=ROOT, env={**os.environ, **(env or {})}, capture_output=True, text=True)


def main(argv):
    if len(argv) < 3 or argv[1] != "--out":
        sys.exit(__doc__)
    models_file, out, apply = argv[0], os.path.abspath(argv[2]), "--apply" in argv
    defs_path = os.path.abspath(os.environ.get("TUYA_DEFS", "tuya_defs.json"))
    defs = {d["model"]: d for d in json.load(open(defs_path))}
    os.makedirs(out, exist_ok=True)
    for f in os.listdir(out):
        if f.endswith(".rhai"):
            os.remove(os.path.join(out, f))

    emitted = run([sys.executable, os.path.join(HERE, "emit.py"), "--models-file", os.path.abspath(models_file)],
                  {"TUYA_DEFS": defs_path, "TUYA_OUT": out})
    if emitted.returncode != 0:
        sys.exit(emitted.stderr)
    emitted = json.loads(emitted.stdout)

    # `ok   <path> [MODEL, ..]` / `FAIL <path>` + indented errors
    validated = run(["cargo", "run", "-q", "--bin", "validate-converters", "--", out])
    invalid = {}
    current = None
    for line in validated.stdout.splitlines():
        m = re.match(r"(ok|FAIL)\s+(\S+)", line)
        if m:
            current = m.group(2) if m.group(1) == "FAIL" else None
            if current:
                invalid[current] = []
        elif current and line.strip():
            invalid[current].append(line.strip())
    for path in invalid:
        os.remove(path)
    files = {}
    for f in os.listdir(out):
        if f.endswith(".rhai"):
            text = open(os.path.join(out, f)).read()
            for model in re.findall(r'^ {4}model: "([^"]+)"', text, re.M):
                files[model] = f

    compared = run(["bash", os.path.join(HERE, "cmp.sh"), *files], {"TUYA_DEFS": defs_path, "COMPARE_DIR": out})
    identical = sorted(m.group(1) for m in re.finditer(r"^(.+): identical$", compared.stdout, re.M))
    different = {}
    for block in re.split(r"^== ", compared.stdout, flags=re.M)[1:]:
        model, _, diff = block.partition("\n")
        # the diff ends at the next model's `MODEL: identical`
        diff = re.split(r"^.+: (?:identical|WL-ONLY)$", diff, maxsplit=1, flags=re.M)[0]
        different[model.strip()] = diff.strip()

    copied, exists = [], []
    if apply:
        for model in identical:
            folder = os.path.join(DEVICES, brand_folder(defs[model]["vendor"]))
            target = os.path.join(folder, files[model])
            if os.path.exists(target):
                exists.append(os.path.relpath(target, ROOT))
                continue
            os.makedirs(folder, exist_ok=True)
            with open(os.path.join(out, files[model])) as src, open(target, "w") as dst:
                dst.write(src.read())
            copied.append(os.path.relpath(target, ROOT))
    print(json.dumps({"skipped": emitted["skipped"], "invalid": invalid, "different": different,
                      "identical": identical, "copied": copied, "exists": exists}, indent=1))


if __name__ == "__main__":
    main(sys.argv[1:])
