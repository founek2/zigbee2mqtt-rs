// Light Solutions 91-943 — LED Controller 12/24v
// Port of the zigbee-herdsman-converters definition (src/devices/lightsolutions.ts, "91-943").

device(#{
    zigbee_model: ["91-943"],
    fingerprint: [
        #{ model_id: "01F", manufacturer_name: "Light" },
    ],
    model: "91-943",
    vendor: "Light Solutions",
    description: "LED Controller 12/24v",

    extend: [
        light(#{ color: true, color_temp: #{ range: [160, 450] } }),
    ],
});
