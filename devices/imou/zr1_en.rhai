// IMOU ZR1-EN — Zigbee ZR1 siren
// Port of the zigbee-herdsman-converters definition (src/devices/imou.ts, "ZR1-EN").

device(#{
    zigbee_model: ["ZR1-EN"],
    model: "ZR1-EN",
    vendor: "IMOU",
    description: "Zigbee ZR1 siren",
    disable_default_response: true,
    device_type: "EndDevice",

    extend: [
        battery(),
        ias_warning(),
        ias_zone_alarm(#{ zone_type: "alarm", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
