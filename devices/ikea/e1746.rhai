// IKEA E1746 — TRADFRI signal repeater
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E1746").

device(#{
    zigbee_model: ["TRADFRI signal repeater"],
    model: "E1746",
    vendor: "IKEA",
    description: "TRADFRI signal repeater",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        identify(),
        link_quality(#{ reporting: true }),
    ],
});
