// AduroSmart 81849 — ERIA Built-in Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81849").

device(#{
    fingerprint: [
        #{ model_id: "AD-Dimmer", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-Dimmer", manufacturer_name: "ERIA" },
        #{ model_id: "AD-Dimmer", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81849",
    vendor: "AduroSmart",
    description: "ERIA Built-in Dimmer",

    extend: [
        light(#{ power_on_behavior: false }),
        extend(#{ configure: [zcl::bind("genOnOff", #{ endpoint: 1 }), zcl::report("genOnOff", "onOff", 0, 300, 1, #{ endpoint: 1 })] }),
    ],
});
