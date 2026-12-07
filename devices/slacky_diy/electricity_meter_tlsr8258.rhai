// Slacky-DIY Electricity Meter TLSR8258 — Electricity Meter via optical port
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "Electricity Meter TLSR8258").

import "local";

device(#{
    zigbee_model: ["ElectricityMeter_DIY"],
    model: "Electricity Meter TLSR8258",
    vendor: "Slacky-DIY",
    description: "Electricity Meter via optical port",
    ota: true,

    extend: [
        custom_cluster("seMetering", 1794, #{ "deviceModel": #{ id: 61440, type: 48 }, "deviceAddress": #{ id: 61441, type: 35 }, "readPeriod": #{ id: 61442, type: 32 }, "dateRelease": #{ id: 61443, type: 65 }, "deviceName": #{ id: 61444, type: 65 }, "devicePassword": #{ id: 61445, type: 65 } }),
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: false, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
        electricity_meter(),
        local::el_meter(),
        local::electricity_device_model(#{ name: "device_model_preset", access: "STATE_SET", lookup: [["no_device", 0], ["KASKAD-1-MT (MIRTEK)", 1], ["KASKAD-11-C1", 2], ["MERCURY-206", 3], ["ENERGOMERA-CE102M", 4], ["ENERGOMERA-CE208BY", 5], ["NEVA-MT124", 6], ["NARTIS-100", 7], ["NARTIS-I100", 8]], cluster: "seMetering", attribute: "deviceModel", description: "Device Model" }),
    ],
});
