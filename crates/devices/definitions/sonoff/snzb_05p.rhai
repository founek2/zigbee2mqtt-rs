// SONOFF SNZB-05P — Zigbee water sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-05P"],
    model: "SNZB-05P",
    vendor: "SONOFF",
    description: "Zigbee water sensor",
    version: "0.0.1",
    ota: true,
    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
        force_power_source("Battery"),
    ],
});
