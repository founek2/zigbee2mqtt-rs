// Tuya TS0049 — Water valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0049").

device(#{
    zigbee_model: ["TS0049"],
    model: "TS0049",
    vendor: "Tuya",
    description: "Water valve",

    exposes: [
        e::numeric("error_status", access::STATE).with_description("Error status"),
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
        e::numeric("countdown", access::STATE_SET).with_unit("minutes").with_description("Max on time in minutes").with_value_min(0).with_value_max(255).with_value_step(1),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true }),
        tuya::datapoints([
            [26, "error_status", "raw"],
            [101, "state", "onOff"],
            [111, "countdown", "raw"],
            [115, "battery_state", "batteryState"],
        ], #{ send_command: "sendData" }),
    ],
});
