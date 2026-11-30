// VSmart HS-SEOC00ZB-VNM — Occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/vsmart.ts, "HS-SEOC00ZB-VNM").

device(#{
    zigbee_model: ["HS-SEOC00ZB-VNM"],
    model: "HS-SEOC00ZB-VNM",
    vendor: "VSmart",
    description: "Occupancy sensor",

    extend: [
        battery(),
        occupancy(),
    ],
});
