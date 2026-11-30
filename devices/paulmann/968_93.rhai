// Paulmann 968.93 — URail rail adapter smart home Zigbee on/off/dimm
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "968.93").

device(#{
    zigbee_model: ["H036-0500"],
    model: "968.93",
    vendor: "Paulmann",
    description: "URail rail adapter smart home Zigbee on/off/dimm",

    extend: [
        light(),
    ],
});
