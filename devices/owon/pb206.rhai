// OWON PB206 — Panic button
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "PB206").

device(#{
    zigbee_model: ["PB206"],
    model: "PB206",
    vendor: "OWON",
    description: "Panic button",

    extend: [
        ias_zone_alarm(#{ zone_type: "sos", zone_attributes: ["alarm_1", "battery_low"] }),
        force_power_source("Battery"),
    ],
});
