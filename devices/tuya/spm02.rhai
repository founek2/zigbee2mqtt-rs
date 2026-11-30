// Tuya SPM02 — Smart energy monitor for 3P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SPM02").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ves1ycwx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ves1ycwx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ves1ycwx" },
    ],
    model: "SPM02",
    vendor: "Tuya",
    description: "Smart energy monitor for 3P+N system",

    exposes: [
        e::numeric("voltage_X", access::STATE).with_label("Voltage X").with_unit("V").with_description("Measured electrical potential value (phase X)"),
        e::numeric("voltage_Y", access::STATE).with_label("Voltage Y").with_unit("V").with_description("Measured electrical potential value (phase Y)"),
        e::numeric("voltage_Z", access::STATE).with_label("Voltage Z").with_unit("V").with_description("Measured electrical potential value (phase Z)"),
        e::numeric("power_X", access::STATE).with_label("Power X").with_unit("W").with_description("Instantaneous measured power (phase X)"),
        e::numeric("power_Y", access::STATE).with_label("Power Y").with_unit("W").with_description("Instantaneous measured power (phase Y)"),
        e::numeric("power_Z", access::STATE).with_label("Power Z").with_unit("W").with_description("Instantaneous measured power (phase Z)"),
        e::numeric("current_X", access::STATE).with_label("Current X").with_unit("A").with_description("Instantaneous measured electrical current (phase X)"),
        e::numeric("current_Y", access::STATE).with_label("Current Y").with_unit("A").with_description("Instantaneous measured electrical current (phase Y)"),
        e::numeric("current_Z", access::STATE).with_label("Current Z").with_unit("A").with_description("Instantaneous measured electrical current (phase Z)"),
        e::energy().with_description("Total forward active energy"),
        e::produced_energy().with_description("Total reverse active energy"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [2, "produced_energy", "divideBy100"],
            [6, (), #{ phase_variant2_with_phase: "X" }],
            [7, (), #{ phase_variant2_with_phase: "Y" }],
            [8, (), #{ phase_variant2_with_phase: "Z" }],
        ]),
    ],
});
