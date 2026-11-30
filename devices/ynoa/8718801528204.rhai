// Ynoa 8718801528204 — Smart LED E27 CCT
// Port of the zigbee-herdsman-converters definition (src/devices/ynoa.ts, "8718801528204").

device(#{
    zigbee_model: ["ZBT-CCTfilament-D0001"],
    model: "8718801528204",
    vendor: "Ynoa",
    description: "Smart LED E27 CCT",

    extend: [
        light(#{ color_temp: #{ range: [250, 454] }, effect: false }),
    ],
});
