// Tuya TS0601_din_2 — Zigbee DIN energy meter
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_din_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_lsanae15" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_lsanae15" },
    ],
    model: "TS0601_din_2",
    vendor: "Tuya",
    description: "Zigbee DIN energy meter",
    white_label: [
        #{ vendor: "MatSee Plus", model: "DAC2161C", description: "Smart Zigbee energy meter 80A din rail", fingerprint: [#{ manufacturer_name: "_TZE200_lsanae15" }, #{ manufacturer_name: "_TZE204_lsanae15" }] },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::energy(),
        e::power(),
        e::voltage(),
        e::current(),
        e::enum_("fault", access::STATE, ["clear", "over_current_threshold", "over_power_threshold", "over_voltage threshold", "wrong_frequency_threshold"]).with_description("Fault status of the device (clear = nothing)"),
        e::enum_("threshold_1", access::STATE, ["not_set", "over_current_threshold", "over_voltage_threshold"]).with_description("State of threshold_1"),
        e::binary("threshold_1_protection", access::STATE, "ON", "OFF").with_description("OFF - alarm only, ON - relay will be off when threshold reached"),
        e::numeric("threshold_1_value", access::STATE).with_description("Can be in Volt or Ampere depending on threshold setting. Setup the value on the device"),
        e::enum_("threshold_2", access::STATE, ["not_set", "over_current_threshold", "over_voltage_threshold"]).with_description("State of threshold_2"),
        e::binary("threshold_2_protection", access::STATE, "ON", "OFF").with_description("OFF - alarm only, ON - relay will be off when threshold reached"),
        e::numeric("threshold_2_value", access::STATE).with_description("Setup value on the device"),
        e::binary("clear_fault", access::STATE_SET, "ON", "OFF").with_description("Turn ON to clear last the fault"),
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
