// AwoX 110308 — Connect.Z GU10 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "110308").

device(#{
    zigbee_model: ["ESMLzm_TW_GU10"],
    model: "110308",
    vendor: "AwoX",
    description: "Connect.Z GU10 tunable white",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
