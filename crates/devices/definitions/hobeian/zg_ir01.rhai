// HOBEIAN ZG-IR01 — Smart IR remote switch
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-IR01").

// zgIr01TimingsToBroadlinkBase64: a Broadlink IR packet, the durations (in us) in ticks of 8192/269 us
fn timings_to_broadlink(timings, repeat_count) {
    if timings.is_empty() { throw "IR timings must be a non-empty array"; }
    let encoded = [];
    for timing in timings {
        let duration = js_number(timing).abs();
        if !duration.is_finite() || duration <= 0.0 { throw `Invalid IR timing: ${js_string(timing)}`; }
        let ticks = max(1, math_round(duration * 269 / 8192).to_int());
        if ticks > 0xffff { throw `IR timing too long: ${js_string(timing)}`; }
        encoded += if ticks < 0x100 { [ticks] } else { [0x00, ticks >> 8, ticks & 0xff] };
    }
    // `Number(repeatCount) || 0`: NaN is 0
    let repeats = js_number(repeat_count);
    repeats = if js_truthy(repeats) { max(0.0, min(255.0, repeats)).to_int() } else { 0 };
    let packet = [0x26, repeats, encoded.len() & 0xff, (encoded.len() >> 8) & 0xff] + encoded + [0x0d, 0x05];
    while (packet.len() + 4) % 16 != 0 { packet.push(0x00); }
    buffer::from(packet).to_base64()
}

device(#{
    zigbee_model: ["ZG-IR01", "HS-IR01"],
    fingerprint: [
        #{ model_id: "HS-IR01" },
        #{ model_id: "HS-IR01", manufacturer_name: "HYSYIOT" },
    ],
    model: "ZG-IR01",
    vendor: "HOBEIAN",
    description: "Smart IR remote switch",
    white_label: [
        #{ vendor: "HYSYIOT", model: "HS-IR01", description: "Smart IR remote switch", fingerprint: [#{ model_id: "HS-IR01" }, #{ model_id: "HS-IR01", manufacturer_name: "HYSYIOT" }] },
    ],

    exposes: [
        e::binary("switch1", access::STATE_SET, "ON", "OFF").with_description("IR Switch1"),
        e::binary("switch2", access::STATE_SET, "ON", "OFF").with_description("IR Switch2"),
        e::binary("switch3", access::STATE_SET, "ON", "OFF").with_description("IR Switch3"),
        e::binary("switch4", access::STATE_SET, "ON", "OFF").with_description("IR Switch4"),
        e::binary("switch5", access::STATE_SET, "ON", "OFF").with_description("IR Switch5"),
        e::binary("switch6", access::STATE_SET, "ON", "OFF").with_description("IR Switch6"),
        e::temperature(),
        e::humidity(),
        e::binary("learn_ir_code", access::SET, "ON", "OFF").with_description("Turn on to learn new IR code ").with_homeassistant(#{ "type": "button" }),
        e::text("learned_ir_code", access::STATE).with_description("The IR code learned by device"),
        e::text("learned_ir_timings", access::STATE).with_description("The IR timings learned by device").with_homeassistant(#{ "type": "infrared", "schema": "receiver", "valueTemplate": "{{ value_json.learned_ir_timings | default(None) | tojson }}" }),
        e::text("ir_code_to_send", access::SET).with_description("The IR code to send by device (Firmware ID must be >01062026,Support SmartIR IR code library https://github.com/smartHomeHub/SmartIR/blob/master/docs/CLIMATE.md)"),
        e::text("ir_emitter", access::SET).with_description("IR emitter feature. IR remote Firmware ID must be Firmware ID>01062026)").with_homeassistant(#{ "type": "infrared", "schema": "emitter", "valueTemplate": () }),
        e::enum_("switch1_on", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 1 on IR code Study and Study status"),
        e::enum_("switch1_off", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 1 off IR code Study and Study status"),
        e::enum_("switch2_on", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 2 on IR code Study and Study status"),
        e::enum_("switch2_off", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 2 off IR code Study and Study status"),
        e::enum_("switch3_on", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 3 on IR code Study and Study status"),
        e::enum_("switch3_off", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 3 off IR code Study and Study status"),
        e::enum_("switch4_on", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 4 on IR code Study and Study status"),
        e::enum_("switch4_off", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 4 off IR code Study and Study status"),
        e::enum_("switch5_on", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 5 on IR code Study and Study status"),
        e::enum_("switch5_off", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 5 off IR code Study and Study status"),
        e::enum_("switch6_on", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 6 on IR code Study and Study status"),
        e::enum_("switch6_off", access::STATE_SET, ["study", "registered", "unregistered"]).with_description("Switch 6 off IR code Study and Study status"),
        tuya::exposes::temperature_unit(),
        tuya::exposes::temperature_calibration(),
        tuya::exposes::humidity_calibration(),
        e::battery(),
    ],

    from_zigbee: [zosung::fz_send_ir_code_00(), zosung::fz_send_ir_code_01(), zosung::fz_send_ir_code_02(), zosung::fz_send_ir_code_03(), zosung::fz_send_ir_code_04(), zosung::fz_send_ir_code_05(), fz::battery()],
    to_zigbee: [
        // tzLocal.zgIr01IrCodeToSend: Home Assistant's timings as a Broadlink code
        #{
            key: ["ir_code_to_send", "ir_emitter"],
            convert_set: |key, value, meta| {
                if key == "ir_emitter" && type_of(value) == "map" && type_of(value.timings) == "array" {
                    value = timings_to_broadlink(value.timings, value.repeat_count ?? 0);
                }
                zosung::tz_ir_code_to_send().convert_set(key, value, meta)
            },
        },
        zosung::tz_learn_ir_code(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "switch1", "onOff"],
            [2, "switch2", "onOff"],
            [3, "switch3", "onOff"],
            [4, "switch4", "onOff"],
            [5, "switch5", "onOff"],
            [6, "switch6", "onOff"],
            [109, "temperature", #{ from: |value, meta| {
                let raw = value / 10.0;
                precision_round(if meta.state.temperature_unit == "fahrenheit" { ((raw - 32) * 5) / 9 } else { raw }, 2)
            } }],
            [110, "humidity", "raw"],
            [112, "battery", "raw"],
            [111, "temperature_unit", "temperatureUnit"],
            [107, "temperature_calibration", "divideBy10"],
            [108, "humidity_calibration", "raw"],
            [120, "switch1_on", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [121, "switch1_off", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [122, "switch2_on", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [123, "switch2_off", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [124, "switch3_on", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [125, "switch3_off", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [126, "switch4_on", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [127, "switch4_off", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [128, "switch5_on", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [129, "switch5_off", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [130, "switch6_on", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
            [131, "switch6_off", #{ lookup: #{ "study": tuya::enum_(0), "registered": tuya::enum_(1), "unregistered": tuya::enum_(2) } }],
        ]),
        zosung::ir_transmit_cluster(),
        zosung::ir_control_cluster(),
    ],
});
