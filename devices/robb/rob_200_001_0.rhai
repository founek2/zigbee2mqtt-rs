// ROBB ROB_200-001-0 — Door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-001-0").

device(#{
    zigbee_model: ["ROB_200-001-0"],
    model: "ROB_200-001-0",
    vendor: "ROBB",
    description: "Door/window sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
