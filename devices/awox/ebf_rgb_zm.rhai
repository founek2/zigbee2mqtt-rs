// AwoX EBF_RGB_Zm — LED with adjustable color temp on main ring; extra RGB strip for full colors.
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "EBF_RGB_Zm").

device(#{
    zigbee_model: ["EBF_RGB_Zm"],
    model: "EBF_RGB_Zm",
    vendor: "AwoX",
    description: "LED with adjustable color temp on main ring; extra RGB strip for full colors.",
    white_label: [
        #{ vendor: "EGLO", model: "900566" },
        #{ vendor: "EGLO", model: "901463" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"] } }),
        commands_on_off(),
    ],
});
