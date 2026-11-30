// AduroSmart 81810 — ERIA Soft White Bulb
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81810").

device(#{
    fingerprint: [
        #{ model_id: "AD-DimmableLight3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-DimmableLight3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-DimmableLight3001", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81810",
    vendor: "AduroSmart",
    description: "ERIA Soft White Bulb",

    extend: [
        light(#{ power_on_behavior: false }),
    ],
});
