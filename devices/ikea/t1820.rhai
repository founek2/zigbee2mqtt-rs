// IKEA T1820 — LEPTITER recessed spot light, white spectrum
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "T1820").

device(#{
    zigbee_model: ["LEPTITER Recessed spot light"],
    model: "T1820",
    vendor: "IKEA",
    description: "LEPTITER recessed spot light, white spectrum",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }),
        ikea_light(#{ color_temp: #{ range: [250, 454] }, level_config: #{ features: ["execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
