// AduroSmart 81883 — ERIA Mini Built-in Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81883").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "DimmerM3002", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "DimmerM3002", manufacturer_name: "ERIA" },
        #{ model_id: "DimmerM3002", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81883",
    vendor: "AduroSmart",
    description: "ERIA Mini Built-in Dimmer",

    extend: [
        light(#{ power_on_behavior: false }),
        extend(#{ configure: [zcl::bind("genOnOff", #{ endpoint: 1 }), zcl::report("genOnOff", "onOff", 0, 300, 1, #{ endpoint: 1 })] }),
        electricity_meter(#{ cluster: "electrical", energy: false, power: #{ multiplier: 1, divisor: 10, min: 0, max: 300, change: 0.1 }, current: #{ multiplier: 1, divisor: 1000, min: 0, max: 300, change: 0.01 }, voltage: #{ multiplier: 1, divisor: 100, min: 0, max: 300, change: 0.01 } }),
    ] + local::dimmer_settings(),
});
