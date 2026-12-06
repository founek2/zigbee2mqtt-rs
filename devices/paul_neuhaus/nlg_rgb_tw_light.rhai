// Paul Neuhaus NLG-RGB-TW light — Various RGB + tunable white lights (e.g. 100.470.92)
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "NLG-RGB-TW light").

device(#{
    zigbee_model: ["NLG-RGB-TW light"],
    model: "NLG-RGB-TW light",
    vendor: "Paul Neuhaus",
    description: "Various RGB + tunable white lights (e.g. 100.470.92)",
    omit_optional_level_and_color_params: true,

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
