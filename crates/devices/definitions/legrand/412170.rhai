// Legrand 412170 — DIN smart relay for light control
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "412170").

device(#{
    zigbee_model: [" Teleruptor\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "412170",
    vendor: "Legrand",
    description: "DIN smart relay for light control",
    white_label: [
        #{ vendor: "BTicino", model: "FC80RC" },
    ],
    ota: true,

    exposes: [
        e::power().with_access(access::STATE_GET),
        e::enum_("identify", access::SET, ["identify"]).with_description("Blinks the built-in LED to make it easier to identify the device").with_category("config"),
    ],

    from_zigbee: [fz::identify(), fz::electrical_measurement()],
    to_zigbee: [legrand::tz_identify(), tz::electrical_measurement_power()],

    extend: [
        legrand::devices_cluster(),
        on_off(),
    ],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::write("manuSpecificLegrandDevices", [["deviceMode", 3]], #{ manufacturer_code: 0x1021, endpoint: 1 }),
        zcl::read("manuSpecificLegrandDevices", [0x0000], #{ manufacturer_code: 0x1021, endpoint: 1 }),
    ],
});
