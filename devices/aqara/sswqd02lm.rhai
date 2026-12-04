// Aqara SSWQD02LM — Smart dimmer controller T1 Pro
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.acn004").

device(#{
    zigbee_model: ["lumi.light.acn004"],
    model: "SSWQD02LM",
    vendor: "Aqara",
    description: "Smart dimmer controller T1 Pro",
    ota: true,

    extend: [
        lumi::light(#{ color_temp: true, power_outage_memory: "switch" }),
        lumi::zigbee_ota(),
    ],
});
