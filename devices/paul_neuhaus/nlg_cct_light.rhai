// Paul Neuhaus NLG-CCT light — Various color temperature lights (e.g. 100.424.11)
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "NLG-CCT light").

device(#{
    zigbee_model: ["NLG-CCT light"],
    model: "NLG-CCT light",
    vendor: "Paul Neuhaus",
    description: "Various color temperature lights (e.g. 100.424.11)",
    omit_optional_level_and_color_params: true,

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
