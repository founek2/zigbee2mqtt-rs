// OSRAM 4058075816718 — SMART+ outdoor wall lantern RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4058075816718").

device(#{
    zigbee_model: ["Outdoor Lantern W RGBW OSRAM"],
    model: "4058075816718",
    vendor: "OSRAM",
    description: "SMART+ outdoor wall lantern RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
