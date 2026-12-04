// ROBB ROB_200-070-0 — Battery powered PIR presence, temperature, humidity and light sensors
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-070-0").

device(#{
    zigbee_model: ["ROB_200-070-0"],
    model: "ROB_200-070-0",
    vendor: "ROBB",
    description: "Battery powered PIR presence, temperature, humidity and light sensors",

    extend: [
        battery(),
        identify(),
        occupancy(),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
        temperature(),
        humidity(),
        illuminance(),
    ],
});
