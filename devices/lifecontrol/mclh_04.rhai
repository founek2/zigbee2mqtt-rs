// LifeControl MCLH-04 — Open and close sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lifecontrol.ts, "MCLH-04").

device(#{
    zigbee_model: ["Door_Sensor"],
    model: "MCLH-04",
    vendor: "LifeControl",
    description: "Open and close sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ dont_divide_percentage: true, percentage_reporting: false }),
    ],
});
