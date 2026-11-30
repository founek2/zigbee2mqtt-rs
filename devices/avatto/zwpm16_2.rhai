// AVATTO ZWPM16-2 — Zigbee smart energy meter 80A/2CH
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "ZWPM16-2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_jrcfsaa3" },
    ],
    model: "ZWPM16-2",
    vendor: "AVATTO",
    description: "Zigbee smart energy meter 80A/2CH",

    exposes: [
        e::numeric("voltage_l1", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase L1)"),
        e::numeric("power_l1", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase L1)"),
        e::numeric("current_l1", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase L1)"),
        e::numeric("energy_l1", access::STATE).with_unit("kWh").with_description("Sum of consumed energy (phase L1)"),
        e::numeric("daily_energy_l1", access::STATE).with_unit("kWh").with_description("Daily energy L1"),
        e::numeric("voltage_l2", access::STATE).with_unit("V").with_description("Measured electrical potential value (phase L2)"),
        e::numeric("power_l2", access::STATE).with_unit("W").with_description("Instantaneous measured power (phase L2)"),
        e::numeric("current_l2", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current (phase L2)"),
        e::numeric("energy_l2", access::STATE).with_unit("kWh").with_description("Sum of consumed energy (phase L2)"),
        e::numeric("daily_energy_l2", access::STATE).with_unit("kWh").with_description("Daily energy L2"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [105, "power_l1", "divideBy10"],
            [106, "current_l1", "divideBy1000"],
            [107, "voltage_l1", "divideBy10"],
            [108, "energy_l1", "divideBy1000"],
            [109, "daily_energy_l1", "divideBy1000"],
            [115, "power_l2", "divideBy10"],
            [116, "current_l2", "divideBy1000"],
            [117, "voltage_l2", "divideBy10"],
            [118, "energy_l2", "divideBy1000"],
            [119, "daily_energy_l2", "divideBy1000"],
        ]),
    ],
});
