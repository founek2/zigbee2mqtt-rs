// Tuya SDM02V1-GT — Smart energy monitor for 2P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SDM02V1-GT").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_x8diwkqb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_x8diwkqb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_x8diwkqb" },
    ],
    model: "SDM02V1-GT",
    vendor: "Tuya",
    description: "Smart energy monitor for 2P+N system",

    exposes: [
        tuya::exposes::voltage_with_phase("l1"),
        tuya::exposes::voltage_with_phase("l2"),
        tuya::exposes::power_with_phase("l1"),
        tuya::exposes::power_with_phase("l2"),
        tuya::exposes::current_with_phase("l1"),
        tuya::exposes::current_with_phase("l2"),
        e::energy().with_description("Total forward active energy"),
        e::produced_energy().with_description("Total reverse active energy"),
        e::numeric("power_factor", access::STATE).with_unit("%").with_description("Total power factor"),
        e::power().with_description("Total active power"),
        e::ac_frequency(),
        e::binary("device_locating", access::SET, "ON", "OFF").with_description("Locate device"),
        tuya::exposes::energy_with_phase("l1"),
        tuya::exposes::energy_with_phase("l2"),
        tuya::exposes::energy_produced_with_phase("l1"),
        tuya::exposes::energy_produced_with_phase("l2"),
        tuya::exposes::power_factor_with_phase("l1"),
        tuya::exposes::power_factor_with_phase("l2"),
        e::numeric("update_frequency", access::STATE_SET).with_unit("s").with_description("Update frequency").with_value_min(5).with_value_max(3600).with_preset("default", 30, "Default value"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [6, (), #{ phase_variant2_with_phase: "l1" }],
            [7, (), #{ phase_variant2_with_phase: "l2" }],
            [23, "produced_energy", "divideBy100"],
            [29, "power", "raw"],
            [32, "ac_frequency", "divideBy100"],
            [50, "power_factor", "raw"],
            [53, "energy_l1", "divideBy100"],
            [54, "energy_l2", "divideBy100"],
            [57, "energy_produced_l1", "divideBy100"],
            [58, "energy_produced_l2", "divideBy100"],
            [101, "device_locating", "onOff"],
            [102, "update_frequency", #{ divide_by: 1 }],
            [108, "power_factor_l1", "raw"],
            [117, "power_factor_l2", "raw"],
        ]),
    ],
});
