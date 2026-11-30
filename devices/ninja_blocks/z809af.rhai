// Ninja Blocks Z809AF — Zigbee smart plug with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/ninja_blocks.ts, "Z809AF").

device(#{
    zigbee_model: ["Ninja Smart Plug"],
    model: "Z809AF",
    vendor: "Ninja Blocks",
    description: "Zigbee smart plug with power meter",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 1 }),
    ],
});
