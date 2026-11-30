// Envilar 1CH-HP-RELAY-7853 — 1 channel high power box relay
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "1CH-HP-RELAY-7853").

device(#{
    zigbee_model: ["7853"],
    model: "1CH-HP-RELAY-7853",
    vendor: "Envilar",
    description: "1 channel high power box relay",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9101SAC-HP-SWITCH-B" },
    ],

    extend: [
        on_off(#{ power_on_behavior: true }),
        identify(),
        electricity_meter(),
    ],
});
