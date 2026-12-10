// Tuya SMKG-2KNL-SD — Smart leakage protector 63a with leakage monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SMKG-2KNL-SD").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_5m4nchbm" },
    ],
    model: "SMKG-2KNL-SD",
    vendor: "Tuya",
    description: "Smart leakage protector 63a with leakage monitoring",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::voltage(),
        e::current(),
        e::power(),
        e::energy(),
        e::temperature(),
        e::numeric("leakage_current", access::STATE).with_unit("mA").with_description("Measured current difference between live and neutral wires").with_category("diagnostic"),
        e::numeric("over_voltage_threshold", access::STATE_SET).with_unit("V").with_value_min(220).with_value_max(265),
        e::numeric("under_voltage_threshold", access::STATE_SET).with_unit("V").with_value_min(76).with_value_max(240),
        e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_value_min(1).with_value_max(63),
        e::numeric("leakage_threshold", access::STATE_SET).with_unit("mA").with_value_min(10).with_value_max(100),
        e::numeric("temp_threshold", access::STATE_SET).with_unit("°C").with_value_min(40).with_value_max(150),
        e::list("faults", access::STATE, e::enum_("fault", access::STATE, ["short_circuit", "surge", "overload", "leakage_current", "temperature", "fire", "high_power", "self_test", "over_current", "unbalance", "over_voltage", "under_voltage", "miss_phase", "outage", "magnetism", "credit", "no_balance"])).with_description("List of current faults").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [20, "voltage", "divideBy10"],
            [18, "current", "divideBy100"],
            [19, "power", "divideBy10"],
            [17, "energy", "divideBy100"],
            [47, "temperature", "raw"],
            [53, "leakage_current", "raw"],
            [41, "leakage_threshold", "raw"],
            [42, "over_voltage_threshold", "raw"],
            [43, "under_voltage_threshold", "raw"],
            [44, "over_current_threshold", "raw"],
            [45, "temp_threshold", "raw"],
            [9, "faults", "circuitBreakerFaults"],
        ]),
    ],
});
