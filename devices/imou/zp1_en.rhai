// IMOU ZP1-EN — Zigbee ZP1 PIR motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/imou.ts, "ZP1-EN").

device(#{
    zigbee_model: ["ZP1-EN"],
    model: "ZP1-EN",
    vendor: "IMOU",
    description: "Zigbee ZP1 PIR motion sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"], alarm_timeout: true }),
    ],
});
