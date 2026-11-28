//! `action` values as Home Assistant events / device triggers.

use serde_json::Value as Json;

use super::js_string;

/// zigbee2mqtt `ACTION_PATTERNS` (JavaScript named groups).
pub const ACTION_PATTERNS: [&str; 5] = [
    "^(?<button>(?:button_)?[a-z0-9]+)_(?<action>(?:press|hold|single|double)(?:_release)?)$",
    "^(?<action>recall|scene)_(?<scene>[0-9]+)$",
    "^(?<actionPrefix>region_)(?<region>[1-9]|10)_(?<action>enter|leave|occupied|unoccupied)$",
    "^(?<action>dial_rotate)_(?<direction>left|right)_(?<speed>step|slow|fast)$",
    "^(?<action>brightness_step|color_temperature_step|color_saturation_step|color_hue_step)(?:_(?<direction>up|down))?$",
];

/// `parseActionValue(...).action`: the event type of an action value, matching
/// [`ACTION_PATTERNS`] by hand (no regex engine in the binary).
pub(super) fn action_event_type(action: &str) -> String {
    let alnum = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    // <button>_<press|hold|single|double>[_release], button = (button_)?[a-z0-9]+
    for rest in [Some(action), action.strip_prefix("button_")]
        .into_iter()
        .flatten()
    {
        if let Some((button, a)) = rest.split_once('_')
            && alnum(button)
        {
            let base = a.strip_suffix("_release").unwrap_or(a);
            if ["press", "hold", "single", "double"].contains(&base) {
                return a.to_string();
            }
        }
    }
    // <recall|scene>_<n>
    for a in ["recall", "scene"] {
        if action
            .strip_prefix(a)
            .and_then(|r| r.strip_prefix('_'))
            .is_some_and(digits)
        {
            return a.to_string();
        }
    }
    // region_<1..10>_<enter|leave|occupied|unoccupied>
    if let Some((region, a)) = action
        .strip_prefix("region_")
        .and_then(|r| r.split_once('_'))
        && digits(region)
        && (1..=10).contains(&region.parse::<u32>().unwrap_or(0))
        && !region.starts_with('0')
        && ["enter", "leave", "occupied", "unoccupied"].contains(&a)
    {
        return format!("region_{a}");
    }
    // dial_rotate_<left|right>_<step|slow|fast>
    if let Some((direction, speed)) = action
        .strip_prefix("dial_rotate_")
        .and_then(|r| r.split_once('_'))
        && ["left", "right"].contains(&direction)
        && ["step", "slow", "fast"].contains(&speed)
    {
        return "dial_rotate".into();
    }
    // <brightness|color_temperature|color_saturation|color_hue>_step[_up|_down]
    for a in [
        "brightness_step",
        "color_temperature_step",
        "color_saturation_step",
        "color_hue_step",
    ] {
        if let Some(r) = action.strip_prefix(a)
            && (r.is_empty() || r == "_up" || r == "_down")
        {
            return a.to_string();
        }
    }
    // wildcard actions keep their `*`, which `prepareActionEventTypes` filters out
    action.to_string()
}

/// `prepareActionEventTypes`
pub(super) fn action_event_types(values: &[Json]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for v in values {
        let t = action_event_type(&js_string(v));
        if !t.contains('*') && !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// `getActionValueTemplate`
pub(super) fn action_value_template() -> String {
    let patterns = ACTION_PATTERNS
        .iter()
        .map(|p| {
            let groups = p
                .match_indices("(?<")
                .map(|(i, _)| {
                    let rest = &p[i + 3..];
                    format!("\"{}\"", &rest[..rest.find('>').unwrap_or(0)])
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "{{\"pattern\": '{}', \"groups\": [{groups}]}}",
                p.replace("?<", "?P<")
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{% set patterns = [\n{patterns}\n] %}}\n{{% set action_value = value_json.action|default('') %}}\n{{% set ns = namespace(r=[('action', action_value)]) %}}\n{{% for p in patterns %}}\n  {{% set m = action_value|regex_findall(p.pattern) %}}\n  {{% if m[0] is undefined %}}{{% continue %}}{{% endif %}}\n  {{% for key, value in zip(p.groups, m[0]) %}}\n    {{% set ns.r = ns.r|rejectattr(0, 'eq', key)|list + [(key, value)] %}}\n  {{% endfor %}}\n{{% endfor %}}\n{{% if (ns.r|selectattr(0, 'eq', 'actionPrefix')|first) is defined %}}\n  {{% set ns.r = ns.r|rejectattr(0, 'eq', 'action')|list + [('action', ns.r|selectattr(0, 'eq', 'actionPrefix')|map(attribute=1)|first + ns.r|selectattr(0, 'eq', 'action')|map(attribute=1)|first)] %}}\n{{% endif %}}\n{{% set ns.r = ns.r + [('event_type', ns.r|selectattr(0, 'eq', 'action')|map(attribute=1)|first)] %}}\n{{{{dict.from_keys(ns.r|rejectattr(0, 'in', ('action', 'actionPrefix'))|reject('eq', ('event_type', None))|reject('eq', ('event_type', '')))|to_json}}}}"
    )
}
