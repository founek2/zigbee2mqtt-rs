// J.XUAN DSZ01 — Door or window contact switch
// Port of the zigbee-herdsman-converters definition (src/devices/jxuan.ts, "DSZ01").

device(#{
    zigbee_model: ["door sensor"],
    model: "DSZ01",
    vendor: "J.XUAN",
    description: "Door or window contact switch",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],
});
