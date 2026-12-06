// Paul Neuhaus NLG-RGBW_light — Various RGBW lights (e.g. 100.110.39)
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "NLG-RGBW_light").

device(#{
    zigbee_model: ["NLG-RGBW light "],
    model: "NLG-RGBW_light",
    vendor: "Paul Neuhaus",
    description: "Various RGBW lights (e.g. 100.110.39)",
    omit_optional_level_and_color_params: true,
    endpoints: #{ "default": 2 },

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
