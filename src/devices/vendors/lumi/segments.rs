//! herdsman `lumiRGBEffectSegments`, `lumiSegmentColors` and `lumiT1MEffect`: the segment
//! addressing of the Aqara LED strip T1 (`lumi.light.acn132`) and ceiling light T1M.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use super::MANUFACTURER_CODE;
use super::light::{encode_rgb_color, rgb_color};
use super::settings::lumi_write;
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::assert_string;
use crate::devices::{
    Action, Extend, Meta, Payload, PayloadExt, SetImpl, SetResult, ToZigbee, ZclAction,
};
use crate::js;
use crate::types::OnOff;

const STRIP: &str = "lumi.light.acn132";

fn set_only(key: &str, set: SetImpl) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        set: Some(set),
        ..Default::default()
    }
}

/// The strip's segments: `Math.round((meta.state.length ?? 2) * 5)` (5 per meter).
#[expect(
    clippy::cast_possible_truncation,
    reason = "JavaScript Math.round; NaN and out of range values fail the integer check"
)]
fn strip_segments(meta: &Meta) -> Result<u32> {
    let length = meta.state.get("length").map_or(2.0, js::number);
    let n = (length * 5.0).round();
    if !n.is_finite() || n < 1.0 || n > f64::from(u32::MAX) {
        bail!(
            "Invalid maxSegments: {}. Must be a positive integer.",
            js::number_to_string(n)
        );
    }
    Ok(n as u32)
}

/// `lumiSegmentParseNumber`
fn parse_number(s: &str, max: u32, context: &str) -> Result<u32> {
    let t = s.trim();
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
        bail!("Invalid {context}: \"{s}\". Must be a positive integer.");
    }
    let n = t.parse::<u64>().unwrap_or(u64::MAX);
    if n < 1 || n > u64::from(max) {
        bail!("{context} out of range: {n}. Valid range is 1-{max}.");
    }
    u32::try_from(n).map_err(|e| anyhow!(e))
}

/// `lumiSegmentExpandRange`: `"start-end"`.
fn expand_range(range: &str, max: u32) -> Result<Vec<u32>> {
    let Some((start, end)) = range.split_once('-').filter(|(_, e)| !e.contains('-')) else {
        bail!(
            "Invalid range format: \"{range}\". Expected format: \"start-end\" (e.g., \"1-10\")."
        );
    };
    let start = parse_number(start, max, &format!("range start in \"{range}\""))?;
    let end = parse_number(end, max, &format!("range end in \"{range}\""))?;
    if start > end {
        bail!(
            "Invalid range: \"{range}\". Start ({start}) must be less than or equal to end ({end})."
        );
    }
    Ok((start..=end).collect())
}

/// `lumiSegmentExpandNamedPattern`; `None` for a part that is no named pattern.
fn named_pattern(part: &str, max: u32) -> Option<Vec<u32>> {
    let (half, third) = (max.div_ceil(2), max.div_ceil(3));
    let run = |start: u32, count: u32| (start..start + count).filter(|n| *n <= max).collect();
    Some(match part {
        "odd" => (0..half).map(|i| i * 2 + 1).collect(),
        "even" => (1..=max / 2).map(|i| i * 2).collect(),
        "first-half" => run(1, half),
        "last-half" => run(max - half + 1, half),
        "first-third" => run(1, third),
        "last-third" => run(max - third + 1, third),
        "middle-third" => run(max / 3 + 1, third),
        _ => return None,
    })
}

/// `lumiSegmentParsePattern`: the sorted segments of a pattern; empty or `"all"` is all of them.
fn parse_pattern(value: &str, max: u32) -> Result<Vec<u32>> {
    let trimmed = value.trim().to_lowercase();
    let parts: Vec<&str> = trimmed
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if trimmed == "all" || parts.is_empty() {
        return Ok((1..=max).collect());
    }
    let mut segments = vec![];
    for part in parts {
        if let Some(s) = named_pattern(part, max) {
            segments.extend(s);
        } else if part.contains('-') {
            segments.extend(expand_range(part, max)?);
        } else {
            segments.push(parse_number(part, max, "segment")?);
        }
    }
    segments.sort_unstable();
    segments.dedup();
    if segments.is_empty() {
        bail!("No valid segments found in pattern: \"{value}\". Valid range is 1-{max}.");
    }
    Ok(segments)
}

/// `lumiGenerateSegmentMask`: one bit per segment, most significant bit first; 4 bytes for the
/// T1M, 8 for the strip (growing like the JavaScript array for segments past them).
fn segment_mask(segments: &[u32], strip: bool, max: u32) -> Result<Vec<u8>> {
    let mut mask = vec![0u8; if strip { 8 } else { 4 }];
    for &seg in segments {
        if seg < 1 || seg > max {
            bail!("Invalid segment: {seg}. Must be 1-{max}");
        }
        let bit = usize::try_from(seg - 1)?;
        if mask.len() <= bit / 8 {
            mask.resize(bit / 8 + 1, 0);
        }
        mask[bit / 8] |= 1 << (7 - bit % 8);
    }
    Ok(mask)
}

