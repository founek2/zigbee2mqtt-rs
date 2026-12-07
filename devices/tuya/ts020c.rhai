// Tuya TS020C — PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS020C").

device(#{
    zigbee_model: ["TS020C"],
    model: "TS020C",
    vendor: "Tuya",
    description: "PIR sensor",

    exposes: [
        e::occupancy(),
        e::battery(),
        e::illuminance(),
        e::enum_("sensitivity", access::STATE_SET, ["low", "medium", "high"]).with_description("PIR sensor sensitivity (refresh and update only while active)"),
        e::enum_("hold_time", access::STATE_SET, ["10", "30", "60", "120"]).with_description("PIR keep time in seconds (refresh and update only while active)"),
        e::numeric("light_interval", access::STATE_SET).with_unit("minutes").with_description("Brightness acquisition interval (refresh and update only while active)").with_value_min(1).with_value_max(720).with_value_step(1),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery(), #{ cluster: "manuSpecificTuya2", types: ["attributeReport"],
           convert: |msg, meta| {
               let result = #{};
               if "57345" in msg.data { result.illuminance = msg.data["57345"]; }
               result
           } }],

    extend: [
        tuya::base(#{ query_on_device_announce: true, query_on_configure: true }),
        tuya::datapoints([
            [1, "occupancy", "trueFalse0"],
            [4, "battery", "raw"],
            [12, "illuminance", "raw"],
            [101, "sensitivity", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [102, "hold_time", #{ lookup: #{ "10": tuya::enum_(0), "30": tuya::enum_(1), "60": tuya::enum_(2), "120": tuya::enum_(3) } }],
            [103, "light_interval", "raw"],
        ]),
    ],
});
