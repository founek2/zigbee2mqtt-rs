// BTicino L4531C — Power socket with power consumption monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/bticino.ts, "L4531C").

device(#{
    zigbee_model: ["Power socket Bticino Serie LL "],
    model: "L4531C",
    vendor: "BTicino",
    description: "Power socket with power consumption monitoring",

    exposes: [
        e::switch_(),
        e::action(["identify"]),
        e::power(),
        e::voltage(),
        e::current(),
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
