// IKEA E2103 — TREDANSEN cellular blind, block-out
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2103").

device(#{
    zigbee_model: ["TREDANSEN block-out cellul blind"],
    model: "E2103",
    vendor: "IKEA",
    description: "TREDANSEN cellular blind, block-out",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        ikea::configure_gen_poll_ctrl(),
        window_covering(#{ controls: ["lift"] }),
        identify(),
        ikea::battery(),
    ],
});
