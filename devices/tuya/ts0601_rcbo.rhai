// Tuya TS0601_rcbo — DIN mount RCBO with smart energy metering
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_rcbo") with its
// converters written here: legacy.fromZigbee.hoch_din / legacy.toZigbee.hoch_din (lib/legacy.ts)
// and the local threshold converter (`tzLocal.TS0601_rcbo_threshold`).

// dataPoints.hoch* (lib/legacy.ts)
fn hoch_dp(name) {
    switch name {
        "state" => 1,
        "countdown_timer" => 9,
        "fault_code" => 26,
        "relay_status" => 27,
        "child_lock" => 29,
        "voltage" => 101,
        "current" => 102,
        "active_power" => 103,
        "temperature" => 105,
        "leakage_parameters" => 109,
        "voltage_threshold" => 110,
        "current_threshold" => 111,
        "temperature_threshold" => 112,
        "total_active_power" => 113,
        "equipment_number_type" => 114,
        "clear_energy" => 115,
        "locking" => 116,
        "historical_voltage" => 118,
        "historical_current" => 119,
    }
}

// `value[i]` of a raw datapoint: undefined (0 in `|` / `<<`) past its end
fn byte(value, i) {
    if type_of(value) == "array" && i < value.len() { value[i] } else { 0 }
}

// `(value[i + 1] | (value[i] << 8))`: a big endian uint16
fn be16(value, i) {
    byte(value, i + 1) | (byte(value, i) << 8)
}

fn on_off(v) {
    if v { "ON" } else { "OFF" }
}

// legacy.fromZigbee.hoch_din: the first datapoint of a message (`firstDpValue`)
fn hoch_from_zigbee(msg) {
    let dp_values = msg.data.dpValues;
    if dp_values.len() == 0 {
        return ();
    }
    let dp = dp_values[0].dp;
    let value = tuya::dp_value(dp_values[0]);
    let result = #{};
    if dp == hoch_dp("state") {
        result.state = on_off(value);
        if value {
            result.trip = "clear";
        }
    }
    if dp == hoch_dp("child_lock") {
        result.child_lock = on_off(value);
    }
    if dp == hoch_dp("voltage") {
        result.voltage = be16(value, 0) / 10.0;
    }
    if dp == hoch_dp("historical_voltage") {
        result.voltage_rms = be16(value, 0) / 10.0;
    }
    if dp == hoch_dp("current") {
        result.current = be16(value, 1) / 1000.0;
    }
    if dp == hoch_dp("historical_current") {
        result.current_average = be16(value, 1) / 1000.0;
    }
    if dp == hoch_dp("active_power") {
        result.power = be16(value, 1) / 10.0;
        let len = if type_of(value) == "array" { value.len() } else { 0 };
        if len > 3 {
            result.power_l1 = be16(value, 4) / 10.0;
        }
        if len > 6 {
            result.power_l2 = be16(value, 7) / 10.0;
        }
        if len > 9 {
            result.power_l3 = be16(value, 10) / 10.0;
        }
    }
    if dp == hoch_dp("total_active_power") {
        result.energy_consumed = value / 100.0;
        result.energy = result.energy_consumed;
    }
    if dp == hoch_dp("locking") {
        result.trip = if value { "trip" } else { "clear" };
    }
    if dp == hoch_dp("countdown_timer") {
        result.countdown_timer = value;
    }
    if dp == hoch_dp("temperature") {
        result.temperature = value;
    }
    if dp == hoch_dp("relay_status") {
        // lookup[value]: undefined (left out) for other values
        let behavior = switch value { 0 => "off", 1 => "on", 2 => "previous" };
        if behavior != () {
            result.power_on_behavior = behavior;
        }
    }
    if dp == hoch_dp("fault_code") {
        let alarm = switch value {
            0 => "clear",
            1 => "over voltage threshold",
            2 => "under voltage threshold",
            4 => "over current threshold",
            8 => "over temperature threshold",
            10 => "over leakage current threshold",
            16 => "trip test",
            128 => "safety lock",
        };
        if alarm != () {
            result.alarm = alarm;
        }
    }
    if dp == hoch_dp("equipment_number_type") {
        let number = value;
        number.trim();
        result.meter_number = number;
    }
    if dp == hoch_dp("voltage_threshold") {
        result.over_voltage_threshold = be16(value, 0) / 10.0;
        result.over_voltage_trip = on_off(byte(value, 2) != 0);
        result.over_voltage_alarm = on_off(byte(value, 3) != 0);
        result.under_voltage_threshold = be16(value, 4) / 10.0;
        result.under_voltage_trip = on_off(byte(value, 6) != 0);
        result.under_voltage_alarm = on_off(byte(value, 7) != 0);
    }
    if dp == hoch_dp("current_threshold") {
        let over_current = (byte(value, 0) << 16) + (byte(value, 1) << 8) + byte(value, 2);
        result.over_current_threshold = over_current / 1000.0;
        result.over_current_trip = on_off(byte(value, 3) != 0);
        result.over_current_alarm = on_off(byte(value, 4) != 0);
    }
    if dp == hoch_dp("temperature_threshold") {
        let t = byte(value, 0);
        result.over_temperature_threshold = if t > 127 { (t - 128) * -1 } else { t };
        result.over_temperature_trip = on_off(byte(value, 1) != 0);
        result.over_temperature_alarm = on_off(byte(value, 2) != 0);
    }
    if dp == hoch_dp("leakage_parameters") {
        result.self_test_auto_days = byte(value, 0);
        result.self_test_auto_hours = byte(value, 1);
        result.self_test_auto = on_off(byte(value, 2) != 0);
        result.over_leakage_current_threshold = be16(value, 3);
        result.over_leakage_current_trip = on_off(byte(value, 5) != 0);
        result.over_leakage_current_alarm = on_off(byte(value, 6) != 0);
        result.self_test = if byte(value, 7) != 0 { "test" } else { "clear" };
    }
    result
}

