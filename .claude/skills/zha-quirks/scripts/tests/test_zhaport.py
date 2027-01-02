"""zhaport on four pinned quirks of zha-quirks 2.6.0 and their zigbee2mqtt definitions
(herdsman-converters 26.139.0): the fixtures are dump_registry.py's and dump.js's output."""

from zhaport import compare, herdsman, zha
from zhaport.cli import platform_rules


def entry(file):
    return next(e for e in zha.entries() if e["at"].startswith(file))


def by_key(features):
    return {f.key: f for f in features}


def test_find_by_model_manufacturer_or_part():
    assert [e["at"] for e in zha.find("TS0207")] == ["zhaquirks/tuya/tuya_rain.py:44"]
    assert [e["at"] for e in zha.find("_TZ3210_p68kms0l")] == ["zhaquirks/tuya/tuya_rain.py:44"]
    assert [e["at"] for e in zha.find("pico")] == ["zhaquirks/aeotec/pico_switch.py:78"]
    assert zha.find("nothing like it") == []


def test_kinds():
    assert zha.kind_of(entry("zhaquirks/tuya/tuya_rain.py")) == "v2 quirk"
    assert zha.kind_of(entry("zhaquirks/centralite/cl_3130.py")) == "v1 quirk"


def test_tuya_datapoints_and_their_entities():
    """tuya_rain.py: dp 4 battery and dp 101 illuminance go to standard clusters; 102-104 are
    entities of the Tuya cluster; 105 is both (tuya_dp_multi)."""
    e = entry("zhaquirks/tuya/tuya_rain.py")
    assert sorted(zha.datapoints(e)) == [4, 101, 102, 103, 104, 105]
    f = zha.features(e)
    keyed = {}
    for x in f:
        keyed.setdefault(x.key, []).append(x)
    assert [x.kind for x in keyed[("dp", 4)]] == ["mapped"]
    assert keyed[("dp", 4)][0].name == "power.battery_percentage_remaining"
    assert keyed[("dp", 101)][0].detail.startswith("lambda x: 10000 * math.log10(x) + 1")
    dp102 = keyed[("dp", 102)][0]
    assert (dp102.name, dp102.kind, dp102.access, dp102.unit) == (
        "average_light_intensity_20mins",
        "numeric",
        "r",
        "lx",
    )
    assert keyed[("dp", 104)][0].kind == "binary"
    assert {x.kind for x in keyed[("dp", 105)]} == {"numeric"}


def test_zcl_entities_resolve_attribute_ids():
    """pico_switch.py: the switch type enum of the custom cluster 0xFD00, on endpoints 2 and 3."""
    f = [x for x in zha.features(entry("zhaquirks/aeotec/pico_switch.py")) if x.key == ("zcl", 0xFD00, 0x0000)]
    assert [x.endpoint for x in f] == [2, 3]
    assert f[0].kind == "enum" and f[0].access == "rw"
    assert f[0].values == {"Toggle": 0, "Momentary": 1, "Auto_Detect": 4}
    local = [x for x in zha.features(entry("zhaquirks/aeotec/pico_switch.py")) if x.key == ("zcl", 0xFD00, 0x0011)]
    assert local[0].values == {"on": 1, "off": 0}


def test_platform_rules_by_model_and_cluster():
    """ZHA's own Aqara P1 entities match lumi.motion.ac02 by model; its virtual helpers don't
    count, nor a manufacturer-only rule for a cluster the device doesn't get."""
    e = entry("zhaquirks/xiaomi/aqara/motion_ac02.py")
    rules = platform_rules(zha.pairs_of(e), e)
    names = sorted(r["class"].rsplit(".", 1)[-1] for r in rules)
    assert names == ["AqaraMotionDetectionInterval", "AqaraMotionSensitivity", "P1MotionTriggerIndicatorSwitch"]
    keys = {f.key for f in zha.rule_features(e, rules)}
    assert ("zcl", 0xFCC0, 0x0152) in keys  # trigger_indicator, resolved through the quirk's cluster


def test_herdsman_features(herdsman_defs, zcl):
    f, unmapped = herdsman.features(herdsman_defs["RB-SRAIN01"], zcl)
    k = by_key(f)
    assert (k[("dp", 102)].name, k[("dp", 102)].unit) == ("illuminance_average_20min", "mV")
    assert k[("dp", 104)].detail == "trueFalse1"
    assert ("zcl", 0x0001, 0x0021) in k  # m.battery
    assert unmapped == []
    _, unmapped = herdsman.features(herdsman_defs["RTCGQ14LM"], zcl)
    assert "fz lumi.fromZigbee.lumi_specific" in unmapped


def test_compare_marks_differences(herdsman_defs, zcl):
    """The rain sensor: ZHA reads dp 102/103 in lux, zigbee2mqtt in mV; dp 104 is the same; dp 101
    is mapped to ZHA's illuminance cluster (by hand); m.battery is a standard cluster."""
    other, _ = herdsman.features(herdsman_defs["RB-SRAIN01"], zcl)
    rows = {r.key: r for r in compare.join(zha.features(entry("zhaquirks/tuya/tuya_rain.py")), other)}
    assert rows[("dp", 102)].status == "differs" and rows[("dp", 102)].notes == ["unit lx / mV"]
    assert rows[("dp", 104)].status == "same"
    assert rows[("dp", 101)].status == "by hand"
    assert rows[("zcl", 0x0001, 0x0021)].status == "standard"
    keys = list(rows)
    assert keys.index(("dp", 4)) < keys.index(("dp", 101)) < keys.index(("zcl", 0x0001, 0x0021))
    table = compare.render(list(rows.values()), "zigbee2mqtt")
    assert "| ≠ | dp 102 |" in table


def test_compare_zcl_only_zha(herdsman_defs, zcl):
    """ZGA002: zigbee2mqtt has none of the switch configuration cluster's settings."""
    other, _ = herdsman.features(herdsman_defs["ZGA002"], zcl)
    rows = {r.key: r for r in compare.join(zha.features(entry("zhaquirks/aeotec/pico_switch.py")), other)}
    assert rows[("zcl", 0xFD00, 0x0000)].status == "only ZHA"
    assert rows[("zcl", 0x0006, 0x0000)].status == "standard"


def test_scale_range_and_values_differences():
    a = zha.Feature(key=("zcl", 1, 2), name="x", kind="numeric", access="rw", unit="s", factor=0.1, range=(0, 10, 1))
    b = zha.Feature(key=("zcl", 1, 2), name="x", kind="numeric", access="r", unit="min", factor=0.01, range=(0, 20, 1))
    assert compare.differences([a], [b]) == [
        "unit s / min",
        "scale ×0.1 / ×0.01",
        "range 0..10 step 1 / 0..20 step 1",
        "access rw / r",
    ]
    e1 = zha.Feature(key=("dp", 1), name="m", kind="enum", values={"a": 0, "b": 1})
    e2 = zha.Feature(key=("dp", 1), name="m", kind="enum", values={"a": 0, "c": 2})
    assert compare.differences([e1], [e2]) == ["raw values [0, 1] / [0, 2]"]


def test_snake_and_name_matching():
    assert compare.snake("switchType") == "switch_type"
    assert compare.snake("Local control") == "local_control"
    zha_f = [
        zha.Feature(key=("zcl", 0xFD00, 0), name="switch_type_id", kind="enum", extra={"attribute": "switch_type"})
    ]
    ours = [zha.Feature(key=("name", "switch_type"), name="switch_type", kind="enum")]
    compare.match_by_name(zha_f, ours)
    assert zha_f[0].key == ("name", "switch_type")
