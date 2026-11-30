// EGLO 12242 — ST64 adjustable white filament bulb
// Port of the zigbee-herdsman-converters definition (src/devices/eglo.ts, "12242").

device(#{
    zigbee_model: ["ESMLFzm_w6_TW"],
    model: "12242",
    vendor: "EGLO",
    description: "ST64 adjustable white filament bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
