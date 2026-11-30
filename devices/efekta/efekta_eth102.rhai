// EFEKTA EFEKTA_eTH102 — Mini digital thermometer & hygrometer with e-ink1.02
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_eTH102").

device(#{
    zigbee_model: ["EFEKTA_eTH102"],
    model: "EFEKTA_eTH102",
    vendor: "EFEKTA",
    description: "Mini digital thermometer & hygrometer with e-ink1.02",

    extend: [
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 21600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 21600, change: 0 } }),
        temperature(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
        humidity(#{ reporting: #{ min: 0, max: 21600, change: 0 } }),
    ],
});
