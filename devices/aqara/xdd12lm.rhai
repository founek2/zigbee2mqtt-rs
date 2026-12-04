// Aqara XDD12LM — Opple MX650
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.cwopcn02").
// meta.turnsOffAtBrightness1 goes into the light's arguments.

device(#{
    zigbee_model: ["lumi.light.cwopcn02"],
    model: "XDD12LM",
    vendor: "Aqara",
    description: "Opple MX650",
    ota: true,

    extend: [
        lumi::light(#{ color_temp: true, power_outage_memory: "switch", turns_off_at_brightness1: true }),
        lumi::zigbee_ota(),
    ],
});
