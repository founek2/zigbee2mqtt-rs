// Radium LMZA4376 — LED Controller ZGB White 84W/24V
// Port of the zigbee-herdsman-converters definition (src/devices/radium.ts, "LMZA4376").

device(#{
    zigbee_model: ["LMZA4376"],
    model: "LMZA4376",
    vendor: "Radium",
    description: "LED Controller ZGB White 84W/24V",

    extend: [
        light(),
    ],
});
