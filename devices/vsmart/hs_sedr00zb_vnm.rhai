// VSmart HS-SEDR00ZB-VNM — Door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/vsmart.ts, "HS-SEDR00ZB-VNM").

device(#{
    zigbee_model: ["HS-SEDR00ZB-VNM"],
    model: "HS-SEDR00ZB-VNM",
    vendor: "VSmart",
    description: "Door/window sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low", "tamper"], invert_alarm: true }),
    ],
});
