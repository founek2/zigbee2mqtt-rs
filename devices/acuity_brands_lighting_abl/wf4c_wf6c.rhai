// Acuity Brands Lighting (ABL) WF4C_WF6C — Juno 4" and 6" LED smart wafer downlight
// Port of the zigbee-herdsman-converters definition (src/devices/acuity_brands_lighting.ts, "WF4C_WF6C").

device(#{
    zigbee_model: ["ABL-LIGHT-Z-001"],
    model: "WF4C_WF6C",
    vendor: "Acuity Brands Lighting (ABL)",
    description: "Juno 4\" and 6\" LED smart wafer downlight",

    extend: [
        light(#{ color_temp: #{ range: [200, 370], startup: false } }),
    ],
});
