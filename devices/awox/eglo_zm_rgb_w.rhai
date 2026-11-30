// AwoX EGLO_ZM_RGB_W — RGB bulb with dedicated 3000 K white LED
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "EGLO_ZM_RGB_W").

device(#{
    zigbee_model: ["EGLO_ZM_RGB_W"],
    model: "EGLO_ZM_RGB_W",
    vendor: "AwoX",
    description: "RGB bulb with dedicated 3000 K white LED",
    white_label: [
        #{ vendor: "EGLO", model: "113135" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [333, 333], startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
