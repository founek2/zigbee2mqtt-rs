// ADEO ZB-DoorSensor-D0007 — ENKI LEXMAN wireless smart door window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "ZB-DoorSensor-D0007").

device(#{
    zigbee_model: ["ZB-DoorSensor-D0007"],
    model: "ZB-DoorSensor-D0007",
    vendor: "ADEO",
    description: "ENKI LEXMAN wireless smart door window sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
