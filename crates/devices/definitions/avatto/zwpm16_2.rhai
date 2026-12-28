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
        tuya::exposes::voltage_with_phase("l1"),
        tuya::exposes::power_with_phase("l1"),
        tuya::exposes::current_with_phase("l1"),
        tuya::exposes::energy_with_phase("l1"),
        e::numeric("daily_energy_l1", access::STATE).with_unit("kWh").with_description("Daily energy L1"),
        tuya::exposes::voltage_with_phase("l2"),
        tuya::exposes::power_with_phase("l2"),
        tuya::exposes::current_with_phase("l2"),
        tuya::exposes::energy_with_phase("l2"),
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
