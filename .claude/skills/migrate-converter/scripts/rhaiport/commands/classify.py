"""classify: sort the definitions not ported yet into the batches of docs/device-porting-plan.md.

Each blocker (the output of `blockers`) belongs to a family (FAMILIES, first match wins). A
definition goes to the first generic batch (GENERIC, in order) after which all its families are
covered; one that needs a door lock goes to B4. Everything else needs vendor work and goes to the
first vendor batch (VENDOR) that claims it; the rest is the long tail. MOVED overrides the rules
for the models a batch handed on. When a building block
lands, its blockers disappear from the output of `blockers` and its batch shrinks; when the plan
changes, change these tables with it."""

import argparse
import collections
import json
import re
import sys

from . import command

# (family, regex on the blocker); first match wins.
FAMILIES = [
    ("LOCK", r"(fz|tz)\.(lock|pincode)|m\.lock\b"),
    ("IAS_ACE", r"command_(arm|emergency|panic)|arm_mode|iasGetPanelStatus|iasArmCommand"),
    ("COVER_VIA", r"cover_(via_brightness|position_via_brightness|state_via_onoff)|command_cover_(open|close|stop)"),
    ("FAN", r"\bfan\b|fan_mode|fan_speed"),
    ("CUSTOM_CMDS", r"custom cluster commands"),
    ("ONEVENT", r"onEvent"),
    ("POLL", r"m\.poll"),
    ("DYN_EXPOSES", r"exposes function|endpoint function|expose 'name'|device predicate"),
    ("MUTATED", r"extend MUTATED"),
    ("VALUE_FN", r"value converter function"),
    ("VALUE_LOOKUP", r"value converter basic\."),
    ("TUYA", r"converter (legacy\.|tuya\.|zosung)|extend tuya\.|value converter "),
    ("LEGACY_FZTZ", r"converter (fz|tz)\."),
    ("VENDOR", r"converter \w+\.|extend (?!m\.)\w+\."),
    (
        "CFG_SIMPLE",
        r"configure: (options manufacturerOptions|report option manufacturerCode"
        r"|write option disableDefaultResponse|reportableChange None|attribute )",
    ),
    ("HAND", r"local converter|extend UNKNOWN|object literal|configure"),
    ("TRANSLATOR", r""),
]

# Generic batches, in the plan's order: (id, families the batch adds).
GENERIC = [
    ("A1", {"TRANSLATOR", "CFG_SIMPLE", "VALUE_LOOKUP"}),
    ("A2", {"LEGACY_FZTZ"}),
    ("A3", {"VALUE_FN"}),
    ("B1", {"COVER_VIA"}),
    ("B2", {"FAN"}),
    ("B3", {"IAS_ACE"}),
    ("B5", {"MUTATED"}),
    ("B6", {"POLL"}),
    ("B7", {"DYN_EXPOSES"}),
    ("B8", {"CUSTOM_CMDS"}),
    ("B9", {"ONEVENT"}),
]

THERMOSTATS = ["sinope", "stelpro", "lytko", "slacky_diy", "namron", "ctm", "eurotronic", "acova", "danfoss", "owon"]
REMOTES = ["terncy", "yokis", "heiman", "candeo", "livolo", "yandex", "third_reality"]
DIY = [
    "custom_devices_diy",
    "diyruz",
    "easyiot",
    "xyzroe",
    "pushok",
    "bituo_technik",
    "smartthings",
    "shinasystem",
    "nodon",
    "sber",
    "inovelli",
    "niko",
    "centralite",
    "enocean",
    "simon",
    "imhotepcreation",
]


def files(*stems):
    return lambda m, v, fam: v["file"] in {s + ".js" for s in stems}


def tuya(m, v, fam):
    return "TUYA" in fam


def tuya_legacy(kind=None):
    """A Tuya definition with herdsman's legacy converters, of this kind (None: any)."""
    return lambda m, v, fam: tuya(m, v, fam) and "legacy." in " ".join(v["blockers"]) and kind in (None, v["kind"])


# Vendor batches: (id, predicate). First match wins; the rest is D5.
VENDOR = [
    ("C3", lambda m, v, fam: tuya(m, v, fam) and "zosung" in " ".join(v["blockers"])),
    ("C2a", tuya_legacy("climate")),
    ("C2b", tuya_legacy("light")),
    ("C2c", tuya_legacy()),
    ("C1", tuya),
    ("C4", files("tuya", "moes", "hobeian")),
    ("D1", files(*THERMOSTATS)),
    ("D2a", files("ikea")),
    ("D2b", files("philips")),
    ("D2c", files("lumi")),
    ("D2d", files("bosch")),
    ("D2e", files("schneider_electric")),
    ("D2f", files("sunricher")),
    ("D2g", files("legrand", "develco", "ubisys", "osram", "adurosmart", "ewelink")),
    ("D3", files(*REMOTES)),
    ("D4", files(*DIY)),
]

# Models the plan moved out of the batch the rules above give them (each batch's outcome says why).
MOVED = {
    "TV02-Zigbee": "C2a",
    "TRV602Z": "C2a",
    "TRV603-WZ": "C2a",
    "TS0601_smart_temperature_switch": "C2a",
    "ZM6LT1": "C3",
    "GX03": "C4",
}

# The plan's order, for printing.
ORDER = [
    "A1",
    "A2",
    "A3",
    "B1",
    "B2",
    "B3",
    "B4",
    "B5",
    "B6",
    "B7",
    "B8",
    "B9",
    "C1",
    "C2a",
    "C2b",
    "C2c",
    "C3",
    "C4",
    "D1",
    "D2a",
    "D2b",
    "D2c",
    "D2d",
    "D2e",
    "D2f",
    "D2g",
    "D3",
    "D4",
    "D5",
]


def family(blocker):
    for name, rx in FAMILIES:
        if re.search(rx, blocker):
            return name
    raise AssertionError("TRANSLATOR matches everything")


def families(v):
    fam = {family(b) for b in v["blockers"]}
    if v["kind"] == "lock":
        fam.add("LOCK")
    if v["kind"] == "fan":
        fam.add("FAN")
    return fam


def batch(m, v):
    if m in MOVED:
        return MOVED[m]
    fam = families(v)
    if "LOCK" in fam:
        return "B4"
    covered = set()
    for name, adds in GENERIC:
        covered |= adds
        if fam <= covered:
            return name
    for name, pred in VENDOR:
        if pred(m, v, fam):
            return name
    return "D5"


def add_parser(sub) -> None:
    p = command(sub, __doc__, run)
    p.add_argument("blockers", help="the output of `blockers`")
    group = p.add_mutually_exclusive_group()
    group.add_argument("--models", metavar="BATCH", help="one batch's models (model, file, blockers)")
    group.add_argument("--json", action="store_true", help="{batch: [models]}")


def run(a: argparse.Namespace) -> None:
    with open(a.blockers) as f:
        r = json.load(f)
    batches = collections.defaultdict(list)
    for m, v in r.items():
        batches[batch(m, v)].append(m)
    if a.json:
        json.dump({b: sorted(batches[b]) for b in ORDER}, sys.stdout, indent=1)
    elif a.models:
        for m in sorted(batches[a.models]):
            print(m, r[m]["file"], "; ".join(b[:60] for b in r[m]["blockers"]), sep="\t")
    else:
        print(f"{len(r)} definitions not ported yet")
        for b in ORDER:
            ms = batches[b]
            fam = collections.Counter(f for m in ms for f in families(r[m]))
            print(f"{b:4} {len(ms):4}  {dict(fam.most_common(5))}")
