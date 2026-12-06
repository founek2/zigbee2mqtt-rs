// AduroSmart 81898 — ERIA Built-in On/Off Relay
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81898").

device(#{
    fingerprint: [
        #{ model_id: "ONOFFRELAY", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "ONOFFRELAY", manufacturer_name: "ERIA" },
        #{ model_id: "ONOFFRELAY", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81898",
    vendor: "AduroSmart",
    description: "ERIA Built-in On/Off Relay",

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
        extend(#{ configure: [zcl::bind("genOnOff", #{ endpoint: 1 }), zcl::report("genOnOff", "onOff", 0, 300, 1, #{ endpoint: 1 })] }),
    ],
});
