// ORVIBO SM10ZW — Door or window contact switch
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "SM10ZW").

device(#{
    zigbee_model: ["fdd76effa0e146b4bdafa0c203a37192", "c670e231d1374dbc9e3c6a9fffbd0ae6", "75a4bfe8ef9c4350830a25d13e3ab068"],
    model: "SM10ZW",
    vendor: "ORVIBO",
    description: "Door or window contact switch",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],
});
