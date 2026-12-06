// AduroSmart 81860 — ERIA Dimmable Plug (US)
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81860").

device(#{
    fingerprint: [
        #{ model_id: "BDP3001", manufacturer_name: "ERIA" },
        #{ model_id: "BDP3", manufacturer_name: "ERIA" },
    ],
    model: "81860",
    vendor: "AduroSmart",
    description: "ERIA Dimmable Plug (US)",

    extend: [
        light(#{ power_on_behavior: false }),
        extend(#{ configure: [zcl::bind("genOnOff", #{ endpoint: 1 }), zcl::report("genOnOff", "onOff", 0, 300, 1, #{ endpoint: 1 })] }),
    ],
});
