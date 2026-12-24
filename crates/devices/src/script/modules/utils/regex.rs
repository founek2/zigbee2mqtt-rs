//! JavaScript's regular expressions for scripts: `/pattern/flags.test(value)` as
//! `regex_test(pattern, value, flags)` and `text.match(/pattern/flags)` as
//! `regex_match(pattern, text, flags)`. Write the pattern as a back-tick string, which keeps its
//! backslashes: `` regex_match(`^(\d{1,2}):(\d{2})$`, text) ``.
//!
//! The engine is `regex_lite`: like JavaScript, `\d`, `\w` and `\b` are ASCII only. It has no
//! lookaround or backreferences, which then fail as an invalid pattern.

use regex_lite::{Regex, RegexBuilder};
use rhai::{Array, Dynamic, Engine};

use crate::script::RhaiResult;

/// `/pattern/flags`, and whether it is global. The flags are JavaScript's `i`, `m` and `s`, and
/// `g` where `global` allows it (`match`).
fn compile(pattern: &str, flags: &str, global: bool) -> RhaiResult<(Regex, bool)> {
    let mut builder = RegexBuilder::new(pattern);
    let mut is_global = false;
    for flag in flags.chars() {
        match flag {
            'i' => _ = builder.case_insensitive(true),
            'm' => _ = builder.multi_line(true),
            's' => _ = builder.dot_matches_new_line(true),
            'g' if global => is_global = true,
            _ => {
                let supported = if global { "g, i, m, s" } else { "i, m, s" };
                return Err(format!(
                    "SyntaxError: Invalid flags '{flags}' (supported: {supported})"
                )
                .into());
            }
        }
    }
    let regex = builder
        .build()
        .map_err(|e| format!("SyntaxError: Invalid regular expression: /{pattern}/{flags}: {e}"))?;
    Ok((regex, is_global))
}

/// `/pattern/flags.test(value)`, `value` as `String(value)` makes it.
fn test(pattern: &str, value: &Dynamic, flags: &str) -> RhaiResult<bool> {
    let text = super::js_values::js_text(value);
    Ok(compile(pattern, flags, false)?.0.is_match(&text))
}

/// `text.match(/pattern/flags)`: `()` without a match; else the match and its groups (`()` for
/// a group that took no part), with `g` every match.
fn matched(pattern: &str, text: &str, flags: &str) -> RhaiResult<Dynamic> {
    let (regex, global) = compile(pattern, flags, true)?;
    let found: Array = if global {
        let all = regex.find_iter(text);
        all.map(|m| m.as_str().into()).collect()
    } else {
        let Some(captures) = regex.captures(text) else {
            return Ok(Dynamic::UNIT);
        };
        let group = |m: Option<regex_lite::Match>| m.map_or(Dynamic::UNIT, |m| m.as_str().into());
        captures.iter().map(group).collect()
    };
    Ok(if found.is_empty() {
        Dynamic::UNIT
    } else {
        found.into()
    })
}

pub(super) fn register(engine: &mut Engine) {
    engine.register_fn("regex_test", |pattern: &str, value: Dynamic| {
        test(pattern, &value, "")
    });
    engine.register_fn(
        "regex_test",
        |pattern: &str, value: Dynamic, flags: &str| test(pattern, &value, flags),
    );
    engine.register_fn("regex_match", |pattern: &str, text: &str| {
        matched(pattern, text, "")
    });
    engine.register_fn("regex_match", |pattern: &str, text: &str, flags: &str| {
        matched(pattern, text, flags)
    });
}
