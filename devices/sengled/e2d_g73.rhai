// Sengled E2D-G73 — Smart window and door sensor G2
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E2D-G73").

device(#{
    zigbee_model: ["E2D-G73"],
    model: "E2D-G73",
    vendor: "Sengled",
    description: "Smart window and door sensor G2",
    ota: true,

    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ voltage: true, voltage_reporting: true }),
    ],
});
