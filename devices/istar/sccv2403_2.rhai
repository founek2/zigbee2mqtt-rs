// iStar SCCV2403-2 — Zigbee 3.0 LED controller, dimmable white spectrum
// Port of the zigbee-herdsman-converters definition (src/devices/istar.ts, "SCCV2403-2").

device(#{
    zigbee_model: ["iStar CCT Light"],
    model: "SCCV2403-2",
    vendor: "iStar",
    description: "Zigbee 3.0 LED controller, dimmable white spectrum",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, turns_off_at_brightness_1: true }),
    ],
});
