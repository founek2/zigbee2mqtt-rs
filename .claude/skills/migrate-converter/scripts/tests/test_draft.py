"""Drafts (`translate(.., draft=True)`): each part that doesn't translate is a marked gap with
herdsman's source, in its place; everything else is translated as without a draft."""

import pytest
from conftest import needs_node
from test_snapshots import DEFS, HERE

from rhaiport.dump import load
from rhaiport.errors import Unsupported
from rhaiport.translate import translate

BY_MODEL = {d["model"]: d for d in load(HERE / "fixtures" / "defs.json")}


def draft(model: str) -> str:
    return translate(BY_MODEL[model], draft=True).text


def gaps(text: str) -> list[str]:
    return [line.strip() for line in text.splitlines() if "// TODO(port): " in line]


@needs_node
def test_a_translatable_definition_drafts_to_its_script():
    d = next(d for d in DEFS if d["model"] == "QADZ1")
    text = translate(d, draft=True).text
    header, _, rest = text.partition("this line.\n")
    assert header.startswith("// DRAFT (rhaiport draft): 0 gaps marked TODO(port).")
    assert rest == translate(d).text


@needs_node
def test_a_local_converter_is_a_gap_with_its_source():
    with pytest.raises(Unsupported):
        translate(BY_MODEL["ITCMDR_Click"])
    text = draft("ITCMDR_Click")
    assert text.startswith("// DRAFT (rhaiport draft): 2 gaps marked TODO(port).")
    assert gaps(text)[0] == (
        '// TODO(port): local converter { cluster: "genMultistateInput", type: ["readResponse", "attributeReport"] }'
    )
    # the source, dedented, then the converters that translate
    assert '        // |     const action = lookup[clicks] ? lookup[clicks] : "many";\n' in text
    assert "        // | }\n        fz::battery(),\n" in text


@needs_node
def test_configure_keeps_the_statements_that_translate():
    text = draft("ITCMDR_Click")
    configure = text[text.index("    configure: [") :]
    assert configure.startswith('    configure: [\n        zcl::bind("genPowerCfg", #{ endpoint: 1 }),\n')
    assert "// | device.endpoints.forEach(async (ep) => {" in configure


@needs_node
def test_a_datapoint_with_an_inline_function_is_a_gap_among_the_rows():
    text = draft("1443ZK")
    assert gaps(text) == ["// TODO(port): value converter function"]
    rows = text[text.index("tuya::datapoints([") :]
    assert '[3, "running_state",' in rows
    assert '// | [4, "current_heating_setpoint", { from: (value) =>' in rows
    assert '[5, "local_temperature", "divideBy10"],' in rows


@needs_node
def test_an_extend_is_a_gap_with_its_call_and_what_it_adds():
    # one of the extends a vendor function returned (nodon.nodonPilotWire's extend 1 is ported:
    # the same, under the name of one that isn't)
    d = next(d for d in DEFS if d["model"] == "SIN-4-FP-21_EQU")
    extend = [{**e, "name": "nodon.notPorted"} if e.get("part") == 1 else e for e in d["extend"]]
    text = translate({**d, "extend": extend}, draft=True).text
    assert gaps(text) == ["// TODO(port): extend nodon.notPorted[1]"]
    assert "// | nodon.notPorted(true), its extend 1\n" in text
    # an object literal in the definition
    text = draft("4566700")
    assert "// TODO(port): extend UNKNOWN" in gaps(text)
    assert "// | an extend of src/devices/namron.ts adding:\n" in text
    assert "// | configure: async (device, coordinatorEndpoint) => {\n" in text
    # a device file's own function, with its source
    d = next(d for d in DEFS if d["model"] == "QADZ1")
    own = {"name": "control4.sr260", "args": [], "source": "() => {\n        return { fromZigbee: [] };\n    }"}
    text = translate({**d, "extend": [*d["extend"], own]}, draft=True).text
    assert gaps(text) == ["// TODO(port): extend control4.sr260"]
    assert "// | control4.sr260(), defined as:\n        // | () => {\n        // |     return" in text


@needs_node
def test_an_on_event_is_a_gap():
    text = draft("AU-A1ZBR1GW")
    assert gaps(text)[0] == "// TODO(port): onEvent"
    assert '// |     if (event.type === "deviceAnnounce") {' in text


@needs_node
def test_a_meta_key_that_does_not_translate_is_a_gap():
    d = next(d for d in DEFS if d["model"] == "QADZ1")
    odd = {**d, "meta": {**(d["meta"] or {}), "overrideHaDiscoveryPayload": {"fn": "(payload) => {}"}}}
    with pytest.raises(Unsupported):
        translate(odd)
    text = translate(odd, draft=True).text
    assert gaps(text) == ["// TODO(port): meta ['overrideHaDiscoveryPayload']"]
    assert "    // | meta.overrideHaDiscoveryPayload = (payload) => {}\n" in text
    # the rest as without the key
    without = text.partition("this line.\n")[2]
    assert (
        without.replace("    // TODO(port): meta ['overrideHaDiscoveryPayload']\n", "").replace(
            "    // | meta.overrideHaDiscoveryPayload = (payload) => {}\n", ""
        )
        == translate(d).text
    )
