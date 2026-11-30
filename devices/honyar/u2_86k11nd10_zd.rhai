// Honyar U2-86K11ND10-ZD — 1 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/honyar.ts, "U2-86K11ND10-ZD").

device(#{
    zigbee_model: ["HY0095"],
    model: "U2-86K11ND10-ZD",
    vendor: "Honyar",
    description: "1 gang switch",
    disable_default_response: true,

    exposes: [
        e::switch_(),
    ],

    from_zigbee: [fz::on_off()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
