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
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::instantaneous_demand(#{ endpoint: 1 }),
    ],
});
