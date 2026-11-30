// Somfy 1811681 — Zigbee motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1811681").

device(#{
    zigbee_model: ["1811681"],
    model: "1811681",
    vendor: "Somfy",
    description: "Zigbee motion sensor",

    extend: [
        identify(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(),
    ],
});
