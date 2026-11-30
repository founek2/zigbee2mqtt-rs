// Paulmann CCT-I — Tunable white light controller with integrated motion sensor (tested with Skyla 948.64)
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "CCT-I").

device(#{
    fingerprint: [
        #{ model_id: "CCT-I", manufacturer_name: "Paulmann Licht GmbH" },
    ],
    model: "CCT-I",
    vendor: "Paulmann",
    description: "Tunable white light controller with integrated motion sensor (tested with Skyla 948.64)",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
