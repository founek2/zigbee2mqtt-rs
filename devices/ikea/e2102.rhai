// IKEA E2102 — PRAKTLYSING cellular blind
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2102").

device(#{
    zigbee_model: ["PRAKTLYSING cellular blind"],
    model: "E2102",
    vendor: "IKEA",
    description: "PRAKTLYSING cellular blind",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea::configure_gen_poll_ctrl(),
        window_covering(#{ controls: ["lift"] }),
        identify(),
        ikea::battery(),
    ],
});
