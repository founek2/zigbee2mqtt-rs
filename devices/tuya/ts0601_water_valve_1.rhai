// Tuya TS0601_water_valve_1 — Water valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_water_valve_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hbnfokum" },
    ],
    model: "TS0601_water_valve_1",
    vendor: "Tuya",
    description: "Water valve",

    exposes: [
        e::switch_(),
        e::numeric("position", access::STATE_SET).with_unit("%").with_description("Target valve position").with_value_min(0).with_value_max(100).with_value_step(10),
        e::numeric("position_current", access::STATE).with_unit("%").with_description("Current valve position (feedback, steps of 10%)").with_value_min(0).with_value_max(100).with_value_step(10),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [101, "position", "raw"],
            [102, "position_current", "raw"],
        ]),
    ],
});
