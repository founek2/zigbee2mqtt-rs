// Alchemy AL8RGB13W-AP — Downlight RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/alchemy.ts, "AL8RGB13W-AP").

device(#{
    zigbee_model: ["AL8RGB13W-AP"],
    model: "AL8RGB13W-AP",
    vendor: "Alchemy",
    description: "Downlight RGBW",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true }),
    ],
});
