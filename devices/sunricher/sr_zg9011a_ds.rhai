// Sunricher SR-ZG9011A-DS — Door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9011A-DS").

device(#{
    zigbee_model: ["HK-SENSOR-CT-MINI"],
    model: "SR-ZG9011A-DS",
    vendor: "Sunricher",
    description: "Door/window sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low"] }),
    ],
});
