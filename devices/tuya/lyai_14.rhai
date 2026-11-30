// Tuya LYAI-14 — Solar intelligent timed water valve controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "LYAI-14").

device(#{
    fingerprint: [
        #{ model_id: "TS0049", manufacturer_name: "_TZ3290_ixd9mvv4" },
    ],
    model: "LYAI-14",
    vendor: "Tuya",
    description: "Solar intelligent timed water valve controller",

    exposes: [
        e::numeric("countdown", access::ALL).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::numeric("error_status", access::STATE).with_description("Device error code"),
        e::enum_("rain_sensor_status", access::STATE, ["rain", "no_rain"]).with_description("Rain sensor state"),
        e::binary("rain_sensor_switch", access::STATE_SET, "ON", "OFF").with_description("Enable/disable rain sensor"),
        e::enum_("battery_state", access::STATE, ["no_charge", "charging", "charged"]).with_description("Battery charging state").with_category("diagnostic"),
    ],

    from_zigbee: [fz::battery(), fz::on_off()],
    to_zigbee: [tz::on_off()],

    extend: [
        battery(),
        on_off(#{ power_on_behavior: false }),
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [4, "error_status", "raw"],
            [11, "countdown", "countdown"],
            [101, "rain_sensor_status", #{ lookup: #{ "rain": tuya::enum_(0), "no_rain": tuya::enum_(1) } }],
            [102, "rain_sensor_switch", "onOff"],
            [103, "battery_state", #{ lookup: #{ "no_charge": tuya::enum_(0), "charging": tuya::enum_(1), "charged": tuya::enum_(2) } }],
        ], #{ send_command: "sendData" }),
    ],
});
