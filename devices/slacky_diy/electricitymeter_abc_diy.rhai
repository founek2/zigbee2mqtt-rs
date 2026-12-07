// Slacky-DIY ElectricityMeter-ABC-DIY — Three phase Electricity Meter via optical port
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "ElectricityMeter-ABC-DIY").

import "local";

device(#{
    zigbee_model: ["ElectricityMeterABC_DIY"],
    model: "ElectricityMeter-ABC-DIY",
    vendor: "Slacky-DIY",
    description: "Three phase Electricity Meter via optical port",
    ota: true,

    extend: [
        custom_cluster("seMetering", 1794, #{ "deviceModel": #{ id: 61440, type: 48 }, "deviceAddress": #{ id: 61441, type: 35 }, "readPeriod": #{ id: 61442, type: 32 }, "dateRelease": #{ id: 61443, type: 65 }, "deviceName": #{ id: 61444, type: 65 }, "devicePassword": #{ id: 61445, type: 65 } }),
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: false, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
        electricity_meter(#{ three_phase: true }),
        local::el_meter(),
        local::electricity_device_model(#{ name: "device_model_preset", access: "STATE_SET", lookup: [["no_device", 0], ["NARTIS-I300", 1]], cluster: "seMetering", attribute: "deviceModel", description: "Device Model" }),
    ],
});
