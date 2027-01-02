// Tuya TS0601_cover_1 — Curtain motor/roller blind motor/window pusher/tubular motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts). Position, state and
// options are the legacy datapoint cover (`tuya::legacy_cover()`); the slat angle on datapoint 21
// (`TS0601_cover_1_tilt`) only exists on `_TZE204_wzre8hu2`.

const TILT = ["_TZE204_wzre8hu2"];

// utils.assertNumber
fn assert_number(value, key) {
    let t = type_of(value);
    if t == "i64" || t == "f64" { return; }
    let js = switch t { "string" => "string", "bool" => "boolean", "()" => "undefined", _ => "object" };
    throw `'${key}' is not a number, got ${js} (${value})`;
}

device(#{
    zigbee_model: ["owvfni3\u0000", "owvfni3", "u1rkty3", "aabybja", "mcdj3aq", "mcdj3aq\u0000"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_5zbp6j0u" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nkoabg8w" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_xuzcvlku" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_4vobcgd3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_4vobcgd3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nogaemzt" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_r0jdjrvi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_fdtjuw7u" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_zpzndjez" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wmcdj3aq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_cowvfni3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rddyvrci" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nueqqe6k" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bqcqqjpb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_xaabybja" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rmymn92d" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_feolm6rk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_3i3exuay" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_tvrvdj6o" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_b2u1drdv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ol5jlkkr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_guvc7pdy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_zxxfv8wi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_1fuxihti" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_1fuxihti" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_1fuxihti" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_1fuxihti" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_57hjqelq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_vvvtcehj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_vvvtcehj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hojryzzd" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_m1wl5fvq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_en3wvcbx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_fctwhugx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hsgrhjpf" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_g5wdnuow" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_5sbebbzs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_udank5zs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dpqsvdbi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_zuz7f94z" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nv6nxo0c" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_3ylew7b4" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_llm0epxg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_n1aauwb4" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_xu4a5rhj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_axgvo9jh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_gaj531w3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_gaj531w3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_yia0p3tr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rsj5pu8y" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_yrugsphv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_yrugsphv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_nladmfvf" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_2odrmqwq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_lh3arisb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_udank5zs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_7shyddj3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_a2jcoyuk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ic7jtutb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_odlldrxx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_wzre8hu2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_odlldrxx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_m6lwazh9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_zuq5xxib" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_zuq5xxib" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_swlgvdlh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_2jwrgrro" },
        #{ model_id: "zo2pocs\u0000", manufacturer_name: "_TYST11_fzo2pocs" },
        #{ model_id: "dank5zs\u0000", manufacturer_name: "_TYST11_udank5zs" },
        // The IDs below are from ZHA (zhaquirks/tuya/ts0601_cover.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_dng9fn0k" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ergbiejo" },
    ],
    model: "TS0601_cover_1",
    vendor: "Tuya",
    description: "Curtain motor/roller blind motor/window pusher/tubular motor",
    white_label: [
        #{ vendor: "Yushun", model: "YS-MT750" },
        #{ vendor: "Yushun", model: "YS-MT750L", description: "Curtain motor", fingerprint: [#{ manufacturer_name: "_TZE200_bqcqqjpb" }, #{ manufacturer_name: "_TZE200_gaj531w3" }, #{ manufacturer_name: "_TZE284_gaj531w3" }] },
        #{ vendor: "Zemismart", model: "ZM79E-DT" },
        #{ vendor: "Binthen", model: "BCM100D" },
        #{ vendor: "Binthen", model: "CV01A" },
        #{ vendor: "Zemismart", model: "M515EGB" },
        #{ vendor: "Oz Smart Things", model: "ZM85EL-1Z" },
        #{ vendor: "Tuya", model: "M515EGZT" },
        #{ vendor: "Tuya", model: "DT82LEMA-1.2N" },
        #{ vendor: "Tuya", model: "ZD82TN", description: "Curtain motor" },
        #{ vendor: "Larkkey", model: "ZSTY-SM-1SRZG-EU" },
        #{ vendor: "Zemismart", model: "AM43", description: "Roller blind motor" },
        #{ vendor: "Zemismart", model: "M2805EGBZTN", description: "Tubular motor" },
        #{ vendor: "Zemismart", model: "BCM500DS-TYZ", description: "Curtain motor" },
        #{ vendor: "A-OK", model: "AM25", description: "Tubular motor" },
        #{ vendor: "Alutech", model: "AM/R-Sm", description: "Tubular motor" },
        #{ vendor: "Shenzhen Golden Security Technology", model: "GM46", description: "Curtain motor", fingerprint: [#{ manufacturer_name: "_TZE204_guvc7pdy" }] },
        #{ vendor: "Roximo", model: "CRTZ01", description: "Curtain motor", fingerprint: [#{ manufacturer_name: "_TZE204_57hjqelq" }, #{ manufacturer_name: "_TZE204_vvvtcehj" }, #{ manufacturer_name: "_TZE28C1000000_vvvtcehj" }] },
        #{ vendor: "Quoya", model: "AT8510-TY" },
        #{ vendor: "Somgoms", model: "ZSTY-SM-1DMZG-US-W_1", description: "Curtain switch", fingerprint: [#{ manufacturer_name: "_TZE200_axgvo9jh" }] },
        #{ vendor: "HUARUI", model: "CMD900LE", description: "Lithium battery intelligent curtain opening and closing motor", fingerprint: [#{ manufacturer_name: "_TZE200_zxxfv8wi" }] },
        #{ vendor: "Novato", model: "WPK", description: "Smart curtain track", fingerprint: [#{ manufacturer_name: "_TZE204_lh3arisb" }] },
        #{ vendor: "Zemismart", model: "ZMS1-TYZ", description: "Smart curtain track", fingerprint: [#{ manufacturer_name: "_TZE204_zuq5xxib" }, #{ manufacturer_name: "_TZE284_zuq5xxib" }] },
        #{ vendor: "Trublockout", model: "TB25-DC-10/25Z", description: "Zigbee + RG roller blind motor", fingerprint: [#{ manufacturer_name: "_TZE200_m6lwazh9" }] },
        #{ vendor: "RINNconnect", model: "RINN WSCMQ20", description: "Curtain Controller", fingerprint: [#{ manufacturer_name: "_TZE200_swlgvdlh" }] },
    ],
    extend: [tuya::legacy_cover()],
    from_zigbee: [#{
        cluster: "manuSpecificTuya",
        types: ["commandDataReport", "commandDataResponse", "commandActiveStatusReport"],
        convert: |msg, meta| {
            if !TILT.contains(meta.device.manufacturer_name) { return (); }
            let found = msg.data.dpValues.filter(|v| v.dp == 21);
            if found.is_empty() { return (); }
            let data = found[0].data;
            if data.len() < 1 || data.len() > 4 { return (); }
            let raw = 0;
            for b in data { raw = raw * 256 + b; }
            let angle = min(180, raw);
            #{ tilt: (angle * 100.0 / 180.0).round().to_int(), flip_angle: angle }
        },
    }],
    to_zigbee: [#{
        key: ["tilt", "flip_angle"],
        convert_set: |key, value, meta| {
            assert_number(value, key);
            let degrees = if key == "tilt" { value * 180.0 / 100.0 } else { value * 1.0 };
            let angle = max(0, min(180, degrees.round().to_int()));
            #{
                actions: [tuya::send_dp(21, tuya::DP_VALUE, angle)],
                state: #{ tilt: (angle * 100.0 / 180.0).round().to_int(), flip_angle: angle },
            }
        },
    }],
    device_exposes: [
        e::if_manufacturer(e::cover().with_position().set_access("position", access::STATE_SET).with_tilt().set_access("tilt", access::STATE_SET), TILT),
        e::unless_manufacturer(e::cover().with_position().set_access("position", access::STATE_SET), TILT, #{ dummy: false }),
        e::composite("options", "options", access::STATE_SET)
            .with_feature(e::numeric("motor_speed", access::STATE_SET).with_value_min(0).with_value_max(255).with_description("Motor speed"))
            .with_feature(e::binary("reverse_direction", access::STATE_SET, true, false).with_description("Reverse the motor direction")),
        e::if_manufacturer(e::numeric("flip_angle", access::STATE_SET).with_value_min(0).with_value_max(180).with_value_step(1).with_unit("°")
            .with_description("Slat angle in degrees, same as tilt (0-100 %) on a 0-180° scale (only _TZE204_wzre8hu2)"), TILT),
    ],
});
