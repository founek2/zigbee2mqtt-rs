// Somfy 1811680 — Zigbee opening sensor
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1811680").

device(#{
    zigbee_model: ["1811680"],
    model: "1811680",
    vendor: "Somfy",
    description: "Zigbee opening sensor",

    extend: [
        identify(),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(),
    ],
});
