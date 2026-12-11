//! herdsman functions translated by hand (`rhaiport/translations/` of the migrate-converter skill) or into data: extend
//! arguments (`fzConvert` replacing the extend's converter, a `scale` function of a read-only
//! numeric) and definition meta that is a function of the device (a device condition). Expected
//! values come from herdsman's JavaScript run in Node.

use serde_json::json;

use super::*;

/// IKEA E2134 `ikeaMotionSensorTriggerMode`: its `fzConvert` publishes `lux_value` for any
/// report of the cluster, "always" when `onOnlyWhenDark` is missing.
#[test]
fn ikea_trigger_mode_fz_convert() {
    let reg = registry();
    let dev = device("VALLHORN Wireless Motion Sensor");
    let def = def_of(&reg, &dev, "E2134");
    let cluster = "manuSpecificIkeaMotionSensor";
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(cluster, "attributeReport", json!({"onOnlyWhenDark": 1}))
        ),
        json!({"lux_value": "only_when_dark"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(cluster, "readResponse", json!({"onTime": 30}))
        ),
        json!({"lux_value": "always", "timer": 30})
    );
}

/// ZG-303Z-z: both humidity extends read msRelativeHumidity, the air humidity only from
/// endpoint 1 and the soil moisture only from endpoint 2.
#[test]
fn soil_sensor_fz_convert_by_endpoint() {
    let reg = registry();
    let dev = device("ZG-303Z-z");
    let def = def_of(&reg, &dev, "ZG-303Z-z");
    let report = |endpoint| ZclMessage {
        endpoint,
        ..msg(
            "msRelativeHumidity",
            "attributeReport",
            json!({"measuredValue": 5512}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, report(1)),
        json!({"humidity": 55.12})
    );
    assert_eq!(
        convert(&reg, &def, &dev, report(2)),
        json!({"soil_moisture": 55.12})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("msRelativeHumidity", "attributeReport", json!({}))
        ),
        json!({})
    );
}

/// Candeo C-ZB-SEMO: illuminance through its own `luxScale` (a script closure), at least 1, then
/// herdsman's post-processing (`illuminance` has 0 decimals unless `illuminance_precision` says
/// otherwise); `illuminance_raw` still comes with the option.
#[test]
fn illuminance_scale_function() {
    let reg = registry();
    let dev = tuya_device("C-ZB-SEMO", "Candeo");
    let def = def_of(&reg, &dev, "C-ZB-SEMO");
    let report = |raw| {
        msg(
            "msIlluminanceMeasurement",
            "attributeReport",
            json!({"measuredValue": raw}),
        )
    };
    // luxScale: 7.229608000000001, 1, 38.870787131716725, 158.04025425371947
    for (raw, lux) in [(30001, 7), (0, 1), (33500, 39), (34000, 158)] {
        assert_eq!(
            convert(&reg, &def, &dev, report(raw)),
            json!({"illuminance": lux}),
            "{raw}"
        );
    }
    assert_eq!(
        convert_with(
            &reg,
            &def,
            &dev,
            json!({"illuminance_precision": 4}),
            report(33500)
        ),
        json!({"illuminance": 38.8708})
    );
    assert_eq!(
        convert_with(
            &reg,
            &def,
            &dev,
            json!({"illuminance_raw": true}),
            report(30001)
        ),
        json!({"illuminance": 7, "illuminance_raw": 30001})
    );
}

/// A scale function is only for read-only numerics: herdsman's `scale(value, "to")` of writes
/// isn't ported.
#[test]
fn scale_function_needs_read_only_numeric() {
    let script = r#"
        device(#{
            zigbee_model: ["SCALE1"], model: "SCALE1", vendor: "Acme", description: "Test",
            extend: [numeric(#{ name: "x", cluster: "genAnalogInput", attribute: "presentValue",
                                description: "X", scale: |v, meta| v * 2 })],
        });
    "#;
    let dir = scripts_dir("scale-fn-writable", &[("acme/scale1.rhai", script)]);
    let err = Registry::load_dir(&dir).map(|_| ()).unwrap_err();
    assert!(
        format!("{err:#}").contains("a scale function needs a read-only numeric"),
        "{err:#}"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// An endpoint of a fingerprint: (endpoint, profile, device type, input, output).
type Fingerprint<'a> = (u8, u16, u16, &'a [u16], &'a [u16]);

/// Definition flags that are functions of the device in herdsman: GL-C-007-1ID's
/// `disableDefaultResponse` (`!!device.getEndpoint(12)`), and 404000's `supportsEnhancedHue`
/// (endpoint 1 without haDiagnostic).
#[test]
fn flags_of_the_device() {
    let reg = registry();
    // the fingerprints of GL-C-007-1ID
    let gledopto = |endpoints: &[Fingerprint]| {
        let mut dev = tuya_device("GL-C-007", "GLEDOPTO");
        dev.ep_list = endpoints.iter().map(|e| e.0).collect();
        for (id, profile, device_type, input, output) in endpoints {
            let ep = dev.endpoint_mut(*id);
            (ep.prof_id, ep.dev_id) = (Some(*profile), Some(*device_type));
            (ep.in_cluster_list, ep.out_cluster_list) = (input.to_vec(), output.to_vec());
        }
        dev
    };
    let light: &[u16] = &[0, 3, 4, 5, 6, 8, 768];
    let dev = gledopto(&[
        (11, 49246, 528, light, &[]),
        (13, 49246, 528, &[4096], &[4096]),
    ]);
    let def = def_of(&reg, &dev, "GL-C-007-1ID");
    assert!(!def.flags_for(&dev).disable_default_response);
    let dev = gledopto(&[
        (11, 49246, 528, light, &[]),
        (12, 260, 258, light, &[]),
        (13, 49246, 57694, &[4096], &[4096]),
    ]);
    let def = def_of(&reg, &dev, "GL-C-007-1ID");
    assert!(def.flags_for(&dev).disable_default_response);

    let dev = with_endpoints(device("ZBT-ExtendedColor"), &[(1, &[0, 6, 8, 768], &[])]);
    let def = def_of(&reg, &dev, "404000/404005/404012/404019");
    assert!(def.flags_for(&dev).supports_enhanced_hue);
    let dev = with_endpoints(dev, &[(1, &[0, 6, 8, 768, 2821], &[])]);
    assert!(!def.flags_for(&dev).supports_enhanced_hue);
}
