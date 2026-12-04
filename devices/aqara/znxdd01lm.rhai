// Aqara ZNXDD01LM — Ceiling light L1-350
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.acn003").

device(#{
    zigbee_model: ["lumi.light.acn003"],
    model: "ZNXDD01LM",
    vendor: "Aqara",
    description: "Ceiling light L1-350",
    ota: true,

    extend: [
        lumi::light(#{ color_temp: true, power_outage_memory: "switch", level_config: #{ features: ["on_level"] } }),
        lumi::zigbee_ota(),
    ],
});
