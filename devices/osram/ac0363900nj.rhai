// OSRAM AC0363900NJ — Smart+ mini gardenpole RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC0363900NJ").

device(#{
    zigbee_model: ["Gardenpole Mini RGBW OSRAM"],
    model: "AC0363900NJ",
    vendor: "OSRAM",
    description: "Smart+ mini gardenpole RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false }, color: #{ modes: ["hs"] } }),
    ],
});
