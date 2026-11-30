// Tuya JKD-816COM-Z — Carbon monoxide & gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "JKD-816COM-Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_qaxkdgyt" },
    ],
    model: "JKD-816COM-Z",
    vendor: "Tuya",
    description: "Carbon monoxide & gas sensor",

    exposes: [
        e::carbon_monoxide(),
        e::numeric("co", access::STATE).with_label("CO").with_unit("ppm").with_description("The measured CO (carbon monoxide) value"),
        e::gas(),
        e::numeric("gas_value", access::STATE).with_unit("LEL").with_description("Measured gas concentration"),
        e::binary("silence", access::STATE_SET, true, false).with_description("Mute the alarm buzzer"),
        e::enum_("self_test", access::STATE, ["checking", "check_success", "check_failure", "others"]),
        e::enum_("fault", access::STATE, ["none", "fault", "serious_fault", "sensor_fault", "probe_fault", "power_fault"]).with_description("Fault status of the device (none = no fault)"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "gas", "raw"],
            [2, "gas_value", "raw"],
            [18, "carbon_monoxide", "raw"],
            [19, "co", "raw"],
            [16, "silence", "raw"],
            [9, "self_test", #{ lookup: #{ "checking": tuya::enum_(0), "check_success": tuya::enum_(1), "check_failure": tuya::enum_(2), "others": tuya::enum_(3) } }],
            [11, "fault", #{ lookup: #{ "none": 0, "fault": 1, "serious_fault": 2, "sensor_fault": 3, "probe_fault": 4, "power_fault": 5 } }],
        ]),
    ],
});
