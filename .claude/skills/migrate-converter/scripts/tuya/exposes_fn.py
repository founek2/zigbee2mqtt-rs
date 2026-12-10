"""Exposes functions: `exposes: (device, options) => [..]`.

herdsman's function is evaluated (exposes-variants.js) for every device the definition matches (each
fingerprint, each zigbee model) and for zigbee2mqtt's dummy device; the lists are emitted as an
`exposes: |device, options|` closure: the exposes all lists share, and between them a branch per
group of devices with the same list, chosen by `is_dummy_device(device)`, the manufacturer, the
model or a SPLITS condition. So the closure is exact for each device that can match the definition.

Functions reading other device fields than manufacturerName / modelID (or `isDummyDevice`, `!device`)
are not supported unless a SPLITS entry translates each use.

    python3 exposes_fn.py samples <model>   # the compare.py arguments of each device, one per line
"""
import json, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from expose import expose  # noqa: E402


class Unsupported(Exception):
    pass


# (herdsman condition, Rhai condition, device fields making it true); `{0}` is the condition's number
SPLITS = [
    (r"device\.applicationVersion >= (\d+)", "device.app_version >= {0}", {"applicationVersion": "{0}"}),
]

ALLOWED = {"manufacturerName", "modelID"}


def splits(src):
    """The SPLITS of a function: [(rhai condition, device patch)]; raises for other device fields."""
    out, rest = [], src
    for js, rhai, patch in SPLITS:
        for m in re.finditer(js, src):
            n = m.group(1)
            out.append((rhai.format(n), {k: json.loads(v.format(n)) for k, v in patch.items()}))
        rest = re.sub(js, "", rest)
    fields = set(re.findall(r"device\??\.(\w+)", rest)) - ALLOWED
    if fields:
        raise Unsupported(f"exposes function reading device.{sorted(fields)[0]}")
    if re.search(r"\boptions\??\.", src):
        raise Unsupported("exposes function reading options")
    return out


def samples(d):
    """The devices to evaluate: each fingerprint, each zigbee model, the dummy device, and each of
    them with a SPLITS condition true. Each is (herdsman device, split index or None)."""
    base, seen = [], set()
    for f in d["fingerprint"]:
        if not f.get("modelID"):
            continue
        dev = {k: f[k] for k in ("modelID", "manufacturerName", "applicationVersion") if k in f}
        key = json.dumps(dev, sort_keys=True)
        if key not in seen:
            seen.add(key)
            base.append(dev)
    for z in d["zigbee_model"]:
        if json.dumps({"modelID": z}) not in seen:
            seen.add(json.dumps({"modelID": z}))
            base.append({"modelID": z})
    out = [(b, None) for b in base] + [({"isDummyDevice": True}, None)]
    for i, (_, patch) in enumerate(splits(d["exposes"]["fn"])):
        out += [({**b, **patch}, i) for b in base]
    return out


def evaluate(d, devices):
    out = subprocess.run(["node", os.path.join(HERE, "exposes-variants.js"), d.get("file", "tuya.js"),
                          d["model"], json.dumps(devices)], capture_output=True, text=True)
    if out.returncode != 0:
        raise Unsupported(f"exposes function failed: {out.stderr.strip()[-200:]}")
    return json.loads(out.stdout)


def q(s):
    return json.dumps(s, ensure_ascii=False)


def in_list(field, values):
    values = sorted(values)
    if len(values) == 1:
        return f"device.{field} == {q(values[0])}"
    return f"device.{field} in [{', '.join(q(v) for v in values)}]"


