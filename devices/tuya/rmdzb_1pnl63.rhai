// TNCE RMDZB-1PNL63 — Zigbee DIN single phase energy meter
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "RMDZB-1PNL63").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_m64smti7" },
    ],
    model: "RMDZB-1PNL63",
    vendor: "TNCE",
    description: "Zigbee DIN single phase energy meter",
    white_label: [
        #{ vendor: "TNCE", model: "RMDZB-1PNL63" },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::energy(),
        e::list("faults", access::STATE, e::enum_("fault", access::STATE, ["short_circuit", "surge", "overload", "leakage_current", "temperature", "fire", "high_power", "self_test", "over_current", "unbalance", "over_voltage", "under_voltage", "miss_phase", "outage", "magnetism", "credit", "no_balance"])).with_description("List of current faults").with_category("diagnostic"),
        e::numeric("voltage_a", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase A)"),
        e::numeric("power_a", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase A)"),
        e::numeric("current_a", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase A)"),
        e::temperature(),
        e::binary("over_current_breaker", access::STATE_SET, "ON", "OFF").with_description("OFF - alarm only, ON - relay will turn off when threshold reached"),
        e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_description("Setup the value on the device").with_value_min(1).with_value_max(63),
        e::binary("over_voltage_breaker", access::STATE_SET, "ON", "OFF").with_description("OFF - alarm only, ON - relay will turn off when threshold reached"),
        e::numeric("over_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Setup value on the device").with_value_min(250).with_value_max(300),
        e::binary("under_voltage_breaker", access::STATE_SET, "ON", "OFF").with_description("OFF - alarm only, ON - relay will turn off when threshold reached"),
        e::numeric("under_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Setup value on the device").with_value_min(150).with_value_max(200),
        e::binary("high_temperature_breaker", access::STATE_SET, "ON", "OFF").with_description("OFF - alarm only, ON - relay will turn off when threshold reached"),
        e::numeric("high_temperature_threshold", access::STATE_SET).with_unit("°C").with_description("Setup value on the device").with_value_min(40).with_value_max(100),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [6, (), #{ phase_variant2_with_phase: "a" }],
            [9, "faults", "circuitBreakerFaults"],
            [16, "state", "onOff"],
            [17, (), "threshold_2"],
            [17, "high_temperature_threshold", "threshold_2"],
            [17, "high_temperature_breaker", "threshold_2"],
            [18, (), "threshold_3"],
            [18, "over_current_threshold", "threshold_3"],
            [18, "over_current_breaker", "threshold_3"],
            [18, "over_voltage_threshold", "threshold_3"],
            [18, "over_voltage_breaker", "threshold_3"],
            [18, "under_voltage_threshold", "threshold_3"],
            [18, "under_voltage_breaker", "threshold_3"],
            [103, "temperature", "raw"],
            [11, (), ()],
            [12, (), ()],
            [13, (), ()],
            [14, (), ()],
            [105, (), ()],
            [106, (), ()],
        ]),
    ],
});
