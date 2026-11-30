// Innr RS 242 C — Smart spot colour GU10
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 242 C").

device(#{
    zigbee_model: ["RS 242 C"],
    model: "RS 242 C",
    vendor: "Innr",
    description: "Smart spot colour GU10",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
