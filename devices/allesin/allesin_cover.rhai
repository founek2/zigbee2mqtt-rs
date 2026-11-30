// Allesin allesin_cover — Roller shade
// Port of the zigbee-herdsman-converters definition (src/devices/allesin.ts, "allesin_cover").

device(#{
    fingerprint: [
        #{ model_id: "TLSR82xx", manufacturer_name: "Aubor" },
    ],
    model: "allesin_cover",
    vendor: "Allesin",
    description: "Roller shade",

    extend: [
        window_covering(#{ controls: ["lift"] }),
        identify(#{ is_sleepy: true }),
        battery(#{ dont_divide_percentage: true }),
        force_power_source("Battery"),
    ],
});
