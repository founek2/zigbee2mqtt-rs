// Sunricher SR-ZG9060B-CS — Smart carbon monoxide alarm
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9060B-CS").

device(#{
    zigbee_model: ["HK-SENSOR-CO"],
    model: "SR-ZG9060B-CS",
    vendor: "Sunricher",
    description: "Smart carbon monoxide alarm",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "carbon_monoxide", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
        ias_warning(),
    ],
});
