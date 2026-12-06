// Sunricher SR-ZG9101CS — Constant Current Zigbee LED dimmable driver
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9101CS").

device(#{
    fingerprint: [
        #{ model_id: "HK-ZD-DIM-A", sw_build_id: "2.9.2_r72" },
    ],
    model: "SR-ZG9101CS",
    vendor: "Sunricher",
    description: "Constant Current Zigbee LED dimmable driver",

    extend: [
        light(#{ configure_reporting: true }),
        sunricher::external_switch_type(),
    ],
});
