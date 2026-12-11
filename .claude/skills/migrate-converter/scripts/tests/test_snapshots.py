"""Every definition of fixtures/defs.json translates to its script in snapshots/ (or is skipped for
the reason in snapshots/skipped.json).

The fixtures are real definitions of the dump, chosen to cover the extends, converters, meta keys
and configure statements the translators know. After an intended change of the output, check the
changed scripts with `cmp` and rewrite the snapshots: `UPDATE_SNAPSHOTS=1 pytest`."""

import json
import os
from pathlib import Path

import pytest
from conftest import needs_node

from rhaiport.dump import load
from rhaiport.errors import Unsupported
from rhaiport.translate import translate

HERE = Path(__file__).resolve().parent
DEFS = load(HERE / "fixtures" / "defs.json")
SNAPSHOTS = HERE / "snapshots"
SKIPPED = SNAPSHOTS / "skipped.json"


def result(defn) -> tuple[str, str]:
    try:
        script = translate(defn)
    except Unsupported as e:
        return "skip", str(e)
    return script.name, script.text


@needs_node
@pytest.mark.parametrize("defn", DEFS, ids=[d["model"] for d in DEFS])
def test_translation(defn):
    name, text = result(defn)
    skipped = json.loads(SKIPPED.read_text())
    if os.environ.get("UPDATE_SNAPSHOTS"):
        if name == "skip":
            skipped[defn["model"]] = text
        else:
            skipped.pop(defn["model"], None)
            (SNAPSHOTS / name).write_text(text)
        SKIPPED.write_text(json.dumps(skipped, indent=1, ensure_ascii=False) + "\n")
        return
    if name == "skip":
        assert skipped.get(defn["model"]) == text
    else:
        assert defn["model"] not in skipped
        assert (SNAPSHOTS / name).read_text() == text


@needs_node
def test_translation_leaves_the_definition_alone():
    """The light meta becomes the light extend's arguments on a copy, not in the dump."""
    light = next(d for d in DEFS if d["model"] == "QADZ1")  # m.light, tuya.tuyaMagicPacket
    light = {**light, "meta": {"turnsOffAtBrightness1": True}}
    before = json.dumps(light)
    assert "turns_off_at_brightness1: true" in translate(light).text
    assert json.dumps(light) == before
