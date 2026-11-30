// ROOME HSC1-WD-0 — Door or window contact switch
// Port of the zigbee-herdsman-converters definition (src/devices/roome.ts, "HSC1-WD-0").

device(#{
    zigbee_model: ["MULTI-MECI--EA01"],
    model: "HSC1-WD-0",
    vendor: "ROOME",
    description: "Door or window contact switch",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],
});
