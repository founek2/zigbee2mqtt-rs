// Heiman PIR_TPV12 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "PIR_TPV12").

device(#{
    zigbee_model: ["PIR_TPV12"],
    model: "PIR_TPV12",
    vendor: "Heiman",
    description: "Motion sensor",

    extend: [
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 }, voltage: true }),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
