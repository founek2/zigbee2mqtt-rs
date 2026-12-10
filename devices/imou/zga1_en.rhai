// IMOU ZGA1-EN — Smart gas detector
// Port of the zigbee-herdsman-converters definition (src/devices/imou.ts, "ZGA1-EN").

device(#{
    zigbee_model: ["ZGA1-EN"],
    model: "ZGA1-EN",
    vendor: "IMOU",
    description: "Smart gas detector",
    device_type: "Router",

    extend: [
        ias_zone_alarm(#{ zone_type: "gas", zone_attributes: ["alarm_1", "alarm_2", "tamper", "test"], alarm_timeout: true }),
    ],
});
