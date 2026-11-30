// LDS PFMOT001 — Hive Pet Friendly Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lds.ts, "PFMOT001").

device(#{
    zigbee_model: ["PFMOT001"],
    model: "PFMOT001",
    vendor: "LDS",
    description: "Hive Pet Friendly Motion sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
