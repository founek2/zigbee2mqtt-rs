import pytest

from rhaiport.errors import Unsupported
from rhaiport.js import block, js_obj, normalize, split_top, statement_end
from rhaiport.paths import brand_folder, script_name
from rhaiport.rhai import call, indent, q, rhai_map


def test_q_escapes_what_rhai_needs():
    assert q('a"b\\c') == '"a\\"b\\\\c"'
    assert q("x\ny\tz\r") == '"x\\ny\\tz\\r"'
    # Rhai has no \f / \b: control characters as \u escapes
    assert q("\x0c\x08") == '"\\u000c\\u0008"'
    assert q("°C µg/m³") == '"°C µg/m³"'


def test_rhai_map_and_call():
    assert rhai_map({"a": [1, True, None], "b": {"c": "d"}}) == '#{ "a": [1, true, null], "b": #{ "c": "d" } }'
    assert call("identify", []) == "identify()"
    assert call("identify", ["is_sleepy: true"]) == "identify(#{ is_sleepy: true })"
    assert indent("a\nb", 4) == "a\n    b"


def test_split_top_keeps_nested_separators():
    assert split_top("a || f(b || c) || [d || e]", " || ") == ["a", "f(b || c)", "[d || e]"]


def test_js_obj_reads_herdsman_literals():
    assert js_obj("{ min: constants.repInterval.MINUTE, max: 0x10, change: 1, }") == {"min": 60, "max": 16, "change": 1}
    assert js_obj('["genBasic", "genOnOff"]') == ["genBasic", "genOnOff"]
    with pytest.raises(Unsupported, match="object literal"):
        js_obj("{ a: f() }")


def test_blocks_and_statements():
    assert block("x { a { b } c } d", 2) == (" a { b } c ", 15)
    assert statement_end("a(); b();", 0) == 4
    with pytest.raises(Unsupported, match="no statement end"):
        statement_end("a()", 0)
    assert normalize("a  // comment\n   b") == "a b"


@pytest.mark.parametrize(
    ("vendor", "folder"),
    [
        ("SONOFF", "sonoff"),
        ("Nobé", "nobe"),
        ("SMaBiT (Bitron Video)", "smabit_bitron_video"),
        ("Third Reality, Inc", "third_reality"),
        ("ROBB smarrt", "robb"),
        ("Aurora", "aurora_lighting"),
    ],
)
def test_brand_folder(vendor, folder, tmp_path):
    assert brand_folder(vendor, tmp_path) == folder


def test_brand_folder_keeps_an_older_spelling(tmp_path):
    (tmp_path / "sinop").mkdir()
    assert brand_folder("Sinopé", tmp_path) == "sinop"
    (tmp_path / "sinope").mkdir()
    assert brand_folder("Sinopé", tmp_path) == "sinope"


def test_script_name():
    assert script_name("TS0601_heat_meter") == "ts0601_heat_meter.rhai"
    assert script_name("6735/6736/6737") == "6735_6736_6737.rhai"
