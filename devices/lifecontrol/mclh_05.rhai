// LifeControl MCLH-05 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lifecontrol.ts, "MCLH-05").

device(#{
    zigbee_model: ["Motion_Sensor"],
    model: "MCLH-05",
    vendor: "LifeControl",
    description: "Motion sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ dont_divide_percentage: true, percentage_reporting: false }),
    ],
});
