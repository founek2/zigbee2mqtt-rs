// Aqara SSWQD03LM — Spotlight T2
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.acn026").

device(#{
    zigbee_model: ["lumi.light.acn026", "lumi.light.acn024", "lumi.light.acn025", "lumi.light.acn023"],
    model: "SSWQD03LM",
    vendor: "Aqara",
    description: "Spotlight T2",
    ota: true,

    extend: [
        lumi::light(#{ color_temp: true, power_outage_memory: "switch" }),
        lumi::zigbee_ota(),
    ],
});
