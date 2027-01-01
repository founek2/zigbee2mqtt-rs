// Lupus 12050 — LUPUSEC mains socket with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/lupus.ts, "12050").

device(#{
    zigbee_model: ["PSMP5_00.00.03.11TC", "PSMP5_00.00.05.12TC", "PSMP5_00.00.03.05TC"],
    model: "12050",
    vendor: "Lupus",
    description: "LUPUSEC mains socket with power meter",
    version: "0.0.1",

    exposes: [
        e::switch_(),
        e::power(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::instantaneous_demand(#{ endpoint: 1 }),
    ],
});
