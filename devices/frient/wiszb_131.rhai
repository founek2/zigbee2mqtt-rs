// Frient WISZB-131 — Temperature and contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/frient.ts, "WISZB-131").

device(#{
    zigbee_model: ["WISZB-131"],
    model: "WISZB-131",
    vendor: "Frient",
    description: "Temperature and contact sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low"] }),
        temperature(),
    ],
});
