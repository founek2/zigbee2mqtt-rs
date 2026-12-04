// Aqara JWSP001A — Jiawen LED Driver & Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.cwjwcn01").
// setting power_outage_memory fails with 'Not supported' like in herdsman (the model is not in lumi_switch_power_outage_memory's lists).

device(#{
    zigbee_model: ["lumi.light.cwjwcn01"],
    model: "JWSP001A",
    vendor: "Aqara",
    description: "Jiawen LED Driver & Dimmer",

    extend: [
        lumi::light(#{ color_temp: true, power_outage_memory: "switch" }),
    ],
});
