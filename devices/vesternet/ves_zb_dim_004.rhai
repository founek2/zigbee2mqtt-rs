// Vesternet VES-ZB-DIM-004 — Zigbee dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/vesternet.ts, "VES-ZB-DIM-004").

device(#{
    fingerprint: [
        #{ model_id: "HK-SL-DIM-A", sw_build_id: "2.5.3_r52" },
        #{ model_id: "HK-SL-DIM-A", sw_build_id: "2.9.2_r54" },
        #{ model_id: "HK-SL-DIM-A", sw_build_id: "2.9.2_r63" },
    ],
    model: "VES-ZB-DIM-004",
    vendor: "Vesternet",
    description: "Zigbee dimmer",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9040A" },
    ],

    extend: [
        light(#{ configure_reporting: true, level_config: #{ features: ["on_off_transition_time", "execute_if_off", "on_level", "current_level_startup"] } }),
        electricity_meter(),
    ],
});
