// OSRAM 73741_LIGHTIFY — LIGHTIFY RT5/6 LED
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "73741_LIGHTIFY").

device(#{
    zigbee_model: ["LIGHTIFY RT RGBW"],
    model: "73741_LIGHTIFY",
    vendor: "OSRAM",
    description: "LIGHTIFY RT5/6 LED",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
