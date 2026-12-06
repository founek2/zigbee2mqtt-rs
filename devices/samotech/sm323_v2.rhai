// Samotech SM323_v2 — Zigbee dimmer switch SM323
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM323_v2").

device(#{
    zigbee_model: ["SM323"],
    fingerprint: [
        #{ model_id: "HK_DIM_A", manufacturer_name: "Samotech" },
    ],
    model: "SM323_v2",
    vendor: "Samotech",
    description: "Zigbee dimmer switch SM323",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::external_switch_type(),
    ],
});
