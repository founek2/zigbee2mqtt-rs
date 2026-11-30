// Nue / 3A HGZB-13A — Door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-13A").

device(#{
    zigbee_model: ["FNB56-DOS07FB3.1"],
    model: "HGZB-13A",
    vendor: "Nue / 3A",
    description: "Door/window sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
