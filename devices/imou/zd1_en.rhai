// IMOU ZD1-EN — Door & window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/imou.ts, "ZD1-EN").

device(#{
    zigbee_model: ["ZD1-EN"],
    model: "ZD1-EN",
    vendor: "IMOU",
    description: "Door & window sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "alarm", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(),
    ],
});
