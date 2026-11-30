// L&S Lighting 756200027 — Mec Driver module 1-channel Zigbee (12V)
// Port of the zigbee-herdsman-converters definition (src/devices/ls.ts, "756200027").

device(#{
    zigbee_model: ["Mec Driver module"],
    model: "756200027",
    vendor: "L&S Lighting",
    description: "Mec Driver module 1-channel Zigbee (12V)",
    white_label: [
        #{ vendor: "L&S Lighting", model: "756200028", description: "Mec Driver module 1-channel Zigbee (24V)" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 500] } }),
        identify(),
    ],
});
