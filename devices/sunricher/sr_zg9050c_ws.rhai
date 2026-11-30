// Sunricher SR-ZG9050C-WS — Smart water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9050C-WS").

device(#{
    zigbee_model: ["HK-SENSOR-WT1"],
    model: "SR-ZG9050C-WS",
    vendor: "Sunricher",
    description: "Smart water leakage sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
    ],
});
