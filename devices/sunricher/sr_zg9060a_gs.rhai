// Sunricher SR-ZG9060A-GS — Smart combustible gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9060A-GS").

device(#{
    zigbee_model: ["HK-SENSOR-GAS"],
    model: "SR-ZG9060A-GS",
    vendor: "Sunricher",
    description: "Smart combustible gas sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "gas", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
        ias_warning(),
    ],
});
