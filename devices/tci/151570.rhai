// TCI 151570 — LED driver for wireless control (60 watt)
// Port of the zigbee-herdsman-converters definition (src/devices/tci.ts, "151570").

device(#{
    zigbee_model: ["MAXI JOLLY ZB3"],
    model: "151570",
    vendor: "TCI",
    description: "LED driver for wireless control (60 watt)",

    extend: [
        light(),
    ],
});
