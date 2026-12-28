use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::DeviceStore;
use crate::script::convert::to_json;

fn eval(script: &str) -> Result<Json, String> {
    let (engine, _) = crate::script::engine(Arc::new(DeviceStore::default()));
    engine
        .eval::<rhai::Dynamic>(script)
        .map(|d| to_json(&d))
        .map_err(|e| e.to_string())
}

/// `utils.getFromLookup`: the key as given, lower or upper case; herdsman's error lists the
/// keys (integers ascending, then the others in order).
/// `utils.toNumber(value)` without a property: herdsman's message says "Value".
#[test]
fn to_number_without_property() {
    assert_eq!(eval(r#"to_number("21.5")"#), Ok(json!(21.5)));
    let err = eval(r#"to_number("x")"#).unwrap_err();
    assert!(
        err.contains("Value is not a number, got string (x)"),
        "{err}"
    );
}

/// `v.toString(radix)` and `parseInt(v, radix)`, NaN included (values from Node); NaN stays NaN
/// through `Number(v)` / `String(v)`
#[test]
fn radix_and_nan() {
    let s = |script: &str| eval(script).map(|v| v.as_str().map(str::to_string));
    for (script, expected) in [
        (r#"js_string(js_number("abc"), 16)"#, "NaN"),
        ("js_string(js_parse_int(\"x\"))", "NaN"),
        ("js_string(255, 16)", "ff"),
        ("js_string(-5, 16)", "-5"),
        ("js_string(1.5, 16)", "1.8"),
        ("js_string(70000, 16)", "11170"),
    ] {
        assert_eq!(s(script), Ok(Some(expected.into())), "{script}");
    }
    for (script, expected) in [
        (r#"js_parse_int("aN", 16)"#, 10),
        (r#"js_parse_int("-5", 16)"#, -5),
        (r#"js_parse_int("0N", 16)"#, 0),
    ] {
        assert_eq!(eval(script), Ok(json!(expected)), "{script}");
    }
    // Rhai's float `==` compares with a relative epsilon that makes NaN equal to 0 (not to 1 or
    // to itself): scripts test `is_nan()` first
    let nan = r#"let a = js_parse_int("x"); [js_number(a).is_nan(), a == 0, a == 1, a == a]"#;
    assert_eq!(eval(nan), Ok(json!([true, true, false, false])));
    let err = eval("js_string(1, 37)").unwrap_err();
    assert!(err.contains("radix must be between 2 and 36"), "{err}");
}

/// `typeof v === "number"` and `Number.isInteger(v)`
#[test]
fn number_checks() {
    let check = |f: &str, v: &str| eval(&format!("{f}({v})"));
    for v in ["1", "1.5", "js_number(\"x\")"] {
        assert_eq!(check("is_number", v), Ok(json!(true)), "{v}");
    }
    for v in ["\"1\"", "()", "true"] {
        assert_eq!(check("is_number", v), Ok(json!(false)), "{v}");
    }
    for v in ["1", "-3", "2.0"] {
        assert_eq!(check("is_integer", v), Ok(json!(true)), "{v}");
    }
    for v in ["1.5", "js_number(\"x\")", "1.0 / 0.0", "\"1\"", "()"] {
        assert_eq!(check("is_integer", v), Ok(json!(false)), "{v}");
    }
}

/// `Date.now()` and `getTimezoneOffset()` are read when the script runs, not when it is
/// compiled.
#[test]
fn clock() {
    let (engine, _) = crate::script::engine(Arc::new(DeviceStore::default()));
    let ast = engine.compile("[date_now(), timezone_offset()]").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let before = chrono::Utc::now().timestamp_millis();
    let values = engine.eval_ast::<rhai::Array>(&ast).unwrap();
    let now = values[0].as_int().unwrap();
    assert!((before..=chrono::Utc::now().timestamp_millis()).contains(&now));
    let offset = -i64::from(chrono::Local::now().offset().local_minus_utc()) / 60;
    assert_eq!(values[1].as_int().unwrap(), offset);
}

/// `new Date(ms).toISOString()`, as Node prints it.
#[test]
fn date_iso() {
    assert_eq!(eval("date_iso(0)"), Ok(json!("1970-01-01T00:00:00.000Z")));
    assert_eq!(
        eval("date_iso(1765787400123.9)"),
        Ok(json!("2025-12-15T08:30:00.123Z"))
    );
    assert_eq!(
        eval("date_iso(253402300800000)"),
        Ok(json!("+010000-01-01T00:00:00.000Z"))
    );
    assert_eq!(eval("date_iso(-1)"), Ok(json!("1969-12-31T23:59:59.999Z")));
    assert!(eval("date_iso(9e15)").is_err());
    // `new Date(NaN).toISOString()`: NaN is no time, not 1970
    assert!(eval(r#"date_iso(js_number("x"))"#).is_err());
    assert!(eval(r#"date_iso("x")"#).is_err());
    assert!(eval("date_iso()").unwrap().as_str().unwrap().ends_with('Z'));
}

/// `utils.toLocalISOString(new Date(ms))`: the local time and its offset; with a zone, the time
/// there (2025-12-15T08:30:00.123Z, 2025-07-01T08:30:00Z).
#[test]
fn date_local_iso() {
    let local = model::util::with_utc_offset(-5400, || eval("date_local_iso(1765787400123)"));
    assert_eq!(local, Ok(json!("2025-12-15T07:00:00-01:30")));
    assert!(eval("date_local_iso(9e15)").is_err());
    assert!(eval(r#"date_local_iso(js_number("x"), "Europe/Paris")"#).is_err());
    let paris = |ms: &str| eval(&format!(r#"date_local_iso({ms}, "Europe/Paris")"#));
    assert_eq!(
        paris("1765787400123"),
        Ok(json!("2025-12-15T09:30:00+01:00"))
    );
    assert_eq!(
        paris("1751358600000"),
        Ok(json!("2025-07-01T10:30:00+02:00"))
    );
    let unknown = eval(r#"date_local_iso(0, "Europe/Nowhere")"#).unwrap_err();
    assert!(
        unknown.contains("Invalid time zone specified: Europe/Nowhere"),
        "{unknown}"
    );
    let now = eval("date_local_iso()").unwrap();
    assert_eq!(
        now.as_str().unwrap().len(),
        "2026-12-15T09:30:00+01:00".len()
    );
}

#[test]
fn get_from_lookup() {
    assert_eq!(
        eval(r#"get_from_lookup("ON", #{ off: 0, on: 1 })"#),
        Ok(json!(1))
    );
    assert_eq!(
        eval(r#"get_from_lookup(2, #{ "2": "b", "10": "a" })"#),
        Ok(json!("b"))
    );
    let err = eval(r#"get_from_lookup("x", #{ "10": 1, "2": 2, b: 3 })"#).unwrap_err();
    assert!(err.contains("Key 'x' not found in: [2, 10, b]"), "{err}");
    let err = eval(r#"get_from_lookup("x", [["on", 1], ["off", 0]])"#).unwrap_err();
    assert!(err.contains("Key 'x' not found in: [on, off]"), "{err}");
}

#[test]
fn on_off() {
    assert_eq!(
        eval("[on_off(1), on_off(0), on_off(()), on_off(\"x\"), on_off(false)]"),
        Ok(json!(["ON", "OFF", "OFF", "ON", "OFF"]))
    );
}

/// `v.toFixed(n)` is a string; `JSON.stringify` writes a Rhai map's keys sorted (its order);
/// `!!v`.
#[test]
fn to_fixed_stringify_truthy() {
    assert_eq!(
        eval("[to_fixed((75 - 70) * 1.7, 1), to_fixed(51, 1), to_fixed(1.25, 1)]"),
        Ok(json!(["8.5", "51.0", "1.3"]))
    );
    assert_eq!(
        eval(r#"json_stringify(#{ b: [1, 2.5], a: "x" })"#),
        Ok(json!(r#"{"a":"x","b":[1,2.5]}"#))
    );
    assert_eq!(
        eval(
            r#"[js_truthy(()), js_truthy(0), js_truthy(""), js_truthy(1), js_truthy("0"), js_truthy(false)]"#
        ),
        Ok(json!([false, false, false, true, true, false]))
    );
}

/// herdsman's `utils.assertString` / `assertNumber` wording.
#[test]
fn asserts() {
    assert_eq!(
        eval(r#"assert_string("celsius", "temperature_unit")"#),
        Ok(json!(null))
    );
    let err = eval(r#"assert_string(1, "temperature_unit")"#).unwrap_err();
    assert!(
        err.contains("'temperature_unit' is not a string, got number (1)"),
        "{err}"
    );
    let err = eval(r#"assert_number("1", "x")"#).unwrap_err();
    assert!(err.contains("'x' is not a number, got string (1)"), "{err}");
    // a missing value (herdsman's undefined), with and without the property
    let err = eval(r#"assert_number(#{}.missing)"#).unwrap_err();
    assert!(
        err.contains("Value is not a number, got undefined (undefined)"),
        "{err}"
    );
    assert_eq!(eval(r#"assert_array([1], "zones")"#), Ok(json!(null)));
    let err = eval(r#"assert_array(3, "zones")"#).unwrap_err();
    assert!(
        err.contains("'zones' is not an array, got number (3)"),
        "{err}"
    );
    let err = eval(r#"assert_object("1", "x must be an object")"#).unwrap_err();
    assert!(
        err.contains(r#"x must be an object is not a object, got string ("1")"#),
        "{err}"
    );
    let err = eval("assert_object(3)").unwrap_err();
    assert!(
        err.contains("undefined is not a object, got number (3)"),
        "{err}"
    );
    let err = eval(r#"to_number((), "power_breaker")"#).unwrap_err();
    assert!(
        err.contains("'power_breaker' is not a number, got undefined (undefined)"),
        "{err}"
    );
}

#[test]
fn join() {
    // `[1, 2.5, null, "a"].join("/")` is "1/2.5//a"
    assert_eq!(
        eval(r#"[join([1, 2.5, (), "a"], "/"), join([], ", ")]"#),
        Ok(json!(["1/2.5//a", ""]))
    );
}

#[test]
fn math_fround() {
    // `Math.fround(0.7)`, `Math.fround("1.5")`
    assert_eq!(
        eval(r#"[math_fround(0.7), math_fround("1.5"), math_fround(2)]"#),
        Ok(json!([0.699_999_988_079_071, 1.5, 2]))
    );
}

#[test]
fn time_cluster_attributes() {
    let time = eval("time_cluster_attributes()").unwrap();
    let now = chrono::Utc::now().timestamp() - 946_684_800;
    assert!((time["time"].as_i64().unwrap() - now).abs() <= 2);
    assert_eq!(time["timeStatus"], json!(0b1101));
    assert_eq!(time.as_object().unwrap().len(), 10);
}

/// The optimizer runs a function with constant arguments at compile time and keeps its result: a
/// call that reads the time or logs must stay in the script, to run each time the script does.
#[test]
fn impure_functions_are_not_run_at_compile_time() {
    let (engine, _) = crate::script::engine(Arc::new(DeviceStore::default()));
    let kept = |name: &str, args: &str| {
        let script = format!("fn f() {{ let x = {name}({args}); x }}");
        format!("{:?}", engine.compile(script).unwrap()).contains(name)
    };
    assert!(!kept("math_round", "1.5"), "a pure function is run");
    for (name, args) in [
        ("time_cluster_attributes", ""),
        ("date_now", ""),
        ("timezone_offset", ""),
        ("date_iso", ""),
        ("date_local_iso", ""),
        ("log_debug", r#""text""#),
        ("log_info", r#""text""#),
        ("log_warning", r#""text""#),
        ("log_error", r#""text""#),
    ] {
        assert!(kept(name, args), "{name} is run at compile time");
    }
}

/// `semver.valid(v, loose)` and `semver.compare(a, b, true)`, values from node-semver
#[test]
fn semver_like_node() {
    for (version, loose, strict, compared) in [
        ("1.9.0", true, true, Some(0)),
        ("1.10.3", true, true, Some(1)),
        ("v1.9.1", true, true, Some(1)),
        (" =1.9.2 ", true, false, Some(1)),
        ("1.9", false, false, None),
        ("1.8.9", true, true, Some(-1)),
    ] {
        let valid = |l: bool| eval(&format!("semver_valid({version:?}, {l})"));
        assert_eq!(valid(true), Ok(json!(loose)), "{version}");
        assert_eq!(valid(false), Ok(json!(strict)), "{version}");
        let cmp = eval(&format!(r#"semver_compare({version:?}, "1.9.0", true)"#));
        match compared {
            Some(c) => assert_eq!(cmp, Ok(json!(c)), "{version}"),
            None => assert!(
                cmp.unwrap_err().contains("TypeError: Invalid Version: 1.9"),
                "{version}"
            ),
        }
    }
}

/// `utils.getKey(object, value, fallback, Number)`: the first key (integers ascending, as
/// JavaScript iterates an object) whose value is `===`; values from Node.
#[test]
fn get_key_like_herdsman() {
    for (script, expected) in [
        (r#"get_key(#{ "0": "a", "1": "b" }, "b")"#, json!("1")),
        (
            r#"get_key([["0", "a"], ["1", "b"]], "b", (), "number")"#,
            json!(1),
        ),
        (
            r#"get_key(#{ "10": "x", "2": "x", b: "x" }, "x")"#,
            json!("2"),
        ),
        // `===`: no coercion, but 1 and 1.0 are one number
        (r#"get_key(#{ a: 1 }, "1")"#, Json::Null),
        (r#"get_key(#{ a: 1 }, "1", "fb")"#, json!("fb")),
        (r#"get_key([["a", 1.0], ["b", 1]], 1)"#, json!("a")),
        // the fallback isn't converted
        (
            r#"get_key(#{ "1": "on" }, "off", "off", "number")"#,
            json!("off"),
        ),
        // `for (const key in undefined)`: nothing
        (r#"get_key((), "on", "fb")"#, json!("fb")),
    ] {
        assert_eq!(eval(script), Ok(expected), "{script}");
    }
    let nan = r#"get_key(#{ x: "v" }, "v", (), "number").is_nan()"#;
    assert_eq!(eval(nan), Ok(json!(true)));
    let err = eval(r#"get_key(#{ x: 1 }, 1, (), "string")"#).unwrap_err();
    assert!(err.contains("converts only to a \"number\""), "{err}");
}

/// `${v}` (undefined included), ToInt32 of bit operations and `Math.max`; values from Node.
#[test]
fn template_text_int32_and_max() {
    for (script, expected) in [
        ("js_text(())", json!("undefined")),
        ("js_text(2.0)", json!("2")),
        ("js_text(\"a\")", json!("a")),
        ("js_int(4294967301)", json!(5)),
        ("js_int(js_number(\"x\"))", json!(0)),
        ("js_int(3.9)", json!(3)),
        ("js_int(-3.9)", json!(-3)),
        ("js_int(2147483648)", json!(-2_147_483_648)),
        ("js_int(())", json!(0)),
        ("js_int(\"7\")", json!(7)),
        ("math_max([1, \"3\", 2])", json!(3)),
        ("math_max([1.5, 1])", json!(1.5)),
    ] {
        assert_eq!(eval(script), Ok(expected), "{script}");
    }
    let special = r#"[js_text(math_max([])), math_max([1, "x"]).is_nan()]"#;
    assert_eq!(eval(special), Ok(json!(["-Infinity", true])));
}

/// `text.match(/../)` and `/../.test(value)`; values from Node.
#[test]
fn regular_expressions_like_javascript() {
    let transition = r"`^(\d{1,2}):(\d{2})\/(\d+(\.\d+)?)$`";
    for (script, expected) in [
        (
            format!("regex_match({transition}, \"12:30/21.5\")"),
            json!(["12:30/21.5", "12", "30", "21.5", ".5"]),
        ),
        // a group without a part in the match
        (
            format!("regex_match({transition}, \"12:30/21\")"),
            json!(["12:30/21", "12", "30", "21", null]),
        ),
        (
            format!("regex_match({transition}, \"12:3/21\")"),
            Json::Null,
        ),
        (
            r#"regex_match(`\d`, "a1b2", "g")"#.into(),
            json!(["1", "2"]),
        ),
        (r#"regex_match(`\d`, "ab", "g")"#.into(), Json::Null),
        (r#"regex_match("b", "ABC", "i")"#.into(), json!(["B"])),
        // `\d` is ASCII only, as in JavaScript
        (r#"regex_match(`\d`, "١")"#.into(), Json::Null),
        // the value as `String(value)`
        (r#"regex_test("x", ())"#.into(), json!(false)),
        (r#"regex_test("^und", ())"#.into(), json!(true)),
        (r#"regex_test("^1", 12)"#.into(), json!(true)),
    ] {
        assert_eq!(eval(&script), Ok(expected), "{script}");
    }
    let err = eval(r#"regex_test("(", "a")"#).unwrap_err();
    assert!(err.contains("Invalid regular expression: /(/"), "{err}");
    let err = eval(r#"regex_test("a", "a", "g")"#).unwrap_err();
    assert!(err.contains("Invalid flags 'g'"), "{err}");
}

/// `String(v).padStart(2, "0")` and `v.toString(16).padStart(4, "0")` (values from Node): a
/// negative or fractional value keeps its sign and decimals, and `padStart` without a fill pads
/// with spaces
#[test]
fn pad_start() {
    let script = r#"[
        js_string(5).pad_start(2, "0"), js_string(-5).pad_start(2, "0"),
        js_string(2.5).pad_start(2, "0"), js_string(10.0).pad_start(2, "0"),
        js_string(255, 16).pad_start(4, "0"), "abc".pad_start(10, "foo"), "7".pad_start(3),
        "abc".pad_start(-1, "0"), "abc".pad_start(5, "")
    ]"#;
    assert_eq!(
        eval(script),
        Ok(json!([
            "05",
            "-5",
            "2.5",
            "10",
            "00ff",
            "foofoofabc",
            "  7",
            "abc",
            "abc"
        ]))
    );
}
