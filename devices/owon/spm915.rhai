// OWON SPM915 — Sleeping pad monitor
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "SPM915").

device(#{
    zigbee_model: ["SPM915"],
    model: "SPM915",
    vendor: "OWON",
    description: "Sleeping pad monitor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low", "tamper"] }),
    ],
});
