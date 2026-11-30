// GS SWHM-I1 — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "SWHM-I1").

device(#{
    zigbee_model: ["SWHM-I1"],
    model: "SWHM-I1",
    vendor: "GS",
    description: "Water leakage sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ voltage: true }),
    ],
});
