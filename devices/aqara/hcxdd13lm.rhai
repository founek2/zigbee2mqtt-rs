// Aqara HCXDD13LM — Nebula ceiling lamp H1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.acn033").
// m.light + lumiPowerOnBehavior.

device(#{
    zigbee_model: ["lumi.light.acn033"],
    model: "HCXDD13LM",
    vendor: "Aqara",
    description: "Nebula ceiling lamp H1",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 370], startup: false }, effect: false, power_on_behavior: false }),
        lumi::power_on_behavior(),
        lumi::zigbee_ota(),
    ],
});
