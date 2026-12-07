// Tuya EA4161C-BI — Single-phase multifunction energy meter (DIN Module)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "EA4161C-BI").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_l6llgoxq" },
    ],
    model: "EA4161C-BI",
    vendor: "Tuya",
    description: "Single-phase multifunction energy meter (DIN Module)",

    exposes: [
        e::current(),
        e::power(),
        e::voltage(),
        e::energy(),
        e::text("meter_id", access::STATE).with_description("Meter ID (ID of device)"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [3, (), ()],
            [4, (), ()],
            [6, (), "phaseVariant2"],
            [10, "fault", #{ lookup: #{ "clear": 0, "over_current_threshold": 1, "over_power_threshold": 2, "over_voltage_threshold": 4, "wrong_frequency_threshold": 8 } }],
            [11, (), ()],
            [16, "state", "onOff"],
            [17, (), "threshold"],
            [18, "meter_id", "raw"],
            [20, "clear_fault", "onOff"],
            [21, (), ()],
            [22, (), ()],
            [23, (), ()],
            [24, (), ()],
        ]),
    ],
});
