// Sengled E1D-G73WNA — Smart window and door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E1D-G73WNA").

device(#{
    zigbee_model: ["E1D-G73"],
    model: "E1D-G73WNA",
    vendor: "Sengled",
    description: "Smart window and door sensor",
    ota: true,

    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ voltage: true, voltage_reporting: true }),
    ],
});
