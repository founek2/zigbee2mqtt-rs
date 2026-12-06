// Paul Neuhaus NLG-TW light — Various tunable white lights (e.g. 8195-55)
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "NLG-TW light").

device(#{
    zigbee_model: ["Neuhaus NLG-TW light", "NLG-TW light"],
    model: "NLG-TW light",
    vendor: "Paul Neuhaus",
    description: "Various tunable white lights (e.g. 8195-55)",
    omit_optional_level_and_color_params: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