/// `lumiRGBEffectSegments`: the segments the strip's effects run on (manuSpecificLumi `0x0530`).
pub fn rgb_effect_segments() -> Extend {
    let set = SetImpl::Native(Arc::new(|_, value, set| {
        let max = strip_segments(&set.meta)?;
        if !value.is_string() && !value.is_null() {
            bail!(
                "effect_segments must be a string, got {}",
                js::type_of(value)
            );
        }
        let segments = parse_pattern(value.as_str().unwrap_or_default(), max)?;
        let mask = segment_mask(&segments, true, max)?;
        Ok(SetResult {
            actions: vec![lumi_write(0x0530, 0x41, json!(mask))],
            state: Payload::from_iter([("effect_segments".into(), value.clone())]),
        })
    }));
    let expose = Expose::text("effect_segments", access::SET)
        .with_description(
            "Segment selection for effects. Formats: '1,2,5' (list), '1-10' (range), '1-5,10-15' (multiple ranges), '1,3,5-8,10' (mixed), 'odd/even/first-half/last-half/first-third/middle-third/last-third' (patterns). Empty = all segments. Each meter = 5 segments (20cm each).",
        )
        .with_category("config");
    Extend {
        exposes: vec![expose],
        to_zigbee: vec![set_only("effect_segments", set)],
        ..Default::default()
    }
}

/// `{segment, color}` items grouped by color, in the order of first appearance.
fn color_groups(value: &Json, max: u32) -> Result<Vec<(Json, Vec<u32>)>> {
    let items = value
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or_else(|| anyhow!("segment_colors must be a non-empty array"))?;
    let mut groups: Vec<(String, Json, Vec<u32>)> = vec![];
    for item in items {
        let (Some(segment), Some(color)) = (
            item.get("segment").filter(|v| js::truthy(v)),
            item.get("color").filter(|v| js::truthy(v)),
        ) else {
            bail!("Each segment must have \"segment\" (1-{max}) and \"color\" {{r, g, b}} fields");
        };
        let segment = js::number(segment);
        if segment < 1.0 || segment > f64::from(max) {
            bail!(
                "Invalid segment: {}. Must be 1-{max}",
                js::number_to_string(segment)
            );
        }
        let channels = ["r", "g", "b"].map(|c| color.get(c).filter(|_| color.is_object()));
        let [Some(r), Some(g), Some(b)] = channels else {
            bail!(
                "Invalid color for segment {}. Expected {{r, g, b}}",
                js::number_to_string(segment)
            );
        };
        let key = json!([r, g, b]).to_string();
        // a NaN segment passes herdsman's range check and sets no bit
        let segment = (segment.fract() == 0.0).then(|| js::to_uint32(segment));
        match groups.iter_mut().find(|(k, ..)| *k == key) {
            Some((.., segments)) => segments.extend(segment),
            None => groups.push((key, color.clone(), segment.into_iter().collect())),
        }
    }
    Ok(groups.into_iter().map(|(_, c, s)| (c, s)).collect())
}

/// `lumiBuildSegmentPacket`
fn segment_packet(
    segments: &[u32],
    color: &Json,
    strip: bool,
    max: u32,
    brightness: f64,
) -> Result<Vec<u8>> {
    let mask = segment_mask(segments, strip, max)?;
    let color = encode_rgb_color(color)?;
    if !strip {
        return Ok([mask, vec![0; 4], color.to_vec()].concat());
    }
    // Math.max(0, Math.min(254, Math.round(brightness))), NaN written as 0
    let brightness = u8::try_from(js::to_uint32(brightness.round().clamp(0.0, 254.0))).unwrap_or(0);
    Ok([
        vec![0x01, 0x01, 0x01, 0x0f, brightness],
        mask,
        color.to_vec(),
        vec![0x00, 0x14],
    ]
    .concat())
}

/// `lumiSegmentColors`: one write per color to the segments having it.
pub fn segment_colors() -> Extend {
    let set = SetImpl::Native(Arc::new(|_, value, set| {
        if value.as_array().is_none_or(Vec::is_empty) {
            bail!("segment_colors must be a non-empty array");
        }
        let model = set.meta.device.model_id.as_deref().unwrap_or_default();
        let strip = model == STRIP;
        let max = match model {
            "lumi.light.acn031" => 20,
            STRIP => strip_segments(&set.meta)?,
            _ => 26,
        };
        let brightness = set.meta.state.get("brightness").map_or(254.0, js::number);
        let attribute = if strip { 1319 } else { 1314 };
        let mut actions = vec![];
        for (color, segments) in color_groups(value, max)? {
            let packet = segment_packet(&segments, &color, strip, max, brightness)?;
            actions.push(lumi_write(attribute, 0x41, json!(packet)));
        }
        let mut state = Payload::from_iter([("segment_colors".into(), value.clone())]);
        if strip {
            state.set("state", OnOff::On);
        }
        Ok(SetResult { actions, state })
    }));
    Extend {
        exposes: vec![segment_colors_expose()],
        to_zigbee: vec![set_only("segment_colors", set)],
        ..Default::default()
    }
}

