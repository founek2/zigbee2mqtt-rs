// IKEA E1926 — KADRILJ roller blind
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E1926").

device(#{
    zigbee_model: ["KADRILJ roller blind"],
    model: "E1926",
    vendor: "IKEA",
    description: "KADRILJ roller blind",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea::configure_gen_poll_ctrl(),
        window_covering(#{ controls: ["lift"] }),
        identify(),
        ikea::battery(),
    ],
});
