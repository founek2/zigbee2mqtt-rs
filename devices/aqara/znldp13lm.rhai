// Aqara ZNLDP13LM — Light bulb T1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.cwac02").

device(#{
    zigbee_model: ["lumi.light.cwac02", "lumi.light.acn014"],
    model: "ZNLDP13LM",
    vendor: "Aqara",
    description: "Light bulb T1",
    white_label: [
        #{ vendor: "Aqara", model: "LEDLBT1-L01" },
    ],
    ota: true,
    device_type: "Router",

    extend: [
        lumi::light(#{ color_temp: true, power_outage_memory: "switch" }),
        force_power_source("Mains (single phase)"),
        lumi::zigbee_ota(),
    ],
});
