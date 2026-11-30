// GS SMHM-I1 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "SMHM-I1").

device(#{
    zigbee_model: ["SMHM-I1"],
    model: "SMHM-I1",
    vendor: "GS",
    description: "Motion sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 }, voltage: true }),
    ],
});