fn segment_colors_expose() -> Expose {
    let color = rgb_color().with_description("RGB color object");
    let item = Expose::composite("segment_color", "segment_color", access::SET)
        .with_feature(Expose::numeric("segment", access::SET).with_description("Segment number"))
        .with_feature(color);
    Expose::list("segment_colors", access::SET, item)
        .with_description("Set individual segment colors.")
        .with_category("config")
}

/// `lumiT1MEffect`: the T1M's ring effect (manuSpecificLumi `0x051f` on endpoint 1).
pub fn t1m_effect() -> Extend {
    const EFFECTS: [&str; 6] = [
        "flow1",
        "flow2",
        "fading",
        "hopping",
        "breathing",
        "rolling",
    ];
    let set = SetImpl::Native(Arc::new(|_, value, _| {
        let name = assert_string(value, None)?;
        let Some(index) = EFFECTS.iter().position(|e| *e == name) else {
            bail!(
                "Invalid effect: {name}. Must be one of: {}",
                EFFECTS.join(", ")
            );
        };
        let write = ZclAction::write(
            "manuSpecificLumi",
            vec![("1311".into(), Some(0x23), json!(index))],
        )
        .endpoint(1)
        .manufacturer(MANUFACTURER_CODE)
        .disable_response(true);
        Ok(SetResult {
            actions: vec![Action::Zcl(write)],
            state: Payload::from_iter([("effect".into(), value.clone())]),
        })
    }));
    let expose = Expose::enumeration(
        "effect",
        access::SET,
        EFFECTS.iter().map(|e| json!(e)).collect(),
    )
    .with_description("RGB dynamic effect type")
    .with_category("config");
    Extend {
        exposes: vec![expose],
        to_zigbee: vec![set_only("effect", set)],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values worked out from herdsman's `lumiSegmentParsePattern` / `lumiGenerateSegmentMask`.
    #[test]
    fn patterns_and_masks() {
        assert_eq!(parse_pattern("", 10).unwrap(), (1..=10).collect::<Vec<_>>());
        assert_eq!(parse_pattern(" ALL ", 3).unwrap(), vec![1, 2, 3]);
        assert_eq!(
            parse_pattern("1,3,5-8,10", 10).unwrap(),
            vec![1, 3, 5, 6, 7, 8, 10]
        );
        assert_eq!(parse_pattern("odd", 5).unwrap(), vec![1, 3, 5]);
        assert_eq!(parse_pattern("even", 5).unwrap(), vec![2, 4]);
        assert_eq!(parse_pattern("last-half", 5).unwrap(), vec![3, 4, 5]);
        assert_eq!(parse_pattern("middle-third", 10).unwrap(), vec![4, 5, 6, 7]);
        assert_eq!(
            parse_pattern("1-2-3", 10).unwrap_err().to_string(),
            "Invalid range format: \"1-2-3\". Expected format: \"start-end\" (e.g., \"1-10\")."
        );
        assert_eq!(
            parse_pattern("11", 10).unwrap_err().to_string(),
            "segment out of range: 11. Valid range is 1-10."
        );
        assert_eq!(
            parse_pattern("5-2", 10).unwrap_err().to_string(),
            "Invalid range: \"5-2\". Start (5) must be less than or equal to end (2)."
        );
        assert_eq!(
            segment_mask(&[1, 9, 10], true, 10).unwrap(),
            vec![0x80, 0xc0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(segment_mask(&[8], false, 26).unwrap(), vec![0x01, 0, 0, 0]);
    }

    /// Bytes from herdsman's `lumiBuildSegmentPacket` / `lumiEncodeRgbColor` run in node.
    #[test]
    fn segment_packets() {
        let red = json!({"r": 255, "g": 0, "b": 0});
        let t1m = segment_packet(&[1], &red, false, 26, 254.0).unwrap();
        assert_eq!(t1m, vec![0x80, 0, 0, 0, 0, 0, 0, 0, 0xa3, 0xd6, 0x54, 0x7b]);
        let strip = segment_packet(&[2], &red, true, 10, 300.0).unwrap();
        assert_eq!(&strip[..5], &[0x01, 0x01, 0x01, 0x0f, 254]);
        assert_eq!(&strip[5..13], &[0x40, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&strip[13..], &[163, 214, 84, 123, 0x00, 0x14]);
        let green = encode_rgb_color(&json!({"r": 10, "g": 200, "b": 30})).unwrap();
        assert_eq!(green, [76, 49, 150, 89]);
    }
}