def condition(group, rest, conds, model_first):
    """A condition true for the devices of `group` and false for those of `rest`."""
    atoms = []
    if any(dev.get("isDummyDevice") for dev, _ in group):
        atoms.append("is_dummy_device(device)")
    real = [(dev, s) for dev, s in group if not dev.get("isDummyDevice")]
    others = [(dev, s) for dev, s in rest if not dev.get("isDummyDevice")]
    if not real:
        return " || ".join(atoms)
    for i, cond in enumerate(conds):
        if all(s == i for _, s in real) and not any(s == i for _, s in others):
            return " || ".join(atoms + [cond])
    tries = [("model_id", "modelID"), ("manufacturer_name", "manufacturerName")]
    for field, key in tries if model_first else tries[::-1]:
        values = {dev.get(key) for dev, _ in real}
        if None not in values and not any(dev.get(key) in values for dev, _ in others):
            return " || ".join(atoms + [in_list(field, values)])
    raise Unsupported("exposes function: no condition tells its devices apart")


def items(lst, indent):
    try:
        return [f"{' ' * indent}{expose(x)}," for x in lst]
    except (ValueError, KeyError, SystemExit) as err:
        raise Unsupported(f"expose {err}") from err


def common_affixes(lists):
    n = min(len(x) for x in lists)
    p = 0
    while p < n and all(x[p] == lists[0][p] for x in lists):
        p += 1
    s = 0
    while s < n - p and all(x[len(x) - 1 - s] == lists[0][len(lists[0]) - 1 - s] for x in lists):
        s += 1
    return p, s


def closure(d):
    """The `exposes:` lines of the definition (a static list when the function's result is the same
    for every device)."""
    devs = samples(d)
    conds = [c for c, _ in splits(d["exposes"]["fn"])]
    lists = evaluate(d, [dev for dev, _ in devs])
    if all(x == lists[0] for x in lists):
        return ["    exposes: ["] + items(lists[0], 8) + ["    ],"]
    p, s = common_affixes(lists)
    middles = [json.dumps(x[p:len(x) - s]) for x in lists]
    groups = {}
    for m, dev in zip(middles, devs):
        groups.setdefault(m, []).append(dev)
    count = lambda m: sum(not dev.get("isDummyDevice") for dev, _ in groups[m])
    # no else branch when one group adds nothing, else the group of the most devices
    default = "[]" if "[]" in groups else max(groups, key=count)
    order = [m for m in groups if m != default] + [default]
    L = ["    exposes: |device, options| {", "        let exposes = ["] + items(lists[0][:p], 12) + ["        ];"]
    for i, m in enumerate(order):
        if m == default and m == "[]":
            break
        if m == default:
            L.append("        } else {")
        else:
            rest = [dev for o in order[i + 1:] for dev in groups[o]]
            cond = condition(groups[m], rest, conds, bool(d["zigbee_model"]))
            L.append(f"        {'if' if i == 0 else '} else if'} {cond} {{")
        L += ["            exposes += ["] + items(json.loads(m), 16) + ["            ];"]
    L.append("        }")
    if s:
        L += ["        exposes += ["] + items(lists[0][len(lists[0]) - s:], 12) + ["        ];"]
    return L + ["        exposes", "    },"]


def compare_args(d):
    """compare.py arguments for each device of `samples` (the dummy device: `--dummy`)."""
    out = []
    first = (d["fingerprint"] or [{}])[0].get("modelID") or (d["zigbee_model"] or [None])[0]
    for dev, _ in samples(d):
        if dev.get("isDummyDevice"):
            out.append(["--model-id", first, "--dummy"])
            continue
        if "\x00" in dev["modelID"]:
            continue  # can't be a command line argument
        a = ["--model-id", dev["modelID"]]
        if "manufacturerName" in dev:
            a += ["--manufacturer", dev["manufacturerName"]]
        if "applicationVersion" in dev:
            a += ["--app-version", str(dev["applicationVersion"])]
        out.append(a)
    return out


if __name__ == "__main__":
    if sys.argv[1:2] == ["samples"]:
        defs = {x["model"]: x for x in json.load(open(os.environ.get("TUYA_DEFS", "tuya_defs.json")))}
        d = defs[sys.argv[2]]
        if isinstance(d["exposes"], dict):
            for a in compare_args(d):
                print("\t".join(a))
