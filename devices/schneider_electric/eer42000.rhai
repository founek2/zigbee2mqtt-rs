// Schneider Electric EER42000 — Zigbee load actuator with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "EER42000").

device(#{
    zigbee_model: ["EH-ZB-LMACT"],
    model: "EER42000",
    vendor: "Schneider Electric",
    description: "Zigbee load actuator with power meter",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 11 }),
        zcl::bind("seMetering", #{ endpoint: 11 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 11 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 11 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 11 }),
    ],
});
