// Tuya SPM01V2.5 — Smart energy monitor for 1P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SPM01V2.5").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_iwn0gpzz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_iwn0gpzz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_iwn0gpzz" },
    ],
    model: "SPM01V2.5",
    vendor: "Tuya",
    description: "Smart energy monitor for 1P+N system",

    exposes: [
        e::voltage(),
        e::power(),
        e::current(),
        e::energy().with_description("Total forward active energy"),
        e::produced_energy().with_description("Total reverse active energy"),
        e::numeric("power_factor", access::STATE).with_unit("%").with_description("Instantaneous measured power factor"),
        e::ac_frequency(),
        e::numeric("data_report_duration", access::STATE_SET).with_unit("s").with_description("WARNING: You must update device firmware to V3.2.2 before changing this setting! Use Tuya gateway/app to update firmware. Data report duration set (Threshold value range 30~3600 seconds)").with_value_min(5).with_value_max(3600),
        e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_category("config").with_value_min(1).with_value_max(63),
        e::binary("over_current_alarm", access::STATE_SET, "ON", "OFF").with_category("config"),
        e::numeric("over_voltage_threshold", access::STATE_SET).with_unit("V").with_category("config").with_value_min(220).with_value_max(280),
        e::binary("over_voltage_alarm", access::STATE_SET, "ON", "OFF").with_category("config"),
        e::numeric("under_voltage_threshold", access::STATE_SET).with_unit("V").with_category("config").with_value_min(100).with_value_max(220),
        e::binary("under_voltage_alarm", access::STATE_SET, "ON", "OFF").with_category("config"),
        e::binary("reverse_energy_alarm", access::STATE_SET, "ON", "OFF").with_category("config"),
        e::binary("device_locating", access::STATE_SET, "ON", "OFF").with_category("config"),
        e::numeric("high_power_threshold", access::STATE).with_unit("kW").with_category("diagnostic"),
        e::binary("high_power_alarm", access::STATE, "ON", "OFF").with_category("diagnostic"),
        tuya::exposes::circuit_breaker_faults(),
        tuya::exposes::energy_reset(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [6, (), "phaseVariant4"],
            [9, "faults", "circuitBreakerFaults1"],
            [16, "energy_reset", "reset"],
            [17, (), "threshold_7"],
            [18, (), #{ from: |v, meta| thresholds_from(v, meta) }],
            [18, "data_report_duration", #{ to: |v, meta| thresholds_to(meta) }],
            [18, "over_current_threshold", #{ to: |v, meta| thresholds_to(meta) }],
            [18, "over_current_alarm", #{ to: |v, meta| thresholds_to(meta) }],
            [18, "over_voltage_threshold", #{ to: |v, meta| thresholds_to(meta) }],
            [18, "over_voltage_alarm", #{ to: |v, meta| thresholds_to(meta) }],
            [18, "under_voltage_threshold", #{ to: |v, meta| thresholds_to(meta) }],
            [18, "under_voltage_alarm", #{ to: |v, meta| thresholds_to(meta) }],
            [18, "reverse_energy_alarm", #{ to: |v, meta| thresholds_to(meta) }],
            [18, "device_locating", #{ to: |v, meta| thresholds_to(meta) }],
            [23, "produced_energy", "divideBy100"],
            [29, "power", "raw"],
            [32, "ac_frequency", "divideBy100"],
            [50, "power_factor", "raw"],
            [102, "voltage", "divideBy10"],
            [103, "current", "divideBy1000"],
            [104, "power", "raw"],
        ]),
        extend(#{ on_event: [#{ events: ["start", "deviceAnnounce"], actions: |event, meta| {
            let duration = js_number(meta.state.data_report_duration);
            if duration.is_nan() || duration == 0 { duration = 10; }
            let actions = set_polling(meta, duration);
            if event == "deviceAnnounce" { actions.push(query(meta)); }
            actions
        } }] }),
    ],
});

// `buf` holds records of four bytes: what it is about, on / off and a value
fn thresholds_from(v, meta) {
    if type_of(v) != "array" { v = buffer::from_base64(v); }
    let result = #{};
    let i = 0;
    while i < v.len() {
        let enabled = if v.byte(i + 1) == 1 { "ON" } else { "OFF" };
        let value = v.read_uint16_be(i + 2);
        switch v[i] {
            1 => result += #{ over_current_alarm: enabled, over_current_threshold: value },
            3 => result += #{ over_voltage_alarm: enabled, over_voltage_threshold: value },
            4 => result += #{ under_voltage_alarm: enabled, under_voltage_threshold: value },
            7 => result.reverse_energy_alarm = enabled,
            8 => {
                // Keep the user-configured polling interval (< 30 s) and the setting after the
                // MCU bootloader's reset to 50 s
                let current = meta.state.data_report_duration;
                let keep = current != () && (js_number(current) < 30 || (value == 50 && js_number(current) != 50));
                if !keep { result.data_report_duration = value; }
            }
            9 => result.device_locating = enabled,
        }
        i += 4;
    }
    result
}

// Every key sends all settings: the message's, else the state's, else the default
fn thresholds_to(meta) {
    let setting = |name, fallback| {
        if meta.message[name] != () { return meta.message[name]; }
        if meta.state[name] != () { meta.state[name] } else { fallback }
    };
    let enabled = |name, fallback| {
        let value = setting.call(name, fallback);
        if value == "ON" || value == true || value == 1 { 1 } else { 0 }
    };
    let duration = js_number(setting.call("data_report_duration", 10));
    if duration.is_nan() || duration == 0 { duration = 10; }
    duration = report_duration(math_round(duration));

    let data = buffer::alloc(24);
    let alarms = [
        [1, enabled.call("over_current_alarm", "ON"), js_number(setting.call("over_current_threshold", 60))],
        [3, enabled.call("over_voltage_alarm", "ON"), js_number(setting.call("over_voltage_threshold", 253))],
        [4, enabled.call("under_voltage_alarm", "OFF"), js_number(setting.call("under_voltage_threshold", 180))],
        [7, enabled.call("reverse_energy_alarm", "ON"), 0],
        [8, 1, if duration < 30 { 30 } else { duration }],
        [9, enabled.call("device_locating", "OFF"), 0],
    ];
    let offset = 0;
    for alarm in alarms {
        data.write_uint8(alarm[0], offset);
        data.write_uint8(alarm[1], offset + 1);
        data.write_uint16_be(alarm[2], offset + 2);
        offset += 4;
    }
    let actions = [];
    if "data_report_duration" in meta.message || store_get(meta, "query_interval") == () {
        actions = set_polling(meta, duration);
    }
    actions + [tuya::send_dp(18, tuya::DP_RAW, data, #{ seq: 1 })]
}

fn report_duration(seconds) { if seconds < 5 { 5 } else if seconds > 3600 { 3600 } else { seconds } }

// setupSpm01v25Polling: the device is asked for its values every `seconds`
fn set_polling(meta, seconds) {
    store_put(meta, "query_interval", true);
    let seconds = report_duration(math_round(seconds));
    [zcl::cancel_timers("query_interval"), polling_timer((seconds * 1000).to_int())]
}

fn polling_timer(ms) {
    zcl::timer("query_interval", ms, zcl::computed(|meta| [polling_timer(ms), query(meta)]))
}

fn query(meta) {
    zcl::optional(if meta.device.manufacturer_name == "_TZE200_iwn0gpzz" {
        tuya::send_dp(35, tuya::DP_ENUM, 1)
    } else {
        zcl::command("manuSpecificTuya", "dataQuery", #{})
    })
}
