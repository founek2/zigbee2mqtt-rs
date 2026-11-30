// Innr RF 274 T — Smart filament bulb E27 tunable edison
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RF 274 T").

device(#{
    zigbee_model: ["RF 274 T"],
    model: "RF 274 T",
    vendor: "Innr",
    description: "Smart filament bulb E27 tunable edison",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] } }),
    ],
});
