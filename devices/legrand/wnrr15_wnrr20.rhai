// Legrand WNRR15/WNRR20 — Outlet with power consumption monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "WNRR15/WNRR20").

device(#{
    zigbee_model: [" Mobile outlet\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "WNRR15/WNRR20",
    vendor: "Legrand",
    description: "Outlet with power consumption monitoring",
    ota: true,

    exposes: [
        e::switch_(),
        e::action(["identify"]),
        e::power(),
    ],

    from_zigbee: [fz::identify(), fz::on_off(), fz::electrical_measurement(), legrand::fz_cluster_fc01()],
    to_zigbee: [tz::on_off(), legrand::tz_led_mode(), legrand::tz_identify()],

    extend: [
        legrand::devices_cluster(),
    ],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
    ],
});
