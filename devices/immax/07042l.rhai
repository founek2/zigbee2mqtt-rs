// Immax 07042L — Neo RECUADRO SMART, color temp, dimmable, Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07042L").

device(#{
    zigbee_model: ["IM-Z3.0-CCT"],
    model: "07042L",
    vendor: "Immax",
    description: "Neo RECUADRO SMART, color temp, dimmable, Zigbee 3.0",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
