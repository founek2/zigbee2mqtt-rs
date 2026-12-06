// Sunricher ZG2835RAC — Zigbee knob smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "ZG2835RAC").

device(#{
    zigbee_model: ["Micro Smart Dimmer", "SM311", "HK-SL-RDIM-A", "HK-SL-DIM-EU-A"],
    model: "ZG2835RAC",
    vendor: "Sunricher",
    description: "Zigbee knob smart dimmer",
    white_label: [
        #{ vendor: "YPHIX", model: "50208695" },
        #{ vendor: "Samotech", model: "SM311" },
    ],

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::minimum_pwm(),
    ],
});
