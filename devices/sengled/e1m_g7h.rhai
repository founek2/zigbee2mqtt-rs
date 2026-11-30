// Sengled E1M-G7H — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E1M-G7H").

device(#{
    zigbee_model: ["E1M-G7H"],
    model: "E1M-G7H",
    vendor: "Sengled",
    description: "Motion sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
