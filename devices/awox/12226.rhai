// AwoX 12226 — Dimmable filament lamp
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "12226").

device(#{
    zigbee_model: ["ESMLFzm_w6_Dimm"],
    model: "12226",
    vendor: "AwoX",
    description: "Dimmable filament lamp",

    extend: [
        light(),
    ],
});
