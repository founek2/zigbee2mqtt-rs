// Ajax Online Aj_Zigbee_Led_Strip — LED Strip
// Port of the zigbee-herdsman-converters definition (src/devices/ajax_online.ts, "Aj_Zigbee_Led_Strip").

device(#{
    zigbee_model: ["AJ-RGBCCT 5 in 1"],
    model: "Aj_Zigbee_Led_Strip",
    vendor: "Ajax Online",
    description: "LED Strip",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
