//! `tz.scene_add`: a scene from the given state, as genScenes extension field sets.

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use super::{
    COLOR, Entity, INVALID_FIELD, LEVEL, NOT_FOUND, ON_OFF, SUCCESS, WINDOW_COVERING, checked,
    name_of, new_scene_key, result, scene_id,
};
use crate::devices::light::{Color, Xy, clamp_color_temp, color_temp_range, map_number_range};
use crate::devices::utils::{assert_number, assert_object, assert_string};
use crate::devices::{
    Action, DefinitionFlags, Payload, SceneChange, SceneState, SetMeta, SetResult, number_json,
};
use crate::protocol::zcl::specific::ExtensionFieldSet;
use crate::protocol::zcl::specific::gen_scenes::{Add, EnhancedAdd, Remove};

/// A value of an extension field set (herdsman writes it with the attribute's type).
fn field(n: f64) -> u16 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "converter math saturating like the frame writer"
    )]
    let v = n.round() as u16;
    v
}

/// x / y scaled to the 0..65535 of the color cluster.
fn xy_fields(xy: Xy) -> Vec<u16> {
    let scale = |v: f64| field(map_number_range(v, 0.0, 1.0, 0.0, 65535.0, 0));
    vec![scale(xy.0), scale(xy.1)]
}

/// `tz.scene_add`: `{ID, name?, group_id?, transition?, state?, brightness?, position?,
/// color_temp? | color?}`.
pub(super) fn add(value: &Json, set: &SetMeta, flags: DefinitionFlags) -> Result<SetResult> {
    let v = assert_object(value, None)?;
    let id = scene_id(v.get("ID").unwrap_or(&Json::Null), Some("ID"))?;
    let given = |k: &str| v.get(k).filter(|x| !x.is_null());
    if given("color_temp").is_some() && given("color").is_some() {
        bail!("Don't specify both 'color_temp' and 'color'");
    }
    let entity = Entity::of(set);
    let key = new_scene_key(id, entity.scene_group(value)?)?;
    let transition = given("transition").and_then(Json::as_f64).unwrap_or(0.0);
    let (extensionfieldsets, state) = scene_fields(v, set, entity, flags)?;
    let remove = Remove {
        groupid: key.group_id,
        sceneid: key.scene_id,
    };
    let add_error = "Scene add not successful";
    let add = if transition.fract() == 0.0 {
        checked(
            &Add {
                groupid: key.group_id,
                sceneid: key.scene_id,
                transtime: field(transition),
                scenename: String::new(),
                extensionfieldsets,
            },
            &[SUCCESS],
            add_error,
        )
    } else {
        checked(
            &EnhancedAdd {
                groupid: key.group_id,
                sceneid: key.scene_id,
                transtime: field((transition * 10.0).floor()),
                scenename: String::new(),
                extensionfieldsets,
            },
            &[SUCCESS],
            add_error,
        )
    };
    Ok(result(vec![
        checked(
            &remove,
            &[SUCCESS, INVALID_FIELD, NOT_FOUND],
            "Scene add unable to remove existing scene",
        ),
        add,
        Action::Scene {
            endpoint: entity.endpoint(),
            change: SceneChange::Save {
                key,
                name: name_of(value),
                state: SceneState::Given(state),
            },
        },
    ]))
}

/// The extension field sets of `scene_add` and the state the scene restores.
fn scene_fields(
    v: &Payload,
    set: &SetMeta,
    entity: Entity,
    flags: DefinitionFlags,
) -> Result<(Vec<ExtensionFieldSet>, Payload)> {
    let mut sets = vec![];
    let mut state = Payload::new();
    let mut push = |cluster_id: u16, values: Vec<u16>| {
        sets.push(ExtensionFieldSet { cluster_id, values });
    };
    for (attribute, val) in v {
        match attribute.as_str() {
            "state" => {
                let s = assert_string(val, Some("state"))?;
                push(ON_OFF, vec![u16::from(s.eq_ignore_ascii_case("on"))]);
                state.insert("state".into(), json!(s.to_uppercase()));
            }
            "brightness" => {
                push(LEVEL, vec![field(assert_number(val, Some("brightness"))?)]);
                state.insert("brightness".into(), val.clone());
            }
            "position" => {
                let position = assert_number(val, Some("position"))?;
                let option = set
                    .meta
                    .options
                    .get("invert_cover")
                    .is_some_and(crate::js::truthy);
                let invert = entity.flag(flags, |f| f.cover_inverted) != option;
                let position = if invert { 100.0 - position } else { position };
                push(WINDOW_COVERING, vec![field(position)]);
                state.insert("position".into(), val.clone());
            }
            "color_temp" => {
                let mireds = assert_number(val, Some("color_temp"))?;
                let mireds = clamp_color_temp(mireds, color_temp_range(set));
                let xy = Xy::from_mireds(mireds)
                    .ok_or_else(|| anyhow!("Invalid color_temp '{mireds}'"))?;
                push(COLOR, xy_fields(xy));
                state.insert("color_mode".into(), json!("color_temp"));
                state.insert("color_temp".into(), number_json(mireds));
            }
            "color" => {
                // `JSON.parse(val)` when it is JSON text
                let parsed = val
                    .as_str()
                    .and_then(|s| serde_json::from_str::<Json>(s).ok())
                    .unwrap_or_else(|| val.clone());
                match Color::from_converter_arg(&parsed)? {
                    Color::Xy(xy) => {
                        push(COLOR, xy_fields(xy));
                        state.insert("color_mode".into(), json!("xy"));
                        state.insert(
                            "color".into(),
                            json!({"x": number_json(xy.0), "y": number_json(xy.1)}),
                        );
                    }
                    Color::Hsv(hsv) => {
                        let corrected = hsv.color_corrected(set.meta.options);
                        if entity.flag(flags, |f| f.supports_enhanced_hue) {
                            let h = map_number_range(
                                corrected.hue.unwrap_or(0.0),
                                0.0,
                                360.0,
                                0.0,
                                65535.0,
                                0,
                            );
                            let s = map_number_range(
                                corrected.saturation.unwrap_or(0.0),
                                0.0,
                                100.0,
                                0.0,
                                254.0,
                                0,
                            );
                            push(COLOR, vec![0, 0, field(h), field(s), 0, 0, 0, 0]);
                        } else {
                            push(COLOR, xy_fields(corrected.to_xy()));
                        }
                        state.insert("color_mode".into(), json!("hs"));
                        state.insert("color".into(), Json::Object(hsv.to_hs_object()));
                    }
                    // herdsman's scene_add only handles xy and hsv colors
                    Color::Rgb(_) => {}
                }
            }
            _ => {}
        }
    }
    Ok((sets, state))
}
