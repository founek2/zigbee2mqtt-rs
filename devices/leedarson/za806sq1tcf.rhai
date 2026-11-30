// Leedarson ZA806SQ1TCF — LED E27 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "ZA806SQ1TCF").

device(#{
    zigbee_model: ["LED_E27_OWDT"],
    model: "ZA806SQ1TCF",
    vendor: "Leedarson",
    description: "LED E27 tunable white",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
