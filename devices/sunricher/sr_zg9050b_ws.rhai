// Sunricher SR-ZG9050B-WS — Water leakage alarm
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9050B-WS").

device(#{
    zigbee_model: ["HK-SENSOR-WT2"],
    model: "SR-ZG9050B-WS",
    vendor: "Sunricher",
    description: "Water leakage alarm",

    extend: [
        battery(),
        temperature(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
        ias_warning(),
    ],
});
