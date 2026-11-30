// Tuya TS0601_bed_presence_sensor — Pressure Sensing Strap/Bed Occupancy Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_bed_presence_sensor").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_seq9cm6u" },
    ],
    model: "TS0601_bed_presence_sensor",
    vendor: "Tuya",
    description: "Pressure Sensing Strap/Bed Occupancy Sensor",

    exposes: [
        e::occupancy(),
        e::battery(),
        e::illuminance(),
        e::enum_("sensitivity", access::ALL, ["low", "middle", "high"]).with_description("Sensitivity"),
        e::numeric("interval_time", access::ALL).with_unit("min").with_description("Sampling interval").with_value_min(5).with_value_max(720).with_value_step(5),
        e::numeric("presence_delay", access::ALL).with_unit("s").with_description("Delay to report no presence").with_value_min(0).with_value_max(3600).with_value_step(1),
        e::numeric("presence_time", access::ALL).with_unit("s").with_description("Delay to report presence").with_value_min(0).with_value_max(3600).with_value_step(1),
        e::enum_("work_state", access::STATE, ["presence", "none", "presence_5min", "presence_30min", "none_5min", "none_30min"]).with_description("Summary of the state of the device"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "occupancy", "trueFalse0"],
            [4, "battery", "raw"],
            [9, "sensitivity", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [12, "illuminance", "raw"],
            [101, "interval_time", "raw"],
            [102, "presence_delay", "raw"],
            [103, "presence_time", "raw"],
            [104, "work_state", #{ lookup: #{ "presence": tuya::enum_(0), "none": tuya::enum_(1), "presence_5min": tuya::enum_(2), "presence_30min": tuya::enum_(3), "none_5min": tuya::enum_(4), "none_30min": tuya::enum_(5) } }],
        ]),
    ],
});
