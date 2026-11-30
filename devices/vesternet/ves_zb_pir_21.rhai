// Vesternet VES-ZB-PIR-21 — Zigbee motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/vesternet.ts, "VES-ZB-PIR-21").

device(#{
    zigbee_model: ["VES-ZB-PIR-21"],
    model: "VES-ZB-PIR-21",
    vendor: "Vesternet",
    description: "Zigbee motion sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
    ],
});
