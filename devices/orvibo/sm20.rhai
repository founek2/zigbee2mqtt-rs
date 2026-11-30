// ORVIBO SM20 — Door or window contact switch
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "SM20").

device(#{
    zigbee_model: ["0e93fa9c36bb417a90ad5d8a184b683a"],
    model: "SM20",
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
