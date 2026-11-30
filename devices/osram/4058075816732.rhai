// OSRAM 4058075816732 — SMART+ outdoor lantern RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4058075816732").

device(#{
    zigbee_model: ["Outdoor Lantern B50 RGBW OSRAM"],
    model: "4058075816732",
    vendor: "OSRAM",
    description: "SMART+ outdoor lantern RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
