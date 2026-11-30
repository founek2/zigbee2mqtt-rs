// EZVIZ CS-T2C — Open/close sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ezviz.ts, "CS-T2C").

device(#{
    zigbee_model: ["CS-T2C-A0-BG"],
    model: "CS-T2C",
    vendor: "EZVIZ",
    description: "Open/close sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
    ],
});
