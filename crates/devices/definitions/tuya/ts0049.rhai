// Tuya TS0049 — Water valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0049").

device(#{
    zigbee_model: ["TS0049"],
    model: "TS0049",
    vendor: "Tuya",
    description: "Water valve",

    exposes: [
        tuya::exposes::error_status(),
        tuya::exposes::switch_(),
        tuya::exposes::battery_state(),
        tuya::exposes::countdown().with_description("Max on time in minutes").with_unit("minutes").with_value_max(255),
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
