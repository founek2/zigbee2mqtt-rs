// Paul Neuhaus NLG-RGBW__light — Various RGBW lights (e.g. 100.111.57)
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "NLG-RGBW__light").

device(#{
    zigbee_model: ["NLG-RGBW light"],
    model: "NLG-RGBW__light",
    vendor: "Paul Neuhaus",
    description: "Various RGBW lights (e.g. 100.111.57)",
    omit_optional_level_and_color_params: true,

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
