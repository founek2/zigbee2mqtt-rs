// AduroSmart AD-FLMCT3001 — ERIA Tunable White Filament Bulb
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "AD-FLMCT3001").

device(#{
    fingerprint: [
        #{ model_id: "AD-FLMCT3001", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "AD-FLMCT3001", manufacturer_name: "ERIA" },
        #{ model_id: "AD-FLMCT3001", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "AD-FLMCT3001",
    vendor: "AduroSmart",
    description: "ERIA Tunable White Filament Bulb",

    extend: [
        light(#{ power_on_behavior: false, color_temp: #{ range: [153, 500] } }),
    ],
});
