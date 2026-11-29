// Tuya TS0111 — Socket
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0111").

device(#{
    zigbee_model: ["TS0111"],
    model: "TS0111",
    vendor: "Tuya",
    description: "Socket",

    extend: [
        tuya::base(),
        tuya::on_off(#{}),
    ],
});
