// AduroSmart 81869 — ERIA On/Off Smart Plug (US)
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81869").

device(#{
    fingerprint: [
        #{ model_id: "BPU3", manufacturer_name: "ERIA" },
    ],
    model: "81869",
    vendor: "AduroSmart",
    description: "ERIA On/Off Smart Plug (US)",

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
        extend(#{ configure: [zcl::bind("genOnOff", #{ endpoint: 1 }), zcl::report("genOnOff", "onOff", 0, 300, 1, #{ endpoint: 1 })] }),
    ],
});
