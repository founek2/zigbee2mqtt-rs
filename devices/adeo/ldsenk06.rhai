// ADEO LDSENK06 — ENKI LEXMAN indoor siren 85db
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "LDSENK06").

device(#{
    zigbee_model: ["LDSENK06"],
    model: "LDSENK06",
    vendor: "ADEO",
    description: "ENKI LEXMAN indoor siren 85db",

    extend: [
        ias_zone_alarm(#{ zone_type: "alarm", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
        ias_warning(),
    ],
});
