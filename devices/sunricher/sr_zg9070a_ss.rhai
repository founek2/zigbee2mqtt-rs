// Sunricher SR-ZG9070A-SS — Smart photoelectric smoke alarm
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9070A-SS").

device(#{
    zigbee_model: ["HK-SENSOR-SMO"],
    model: "SR-ZG9070A-SS",
    vendor: "Sunricher",
    description: "Smart photoelectric smoke alarm",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
        ias_warning(),
    ],
});
