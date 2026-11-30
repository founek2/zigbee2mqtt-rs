// Schneider Electric CCT591011_AS — Wiser window/door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCT591011_AS").

device(#{
    zigbee_model: ["CCT591011_AS"],
    model: "CCT591011_AS",
    vendor: "Schneider Electric",
    description: "Wiser window/door sensor",
    ota: true,

    exposes: [
        e::battery_low(),
        e::contact(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::ias_contact_alarm_1_report()],
});
