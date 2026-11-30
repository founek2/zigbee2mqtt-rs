// ADEO 83633206 — ENKI LEXMAN water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "83633206").

device(#{
    zigbee_model: ["ZB-WaterSensor-D0001"],
    model: "83633206",
    vendor: "ADEO",
    description: "ENKI LEXMAN water leak sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
    ],
});
