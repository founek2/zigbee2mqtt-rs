// MUMUBIZ extends written in Rhai. Scripts use them with `import "local";`.

// lib/tuya.ts tuya.modernExtend.dpTHZBSettings() (only TYZGTH1CH-D1RF uses it): `auto_settings`
// on datapoint 0x77, a string of hex digits (13 bytes: enabled, the value and action above, the
// value and action below). Writing it turns manual mode off first (datapoint 0x65, `sendData`,
// sequence 1), as the device ignores the settings otherwise. `send_command`: the definition's
// `tuyaSendCommand`.
fn dp_thzb_settings(send_command) {
    let on_off = |v| if v { "ON" } else { "OFF" };
    extend(#{
        exposes: [
            e::composite("auto_settings", "auto_settings", access::STATE_SET)
                .with_description("Automatically switch ON/OFF, make sure manual mode is turned OFF otherwise auto settings are not applied.")
                .with_feature(e::binary("enabled", access::STATE_SET, true, false).with_description("Enable auto settings"))
                .with_feature(e::enum_("temp_greater_then", access::STATE_SET, ["ON", "OFF"]).with_description("Greater action"))
                .with_feature(e::numeric("temp_greater_value", access::STATE_SET).with_value_min(-20).with_value_max(80)
                    .with_value_step(0.1).with_unit("°C").with_description("Temperature greater than value"))
                .with_feature(e::enum_("temp_lower_then", access::STATE_SET, ["ON", "OFF"]).with_description("Lower action"))
                .with_feature(e::numeric("temp_lower_value", access::STATE_SET).with_value_min(-20).with_value_max(80)
                    .with_value_step(0.1).with_unit("°C").with_description("Temperature lower than value")),
        ],
        from_zigbee: [#{
            cluster: "manuSpecificTuya",
            types: ["commandDataResponse", "commandDataReport", "commandActiveStatusReport", "commandActiveStatusReportAlt"],
            convert: |msg, meta| {
                for d in msg.data.dpValues {
                    if d.dp != 0x77 { continue; }
                    let b = buffer::from_hex(tuya::dp_value(d));
                    // `undefined` for an empty buffer: nothing is published
                    if b.len() == 0 { return #{}; }
                    return #{ auto_settings: #{
                        enabled: b.read_uint16_le(0) == 0x80,
                        temp_greater_value: b.read_int32_le(2) / 10.0,
                        temp_greater_then: on_off.call(b.read_uint8(6) != 0),
                        temp_lower_value: b.read_int32_le(8) / 10.0,
                        temp_lower_then: on_off.call(b.read_uint8(12) != 0),
                    } };
                }
                ()
            },
        }],
        to_zigbee: [#{
            key: ["auto_settings"],
            convert_set: |key, value, meta| {
                let b = buffer::alloc(13);
                b.write_uint16_le(if js_truthy(value.enabled) { 0x80 } else { 0x00 }, 0);
                b.write_int32_le(value.temp_greater_value * 10, 2);
                b.write_uint8(if value.temp_greater_then == "ON" { 1 } else { 0 }, 6);
                b.write_uint8(1, 7);
                b.write_int32_le(value.temp_lower_value * 10, 8);
                b.write_uint8(if value.temp_lower_then == "ON" { 1 } else { 0 }, 12);
                #{
                    actions: [
                        tuya::send_dp(0x65, tuya::DP_ENUM, 0, #{ send_command: "sendData", seq: 1 }),
                        tuya::send_dp(0x77, tuya::DP_STRING, b.to_hex(), #{ send_command: send_command, seq: 1 }),
                    ],
                    state: #{ auto_settings: value },
                }
            },
        }],
    })
}
