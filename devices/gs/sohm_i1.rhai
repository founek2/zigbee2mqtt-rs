// GS SOHM-I1 — Open and close sensor
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "SOHM-I1").

device(#{
    zigbee_model: ["SOHM-I1"],
    model: "SOHM-I1",
    vendor: "GS",
    description: "Open and close sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ voltage: true }),
    ],
});
