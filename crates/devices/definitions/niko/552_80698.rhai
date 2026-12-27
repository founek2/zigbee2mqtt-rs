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
        reporting::on_off(#{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1, min: 60, change: 1 }),
    ],
});
