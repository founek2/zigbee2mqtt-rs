//! herdsman `tuya.valueConverter.<name>` defined as `valueConverterBasic.lookup({..})`
//! (generated from lib/tuya.js of zigbee-herdsman-converters 26.125.0).

use super::value_converters::LookupValue::{self, Bool, Enum, Number};

/// The lookup of a named converter, in herdsman's order.
pub(super) fn named_lookup(name: &str) -> Option<&'static [(&'static str, LookupValue)]> {
    Some(match name {
        "onOffEnumOn1" => &[("ON", Enum(1)), ("OFF", Enum(0))],
        "onOffEnumOn0" => &[("ON", Enum(0)), ("OFF", Enum(1))],
        "switchType" => &[
            ("momentary", Enum(0)),
            ("toggle", Enum(1)),
            ("state", Enum(2)),
        ],
        "switchTypeCurtain" => &[
            ("flip-switch", Enum(0)),
            ("sync-switch", Enum(1)),
            ("button-switch", Enum(2)),
            ("button2-switch", Enum(3)),
        ],
        "switchTypeButton" => &[("release", Enum(0)), ("press", Enum(1))],
        "switchType2" => &[
            ("toggle", Enum(0)),
            ("state", Enum(1)),
            ("momentary", Enum(2)),
        ],
        "backlightModeOffNormalInverted" => {
            &[("off", Enum(0)), ("normal", Enum(1)), ("inverted", Enum(2))]
        }
        "backlightModeOffLowMediumHigh" => &[
            ("off", Enum(0)),
            ("low", Enum(1)),
            ("medium", Enum(2)),
            ("high", Enum(3)),
        ],
        "lightType" => &[
            ("led", Number(0.0)),
            ("incandescent", Number(1.0)),
            ("halogen", Number(2.0)),
        ],
        "switchMode" => &[("switch", Enum(0)), ("scene", Enum(1))],
        "switchMode2" => &[("switch", Enum(0)), ("curtain", Enum(1))],
        "lightMode" => &[
            ("normal", Enum(0)),
            ("on", Enum(1)),
            ("off", Enum(2)),
            ("flash", Enum(3)),
        ],
        "level" => &[("low", Enum(1)), ("normal", Enum(0)), ("high", Enum(2))],
        "pumpMode" => &[("supply", Bool(true)), ("drainage", Bool(false))],
        "pumpControl" => &[("auto", Bool(true)), ("manual", Bool(false))],
        "fertility" => &[
            ("normal", Enum(0)),
            ("lower", Enum(1)),
            ("low", Enum(2)),
            ("middle", Enum(3)),
            ("high", Enum(4)),
            ("higher", Enum(5)),
        ],
        "temperature_humidity_alarm" => &[
            ("lower_alarm", Enum(0)),
            ("upper_alarm", Enum(1)),
            ("cancel", Enum(2)),
        ],
        "coverAction" => &[
            ("OPEN", Enum(0)),
            ("STOP", Enum(1)),
            ("CLOSE", Enum(2)),
            ("CONTINUE", Enum(3)),
        ],
        "motorState" => &[
            ("opening", Enum(0)),
            ("closing", Enum(1)),
            ("stopped", Enum(2)),
        ],
        "motorDirectionSide" => &[("left", Enum(0)), ("right", Enum(1))],
        "coverType" => &[
            ("roman_pole", Enum(0)),
            ("roller_blind", Enum(1)),
            ("canopy_curtain", Enum(2)),
            ("roman_blind", Enum(3)),
            ("honeycomb_curtain", Enum(4)),
        ],
        "coverLimit" => &[
            ("set_up", Enum(0)),
            ("set_down", Enum(1)),
            ("delete_up", Enum(2)),
            ("delete_down", Enum(3)),
            ("delete_both", Enum(4)),
        ],
        "clickControl" => &[("up", Enum(0)), ("down", Enum(1))],
        "selfTestResult" => &[
            ("checking", Number(0.0)),
            ("success", Number(1.0)),
            ("failure", Number(2.0)),
            ("others", Number(3.0)),
        ],
        _ => return None,
    })
}
