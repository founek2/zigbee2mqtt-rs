// Immax 07073L — Neo CANTO/HIPODROMO SMART, color temp, dimmable, Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07073L").

device(#{
    zigbee_model: ["ColorTemperature"],
    fingerprint: [
        #{ model_id: "07073L", manufacturer_name: "Seastar Intelligence" },
    ],
    model: "07073L",
    vendor: "Immax",
    description: "Neo CANTO/HIPODROMO SMART, color temp, dimmable, Zigbee 3.0",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
