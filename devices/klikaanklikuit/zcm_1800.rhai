// KlikAanKlikUit ZCM-1800 — Zigbee switch module
// Port of the zigbee-herdsman-converters definition (src/devices/klikaanklikuit.ts, "ZCM-1800").

device(#{
    fingerprint: [
        #{ model_id: "Built-in Switch", manufacturer_name: "KlikAanKlikUit" },
    ],
    model: "ZCM-1800",
    vendor: "KlikAanKlikUit",
    description: "Zigbee switch module",

    extend: [
        on_off(),
    ],
});
