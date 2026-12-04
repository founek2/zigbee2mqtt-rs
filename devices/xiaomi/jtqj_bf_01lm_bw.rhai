// Xiaomi JTQJ-BF-01LM/BW — Mijia Honeywell gas leak detector
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_natgas").
// herdsman waits up to 35 s for the answer to a sensitivity / self-test write; here the usual
// request timeout applies.

device(#{
    zigbee_model: ["lumi.sensor_natgas"],
    model: "JTQJ-BF-01LM/BW",
    vendor: "Xiaomi",
    description: "Mijia Honeywell gas leak detector",
    white_label: [#{ vendor: "Xiaomi", model: "YTC4019RT" }],
    device_type: "Router",

    from_zigbee: [fz::ias_gas_alarm_1(), lumi::fz_gas_sensitivity(), lumi::fz_gas_density()],
    to_zigbee: [lumi::tz_sensitivity(), lumi::tz_selftest()],
    exposes: [
        e::gas(),
        e::tamper(),
        e::enum_("sensitivity", access::STATE_SET, ["low", "medium", "high"]),
        e::numeric("gas_density", access::STATE),
        e::enum_("selftest", access::SET, [""]),
    ],

    extend: [
        lumi::manu_specific_cluster(),
        force_power_source("Mains (single phase)"),
    ],
});
