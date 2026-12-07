// Tuya SPM01V2 — Smart energy monitor for 1P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SPM01V2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_qhlxve78" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_qhlxve78" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_qhlxve78" },
    ],
    model: "SPM01V2",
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
        e::numeric("data_report_duration", access::SET).with_description("WARNING: You must update device firmware to V3.1.3 before changing this setting! Use Tuya gateway/app to update firmware. Data report duration set (Threshold value range 30~3600 seconds)").with_value_min(30).with_value_max(3600),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [2, "produced_energy", "divideBy100"],
            [15, "power_factor", "raw"],
            [18, "data_report_duration", #{ to: |v, meta| {
                let n = max(30.0, min(3600.0, math_round(v))).to_int();
                [0x01, 0x01, 0x00, 0x3c, 0x03, 0x01, 0x00, 0xfd, 0x04, 0x00, 0x00, 0xb4, 0x07, 0x01, 0x00, 0x00,
                 0x08, 0x01, (n >> 8) & 0xff, n & 0xff, 0x09, 0x00, 0x00, 0x00]
            } }],
            [101, "ac_frequency", "divideBy100"],
            [102, "voltage", "divideBy10"],
            [103, "current", "divideBy1000"],
            [104, "power", "raw"],
        ]),
    ],
});
