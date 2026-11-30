// Yandex YNDX-00591 — Window cover
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX-00591").

device(#{
    zigbee_model: ["YNDX-00591", "YNDX-00592"],
    model: "YNDX-00591",
    vendor: "Yandex",
    description: "Window cover",
    ota: true,

    extend: [
        window_covering(#{ controls: ["lift"], configure_reporting: true, cover_mode: true, cover_inverted: false }),
        enum_lookup(#{ name: "velocity", lookup: [["slow", 6], ["normal", 9], ["fast", 12]], cluster: "closuresWindowCovering", attribute: "velocityLift", description: "Velocity", access: "ALL" }),
        numeric(#{ name: "max_position", unit: "%", value_min: 0, value_max: 100, cluster: "closuresWindowCovering", attribute: #{ id: 61441, type: 32 }, description: "Max position", access: "ALL", manufacturer_code: 4911 }),
        numeric(#{ name: "min_position", unit: "%", value_min: 0, value_max: 100, cluster: "closuresWindowCovering", attribute: #{ id: 61442, type: 32 }, description: "Min position", access: "ALL", manufacturer_code: 4911 }),
    ],
});
