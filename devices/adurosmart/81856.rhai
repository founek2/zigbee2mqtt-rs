// AduroSmart 81856 — ERIA On/Off Smart Plug (EU)
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81856").

device(#{
    fingerprint: [
        #{ model_id: "BPU3", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "BPU3", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81856",
    vendor: "AduroSmart",
    description: "ERIA On/Off Smart Plug (EU)",

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
        extend(#{ configure: [zcl::bind("genOnOff", #{ endpoint: 1 }), zcl::report("genOnOff", "onOff", 0, 300, 1, #{ endpoint: 1 })] }),
    ],
});
