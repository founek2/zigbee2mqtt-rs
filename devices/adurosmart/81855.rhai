// AduroSmart 81855 — ERIA Dimmable Plug (EU)
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81855").

device(#{
    fingerprint: [
        #{ model_id: "BDP3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "BDP3001", manufacturer_name: "AduroSmart Eria" },
        #{ model_id: "BDP3", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "BDP3", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81855",
    vendor: "AduroSmart",
    description: "ERIA Dimmable Plug (EU)",

    extend: [
        light(#{ power_on_behavior: false }),
        extend(#{ configure: [zcl::bind("genOnOff", #{ endpoint: 1 }), zcl::report("genOnOff", "onOff", 0, 300, 1, #{ endpoint: 1 })] }),
    ],
});
