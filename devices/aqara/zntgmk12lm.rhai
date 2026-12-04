// Aqara ZNTGMK12LM — Smart color temperature light controller
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.cwacn1").

device(#{
    zigbee_model: ["lumi.light.cwacn1"],
    model: "ZNTGMK12LM",
    vendor: "Aqara",
    description: "Smart color temperature light controller",
    ota: true,

    extend: [
        lumi::light(#{ color_temp: true, power_outage_count: true, device_temperature: true }),
        lumi::zigbee_ota(),
    ],
});
