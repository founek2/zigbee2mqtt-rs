// iHORN HO-09ZB — Door or window contact switch
// Port of the zigbee-herdsman-converters definition (src/devices/ihorn.ts, "HO-09ZB").

device(#{
    zigbee_model: ["HORN-MECI-A3.9-E"],
    model: "HO-09ZB",
    vendor: "iHORN",
    description: "Door or window contact switch",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],
});
