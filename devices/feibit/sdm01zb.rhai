// Feibit SDM01ZB — Door or window contact switch
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SDM01ZB").

device(#{
    zigbee_model: ["FNB56-DOS07FB2.4", "FB56-DOS02HM1.2"],
    model: "SDM01ZB",
    vendor: "Feibit",
    description: "Door or window contact switch",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],
});
