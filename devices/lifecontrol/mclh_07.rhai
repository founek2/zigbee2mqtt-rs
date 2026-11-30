// LifeControl MCLH-07 — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lifecontrol.ts, "MCLH-07").

device(#{
    zigbee_model: ["Leak_Sensor"],
    model: "MCLH-07",
    vendor: "LifeControl",
    description: "Water leakage sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ dont_divide_percentage: true, percentage_reporting: false }),
    ],
});
