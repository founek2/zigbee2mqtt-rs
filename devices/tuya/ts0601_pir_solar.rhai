// Tuya TS0601_pir_solar — Solar PIR occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_pir_solar").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_tre6haif" },
    ],
    model: "TS0601_pir_solar",
    vendor: "Tuya",
    description: "Solar PIR occupancy sensor",

    exposes: [
        e::occupancy(),
        e::enum_("pir_sensitivity", access::STATE_SET, ["high", "low"]).with_description("PIR sensitivity (0=high, 1=low)"),
        e::numeric("alarm_time", access::STATE_SET).with_unit("s").with_description("Alarm time").with_category("config").with_value_min(1).with_value_max(180).with_value_step(1),
        e::enum_("alarm_mode", access::STATE_SET, ["arm", "silent", "disarm"]).with_description("Alarm work mode").with_category("config"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "occupancy", "trueFalse0"],
            [4, "battery", "raw"],
            [9, "pir_sensitivity", #{ lookup: #{ "high": 0, "low": 1 } }],
            [101, "alarm_time", "raw"],
            [102, "alarm_mode", "alarmMode"],
        ]),
    ],
});
