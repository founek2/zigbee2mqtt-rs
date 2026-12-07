// Niko 552-80698 — Smart plug with side earthing pin
// Port of the zigbee-herdsman-converters definition (src/devices/niko.ts, "552-80698").

device(#{
    zigbee_model: ["Smart plug Zigbee SE"],
    model: "552-80698",
    vendor: "Niko",
    description: "Smart plug with side earthing pin",

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy().with_access(access::STATE_GET),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_description("Controls the behaviour when the device is powered on"),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), fz::power_on_behavior()],
    to_zigbee: [tz::on_off(), tz::power_on_behavior(), tz::electrical_measurement_power(), tz::currentsummdelivered()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 60, 3600, 1, #{ endpoint: 1 }),
    ],
});
