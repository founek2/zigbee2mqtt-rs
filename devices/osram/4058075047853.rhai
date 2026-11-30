// OSRAM 4058075047853 — Smart+ gardenpole 4W RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4058075047853").

device(#{
    zigbee_model: ["Gardenpole RGBW Z3"],
    model: "4058075047853",
    vendor: "OSRAM",
    description: "Smart+ gardenpole 4W RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
