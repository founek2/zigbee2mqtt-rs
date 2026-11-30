// Climax PSM-29ZBSR — Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "PSM-29ZBSR").

device(#{
    zigbee_model: ["PSM_00.00.00.35TC", "PSMP5_00.00.02.02TC", "PSMP5_00.00.05.01TC", "PSMP5_00.00.05.10TC", "PSMP5_00.00.03.15TC", "PSMP5_00.00.03.16TC", "PSMP5_00.00.03.19TC"],
    model: "PSM-29ZBSR",
    vendor: "Climax",
    description: "Power plug",
    white_label: [
        #{ vendor: "Blaupunkt", model: "PSM-S1" },
    ],

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off(), tz::ignore("transition")],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::report("seMetering", "instantaneousDemand", 10, 3600, 2, #{ endpoint: 1 }),
    ],
});