fn send_data(dp, datatype, value) {
    tuya::send_dp(dp, datatype, value, #{ send_command: "sendData" })
}

// legacy.toZigbee.hoch_din
fn hoch_to_zigbee(key, value) {
    switch key {
        "state" => #{ actions: [tuya::send_dp(hoch_dp(key), tuya::DP_BOOL, value == "ON")], state: #{ state: value } },
        "child_lock" => #{ actions: [tuya::send_dp(hoch_dp(key), tuya::DP_BOOL, value == "ON")], state: #{ child_lock: value } },
        "countdown_timer" => #{ actions: [tuya::send_dp(hoch_dp(key), tuya::DP_VALUE, value)], state: #{ countdown_timer: value } },
        "power_on_behavior" => {
            // lookup[value]: undefined is sent as enum 0 (`Buffer.from([undefined])`)
            let mode = switch value { "off" => 0, "on" => 1, "previous" => 2, _ => 0 };
            #{ actions: [send_data(hoch_dp("relay_status"), tuya::DP_ENUM, mode)], state: #{ power_on_behavior: value } }
        }
        "trip" => {
            let actions = if value == "clear" { [send_data(hoch_dp("locking"), tuya::DP_BOOL, true)] } else { [] };
            #{ actions: actions, state: #{ trip: "clear" } }
        }
        "clear_device_data" => [send_data(hoch_dp("clear_energy"), tuya::DP_BOOL, true)],
        _ => throw `Not supported: '${key}'`,
    }
}

// Node's buffer writes: an integer in min..=max (`RangeError` otherwise), the fraction dropped
fn checked(v, min, max) {
    if v < min || v > max {
        throw `The value of "value" is out of range. It must be >= ${min} and <= ${max}. Received ${v}`;
    }
    v.to_int()
}

// writeUIntBE(v, offset, n): n bytes, big endian
fn be_bytes(v, n) {
    let max = (1 << (8 * n)) - 1;
    let v = checked(v, 0, max);
    let out = [];
    for i in range(0, n) {
        out.push((v >> (8 * (n - 1 - i))) & 0xff);
    }
    out
}

// tzLocal.TS0601_rcbo_threshold: each datapoint packs several settings, so the ones not being
// changed are resent from the state (herdsman's defaults when not reported yet)
fn hoch_threshold(key, value, meta) {
    let state = meta.state;
    state[key] = value;
    let num = |property, fallback| {
        let v = state[property];
        to_number(if v == () { fallback } else { v }, property)
    };
    let flag = |property| if state[property] == "ON" { 1 } else { 0 };
    let action = if key.contains("temperature") {
        let threshold = num.call("over_temperature_threshold", 80);
        // Buffer.from([..]): each value modulo 256
        let first = (if threshold < 0 { threshold.abs() + 128 } else { threshold }).to_int() & 0xff;
        let payload = [first, flag.call("over_temperature_trip"), flag.call("over_temperature_alarm")];
        send_data(hoch_dp("temperature_threshold"), tuya::DP_RAW, payload)
    } else if key.contains("voltage") {
        let payload = be_bytes((num.call("over_voltage_threshold", 280) * 10).round(), 2);
        payload += [flag.call("over_voltage_trip"), flag.call("over_voltage_alarm")];
        payload += be_bytes((num.call("under_voltage_threshold", 150) * 10).round(), 2);
        payload += [flag.call("under_voltage_trip"), flag.call("under_voltage_alarm")];
        send_data(hoch_dp("voltage_threshold"), tuya::DP_RAW, payload)
    } else if key.contains("leakage") {
        let payload = be_bytes(num.call("self_test_auto_days", 0), 1);
        payload += be_bytes(num.call("self_test_auto_hours", 0), 1);
        payload += [flag.call("self_test_auto")];
        payload += be_bytes(num.call("over_leakage_current_threshold", 30), 2);
        payload += [flag.call("over_leakage_current_trip"), flag.call("over_leakage_current_alarm")];
        // byte 7 starts a trip test, never re-triggered when only thresholds change
        payload += [0];
        send_data(hoch_dp("leakage_parameters"), tuya::DP_RAW, payload)
    } else {
        let payload = be_bytes((num.call("over_current_threshold", 63) * 1000).round(), 3);
        payload += [flag.call("over_current_trip"), flag.call("over_current_alarm")];
        send_data(hoch_dp("current_threshold"), tuya::DP_RAW, payload)
    };
    let changed = #{};
    changed[key] = value;
    #{ actions: [action], state: changed }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hkdl5fmv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_hkdl5fmv" },
    ],
    model: "TS0601_rcbo",
    vendor: "Tuya",
    description: "DIN mount RCBO with smart energy metering",
    white_label: [
        #{ vendor: "HOCH", model: "ZJSBL7-100Z" },
        #{ vendor: "WDYK", model: "ZJSBL7-100Z" },
    ],

    exposes: [
        e::text("meter_number", access::STATE).with_description("Meter number"),
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("State"),
        e::text("alarm", access::STATE).with_description("Alarm text"),
        e::binary("trip", access::STATE_SET, "trip", "clear").with_description("Trip"),
        e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child lock"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_description("Power on behavior"),
        e::numeric("countdown_timer", access::STATE_SET).with_unit("s").with_description("Countdown timer").with_value_min(0).with_value_max(86400),
        e::numeric("voltage_rms", access::STATE).with_unit("V").with_description("Voltage RMS"),
        e::current().with_description("Current"),
        e::numeric("current_average", access::STATE).with_unit("A").with_description("Current average"),
        e::power(),
        e::voltage(),
        e::energy(),
        e::temperature(),
        e::numeric("power_l1", access::STATE).with_unit("W").with_description("Instantaneous measured power on phase 1"),
        e::numeric("power_l2", access::STATE).with_unit("W").with_description("Instantaneous measured power on phase 2"),
        e::numeric("power_l3", access::STATE).with_unit("W").with_description("Instantaneous measured power on phase 3"),
        e::numeric("energy_consumed", access::STATE).with_unit("kWh").with_description("Consumed energy"),
        e::enum_("clear_device_data", access::SET, [""]).with_description("Clear device data"),
        e::numeric("self_test_auto_days", access::STATE).with_unit("d").with_description("Days between automatic self tests"),
        e::numeric("self_test_auto_hours", access::STATE).with_unit("h").with_description("Hour of the day at which the automatic self test runs"),
        e::binary("self_test_auto", access::STATE, "ON", "OFF").with_description("Automatic self test enabled"),
        e::binary("self_test", access::STATE, "test", "clear").with_description("Self test running"),
        e::numeric("over_temperature_threshold", access::STATE_SET).with_unit("°C").with_description("Over temperature threshold").with_category("config").with_value_min(30).with_value_max(100).with_value_step(1),
        e::binary("over_temperature_trip", access::STATE_SET, "ON", "OFF").with_description("Trip on over temperature").with_category("config"),
        e::binary("over_temperature_alarm", access::STATE_SET, "ON", "OFF").with_description("Alarm on over temperature").with_category("config"),
        e::numeric("over_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Over voltage threshold").with_category("config").with_value_min(200).with_value_max(300).with_value_step(1),
        e::binary("over_voltage_trip", access::STATE_SET, "ON", "OFF").with_description("Trip on over voltage").with_category("config"),
        e::binary("over_voltage_alarm", access::STATE_SET, "ON", "OFF").with_description("Alarm on over voltage").with_category("config"),
        e::numeric("under_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Under voltage threshold").with_category("config").with_value_min(100).with_value_max(215).with_value_step(1),
        e::binary("under_voltage_trip", access::STATE_SET, "ON", "OFF").with_description("Trip on under voltage").with_category("config"),
        e::binary("under_voltage_alarm", access::STATE_SET, "ON", "OFF").with_description("Alarm on under voltage").with_category("config"),
        e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_description("Over current threshold").with_category("config").with_value_min(1).with_value_max(100).with_value_step(1),
        e::binary("over_current_trip", access::STATE_SET, "ON", "OFF").with_description("Trip on over current").with_category("config"),
        e::binary("over_current_alarm", access::STATE_SET, "ON", "OFF").with_description("Alarm on over current").with_category("config"),
        e::numeric("over_leakage_current_threshold", access::STATE_SET).with_unit("mA").with_description("Over leakage current threshold").with_category("config").with_value_min(10).with_value_max(100).with_value_step(1),
        e::binary("over_leakage_current_trip", access::STATE_SET, "ON", "OFF").with_description("Trip on over leakage current").with_category("config"),
        e::binary("over_leakage_current_alarm", access::STATE_SET, "ON", "OFF").with_description("Alarm on over leakage current").with_category("config"),
    ],

    from_zigbee: [#{
        cluster: "manuSpecificTuya",
        types: ["commandDataResponse", "commandDataReport"],
        convert: |msg, meta| hoch_from_zigbee(msg),
    }],
    to_zigbee: [
        #{
            key: ["state", "child_lock", "countdown_timer", "power_on_behavior", "trip", "clear_device_data"],
            convert_set: |key, value, meta| hoch_to_zigbee(key, value),
        },
        #{
            key: [
                "over_temperature_threshold", "over_temperature_trip", "over_temperature_alarm",
                "over_voltage_threshold", "over_voltage_trip", "over_voltage_alarm",
                "under_voltage_threshold", "under_voltage_trip", "under_voltage_alarm",
                "over_current_threshold", "over_current_trip", "over_current_alarm",
                "over_leakage_current_threshold", "over_leakage_current_trip", "over_leakage_current_alarm",
            ],
            convert_set: |key, value, meta| hoch_threshold(key, value, meta),
        },
    ],
});
