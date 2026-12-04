// Aqara XDD13LM — Opple MX480
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.cwopcn03").
// meta.turnsOffAtBrightness1 goes into the light's arguments.

device(#{
    zigbee_model: ["lumi.light.cwopcn03"],
    model: "XDD13LM",
    vendor: "Aqara",
    description: "Opple MX480",
    ota: true,

    extend: [
        lumi::light(#{ color_temp: true, power_outage_memory: "switch", color_temp_range: [175, 370], turns_off_at_brightness1: true }),
        lumi::zigbee_ota(),
    ],
});
