// Tuya SDM01 — Smart energy monitor for 3P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SDM01").

// The datapoints only the V2 firmware reports (`sdm01V2Only`)
const V2_ONLY = [23, 29, 32, 50, 121, 122, 123, 126, 127, 128];

// `meta.device.meta.sdm01V2`, set by the first datapoint of `V2_ONLY`: herdsman sets it while
// converting, so one earlier in the same message counts too.
fn is_v2(meta, dp) {
    if meta.device.meta.sdm01V2 ?? false { return true; }
    for entry in meta.msg?.data?.dpValues ?? [] {
        if entry.dp == dp { break; }
        if entry.dp in global::V2_ONLY { return true; }
    }
    false
}

// `sdm01Variant(v1Key, v1, v2Key, v2)`: the datapoint's meaning depends on the firmware
fn variant(dp, v1_key, v1, v2_key, v2) {
    #{ from: |v, meta| {
        let result = #{};
        if is_v2(meta, dp) { result[v2_key] = v2.call(v); } else { result[v1_key] = v1.call(v); }
        result
    } }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ugekduaj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ugekduaj" },
    ],
    model: "SDM01",
    vendor: "Tuya",
    description: "Smart energy monitor for 3P+N system",

    exposes: [
        tuya::exposes::voltage_with_phase("a"),
        tuya::exposes::voltage_with_phase("b"),
        tuya::exposes::voltage_with_phase("c"),
        tuya::exposes::power_with_phase("a"),
        tuya::exposes::power_with_phase("b"),
        tuya::exposes::power_with_phase("c"),
        tuya::exposes::current_with_phase("a"),
        tuya::exposes::current_with_phase("b"),
        tuya::exposes::current_with_phase("c"),
        e::energy().with_description("Total forward active energy"),
        e::produced_energy().with_description("Total reverse active energy"),
        e::numeric("power_factor", access::STATE).with_unit("%").with_description("Total power factor"),
        e::power().with_description("Total active power"),
        e::ac_frequency(),
        e::numeric("data_report_duration", access::SET).with_value_min(5).with_value_max(3600),
        tuya::exposes::energy_with_phase("a"),
        tuya::exposes::energy_with_phase("b"),
        tuya::exposes::energy_with_phase("c"),
        tuya::exposes::energy_produced_with_phase("a"),
        tuya::exposes::energy_produced_with_phase("b"),
        tuya::exposes::energy_produced_with_phase("c"),
        tuya::exposes::power_factor_with_phase("a"),
        tuya::exposes::power_factor_with_phase("b"),
        tuya::exposes::power_factor_with_phase("c"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [2, "produced_energy", "divideBy100"],
            [15, "power_factor", "raw"],
            [18, "data_report_duration", #{ to: |v, meta| {
                let n = max(5.0, min(3600.0, math_round(v))) * 2.0;
                let n = n.to_int();
                // the device reports twice per period: the period is doubled
                [0x01, 0x01, 0x00, 0x3c, 0x02, 0x00, 0x00, 0x0a, 0x03, 0x01, 0x00, 0xfd, 0x04, 0x00, 0x00, 0xb4,
                 0x05, 0x01, 0x00, 0x00, 0x07, 0x01, 0x00, 0x00, 0x08, 0x01, (n >> 8) & 0xff, n & 0xff, 0x09, 0x00, 0x00, 0x00]
            } }],
            [101, "ac_frequency", "divideBy100"],
            [102, "voltage_a", "divideBy10"],
            [103, (), variant(103, "current_a", |v| v / 1000.0, "voltage_a", |v| v / 10.0)],
            [104, (), variant(104, "power_a", |v| v, "current_a", |v| v / 1000.0)],
            [105, (), variant(105, "voltage_b", |v| v / 10.0, "power_a", |v| v)],
            [106, "current_b", "divideBy1000"],
            [107, "power_b", "raw"],
            [108, (), variant(108, "voltage_c", |v| v / 10.0, "power_factor_a", |v| v)],
            [109, (), variant(109, "current_c", |v| v / 1000.0, "energy_a", |v| v / 100.0)],
            [110, (), variant(110, "power_c", |v| v, "energy_produced_a", |v| v / 100.0)],
            [111, "power", "raw"],
            [112, (), variant(112, "energy_a", |v| v / 100.0, "voltage_b", |v| v / 10.0)],
            [114, (), variant(114, "energy_b", |v| v / 100.0, "power_b", |v| v)],
            [116, "energy_c", "divideBy100"],
            [113, (), variant(113, "energy_produced_a", |v| v / 100.0, "current_b", |v| v / 1000.0)],
            [115, "energy_produced_b", "divideBy100"],
            [117, (), variant(117, "energy_produced_c", |v| v / 100.0, "power_factor_b", |v| v)],
            [118, (), variant(118, "power_factor_a", |v| v, "energy_b", |v| v / 100.0)],
            [119, (), variant(119, "power_factor_b", |v| v, "energy_produced_b", |v| v / 100.0)],
            [120, "power_factor_c", "raw"],
            // sdm01V2Only: these only publish (herdsman wraps `from` alone), a set of their key
            // fails with "No datapoint defined"
            [23, "produced_energy", #{ from: "divideBy100" }],
            [29, "power", #{ from: "raw" }],
            [32, "ac_frequency", #{ from: "divideBy100" }],
            [50, "power_factor", #{ from: "raw" }],
            [121, "voltage_c", #{ from: "divideBy10" }],
            [122, "current_c", #{ from: "divideBy1000" }],
            [123, "power_c", #{ from: "raw" }],
            [126, "power_factor_c", #{ from: "raw" }],
            [127, "energy_c", #{ from: "divideBy100" }],
            [128, "energy_produced_c", #{ from: "divideBy100" }],
        ]),
        // sdm01V2Only: `device.meta.sdm01V2 = true; device.save()`
        extend(#{ responders: [#{ cluster: "manuSpecificTuya",
            types: ["commandDataReport", "commandDataResponse", "commandActiveStatusReport"],
            respond: |msg, meta| {
                if meta.device.meta.sdm01V2 ?? false { return []; }
                for entry in msg.data.dpValues ?? [] {
                    if entry.dp in global::V2_ONLY { return [zcl::set_device_meta("sdm01V2", true)]; }
                }
                []
            } }] }),
    ],
});
