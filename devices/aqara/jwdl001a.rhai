// Aqara JWDL001A — Embedded spot led light
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.cwjwcn02").

device(#{
    zigbee_model: ["lumi.light.cwjwcn02"],
    model: "JWDL001A",
    vendor: "Aqara",
    description: "Embedded spot led light",

    extend: [
        lumi::light(#{ color_temp: true, power_outage_memory: "switch" }),
    ],
});
