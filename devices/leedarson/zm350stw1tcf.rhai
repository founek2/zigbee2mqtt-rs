// Leedarson ZM350STW1TCF — LED PAR16 50 GU10 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "ZM350STW1TCF").

device(#{
    zigbee_model: ["LED_GU10_OWDT"],
    model: "ZM350STW1TCF",
    vendor: "Leedarson",
    description: "LED PAR16 50 GU10 tunable white",

    extend: [
        light(#{ color_temp: #{ startup: false } }),
    ],
});
