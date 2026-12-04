// Aqara ZNLDP12LM — Light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.aqcn02").

device(#{
    zigbee_model: ["lumi.light.aqcn02"],
    model: "ZNLDP12LM",
    vendor: "Aqara",
    description: "Light bulb",
    ota: true,

    extend: [
        lumi::light(#{ color_temp: true, power_outage_memory: "light" }),
        lumi::zigbee_ota(),
    ],
});
