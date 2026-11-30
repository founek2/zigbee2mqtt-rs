// Dresden Elektronik Kobold — Zigbee 3.0 dimm actuator
// Port of the zigbee-herdsman-converters definition (src/devices/dresden_elektronik.ts, "Kobold").

device(#{
    zigbee_model: ["Kobold"],
    model: "Kobold",
    vendor: "Dresden Elektronik",
    description: "Zigbee 3.0 dimm actuator",
    ota: true,

    extend: [
        light(),
    ],
});
