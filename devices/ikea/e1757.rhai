// IKEA E1757 — FYRTUR roller blind, block-out
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E1757").

device(#{
    zigbee_model: ["FYRTUR block-out roller blind"],
    model: "E1757",
    vendor: "IKEA",
    description: "FYRTUR roller blind, block-out",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea::configure_gen_poll_ctrl(),
        window_covering(#{ controls: ["lift"] }),
        identify(),
        ikea::battery(),
    ],
});
