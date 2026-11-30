// Lupus 12050 — LUPUSEC mains socket with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/lupus.ts, "12050").

device(#{
    zigbee_model: ["PSMP5_00.00.03.11TC", "PSMP5_00.00.05.12TC", "PSMP5_00.00.03.05TC"],
    model: "12050",
    vendor: "Lupus",
    description: "LUPUSEC mains socket with power meter",

    exposes: [
        e::switch_(),
        e::power(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 1 }),
    ],
});
