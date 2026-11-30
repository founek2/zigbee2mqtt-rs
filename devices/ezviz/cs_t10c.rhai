// EZVIZ CS-T10C — Water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ezviz.ts, "CS-T10C").

device(#{
    zigbee_model: ["CS-T10C-A0-BG"],
    model: "CS-T10C",
    vendor: "EZVIZ",
    description: "Water leak sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
