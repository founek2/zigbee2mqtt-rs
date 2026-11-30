// OSRAM 4058075036147 — Smart+ gardenpole 8.7W RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4058075036147").

device(#{
    zigbee_model: ["Gardenpole RGBW-Lightify"],
    model: "4058075036147",
    vendor: "OSRAM",
    description: "Smart+ gardenpole 8.7W RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
