// AwoX EZMB-RGB-TW-I2C — EGLO Connect-Z LED G95 13.5W RGB + tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "EZMB-RGB-TW-I2C").

device(#{
    zigbee_model: ["EZMB-RGB-TW-I2C"],
    model: "EZMB-RGB-TW-I2C",
    vendor: "AwoX",
    description: "EGLO Connect-Z LED G95 13.5W RGB + tunable white",
    white_label: [
        #{ vendor: "EGLO", model: "12254" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
